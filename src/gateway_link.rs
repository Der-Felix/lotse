// SPDX-License-Identifier: GPL-3.0-or-later
//! The way of an RDP or VNC tab through an SSH gateway: a forwarding from a
//! free port on 127.0.0.1 over the shared connection to the gateway, which
//! the tab connects to, and which goes with the tab. The shared connection
//! itself is a master like that of an SSH tab; it ends when no tab needs it.
//! Where connections cannot be shared (Windows), the login forwards by
//! itself, and the forwarding stands as long as that ssh runs.

use std::cell::{Cell, RefCell};
use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::{gio, glib};
use lotse_core::gateway::{self, Gateway};
use lotse_core::ssh::Target;

use crate::i18n::gettext;
use crate::io::{self, Failure};
use crate::platform;
use crate::ssh_masters::{self, Found};
use crate::terminal::Terminal;

/// What ssh may take for a forwarding.
const TIME: Duration = Duration::from_secs(10);
/// How long the gateway may take to give up on the desktop.
const PROBE_TIME: Duration = Duration::from_secs(3);

/// The gateway of one tab, and its forwarding while that stands.
pub struct Link {
    pub gateway: Gateway,
    /// The desktop as the gateway sees it.
    pub host: String,
    pub port: u16,
    /// Of the shared connection, in `ssh_masters`.
    pub master: u64,
    /// Control path and local port of the forwarding; an empty path for the
    /// forwarding of a login of its own.
    forward: RefCell<Option<(PathBuf, u16)>>,
    /// The terminal that logged in, while its ssh runs.
    login: RefCell<Option<Rc<Login>>>,
    /// `ssh_masters` knows which connection the tab uses.
    resolved: Cell<bool>,
    /// The tab is gone: nothing is started any more.
    closed: Cell<bool>,
    /// The way is being built; a second attempt waits for none.
    busy: Rc<Cell<bool>>,
}

/// Held while the way is built; lets go when dropped.
pub struct Busy(Rc<Cell<bool>>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

/// The login to the gateway: an ssh without a shell in a terminal, which
/// keeps the shared connection as long as the tab is there.
pub struct Login {
    pub widget: gtk::Widget,
    pub term: Rc<dyn Terminal>,
    /// Its ssh has ended.
    pub ended: Rc<Cell<bool>>,
    /// When the terminal last showed something new.
    changed: Rc<Cell<Option<Instant>>>,
}

impl Login {
    /// Waits until the terminal has shown something since `since`, at most
    /// `most`. VTE shows what it is fed a little later, and later still when
    /// the computer is busy.
    pub async fn shown_since(&self, since: Instant, most: Duration) {
        let end = Instant::now() + most;
        while self.changed.get().is_none_or(|at| at < since) && Instant::now() < end {
            glib::timeout_future(Duration::from_millis(20)).await;
        }
    }
}

impl Link {
    pub fn new(gateway: Gateway, host: &str, port: u16, master: u64) -> Self {
        Self {
            gateway,
            host: host.to_owned(),
            port,
            master,
            forward: RefCell::default(),
            login: RefCell::default(),
            resolved: Cell::new(false),
            closed: Cell::new(false),
            busy: Rc::default(),
        }
    }

    /// For one attempt at a time: None while another builds the way.
    pub fn begin(&self) -> Option<Busy> {
        if self.closed.get() || self.busy.replace(true) {
            return None;
        }
        self.try_again();
        Some(Busy(self.busy.clone()))
    }

    /// The tab is closed: ends the forwarding and the login, and keeps an
    /// attempt that still runs from starting anything.
    pub fn close(self: &Rc<Self>) {
        self.closed.set(true);
        self.forget_login();
        let link = self.clone();
        glib::spawn_future_local(async move { link.stop().await });
    }

    pub fn is_closed(&self) -> bool {
        self.closed.get()
    }

    /// An attempt is building the way.
    #[cfg(test)]
    pub fn is_busy(&self) -> bool {
        self.busy.get()
    }

    /// Tells `ssh_masters` which connection the tab uses, once.
    pub fn resolve(&self, path: PathBuf) {
        if !self.resolved.replace(true) {
            ssh_masters::resolved(self.master, Found::Path(path));
        }
    }

    /// An attempt that failed before its connection was known holds no
    /// master back (decision 260).
    pub fn give_up(&self) {
        if !self.resolved.get() {
            ssh_masters::resolved(self.master, Found::NotShared);
        }
    }

    /// A new attempt: no master ends that it might use.
    fn try_again(&self) {
        if !self.resolved.get() {
            ssh_masters::again(self.master);
        }
    }

    /// The login whose ssh still runs.
    pub fn login(&self) -> Option<Rc<Login>> {
        let login = self.login.borrow().clone();
        login.filter(|login| !login.ended.get())
    }

    pub fn set_login(&self, widget: &gtk::Widget, term: Rc<dyn Terminal>) -> Rc<Login> {
        let changed: Rc<Cell<Option<Instant>>> = Rc::default();
        let at = changed.clone();
        term.connect_activity(Box::new(move || at.set(Some(Instant::now()))));
        let login = Rc::new(Login {
            widget: widget.clone(),
            term,
            ended: Rc::default(),
            changed,
        });
        self.login.replace(Some(login.clone()));
        login
    }

    pub fn forget_login(&self) {
        // Its ssh ignores the hangup of the terminal (`keep_on_hangup`): a
        // login that still runs is ended here, with its ProxyCommand.
        if let Some(login) = self.login.take() {
            if !login.ended.get() {
                login.term.end_process();
            }
        }
        // A forwarding of its own goes with the login.
        let own = self
            .forward
            .borrow()
            .as_ref()
            .is_some_and(|(path, _)| path.as_os_str().is_empty());
        if own {
            self.forward.take();
        }
    }

    /// The forwarding of a login of its own, on this port.
    pub fn set_own_forward(&self, port: u16) {
        self.forward.replace(Some((PathBuf::new(), port)));
    }

    /// The local port of the forwarding, while it stands.
    pub fn local_port(&self) -> Option<u16> {
        self.forward.borrow().as_ref().map(|(_, port)| *port)
    }

    /// The desktop as `host:port`, for messages.
    pub fn target(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    /// Starts the forwarding on a free port. A port that was taken in the
    /// meantime is given up for another one, a few times.
    pub async fn start(&self, path: &Path) -> Result<u16, String> {
        // A forwarding of an earlier attempt may have gone with its connection.
        self.stop().await;
        let mut last = String::new();
        for _ in 0..gateway::TRIES {
            if self.closed.get() {
                return Err(gettext("The tab was closed."));
            }
            let port = gio::spawn_blocking(gateway::free_port)
                .await
                .ok()
                .and_then(Result::ok)
                .ok_or_else(|| gettext("No free port was found on this computer."))?;
            match self.ask(path, port, true).await {
                Ok(()) => {
                    self.forward.replace(Some((path.to_owned(), port)));
                    // Closed while ssh was asked: it goes at once.
                    if self.closed.get() {
                        self.stop().await;
                        return Err(gettext("The tab was closed."));
                    }
                    return Ok(port);
                }
                Err(said) if gateway::taken(&said) => last = said,
                Err(said) => return Err(said),
            }
        }
        Err(last)
    }

    /// Ends the forwarding, if it stands. The shared connection stays.
    pub async fn stop(&self) {
        let Some((path, port)) = self.forward.take() else {
            return;
        };
        // One of its own goes with its login.
        if path.as_os_str().is_empty() {
            return;
        }
        // A connection that is gone has taken its forwarding with it.
        let _ = self.ask(&path, port, false).await;
    }

    async fn ask(&self, path: &Path, listen: u16, start: bool) -> Result<(), String> {
        let argv = platform::ssh().gateway_command(path, listen, &self.host, self.port, start);
        let argv = argv.ok_or_else(|| gettext("This connection is not shared."))?;
        match io::run(io::answer(argv, TIME)).await {
            Some(Ok(())) => Ok(()),
            Some(Err(Failure::Start)) | None => Err(gettext("ssh could not be started.")),
            Some(Err(Failure::Time)) => Err(gettext("The connection did not answer in time.")),
            Some(Err(Failure::Said(text))) if text.is_empty() => {
                Err(gettext("The connection refused."))
            }
            Some(Err(Failure::Said(text))) => Err(text),
        }
    }

    /// After the desktop could not be reached: whether the gateway could not
    /// reach it either. It closes a connection to the forwarding at once
    /// then, while a desktop keeps it open or speaks first.
    pub async fn target_unreachable(&self) -> bool {
        let Some(port) = self.local_port() else {
            return false;
        };
        let probe = move || {
            let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
            let Ok(mut stream) = TcpStream::connect_timeout(&address, PROBE_TIME) else {
                return false;
            };
            if stream.set_read_timeout(Some(PROBE_TIME)).is_err() {
                return false;
            }
            let mut byte = [0; 1];
            matches!(stream.read(&mut byte), Ok(0))
        };
        gio::spawn_blocking(probe).await.unwrap_or(false)
    }
}

/// Whether something takes connections on this port of 127.0.0.1: the
/// forwarding of a login of its own, once that has logged in. A connection
/// there reaches the desktop for a moment.
pub async fn listens(port: u16) -> bool {
    let probe = move || {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_ok()
    };
    gio::spawn_blocking(probe).await.unwrap_or(false)
}

/// The LogLevels of these stations, as `ssh -G` says them; none where it
/// does not answer (`chain::explain`).
pub async fn log_levels(stations: Vec<String>) -> Vec<Option<String>> {
    let ask = move || {
        stations
            .iter()
            .map(|station| {
                let target = lotse_core::chain::target(station);
                platform::ssh().resolve(&target, None).log_level
            })
            .collect::<Vec<_>>()
    };
    gio::spawn_blocking(ask).await.unwrap_or_default()
}

/// The ssh command that logs in to the gateway and keeps the shared
/// connection, without a shell.
pub fn login_command(
    target: &Target,
    gateway: &Gateway,
    control_dir: &Path,
) -> lotse_core::command::Command {
    let mut command = platform::ssh().command(target, Some(control_dir));
    command.argv.insert(1, "-N".to_owned());
    command.title = gateway.label();
    platform::ssh().keep_on_hangup(command)
}

/// Where connections are not shared: the login to the gateway forwards
/// `listen` to the desktop by itself. None for a desktop that ssh could not
/// take as a host.
pub fn own_login_command(
    target: &Target,
    gateway: &Gateway,
    listen: u16,
    host: &str,
    port: u16,
) -> Option<lotse_core::command::Command> {
    let mut command = platform::ssh().command(target, None);
    command.argv = lotse_core::ssh::own_forwarding(&command.argv, listen, host, port)?;
    command.title = gateway.label();
    Some(platform::ssh().keep_on_hangup(command))
}

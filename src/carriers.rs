// SPDX-License-Identifier: GPL-3.0-or-later
//! The shared connections that carry the tunnels of the overview, without a
//! tab: one per session. If a tab of the session has one already, that is
//! used; otherwise Lotse logs in with ssh -N and asks what ssh asks in a
//! dialog of its own (askpass). A holder (`ssh -O proxy`) keeps the
//! connection while tunnels run on it, also after its last tab has closed,
//! and lets go when Lotse ends. All functions run on the main thread.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use gtk::{gio, glib};
use lotse_core::ssh::{self, Target};
use tokio::io::AsyncReadExt;
use tokio::sync::oneshot;

use crate::i18n::gettext;
use crate::io;
use crate::platform;
use crate::ssh_masters::{self, Found};

/// How long ssh may go without a question before the login counts as hung.
const LOGIN_TIME: Duration = Duration::from_secs(60);
/// How long a shared connection has to answer.
const CHECK_TIME: Duration = Duration::from_secs(10);
/// What is read of what ssh says.
const MAX_SAID: usize = 64 * 1024;

/// A connection of a session that Lotse holds for its tunnels.
struct Carrier {
    path: PathBuf,
    /// In `ssh_masters`, so that the connection is not ended while it is held.
    master: u64,
    /// Ends the holder.
    stop: Option<oneshot::Sender<()>>,
}

thread_local! {
    static CARRIERS: RefCell<BTreeMap<String, Carrier>> = RefCell::default();
    /// Sessions whose connection is being made; others wait for it.
    static STARTING: RefCell<BTreeSet<String>> = RefCell::default();
    /// Logins that the user stopped, by session.
    static STOPPED: RefCell<BTreeSet<String>> = RefCell::default();
}

/// The control path of the connection that a session's tunnels use, if
/// Lotse holds one.
pub fn path(session: &str) -> Option<PathBuf> {
    CARRIERS.with_borrow(|c| c.get(session).map(|c| c.path.clone()))
}

/// Whether Lotse is logging in for this session.
pub fn is_starting(session: &str) -> bool {
    STARTING.with_borrow(|s| s.contains(session))
}

/// Stops the login of a session that is going on.
pub fn stop_login(session: &str) {
    if is_starting(session) {
        STOPPED.with_borrow_mut(|s| s.insert(session.to_owned()));
    }
}

/// The shared connection of a session for its tunnels: the one that is
/// held, else one that a tab made, else a new one. Then it is held until
/// `release`.
/// `given_up` tells whether the caller does not want it any more; it is
/// asked after waiting for another login, so that a stopped tunnel does
/// not log in by itself.
pub async fn hold(session: &str, given_up: impl Fn() -> bool) -> Result<PathBuf, String> {
    // One login at a time for a session; the next one may find it done.
    while is_starting(session) {
        glib::timeout_future(Duration::from_millis(50)).await;
    }
    if given_up() {
        return Err(gettext("Stopped."));
    }
    if let Some(path) = path(session) {
        return Ok(path);
    }
    STARTING.with_borrow_mut(|s| s.insert(session.to_owned()));
    STOPPED.with_borrow_mut(|s| s.remove(session));
    // From here on no master ends that this one might use.
    let master = ssh_masters::add();
    // One that is about to end would take the tunnels with it.
    ssh_masters::wait_until_idle().await;
    let made = connect(session).await;
    STARTING.with_borrow_mut(|s| s.remove(session));
    let stopped = STOPPED.with_borrow_mut(|s| s.remove(session));
    let (path, holder) = match made {
        Ok(made) if !stopped => made,
        Ok((path, holder)) => {
            drop(holder);
            ssh_masters::resolved(master, Found::Path(path));
            ssh_masters::closed(master);
            return Err(gettext("Stopped."));
        }
        Err(reason) => {
            ssh_masters::resolved(master, Found::NotShared);
            return Err(reason);
        }
    };
    ssh_masters::resolved(master, Found::Path(path.clone()));
    let (stop, stopped) = oneshot::channel();
    let watched = path.clone();
    let name = session.to_owned();
    // The holder ends: the connection has gone, or it was let go.
    glib::spawn_future_local(async move {
        let _ = io::run(holder.run(stopped)).await;
        let ended = CARRIERS.with_borrow_mut(|carriers| {
            let same = carriers.get(&name).is_some_and(|c| c.path == watched);
            same.then(|| carriers.remove(&name)).flatten()
        });
        if let Some(carrier) = ended {
            crate::forwards::lost(&carrier.path);
            ssh_masters::closed(carrier.master);
        }
    });
    CARRIERS.with_borrow_mut(|carriers| {
        carriers.insert(
            session.to_owned(),
            Carrier {
                path: path.clone(),
                master,
                stop: Some(stop),
            },
        );
    });
    Ok(path)
}

/// Lets go of the connection of a session; it ends unless a tab uses it.
pub fn release(session: &str) {
    let Some(mut carrier) = CARRIERS.with_borrow_mut(|c| c.remove(session)) else {
        return;
    };
    if let Some(stop) = carrier.stop.take() {
        let _ = stop.send(());
    }
    ssh_masters::closed(carrier.master);
}

/// Lotse ends: the holders go, the masters are ended with all others.
pub fn forget_all() {
    end_all_own();
    for (_, mut carrier) in CARRIERS.take() {
        if let Some(stop) = carrier.stop.take() {
            let _ = stop.send(());
        }
    }
    STOPPED.with_borrow_mut(|s| s.extend(STARTING.with_borrow(Clone::clone)));
}

thread_local! {
    /// Where connections cannot be shared (Windows): the ssh of each tunnel
    /// that runs by itself, by the name it is known by in `forwards`.
    static OWN: RefCell<BTreeMap<PathBuf, oneshot::Sender<()>>> = RefCell::default();
}

/// The name of a tunnel that runs in an ssh of its own: no path of a
/// socket, only a key that no control path can be.
fn own_name(pid: u32) -> PathBuf {
    PathBuf::from(format!("lotse-tunnel:{pid}"))
}

/// Ends the ssh of a tunnel that runs by itself. Whether it was one.
pub fn end_own(name: &Path) -> bool {
    let Some(stop) = OWN.with_borrow_mut(|own| own.remove(name)) else {
        return false;
    };
    let _ = stop.send(());
    true
}

/// Lotse ends: the tunnels that run by themselves end with it.
fn end_all_own() {
    for (_, stop) in OWN.take() {
        let _ = stop.send(());
    }
}

/// Where connections cannot be shared (Windows): starts a tunnel in an ssh
/// of its own (`ssh -N` with the forwarding), which logs in by itself and
/// asks what ssh asks. Returns the name that `forwards` knows it by once
/// ssh has logged in and kept the forwarding; it runs until `end_own` or
/// until ssh ends, which `forwards::lost` hears of.
pub async fn own_tunnel(
    session: &str,
    tunnel: &lotse_core::tunnels::Tunnel,
    given_up: impl Fn() -> bool,
) -> Result<PathBuf, String> {
    let target = Target::alias(session);
    let asked = target.clone();
    let resolved = gio::spawn_blocking(move || platform::ssh().resolve(&asked, None))
        .await
        .unwrap_or_default();
    let mut stations = resolved.jumps;
    stations.push(session.to_owned());
    let way = stations.clone();
    let mut command = platform::ssh().command(&target, None);
    // Ends at once if the forwarding cannot be made; says when it has
    // logged in.
    let options = [
        "-N",
        "-o",
        "ExitOnForwardFailure=yes",
        "-o",
        "LogLevel=VERBOSE",
        tunnel.kind.flag(),
    ];
    let mut inserted: Vec<String> = options.map(str::to_owned).to_vec();
    inserted.push(tunnel.spec());
    command.argv.splice(1..1, inserted);
    if let Some(socket) = crate::askpass::serving() {
        command
            .env
            .extend(crate::askpass::environment(&socket, &askpass_program()));
    }
    let (program, args) = command
        .argv
        .split_first()
        .ok_or_else(|| gettext("internal error"))?;
    let mut process = tokio::process::Command::new(program);
    process
        .args(args)
        .envs(command.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    io::apart(&mut process);
    let (stop, stopped) = oneshot::channel::<()>();
    let (up, came_up) = oneshot::channel::<Result<u32, String>>();
    let name_of = session.to_owned();
    // The process lives in this task until it ends or is stopped.
    let ran = io::start(async move {
        let mut child = match process.spawn() {
            Ok(child) => child,
            Err(error) => {
                let _ = up.send(Err(error.to_string()));
                return;
            }
        };
        let pid = child.id().unwrap_or_default();
        let registered = crate::askpass::Registered::new(
            pid,
            crate::askpass::Purpose::Tunnels,
            &name_of,
            stations,
        );
        let mut errors = child.stderr.take();
        let mut said = Vec::new();
        let mut buffer = [0u8; 4096];
        let mut up = Some(up);
        let mut stopped = stopped;
        // Once logged in: a moment in which a forwarding that fails ends it.
        let mut settled: Option<tokio::time::Instant> = None;
        let mut tick = tokio::time::interval(Duration::from_millis(200));
        loop {
            tokio::select! {
                _ = child.wait() => break,
                read = async {
                    match errors.as_mut() {
                        Some(errors) => errors.read(&mut buffer).await,
                        None => std::future::pending().await,
                    }
                } => match read {
                    Ok(0) | Err(_) => errors = None,
                    Ok(count) if up.is_some() => {
                        let room = MAX_SAID.saturating_sub(said.len());
                        said.extend_from_slice(&buffer[..count.min(room)]);
                        if settled.is_none() && logged_in(&said) {
                            settled = Some(tokio::time::Instant::now() + Duration::from_secs(1));
                        }
                    }
                    // What it says later is dropped.
                    Ok(_) => {}
                },
                _ = &mut stopped => {
                    let _ = child.kill().await;
                    break;
                }
                _ = tick.tick() => {
                    if up.is_none() {
                        continue;
                    }
                    if registered.cancelled() {
                        let _ = child.kill().await;
                        if let Some(up) = up.take() {
                            let _ = up.send(Err(String::new()));
                        }
                        break;
                    }
                    if registered.idle() > LOGIN_TIME && settled.is_none() {
                        let _ = child.kill().await;
                        if let Some(up) = up.take() {
                            let _ = up.send(Err(gettext("No answer in time.")));
                        }
                        break;
                    }
                    if settled.is_some_and(|at| tokio::time::Instant::now() >= at) {
                        if let Some(up) = up.take() {
                            let _ = up.send(Ok(pid));
                        }
                    }
                }
            }
        }
        let _ = child.wait().await;
        if let Some(up) = up.take() {
            let said = String::from_utf8_lossy(&said);
            let _ = up.send(Err(failure_lines(&said)));
        }
    });
    let ran = ran.ok_or_else(|| gettext("internal error"))?;
    let given = came_up
        .await
        .unwrap_or_else(|_| Err(gettext("internal error")));
    let pid = match given {
        Ok(pid) => pid,
        Err(said) if said.is_empty() => {
            return Err(gettext("The login to {name} was cancelled.").replace("{name}", session));
        }
        Err(said) => {
            let levels = crate::gateway_link::log_levels(way[1..].to_vec()).await;
            return Err(lotse_core::tunnels::login_failure(&way, &said, &levels));
        }
    };
    let name = own_name(pid);
    if given_up() {
        let _ = stop.send(());
        return Err(gettext("Stopped."));
    }
    OWN.with_borrow_mut(|own| own.insert(name.clone(), stop));
    let watched = name.clone();
    glib::spawn_future_local(async move {
        let _ = ran.await;
        // Ended by itself, or by `end_own`, which took it out before.
        if OWN.with_borrow_mut(|own| own.remove(&watched)).is_some() {
            crate::forwards::lost(&watched);
        }
    });
    Ok(name)
}

/// Whether what ssh said with LogLevel VERBOSE tells that it has logged in.
fn logged_in(said: &[u8]) -> bool {
    String::from_utf8_lossy(said)
        .lines()
        .any(|line| line.starts_with("Authenticated to "))
}

/// What ssh said about a failure, without the lines that LogLevel VERBOSE
/// adds while all goes well.
fn failure_lines(said: &str) -> String {
    let chatter = [
        "Authenticated to ",
        "Authenticating to ",
        "Connecting to ",
        "Connection established",
        "Server host key: ",
        "Host '",
        "Local connections to ",
        "Remote connections from ",
        "Will attempt key: ",
        "Offering public key: ",
        "Server accepts key: ",
        "Authentications that can continue: ",
        "Next authentication method: ",
        "Authentication succeeded",
        "Requesting no-more-sessions",
        "Entering interactive session",
        "Transferred: ",
        "Bytes per second: ",
        "Exit status ",
        "Remote: ",
    ];
    said.lines()
        .filter(|line| !chatter.iter().any(|start| line.starts_with(start)))
        .filter(|line| !line.starts_with("debug"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The holder of a connection, until it is run.
struct Holder(tokio::process::Command);

impl Holder {
    fn new(path: &Path) -> Option<Self> {
        let argv = platform::ssh().holder_command(path)?;
        let (program, args) = argv.split_first()?;
        let mut command = tokio::process::Command::new(program);
        command
            .args(args)
            // Its input stays open as long as Lotse holds it.
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        io::apart(&mut command);
        Some(Self(command))
    }

    /// Runs until it ends by itself or is told to.
    async fn run(mut self, stop: oneshot::Receiver<()>) {
        let Ok(mut child) = self.0.spawn() else {
            return;
        };
        // Waiting would close its input, which is what keeps it.
        let _input = child.stdin.take();
        tokio::select! {
            _ = child.wait() => {}
            _ = stop => {
                let _ = child.kill().await;
            }
        }
    }
}

/// This program as the askpass helper of ssh.
pub fn askpass_program() -> String {
    #[cfg(test)]
    if let Some(path) = std::env::var_os("LOTSE_TEST_WORKER") {
        return path.to_string_lossy().into_owned();
    }
    let own = platform::paths().own_program();
    crate::helpers::askpass_program(&own.to_string_lossy())
}

/// The target of a session, with its jump hosts, the control path, and
/// whether a connection stands there already.
async fn connect(session: &str) -> Result<(PathBuf, Holder), String> {
    let dir = gio::spawn_blocking(|| ssh::prepare(platform::ssh()))
        .await
        .unwrap_or_else(|_| Err(gettext("internal error")))?
        .ok_or_else(|| gettext("Connections cannot be shared here."))?;
    let mut target = Target::alias(session);
    let (asked, at) = (target.clone(), dir.clone());
    let resolved = gio::spawn_blocking(move || platform::ssh().resolve(&asked, Some(&at)))
        .await
        .unwrap_or_default();
    let jumps = resolved.jumps.clone();
    let mut path = resolved.control_path;
    // Jump hosts of the configuration go the way that tabs take them, so
    // that tabs and tunnels share the connection (see `open_shared`).
    if !jumps.is_empty() && lotse_core::chain::first_wrong(&jumps).is_none() {
        target.jump = Some(lotse_core::chain::join(&jumps));
        let (asked, at) = (target.clone(), dir.clone());
        let answer = gio::spawn_blocking(move || platform::ssh().resolve(&asked, Some(&at)))
            .await
            .unwrap_or_default();
        if answer.endpoint.is_some() {
            path = answer.control_path;
        }
    }
    let path = path.ok_or_else(|| {
        gettext("The SSH session {name} cannot be found.").replace("{name}", session)
    })?;
    let holder = || Holder::new(&path).ok_or_else(|| gettext("internal error"));
    if alive(&path).await {
        return Ok((path.clone(), holder()?));
    }
    let at = dir.clone();
    let (socket, listener) = gio::spawn_blocking(move || crate::askpass::bind(&at))
        .await
        .unwrap_or_else(|_| Err(gettext("internal error")))?;
    crate::askpass::serve_on(listener);
    let mut stations = jumps;
    stations.push(session.to_owned());
    // What the stations of the way say, in a file of the user beside the
    // shared connections, for as long as the login takes.
    let errors = said_file(&dir);
    let made = {
        let errors = errors.clone();
        gio::spawn_blocking(move || {
            // One that an earlier run of the same number left.
            let _ = std::fs::remove_file(&errors);
            lotse_core::files::create_new(&errors, lotse_core::files::Access::PRIVATE)
        })
        .await
    };
    if !matches!(made, Ok(Ok(_))) {
        return Err(gettext("internal error"));
    }
    let mut command = platform::ssh().background_command(&target, Some(&dir), &errors);
    command.argv.insert(1, "-N".to_owned());
    command
        .env
        .extend(crate::askpass::environment(&socket, &askpass_program()));
    let said = log_in(session, command, stations.clone()).await;
    let stations_said = gio::spawn_blocking(move || {
        let text = std::fs::read(&errors).unwrap_or_default();
        let _ = std::fs::remove_file(&errors);
        String::from_utf8_lossy(&text).into_owned()
    })
    .await
    .unwrap_or_default();
    let said = said.map_err(|said| match said.is_empty() {
        true => said,
        false => format!("{stations_said}{said}"),
    });
    if let Err(said) = said {
        if said.is_empty() {
            return Err(gettext("The login to {name} was cancelled.").replace("{name}", session));
        }
        let levels = crate::gateway_link::log_levels(stations[1..].to_vec()).await;
        return Err(lotse_core::tunnels::login_failure(
            &stations, &said, &levels,
        ));
    }
    if !alive(&path).await {
        return Err(gettext("The connection to {name} did not stand.").replace("{name}", session));
    }
    Ok((path.clone(), holder()?))
}

/// Ends ssh and everything it started in its group (the ssh of its jump
/// hosts, the helpers that ask). Its process is not waited for before, so
/// its number cannot be another's yet.
async fn end_all(child: &mut tokio::process::Child, pid: u32) {
    #[cfg(unix)]
    if let Ok(group) = i32::try_from(pid) {
        if group > 1 {
            // SAFETY: kill has no preconditions; the group is the one of
            // this child, made with process_group(0) and not reaped yet.
            unsafe {
                libc::kill(-group, libc::SIGKILL);
            }
        }
    }
    // Windows has no groups of this kind; connections are not shared there,
    // so no login of this kind runs.
    #[cfg(not(unix))]
    let _ = pid;
    let _ = child.kill().await;
}

/// A new name for what the stations of a way say.
fn said_file(dir: &Path) -> PathBuf {
    thread_local! {
        static COUNT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    let count = COUNT.get() + 1;
    COUNT.set(count);
    let parent = dir.parent().unwrap_or(dir);
    let name = crate::askpass::SAID_NAME;
    parent.join(format!("{name}{}-{count}", std::process::id()))
}

async fn alive(path: &Path) -> bool {
    match platform::ssh().check_command(path) {
        Some(argv) => io::run(io::succeeds(argv, CHECK_TIME))
            .await
            .unwrap_or(false),
        None => false,
    }
}

/// Runs ssh -N until it has logged in and moved its connection into the
/// background. What it said if it failed; empty if a question was cancelled.
async fn log_in(
    session: &str,
    command: lotse_core::command::Command,
    stations: Vec<String>,
) -> Result<(), String> {
    let (program, args) = command
        .argv
        .split_first()
        .ok_or_else(|| gettext("internal error"))?;
    let mut process = tokio::process::Command::new(program);
    process
        .args(args)
        .envs(command.env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    io::apart(&mut process);
    let name = session.to_owned();
    let (cancel, cancelled) = oneshot::channel::<()>();
    let finished = std::rc::Rc::new(std::cell::Cell::new(false));
    // The user may stop it from the overview.
    glib::timeout_add_local(Duration::from_millis(100), {
        let mut cancel = Some(cancel);
        let finished = finished.clone();
        move || {
            if finished.get() {
                return glib::ControlFlow::Break;
            }
            if STOPPED.with_borrow(|s| s.contains(&name)) {
                if let Some(cancel) = cancel.take() {
                    let _ = cancel.send(());
                }
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        }
    });
    let session = session.to_owned();
    let ran = io::run(async move {
        let mut child = process.spawn().map_err(|error| error.to_string())?;
        let pid = child.id().unwrap_or_default();
        let registered = crate::askpass::Registered::new(
            pid,
            crate::askpass::Purpose::Tunnels,
            &session,
            stations,
        );
        let mut errors = child.stderr.take();
        let mut said = Vec::new();
        let mut buffer = [0u8; 4096];
        let mut cancelled = cancelled;
        // Not made anew with every line of its error output.
        let mut tick = tokio::time::interval(Duration::from_millis(200));
        let status = loop {
            tokio::select! {
                status = child.wait() => break status.ok(),
                read = async {
                    match errors.as_mut() {
                        Some(errors) => errors.read(&mut buffer).await,
                        None => std::future::pending().await,
                    }
                } => match read {
                    Ok(0) | Err(_) => errors = None,
                    Ok(count) => {
                        let room = MAX_SAID.saturating_sub(said.len());
                        said.extend_from_slice(&buffer[..count.min(room)]);
                    }
                },
                _ = &mut cancelled => {
                    end_all(&mut child, pid).await;
                    return Err(String::new());
                }
                _ = tick.tick() => {
                    // A cancelled question ends the login, with the ssh of
                    // its jump hosts, before its helper answers: else ssh
                    // would go on with an empty answer and ask again.
                    if registered.cancelled() {
                        end_all(&mut child, pid).await;
                        return Err(String::new());
                    }
                    if registered.idle() > LOGIN_TIME {
                        end_all(&mut child, pid).await;
                        return Err(gettext("No answer in time."));
                    }
                }
            }
        };
        // What it said last, without waiting for the programs that it left
        // in the background and that still hold its error output.
        if let Some(errors) = errors.as_mut() {
            let rest = tokio::time::timeout(Duration::from_millis(200), async {
                while let Ok(count) = errors.read(&mut buffer).await {
                    if count == 0 || said.len() >= MAX_SAID {
                        break;
                    }
                    said.extend_from_slice(&buffer[..count]);
                }
            });
            let _ = rest.await;
        }
        let said = String::from_utf8_lossy(&said).into_owned();
        match status {
            Some(status) if status.success() => Ok(()),
            // A host key that was not trusted says so itself.
            _ if registered.cancelled() && !said.contains("Host key verification failed") => {
                Err(String::new())
            }
            _ => Err(said),
        }
    })
    .await;
    finished.set(true);
    ran.unwrap_or_else(|| Err(gettext("internal error")))
}

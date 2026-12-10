// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunnels of this process: which ones run on which shared connection,
//! which ones the user saved for a session, and what became of those that the
//! overview started. All functions run on the main thread; ssh is asked on
//! the runtime.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use gtk::{gio, glib};
use lotse_core::ssh::Target;
use lotse_core::tunnels::{self, Change, Kind, Saved, Tunnel};

use crate::i18n::gettext;
use crate::io::{self, Failure};
use crate::platform;

/// A shared connection that takes longer to answer is not waited for.
const TIME: Duration = Duration::from_secs(10);

#[derive(Default)]
struct State {
    /// By the control path of the connection.
    active: BTreeMap<PathBuf, Vec<Tunnel>>,
    /// Being started or ended; nothing else happens to them meanwhile.
    busy: Vec<(PathBuf, Tunnel)>,
    /// Counts up whenever a connection is forgotten, so that an answer that
    /// comes late is not taken for the next connection on the same path.
    generation: BTreeMap<PathBuf, u64>,
    /// How often in a row a connection did not answer.
    silent: BTreeMap<PathBuf, u32>,
    /// Connections and sessions whose automatic tunnels were tried.
    tried: BTreeSet<(PathBuf, String)>,
    saved: Vec<Saved>,
    loaded: bool,
    /// Set if the file is unusable; it is not overwritten then.
    problem: Option<String>,
    /// Why the last change was not written, although the file is usable.
    refused: Option<String>,
    saving: bool,
    /// Changes that are not in the file yet.
    pending: Vec<Change>,
    /// Entries of the file that were left out, with their lines.
    notes: Vec<String>,
    /// The sessions whose tunnels run on a connection.
    sessions: BTreeMap<PathBuf, BTreeSet<String>>,
    /// Tunnels that the overview started and that run on the connection
    /// that Lotse holds for their session.
    held: BTreeSet<(String, Tunnel)>,
    /// Tunnels that are being started for the overview.
    starting: BTreeSet<(String, Tunnel)>,
    /// Of those, the ones that the user stopped meanwhile.
    stopped: BTreeSet<(String, Tunnel)>,
    /// Sessions whose jump hosts ssh is being asked for.
    learning: BTreeSet<String>,
    /// Why a tunnel of the overview did not start, or why it ended.
    failed: BTreeMap<(String, Tunnel), String>,
    /// The jump hosts of sessions, once ssh said them.
    jumps: BTreeMap<String, Vec<String>>,
    /// Counts up with every change that the overview shows.
    version: u64,
}

/// What became of a tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Run {
    Stopped,
    Starting,
    Running,
    Failed(String),
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// Reads the saved tunnels. The first call does, and with `again` every call.
pub async fn load(again: bool) {
    if STATE.with_borrow(|s| s.loaded) && !again {
        return;
    }
    let dir = glib::user_config_dir();
    let loaded = gio::spawn_blocking(move || tunnels::load_all(&dir)).await;
    STATE.with_borrow_mut(|state| {
        state.loaded = true;
        // Changes on their way to the file are in it soon; the write reads it
        // again, and what was read here may be older than that.
        if state.saving || !state.pending.is_empty() {
            return;
        }
        match loaded {
            Ok(Ok(loaded)) => {
                state.saved = loaded.saved;
                state.notes = loaded.problems;
                state.problem = None;
                changed(state);
            }
            Ok(Err(problem)) => state.problem = Some(problem),
            Err(_) => state.problem = Some(gettext("The file could not be read.")),
        }
    });
}

/// Why nothing can be saved, if so.
pub fn problem() -> Option<String> {
    STATE.with_borrow_mut(|s| s.refused.take().or_else(|| s.problem.clone()))
}

/// Entries of the file that are not used, each with file and line.
pub fn notes() -> Vec<String> {
    STATE.with_borrow(|s| s.notes.clone())
}

/// The tunnels that run on a connection.
pub fn active(path: &Path) -> Vec<Tunnel> {
    STATE.with_borrow(|s| s.active.get(path).cloned().unwrap_or_default())
}

/// The tunnels saved for a session.
pub fn saved(session: &str) -> Vec<Saved> {
    STATE.with_borrow(|s| {
        let own = s.saved.iter().filter(|saved| saved.session == session);
        own.cloned().collect()
    })
}

/// All saved tunnels, in the order of the file.
pub fn all_saved() -> Vec<Saved> {
    STATE.with_borrow(|s| s.saved.clone())
}

/// Counts up with every change of the saved tunnels and of what runs.
pub fn version() -> u64 {
    STATE.with_borrow(|s| s.version)
}

fn changed(state: &mut State) {
    state.version += 1;
}

/// Keeps a tunnel: in the place of `was` if that is given and there, else
/// as a new one. False if the file cannot be written, or if another saved
/// tunnel is the same.
pub fn put(was: Option<(&str, &Tunnel)>, now: Saved) -> bool {
    let plain = |name: &str| !name.is_empty() && !name.contains(char::is_control);
    let done = STATE.with_borrow_mut(|state| {
        if !state.loaded || state.problem.is_some() || !plain(&now.session) {
            return false;
        }
        let (session, tunnel) = was.unwrap_or((&now.session, &now.tunnel));
        let place = state.saved.iter().position(|s| s.is(session, tunnel));
        let other = state
            .saved
            .iter()
            .position(|s| s.is(&now.session, &now.tunnel));
        match (place, other) {
            // A new one that is kept already: not over the one there.
            (Some(_), _) if was.is_none() => return false,
            (Some(place), Some(other)) if place != other => return false,
            (Some(place), _) | (None, Some(place)) => state.saved[place] = now.clone(),
            (None, None) => state.saved.push(now.clone()),
        }
        state.pending.push(Change {
            session: session.to_owned(),
            tunnel: tunnel.clone(),
            keep: Some(now.clone()),
        });
        changed(state);
        true
    });
    if done {
        write();
    }
    done
}

/// Whether a tunnel is kept for a session.
pub fn is_saved(session: &str, tunnel: &Tunnel) -> bool {
    STATE.with_borrow(|state| state.saved.iter().any(|s| s.is(session, tunnel)))
}

/// Forgets a saved tunnel. False if the file cannot be written.
pub fn forget_saved(session: &str, tunnel: &Tunnel) -> bool {
    let done = STATE.with_borrow_mut(|state| {
        if !state.loaded || state.problem.is_some() {
            return false;
        }
        state.saved.retain(|s| !s.is(session, tunnel));
        state.pending.push(Change::forget(session, tunnel));
        changed(state);
        true
    });
    if done {
        write();
    }
    done
}

/// Writes the changes into the file as it is at that moment, one write at a
/// time. What somebody else changed in the file meanwhile stays, and is taken
/// over from there.
fn write() {
    if STATE.with_borrow_mut(|s| std::mem::replace(&mut s.saving, true)) {
        return;
    }
    glib::spawn_future_local(async {
        loop {
            let changes = STATE.with_borrow_mut(|state| {
                // A file that turned out to be unusable meanwhile stays as it is.
                let changes = std::mem::take(&mut state.pending);
                state.problem.is_none().then_some(changes)
            });
            let Some(changes) = changes.filter(|changes| !changes.is_empty()) else {
                break;
            };
            let dir = glib::user_config_dir();
            let written = gio::spawn_blocking(move || {
                let written = tunnels::change(&dir, &changes);
                // The changes are not in the file: what it holds counts again,
                // if that can be told.
                let fallback = written.is_err().then(|| tunnels::load_all(&dir).ok());
                (written, fallback.flatten())
            });
            let (written, fallback) = match written.await {
                Ok((written, fallback)) => (Ok(written), fallback),
                Err(_) => (Err(()), None),
            };
            let readable = fallback.is_some();
            STATE.with_borrow_mut(|state| {
                if let Some(loaded) = fallback {
                    state.saved = loaded.saved;
                    state.notes = loaded.problems;
                    // Nothing that was asked for meanwhile is written either.
                    state.pending.clear();
                }
            });
            STATE.with_borrow_mut(changed);
            STATE.with_borrow_mut(|state| match written {
                // Unless more was changed meanwhile, the file is what counts.
                Ok(Ok(loaded)) if state.pending.is_empty() => {
                    state.saved = loaded.saved;
                    state.notes = loaded.problems;
                }
                Ok(Ok(_)) => {}
                // The file is as it was and can be used: only this change is
                // said to be refused.
                Ok(Err(text)) if readable => state.refused = Some(text),
                // Otherwise every change is refused until the file was read
                // again ("Refresh").
                Ok(Err(text)) => state.problem = Some(text),
                Err(_) => state.problem = Some(gettext("The file could not be written.")),
            });
            if STATE.with_borrow(|s| s.pending.is_empty()) {
                break;
            }
        }
        STATE.with_borrow_mut(|s| s.saving = false);
    });
}

/// Waits until the file holds what was changed, or it is clear that it will
/// not.
pub async fn settled() {
    while STATE.with_borrow(|s| s.saving) {
        glib::timeout_future(Duration::from_millis(20)).await;
    }
}

fn reason(failure: Failure) -> String {
    match failure {
        Failure::Start => gettext("ssh could not be started."),
        Failure::Time => gettext("The connection did not answer in time."),
        Failure::Said(text) if text.is_empty() => gettext("The connection refused."),
        Failure::Said(text) => text,
    }
}

/// Marks a tunnel as being worked on, until dropped.
struct Busy(PathBuf, Tunnel);

impl Busy {
    fn take(path: &Path, tunnel: &Tunnel) -> Option<Self> {
        STATE.with_borrow_mut(|state| {
            let taken = state
                .busy
                .iter()
                .any(|(p, t)| p == path && t.collides(tunnel));
            if taken {
                return None;
            }
            state.busy.push((path.to_owned(), tunnel.clone()));
            Some(Self(path.to_owned(), tunnel.clone()))
        })
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        STATE.with_borrow_mut(|state| state.busy.retain(|(p, t)| *p != self.0 || *t != self.1));
    }
}

async fn ask(path: &Path, tunnel: &Tunnel, start: bool) -> Result<(), String> {
    let argv = platform::ssh().tunnel_command(path, tunnel, start);
    let argv = argv.ok_or_else(|| gettext("This connection is not shared."))?;
    match io::run(io::answer(argv, TIME)).await {
        Some(Ok(())) => Ok(()),
        Some(Err(failure)) => Err(reason(failure)),
        None => Err(gettext("ssh could not be started.")),
    }
}

fn generation(path: &Path) -> u64 {
    STATE.with_borrow(|s| s.generation.get(path).copied().unwrap_or(0))
}

/// Starts a tunnel on a shared connection.
pub async fn start(path: &Path, tunnel: &Tunnel) -> Result<(), String> {
    let used = gettext("Another tunnel of this connection uses this port already.");
    if active(path).iter().any(|other| other.collides(tunnel)) {
        return Err(used);
    }
    let _busy = Busy::take(path, tunnel).ok_or(used)?;
    let before = generation(path);
    let argv = platform::ssh().tunnel_command(path, tunnel, true);
    let argv = argv.ok_or_else(|| gettext("This connection is not shared."))?;
    match io::run(io::answer(argv, TIME)).await {
        Some(Ok(())) => {}
        Some(Err(Failure::Time)) => {
            // The connection may still start it later; it is told not to.
            let _ = ask(path, tunnel, false).await;
            return Err(reason(Failure::Time));
        }
        Some(Err(failure)) => return Err(reason(failure)),
        None => return Err(gettext("ssh could not be started.")),
    }
    if generation(path) != before {
        // It ended meanwhile, and the tunnel with it.
        return Err(gettext("The connection has ended."));
    }
    STATE.with_borrow_mut(|state| {
        state
            .active
            .entry(path.to_owned())
            .or_default()
            .push(tunnel.clone());
        changed(state);
    });
    Ok(())
}

/// Ends a tunnel.
pub async fn stop(path: &Path, tunnel: &Tunnel) -> Result<(), String> {
    let busy = gettext("This tunnel is being started or ended.");
    let _busy = Busy::take(path, tunnel).ok_or(busy)?;
    // A tunnel in an ssh of its own ends with it.
    if crate::carriers::end_own(path) {
        forget(path);
        return Ok(());
    }
    if let Err(reason) = ask(path, tunnel, false).await {
        // If the connection is gone, so is the tunnel.
        let check = platform::ssh().check_command(path);
        let alive = match check {
            Some(argv) => io::run(io::succeeds(argv, TIME)).await.unwrap_or(false),
            None => false,
        };
        if alive {
            return Err(reason);
        }
        forget(path);
        return Ok(());
    }
    STATE.with_borrow_mut(|state| {
        if let Some(list) = state.active.get_mut(path) {
            list.retain(|other| other != tunnel);
        }
        changed(state);
    });
    Ok(())
}

/// The connection is gone, and its tunnels with it. Those that the
/// overview started are said to have ended.
pub fn forget(path: &Path) {
    STATE.with_borrow_mut(|state| {
        let ran = state.active.remove(path).unwrap_or_default();
        let sessions = state.sessions.remove(path).unwrap_or_default();
        let ended: Vec<(String, Tunnel)> = state
            .held
            .iter()
            .filter(|(session, tunnel)| sessions.contains(session) && ran.contains(tunnel))
            .cloned()
            .collect();
        for key in ended {
            state.held.remove(&key);
            state
                .failed
                .insert(key, gettext("The connection has ended."));
        }
        state.silent.remove(path);
        state.tried.retain(|(tried, _)| tried != path);
        *state.generation.entry(path.to_owned()).or_default() += 1;
        changed(state);
    });
}

/// The connection that Lotse held for tunnels has gone by itself.
pub fn lost(path: &Path) {
    forget(path);
}

/// Where a tunnel of a session runs.
fn running_on(state: &State, session: &str, tunnel: &Tunnel) -> Vec<PathBuf> {
    state
        .active
        .iter()
        .filter(|(path, list)| {
            list.contains(tunnel)
                && state
                    .sessions
                    .get(*path)
                    .is_some_and(|s| s.contains(session))
        })
        .map(|(path, _)| path.clone())
        .collect()
}

/// What became of a saved tunnel.
pub fn run(session: &str, tunnel: &Tunnel) -> Run {
    STATE.with_borrow(|state| {
        let key = (session.to_owned(), tunnel.clone());
        if state.starting.contains(&key) {
            Run::Starting
        } else if !running_on(state, session, tunnel).is_empty() {
            Run::Running
        } else if let Some(reason) = state.failed.get(&key) {
            Run::Failed(reason.clone())
        } else {
            Run::Stopped
        }
    })
}

/// Whether the overview started tunnels of a session that still run.
fn holds_any(state: &State, session: &str) -> bool {
    state.held.iter().any(|(s, _)| s == session)
}

/// Starts a saved tunnel without a tab: on the connection of a tab of its
/// session, or on one that Lotse makes (`carriers`). Asks what ssh asks.
pub async fn start_saved(session: &str, tunnel: &Tunnel) -> Result<(), String> {
    let key = (session.to_owned(), tunnel.clone());
    let busy = STATE.with_borrow_mut(|state| {
        if state.starting.contains(&key) || !running_on(state, session, tunnel).is_empty() {
            return true;
        }
        state.starting.insert(key.clone());
        state.failed.remove(&key);
        changed(state);
        false
    });
    if busy {
        return Ok(());
    }
    // Stopped by the user while it was being started: no failure.
    let stopped = || STATE.with_borrow(|state| state.stopped.contains(&key));
    let started = async {
        if tunnel.kind != Kind::Remote {
            if let Some(reason) = port_in_use(tunnel).await {
                return Err(reason);
            }
        }
        if stopped() {
            return Err(String::new());
        }
        // Without shared connections (Windows) the tunnel runs in an ssh of
        // its own, which is its connection.
        if platform::ssh().sharing().is_err() {
            let name = crate::carriers::own_tunnel(session, tunnel, stopped).await?;
            STATE.with_borrow_mut(|state| {
                let sessions = state.sessions.entry(name.clone()).or_default();
                sessions.insert(session.to_owned());
                state.active.entry(name).or_default().push(tunnel.clone());
                changed(state);
            });
            return Ok(());
        }
        let path = crate::carriers::hold(session, stopped).await?;
        STATE.with_borrow_mut(|state| {
            let sessions = state.sessions.entry(path.clone()).or_default();
            sessions.insert(session.to_owned());
        });
        if stopped() {
            return Err(String::new());
        }
        if active(&path).contains(tunnel) {
            return Ok(());
        }
        match start(&path, tunnel).await {
            Ok(()) if stopped() => {
                let _ = stop(&path, tunnel).await;
                Err(String::new())
            }
            Ok(()) => Ok(()),
            // Taken meanwhile on this side, or taken or not allowed there.
            Err(said) if lotse_core::gateway::taken(&said) => Err(match tunnel.kind {
                Kind::Remote => {
                    gettext("Port {port} on the server is in use or may not be used: {said}")
                        .replace("{port}", &tunnel.listen.to_string())
                        .replace("{said}", &said)
                }
                _ => port_in_use(tunnel).await.unwrap_or(said),
            }),
            Err(said) => Err(said),
        }
    }
    .await;
    let started = match started {
        Err(_) if stopped() => Err(gettext("Stopped.")),
        other => other,
    };
    STATE.with_borrow_mut(|state| {
        state.starting.remove(&key);
        let stopped = state.stopped.remove(&key);
        match &started {
            Ok(()) => {
                state.held.insert(key.clone());
            }
            Err(_) if stopped => {}
            Err(reason) => {
                state.failed.insert(key.clone(), reason.clone());
            }
        }
        changed(state);
    });
    if started.is_err() && !STATE.with_borrow(|state| holds_any(state, session)) {
        crate::carriers::release(session);
    }
    started
}

/// Ends a tunnel wherever it runs, and lets go of the connection that Lotse
/// held for it when no other tunnel of its session needs that any more.
pub async fn stop_saved(session: &str, tunnel: &Tunnel) -> Result<(), String> {
    let key = (session.to_owned(), tunnel.clone());
    let (starting, others) = STATE.with_borrow_mut(|state| {
        let starting = state.starting.contains(&key);
        if starting {
            state.stopped.insert(key.clone());
        }
        // Other tunnels of the session that still want the login.
        let others = state
            .starting
            .iter()
            .any(|other| other.0 == session && !state.stopped.contains(other));
        (starting, others)
    });
    if starting {
        if !others {
            crate::carriers::stop_login(session);
        }
        return Ok(());
    }
    let paths = STATE.with_borrow(|state| running_on(state, session, tunnel));
    for path in paths {
        stop(&path, tunnel).await?;
    }
    STATE.with_borrow_mut(|state| {
        state.held.remove(&key);
        state.failed.remove(&key);
        changed(state);
    });
    if !STATE.with_borrow(|state| holds_any(state, session)) {
        crate::carriers::release(session);
    }
    Ok(())
}

/// Starts the tunnels that the user set to start with Lotse, one after the
/// other, so that their questions come one after the other too. Once per
/// run of the program. Returns those that failed, with the reason.
pub async fn start_on_launch() -> Vec<(Saved, String)> {
    thread_local! {
        static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if DONE.replace(true) {
        return Vec::new();
    }
    // Before the first ssh: where ~/.ssh/config has no Include line, ssh
    // reads the configuration of Lotse (decision 359). The window reports
    // a failure when it reads the settings.
    let config = platform::paths().config();
    let _ = gio::spawn_blocking(move || {
        lotse_core::store::apply_own_config(&config, platform::ssh_config_path)
    })
    .await;
    load(false).await;
    let mut failed = Vec::new();
    for saved in all_saved().into_iter().filter(|saved| saved.on_start) {
        if let Err(reason) = start_saved(&saved.session, &saved.tunnel).await {
            failed.push((saved, reason));
        }
    }
    failed
}

/// The jump hosts that ssh said are asked for again: the configuration may
/// have changed since.
pub fn forget_jumps() {
    STATE.with_borrow_mut(|state| state.jumps.clear());
}

/// The jump hosts of a session, if ssh said them already.
pub fn jumps(session: &str) -> Option<Vec<String>> {
    STATE.with_borrow(|s| s.jumps.get(session).cloned())
}

/// Asks ssh for the jump hosts of a session, once.
pub async fn learn_jumps(session: &str) -> Vec<String> {
    if let Some(known) = jumps(session) {
        return known;
    }
    // Asked already: once is enough, its answer is waited for.
    if !STATE.with_borrow_mut(|state| state.learning.insert(session.to_owned())) {
        while STATE.with_borrow(|state| state.learning.contains(session)) {
            glib::timeout_future(Duration::from_millis(50)).await;
        }
        return jumps(session).unwrap_or_default();
    }
    let target = Target::alias(session);
    let found = gio::spawn_blocking(move || crate::platform::ssh().resolve(&target, None).jumps)
        .await
        .unwrap_or_default();
    STATE.with_borrow_mut(|state| {
        state.learning.remove(session);
        state.jumps.insert(session.to_owned(), found.clone());
        changed(state);
    });
    found
}

/// The title of a saved tunnel: its name, else its way.
pub fn title(saved: &Saved) -> String {
    if saved.name.is_empty() {
        let jumps = jumps(&saved.session).unwrap_or_default();
        saved.tunnel.way(&saved.session, &jumps)
    } else {
        saved.name.clone()
    }
}

/// Whether the port of a tunnel on this side is taken, said for people with
/// the program that holds it where that can be found.
pub async fn port_in_use(tunnel: &Tunnel) -> Option<String> {
    let (port, all) = (tunnel.listen, tunnel.bind_all);
    gio::spawn_blocking(move || port_problem(port, all))
        .await
        .ok()
        .flatten()
}

/// Blocking. One check at a time in this process: two at once on the same
/// port, as the editor and the start of a tunnel may make them, would each
/// find the port taken by the other. A port that no program listens on is
/// tried again for half a second: a process that Lotse starts holds the
/// socket of a check for a moment between fork and exec, longer on a busy
/// machine. So is a port that a child of Lotse holds: before its exec that
/// child is the one found listening (decisions 301, 375, 380).
fn port_problem(port: u16, all: bool) -> Option<String> {
    use std::net::{Ipv4Addr, TcpListener};
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turn = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let address = if all {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    };
    let start = std::time::Instant::now();
    let bound = loop {
        match TcpListener::bind((address, port)) {
            Err(error)
                if error.kind() == std::io::ErrorKind::AddrInUse
                    && start.elapsed() < std::time::Duration::from_millis(500)
                    && port_user(port).is_none_or(|(_, pid)| own_child(pid)) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            other => break other,
        }
    };
    match bound {
        Ok(_) => None,
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => Some(
            match port_user(port) {
                Some((name, pid)) => gettext("Port {port} is in use by {program} (process {pid}).")
                    .replace("{program}", &name)
                    .replace("{pid}", &pid.to_string()),
                None => gettext("Port {port} is in use already."),
            }
            .replace("{port}", &port.to_string()),
        ),
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => Some(
            gettext("Port {port} needs the rights of the administrator.")
                .replace("{port}", &port.to_string()),
        ),
        Err(_) => None,
    }
}

/// Whether a process was started by this one. Blocking.
fn own_child(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|stat| parent_in_stat(&stat))
        == Some(std::process::id())
}

/// The parent process in a line of /proc/PID/stat: the second field after
/// the name, which is in parentheses and may hold any character.
fn parent_in_stat(stat: &str) -> Option<u32> {
    let (_, rest) = stat.rsplit_once(')')?;
    rest.split_whitespace().nth(1)?.parse().ok()
}

/// The program that listens on a port, with its process, if it is one of
/// this user. Blocking.
pub fn port_user(port: u16) -> Option<(String, u32)> {
    let mut inodes = Vec::new();
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        let text = std::fs::read_to_string(table).unwrap_or_default();
        inodes.extend(tunnels::listening_inodes(&text, port));
    }
    if inodes.is_empty() {
        return None;
    }
    let wanted: Vec<String> = inodes.iter().map(|i| format!("socket:[{i}]")).collect();
    for process in std::fs::read_dir("/proc").ok()?.flatten() {
        let Some(pid) = process
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(fds) = std::fs::read_dir(process.path().join("fd")) else {
            continue;
        };
        let holds = fds.flatten().any(|fd| {
            std::fs::read_link(fd.path())
                .is_ok_and(|link| wanted.iter().any(|w| link.as_os_str() == w.as_str()))
        });
        if holds {
            let name = std::fs::read_to_string(process.path().join("comm")).unwrap_or_default();
            let name = lotse_core::askpass::clean(name.trim()).replace('\n', " ");
            return Some((name, pid));
        }
    }
    None
}

/// All connections are being ended.
pub fn forget_all() {
    let paths: Vec<PathBuf> = STATE.with_borrow(|state| {
        let tried = state.tried.iter().map(|(path, _)| path.clone());
        state.active.keys().cloned().chain(tried).collect()
    });
    for path in paths {
        forget(&path);
    }
}

/// What a connection said when it was asked whether it is alive. One missing
/// answer may be a slow moment; after two in a row it counts as gone.
pub fn answered(path: &Path, alive: bool) {
    let gone = STATE.with_borrow_mut(|state| {
        if alive {
            state.silent.remove(path);
            return false;
        }
        let count = state.silent.entry(path.to_owned()).or_default();
        *count += 1;
        *count >= 2
    });
    if gone {
        forget(path);
    }
}

/// Whether the automatic tunnels of a session were not tried yet on this
/// connection.
pub fn wants_automatic(path: &Path, session: &str) -> bool {
    STATE.with_borrow(|s| !s.tried.contains(&(path.to_owned(), session.to_owned())))
}

/// Starts the tunnels of a session that the user set to start by themselves,
/// once per connection. Returns those that failed, with the reason.
pub async fn start_automatic(path: &Path, session: &str) -> Vec<(Tunnel, String)> {
    let key = (path.to_owned(), session.to_owned());
    if !STATE.with_borrow_mut(|state| state.tried.insert(key)) {
        return Vec::new();
    }
    let before = generation(path);
    load(false).await;
    STATE.with_borrow_mut(|state| {
        let sessions = state.sessions.entry(path.to_owned()).or_default();
        sessions.insert(session.to_owned());
    });
    let mut failed = Vec::new();
    for Saved { tunnel, auto, .. } in saved(session) {
        if !auto || active(path).contains(&tunnel) || generation(path) != before {
            continue;
        }
        if let Err(reason) = start(path, &tunnel).await {
            failed.push((tunnel, reason));
        }
    }
    failed
}

/// One line that says what a tunnel does.
#[rustfmt::skip]
pub fn describe(tunnel: &Tunnel) -> String {
    let pattern = match tunnel.kind {
        Kind::Local => gettext("Local port {listen} → {target}"),
        Kind::Remote => gettext("Port {listen} on the server → {target}"),
        Kind::Dynamic => gettext("SOCKS proxy on local port {listen}"),
    };
    pattern.replace("{listen}", &tunnel.listen.to_string()).replace("{target}", &tunnel.target_text())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// The check of the editor and that of the start may run at once on
    /// the same port; neither may take the probe of the other for a
    /// program (decision 301).
    #[test]
    fn two_checks_at_once_do_not_see_each_other() {
        // Below the ports that the system gives to outgoing connections
        // (32768 and up), which other tests make meanwhile.
        let port = (21000..22000)
            .find(|&port| {
                std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).is_ok()
            })
            .expect("a free port");
        let checks: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(move || {
                    (0..300)
                        .filter_map(|_| port_problem(port, false))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for check in checks {
            let found = check.join().expect("thread");
            assert!(found.is_empty(), "{:?}", found.first());
        }
        // A port that a program holds is still named, with the program.
        let held =
            std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).expect("bind");
        let said = port_problem(port, false).expect("in use");
        // Only Linux names the program so far.
        let named = if cfg!(target_os = "linux") {
            "is in use by"
        } else {
            "is in use"
        };
        assert!(said.contains(named), "{said}");
        drop(held);
    }

    /// A child that holds the socket of a check between its fork and its
    /// exec is the one found listening on the port; the check waits for the
    /// exec instead of naming the child (decision 380).
    #[cfg(unix)]
    #[test]
    fn a_child_before_its_exec_does_not_take_the_port() {
        use std::os::unix::process::CommandExt;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("address").port();
        let child = std::thread::spawn(|| {
            let mut command = std::process::Command::new("true");
            // SAFETY: only sleeps, which is safe between fork and exec.
            unsafe {
                command.pre_exec(|| {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    Ok(())
                });
            }
            command.status().expect("true")
        });
        std::thread::sleep(std::time::Duration::from_millis(100));
        drop(listener);
        assert_eq!(port_problem(port, false), None);
        assert!(child.join().expect("thread").success());
    }

    #[test]
    fn the_parent_is_read_after_the_name() {
        assert_eq!(parent_in_stat("42 (ssh) S 7 42 42 0 -1"), Some(7));
        assert_eq!(parent_in_stat("42 (a) b (c) S 9 42 42 0"), Some(9));
        assert_eq!(parent_in_stat("42 (ssh"), None);
        assert!(!own_child(std::process::id()));
    }

    #[test]
    fn a_connection_is_gone_after_two_missing_answers() {
        let path = Path::new("/run/unit/a");
        let other = Path::new("/run/unit/b");
        let tunnel = Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel");
        let fill = || {
            STATE.with_borrow_mut(|state| {
                for path in [path, other] {
                    state.active.insert(path.to_owned(), vec![tunnel.clone()]);
                    state.tried.insert((path.to_owned(), "web".to_owned()));
                }
            });
        };
        fill();
        assert!(!wants_automatic(path, "web") && wants_automatic(path, "db"));
        let before = generation(path);
        // One slow moment changes nothing.
        answered(path, false);
        answered(path, true);
        answered(path, false);
        assert_eq!((active(path).len(), generation(path)), (1, before));
        answered(path, false);
        assert!(active(path).is_empty() && wants_automatic(path, "web"));
        assert_eq!(generation(path), before + 1);
        // Only that connection.
        assert_eq!(active(other).len(), 1);
        assert!(!wants_automatic(other, "web"));
        // The count starts anew.
        fill();
        answered(path, false);
        assert_eq!(active(path).len(), 1);
        forget_all();
        assert!(active(path).is_empty() && active(other).is_empty());
        assert!(wants_automatic(other, "web"));
    }

    #[test]
    fn nothing_is_kept_before_the_file_was_read_or_for_odd_names() {
        let tunnel = Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel");
        let kept = |name: &str| Saved {
            auto: true,
            ..Saved::new(name, tunnel.clone())
        };
        // Not read yet: a save now would drop what the file holds.
        assert!(!put(None, kept("web")));
        STATE.with_borrow_mut(|state| state.loaded = true);
        for name in ["", "a\nb", "a\u{1b}b"] {
            assert!(!put(None, kept(name)), "{name:?}");
        }
        STATE.with_borrow_mut(|state| state.problem = Some("broken".into()));
        assert!(!put(None, kept("web")));
        assert!(!forget_saved("web", &tunnel));
        assert!(saved("web").is_empty());
    }

    #[test]
    fn tunnels_are_described_in_one_line() {
        let local = Tunnel::parse(Kind::Local, "8080", "db:5432").expect("tunnel");
        assert_eq!(describe(&local), "Local port 8080 \u{2192} db:5432");
        let remote = Tunnel::parse(Kind::Remote, "9000", "[::1]:22").expect("tunnel");
        assert_eq!(
            describe(&remote),
            "Port 9000 on the server \u{2192} [::1]:22"
        );
        let dynamic = Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel");
        assert_eq!(describe(&dynamic), "SOCKS proxy on local port 1080");
        assert_eq!(
            reason(Failure::Said(String::new())),
            "The connection refused."
        );
        assert_eq!(
            reason(Failure::Said("Port forwarding failed".into())),
            "Port forwarding failed"
        );
    }
}

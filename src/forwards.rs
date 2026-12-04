//! The tunnels of this process: which ones run on which shared connection, and
//! which ones the user saved for a session. All functions run on the main
//! thread; ssh is asked on the runtime.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use gtk::{gio, glib};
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

/// The tunnels saved for a session, each with whether it starts by itself.
pub fn saved(session: &str) -> Vec<(Tunnel, bool)> {
    STATE.with_borrow(|s| {
        let own = s.saved.iter().filter(|saved| saved.session == session);
        own.map(|saved| (saved.tunnel.clone(), saved.auto))
            .collect()
    })
}

/// Keeps a tunnel for a session, with whether it starts with every connection,
/// or with `None` forgets it. False if the file cannot be written.
pub fn set_saved(session: &str, tunnel: &Tunnel, keep: Option<bool>) -> bool {
    let changed = STATE.with_borrow_mut(|state| {
        let plain = !session.is_empty() && !session.contains(char::is_control);
        if !state.loaded || state.problem.is_some() || !plain {
            return false;
        }
        let place = state
            .saved
            .iter()
            .position(|s| s.session == session && s.tunnel == *tunnel);
        match (place, keep) {
            (Some(place), Some(auto)) => state.saved[place].auto = auto,
            (Some(place), None) => {
                state.saved.remove(place);
            }
            (None, Some(auto)) => state.saved.push(Saved {
                session: session.to_owned(),
                tunnel: tunnel.clone(),
                auto,
            }),
            (None, None) => {}
        }
        state.pending.push(Change {
            session: session.to_owned(),
            tunnel: tunnel.clone(),
            keep,
        });
        true
    });
    if changed {
        write();
    }
    changed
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
    });
    Ok(())
}

/// Ends a tunnel.
pub async fn stop(path: &Path, tunnel: &Tunnel) -> Result<(), String> {
    let busy = gettext("This tunnel is being started or ended.");
    let _busy = Busy::take(path, tunnel).ok_or(busy)?;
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
    });
    Ok(())
}

/// The connection is gone, and its tunnels with it.
pub fn forget(path: &Path) {
    STATE.with_borrow_mut(|state| {
        state.active.remove(path);
        state.silent.remove(path);
        state.tried.retain(|(tried, _)| tried != path);
        *state.generation.entry(path.to_owned()).or_default() += 1;
    });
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
    let mut failed = Vec::new();
    for (tunnel, auto) in saved(session) {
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
        // Not read yet: a save now would drop what the file holds.
        assert!(!set_saved("web", &tunnel, Some(true)));
        STATE.with_borrow_mut(|state| state.loaded = true);
        for name in ["", "a\nb", "a\u{1b}b"] {
            assert!(!set_saved(name, &tunnel, Some(true)), "{name:?}");
        }
        STATE.with_borrow_mut(|state| state.problem = Some("broken".into()));
        assert!(!set_saved("web", &tunnel, Some(true)));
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

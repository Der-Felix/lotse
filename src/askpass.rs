// SPDX-License-Identifier: GPL-3.0-or-later
//! Questions of ssh for connections that Lotse starts without a terminal,
//! for tunnels: ssh starts this program as its SSH_ASKPASS, which hands the
//! question to the running Lotse over a socket of the user and prints the
//! answer for ssh. Lotse asks one question at a time, in a dialog of its
//! own, and names the session and the station.
//!
//! The answer goes from the dialog into the socket and from the helper to
//! ssh, nowhere else: not into files, arguments, the environment or any log.
//!
//! The socket is one of Unix. Windows gets this with tunnels that log in by
//! themselves (docs/PORTING.md); until then nothing listens there.
#![cfg_attr(
    not(unix),
    allow(
        dead_code,
        unused_imports,
        reason = "the socket of the helpers is not there on Windows yet"
    )
)]

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io::{Read, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream as StdStream;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::glib;
use lotse_core::askpass::{self, Question, Request};
use lotse_core::rdp::secret::{Secret, wipe};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, oneshot};

use crate::i18n::gettext;

/// Marks this program as the askpass helper of ssh, with the socket of the
/// Lotse that asks.
const SOCKET_ENV: &str = "LOTSE_ASKPASS_SOCKET";

/// How long a helper may take to say its question.
const REQUEST_TIME: Duration = Duration::from_secs(10);

/// How often a question that waits looks whether its ssh still asks.
const WATCH_TIME: Duration = Duration::from_millis(500);

/// Run as the askpass program of ssh: the question to Lotse, its answer to
/// ssh. `None` if this program was not started as that.
#[cfg(not(unix))]
pub fn helper_main() -> Option<std::process::ExitCode> {
    std::env::var_os(SOCKET_ENV).map(|_| std::process::ExitCode::FAILURE)
}

/// Run as the askpass program of ssh: the question to Lotse, its answer to
/// ssh. `None` if this program was not started as that.
#[cfg(unix)]
pub fn helper_main() -> Option<std::process::ExitCode> {
    let socket = std::env::var_os(SOCKET_ENV)?;
    let failure = Some(std::process::ExitCode::FAILURE);
    let text = std::env::args_os().nth(1);
    let text = text.map(|t| t.to_string_lossy().into_owned());
    let hint = std::env::var("SSH_ASKPASS_PROMPT").unwrap_or_default();
    let request = Request {
        host: parent_host().unwrap_or_default(),
        hint: hint.clone(),
        text: text.unwrap_or_default(),
    };
    let Ok(mut stream) = StdStream::connect(&socket) else {
        return failure;
    };
    if stream.write_all(&request.encode()).is_err()
        || stream.shutdown(std::net::Shutdown::Write).is_err()
    {
        return failure;
    }
    let mut answer = Vec::with_capacity(askpass::MAX_ANSWER + 3);
    let read = (&mut stream)
        .take(askpass::MAX_ANSWER as u64 + 2)
        .read_to_end(&mut answer);
    // Never a part of an answer: one that is too long is none.
    let given = read.is_ok()
        && answer.len() <= askpass::MAX_ANSWER + 1
        && answer.first() == Some(&askpass::YES);
    if !given {
        wipe(&mut answer);
        return failure;
    }
    // Confirmations and notices are answered by the exit status alone.
    let printed = if hint == "confirm" || hint == "none" {
        Ok(())
    } else {
        answer.push(b'\n');
        std::io::stdout().lock().write_all(&answer[1..])
    };
    wipe(&mut answer);
    Some(match printed {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(_) => std::process::ExitCode::FAILURE,
    })
}

/// The host that the asking ssh connects to: its last argument.
#[cfg(unix)]
fn parent_host() -> Option<String> {
    let parent = std::os::unix::process::parent_id();
    let line = std::fs::read(format!("/proc/{parent}/cmdline")).ok()?;
    let last = line.split(|b| *b == 0).rfind(|arg| !arg.is_empty())?;
    Some(String::from_utf8_lossy(last).into_owned())
}

/// A connection that Lotse is logging in, by the process of its ssh.
struct Login {
    pid: u32,
    session: String,
    /// The jump hosts, then the session.
    stations: Vec<String>,
    /// The user cancelled a question of it.
    cancelled: bool,
    /// When it last asked or was answered.
    busy: Instant,
    /// A question of it is open.
    asking: bool,
}

static LOGINS: Mutex<Vec<Login>> = Mutex::new(Vec::new());

fn logins<T>(work: impl FnOnce(&mut Vec<Login>) -> T) -> T {
    work(&mut LOGINS.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Held while ssh logs in; its questions are answered until it is dropped.
pub struct Registered(u32);

impl Registered {
    pub fn new(pid: u32, session: &str, stations: Vec<String>) -> Self {
        logins(|all| {
            all.retain(|login| login.pid != pid);
            all.push(Login {
                pid,
                session: session.to_owned(),
                stations,
                cancelled: false,
                busy: Instant::now(),
                asking: false,
            });
        });
        Self(pid)
    }

    /// The user cancelled one of its questions.
    pub fn cancelled(&self) -> bool {
        logins(|all| all.iter().any(|l| l.pid == self.0 && l.cancelled))
    }

    /// How long ssh has gone without a question; none while one is open.
    pub fn idle(&self) -> Duration {
        logins(|all| {
            all.iter()
                .find(|l| l.pid == self.0)
                .filter(|l| !l.asking)
                .map_or(Duration::ZERO, |l| l.busy.elapsed())
        })
    }
}

impl Drop for Registered {
    fn drop(&mut self) {
        logins(|all| all.retain(|login| login.pid != self.0));
    }
}

fn mark(pid: u32, asking: bool, cancelled: bool) {
    logins(|all| {
        if let Some(login) = all.iter_mut().find(|l| l.pid == pid) {
            login.asking = asking;
            login.busy = Instant::now();
            login.cancelled |= cancelled;
        }
    });
}

/// Whether a process still runs: it exists and has not ended.
fn alive(pid: u32) -> bool {
    let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    let state = stat
        .rfind(')')
        .and_then(|end| stat[end + 1..].split_whitespace().next());
    !matches!(state, None | Some("Z" | "X" | "x"))
}

/// The parent of a process, from /proc.
fn parent_of(pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // The name of the program stands in parentheses and may hold any.
    let rest = &stat[stat.rfind(')')? + 1..];
    rest.split_whitespace().nth(1)?.parse().ok()
}

/// The login that a helper belongs to: one of its ancestors is its ssh.
fn login_of(helper: u32) -> Option<(u32, String, Vec<String>)> {
    let mut pid = helper;
    for _ in 0..32 {
        pid = parent_of(pid)?;
        if pid <= 1 {
            return None;
        }
        let found = logins(|all| {
            all.iter()
                .find(|l| l.pid == pid)
                .map(|l| (l.pid, l.session.clone(), l.stations.clone()))
        });
        if found.is_some() {
            return found;
        }
    }
    None
}

/// A question on its way to the dialog.
struct Ask {
    session: String,
    stations: Vec<String>,
    request: Request,
    reply: oneshot::Sender<Option<Secret>>,
}

/// The socket that helpers reach Lotse at, once it is there.
static SOCKET: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Held while the socket is made, so that it is made once; `SOCKET` is
/// held only to read or set it, never during I/O.
static BINDING: Mutex<()> = Mutex::new(());

/// The start of the names of the socket, and of the files of what the
/// stations of a way say (`carriers`), each followed by the process.
pub const SOCKET_NAME: &str = "lotse-askpass-";
pub const SAID_NAME: &str = "lotse-said-";

/// What helpers connect to.
#[cfg(unix)]
pub type Listener = std::os::unix::net::UnixListener;
#[cfg(not(unix))]
pub type Listener = std::convert::Infallible;

/// Not on this system yet.
#[cfg(not(unix))]
pub fn bind(_dir: &Path) -> Result<(PathBuf, Option<Listener>), String> {
    Err(gettext(
        "Tunnels cannot ask for a password on this system yet.",
    ))
}

/// Makes the socket for the helpers at the first call, beside the directory
/// of the shared connections, in the runtime directory that only the user
/// can enter; on a thread that may block. The listener only to the call that
/// made it, for `serve_on`. Takes away what runs of Lotse that have ended
/// left there.
#[cfg(unix)]
pub fn bind(dir: &Path) -> Result<(PathBuf, Option<Listener>), String> {
    let socket = || SOCKET.lock().unwrap_or_else(PoisonError::into_inner);
    let _binding = BINDING.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(path) = socket().clone() {
        return Ok((path, None));
    }
    let parent = dir.parent().unwrap_or(dir);
    remove_left(parent);
    let path = parent.join(format!("{SOCKET_NAME}{}", std::process::id()));
    // One left by an earlier run of the same number.
    let _ = std::fs::remove_file(&path);
    let listener = std::os::unix::net::UnixListener::bind(&path)
        .and_then(|listener| listener.set_nonblocking(true).map(|()| listener))
        .map_err(|error| error.to_string())?;
    *socket() = Some(path.clone());
    Ok((path, Some(listener)))
}

/// On the main thread, with the listener that `bind` gave: its questions
/// are answered from now on.
pub fn serve_on(listener: Option<Listener>) {
    #[cfg(not(unix))]
    if let Some(listener) = listener {
        match listener {}
    }
    #[cfg(unix)]
    if let Some(listener) = listener {
        let (sender, receiver) = mpsc::unbounded_channel();
        crate::io::spawn(serve(listener, sender));
        glib::spawn_future_local(receive(receiver));
    }
}

/// The socket and the files of runs of Lotse whose process is gone: only
/// entries of this user with exactly these names.
#[cfg(unix)]
fn remove_left(dir: &Path) {
    use std::os::unix::fs::MetadataExt;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    // SAFETY: getuid has no preconditions.
    let user = unsafe { libc::getuid() };
    let own = std::process::id();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(left_by) else {
            continue;
        };
        if pid == own || Path::new(&format!("/proc/{pid}")).exists() {
            continue;
        }
        let path = entry.path();
        let ours = std::fs::symlink_metadata(&path)
            .is_ok_and(|meta| meta.uid() == user && !meta.is_dir() && !meta.is_symlink());
        if ours {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// The process whose socket or file a name is: `lotse-askpass-PID` or
/// `lotse-said-PID-N`, with digits only.
fn left_by(name: &str) -> Option<u32> {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if let Some(pid) = name.strip_prefix(SOCKET_NAME) {
        return digits(pid).then(|| pid.parse().ok()).flatten();
    }
    let (pid, count) = name.strip_prefix(SAID_NAME)?.split_once('-')?;
    (digits(pid) && digits(count))
        .then(|| pid.parse().ok())
        .flatten()
}

/// Lotse ends: the socket goes, without waiting for it.
pub fn close() {
    let path = SOCKET.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(path) = path {
        std::thread::spawn(move || {
            let _ = std::fs::remove_file(path);
        });
    }
}

/// The environment of ssh that lets it ask through this program.
pub fn environment(socket: &Path, program: &str) -> Vec<(String, String)> {
    vec![
        ("SSH_ASKPASS".into(), program.into()),
        ("SSH_ASKPASS_REQUIRE".into(), "force".into()),
        (SOCKET_ENV.into(), socket.to_string_lossy().into_owned()),
    ]
}

#[cfg(unix)]
async fn serve(listener: Listener, sender: mpsc::UnboundedSender<Ask>) {
    let Ok(listener) = tokio::net::UnixListener::from_std(listener) else {
        return;
    };
    // SAFETY: getuid has no preconditions.
    let user = unsafe { libc::getuid() };
    while let Ok((stream, _)) = listener.accept().await {
        let sender = sender.clone();
        tokio::spawn(async move {
            let _ = answer(stream, user, sender).await;
        });
    }
}

#[cfg(unix)]
async fn answer(
    mut stream: tokio::net::UnixStream,
    user: u32,
    sender: mpsc::UnboundedSender<Ask>,
) -> Option<()> {
    let peer = stream.peer_cred().ok()?;
    let helper = u32::try_from(peer.pid()?).ok()?;
    let refused = [askpass::NO];
    // Only helpers of this user that a login of Lotse started are answered.
    let found = (peer.uid() == user).then(|| login_of(helper)).flatten();
    let Some((login, session, stations)) = found else {
        stream.write_all(&refused).await.ok()?;
        return None;
    };
    let mut bytes = Vec::new();
    let mut limited = (&mut stream).take(askpass::MAX_REQUEST as u64);
    let read = limited.read_to_end(&mut bytes);
    tokio::time::timeout(REQUEST_TIME, read).await.ok()?.ok()?;
    let request = Request::decode(&bytes)?;
    // No to an unknown host key is no cancel: ssh ends by itself and says why.
    let host_key = matches!(
        askpass::question(&request.text, &request.hint),
        Question::HostKey { .. }
    );
    let (reply, mut answered) = oneshot::channel();
    mark(login, true, false);
    let ask = Ask {
        session,
        stations,
        request,
        reply,
    };
    sender.send(ask).ok()?;
    // Until it is answered, or its ssh gave up on it (ssh ends the helper of
    // a notice itself) or was ended: then the question goes unanswered.
    let given = loop {
        tokio::select! {
            given = &mut answered => break Some(given.ok().flatten()),
            () = tokio::time::sleep(WATCH_TIME) => {
                if !alive(helper) || !logins(|all| all.iter().any(|l| l.pid == login)) {
                    break None;
                }
            }
        }
    };
    let Some(given) = given else {
        drop(answered);
        mark(login, false, false);
        // An orphaned helper ends with this.
        let _ = stream.write_all(&refused).await;
        return None;
    };
    let cancelled = given.is_none() && !host_key;
    mark(login, false, cancelled);
    if cancelled {
        // Not a word to ssh, which would take it for an empty answer: the
        // login is ended with its helpers (`carriers`).
        for _ in 0..20 {
            if !logins(|all| all.iter().any(|l| l.pid == login)) || !alive(helper) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        return None;
    }
    let mut out = Vec::with_capacity(askpass::MAX_ANSWER + 1);
    match &given {
        Some(secret) if secret.expose().len() <= askpass::MAX_ANSWER => {
            out.push(askpass::YES);
            out.extend_from_slice(secret.expose().as_bytes());
        }
        _ => out.push(askpass::NO),
    }
    let written = stream.write_all(&out).await;
    wipe(&mut out);
    written.ok()
}

thread_local! {
    /// The questions that wait, oldest first.
    static QUEUE: RefCell<VecDeque<Ask>> = RefCell::default();
    /// The question that is shown.
    static SHOWN: RefCell<Option<Rc<Shown>>> = RefCell::default();
}

async fn receive(mut receiver: mpsc::UnboundedReceiver<Ask>) {
    while let Some(ask) = receiver.recv().await {
        QUEUE.with_borrow_mut(|queue| queue.push_back(ask));
        show_next();
    }
}

/// A question in its dialog.
pub struct Shown {
    dialog: adw::AlertDialog,
    question: Question,
    #[cfg_attr(not(test), expect(dead_code, reason = "asked by tests"))]
    session: String,
    #[cfg_attr(not(test), expect(dead_code, reason = "asked by tests"))]
    station: String,
    #[cfg_attr(not(test), expect(dead_code, reason = "asked by tests"))]
    text: String,
    entry: gtk::PasswordEntry,
    #[cfg_attr(not(test), expect(dead_code, reason = "asked by tests"))]
    fingerprint: gtk::Label,
    reply: RefCell<Option<oneshot::Sender<Option<Secret>>>>,
    done: Cell<bool>,
}

/// One question at a time: the next once the one before is answered.
fn show_next() {
    if SHOWN.with_borrow(Option::is_some) {
        return;
    }
    loop {
        let Some(ask) = QUEUE.with_borrow_mut(VecDeque::pop_front) else {
            return;
        };
        // Its ssh may have given up meanwhile.
        if ask.reply.is_closed() {
            continue;
        }
        let shown = present(ask);
        SHOWN.with_borrow_mut(|s| *s = Some(shown));
        return;
    }
}

fn present(ask: Ask) -> Rc<Shown> {
    let question = askpass::question(&ask.request.text, &ask.request.hint);
    let at = askpass::station_of(&ask.request.host, &ask.stations);
    let station = askpass::station_text(at, &ask.request.host, &ask.stations);
    let session = askpass::clean(&ask.session).replace('\n', " ");
    let text = askpass::clean(&ask.request.text);
    let heading = match question {
        Question::HostKey { .. } => gettext("Trust This Server?"),
        Question::Secret => gettext("Login for a Tunnel"),
        Question::Confirm | Question::Notice => gettext("ssh Asks"),
    };
    // What is asked where, never what is answered.
    glib::g_debug!("lotse", "ssh asks for {session} at {station}");
    let body = gettext(
        "A tunnel logs in without a terminal, so Lotse asks here what ssh asks. The answer goes to ssh only.\n\nSession: {session}\nStation: {station}",
    )
    .replace("{session}", &session)
    .replace("{station}", &station);
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .body_use_markup(false)
        .build();
    let column = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let said = gtk::Label::builder()
        .label(gettext("ssh asks:"))
        .xalign(0.0)
        .css_classes(["dim-label"])
        .build();
    // Plain text, as ssh or the server wrote it, without markup.
    let prompt = gtk::Label::builder()
        .label(&text)
        .use_markup(false)
        .selectable(true)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .max_width_chars(60)
        .build();
    column.append(&said);
    column.append(&prompt);
    let entry = gtk::PasswordEntry::builder()
        .show_peek_icon(true)
        .activates_default(true)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label(&gettext("Answer"))]);
    let fingerprint = gtk::Label::builder()
        .use_markup(false)
        .selectable(true)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::Char)
        .xalign(0.0)
        .css_classes(["monospace"])
        .build();
    match &question {
        Question::Secret => {
            column.append(&entry);
            // A longer answer cannot reach ssh whole.
            let weak = dialog.downgrade();
            entry.connect_changed(move |entry| {
                if let Some(dialog) = weak.upgrade() {
                    dialog.set_response_enabled("ok", entry.text().len() <= askpass::MAX_ANSWER);
                }
            });
            dialog.add_responses(&[
                ("cancel", &gettext("_Cancel")),
                ("ok", &gettext("_Continue")),
            ]);
            dialog.set_response_appearance("ok", adw::ResponseAppearance::Suggested);
            dialog.set_default_response(Some("ok"));
            dialog.set_close_response("cancel");
        }
        Question::HostKey { fingerprint: print } => {
            let title = gtk::Label::builder()
                .label(gettext("Fingerprint of its key:"))
                .xalign(0.0)
                .css_classes(["dim-label"])
                .build();
            fingerprint.set_label(print);
            column.append(&title);
            column.append(&fingerprint);
            let note = gtk::Label::builder()
                .label(gettext("Compare it with the one the administrator of the server gave you. Only then answer yes."))
                .wrap(true)
                .xalign(0.0)
                .build();
            column.append(&note);
            dialog.add_responses(&[("no", &gettext("_No")), ("yes", &gettext("_Yes, Trust It"))]);
            dialog.set_default_response(Some("no"));
            dialog.set_close_response("no");
        }
        Question::Confirm => {
            dialog.add_responses(&[("no", &gettext("_No")), ("yes", &gettext("_Yes"))]);
            dialog.set_default_response(Some("no"));
            dialog.set_close_response("no");
        }
        Question::Notice => {
            dialog.add_responses(&[("ok", &gettext("_OK"))]);
            dialog.set_default_response(Some("ok"));
            dialog.set_close_response("ok");
        }
    }
    dialog.set_extra_child(Some(&column));
    let shown = Rc::new(Shown {
        dialog: dialog.clone(),
        question,
        session,
        station,
        text,
        entry: entry.clone(),
        fingerprint,
        reply: RefCell::new(Some(ask.reply)),
        done: Cell::new(false),
    });
    let weak = Rc::downgrade(&shown);
    dialog.connect_response(None, move |_, response| {
        if let Some(shown) = weak.upgrade() {
            shown.respond(response);
        }
    });
    // Closed in another way, with the window it stands in: cancelled, so
    // that the next question comes.
    let weak = Rc::downgrade(&shown);
    dialog.connect_closed(move |_| {
        if let Some(shown) = weak.upgrade() {
            shown.respond("");
        }
    });
    // Its ssh gave up, or the login was ended: the question goes.
    let weak = Rc::downgrade(&shown);
    glib::timeout_add_local(Duration::from_millis(250), move || {
        let Some(shown) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let gone = shown.reply.borrow().as_ref().is_none_or(|r| r.is_closed());
        if gone && !shown.done.get() {
            shown.dialog.force_close();
            shown.finish();
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
    // In the window that is worked in, else in the first one; in a window
    // of its own only while Lotse has none.
    let parent = gtk::gio::Application::default()
        .and_downcast::<gtk::Application>()
        .and_then(|app| {
            app.active_window()
                .or_else(|| app.windows().into_iter().next())
        });
    dialog.present(parent.as_ref());
    if matches!(shown.question, Question::Secret) {
        entry.grab_focus();
    }
    shown
}

impl Shown {
    fn respond(&self, response: &str) {
        if self.done.get() {
            return;
        }
        let answer = match (&self.question, response) {
            (Question::Secret, "ok") => Some(Secret::new(self.entry.text().to_string())),
            (Question::HostKey { .. }, "yes") => Some(Secret::new("yes".into())),
            (Question::Confirm, "yes") | (Question::Notice, _) => Some(Secret::new(String::new())),
            _ => None,
        };
        self.entry.set_text("");
        if let Some(reply) = self.reply.take() {
            let _ = reply.send(answer);
        }
        self.finish();
    }

    fn finish(&self) {
        if self.done.replace(true) {
            return;
        }
        SHOWN.with_borrow_mut(|s| *s = None);
        // Not from within the response of this dialog.
        glib::idle_add_local_once(show_next);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn only_what_ended_runs_left_is_taken_away() {
        assert_eq!(left_by("lotse-askpass-123"), Some(123));
        assert_eq!(left_by("lotse-said-123-4"), Some(123));
        for name in [
            "lotse-askpass-",
            "lotse-askpass-12a",
            "lotse-askpass-1-2",
            "lotse-said-123",
            "lotse-said-123-",
            "lotse-said--4",
            "lotse-said-1-2-3",
            "lotse",
            "keyring",
            "lotse-askpass-+1",
        ] {
            assert_eq!(left_by(name), None, "{name}");
        }
    }

    /// The question that is shown: session, station, text, and the
    /// fingerprint if it is about a host key.
    pub fn shown() -> Option<(String, String, String, Option<String>)> {
        SHOWN.with_borrow(|shown| {
            shown.as_ref().map(|s| {
                let print = matches!(s.question, Question::HostKey { .. })
                    .then(|| s.fingerprint.label().to_string());
                (s.session.clone(), s.station.clone(), s.text.clone(), print)
            })
        })
    }

    /// The response that is chosen by Enter and by Escape.
    pub fn defaults() -> Option<(String, String)> {
        SHOWN.with_borrow(|shown| {
            shown.as_ref().map(|s| {
                let default = s.dialog.default_response().unwrap_or_default();
                (default.to_string(), s.dialog.close_response().to_string())
            })
        })
    }

    /// Types an answer and chooses a response, as a button would.
    pub fn respond(answer: &str, response: &str) {
        let shown = SHOWN.with_borrow(Clone::clone).expect("a question");
        shown.entry.set_text(answer);
        shown.dialog.emit_by_name::<()>("response", &[&response]);
        shown.dialog.force_close();
    }

    /// The text above the question.
    pub fn body() -> Option<String> {
        SHOWN.with_borrow(|s| s.as_ref().map(|s| s.dialog.body().to_string()))
    }

    /// How many questions wait behind the one that is shown.
    pub fn waiting() -> usize {
        QUEUE.with_borrow(VecDeque::len)
    }
}

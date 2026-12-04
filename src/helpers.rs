// SPDX-License-Identifier: GPL-3.0-or-later
//! Helpers around the sessions: ping, a check of the port, and a dialog that
//! makes an SSH key with ssh-keygen.
//!
//! The passphrase of a new key never goes into arguments, files or the
//! environment: ssh-keygen asks this program for it (SSH_ASKPASS), which
//! reads it from its input, a pipe that only ssh-keygen and it share.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::{gio, glib};
use lotse_core::helpers::{self, KeyError, KeyKind, Ping, Place};
use lotse_core::rdp::secret::{Secret, wipe};
use lotse_core::remote;
use tokio::io::AsyncWriteExt;

use crate::i18n::gettext;
use crate::io;

/// Marks this program as the askpass helper of ssh-keygen.
const ASKPASS_ENV: &str = "LOTSE_ASKPASS";

/// How long a port has to answer.
pub const PORT_TIME: Duration = Duration::from_secs(5);

const PING_TIME: Duration = Duration::from_secs(20);

const KEYGEN_TIME: Duration = Duration::from_secs(120);

/// Run as the askpass program of ssh-keygen: one line from the input to the
/// output. `None` if this program was not started as that.
pub fn askpass_main() -> Option<std::process::ExitCode> {
    std::env::var_os(ASKPASS_ENV)?;
    let mut line = Vec::new();
    let mut byte = [0; 1];
    // Unbuffered and a byte at a time: the next line is for the next
    // question, which another run of this program answers. The input of the
    // standard library would read ahead.
    let Ok(mut input) = std::fs::File::open("/dev/stdin") else {
        return Some(std::process::ExitCode::FAILURE);
    };
    loop {
        match input.read(&mut byte) {
            Ok(1) if byte[0] == b'\n' => break,
            // Longer than any passphrase that is handed over: not cut.
            Ok(1) if line.len() < 4096 => line.push(byte[0]),
            _ => {
                wipe(&mut line);
                return Some(std::process::ExitCode::FAILURE);
            }
        }
    }
    line.push(b'\n');
    let written = std::io::stdout().lock().write_all(&line);
    wipe(&mut line);
    Some(match written {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(_) => std::process::ExitCode::FAILURE,
    })
}

/// What a program printed, when it ends within `time`.
async fn output(argv: Vec<String>, time: Duration) -> Result<(bool, String, String), String> {
    let (program, args) = argv.split_first().ok_or_else(String::new)?;
    let child = tokio::process::Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("{program}: {error}"))?;
    match tokio::time::timeout(time, child.wait_with_output()).await {
        Ok(Ok(out)) => Ok((
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )),
        Ok(Err(error)) => Err(error.to_string()),
        Err(_) => Err(gettext("No answer in time.")),
    }
}

/// The first line of what a program said, printable and short.
fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default();
    remote::display(line.as_bytes()).chars().take(200).collect()
}

/// Host name and port that a check goes to.
pub async fn resolve(place: Place) -> Result<(String, u16), String> {
    match place {
        Place::Direct { host, port } => Ok((host, port)),
        Place::Ssh(target) => {
            let argv = helpers::resolve_arguments(&target);
            let (ok, out, err) = output(argv, Duration::from_secs(10)).await?;
            match helpers::resolved(&out) {
                Some(found) if ok => Ok(found),
                _ => Err(first_line(&err)),
            }
        }
    }
}

/// Pings and says what came back.
pub async fn ping(host: String) -> Result<Ping, String> {
    let argv = helpers::ping_arguments(&host).ok_or_else(|| gettext("Not a host name."))?;
    let (_, out, err) = output(argv, PING_TIME).await?;
    helpers::ping_summary(&out).ok_or_else(|| first_line(&err))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Port {
    /// Answered, after so many milliseconds.
    Open(u128),
    /// The host said no.
    Refused,
    /// Nothing came back in time: dropped on the way, or no such host.
    Silent,
    /// The name has no address, or another failure.
    Failed(String),
}

/// Opens a connection to the port and closes it again; nothing is sent.
pub async fn check_port(host: String, port: u16) -> Port {
    let lookup = tokio::net::lookup_host((host.as_str(), port));
    let addresses = match tokio::time::timeout(PORT_TIME, lookup).await {
        Ok(Ok(addresses)) => addresses.collect::<Vec<_>>(),
        Ok(Err(error)) => return Port::Failed(error.to_string()),
        Err(_) => return Port::Failed(gettext("The host name could not be resolved in time.")),
    };
    if addresses.is_empty() {
        return Port::Failed(gettext("The host name has no address."));
    }
    // The time of the connection only, not of the name.
    let start = Instant::now();
    let mut result = Port::Silent;
    for address in addresses {
        let left = PORT_TIME.saturating_sub(start.elapsed());
        match tokio::time::timeout(left, tokio::net::TcpStream::connect(address)).await {
            Ok(Ok(_)) => return Port::Open(start.elapsed().as_millis()),
            Ok(Err(error)) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
                result = Port::Refused;
            }
            Ok(Err(error)) => {
                if result == Port::Silent {
                    result = Port::Failed(error.to_string());
                }
            }
            Err(_) => break,
        }
    }
    result
}

/// The text of a finished ping.
pub fn ping_text(host: &str, result: &Result<Ping, String>) -> String {
    let host = remote::display(host.as_bytes());
    match result {
        Ok(ping) if ping.received > 0 => {
            let text = gettext("{received} of {sent} answers from {host}, on average {ms} ms.")
                .replace("{received}", &ping.received.to_string())
                .replace("{sent}", &ping.sent.to_string())
                .replace("{host}", &host);
            let ms = ping.average.map_or_else(|| "?".to_owned(), |v| format!("{v:.1}"));
            text.replace("{ms}", &ms)
        }
        Ok(ping) => gettext("No answer from {host} ({sent} sent). The host may be down, or it does not answer pings.")
            .replace("{host}", &host)
            .replace("{sent}", &ping.sent.to_string()),
        Err(text) if text.is_empty() => gettext("Ping failed."),
        Err(text) => text.clone(),
    }
}

/// The text of a finished check of a port.
pub fn port_text(host: &str, port: u16, result: &Port) -> String {
    let host = remote::display(host.as_bytes());
    let text = match result {
        Port::Open(ms) => gettext("Port {port} of {host} is open (answer after {ms} ms).")
            .replace("{ms}", &ms.to_string()),
        Port::Refused => {
            gettext("Port {port} of {host} is closed: the host refused the connection.")
        }
        Port::Silent => gettext(
            "No answer from port {port} of {host} within 5 seconds: a firewall may drop the connection, or the host is down.",
        ),
        Port::Failed(text) => format!(
            "{}\n{}",
            gettext("Port {port} of {host} could not be checked:"),
            first_line(text)
        ),
    };
    text.replace("{port}", &port.to_string())
        .replace("{host}", &host)
}

/// What the dialog checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Ping,
    Port,
}

/// Shows a dialog that checks the host and then says what it found.
pub fn check_dialog(
    parent: &impl IsA<gtk::Widget>,
    name: &str,
    place: Place,
    check: Check,
) -> adw::AlertDialog {
    let name = remote::display(name.as_bytes());
    let heading = match check {
        Check::Ping => gettext("Ping {name}"),
        Check::Port => gettext("Check the Port of {name}"),
    };
    let dialog = adw::AlertDialog::builder()
        .heading(heading.replace("{name}", &name))
        .body(gettext("Checking…"))
        .build();
    dialog.add_response("close", &gettext("_Close"));
    dialog.set_default_response(Some("close"));
    dialog.set_close_response("close");
    let spinner = adw::Spinner::new();
    dialog.set_extra_child(Some(&spinner));
    let weak = dialog.downgrade();
    glib::spawn_future_local(async move {
        let work = async move {
            let (host, port) = resolve(place).await?;
            Ok::<_, String>(match check {
                Check::Ping => ping_text(&host, &ping(host.clone()).await),
                Check::Port => port_text(&host, port, &check_port(host.clone(), port).await),
            })
        };
        let text = match io::run(work).await {
            Some(Ok(text)) => text,
            Some(Err(text)) if !text.is_empty() => text,
            _ => gettext("The check failed."),
        };
        if let Some(dialog) = weak.upgrade() {
            dialog.set_extra_child(gtk::Widget::NONE);
            dialog.set_body(&text);
        }
    });
    dialog.present(Some(parent));
    dialog
}

/// What the key dialog asks for.
pub struct KeyRequest {
    pub kind: KeyKind,
    pub path: PathBuf,
    pub comment: String,
    pub passphrase: Secret,
}

/// Makes the key. Returns the public key. Refuses to replace a file.
pub async fn make_key(request: KeyRequest, program: String) -> Result<String, String> {
    let path = request.path.to_string_lossy().into_owned();
    let passphrase = request.passphrase.expose();
    let problem = |error| match error {
        KeyError::Path => gettext("The file name cannot be used."),
        KeyError::Comment => gettext("The comment cannot be used."),
        KeyError::Passphrase => passphrase_problem(),
    };
    helpers::keygen_arguments(request.kind, &path, &request.comment, passphrase)
        .map_err(problem)?;
    let folder = request.path.parent().map(Path::to_path_buf);
    let made = tokio::task::spawn_blocking(move || {
        prepare_folder(folder.clone())?;
        Scratch::new(folder.as_deref().unwrap_or(Path::new(".")))
    })
    .await
    .map_err(|e| e.to_string())?;
    let scratch = made?;
    if exists(&request.path).await || exists(Path::new(&format!("{path}.pub"))).await {
        return Err(gettext("A file of this name exists already."));
    }
    // Made in a new folder of its own, where ssh-keygen never finds a file
    // to replace, and then linked into place, which never replaces one.
    let fresh = scratch.0.join("key");
    let fresh_text = fresh.to_string_lossy().into_owned();
    let argv = helpers::keygen_arguments(request.kind, &fresh_text, &request.comment, passphrase)
        .map_err(problem)?;
    let (program_name, args) = argv.split_first().ok_or_else(String::new)?;
    let mut command = tokio::process::Command::new(program_name);
    command
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if !passphrase.is_empty() {
        command
            .env("SSH_ASKPASS", askpass_program(&program))
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env(ASKPASS_ENV, "1");
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("ssh-keygen: {error}"))?;
    if let Some(mut input) = child.stdin.take() {
        // Twice: ssh-keygen asks again to be sure.
        let mut lines = Vec::with_capacity(2 * passphrase.len() + 2);
        if !passphrase.is_empty() {
            for _ in 0..2 {
                lines.extend_from_slice(passphrase.as_bytes());
                lines.push(b'\n');
            }
        }
        let written = input.write_all(&lines).await;
        wipe(&mut lines);
        written.map_err(|error| error.to_string())?;
    }
    let out = tokio::time::timeout(KEYGEN_TIME, child.wait_with_output())
        .await
        .map_err(|_| gettext("No answer in time."))?
        .map_err(|error| error.to_string())?;
    if !out.status.success() {
        let said = first_line(&String::from_utf8_lossy(&out.stderr));
        return Err(if said.is_empty() {
            gettext("ssh-keygen failed.")
        } else {
            said
        });
    }
    // ssh-keygen takes an empty passphrase when it gets none: a key that
    // was to have one must not open without it. It is still in the scratch
    // folder, which goes with all it holds.
    if !passphrase.is_empty() && opens_without_passphrase(&fresh_text).await {
        return Err(gettext(
            "The passphrase did not reach ssh-keygen; no key was kept.",
        ));
    }
    let target = request.path.clone();
    tokio::task::spawn_blocking(move || scratch.place(&target))
        .await
        .map_err(|e| e.to_string())??;
    let public = PathBuf::from(format!("{path}.pub"));
    tokio::fs::read_to_string(&public)
        .await
        .map(|text| text.trim().to_owned())
        .map_err(|error| error.to_string())
}

fn passphrase_problem() -> String {
    gettext("The passphrase must be one line of at most 1023 bytes.")
}

/// The askpass program as another process can start it: ssh-keygen starts
/// it from a process of its own, where /proc/self is ssh-keygen.
pub fn askpass_program(program: &str) -> String {
    match program.strip_prefix("/proc/self/") {
        Some(rest) => format!("/proc/{}/{rest}", std::process::id()),
        None => program.to_owned(),
    }
}

/// A new folder with mode 0700 next to the key, removed with all it holds.
struct Scratch(PathBuf);

impl Scratch {
    /// Blocking.
    fn new(next_to: &Path) -> Result<Self, String> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path = next_to.join(format!(".lotse-key-{}-{stamp}", std::process::id()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&path).map_err(|error| error.to_string())?;
        Ok(Self(path))
    }

    /// Links the key and its public part to `target` and `target.pub`. A
    /// link never replaces a file. Blocking.
    fn place(&self, target: &Path) -> Result<(), String> {
        let exists = |error: std::io::Error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                gettext("A file of this name exists already.")
            } else {
                error.to_string()
            }
        };
        let public = PathBuf::from(format!("{}.pub", target.display()));
        std::fs::hard_link(self.0.join("key"), target).map_err(exists)?;
        if let Err(error) = std::fs::hard_link(self.0.join("key.pub"), &public) {
            // Only the private part: it goes again, as it is the one just made.
            if let Err(removed) = std::fs::remove_file(target) {
                return Err(format!("{}: {removed}", target.display()));
            }
            return Err(exists(error));
        }
        Ok(())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            glib::g_warning!("lotse", "a scratch folder stays: {error}");
        }
    }
}

async fn opens_without_passphrase(path: &str) -> bool {
    let argv = ["ssh-keygen", "-y", "-P", "", "-f", path]
        .map(str::to_owned)
        .to_vec();
    matches!(output(argv, KEYGEN_TIME).await, Ok((true, _, _)))
}

async fn exists(path: &Path) -> bool {
    tokio::fs::symlink_metadata(path).await.is_ok()
}

/// ~/.ssh is made if it is missing, for the first key; another folder must
/// exist.
fn prepare_folder(folder: Option<PathBuf>) -> Result<(), String> {
    let folder = folder.ok_or_else(|| gettext("The file name cannot be used."))?;
    if folder.is_dir() {
        return Ok(());
    }
    let ssh = crate::platform::paths().home().join(".ssh");
    if folder != ssh {
        return Err(gettext("The folder does not exist."));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .map_err(|error| error.to_string())
    }
    #[cfg(not(unix))]
    std::fs::create_dir(&folder).map_err(|error| error.to_string())
}

/// The first of ~/.ssh/id_KIND, id_KIND_2, ... that does not exist. Blocking.
pub fn free_key_path(home: &Path, kind: KeyKind) -> PathBuf {
    let folder = home.join(".ssh");
    let taken = |path: &Path| {
        path.symlink_metadata().is_ok()
            || PathBuf::from(format!("{}.pub", path.display()))
                .symlink_metadata()
                .is_ok()
    };
    let mut path = folder.join(kind.file_name());
    let mut number = 2;
    while taken(&path) && number < 100 {
        path = folder.join(format!("{}_{number}", kind.file_name()));
        number += 1;
    }
    path
}

fn kind_names() -> [String; 3] {
    [
        gettext("Ed25519 (recommended)"),
        gettext("RSA, 4096 bits"),
        gettext("ECDSA, 521 bits"),
    ]
}

/// The dialog that makes a key; `done` gets the public key.
pub struct KeyDialog {
    pub dialog: adw::AlertDialog,
    pub kind: adw::ComboRow,
    pub path: adw::EntryRow,
    pub comment: adw::EntryRow,
    pub passphrase: adw::PasswordEntryRow,
    pub again: adw::PasswordEntryRow,
    pub problem: gtk::Label,
}

impl KeyDialog {
    pub fn present(
        parent: &impl IsA<gtk::Widget>,
        home: PathBuf,
        comment: &str,
        program: String,
        done: impl Fn(Result<String, String>) + 'static,
    ) -> Rc<Self> {
        let names = kind_names();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let kind = adw::ComboRow::builder()
            .title(gettext("Type"))
            .model(&gtk::StringList::new(&names))
            .build();
        let path = adw::EntryRow::builder().title(gettext("File")).build();
        let comment_row = adw::EntryRow::builder()
            .title(gettext("Comment"))
            .text(comment)
            .build();
        let passphrase = adw::PasswordEntryRow::builder()
            .title(gettext("Passphrase (optional)"))
            .build();
        let again = adw::PasswordEntryRow::builder()
            .title(gettext("Passphrase again"))
            .activates_default(true)
            .build();
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        for row in [
            kind.upcast_ref::<gtk::Widget>(),
            path.upcast_ref(),
            comment_row.upcast_ref(),
            passphrase.upcast_ref(),
            again.upcast_ref(),
        ] {
            list.append(row);
        }
        let problem = gtk::Label::builder()
            .wrap(true)
            .xalign(0.0)
            .css_classes(["error"])
            .visible(false)
            .build();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        content.append(&list);
        content.append(&problem);
        content.append(&crate::help::link(crate::help::TOOLS));
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("Generate SSH Key"))
            .body(gettext(
                "ssh-keygen makes a new key pair. The private key stays in the file; give the public key (the same name with .pub) to the servers.",
            ))
            .extra_child(&content)
            .build();
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response("generate", &gettext("_Generate"));
        dialog.set_response_appearance("generate", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("generate"));
        dialog.set_close_response("cancel");
        dialog.set_response_enabled("generate", false);
        let this = Rc::new(Self {
            dialog,
            kind,
            path,
            comment: comment_row,
            passphrase,
            again,
            problem,
        });
        // The file follows the type, unless the user typed another.
        let suggest = {
            let weak = Rc::downgrade(&this);
            let home = home.clone();
            move || {
                let Some(this) = weak.upgrade() else { return };
                let kind = KeyKind::ALL[this.kind.selected() as usize % KeyKind::ALL.len()];
                let home = home.clone();
                let weak = Rc::downgrade(&this);
                glib::spawn_future_local(async move {
                    let path = gio::spawn_blocking(move || free_key_path(&home, kind)).await;
                    if let (Some(this), Ok(path)) = (weak.upgrade(), path) {
                        this.path.set_text(&path.to_string_lossy());
                    }
                });
            }
        };
        suggest();
        this.kind.connect_selected_notify(move |_| suggest());
        let weak = Rc::downgrade(&this);
        let check = move || {
            if let Some(this) = weak.upgrade() {
                this.check();
            }
        };
        for row in [
            this.path.upcast_ref::<gtk::Editable>(),
            this.comment.upcast_ref(),
            this.passphrase.upcast_ref(),
            this.again.upcast_ref(),
        ] {
            let check = check.clone();
            row.connect_changed(move |_| check());
        }
        let weak = Rc::downgrade(&this);
        let done = Rc::new(done);
        this.dialog.connect_response(None, move |_, response| {
            let Some(this) = weak.upgrade() else { return };
            if response != "generate" {
                return;
            }
            let request = KeyRequest {
                kind: KeyKind::ALL[this.kind.selected() as usize % KeyKind::ALL.len()],
                path: PathBuf::from(this.path.text().as_str()),
                comment: this.comment.text().to_string(),
                passphrase: Secret::new(this.passphrase.text().to_string()),
            };
            this.passphrase.set_text("");
            this.again.set_text("");
            let (done, program) = (done.clone(), program.clone());
            glib::spawn_future_local(async move {
                let made = io::run(make_key(request, program)).await;
                done(made.unwrap_or_else(|| Err(gettext("ssh-keygen failed."))));
            });
        });
        // The dialog keeps the rest until it is closed.
        let keep = std::cell::RefCell::new(Some(this.clone()));
        this.dialog.connect_closed(move |_| {
            keep.take();
        });
        this.dialog.present(Some(parent));
        this
    }

    /// Says what is wrong and whether the key can be made.
    fn check(&self) {
        let (first, second) = (self.passphrase.text(), self.again.text());
        let kind = KeyKind::ALL[self.kind.selected() as usize % KeyKind::ALL.len()];
        let made = helpers::keygen_arguments(kind, &self.path.text(), &self.comment.text(), &first);
        let problem = match made {
            Err(KeyError::Path) => Some(gettext(
                "The file must be a full path, such as ~/.ssh/id_ed25519 written out.",
            )),
            Err(KeyError::Comment) => Some(gettext("The comment must be one short line.")),
            Err(KeyError::Passphrase) => Some(passphrase_problem()),
            Ok(_) if first != second => Some(gettext("The passphrases differ.")),
            Ok(_) => None,
        };
        // An empty path is not yet a mistake.
        let shown = problem.clone().filter(|_| !self.path.text().is_empty());
        self.problem.set_visible(shown.is_some());
        self.problem.set_label(&shown.unwrap_or_default());
        self.dialog
            .set_response_enabled("generate", problem.is_none());
    }
}

/// Shows the public key of a new key, to copy it.
pub fn show_public_key(
    parent: &impl IsA<gtk::Widget>,
    result: Result<String, String>,
) -> adw::AlertDialog {
    let dialog = adw::AlertDialog::builder().build();
    dialog.add_response("close", &gettext("_Close"));
    dialog.set_close_response("close");
    match result {
        Ok(key) => {
            dialog.set_heading(Some(&gettext("Key Generated")));
            dialog.set_body(&gettext(
                "This is the public key. Add it to ~/.ssh/authorized_keys on the servers.",
            ));
            let label = gtk::Label::builder()
                .label(remote::display(key.as_bytes()))
                .selectable(true)
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::Char)
                .xalign(0.0)
                .css_classes(["monospace"])
                .build();
            dialog.set_extra_child(Some(&label));
            dialog.add_response("copy", &gettext("_Copy"));
            dialog.set_default_response(Some("copy"));
            dialog.connect_response(None, move |dialog, response| {
                if response == "copy" {
                    dialog.clipboard().set_text(&key);
                }
            });
        }
        Err(text) => {
            dialog.set_heading(Some(&gettext("No Key Generated")));
            dialog.set_body(&text);
        }
    }
    dialog.present(Some(parent));
    dialog
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_of_the_checks() {
        let ping = Ping {
            sent: 4,
            received: 4,
            average: Some(0.0234),
        };
        assert_eq!(
            ping_text("h", &Ok(ping)),
            "4 of 4 answers from h, on average 0.0 ms."
        );
        let lost = Ping {
            sent: 4,
            received: 0,
            average: None,
        };
        assert!(ping_text("h\u{1b}x", &Ok(lost)).starts_with("No answer from h"));
        assert_eq!(ping_text("h", &Err(String::new())), "Ping failed.");
        assert_eq!(
            port_text("h", 22, &Port::Refused),
            "Port 22 of h is closed: the host refused the connection."
        );
        assert!(port_text("h", 22, &Port::Open(3)).contains("answer after 3 ms"));
        assert!(port_text("h", 22, &Port::Silent).contains("within 5 seconds"));
        let failed = port_text("h", 22, &Port::Failed("bad\nmore".into()));
        assert!(failed.ends_with("checked:\nbad"), "{failed}");
    }

    fn run<T>(work: impl std::future::Future<Output = T>) -> T {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("runtime")
            .block_on(work)
    }

    #[test]
    fn keys_are_linked_into_place_and_never_replace_a_file() {
        let dir = std::env::temp_dir().join(format!("lotse-place-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let made = |name: &str| {
            let scratch = Scratch::new(&dir).expect("scratch");
            std::fs::write(scratch.0.join("key"), format!("{name} private")).expect("write");
            std::fs::write(scratch.0.join("key.pub"), format!("{name} public")).expect("write");
            scratch
        };
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok();
        made("new").place(&dir.join("id")).expect("placed");
        assert_eq!(read("id").as_deref(), Some("new private"));
        assert_eq!(read("id.pub").as_deref(), Some("new public"));
        // An existing key, or only its public part: nothing is replaced.
        assert!(made("other").place(&dir.join("id")).is_err());
        assert_eq!(read("id").as_deref(), Some("new private"));
        std::fs::write(dir.join("lone.pub"), "old").expect("write");
        let refused = made("other").place(&dir.join("lone"));
        assert_eq!(
            refused,
            Err("A file of this name exists already.".to_owned())
        );
        assert_eq!(read("lone"), None);
        assert_eq!(read("lone.pub").as_deref(), Some("old"));
        // The scratch folders went.
        let mut left: Vec<String> = std::fs::read_dir(&dir)
            .expect("dir")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["id", "id.pub", "lone.pub"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn askpass_is_found_from_another_process() {
        let mapped = askpass_program("/proc/self/exe");
        assert_eq!(mapped, format!("/proc/{}/exe", std::process::id()));
        assert_eq!(askpass_program("/usr/bin/lotse"), "/usr/bin/lotse");
        // As ssh-keygen starts it: from a child, the path still leads here.
        let seen = std::process::Command::new("readlink")
            .arg(&mapped)
            .output()
            .expect("readlink");
        let own = std::fs::read_link("/proc/self/exe").expect("own");
        assert_eq!(
            String::from_utf8_lossy(&seen.stdout).trim(),
            own.to_string_lossy()
        );
    }

    #[test]
    fn ports_open_and_closed_on_this_host() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let open = listener.local_addr().expect("addr").port();
        let closed = {
            let other = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
            other.local_addr().expect("addr").port()
        };
        run(async {
            let host = "127.0.0.1".to_owned();
            assert!(matches!(
                check_port(host.clone(), open).await,
                Port::Open(_)
            ));
            assert_eq!(check_port(host, closed).await, Port::Refused);
            let unknown = check_port("no-such-host.invalid".into(), 22).await;
            assert!(matches!(unknown, Port::Failed(_)), "{unknown:?}");
        });
        drop(listener);
    }

    /// Run with: scripts/ui-test.sh, which gives the sshd tests the real ssh
    /// with a configuration of their own. Needs ping.
    #[test]
    #[ignore = "runs ping and ssh -G"]
    fn sshd_ping_and_resolve_on_this_host() {
        run(async {
            let found = ping("127.0.0.1".into()).await.expect("ping");
            assert_eq!((found.sent, found.received), (4, 4));
            assert!(found.average.is_some());
            let unknown = ping("no-such-host.invalid".into()).await;
            assert!(unknown.is_err_and(|text| !text.is_empty()));
            let target = lotse_core::ssh::Target::parse("me@127.0.0.1:2200").expect("target");
            let resolved = resolve(Place::Ssh(target)).await;
            assert_eq!(resolved, Ok(("127.0.0.1".into(), 2200)));
        });
    }

    /// Run with: scripts/ui-test.sh. Makes keys with ssh-keygen in a folder
    /// of the test, with and without a passphrase.
    #[test]
    #[ignore = "runs ssh-keygen and this program as askpass"]
    fn keys_are_made_with_the_passphrase_from_a_pipe() {
        let program = std::env::var("LOTSE_TEST_WORKER").expect("LOTSE_TEST_WORKER");
        // As on a desktop without X11: ssh-keygen must use the helper all the
        // same. SAFETY: no other thread of this test reads the environment
        // yet; the runtime starts below.
        unsafe { std::env::remove_var("DISPLAY") };
        let dir = std::env::temp_dir().join(format!("lotse-keygen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let request = |name: &str, kind, passphrase: &str| KeyRequest {
            kind,
            path: dir.join(name),
            comment: "test key".into(),
            passphrase: Secret::new(passphrase.into()),
        };
        run(async {
            let public = make_key(
                request("locked", KeyKind::Ed25519, "geheim 1 \"x\""),
                program.clone(),
            )
            .await
            .expect("key");
            assert!(public.starts_with("ssh-ed25519 ") && public.ends_with(" test key"));
            let open = make_key(request("open", KeyKind::Ecdsa, ""), program.clone())
                .await
                .expect("key");
            assert!(open.starts_with("ecdsa-sha2-nistp521 "), "{open}");
            // Never over an existing key, not even a lone public one.
            let again = make_key(request("locked", KeyKind::Ed25519, ""), program.clone()).await;
            assert!(again.is_err());
            std::fs::write(dir.join("lone.pub"), "x").expect("write");
            assert!(
                make_key(request("lone", KeyKind::Ed25519, ""), program.clone())
                    .await
                    .is_err()
            );
            assert!(!dir.join("lone").exists());
            // An askpass that fails gives ssh-keygen an empty passphrase:
            // such a key is not kept.
            let broken = make_key(
                request("broken", KeyKind::Ed25519, "x"),
                "/bin/false".into(),
            )
            .await;
            assert_eq!(
                broken,
                Err("The passphrase did not reach ssh-keygen; no key was kept.".to_owned())
            );
            assert!(!dir.join("broken").exists() && !dir.join("broken.pub").exists());
            // Longer than ssh-keygen takes whole: refused, not cut.
            let long = "p".repeat(1024);
            let refused = make_key(request("long", KeyKind::Ed25519, &long), program.clone()).await;
            assert_eq!(refused, Err(passphrase_problem()));
            assert!(!dir.join("long").exists());
            // No folder of its own.
            let missing = KeyRequest {
                path: dir.join("none/key"),
                ..request("x", KeyKind::Ed25519, "")
            };
            assert!(make_key(missing, program.clone()).await.is_err());
        });
        // The passphrase is the one that was typed, and only that one opens it.
        let opens = |key: &str, passphrase: &str| {
            std::process::Command::new("ssh-keygen")
                .args(["-y", "-P", passphrase, "-f"])
                .arg(dir.join(key))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("ssh-keygen")
                .success()
        };
        assert!(opens("locked", "geheim 1 \"x\""));
        assert!(!opens("locked", "geheim 1"));
        assert!(!opens("locked", ""));
        assert!(opens("open", ""));
        let mode = |name: &str| {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(dir.join(name))
                .expect("meta")
                .permissions()
                .mode()
                & 0o777
        };
        assert_eq!(mode("locked"), 0o600);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

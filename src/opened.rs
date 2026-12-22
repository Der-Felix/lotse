// SPDX-License-Identifier: GPL-3.0-or-later
//! Files of a server that the user opens with a program of this computer, by
//! a double click in the file browser of the sidebar. See DESIGN.md, "Opening
//! a file by double click", and decision 279.
//!
//! - Each browser (one per SSH tab) has its own folder below
//!   ~/.cache/lotse/open, mode 0700, made when the first file is opened and
//!   removed with its files when the tab closes; `remove_all` removes what
//!   is left when Lotse ends, and `clear_left` what a crashed Lotse left.
//!   The name of the folder begins with the process ID.
//! - Every opened file lies in a folder of its own in there, mode 0600 and
//!   never executable. It is opened with the program of the desktop, never
//!   run; for a type that could be run the desktop asks for the program.
//!   On Windows only documents of a fixed list open with their program;
//!   for every other type Lotse asks, and opens it as text in Notepad or
//!   shows it in its folder, never with its program (decision 378).
//! - The folder is watched. When the file changes, the user is asked whether
//!   to write it back; nothing is uploaded without that yes.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use adw::prelude::*;
use gtk::{gio, glib};
use lotse_core::files::{self, Access};
use lotse_core::remote;

use crate::i18n::gettext;
use crate::io;

/// Folders of the browsers that are open, for `remove_all`.
static FOLDERS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// How long to wait after the last event of the folder before looking: an
/// editor writes a file in more than one step.
const SETTLE: Duration = Duration::from_millis(600);

fn base() -> PathBuf {
    glib::user_cache_dir().join("lotse").join("open")
}

/// Removes the folders of all browsers, as Lotse ends, also those whose
/// removal a closed tab has started. Blocks: for the end of the program,
/// after the main loop.
pub fn remove_all() {
    let folders = FOLDERS
        .lock()
        .map(|mut folders| std::mem::take(&mut *folders))
        .unwrap_or_default();
    for folder in folders {
        remove(&folder);
    }
}

/// Removes a folder of a browser with its files. The folders inside are
/// made writable first: what a server sent cannot keep them.
fn remove(folder: &Path) {
    if std::fs::remove_dir_all(folder).is_ok() || !folder.exists() {
        return;
    }
    let mut open = vec![folder.to_owned()];
    while let Some(dir) = open.pop() {
        let _ = files::reclaim_dir(&dir);
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                open.push(entry.path());
            }
        }
    }
    let _ = std::fs::remove_dir_all(folder);
}

/// Removes the folders that a Lotse left that is no longer running, as after
/// a crash. Not on the main thread.
pub fn clear_left() {
    let _ = std::thread::Builder::new().spawn(|| {
        let base = base();
        let _ = files::reclaim_dir(&base);
        let Ok(entries) = std::fs::read_dir(&base) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let pid = name
                .to_str()
                .and_then(|name| name.split('-').next())
                .and_then(|pid| pid.parse::<u32>().ok());
            // A name without a process ID is not one of these.
            let Some(pid) = pid.filter(|pid| *pid > 0) else {
                continue;
            };
            if crate::platform::process_gone(pid) {
                remove(&entry.path());
            }
        }
    });
}

/// Size and time of the last change of a file of this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp(u64, Option<SystemTime>);

/// Size and time of the last change of the file of the server, as last seen.
pub type RemoteStamp = (Option<u64>, Option<u32>);

/// A file that was opened, and what is known of it.
pub struct File {
    pub local: PathBuf,
    /// The folder of the server and the name there.
    pub folder: Vec<u8>,
    pub name: Vec<u8>,
    /// As it was downloaded, or last written back or kept.
    stamp: Cell<Stamp>,
    remote: Cell<RemoteStamp>,
    /// A question about it is open.
    asking: Cell<bool>,
    /// The next look, after the folder is quiet again.
    pending: RefCell<Option<glib::SourceId>>,
    _monitor: gio::FileMonitor,
}

pub type Later<T> = std::pin::Pin<Box<dyn std::future::Future<Output = T>>>;

/// What `Opened` needs of its browser: asking the server and writing back.
pub trait Owner {
    /// Size and time of the file of the server now; `None` if the server
    /// cannot be asked.
    fn remote_stamp(&self, folder: &[u8], name: &[u8]) -> Later<Option<RemoteStamp>>;
    /// Writes the file back; `true` once it arrived.
    fn write_back(&self, file: &File) -> Later<bool>;
    /// Where the question is shown.
    fn anchor(&self) -> Option<gtk::Widget>;
    /// The server, as the tab names it, for the question.
    fn server(&self) -> String;
    /// Says something to the user, such as that no program opens the file.
    #[cfg_attr(test, expect(dead_code, reason = "tests record the launch"))]
    fn note(&self, text: &str);
}

/// The opened files of one browser.
#[derive(Default)]
pub struct Opened {
    folder: RefCell<Option<PathBuf>>,
    count: Cell<u32>,
    files: RefCell<Vec<Rc<File>>>,
    /// Ends with the browser.
    closed: Cell<bool>,
    /// The question that is open, closed with the browser.
    open_question: RefCell<Option<adw::AlertDialog>>,
    /// Files that were opened, instead of opening them, for the tests.
    #[cfg(test)]
    pub launched: RefCell<Vec<PathBuf>>,
    /// The questions that were asked, for the tests.
    #[cfg(test)]
    pub question: RefCell<Option<adw::AlertDialog>>,
}

impl Opened {
    /// A new folder of its own for a file that is to be downloaded and
    /// opened, mode 0700. On the runtime.
    pub async fn new_folder(&self) -> Option<PathBuf> {
        if self.closed.get() {
            return None;
        }
        // Named and registered before anything is made, so that two opens
        // at once share it and a close meanwhile finds it.
        let folder = self
            .folder
            .borrow_mut()
            .get_or_insert_with(|| {
                let name = format!("{}-{}", std::process::id(), glib::uuid_string_random());
                let folder = base().join(name);
                if let Ok(mut folders) = FOLDERS.lock() {
                    folders.push(folder.clone());
                }
                folder
            })
            .clone();
        let count = self.count.get() + 1;
        self.count.set(count);
        let below = folder.join(count.to_string());
        let made = io::run(make_private(below.clone())).await;
        if self.closed.get() {
            // Closed while it was made: it goes as well.
            let _ = std::thread::Builder::new().spawn(move || remove(&folder));
            return None;
        }
        made?.ok()?;
        Some(below)
    }

    /// Makes a downloaded file private and not executable, opens it with the
    /// program of the desktop, and watches it.
    pub async fn open(
        self: &Rc<Self>,
        owner: Weak<dyn Owner>,
        local: PathBuf,
        folder: Vec<u8>,
        name: Vec<u8>,
        remote: RemoteStamp,
    ) -> Result<(), String> {
        let path = local.clone();
        let stamp = io::run(async move {
            // A file, not what a server may have sent in its place.
            stamp_of(&path).await?;
            let at = path.clone();
            tokio::task::spawn_blocking(move || files::set_access_at(&at, Access::PRIVATE))
                .await
                .map_err(std::io::Error::other)??;
            stamp_of(&path).await
        })
        .await
        .ok_or_else(|| gettext("internal error"))?
        .map_err(|error| error.to_string())?;
        if self.closed.get() {
            return Ok(());
        }
        let Some(dir) = local.parent() else {
            return Err(gettext("internal error"));
        };
        let monitor = gio::File::for_path(dir)
            .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
            .map_err(|error| error.to_string())?;
        let file = Rc::new(File {
            local: local.clone(),
            folder,
            name,
            stamp: Cell::new(stamp),
            remote: Cell::new(remote),
            asking: Cell::new(false),
            pending: RefCell::default(),
            _monitor: monitor.clone(),
        });
        let told = owner.clone();
        let (weak_self, weak_file) = (Rc::downgrade(self), Rc::downgrade(&file));
        monitor.connect_changed(move |_, _, _, _| {
            let (Some(this), Some(file)) = (weak_self.upgrade(), weak_file.upgrade()) else {
                return;
            };
            this.soon(&file, owner.clone());
        });
        let anchor = told.upgrade().and_then(|owner| owner.anchor());
        self.files.borrow_mut().push(file);
        let path = local.clone();
        let ask = gio::spawn_blocking(move || may_run(&path))
            .await
            .unwrap_or(true);
        self.launch(&local, anchor, told, ask);
        Ok(())
    }

    /// Opens the file with the program of the desktop. A type that a program
    /// might run asks for the program: the file is not run.
    fn launch(&self, local: &Path, anchor: Option<gtk::Widget>, owner: Weak<dyn Owner>, ask: bool) {
        #[cfg(test)]
        {
            let _ = (anchor, owner, ask);
            self.launched.borrow_mut().push(local.to_owned());
        }
        #[cfg(not(test))]
        {
            // GTK does not ask on Windows: with `always_ask` its launcher
            // does nothing at all, and without it the program of the type
            // runs the file. Lotse asks itself (decision 378), on macOS as
            // well, where the Terminal runs a script that is opened.
            #[cfg(any(windows, target_os = "macos"))]
            if ask {
                ask_how_to_open(local, anchor.as_ref(), owner);
                return;
            }
            let launcher = gtk::FileLauncher::new(Some(&gio::File::for_path(local)));
            launcher.set_always_ask(ask);
            let window = anchor
                .and_then(|anchor| anchor.root())
                .and_downcast::<gtk::Window>();
            launcher.launch(window.as_ref(), gio::Cancellable::NONE, move |done| {
                if let (Err(error), Some(owner)) = (done, owner.upgrade()) {
                    // Cancelled by the user is no error.
                    if !error.matches(gtk::DialogError::Dismissed) {
                        let text = gettext("The file could not be opened: {reason}")
                            .replace("{reason}", error.message());
                        owner.note(&text);
                    }
                }
            });
        }
    }

    /// Looks at the file once its folder is quiet again.
    fn soon(self: &Rc<Self>, file: &Rc<File>, owner: Weak<dyn Owner>) {
        if let Some(source) = file.pending.take() {
            source.remove();
        }
        let (this, weak) = (Rc::downgrade(self), Rc::downgrade(file));
        let source = glib::timeout_add_local_once(SETTLE, move || {
            let (Some(this), Some(file)) = (this.upgrade(), weak.upgrade()) else {
                return;
            };
            file.pending.take();
            glib::spawn_future_local(async move { this.look(file, owner).await });
        });
        file.pending.replace(Some(source));
    }

    /// Asks whether to write the file back if it changed. A change while the
    /// question is open or the upload runs is looked at afterwards.
    async fn look(self: Rc<Self>, file: Rc<File>, owner: Weak<dyn Owner>) {
        if self.closed.get() || file.asking.get() {
            return;
        }
        let path = file.local.clone();
        let Some(Ok(now)) = io::run(async move { stamp_of(&path).await }).await else {
            // Gone, or not readable: nothing to write back.
            return;
        };
        if now == file.stamp.get() {
            return;
        }
        let Some(strong) = owner.upgrade() else {
            return;
        };
        file.asking.set(true);
        let theirs = strong.remote_stamp(&file.folder, &file.name).await;
        // Not known is not said to be changed.
        let changed_there = theirs.is_some_and(|theirs| theirs != file.remote.get());
        let server = strong.server();
        let yes = self
            .ask(&file, changed_there, strong.anchor(), &server)
            .await;
        if !yes {
            // Kept here: the next change asks again.
            file.stamp.set(now);
        } else if !self.closed.get() && strong.write_back(&file).await {
            file.stamp.set(now);
            if let Some(theirs) = strong.remote_stamp(&file.folder, &file.name).await {
                file.remote.set(theirs);
            }
        }
        // A failed upload keeps the old base: the next change asks again.
        file.asking.set(false);
        drop(strong);
        // Saved again meanwhile.
        let path = file.local.clone();
        let later = io::run(async move { stamp_of(&path).await }).await;
        if matches!(later, Some(Ok(later)) if later != now) && !self.closed.get() {
            self.soon(&file, owner);
        }
    }

    async fn ask(
        &self,
        file: &File,
        changed_there: bool,
        anchor: Option<gtk::Widget>,
        server: &str,
    ) -> bool {
        let Some(anchor) = anchor.filter(|anchor| anchor.root().is_some()) else {
            return false;
        };
        let name = remote::display(&file.name);
        let folder = remote::display(&file.folder);
        let heading = gettext("Upload the changed file?");
        let mut body = gettext(
            "“{name}” was changed on this computer. Write it back to {folder} on {server}?",
        )
        .replace("{name}", &name)
        .replace("{folder}", &folder)
        .replace("{server}", server);
        if changed_there {
            body.push(' ');
            body.push_str(&gettext(
                "The file on the server has changed since it was opened; writing back replaces that change.",
            ));
        }
        // Plain text: names come from the server.
        let dialog = adw::AlertDialog::new(Some(&heading), Some(&body));
        dialog.add_responses(&[
            ("keep", &gettext("Not Now")),
            ("upload", &gettext("Upload")),
        ]);
        dialog.set_response_appearance("upload", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("keep"));
        dialog.set_close_response("keep");
        #[cfg(test)]
        {
            *self.question.borrow_mut() = Some(dialog.clone());
        }
        *self.open_question.borrow_mut() = Some(dialog.clone());
        let answer = dialog.choose_future(Some(&anchor)).await;
        self.open_question.borrow_mut().take();
        #[cfg(test)]
        {
            self.question.borrow_mut().take();
        }
        // Closed with the tab: no.
        answer == "upload" && !self.closed.get()
    }

    /// The browser is gone: no more questions, and the folder goes with its
    /// files, on a thread. It stays registered until it is gone, so that
    /// `remove_all` removes it if Lotse ends first.
    pub fn close(&self) {
        self.closed.set(true);
        if let Some(dialog) = self.open_question.take() {
            // `close`, not `force_close`: only it gives the close response,
            // which ends the wait for the answer.
            dialog.close();
        }
        for file in self.files.take() {
            if let Some(source) = file.pending.take() {
                source.remove();
            }
        }
        let Some(folder) = self.folder.take() else {
            return;
        };
        let _ = std::thread::Builder::new().spawn(move || {
            remove(&folder);
            if !folder.exists() {
                if let Ok(mut folders) = FOLDERS.lock() {
                    folders.retain(|known| *known != folder);
                }
            }
        });
    }

    #[cfg(test)]
    pub fn folder(&self) -> Option<PathBuf> {
        self.folder.borrow().clone()
    }
}

/// Whether a program of the desktop might run a file of this name rather
/// than show it: then the desktop asks for the program.
/// - Types that a program runs: always asked, text or not (Java Web Start,
///   Windows batch files and registry files are text as well).
/// - Other non-text types that the MIME database calls executable: asked.
/// - Other text opens without asking only where the desktop opens it with
///   the program of plain text, an editor. A text type with a program of its
///   own (such as Wine or javaws) is asked.
///
/// Reads the MIME database and the program settings: not on the main thread.
#[cfg(not(any(windows, target_os = "macos")))]
pub fn may_run(local: &Path) -> bool {
    const RUN: [&str; 21] = [
        "application/x-executable",
        "application/x-sharedlib",
        "application/x-shellscript",
        "application/x-desktop",
        "application/java-archive",
        "application/x-java-jnlp-file",
        "application/x-ms-dos-executable",
        "application/x-msdownload",
        "application/x-msi",
        "application/x-bat",
        "application/x-ms-shortcut",
        "application/x-mswinurl",
        "application/x-powershell",
        "text/vbscript",
        "text/x-ms-regedit",
        "application/vnd.appimage",
        "application/vnd.debian.binary-package",
        "application/x-rpm",
        "application/vnd.flatpak",
        "application/vnd.flatpak.ref",
        "application/vnd.snap",
    ];
    let (kind, _) = gio::content_type_guess(Some(local), None);
    if RUN.iter().any(|run| gio::content_type_is_a(&kind, run)) {
        return true;
    }
    if !gio::content_type_is_a(&kind, "text/plain") {
        return gio::content_type_can_be_executable(&kind);
    }
    let program = |kind: &str| gio::AppInfo::default_for_type(kind, false).and_then(|app| app.id());
    let own = program(&kind);
    own.is_some() && own != program("text/plain")
}

/// Windows and macOS: asks what to do with a file that its program might
/// run. Lotse never gives it to that program: Notepad or the text editor
/// shows it as text, or Explorer or the Finder shows it in its folder
/// (decision 378).
#[cfg(all(any(windows, target_os = "macos"), not(test)))]
fn ask_how_to_open(local: &Path, anchor: Option<&gtk::Widget>, owner: Weak<dyn Owner>) {
    let name = local
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let dialog = adw::AlertDialog::new(
        Some(&gettext("Open “{name}”?").replace("{name}", &name)),
        Some(&if cfg!(windows) {
            gettext(
                "Windows would run a file of this type with its program. Lotse can open it as text in Notepad, or show it in its folder.",
            )
        } else {
            gettext(
                "macOS might run a file of this type. Lotse can open it as text, or show it in the Finder.",
            )
        }),
    );
    dialog.add_responses(&[
        ("cancel", &gettext("_Cancel")),
        ("folder", &gettext("Show in _Folder")),
        ("text", &gettext("Open as _Text")),
    ]);
    dialog.set_default_response(Some("text"));
    dialog.set_close_response("cancel");
    let path = local.to_owned();
    dialog.connect_response(None, move |_, response| {
        let open: fn(&Path) -> Result<(), String> = match response {
            "text" => crate::platform::open_as_text,
            "folder" => crate::platform::show_in_folder,
            _ => return,
        };
        let (path, owner) = (path.clone(), owner.clone());
        glib::spawn_future_local(async move {
            let reason = match gio::spawn_blocking(move || open(&path)).await {
                Ok(Ok(())) => return,
                Ok(Err(reason)) => reason,
                Err(_) => gettext("internal error"),
            };
            if let Some(owner) = owner.upgrade() {
                let text =
                    gettext("The file could not be opened: {reason}").replace("{reason}", &reason);
                owner.note(&text);
            }
        });
    });
    dialog.present(anchor);
}

/// Whether a file of this name is asked for on Windows and macOS: every type
/// but the documents of this list. There GLib knows only the extension, and the
/// registry decides which program opens it and whether that one runs it
/// (.js, .cmd, .hta, .lnk, .msi, …), so nothing is guessed (decision 378).
#[cfg(any(windows, target_os = "macos"))]
pub fn may_run(local: &Path) -> bool {
    const DOCUMENTS: [&str; 32] = [
        "txt", "log", "md", "markdown", "csv", "json", "yaml", "yml", "toml", "ini", "conf", "cfg",
        "diff", "patch", "pdf", "png", "jpg", "jpeg", "gif", "bmp", "webp", "tif", "tiff", "ico",
        "mp3", "wav", "ogg", "flac", "mp4", "mkv", "webm", "mov",
    ];
    let extension = local
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase);
    !extension.is_some_and(|extension| DOCUMENTS.contains(&extension.as_str()))
}

/// Makes a folder and those above it that are missing, each 0700.
async fn make_private(folder: PathBuf) -> std::io::Result<()> {
    tokio::task::spawn_blocking(move || files::create_private_dirs(&folder))
        .await
        .map_err(std::io::Error::other)?
}

async fn stamp_of(path: &Path) -> std::io::Result<Stamp> {
    let found = tokio::fs::symlink_metadata(path).await?;
    if !found.is_file() {
        return Err(std::io::Error::other("not a file"));
    }
    Ok(Stamp(found.len(), found.modified().ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On Windows and macOS only documents open without the question; the rest, also
    /// text that a program runs, asks (decision 378).
    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn only_documents_open_without_asking() {
        for name in [
            "notes.txt",
            "A.PDF",
            "d.png",
            "readme.md",
            "x.log",
            "c.conf",
        ] {
            assert!(!may_run(Path::new(name)), "{name}");
        }
        for name in [
            "a.js",
            "a.cmd",
            "a.bat",
            "a.exe",
            "a.vbs",
            "a.hta",
            "a.ps1",
            "a.lnk",
            "a.msi",
            "a.scr",
            "a.wsf",
            "a.reg",
            "a.jar",
            "a.py",
            "a.html",
            "a.xml",
            "a.url",
            "a.txt.exe",
            "noextension",
            ".txt",
        ] {
            assert!(may_run(Path::new(name)), "{name}");
        }
    }

    /// Run with: scripts/ui-test.sh. Text opens in its editor; what a
    /// program might run makes the desktop ask for the program.
    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    #[ignore = "needs shared-mime-info"]
    fn only_what_might_run_asks_for_the_program() {
        // Plain text and types that no program runs; text with a program of
        // its own depends on the desktop and is left out here.
        for name in ["notes.txt", "c.conf", "d.png", "e.pdf"] {
            assert!(!may_run(Path::new(name)), "{name}");
        }
        for name in [
            "run.sh",
            "x.desktop",
            "app.jar",
            "setup.exe",
            "tool.AppImage",
            "p.deb",
            // Text, and still run by programs: the list comes first.
            "a.jnlp",
            "a.bat",
            "a.reg",
            "a.url",
            "a.lnk",
            "a.ps1",
            "a.vbs",
            "a.py",
            "a.flatpak",
            "a.flatpakref",
            "a.snap",
        ] {
            assert!(may_run(Path::new(name)), "{name}");
        }
    }
}

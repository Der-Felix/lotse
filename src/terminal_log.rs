// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes what a terminal shows into a file. The file is written by a thread
//! of its own, so that a slow disk does not hold the window up.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use gtk::prelude::*;

/// How long the end of the program waits for the last lines to be written.
const LAST_WORDS: Duration = Duration::from_secs(2);

/// A recording that runs. It ends when this is dropped; what was handed over
/// until then is written.
pub struct Log {
    path: PathBuf,
    lines: Sender<String>,
    failure: Arc<Mutex<Option<String>>>,
    /// Closed by the writer when it has ended.
    done: Receiver<()>,
}

/// Opens the file for a recording, which replaces what is in it, as the file
/// chooser has asked. A new file can be read by the user alone. Only a
/// regular file is taken, and no symbolic link. Blocking.
pub fn open(path: &Path) -> io::Result<File> {
    open_with(path, false)
}

/// The same for a file that must not exist yet.
pub fn open_new(path: &Path) -> io::Result<File> {
    open_with(path, true)
}

fn open_with(path: &Path, new: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).mode(0o600);
    if new {
        options.create_new(true);
    } else {
        options.create(true).truncate(true);
    }
    // Not blocking, in case it is a pipe that nobody reads.
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    Ok(file)
}

impl Log {
    pub fn start(path: PathBuf, mut file: File) -> Self {
        let (lines, received) = mpsc::channel::<String>();
        let failure = Arc::new(Mutex::new(None));
        let report = failure.clone();
        let (ended, done) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            // Dropped when the thread ends, which is what `finish` waits for.
            let _ended = ended;
            for text in received {
                let written = file.write_all(text.as_bytes()).and_then(|()| file.flush());
                if let Err(err) = written {
                    let mut failure = report.lock().unwrap_or_else(PoisonError::into_inner);
                    *failure = Some(err.to_string());
                    return;
                }
            }
        });
        Self {
            path,
            lines,
            failure,
            done,
        }
    }

    /// Ends the recording at the end of the program: the program stays until
    /// what was handed over is written, but not for longer than a moment.
    pub fn finish(self) {
        let Self { lines, done, .. } = self;
        drop(lines);
        let hold = gtk::gio::Application::default().map(|app| app.hold());
        let limit = Instant::now() + LAST_WORDS;
        gtk::glib::spawn_future_local(async move {
            while Instant::now() < limit && matches!(done.try_recv(), Err(TryRecvError::Empty)) {
                gtk::glib::timeout_future(Duration::from_millis(10)).await;
            }
            drop(hold);
        });
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Hands text to the writer. An error says that the file could not be
    /// written before; nothing more is written then.
    pub fn write(&self, text: String) -> Result<(), String> {
        let failure = self.failure.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(reason) = failure.clone() {
            return Err(reason);
        }
        drop(failure);
        if !text.is_empty() {
            // Fails only if the writer has ended, which the next call reports.
            let _ = self.lines.send(text);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn wait_for(path: &Path, text: &str) {
        let end = Instant::now() + Duration::from_secs(10);
        while std::fs::read_to_string(path).unwrap_or_default() != text {
            assert!(Instant::now() < end, "not written: {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_recording_is_private_and_replaces_what_is_there() {
        let dir = std::env::temp_dir().join(format!("lotse-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("a.log");
        let log = Log::start(path.clone(), open(&path).expect("open"));
        assert_eq!(log.path(), path);
        log.write("one\n".into()).expect("write");
        log.write(String::new()).expect("write");
        log.write("two\n".into()).expect("write");
        drop(log);
        wait_for(&path, "one\ntwo\n");
        let mode = std::fs::metadata(&path).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        // A second recording replaces the file.
        let log = Log::start(path.clone(), open(&path).expect("open"));
        log.write("three\n".into()).expect("write");
        drop(log);
        wait_for(&path, "three\n");
        // Not into something that is no file.
        std::os::unix::fs::symlink(&path, dir.join("link")).expect("link");
        assert!(open(&dir.join("link")).is_err());
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "three\n");
        assert!(open(&dir).is_err());
        // A file that cannot be written is said with the next lines.
        let full = Log::start(
            "/dev/full".into(),
            File::options().write(true).open("/dev/full").expect("open"),
        );
        full.write("x\n".into()).expect("first");
        let end = Instant::now() + Duration::from_secs(10);
        while full.write("y\n".into()).is_ok() {
            assert!(Instant::now() < end, "no failure");
            std::thread::sleep(Duration::from_millis(5));
        }
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}

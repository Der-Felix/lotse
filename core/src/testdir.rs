// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders of the unit tests in the folder for temporary files, which
//! the tests remove themselves, as the UI tests do (scripts/ui-test.sh).
//!
//! - A test that passes removes its folder when its `TestDir` is dropped.
//! - A test that fails (panics) keeps its folder, marks it with the file
//!   `KEPT`, and names its path on its error output, which cargo prints
//!   with the failure.
//! - A run that was broken off (Ctrl+C, a kill) leaves its folders without
//!   that mark. The first `TestDir` of a later run removes every folder
//!   `lotse-unit-PID-*` of this user whose process is gone and that has no
//!   mark.
//!
//! Only for tests: the module is built with `cfg(test)` in this crate and
//! with the feature `test-support` for the tests of the program. The sweep
//! runs on Unix only; elsewhere the folders of runs broken off stay.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The start of the name of every folder of a unit test.
pub const PREFIX: &str = "lotse-unit-";
/// The file that marks the folder of a failed test as kept.
pub const KEPT: &str = "KEPT";

/// A folder of its own for one test, below the folder for temporary
/// files: `lotse-unit-PID-N-NAME`. Removed on drop unless the test fails.
#[derive(Debug)]
pub struct TestDir {
    path: PathBuf,
}

impl TestDir {
    /// Makes a new, empty folder for the test `name` (letters, digits and
    /// `-`, short: some tests put sockets in it).
    pub fn new(name: &str) -> Self {
        static SWEEP: Once = Once::new();
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        SWEEP.call_once(|| sweep(&std::env::temp_dir()));
        loop {
            let number = COUNT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("{PREFIX}{}-{number}-{name}", std::process::id()));
            // Left by an earlier process of the same number: kept after a
            // failure stays, anything else goes.
            if fs::symlink_metadata(&path).is_ok() {
                if path.join(KEPT).exists() {
                    continue;
                }
                remove(&path);
            }
            #[cfg_attr(not(unix), expect(unused_mut))]
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
            // Not create_dir_all: a folder that is there already (of
            // another user, say) is not taken over.
            builder.create(&path).expect("the folder of the test");
            return Self { path };
        }
    }

    /// The folder.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl std::ops::Deref for TestDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for TestDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let marked = fs::write(
                self.path.join(KEPT),
                "The test that made this folder failed; it is kept to be looked at.\n",
            );
            if let Err(error) = marked {
                eprintln!(
                    "testdir: cannot mark the folder as kept ({error}); the next run removes it"
                );
            }
            eprintln!("######");
            eprintln!("###### The test failed; its folder is kept:");
            eprintln!("###### {}", self.path.display());
            eprintln!("######");
        } else {
            remove(&self.path);
        }
    }
}

/// Removes a folder, also one that a test made read-only inside.
fn remove(path: &Path) {
    writable(path);
    if let Err(error) = fs::remove_dir_all(path) {
        if path.exists() {
            eprintln!("testdir: cannot remove {}: {error}", path.display());
        }
    }
}

/// Gives the owner the right to change every folder below `path` (not
/// through symbolic links), so that what is in it can be removed.
fn writable(path: &Path) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if !meta.is_dir() {
        return;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        if mode & 0o700 != 0o700 {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode | 0o700));
        }
    }
    #[cfg(not(unix))]
    if meta.permissions().readonly() {
        let mut permissions = meta.permissions();
        #[expect(
            clippy::permissions_set_readonly_false,
            reason = "Windows has no mode bits to open to others"
        )]
        permissions.set_readonly(false);
        let _ = fs::set_permissions(path, permissions);
    }
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            writable(&entry.path());
        }
    }
}

/// The process number in the name of a folder of a unit test.
#[cfg(unix)]
fn pid_of(name: &str) -> Option<u32> {
    name.strip_prefix(PREFIX)?.split('-').next()?.parse().ok()
}

/// Whether the process `pid` runs (also one of another user).
#[cfg(unix)]
fn running(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY: signal 0 only checks that the process exists.
    let found = unsafe { libc::kill(pid, 0) } == 0;
    found || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Removes the folders that runs broken off left in `temp`: those of this
/// user, named by a process that is gone, without the mark of a failure.
#[cfg(not(unix))]
fn sweep(_temp: &Path) {}

/// Removes the folders that runs broken off left in `temp`: those of this
/// user, named by a process that is gone, without the mark of a failure.
#[cfg(unix)]
fn sweep(temp: &Path) {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: getuid has no preconditions.
    let me = unsafe { libc::getuid() };
    let Ok(entries) = fs::read_dir(temp) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(pid_of) else {
            continue;
        };
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_dir() || meta.uid() != me {
            continue;
        }
        if pid == 0 || running(pid) || path.join(KEPT).exists() {
            continue;
        }
        remove(&path);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn a_folder_goes_when_the_test_passes_and_stays_when_it_fails() {
        let kept = {
            let dir = TestDir::new("passes");
            fs::create_dir_all(dir.join("ro/inner")).expect("dir");
            fs::write(dir.join("ro/inner/file"), "x").expect("write");
            fs::set_permissions(dir.join("ro"), fs::Permissions::from_mode(0o500)).expect("mode");
            let path = dir.to_path_buf();
            drop(dir);
            assert!(!path.exists(), "removed, read-only folder inside and all");
            // A failing test: the folder stays, with the mark.
            let (sender, receiver) = std::sync::mpsc::channel();
            let result = std::thread::spawn(move || {
                let dir = TestDir::new("fails");
                sender.send(dir.to_path_buf()).expect("send");
                panic!("a failing test, on purpose");
            })
            .join();
            assert!(result.is_err());
            receiver.recv().expect("path")
        };
        assert!(kept.join(KEPT).exists(), "{}", kept.display());
        remove(&kept);
        assert!(!kept.exists());
    }

    #[test]
    fn a_sweep_removes_what_a_run_broken_off_left_and_nothing_else() {
        let temp = TestDir::new("sweep");
        // A process number that is not running: above the largest one the
        // system gives (pid_max is at most 4194304).
        let gone = temp.join(format!("{PREFIX}4194305-0-left"));
        let failed = temp.join(format!("{PREFIX}4194305-1-failed"));
        let running = temp.join(format!("{PREFIX}{}-9-running", std::process::id()));
        let other = temp.join("lotse-unit-x-0-name");
        let file = temp.join(format!("{PREFIX}4194305-2-file"));
        for dir in [&gone, &failed, &running, &other] {
            fs::create_dir_all(dir.join("sub")).expect("dir");
        }
        fs::set_permissions(gone.join("sub"), fs::Permissions::from_mode(0o500)).expect("mode");
        fs::write(failed.join(KEPT), "").expect("mark");
        fs::write(&file, "").expect("file");
        sweep(&temp);
        assert!(!gone.exists(), "left by a run that was broken off");
        assert!(failed.exists(), "kept after a failure");
        assert!(running.exists(), "of a process that runs");
        assert!(other.exists(), "not a process number");
        assert!(file.exists(), "not a folder");
    }

    #[test]
    fn the_process_number_is_read_from_the_name() {
        assert_eq!(pid_of("lotse-unit-123-4-name-with-dashes"), Some(123));
        assert_eq!(pid_of("lotse-unit-x-4-name"), None);
        assert_eq!(pid_of("lotse-ui.abc"), None);
    }
}

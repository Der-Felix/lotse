// SPDX-License-Identifier: GPL-3.0-or-later
//! The OpenSSH that Windows brings along. It cannot share connections
//! (no ControlMaster): every tab, file browser and tunnel logs in by itself.

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command as Process, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use lotse_core::command::Command;
use lotse_core::platform::Paths;
use lotse_core::ssh::{self, Endpoint, Launcher, Resolved, Target};

use super::CREATE_NO_WINDOW;
use super::paths::SystemPaths;
use crate::i18n::gettext;

const RESOLVE_TIME: Duration = Duration::from_secs(10);

/// Lotse's own ssh configuration as ssh is given it. OpenSSH for Windows
/// writes the path of -F into the command for a jump host without quotes,
/// where a space splits it: a path with one becomes its 8.3 short name
/// (decision 359). Where the drive makes no short names, the path stays,
/// with a note that jump hosts fail.
pub fn config_path(path: &Path) -> Result<PathBuf, String> {
    let spaced = |path: &Path| {
        path.as_os_str()
            .to_string_lossy()
            .contains(char::is_whitespace)
    };
    if !spaced(path) {
        return Ok(path.to_owned());
    }
    match short_name(path) {
        Some(short) if !spaced(&short) => Ok(short),
        _ => {
            let text = gettext(
                "The ssh configuration of Lotse is in a folder with a space and has no short name: {path}. Sessions with jump hosts cannot be opened.",
            );
            Err(text.replace("{path}", &path.display().to_string()))
        }
    }
}

/// The 8.3 short name of an existing file, if the drive has one.
fn short_name(path: &Path) -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;

    let long: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buffer = vec![0u16; 1024];
    let size = u32::try_from(buffer.len()).ok()?;
    // SAFETY: a terminated name and a buffer of the size given; Windows
    // writes at most that many characters and returns how many.
    let written = unsafe { GetShortPathNameW(long.as_ptr(), buffer.as_mut_ptr(), size) };
    let written = usize::try_from(written).ok()?;
    if written == 0 || written >= buffer.len() {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(&buffer[..written])))
}

pub struct OpenSsh;

impl Launcher for OpenSsh {
    fn sharing(&self) -> Result<(), String> {
        Err(gettext(
            "OpenSSH for Windows cannot share connections; each one logs in by itself",
        ))
    }

    fn prepare(&self) -> Result<PathBuf, String> {
        self.sharing().map(|()| PathBuf::new())
    }

    fn command(&self, target: &Target, _control_dir: Option<&Path>) -> Command {
        ssh::command(target, None)
    }

    fn sftp_login_command(&self, tab: &[String]) -> Option<Vec<String>> {
        ssh::sftp_login_command(tab)
    }

    fn resolve(&self, target: &Target, _control_dir: Option<&Path>) -> Resolved {
        let Some(text) = settings(target) else {
            return Resolved::default();
        };
        Resolved {
            control_path: None,
            endpoint: Endpoint::from_settings(&text),
            jumps: ssh::jumps_from_settings(&text),
            log_level: text
                .lines()
                .find_map(|l| l.strip_prefix("loglevel "))
                .map(|level| level.trim().to_ascii_lowercase()),
        }
    }
}

/// The settings that `ssh -G` gives for the command of a tab. Blocking.
fn settings(target: &Target) -> Option<String> {
    let command = OpenSsh.command(target, None);
    let argv = command.argv;
    let mut process = Process::new(argv.first()?);
    process
        .arg("-G")
        .args(&argv[1..])
        .envs(command.env)
        .current_dir(SystemPaths.home())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    let mut child = process.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        if stdout.read_to_string(&mut text).is_ok() {
            let _ = sender.send(text);
        }
    });
    wait(child, RESOLVE_TIME);
    receiver.recv_timeout(Duration::from_secs(1)).ok()
}

/// Waits for a process and ends it if it takes too long.
fn wait(mut child: Child, time: Duration) {
    let limit = Instant::now() + time;
    while matches!(child.try_wait(), Ok(None)) {
        if Instant::now() >= limit {
            let _ = child.kill();
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connections_are_never_shared() {
        assert!(OpenSsh.sharing().is_err());
        assert_eq!(ssh::prepare(&OpenSsh), Ok(None));
        let argv = OpenSsh
            .command(&Target::alias("t"), Some(Path::new("C:/x")))
            .argv;
        assert!(argv.iter().any(|a| a == "ControlPath=none"), "{argv:?}");
        assert!(OpenSsh.check_command(Path::new("C:/x")).is_none());
        assert!(OpenSsh.sftp_command(Path::new("C:/x")).is_none());
        // The files log in by themselves instead.
        let files = OpenSsh.sftp_login_command(&argv).expect("files");
        assert_eq!(files[files.len() - 2..], ["t", "sftp"]);
    }

    #[test]
    fn a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name() {
        let dir = lotse_core::testdir::TestDir::new("short-name");
        let plain = dir.join("ssh_config");
        std::fs::write(&plain, "Host a\n").expect("write");
        assert_eq!(config_path(&plain), Ok(plain.clone()));
        let spaced = dir.join("with space");
        std::fs::create_dir(&spaced).expect("dir");
        let file = spaced.join("ssh_config");
        std::fs::write(&file, "Host a\n").expect("write");
        match config_path(&file) {
            // The drive makes short names: the same file, without a space.
            Ok(short) => {
                assert!(!short.to_string_lossy().contains(' '), "{short:?}");
                assert_eq!(std::fs::read(&short).expect("read"), b"Host a\n");
            }
            // It does not: a note that names the path.
            Err(note) => assert!(note.contains("with space"), "{note}"),
        }
    }
}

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
}

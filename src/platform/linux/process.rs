// SPDX-License-Identifier: GPL-3.0-or-later
//! Processes, sockets and ports, as Linux has them.

use std::io;
use std::os::fd::{FromRawFd, OwnedFd};
use std::path::Path;

use lotse_core::tunnels;

/// What starts a program that ignores SIGHUP; the program follows.
pub const IGNORE_HANGUP: &[&str] = &["env", "--ignore-signal=HUP"];

/// The longest path of a socket in bytes, without the final zero.
pub const SOCKET_PATH_MAX: usize = 107;

/// The kinds of locks.
pub const READ_LOCK: libc::c_int = libc::F_RDLCK;
pub const WRITE_LOCK: libc::c_int = libc::F_WRLCK;

/// stty names the device with it.
pub const STTY_DEVICE: &str = "-F";

/// A new socket that does not block and that no program inherits.
pub fn unix_socket() -> io::Result<OwnedFd> {
    let flags = libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK;
    // SAFETY: a plain call; the descriptor is new and ours.
    unsafe {
        let fd = libc::socket(libc::AF_UNIX, flags, 0);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(OwnedFd::from_raw_fd(fd))
    }
}

/// The directory of `Paths::runtime` is made by the system.
pub fn prepare_runtime(_dir: &Path) -> Result<(), String> {
    Ok(())
}

fn stat(pid: u32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()
}

/// Whether a process still runs: it exists and has not ended.
pub fn alive(pid: u32) -> bool {
    let Some(stat) = stat(pid) else {
        return false;
    };
    let state = stat
        .rfind(')')
        .and_then(|end| stat[end + 1..].split_whitespace().next());
    !matches!(state, None | Some("Z" | "X" | "x"))
}

/// Runs in the new process of a terminal, before its program: nothing to do.
pub fn prepare_terminal() {}

/// The parent of a process.
pub fn parent_of(pid: u32) -> Option<u32> {
    parent_in_stat(&stat(pid)?)
}

/// The parent process in a line of /proc/PID/stat: the second field after
/// the name, which is in parentheses and may hold any character.
fn parent_in_stat(stat: &str) -> Option<u32> {
    let (_, rest) = stat.rsplit_once(')')?;
    rest.split_whitespace().nth(1)?.parse().ok()
}

/// The last argument that a process was started with.
pub fn last_argument(pid: u32) -> Option<String> {
    let line = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let last = line.split(|b| *b == 0).rfind(|arg| !arg.is_empty())?;
    Some(String::from_utf8_lossy(last).into_owned())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_are_read_from_proc() {
        assert_eq!(parent_in_stat("42 (ssh) S 7 42 42 0 -1"), Some(7));
        assert_eq!(parent_in_stat("42 (a) b (c) S 9 42 42 0"), Some(9));
        assert_eq!(parent_in_stat("42 (ssh"), None);
        let own = std::process::id();
        assert!(alive(own) && !alive(u32::MAX));
        assert_eq!(parent_of(own), Some(std::os::unix::process::parent_id()));
        assert_eq!(last_argument(own), std::env::args().next_back());
    }
}

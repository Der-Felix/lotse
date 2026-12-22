// SPDX-License-Identifier: GPL-3.0-or-later
//! Processes, sockets and ports, as macOS has them.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::Path;
use std::process::{Command, Stdio};

use lotse_core::files;

/// What starts a program that ignores SIGHUP; the program follows. `env` of
/// macOS cannot do it. A signal that sh ignores stays ignored in what it
/// becomes with exec, and the process stays the same one.
pub const IGNORE_HANGUP: &[&str] = &["sh", "-c", "trap '' HUP; exec \"$@\"", "sh"];

/// The longest path of a socket in bytes, without the final zero.
pub const SOCKET_PATH_MAX: usize = 103;

/// The kinds of locks.
pub const READ_LOCK: libc::c_int = libc::F_RDLCK as libc::c_int;
pub const WRITE_LOCK: libc::c_int = libc::F_WRLCK as libc::c_int;

/// stty names the device with it.
pub const STTY_DEVICE: &str = "-f";

/// A new socket that does not block and that no program inherits. Between the
/// two calls a program that is started at that moment could inherit it: it is
/// connected to nothing then.
pub fn unix_socket() -> io::Result<OwnedFd> {
    // SAFETY: plain calls; the descriptor is new and ours.
    unsafe {
        let fd = libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let socket = OwnedFd::from_raw_fd(fd);
        let fd = socket.as_raw_fd();
        if libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) < 0
            || libc::fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK) < 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(socket)
    }
}

/// The most files that Lotse and what it starts may have open; the usual limit
/// of a program on macOS is 256, that of a shell often much higher.
const MAX_FILES: libc::rlim_t = 10_240;

/// Lowers a high limit of open files to `MAX_FILES`. VTE keeps 8 bytes for each
/// file that may be open on the stack when it starts a process (`fdwalk` in
/// its src/missing.cc): from about a million on that is more than the whole
/// stack, and every terminal would end at once; without a limit VTE refuses.
/// A shell passes its limit on to a Lotse that is started in it.
pub fn limit_open_files() {
    // SAFETY: plain calls with a structure of our own.
    unsafe {
        let mut limit: libc::rlimit = std::mem::zeroed();
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) == 0 && limit.rlim_cur > MAX_FILES {
            limit.rlim_cur = MAX_FILES;
            libc::setrlimit(libc::RLIMIT_NOFILE, &limit);
        }
    }
}

/// Runs in the new process of a terminal, before its program: says that input
/// is UTF-8. VTE does it as well, but only once the program runs, through its
/// own side of the terminal, and macOS then drops what the program has written
/// and VTE has not read yet: the first prompt, or a question of ssh. When it is
/// said already, VTE changes nothing.
pub fn prepare_terminal() {
    say_utf8(libc::STDIN_FILENO);
}

/// Only calls that are allowed between fork and exec.
fn say_utf8(terminal: libc::c_int) {
    // SAFETY: plain calls with a structure of our own.
    unsafe {
        let mut settings: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(terminal, &mut settings) == 0 {
            settings.c_iflag |= libc::IUTF8;
            libc::tcsetattr(terminal, libc::TCSANOW, &settings);
        }
    }
}

/// Makes the directory of `Paths::runtime`, which macOS does not. Blocking.
pub fn prepare_runtime(dir: &Path) -> Result<(), String> {
    files::create_private_dirs(dir).map_err(|error| error.to_string())
}

/// What the system says about a process of this user.
fn info(pid: u32) -> Option<libc::proc_bsdinfo> {
    let pid = libc::c_int::try_from(pid).ok()?;
    let size = libc::c_int::try_from(size_of::<libc::proc_bsdinfo>()).ok()?;
    // SAFETY: an all-zero structure is valid, and the call writes at most the
    // size that is passed along.
    unsafe {
        let mut info: libc::proc_bsdinfo = std::mem::zeroed();
        let got = libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size);
        (got == size).then_some(info)
    }
}

/// Whether a process still runs: it exists and has not ended.
pub fn alive(pid: u32) -> bool {
    info(pid).is_some_and(|info| info.pbi_status != libc::SZOMB)
}

/// The parent of a process.
pub fn parent_of(pid: u32) -> Option<u32> {
    info(pid).map(|info| info.pbi_ppid)
}

/// The last argument that a process was started with.
pub fn last_argument(pid: u32) -> Option<String> {
    last_of(&arguments(pid)?)
}

/// What KERN_PROCARGS2 says: the number of arguments, the path of the program,
/// zeros, then the arguments and the environment, each with a final zero.
fn arguments(pid: u32) -> Option<Vec<u8>> {
    let pid = libc::c_int::try_from(pid).ok()?;
    let mut name = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    // The most that the arguments and the environment may take (ARG_MAX).
    let mut bytes = vec![0_u8; 1024 * 1024];
    let mut size = bytes.len();
    // SAFETY: three numbers, and a buffer of the size that is passed along.
    let rc = unsafe {
        libc::sysctl(
            name.as_mut_ptr(),
            3,
            bytes.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 {
        return None;
    }
    bytes.truncate(size);
    Some(bytes)
}

fn last_of(bytes: &[u8]) -> Option<String> {
    let (count, rest) = bytes.split_first_chunk::<4>()?;
    let count = usize::try_from(i32::from_ne_bytes(*count)).ok()?;
    let path = rest.iter().position(|b| *b == 0)?;
    let rest = &rest[path..];
    let start = rest.iter().position(|b| *b != 0)?;
    let last = rest[start..]
        .split(|b| *b == 0)
        .take(count)
        .filter(|arg| !arg.is_empty())
        .last()?;
    Some(String::from_utf8_lossy(last).into_owned())
}

/// The program that listens on a port, with its process, if it is one of
/// this user. Blocking.
pub fn port_user(port: u16) -> Option<(String, u32)> {
    let out = Command::new("/usr/sbin/lsof")
        .args(["-nP", "-a", "-sTCP:LISTEN", "-Fpc"])
        .arg(format!("-iTCP:{port}"))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    first_user(&String::from_utf8_lossy(&out.stdout))
}

/// The first process in the output of `lsof -Fpc`: a line `pNUMBER`, then a
/// line `cNAME`.
fn first_user(output: &str) -> Option<(String, u32)> {
    let mut lines = output.lines();
    let pid = lines.find_map(|line| line.strip_prefix('p')?.parse().ok())?;
    let name = lines.find_map(|line| line.strip_prefix('c')).unwrap_or("");
    let name = lotse_core::askpass::clean(name.trim()).replace('\n', " ");
    Some((name, pid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_are_asked_of_the_system() {
        let own = std::process::id();
        assert!(alive(own) && !alive(u32::MAX));
        assert_eq!(parent_of(own), Some(std::os::unix::process::parent_id()));
        assert_eq!(last_argument(own), std::env::args().next_back());
    }

    /// What VTE looks at on its side before it would drop output.
    #[test]
    fn a_terminal_is_said_to_be_utf8_without_losing_output() {
        let (mut ours, mut theirs) = (0, 0);
        let null: *mut libc::c_void = std::ptr::null_mut();
        // SAFETY: two new descriptors, which are ours from then on.
        let (ours, theirs) = unsafe {
            let done = libc::openpty(
                &mut ours,
                &mut theirs,
                null.cast(),
                null.cast(),
                null.cast(),
            );
            assert_eq!(done, 0);
            (OwnedFd::from_raw_fd(ours), OwnedFd::from_raw_fd(theirs))
        };
        let utf8 = || {
            // SAFETY: as in say_utf8.
            unsafe {
                let mut settings: libc::termios = std::mem::zeroed();
                assert_eq!(libc::tcgetattr(ours.as_raw_fd(), &mut settings), 0);
                settings.c_iflag & libc::IUTF8 != 0
            }
        };
        assert!(!utf8());
        let mut theirs = std::fs::File::from(theirs);
        io::Write::write_all(&mut theirs, b"first").expect("write");
        say_utf8(theirs.as_raw_fd());
        assert!(utf8());
        let mut text = [0; 5];
        io::Read::read_exact(&mut std::fs::File::from(ours), &mut text).expect("read");
        assert_eq!(&text, b"first");
    }

    /// In a process of its own, since the limit is one of the whole process.
    #[test]
    fn a_high_limit_of_open_files_is_lowered() {
        use std::os::unix::process::CommandExt;
        let limit_after = |before: libc::rlim_t| {
            let mut command = Command::new("sh");
            command.args(["-c", "ulimit -Sn"]);
            // SAFETY: only getrlimit and setrlimit, between fork and exec.
            unsafe {
                command.pre_exec(move || {
                    let mut limit: libc::rlimit = std::mem::zeroed();
                    libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit);
                    limit.rlim_cur = before;
                    if libc::setrlimit(libc::RLIMIT_NOFILE, &limit) != 0 {
                        return Err(io::Error::last_os_error());
                    }
                    limit_open_files();
                    Ok(())
                });
            }
            let out = command.output().expect("sh");
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        };
        assert_eq!(limit_after(20_000), "10240");
        assert_eq!(limit_after(256), "256");
    }

    #[test]
    fn arguments_and_ports_are_read() {
        let mut bytes = 2_i32.to_ne_bytes().to_vec();
        bytes.extend(b"/usr/bin/ssh\0\0\0\0ssh\0host\0HOME=/x\0");
        assert_eq!(last_of(&bytes).as_deref(), Some("host"));
        assert_eq!(last_of(b"\x01"), None);
        assert_eq!(
            first_user("p42\ncssh\nf3\np50\ncother\n"),
            Some(("ssh".to_owned(), 42))
        );
        assert_eq!(first_user(""), None);
    }

    /// The program keeps its number and ignores the hangup.
    #[test]
    fn a_program_ignores_the_hangup() {
        use std::os::unix::process::ExitStatusExt;
        let mut child = Command::new(IGNORE_HANGUP[0])
            .args(&IGNORE_HANGUP[1..])
            .args(["sleep", "1"])
            .spawn()
            .expect("start");
        std::thread::sleep(std::time::Duration::from_millis(300));
        let pid = libc::pid_t::try_from(child.id()).expect("pid");
        // SAFETY: a signal to the child, which was not waited for yet.
        assert_eq!(unsafe { libc::kill(pid, libc::SIGHUP) }, 0);
        let status = child.wait().expect("wait");
        assert_eq!((status.signal(), status.code()), (None, Some(0)));
    }
}

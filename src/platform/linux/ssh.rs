//! OpenSSH, with shared connections through control sockets.

use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command as Process, Stdio};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use gtk::glib;
use lotse_core::command::Command;
use lotse_core::files;
use lotse_core::platform::Paths;
use lotse_core::ssh::{self, Endpoint, Launcher, Resolved, Target};
use lotse_core::tunnels::Tunnel;

use super::paths::LinuxPaths;
use crate::i18n::gettext;

/// Room for `/`, the 40 characters of %C and the 17-character suffix ssh adds
/// while creating the socket, within the 107 usable bytes of sun_path.
const MAX_DIR_LEN: usize = 107 - 1 - 40 - 17;

pub struct OpenSsh;

impl Launcher for OpenSsh {
    fn sharing(&self) -> Result<(), String> {
        Ok(())
    }

    fn prepare(&self) -> Result<PathBuf, String> {
        let dir = prepare_control_dir(LinuxPaths.runtime())?;
        if !ensure_lock(&dir) {
            return Err(gettext("the lock file cannot be used"));
        }
        Ok(dir)
    }

    fn command(&self, target: &Target, control_dir: Option<&Path>) -> Command {
        ssh::command(target, control_dir)
    }

    fn start_up(&self) {
        let Ok(dir) = prepare_control_dir(LinuxPaths.runtime()) else {
            return;
        };
        if !ensure_lock(&dir) {
            glib::g_warning!("lotse", "no lock: ssh connections are not shared");
            return;
        }
        alone(&dir, || {
            end(&sockets(&dir), END_TIME);
            for path in sockets(&dir) {
                if is_dead(&path) {
                    let _ = fs::remove_file(path);
                }
            }
        });
    }

    fn resolve(&self, target: &Target, control_dir: Option<&Path>) -> Resolved {
        let Some(text) = settings(target, control_dir) else {
            return Resolved::default();
        };
        let path = control_dir.and_then(|dir| {
            text.lines()
                .find_map(|l| l.strip_prefix("controlpath "))
                .map(PathBuf::from)
                .filter(|path| path.parent() == Some(dir) && is_socket_name(path))
        });
        Resolved {
            control_path: path,
            endpoint: Endpoint::from_settings(&text),
            jumps: ssh::jumps_from_settings(&text),
        }
    }

    fn end(&self, control_paths: &[PathBuf]) {
        if let Ok(dir) = prepare_control_dir(LinuxPaths.runtime()) {
            alone(&dir, || end(control_paths, END_TIME));
        }
    }

    fn shut_down(&self) {
        if let Ok(dir) = prepare_control_dir(LinuxPaths.runtime()) {
            alone(&dir, || end(&sockets(&dir), END_TIME));
        }
    }

    fn check_command(&self, control_path: &Path) -> Option<Vec<String>> {
        ssh::check_command(control_path)
    }

    fn sftp_command(&self, control_path: &Path) -> Option<Vec<String>> {
        ssh::sftp_command(control_path)
    }

    fn load_command(&self, control_path: &Path) -> Option<Vec<String>> {
        ssh::load_command(control_path)
    }

    fn tunnel_command(
        &self,
        control_path: &Path,
        tunnel: &Tunnel,
        start: bool,
    ) -> Option<Vec<String>> {
        ssh::tunnel_command(control_path, tunnel, start)
    }

    fn gateway_command(
        &self,
        control_path: &Path,
        listen: u16,
        host: &str,
        port: u16,
        start: bool,
    ) -> Option<Vec<String>> {
        ssh::gateway_command(control_path, listen, host, port, start)
    }
}

/// A file that all instances lock for reading as long as they run. Who can lock it
/// for writing is alone. Open file description locks, because these keep the old
/// lock if changing it fails.
static LOCK: Mutex<Option<File>> = Mutex::new(None);

/// How long masters get to end.
const END_TIME: Duration = Duration::from_secs(2);
/// How long another instance may take to clean up.
const LOCK_TIME: Duration = Duration::from_secs(3);
const RESOLVE_TIME: Duration = Duration::from_secs(10);

/// The lock is a file of the directory, which only the user can access.
fn open_lock(dir: &Path) -> Option<File> {
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(dir.join("lock"))
        .ok()
}

/// Sets a lock without waiting.
fn set_lock(file: &File, kind: libc::c_int) -> bool {
    // SAFETY: an all-zero flock is valid; it is filled in and only read.
    unsafe {
        let mut lock: libc::flock = std::mem::zeroed();
        lock.l_type = kind as libc::c_short;
        lock.l_whence = libc::SEEK_SET as libc::c_short;
        libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &lock) == 0
    }
}

/// Makes sure that other instances see this one. Another one that is cleaning up
/// just now gets some time for it; whoever does not get the lock must not share
/// connections, because the others would end them.
fn ensure_lock(dir: &Path) -> bool {
    let mut guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    // Somebody may have replaced the directory; others would not see a lock that is
    // on the old file.
    let current = fs::metadata(dir.join("lock"))
        .map(|m| (m.dev(), m.ino()))
        .ok();
    let held = guard.as_ref().and_then(|file| file.metadata().ok());
    if held.is_some_and(|m| current == Some((m.dev(), m.ino()))) {
        return true;
    }
    *guard = None;
    let Some(file) = open_lock(dir) else {
        return false;
    };
    let limit = Instant::now() + LOCK_TIME;
    while !set_lock(&file, libc::F_RDLCK) {
        if Instant::now() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    *guard = Some(file);
    true
}

/// Does the work if no other instance is running, and keeps any from starting to
/// share connections meanwhile. Without the lock it is unknown, so nothing is done.
fn alone(dir: &Path, work: impl FnOnce()) {
    // The lock file may have been replaced since the last tab opened. A lock on
    // the old one would tell nothing about other instances.
    if !ensure_lock(dir) {
        return;
    }
    let guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(file) = &*guard else { return };
    if set_lock(file, libc::F_WRLCK) {
        work();
        // Weakening a lock cannot conflict with others.
        if !set_lock(file, libc::F_RDLCK) {
            glib::g_warning!("lotse", "the lock stays exclusive");
        }
    }
}

/// Whether nobody listens on a socket. Does not block, and takes every doubt as a
/// master that is alive.
fn is_dead(path: &Path) -> bool {
    let bytes = path.as_os_str().as_bytes();
    // SAFETY: an all-zero address is valid. The path is copied if it fits with its
    // final zero, and the descriptor is owned by `socket`.
    unsafe {
        let mut address: libc::sockaddr_un = std::mem::zeroed();
        if bytes.len() >= address.sun_path.len() {
            return false;
        }
        address.sun_family = libc::AF_UNIX as libc::sa_family_t;
        for (to, from) in address.sun_path.iter_mut().zip(bytes) {
            *to = libc::c_char::from_ne_bytes([*from]);
        }
        let flags = libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK;
        let fd = libc::socket(libc::AF_UNIX, flags, 0);
        if fd < 0 {
            return false;
        }
        let socket = OwnedFd::from_raw_fd(fd);
        let size = size_of::<libc::sockaddr_un>() as libc::socklen_t;
        let rc = libc::connect(socket.as_raw_fd(), (&raw const address).cast(), size);
        rc != 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ECONNREFUSED)
    }
}

/// The settings that `ssh -G` gives for the command of a tab. Blocking.
fn settings(target: &Target, control_dir: Option<&Path>) -> Option<String> {
    let argv = ssh::command(target, control_dir).argv;
    let mut process = Process::new(argv.first()?);
    process.arg("-G").args(&argv[1..]).stdout(Stdio::piped());
    // As the tab itself.
    process.current_dir(LinuxPaths.home());
    let mut child = start(&mut process)?;
    let mut stdout = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        if stdout.read_to_string(&mut text).is_ok() {
            let _ = sender.send(text);
        }
    });
    // It may run commands and ask name servers, as ssh itself does.
    wait_all(vec![child], RESOLVE_TIME);
    // Something else may hold the pipe open.
    receiver.recv_timeout(Duration::from_secs(1)).ok()
}

/// %C, which is 40 hexadecimal digits, and the suffix while ssh creates it.
fn is_socket_name(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let (hash, suffix) = name.split_once('.').unwrap_or((name, "x"));
    hash.len() == 40
        && hash.bytes().all(|b| b.is_ascii_hexdigit())
        && !suffix.is_empty()
        && suffix.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Our control sockets: the user's own, with the name that ssh gives them.
fn sockets(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let paths = entries.flatten().map(|entry| entry.path());
    // SAFETY: geteuid has no preconditions.
    let user = unsafe { libc::geteuid() };
    let ours = |path: &PathBuf| {
        is_socket_name(path)
            && fs::symlink_metadata(path)
                .is_ok_and(|meta| meta.file_type().is_socket() && meta.uid() == user)
    };
    paths.filter(ours).collect()
}

/// Starts a helper that a Ctrl+C in the terminal does not reach.
fn start(process: &mut Process) -> Option<Child> {
    process
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .ok()
}

/// Ends masters and waits until their sockets are gone, so
/// that a new tab does not find one that is about to end.
fn end(paths: &[PathBuf], time: Duration) {
    let limit = Instant::now() + time;
    let children = paths.iter().filter_map(|path| {
        let text = path.to_str()?.replace('%', "%%");
        // The path says it all; no configuration and no real host are needed.
        start(
            Process::new("ssh")
                .args(["-F", "none", "-o", &format!("ControlPath=\"{text}\"")])
                .args(["-O", "exit", "--", "lotse"])
                .stdout(Stdio::null()),
        )
    });
    wait_all(children.collect(), time);
    while Instant::now() < limit && paths.iter().any(|p| p.symlink_metadata().is_ok()) {
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Waits for processes and ends those that take too long.
fn wait_all(mut children: Vec<Child>, time: Duration) {
    let limit = Instant::now() + time;
    loop {
        children.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
        if children.is_empty() {
            return;
        }
        if Instant::now() >= limit {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    for mut child in children {
        let pid = libc::pid_t::try_from(child.id()).unwrap_or(0);
        if pid > 0 {
            // SAFETY: not waited for yet, so the group is still ours.
            unsafe { libc::kill(-pid, libc::SIGKILL) };
        }
        let _ = child.wait();
    }
}

/// Creates the directory for control sockets below `runtime` and returns
/// it. There is no fallback to another place: it would not be cleared at
/// logout. Blocking.
fn prepare_control_dir(runtime: Option<PathBuf>) -> Result<PathBuf, String> {
    let Some(runtime) = runtime else {
        return Err(gettext("XDG_RUNTIME_DIR is not set"));
    };
    let dir = runtime.join("lotse");
    check_control_path(&dir)?;
    create_private_dir(&dir)?;
    Ok(dir)
}

/// Rejects paths that ssh would not take literally in ControlPath.
fn check_control_path(dir: &Path) -> Result<(), String> {
    let usable = dir.is_absolute()
        && dir
            .to_str()
            .is_some_and(|s| !s.contains(|c: char| c.is_control() || "\"\\$".contains(c)));
    if !usable {
        return Err(gettext("the path for control sockets is not usable"));
    }
    if dir.as_os_str().as_encoded_bytes().len() > MAX_DIR_LEN {
        return Err(gettext("the path for control sockets is too long"));
    }
    Ok(())
}

fn create_private_dir(dir: &Path) -> Result<(), String> {
    match files::create_private_dir(dir) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(err) => return Err(err.to_string()),
    }
    let meta = fs::symlink_metadata(dir).map_err(|e| e.to_string())?;
    if !meta.is_dir() || !files::is_private(&meta) {
        return Err(gettext(
            "the directory for control sockets is not private to the user",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_dir_is_private() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let dir = std::env::temp_dir().join(format!("lotse-ctl-{}", std::process::id()));
        assert_eq!(create_private_dir(&dir), Ok(()));
        assert_eq!(create_private_dir(&dir), Ok(()));
        assert_eq!(fs::metadata(&dir).expect("meta").mode() & 0o777, 0o700);
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).expect("chmod");
        assert!(create_private_dir(&dir).is_err());
        fs::remove_dir(&dir).expect("cleanup");
        let link = dir.with_extension("link");
        std::os::unix::fs::symlink("/", &link).expect("symlink");
        assert!(create_private_dir(&link).is_err());
        fs::remove_file(&link).expect("cleanup");
    }

    #[test]
    fn control_paths_that_ssh_would_expand_are_refused() {
        for path in [
            "/run/a\"b",
            "/run/${HOME}",
            "/run/a\\b",
            "/run/a\nb",
            "relative",
        ] {
            assert!(check_control_path(Path::new(path)).is_err(), "{path}");
        }
        assert!(check_control_path(&Path::new("/").join("x".repeat(90))).is_err());
        assert_eq!(
            check_control_path(Path::new("/run/user/1000/lo tse%")),
            Ok(())
        );
    }

    #[test]
    fn only_names_that_ssh_gives_are_ours() {
        let hash = "0123456789abcdef0123456789abcdef01234567";
        for name in [hash.to_owned(), format!("{hash}.AbCdEf0123456789")] {
            assert!(is_socket_name(&Path::new("/x").join(&name)), "{name}");
        }
        let short = &hash[1..];
        for name in [
            "lock".to_owned(),
            short.to_owned(),
            format!("{hash}0"),
            format!("{hash}."),
            format!("{hash}.a/b"),
            format!("{hash}.a.b"),
            format!("{short}g"),
            format!(".{hash}"),
        ] {
            assert!(!is_socket_name(&Path::new("/x").join(&name)), "{name}");
        }
    }

    #[test]
    fn helpers_that_hang_are_ended() {
        let start_time = Instant::now();
        let child = start(Process::new("sleep").arg("60")).expect("start");
        let quick = start(&mut Process::new("true")).expect("start");
        let pid = child.id();
        wait_all(vec![child, quick], Duration::from_millis(100));
        assert!(start_time.elapsed() < Duration::from_secs(20));
        assert!(!Path::new(&format!("/proc/{pid}")).exists());
    }

    /// It also returns in the end if the master does not go away.
    #[test]
    fn ending_waits_until_the_socket_is_gone() {
        let path = std::env::temp_dir().join(format!("lotse-st-end-{}", std::process::id()));
        fs::write(&path, "").expect("write");
        let timed = || {
            let start = Instant::now();
            end(std::slice::from_ref(&path), Duration::from_secs(1));
            start.elapsed()
        };
        assert!(timed() >= Duration::from_secs(1));
        let (other, start) = (path.clone(), Instant::now());
        let remover = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            fs::remove_file(other)
        });
        end(std::slice::from_ref(&path), Duration::from_secs(30));
        assert!(start.elapsed() < Duration::from_secs(20));
        assert!(remover.join().expect("thread").is_ok());
    }

    #[test]
    fn locks_of_several_instances() {
        let dir = std::env::temp_dir().join(format!("lotse-st-lock-{}", std::process::id()));
        fs::create_dir(&dir).expect("dir");
        let [a, b] = [(); 2].map(|()| open_lock(&dir).expect("lock"));
        assert!(set_lock(&a, libc::F_RDLCK) && set_lock(&b, libc::F_RDLCK));
        // Trying in vain keeps what one has, so that nobody else is alone.
        assert!(!set_lock(&a, libc::F_WRLCK) && !set_lock(&b, libc::F_WRLCK));
        drop(b);
        // Tests that start processes at the same moment hold a copy until exec.
        let limit = Instant::now() + Duration::from_secs(5);
        while !set_lock(&a, libc::F_WRLCK) {
            assert!(Instant::now() < limit);
            std::thread::sleep(Duration::from_millis(5));
        }
        let c = open_lock(&dir).expect("lock");
        assert!(!set_lock(&c, libc::F_RDLCK));
        assert!(set_lock(&a, libc::F_RDLCK) && set_lock(&c, libc::F_RDLCK));
        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn only_sockets_without_a_listener_are_dead() {
        let path = std::env::temp_dir().join(format!("lotse-st-dead-{}", std::process::id()));
        assert!(!is_dead(&path));
        let listener = std::os::unix::net::UnixListener::bind(&path).expect("bind");
        assert!(!is_dead(&path));
        drop(listener);
        assert!(is_dead(&path));
        fs::remove_file(&path).expect("cleanup");
    }

    /// For tests that use the lock of the process.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn a_replaced_lock_file_is_locked_again() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("lotse-st-again-{}", std::process::id()));
        fs::create_dir(&dir).expect("dir");
        let others_see_it = || !set_lock(&open_lock(&dir).expect("lock"), libc::F_WRLCK);
        assert!(ensure_lock(&dir) && others_see_it());
        fs::remove_file(dir.join("lock")).expect("remove");
        assert!(!others_see_it());
        assert!(ensure_lock(&dir) && others_see_it());
        *LOCK.lock().unwrap_or_else(PoisonError::into_inner) = None;
        fs::remove_dir_all(&dir).expect("cleanup");
    }

    /// Another instance holds the lock of a directory that replaced ours.
    #[test]
    fn nobody_is_alone_on_a_replaced_lock_file() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("lotse-st-alone-{}", std::process::id()));
        fs::create_dir(&dir).expect("dir");
        let ran = std::cell::Cell::new(0);
        let count = || ran.set(ran.get() + 1);
        assert!(ensure_lock(&dir));
        alone(&dir, count);
        assert_eq!(ran.get(), 1);
        fs::remove_file(dir.join("lock")).expect("remove");
        let other = open_lock(&dir).expect("lock");
        assert!(set_lock(&other, libc::F_RDLCK));
        alone(&dir, count);
        assert_eq!(ran.get(), 1);
        drop(other);
        // Tests that start processes at the same moment hold a copy until exec.
        let limit = Instant::now() + Duration::from_secs(5);
        while ran.get() == 1 {
            assert!(Instant::now() < limit);
            alone(&dir, count);
            std::thread::sleep(Duration::from_millis(5));
        }
        *LOCK.lock().unwrap_or_else(PoisonError::into_inner) = None;
        fs::remove_dir_all(&dir).expect("cleanup");
    }
}

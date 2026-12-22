// SPDX-License-Identifier: GPL-3.0-or-later
//! OpenSSH, with shared connections through control sockets.

use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command as Process, Stdio};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use gtk::glib;
use lotse_core::chain;
use lotse_core::command::Command;
use lotse_core::files;
use lotse_core::platform::Paths;
use lotse_core::ssh::{self, Endpoint, Launcher, Resolved, Target};
use lotse_core::tunnels::Tunnel;

use crate::i18n::gettext;
use crate::platform::system::paths::SystemPaths;
use crate::platform::system::process::{
    self, IGNORE_HANGUP, READ_LOCK, SOCKET_PATH_MAX, WRITE_LOCK,
};

/// Room for `/`, the 40 characters of %C and the 17-character suffix ssh adds
/// while creating the socket, within the usable bytes of sun_path.
const MAX_DIR_LEN: usize = SOCKET_PATH_MAX - 1 - 40 - 17;

/// Lotse's own ssh configuration as ssh is given it: as it is. The
/// ProxyCommand of jump hosts is built here and quotes it (`outliving`).
pub fn config_path(path: &Path) -> Result<PathBuf, String> {
    Ok(path.to_owned())
}

pub struct OpenSsh;

impl Launcher for OpenSsh {
    fn sharing(&self) -> Result<(), String> {
        Ok(())
    }

    fn prepare(&self) -> Result<PathBuf, String> {
        let dir = prepare_control_dir(SystemPaths.runtime())?;
        if !ensure_lock(&dir) {
            return Err(gettext("the lock file cannot be used"));
        }
        Ok(dir)
    }

    fn command(&self, target: &Target, control_dir: Option<&Path>) -> Command {
        outliving(ssh::command(target, control_dir), Errors::Terminal)
    }

    fn background_command(
        &self,
        target: &Target,
        control_dir: Option<&Path>,
        errors: &Path,
    ) -> Command {
        outliving(ssh::command(target, control_dir), Errors::File(errors))
    }

    fn keep_on_hangup(&self, mut command: Command) -> Command {
        // A SIGHUP that is ignored stays ignored in ssh and in the
        // connection that it forks, as for the proxy of a way (`proxy_command`).
        let mut argv: Vec<String> = IGNORE_HANGUP.iter().map(|&a| a.to_owned()).collect();
        argv.append(&mut command.argv);
        command.argv = argv;
        command
    }

    fn start_up(&self) {
        let Ok(dir) = prepare_control_dir(SystemPaths.runtime()) else {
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
            log_level: text
                .lines()
                .find_map(|l| l.strip_prefix("loglevel "))
                .map(|level| level.trim().to_ascii_lowercase()),
        }
    }

    fn end(&self, control_paths: &[PathBuf]) {
        if let Ok(dir) = prepare_control_dir(SystemPaths.runtime()) {
            alone(&dir, || end(control_paths, END_TIME));
        }
    }

    fn shut_down(&self) {
        if let Ok(dir) = prepare_control_dir(SystemPaths.runtime()) {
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

    fn holder_command(&self, control_path: &Path) -> Option<Vec<String>> {
        ssh::holder_command(control_path)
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
    while !set_lock(&file, READ_LOCK) {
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
    if set_lock(file, WRITE_LOCK) {
        work();
        // Weakening a lock cannot conflict with others.
        if !set_lock(file, READ_LOCK) {
            glib::g_warning!("lotse", "the lock stays exclusive");
        }
    }
}

/// Whether nobody listens on a socket. Does not block, and takes every doubt as a
/// master that is alive.
fn is_dead(path: &Path) -> bool {
    let bytes = path.as_os_str().as_bytes();
    // SAFETY: an all-zero address is valid. The path is copied if it fits with its
    // final zero.
    unsafe {
        let mut address: libc::sockaddr_un = std::mem::zeroed();
        if bytes.len() >= address.sun_path.len() {
            return false;
        }
        address.sun_family = libc::AF_UNIX as libc::sa_family_t;
        for (to, from) in address.sun_path.iter_mut().zip(bytes) {
            *to = libc::c_char::from_ne_bytes([*from]);
        }
        let Ok(socket) = process::unix_socket() else {
            return false;
        };
        let size = size_of::<libc::sockaddr_un>() as libc::socklen_t;
        let rc = libc::connect(socket.as_raw_fd(), (&raw const address).cast(), size);
        rc != 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ECONNREFUSED)
    }
}

/// The settings that `ssh -G` gives for the command of a tab. Blocking.
fn settings(target: &Target, control_dir: Option<&Path>) -> Option<String> {
    // The same options and environment as the command itself: the control
    // path depends on the way (%C holds %j), and `Match exec` runs with
    // $SHELL, which `outliving` sets.
    let command = OpenSsh.command(target, control_dir);
    let argv = command.argv;
    let mut process = Process::new(argv.first()?);
    process
        .arg("-G")
        .args(&argv[1..])
        .envs(command.env)
        .stdout(Stdio::piped());
    // As the tab itself.
    process.current_dir(SystemPaths.home());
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
    process::prepare_runtime(&runtime)?;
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

/// Where what the stations of a way say goes.
#[derive(Clone, Copy)]
enum Errors<'a> {
    /// Into the terminal of the tab.
    Terminal,
    /// Appended to a file of the user.
    File(&'a Path),
}

/// The way of `ssh -J` as a ProxyCommand that ssh would make of it, but
/// built here, station by station, for two reasons (decision 290).
///
/// - SIGHUP is ignored. ssh starts the proxy in the process group of the
///   terminal; the master moves to the background (ControlPersist), its
///   proxy does not, and would die with the first tab or with the login
///   that only started the master. Ignored, the proxy keeps the terminal
///   for the questions of a station (password, host key) and ends with the
///   master, whose socket it holds.
/// - What the stations say is not lost: with ControlPersist ssh sends the
///   error output of its proxy to /dev/null, so it is sent to the terminal
///   of the tab again, or for a connection without a terminal into a file
///   of the user (`Errors`); the stations behind run without a control
///   socket, which keeps theirs. lotse_core::chain tells the station from
///   it.
///
/// Each station `S` after the first is `ssh -o ProxyCommand=<the one
/// before> -W [%h]:%p S`; percent signs of an inner one are doubled for
/// every ssh that reads it. ssh runs a ProxyCommand with `$SHELL -c`: the
/// command is written for sh, so ssh gets `SHELL=/bin/sh` (a login shell
/// such as csh or fish reads redirections and quotes otherwise). ssh runs
/// it only for a master; in a tab it writes to the controlling terminal
/// (/dev/tty), without one into the file. A command without `-J`, or one
/// whose stations are not all stations (`chain::station_ok`, which keeps
/// any shell and token out), stays as it is.
fn outliving(mut command: Command, errors: Errors) -> Command {
    let Some(at) = command.argv.iter().position(|arg| arg == "-J") else {
        return command;
    };
    // The configuration of Lotse (`-F`, decision 359) holds for the stations
    // as well: they may be sessions of Lotse.
    let config = command
        .argv
        .iter()
        .position(|arg| arg == "-F")
        .and_then(|at| command.argv.get(at + 1))
        .cloned();
    let Some(proxy) = command
        .argv
        .get(at + 1)
        .and_then(|jump| proxy_command(jump, config.as_deref(), errors))
    else {
        return command;
    };
    command.argv.splice(
        at..at + 2,
        ["-o".to_owned(), format!("ProxyCommand={proxy}")],
    );
    command.env.push(("SHELL".to_owned(), "/bin/sh".to_owned()));
    command
}

fn proxy_command(jump: &str, config: Option<&str>, errors: Errors) -> Option<String> {
    let stations = chain::split(jump);
    if stations.is_empty() || chain::first_wrong(&stations).is_some() {
        return None;
    }
    let mut proxy: Option<String> = None;
    for station in &stations {
        // A user of a domain (`me@corp`, `CORP\me`) cannot stand in the
        // address, which ends the user at the first "@", and a backslash
        // means something to sh: it goes with -l, quoted.
        let (user, address) = match station.rsplit_once('@') {
            Some((user, rest)) if user.contains(['@', '\\']) => (Some(user), rest),
            _ => (None, station.as_str()),
        };
        // A user or a port only as an address: "user@host:port" is no host.
        let to = if address.contains(['@', ':', '[']) {
            format!("ssh://{address}")
        } else {
            address.to_owned()
        };
        let mut line = "ssh".to_owned();
        if let Some(config) = config {
            line += &format!(" -F {}", shell_quote(&config.replace('%', "%%")));
        }
        line += " -o ControlMaster=no -o ControlPath=none";
        if let Some(inner) = &proxy {
            let inner = inner.replace('%', "%%");
            line += &format!(" -o {}", shell_quote(&format!("ProxyCommand={inner}")));
        }
        if let Some(user) = user {
            line += &format!(" -l {}", shell_quote(user));
        }
        line += &format!(" -W '[%h]:%p' {to}");
        proxy = Some(line);
    }
    // ssh drops what the stations say for a connection that stays in the
    // background: in a terminal it goes there, else into a file.
    let errors = match errors {
        Errors::Terminal => " 2>/dev/tty".to_owned(),
        Errors::File(path) => {
            let path = path.to_str()?;
            format!(" 2>>{}", shell_quote(&path.replace('%', "%%")))
        }
    };
    proxy.map(|line| format!("{} {line}{errors}", hangup_words()))
}

/// `IGNORE_HANGUP` as words for sh.
fn hangup_words() -> String {
    let plain = |word: &str| {
        word.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-=".contains(&b))
    };
    let words = IGNORE_HANGUP.iter().map(|&word| {
        if plain(word) {
            word.to_owned()
        } else {
            shell_quote(word)
        }
    });
    words.collect::<Vec<_>>().join(" ")
}

/// One word for sh, in single quotes.
fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_login_that_goes_into_the_background_ignores_the_hangup() {
        let command = OpenSsh.command(&Target::alias("t"), None);
        let kept = OpenSsh.keep_on_hangup(command.clone());
        let (before, after) = kept.argv.split_at(IGNORE_HANGUP.len());
        assert_eq!(before, IGNORE_HANGUP);
        assert_eq!(after, command.argv);
        assert_eq!((kept.title, kept.env), (command.title, command.env));
    }

    #[test]
    fn the_stations_read_the_configuration_of_lotse_as_well() {
        let target = Target {
            jump: Some("j1,j2".into()),
            ..Target::alias("t")
        };
        let config = "/home/me/.config/lotse/ssh_config";
        let command = ssh::command_with_config(&target, None, Some(config));
        let argv = outliving(command, Errors::Terminal).argv;
        assert_eq!(argv[..3], ["ssh", "-F", config]);
        assert_eq!(
            argv[argv.len() - 3],
            format!(
                "ProxyCommand={} ssh -F '/home/me/.config/lotse/ssh_config' -o ControlMaster=no -o ControlPath=none -o 'ProxyCommand=ssh -F '\\''/home/me/.config/lotse/ssh_config'\\'' -o ControlMaster=no -o ControlPath=none -W '\\''[%%h]:%%p'\\'' j1' -W '[%h]:%p' j2 2>/dev/tty",
                hangup_words()
            )
        );
        // A percent sign in the path is no token, also one station further in.
        let odd = "/home/me/100%/ssh_config";
        let command = ssh::command_with_config(&target, None, Some(odd));
        let argv = outliving(command, Errors::Terminal).argv;
        let proxy = &argv[argv.len() - 3];
        assert!(
            proxy.contains("-F '/home/me/100%%/ssh_config' -o ControlMaster=no")
                && proxy.contains("/home/me/100%%%%/ssh_config"),
            "{proxy}"
        );
    }

    #[test]
    fn jump_hosts_become_a_proxy_that_outlives_the_terminal() {
        let mut target = Target::alias("t");
        target.jump = Some("j1".into());
        let command = OpenSsh.command(&target, None);
        let argv = command.argv;
        assert_eq!(
            argv[argv.len() - 4..],
            [
                "-o",
                format!("ProxyCommand={} ssh -o ControlMaster=no -o ControlPath=none -W '[%h]:%p' j1 2>/dev/tty", hangup_words()).as_str(),
                "--",
                "t"
            ]
        );
        assert!(!argv.iter().any(|a| a == "-J"));
        assert_eq!(command.env, [("SHELL".to_owned(), "/bin/sh".to_owned())]);
        // The first station inside the second; its tokens are for the
        // second, so they pass the outer ssh doubled.
        target.jump = Some("j1,alice@j2:2222".into());
        let argv = OpenSsh.command(&target, None).argv;
        assert_eq!(
            argv[argv.len() - 3],
            format!(
                "ProxyCommand={} ssh -o ControlMaster=no -o ControlPath=none -o 'ProxyCommand=ssh -o ControlMaster=no -o ControlPath=none -W '\\''[%%h]:%%p'\\'' j1' -W '[%h]:%p' ssh://alice@j2:2222 2>/dev/tty",
                hangup_words()
            )
        );
        // Three: the innermost twice doubled.
        target.jump = Some("a,b,c".into());
        let argv = OpenSsh.command(&target, None).argv;
        let proxy = &argv[argv.len() - 3];
        assert!(
            proxy.contains("%%%%h") && proxy.ends_with(" -W '[%h]:%p' c 2>/dev/tty"),
            "{proxy}"
        );
        assert_eq!(proxy.matches("ProxyCommand=").count(), 3, "{proxy}");
        for (jump, end) in [
            ("[2001:db8::1]", " ssh://[2001:db8::1] 2>/dev/tty"),
            ("[192.0.2.5]", " ssh://[192.0.2.5] 2>/dev/tty"),
            (
                "me@[192.0.2.5]:2200",
                " ssh://me@[192.0.2.5]:2200 2>/dev/tty",
            ),
        ] {
            target.jump = Some(jump.into());
            let argv = OpenSsh.command(&target, None).argv;
            assert!(argv[argv.len() - 3].ends_with(end), "{argv:?}");
        }
        // Users of a domain go with -l, quoted for sh.
        for (jump, end) in [
            (
                "me@corp.example@j1:2200",
                " -l 'me@corp.example' -W '[%h]:%p' ssh://j1:2200 2>/dev/tty",
            ),
            ("CORP\\me@j1", " -l 'CORP\\me' -W '[%h]:%p' j1 2>/dev/tty"),
        ] {
            target.jump = Some(jump.into());
            let argv = OpenSsh.command(&target, None).argv;
            assert!(argv[argv.len() - 3].ends_with(end), "{argv:?}");
        }
        // Without a terminal the stations say what they have to say into a
        // file; its name is quoted, and its % is no token of ssh.
        target.jump = Some("j1".into());
        let errors = Path::new("/run/user/1000/it's 100%");
        let background = OpenSsh.background_command(&target, None, errors).argv;
        assert_eq!(
            background[background.len() - 3],
            format!(
                "ProxyCommand={} ssh -o ControlMaster=no -o ControlPath=none -W '[%h]:%p' j1 2>>'/run/user/1000/it'\\''s 100%%'",
                hangup_words()
            )
        );
        // Without jump hosts nothing changes, the environment neither.
        let plain = OpenSsh.command(&Target::alias("t"), None);
        assert_eq!(plain, ssh::command(&Target::alias("t"), None));
        assert!(plain.env.is_empty());
    }

    #[test]
    fn control_dir_is_private() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let base = lotse_core::testdir::TestDir::new("ctl");
        let dir = base.join("ctl");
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
        assert!(crate::platform::process_gone(pid));
    }

    /// It also returns in the end if the master does not go away.
    #[test]
    fn ending_waits_until_the_socket_is_gone() {
        let dir = lotse_core::testdir::TestDir::new("st-end");
        let path = dir.join("socket");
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
        let dir = lotse_core::testdir::TestDir::new("st-lock");
        let [a, b] = [(); 2].map(|()| open_lock(&dir).expect("lock"));
        assert!(set_lock(&a, READ_LOCK) && set_lock(&b, READ_LOCK));
        // Trying in vain keeps what one has, so that nobody else is alone.
        assert!(!set_lock(&a, WRITE_LOCK) && !set_lock(&b, WRITE_LOCK));
        drop(b);
        // Tests that start processes at the same moment hold a copy until exec.
        let limit = Instant::now() + Duration::from_secs(5);
        while !set_lock(&a, WRITE_LOCK) {
            assert!(Instant::now() < limit);
            std::thread::sleep(Duration::from_millis(5));
        }
        let c = open_lock(&dir).expect("lock");
        assert!(!set_lock(&c, READ_LOCK));
        assert!(set_lock(&a, READ_LOCK) && set_lock(&c, READ_LOCK));
    }

    #[test]
    fn only_sockets_without_a_listener_are_dead() {
        let dir = lotse_core::testdir::TestDir::new("st-dead");
        let path = dir.join("socket");
        assert!(!is_dead(&path));
        let listener = std::os::unix::net::UnixListener::bind(&path).expect("bind");
        assert!(!is_dead(&path));
        drop(listener);
        // Tests that start processes at the same moment hold a copy until exec.
        let limit = Instant::now() + Duration::from_secs(5);
        while !is_dead(&path) {
            assert!(Instant::now() < limit);
            std::thread::sleep(Duration::from_millis(5));
        }
        fs::remove_file(&path).expect("cleanup");
    }

    /// For tests that use the lock of the process.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn a_replaced_lock_file_is_locked_again() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = lotse_core::testdir::TestDir::new("st-again");
        let others_see_it = || !set_lock(&open_lock(&dir).expect("lock"), WRITE_LOCK);
        assert!(ensure_lock(&dir) && others_see_it());
        fs::remove_file(dir.join("lock")).expect("remove");
        assert!(!others_see_it());
        assert!(ensure_lock(&dir) && others_see_it());
        *LOCK.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Another instance holds the lock of a directory that replaced ours.
    #[test]
    fn nobody_is_alone_on_a_replaced_lock_file() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = lotse_core::testdir::TestDir::new("st-alone");
        let ran = std::cell::Cell::new(0);
        let count = || ran.set(ran.get() + 1);
        assert!(ensure_lock(&dir));
        alone(&dir, count);
        assert_eq!(ran.get(), 1);
        fs::remove_file(dir.join("lock")).expect("remove");
        let other = open_lock(&dir).expect("lock");
        assert!(set_lock(&other, READ_LOCK));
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
    }
}

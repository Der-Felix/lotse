// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the command line for the system ssh client.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::command::Command;
use crate::i18n::gettext;
use crate::tunnels::Tunnel;

/// A connection target as typed by the user or taken from the session tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Target {
    pub user: Option<String>,
    pub host: String,
    pub port: Option<u16>,
    /// The stations before it, as ProxyJump (`ssh -J`); none for the jumps
    /// that the configuration of the host names (crate::chain).
    pub jump: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TargetError {
    Empty,
    Invalid,
}

impl TargetError {
    pub fn message(&self) -> String {
        match self {
            Self::Empty => gettext("Enter a host."),
            Self::Invalid => gettext("This is not a valid target. Expected user@host:port."),
        }
    }
}

impl Target {
    /// An alias from ~/.ssh/config, which ssh resolves by itself.
    pub fn alias(host: &str) -> Self {
        Self {
            host: host.to_owned(),
            ..Self::default()
        }
    }

    /// Parses `[ssh://][user@]host[:port]`; IPv6 addresses with a port need
    /// brackets.
    pub fn parse(input: &str) -> Result<Self, TargetError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(TargetError::Empty);
        }
        let lower = input.to_ascii_lowercase();
        let rest = if lower.starts_with("ssh://") {
            input["ssh://".len()..].trim_end_matches('/')
        } else {
            input
        };
        Self::parse_plain(rest)
    }

    /// The part after the scheme: `[user@]host[:port]`.
    pub fn parse_plain(rest: &str) -> Result<Self, TargetError> {
        // The host part cannot contain "@", so the last one separates the user.
        let (user, rest) = match rest.rsplit_once('@') {
            Some((user, rest)) => (Some(user), rest),
            None => (None, rest),
        };
        let (host, port) = match rest.strip_prefix('[') {
            Some(inner) => {
                let (host, tail) = inner.split_once(']').ok_or(TargetError::Invalid)?;
                match tail.strip_prefix(':') {
                    Some(port) => (host, Some(port)),
                    None if tail.is_empty() => (host, None),
                    None => return Err(TargetError::Invalid),
                }
            }
            None => match rest.split_once(':') {
                // More than one colon: an IPv6 address without a port.
                Some((_, tail)) if tail.contains(':') => (rest, None),
                Some((host, port)) => (host, Some(port)),
                None => (rest, None),
            },
        };
        let port = match port {
            Some(text) if text.bytes().all(|b| b.is_ascii_digit()) => match text.parse() {
                Ok(0) | Err(_) => return Err(TargetError::Invalid),
                Ok(port) => Some(port),
            },
            Some(_) => return Err(TargetError::Invalid),
            None => None,
        };
        if !plain(host) || host.contains(['[', ']']) || user.is_some_and(|u| !plain(u)) {
            return Err(TargetError::Invalid);
        }
        Ok(Self {
            user: user.map(str::to_owned),
            host: host.to_owned(),
            port,
            jump: None,
        })
    }

    /// A user to log in as, typed apart from the host: what `parse` would
    /// take before the "@".
    pub fn valid_user(user: &str) -> bool {
        plain(user)
    }

    /// Short form for the tab title.
    pub fn label(&self) -> String {
        let mut text = String::new();
        if let Some(user) = &self.user {
            text.push_str(user);
            text.push('@');
        }
        text.push_str(&self.host);
        if let Some(port) = self.port {
            text.push_str(&format!(":{port}"));
        }
        text
    }
}

/// A user or host part of a target. A leading "-" could be read as an
/// option; shell metacharacters could reach a shell through a ProxyCommand
/// with %h or %r. Invisible marks that turn or hide text would make the tab
/// title and the status bar show another name.
fn plain(s: &str) -> bool {
    let invisible = |c: char| {
        matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}' | '\u{feff}')
    };
    !s.is_empty()
        && !s.starts_with('-')
        && !s.contains(|c: char| {
            c.is_whitespace()
                || c.is_control()
                || invisible(c)
                || "'\"`$\\;&<>|(){}!*?#/".contains(c)
        })
}

/// Where ssh connects to, as its configuration says (`ssh -G`): for the
/// status bar. Nothing of it was asked from the server.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    /// Empty where it is not known.
    pub user: String,
    /// 0 where it is not known.
    pub port: u16,
}

impl Endpoint {
    /// What was typed, where ssh was not asked.
    pub fn of_target(target: &Target) -> Self {
        Self {
            host: target.host.clone(),
            user: target.user.clone().unwrap_or_default(),
            port: target.port.unwrap_or(0),
        }
    }

    /// From the output of `ssh -G`. `None` without a host name.
    pub fn from_settings(text: &str) -> Option<Self> {
        let value = |key: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix(' '))
                .map(str::trim)
                .filter(|value| !value.is_empty())
        };
        Some(Self {
            host: crate::ssh_config::printable(value("hostname")?),
            user: value("user")
                .map(crate::ssh_config::printable)
                .unwrap_or_default(),
            port: value("port").and_then(|p| p.parse().ok()).unwrap_or(0),
        })
    }
}

/// What ssh makes of a target with a control directory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolved {
    pub control_path: Option<PathBuf>,
    pub endpoint: Option<Endpoint>,
    /// The jump hosts of `ProxyJump`, in order; empty without them.
    pub jumps: Vec<String>,
    /// LogLevel as ssh -G says it, in lower case; none without an answer.
    pub log_level: Option<String>,
}

/// The jump hosts that the output of `ssh -G` names, printable.
pub fn jumps_from_settings(text: &str) -> Vec<String> {
    let Some(value) = text
        .lines()
        .find_map(|line| line.strip_prefix("proxyjump "))
        .map(str::trim)
    else {
        return Vec::new();
    };
    if value.eq_ignore_ascii_case("none") {
        return Vec::new();
    }
    value
        .split(',')
        .map(|jump| one_line(jump.trim()))
        .filter(|jump| !jump.is_empty())
        .collect()
}

/// Printable and on one line: what comes from configuration files is shown
/// in a terminal, where control characters would be commands.
fn one_line(text: &str) -> String {
    crate::ssh_config::printable(text).replace('\n', "\u{fffd}")
}

/// What an SSH tab shows before ssh starts: where it goes, as whom, whether
/// the file browser and a shared connection are there, and the jump hosts
/// (`None` where `ssh -G` did not answer, so that they are not known).
/// Framed with "#" only, with line ends for a terminal.
pub fn connection_notice(endpoint: &Endpoint, shared: bool, jumps: Option<&[String]>) -> String {
    let mut host = one_line(&endpoint.host);
    if endpoint.port != 0 && endpoint.port != 22 {
        host = format!("{host}:{}", endpoint.port);
    }
    let user = if endpoint.user.is_empty() {
        gettext("as ssh decides")
    } else {
        one_line(&endpoint.user)
    };
    let rows = [
        (gettext("Target"), host),
        (gettext("User"), user),
        (
            gettext("File browser"),
            if shared {
                gettext("on, over the shared connection")
            } else {
                gettext("off, it needs a shared connection")
            },
        ),
        (
            gettext("Shared connection"),
            if shared {
                gettext("used")
            } else {
                gettext("not used")
            },
        ),
        (
            gettext("Jump hosts"),
            match jumps {
                None => gettext("unknown, ssh -G did not answer"),
                Some([]) => gettext("none set"),
                Some(jumps) => jumps.join(" -> "),
            },
        ),
    ];
    frame(&gettext("Lotse: SSH connection"), &rows)
}

/// A heading and rows of label and value, framed with "#" only, with line
/// ends for a terminal. The values must be printable already.
pub fn frame(heading: &str, rows: &[(String, String)]) -> String {
    let label_width = rows
        .iter()
        .map(|(label, _)| width(label))
        .max()
        .unwrap_or(0);
    let mut lines = vec![heading.to_owned()];
    lines.extend(rows.iter().map(|(label, value)| {
        let pad = " ".repeat(label_width - width(label));
        format!("{label}:{pad} {value}")
    }));
    let inner = lines.iter().map(|line| width(line)).max().unwrap_or(0);
    let border = "#".repeat(inner + 4);
    let mut text = format!("{border}\r\n");
    for line in &lines {
        let pad = " ".repeat(inner - width(line));
        text.push_str(&format!("# {line}{pad} #\r\n"));
    }
    text.push_str(&format!("{border}\r\n"));
    text
}

/// Characters, as a terminal shows most of them.
fn width(text: &str) -> usize {
    text.chars().count()
}

/// How ssh is started on this system. Only what says so may block.
pub trait Launcher: Sync {
    /// Whether several sessions can share one connection at all. If not, the
    /// reason for the user. A fixed property of the system: whatever the user
    /// could repair is an error of `prepare`.
    fn sharing(&self) -> Result<(), String>;

    /// Prepares sharing and returns the directory for control sockets. Blocking.
    fn prepare(&self) -> Result<PathBuf, String>;

    /// What a tab runs. Without a control directory the connection is not shared.
    /// Where sharing is not possible, the directory is ignored.
    fn command(&self, target: &Target, control_dir: Option<&Path>) -> Command;

    /// The same for a connection without a terminal, which Lotse starts for
    /// tunnels: what the stations on its way say is appended to `errors`,
    /// a file of the user, where Lotse reads it (ssh itself drops it for a
    /// connection that stays in the background).
    fn background_command(
        &self,
        target: &Target,
        control_dir: Option<&Path>,
        _errors: &Path,
    ) -> Command {
        self.command(target, control_dir)
    }

    /// A login in a terminal whose ssh ends as soon as its connection went
    /// into the background (`-N` with ControlPersist): the connection must
    /// not die of the hangup of that terminal, which can reach it before it
    /// has left the terminal's session.
    fn keep_on_hangup(&self, command: Command) -> Command {
        command
    }

    /// Once, before anything else: ends and removes what a previous run left
    /// behind, unless another instance is running. Blocking.
    fn start_up(&self) {}

    /// The control path that `command` with this directory uses, and where
    /// it connects to, as the configuration says. Blocking.
    fn resolve(&self, _target: &Target, _control_dir: Option<&Path>) -> Resolved {
        Resolved::default()
    }

    /// The command that starts the forwarding of an SSH gateway on this
    /// shared connection, or with `start` false ends it.
    fn gateway_command(
        &self,
        _control_path: &Path,
        _listen: u16,
        _host: &str,
        _port: u16,
        _start: bool,
    ) -> Option<Vec<String>> {
        None
    }

    /// Ends these shared connections, which no tab uses any more, and returns when
    /// they are gone or a time limit is over. While another instance is running it
    /// does nothing, because that one may use them. Blocking.
    fn end(&self, _control_paths: &[PathBuf]) {}

    /// Like `end`, for all connections of our own, also those whose path never
    /// became known. At the end of the program. Blocking.
    fn shut_down(&self) {}

    /// The command that succeeds while this shared connection is alive. `None`
    /// where connections are not shared.
    fn check_command(&self, _control_path: &Path) -> Option<Vec<String>> {
        None
    }

    /// The command whose input and output speak SFTP over this shared connection,
    /// without a login of its own.
    fn sftp_command(&self, _control_path: &Path) -> Option<Vec<String>> {
        None
    }

    /// Where connections cannot be shared: the command whose input and
    /// output speak SFTP over a login of its own, made from the command of
    /// the tab (`command`). It may ask the user, through askpass.
    fn sftp_login_command(&self, _tab: &[String]) -> Option<Vec<String>> {
        None
    }

    /// The command that prints the load of the server over this shared
    /// connection; `None` where connections are not shared.
    fn load_command(&self, _control_path: &Path) -> Option<Vec<String>> {
        None
    }

    /// The command that keeps a shared connection while it runs and its
    /// input stays open, although no other client uses the connection.
    fn holder_command(&self, _control_path: &Path) -> Option<Vec<String>> {
        None
    }

    /// The command that starts a forwarding on this shared connection, or with
    /// `start` false ends it.
    fn tunnel_command(
        &self,
        _control_path: &Path,
        _tunnel: &Tunnel,
        _start: bool,
    ) -> Option<Vec<String>> {
        None
    }
}

/// ssh that uses the shared connection behind a control path and nothing else:
/// no configuration, no question to the user, and no connection of its own if the
/// shared one is gone, because then it would have to run a command that fails.
fn through(control_path: &Path) -> Option<Vec<String>> {
    // Percent signs would be read as tokens; quotes protect spaces.
    let path = control_path.to_str()?.replace('%', "%%");
    if path.contains(['"', '\\', '\n']) {
        return None;
    }
    let options = [
        format!("ControlPath=\"{path}\""),
        "ControlMaster=no".to_owned(),
        "BatchMode=yes".to_owned(),
        "ProxyCommand=false".to_owned(),
    ];
    let mut argv = vec!["ssh".to_owned(), "-F".to_owned(), "none".to_owned()];
    for option in options {
        argv.extend(["-o".to_owned(), option]);
    }
    Some(argv)
}

/// Succeeds while the shared connection is alive. The host name is not used.
pub fn check_command(control_path: &Path) -> Option<Vec<String>> {
    let mut argv = through(control_path)?;
    argv.extend(["-O", "check", "--", "lotse"].map(str::to_owned));
    Some(argv)
}

/// Holds the shared connection open while it runs, also when no tab uses
/// it any more and its time after the last tab (ControlPersist) is over: a
/// client of it that only forwards its input and output (`-O proxy`). It
/// ends when its input closes, and so with Lotse. The host name is not used.
pub fn holder_command(control_path: &Path) -> Option<Vec<String>> {
    let mut argv = through(control_path)?;
    argv.extend(["-T", "-O", "proxy", "--", "lotse"].map(str::to_owned));
    Some(argv)
}

/// Asks the shared connection to start or to end a forwarding. The host name is
/// not used.
pub fn tunnel_command(control_path: &Path, tunnel: &Tunnel, start: bool) -> Option<Vec<String>> {
    let mut argv = through(control_path)?;
    let request = if start { "forward" } else { "cancel" };
    argv.extend(["-O", request, tunnel.kind.flag()].map(str::to_owned));
    argv.push(tunnel.spec());
    argv.extend(["--", "lotse"].map(str::to_owned));
    Some(argv)
}

/// Asks the shared connection to start or to end the forwarding of an SSH
/// gateway: from `listen` on 127.0.0.1 to `host:port` as the gateway sees
/// it. The host name is not used.
pub fn gateway_command(
    control_path: &Path,
    listen: u16,
    host: &str,
    port: u16,
    start: bool,
) -> Option<Vec<String>> {
    let spec = forward_spec(listen, host, port)?;
    let mut argv = through(control_path)?;
    let request = if start { "forward" } else { "cancel" };
    argv.extend(["-O", request, "-L"].map(str::to_owned));
    argv.push(spec);
    argv.extend(["--", "lotse"].map(str::to_owned));
    Some(argv)
}

/// `-L` of a forwarding from `listen` on 127.0.0.1 to the desktop. None for
/// a host that ssh could read as more than a host, and for port 0.
fn forward_spec(listen: u16, host: &str, port: u16) -> Option<String> {
    let plain = !host.is_empty()
        && !host.starts_with('-')
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || ".-_:%".contains(c));
    if !plain || listen == 0 || port == 0 {
        return None;
    }
    let host = if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_owned()
    };
    Some(format!("127.0.0.1:{listen}:{host}:{port}"))
}

/// Where connections are not shared: the login to the gateway, an `ssh`
/// command, forwards `listen` to the desktop itself, without a shell, and
/// ends if it cannot listen there.
pub fn own_forwarding(argv: &[String], listen: u16, host: &str, port: u16) -> Option<Vec<String>> {
    let spec = forward_spec(listen, host, port)?;
    let (program, rest) = argv.split_first()?;
    if program != "ssh" {
        return None;
    }
    let mut out = vec![program.clone()];
    out.extend(["-N", "-o", "ExitOnForwardFailure=yes", "-L"].map(str::to_owned));
    out.push(spec);
    out.extend_from_slice(rest);
    Some(out)
}

/// Reads the load of the server over this shared connection: only /proc
/// and `df` (`server_load::COMMAND`). The host name is not used.
pub fn load_command(control_path: &Path) -> Option<Vec<String>> {
    let mut argv = through(control_path)?;
    argv.extend(["-T", "--", "lotse", crate::server_load::COMMAND].map(str::to_owned));
    Some(argv)
}

/// Speaks SFTP on its input and output. The host name is not used.
pub fn sftp_command(control_path: &Path) -> Option<Vec<String>> {
    let mut argv = through(control_path)?;
    argv.extend(["-T", "-s", "--", "lotse", "sftp"].map(str::to_owned));
    Some(argv)
}

/// Speaks SFTP over a login of its own: the command of a tab as `command`
/// makes it (`ssh <options> -- <host>`, with `-N` after `ssh` for an SFTP
/// tab), with the subsystem instead of a shell. `None` for any other shape.
pub fn sftp_login_command(tab: &[String]) -> Option<Vec<String>> {
    let (host, rest) = tab.split_last()?;
    let (dashes, options) = rest.split_last()?;
    if options.first().map(String::as_str) != Some("ssh") || dashes != "--" || host.is_empty() {
        return None;
    }
    let mut argv = options.to_vec();
    if argv.get(1).map(String::as_str) == Some("-N") {
        argv.remove(1);
    }
    argv.extend(["-T", "-s", "--"].map(str::to_owned));
    argv.push(host.clone());
    argv.push("sftp".to_owned());
    Some(argv)
}

/// The control directory if connections can be shared. Where that is a matter of
/// the system, it is no error; where it fails, the reason is returned. Blocking.
pub fn prepare(launcher: &dyn Launcher) -> Result<Option<PathBuf>, String> {
    match launcher.sharing() {
        Ok(()) => launcher.prepare().map(Some),
        Err(_) => Ok(None),
    }
}

/// The configuration file that every ssh of Lotse reads instead of its own
/// (`ssh -F`), where the user keeps ~/.ssh/config without the Include line of
/// Lotse (decision 359); `None`: ssh reads its own files.
static OWN_CONFIG: Mutex<Option<String>> = Mutex::new(None);

/// Sets or clears that file (store::write_own_config writes it). A path
/// that is not text cannot be handed to ssh and counts as none.
pub fn set_own_config(path: Option<&Path>) {
    let path = path.and_then(Path::to_str).map(str::to_owned);
    *OWN_CONFIG.lock().unwrap_or_else(PoisonError::into_inner) = path;
}

/// The file that ssh is given with `-F`, if any.
pub fn own_config() -> Option<String> {
    OWN_CONFIG
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The ssh invocation for `target`. Without a control directory the connection
/// is not shared.
pub fn command(target: &Target, control_dir: Option<&Path>) -> Command {
    command_with_config(target, control_dir, own_config().as_deref())
}

/// `command` with the configuration file given (`-F`), or none.
pub fn command_with_config(
    target: &Target,
    control_dir: Option<&Path>,
    config: Option<&str>,
) -> Command {
    let mut argv = vec!["ssh".to_owned()];
    if let Some(config) = config {
        argv.extend(["-F".to_owned(), config.to_owned()]);
    }
    let mut option = |value: String| argv.extend(["-o".to_owned(), value]);
    if let Some(dir) = control_dir {
        // Percent signs would be read as tokens; quotes protect spaces.
        let dir = dir.to_string_lossy().replace('%', "%%");
        option("ControlMaster=auto".to_owned());
        option(format!("ControlPath=\"{dir}/%C\""));
        // The master moves to the background, so that closing the first tab
        // does not end the other sessions on the same connection.
        option("ControlPersist=10".to_owned());
    } else {
        option("ControlMaster=no".to_owned());
        option("ControlPath=none".to_owned());
    }
    if let Some(user) = &target.user {
        argv.extend(["-l".to_owned(), user.clone()]);
    }
    if let Some(port) = target.port {
        argv.extend(["-p".to_owned(), port.to_string()]);
    }
    // The way as `ssh -J`; the launcher of a system may make it another
    // way (on Linux a ProxyCommand that outlives the terminal).
    if let Some(jump) = target.jump.as_ref().filter(|jump| {
        let stations = crate::chain::split(jump);
        !stations.is_empty() && crate::chain::first_wrong(&stations).is_none()
    }) {
        argv.extend(["-J".to_owned(), jump.clone()]);
    }
    argv.extend(["--".to_owned(), target.host.clone()]);
    Command {
        env: Vec::new(),
        argv,
        title: target.label(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_log_in_by_themselves_with_the_command_of_the_tab() {
        let owned = |text: &str| text.split(' ').map(str::to_owned).collect::<Vec<_>>();
        let target = Target {
            user: Some("me".into()),
            port: Some(2222),
            ..Target::alias("box")
        };
        let tab = command(&target, None).argv;
        assert_eq!(
            sftp_login_command(&tab),
            Some(owned(
                "ssh -o ControlMaster=no -o ControlPath=none -l me -p 2222 -T -s -- box sftp"
            ))
        );
        // An SFTP tab logs in with -N; the files do not.
        let mut sftp_tab = tab.clone();
        sftp_tab.insert(1, "-N".to_owned());
        assert_eq!(sftp_login_command(&sftp_tab), sftp_login_command(&tab));
        // A user called -N stays.
        let odd = owned("ssh -l -N -- box");
        assert_eq!(
            sftp_login_command(&odd),
            Some(owned("ssh -l -N -T -s -- box sftp"))
        );
        for wrong in ["ssh box", "ssh -- box extra", "sh -c -- box", "ssh --", ""] {
            assert_eq!(sftp_login_command(&owned(wrong)), None, "{wrong}");
        }
    }

    #[test]
    fn without_the_include_line_ssh_reads_the_configuration_of_lotse() {
        let target = Target {
            jump: Some("j1".into()),
            ..Target::alias("box")
        };
        let config = "/home/me/.config/lotse/ssh_config";
        let tab = command_with_config(&target, None, Some(config)).argv;
        assert_eq!(
            tab[..4],
            ["ssh", "-F", config, "-o"],
            "the file comes first: {tab:?}"
        );
        assert_eq!(tab[tab.len() - 4..], ["-J", "j1", "--", "box"]);
        // What derives from the command of the tab keeps it.
        let files = sftp_login_command(&tab).expect("files");
        assert_eq!(files[..3], ["ssh", "-F", config]);
        let forwarding = own_forwarding(&tab, 40000, "desk", 3389).expect("forwarding");
        assert!(
            forwarding.windows(2).any(|w| w == ["-F", config]),
            "{forwarding:?}"
        );
        // Without the file, nothing changes.
        let plain = command_with_config(&target, None, None).argv;
        assert!(!plain.iter().any(|arg| arg == "-F"), "{plain:?}");
        // The shared connection needs no configuration at all.
        let check = check_command(Path::new("/run/user/1000/lotse/0123")).expect("check");
        assert_eq!(check[..3], ["ssh", "-F", "none"]);
    }

    #[test]
    fn the_forwarding_of_a_gateway_is_started_and_ended() {
        let path = Path::new("/run/user/1000/lotse/0123");
        let start = gateway_command(path, 40123, "desk.example.org", 3389, true).expect("start");
        let end = gateway_command(path, 40123, "desk.example.org", 3389, false).expect("end");
        let tail = |argv: &[String]| argv[argv.len() - 6..].to_vec();
        assert_eq!(
            tail(&start),
            [
                "-O",
                "forward",
                "-L",
                "127.0.0.1:40123:desk.example.org:3389",
                "--",
                "lotse"
            ]
        );
        assert_eq!(
            tail(&end),
            [
                "-O",
                "cancel",
                "-L",
                "127.0.0.1:40123:desk.example.org:3389",
                "--",
                "lotse"
            ]
        );
        assert_eq!(start[..start.len() - 6], end[..end.len() - 6]);
        assert!(start.contains(&"BatchMode=yes".to_owned()));
        assert!(start.contains(&"ControlMaster=no".to_owned()));
        let six = gateway_command(path, 40123, "fd00::5", 5900, true).expect("v6");
        assert!(six.contains(&"127.0.0.1:40123:[fd00::5]:5900".to_owned()));
        for (host, listen, port) in [
            ("-oProxyCommand=x", 1, 1),
            ("a b", 1, 1),
            ("a/b", 1, 1),
            ("", 1, 1),
            ("a", 0, 1),
            ("a", 1, 0),
        ] {
            assert_eq!(
                gateway_command(path, listen, host, port, true),
                None,
                "{host}"
            );
        }
    }

    #[test]
    fn a_login_of_its_own_forwards_by_itself() {
        let login = command(&Target::alias("gw"), None).argv;
        let own = own_forwarding(&login, 40123, "fd00::5", 3389).expect("own");
        assert_eq!(
            own[..6],
            [
                "ssh",
                "-N",
                "-o",
                "ExitOnForwardFailure=yes",
                "-L",
                "127.0.0.1:40123:[fd00::5]:3389"
            ]
        );
        assert_eq!(own[6..], login[1..]);
        assert_eq!(own_forwarding(&login, 40123, "-oProxyCommand=x", 1), None);
        assert_eq!(own_forwarding(&["sh".to_owned()], 1, "a", 1), None);
        assert_eq!(own_forwarding(&[], 1, "a", 1), None);
    }

    #[test]
    fn the_endpoint_is_what_the_configuration_says() {
        let text = "user admin\nhostname db1.example.org\nport 2222\nhostkeyalias none\nportx 1\n";
        let endpoint = Endpoint::from_settings(text).expect("endpoint");
        assert_eq!(
            endpoint,
            Endpoint {
                host: "db1.example.org".into(),
                user: "admin".into(),
                port: 2222
            }
        );
        // Order and unknown keys do not matter; a host name is needed.
        assert_eq!(Endpoint::from_settings("user x\nport 22\n"), None);
        let odd = Endpoint::from_settings("hostname a\u{1b}b\nport many\n").expect("odd");
        assert_eq!(
            (odd.host.contains('\u{1b}'), odd.user.as_str(), odd.port),
            (false, "", 0)
        );
        let typed = Target::parse("me@web1:2200").expect("target");
        assert_eq!(
            Endpoint::of_target(&typed),
            Endpoint {
                host: "web1".into(),
                user: "me".into(),
                port: 2200
            }
        );
    }

    #[test]
    fn jump_hosts_are_passed_in_order_when_they_are_stations() {
        let mut target = Target::alias("t");
        target.jump = Some("j1,alice@j2:2222".into());
        let argv = command(&target, None).argv;
        assert_eq!(
            argv[argv.len() - 4..],
            ["-J", "j1,alice@j2:2222", "--", "t"]
        );
        for wrong in ["a;b", "$(id)", "a,,b", "%h", "a'b", ""] {
            target.jump = Some(wrong.into());
            let argv = command(&target, None).argv;
            assert!(!argv.iter().any(|a| a == "-J"), "{wrong}");
        }
    }

    #[test]
    fn the_connection_notice_is_framed_and_printable() {
        let settings = "hostname db1.example.org\nuser admin\nport 2222\nproxyjump j1.example.org,admin@j2.example.org:2200\n";
        let endpoint = Endpoint::from_settings(settings).expect("endpoint");
        let jumps = jumps_from_settings(settings);
        assert_eq!(jumps, ["j1.example.org", "admin@j2.example.org:2200"]);
        let text = connection_notice(&endpoint, true, Some(&jumps));
        let lines: Vec<&str> = text.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 8, "{text}");
        // One width, framed with "#" only.
        let width = lines[0].chars().count();
        assert!(lines[0].chars().all(|c| c == '#'));
        assert_eq!(lines[0], lines[7]);
        for line in &lines[1..7] {
            assert!(line.starts_with("# ") && line.ends_with(" #"), "{line}");
            assert_eq!(line.chars().count(), width, "{line}");
            assert!(line.is_ascii());
        }
        assert!(
            text.contains("Target:            db1.example.org:2222"),
            "{text}"
        );
        assert!(text.contains("User:              admin"), "{text}");
        assert!(text.contains("File browser:      on, over the shared connection"));
        assert!(text.contains("Shared connection: used"));
        assert!(text.contains("Jump hosts:        j1.example.org -> admin@j2.example.org:2200"));
        // Not shared, no jumps, no user, port 22.
        let plain = Endpoint {
            host: "web1".into(),
            user: String::new(),
            port: 22,
        };
        let none = jumps_from_settings("proxyjump none\n");
        let text = connection_notice(&plain, false, Some(&none));
        assert!(text.contains("Target:            web1 "), "{text}");
        assert!(text.contains("as ssh decides"));
        assert!(text.contains("off, it needs a shared connection"));
        assert!(text.contains("Shared connection: not used"));
        assert!(text.contains("Jump hosts:        none set"));
        // Not known without an answer of ssh -G.
        let text = connection_notice(&plain, false, None);
        assert!(text.contains("Jump hosts:        unknown, ssh -G did not answer"));
        // What the configuration says cannot steer the terminal.
        let odd = Endpoint {
            host: "a\u{1b}]0;x\u{7}b".into(),
            user: "u\nv".into(),
            port: 0,
        };
        let jumps = jumps_from_settings("proxyjump j\u{1b}[2J\n");
        let text = connection_notice(&odd, false, Some(&jumps));
        assert!(
            !text
                .chars()
                .any(|c| c.is_control() && c != '\r' && c != '\n')
        );
        assert_eq!(text.matches('\n').count(), 8, "{text}");
    }

    fn target(user: Option<&str>, host: &str, port: Option<u16>) -> Result<Target, TargetError> {
        Ok(Target {
            user: user.map(str::to_owned),
            host: host.to_owned(),
            port,
            jump: None,
        })
    }

    #[test]
    fn valid_targets() {
        assert_eq!(Target::parse(" web1 "), target(None, "web1", None));
        assert_eq!(
            Target::parse("me@web1:2222"),
            target(Some("me"), "web1", Some(2222))
        );
        assert_eq!(
            Target::parse("ssh://me@web1:22/"),
            target(Some("me"), "web1", Some(22))
        );
        assert_eq!(
            Target::parse("a@corp@web1"),
            target(Some("a@corp"), "web1", None)
        );
        assert_eq!(
            Target::parse("[2001:db8::1]:22"),
            target(None, "2001:db8::1", Some(22))
        );
        assert_eq!(
            Target::parse("me@2001:db8::1"),
            target(Some("me"), "2001:db8::1", None)
        );
    }

    #[test]
    fn invalid_targets() {
        assert_eq!(Target::parse("  "), Err(TargetError::Empty));
        for text in [
            "-oProxyCommand=x",
            "u@-x",
            "-l@host",
            "@host",
            "u@",
            "a b",
            "h:0",
            "h:99999",
            "h:x",
            "h:",
            "[::1",
            "[::1]x",
            "h;id",
            "$(id)@h",
            "h/../x",
        ] {
            assert_eq!(Target::parse(text), Err(TargetError::Invalid), "{text}");
        }
    }

    #[test]
    fn users_typed_apart_from_the_host() {
        for user in ["root", "admin@corp.example", "jürgen", "a.b_c-d"] {
            assert!(Target::valid_user(user), "{user}");
        }
        for user in [
            "",
            "-oProxyCommand=x",
            "a b",
            "$(id)",
            "a;b",
            "a\nb",
            "a/b",
            "toor\u{202e}",
            "ro\u{200b}ot",
        ] {
            assert!(!Target::valid_user(user), "{user:?}");
        }
    }

    #[test]
    fn argv_with_control_socket() {
        let target = Target::parse("me@web1:2222").expect("target");
        let command = command(&target, Some(Path::new("/run/user/1%0/lotse")));
        assert_eq!(
            command.argv,
            [
                "ssh",
                "-o",
                "ControlMaster=auto",
                "-o",
                "ControlPath=\"/run/user/1%%0/lotse/%C\"",
                "-o",
                "ControlPersist=10",
                "-l",
                "me",
                "-p",
                "2222",
                "--",
                "web1"
            ]
        );
        assert_eq!(command.title, "me@web1:2222");
    }

    #[test]
    fn argv_without_control_socket() {
        let argv = command(&Target::alias("web1"), None).argv;
        assert!(argv.contains(&"ControlPath=none".to_owned()));
        assert_eq!(&argv[argv.len() - 2..], ["--", "web1"]);
    }

    struct Fake {
        sharing: Result<(), String>,
        prepared: Result<PathBuf, String>,
    }

    impl Launcher for Fake {
        fn sharing(&self) -> Result<(), String> {
            self.sharing.clone()
        }

        fn prepare(&self) -> Result<PathBuf, String> {
            assert!(self.sharing.is_ok(), "nothing to prepare");
            self.prepared.clone()
        }

        fn command(&self, target: &Target, control_dir: Option<&Path>) -> Command {
            command(target, control_dir)
        }
    }

    #[test]
    fn sharing_is_only_prepared_where_it_is_possible() {
        let fake = |sharing: Result<(), &str>, prepared: Result<&str, &str>| {
            prepare(&Fake {
                sharing: sharing.map_err(str::to_owned),
                prepared: prepared.map(PathBuf::from).map_err(str::to_owned),
            })
        };
        assert_eq!(fake(Ok(()), Ok("/run/x")), Ok(Some("/run/x".into())));
        assert_eq!(fake(Ok(()), Err("broken")), Err("broken".to_owned()));
        assert_eq!(fake(Err("no"), Ok("/run/x")), Ok(None));
    }

    #[test]
    fn commands_on_a_shared_connection_cannot_connect_by_themselves() {
        let check = check_command(Path::new("/run/user/1000/lotse/abc")).expect("command");
        assert_eq!(
            check,
            [
                "ssh",
                "-F",
                "none",
                "-o",
                "ControlPath=\"/run/user/1000/lotse/abc\"",
                "-o",
                "ControlMaster=no",
                "-o",
                "BatchMode=yes",
                "-o",
                "ProxyCommand=false",
                "-O",
                "check",
                "--",
                "lotse"
            ]
        );
        let sftp = sftp_command(Path::new("/tmp/a b%c/x")).expect("command");
        assert_eq!(sftp[..3], ["ssh", "-F", "none"]);
        assert_eq!(sftp[4], "ControlPath=\"/tmp/a b%%c/x\"");
        assert!(sftp.contains(&"ProxyCommand=false".to_owned()));
        assert!(sftp.contains(&"ControlMaster=no".to_owned()));
        assert_eq!(sftp[11..], ["-T", "-s", "--", "lotse", "sftp"]);
        // A path that would end the quotes.
        for path in ["/tmp/a\"b", "/tmp/a\\b", "/tmp/a\nb"] {
            assert_eq!(sftp_command(Path::new(path)), None, "{path:?}");
            assert_eq!(check_command(Path::new(path)), None, "{path:?}");
        }
    }

    #[test]
    fn tunnels_are_asked_of_the_shared_connection_only() {
        use crate::tunnels::Kind;
        let path = Path::new("/run/user/1000/lotse/x");
        let local = Tunnel::parse(Kind::Local, "8080", "db:5432").expect("tunnel");
        let start = tunnel_command(path, &local, true).expect("command");
        assert_eq!(start[..11], check_command(path).expect("command")[..11]);
        assert_eq!(
            start[11..],
            [
                "-O",
                "forward",
                "-L",
                "localhost:8080:db:5432",
                "--",
                "lotse"
            ]
        );
        let dynamic = Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel");
        let stop = tunnel_command(path, &dynamic, false).expect("command");
        assert_eq!(
            stop[11..],
            ["-O", "cancel", "-D", "localhost:1080", "--", "lotse"]
        );
        let remote = Tunnel::parse(Kind::Remote, "9000", "[::1]:22").expect("tunnel");
        let start = tunnel_command(path, &remote, true).expect("command");
        assert_eq!(start[13..15], ["-R", "localhost:9000:[::1]:22"]);
        assert_eq!(tunnel_command(Path::new("/tmp/a\"b"), &local, true), None);
        // On all addresses.
        let open = local.with_bind_all(true);
        let start = tunnel_command(path, &open, true).expect("command");
        assert_eq!(start[13..15], ["-L", "*:8080:db:5432"]);
        // The holder speaks only to the shared connection.
        let holder = holder_command(path).expect("command");
        assert_eq!(holder[..11], check_command(path).expect("command")[..11]);
        assert_eq!(holder[11..], ["-T", "-O", "proxy", "--", "lotse"]);
    }
}

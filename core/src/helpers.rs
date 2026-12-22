// SPDX-License-Identifier: GPL-3.0-or-later
//! Helpers around the sessions: ping, a check of the port, and the arguments
//! of ssh-keygen. Pure functions; the programs run elsewhere.

use crate::plain::Link;
use crate::sessions::Host;
use crate::ssh::Target;

/// Packets that ping sends.
pub const PING_COUNT: u32 = 4;

/// Where a check goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// Host and port as they are.
    Direct { host: String, port: u16 },
    /// What ssh makes of it: `ssh -G` says host name and port.
    Ssh(Target),
}

/// Where the session of `host` connects to; `None` for a serial line.
pub fn place_of(host: &Host) -> Option<Place> {
    match host {
        Host::Ssh(ssh) => Some(Place::Ssh(Target::alias(&ssh.alias))),
        Host::Rdp(profile) => Some(Place::Direct {
            host: profile.host.clone(),
            port: profile.port,
        }),
        Host::Plain(session) => match &session.link {
            Link::Telnet { host, port } | Link::Vnc { host, port, .. } => Some(Place::Direct {
                host: host.clone(),
                port: *port,
            }),
            Link::Ftp(ftp) => Some(Place::Direct {
                host: ftp.host.clone(),
                port: ftp.port,
            }),
            Link::Sftp(target) => Some(Place::Ssh(target.clone())),
            Link::Serial(_) => None,
        },
    }
}

/// `ssh -G`: what ssh would connect to, without connecting.
pub fn resolve_arguments(target: &Target) -> Vec<String> {
    resolve_arguments_with_config(target, crate::ssh::own_config().as_deref())
}

/// `resolve_arguments` with the configuration file of Lotse (`-F`), or none.
pub fn resolve_arguments_with_config(target: &Target, config: Option<&str>) -> Vec<String> {
    let mut argv = vec!["ssh".to_owned(), "-G".to_owned()];
    if let Some(config) = config {
        argv.extend(["-F".to_owned(), config.to_owned()]);
    }
    if let Some(user) = &target.user {
        argv.extend(["-l".to_owned(), user.clone()]);
    }
    if let Some(port) = target.port {
        argv.extend(["-p".to_owned(), port.to_string()]);
    }
    argv.extend(["--".to_owned(), target.host.clone()]);
    argv
}

/// Host name and port from the output of `ssh -G`.
pub fn resolved(output: &str) -> Option<(String, u16)> {
    let mut host = None;
    let mut port = None;
    for line in output.lines() {
        let Some((key, value)) = line.split_once(' ') else {
            continue;
        };
        match key {
            "hostname" if host.is_none() => host = Some(value.trim().to_owned()),
            "port" if port.is_none() => port = value.trim().parse().ok(),
            _ => {}
        }
    }
    let host = host.filter(|h| is_host_name(h))?;
    Some((host, port?))
}

/// A name or address that can be given to ping: no option, no spaces.
pub fn is_host_name(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && !host.starts_with('-')
        && !host.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// How long ping waits for an answer: two seconds, which macOS wants in
/// milliseconds.
const PING_WAIT: &str = if cfg!(target_os = "macos") {
    "2000"
} else {
    "2"
};

/// The command line of ping; numbers only, so that it does not wait for names.
pub fn ping_arguments(host: &str) -> Option<Vec<String>> {
    if !is_host_name(host) {
        return None;
    }
    let count = PING_COUNT.to_string();
    let argv = ["ping", "-n", "-c", &count, "-W", PING_WAIT, "--", host];
    Some(argv.iter().map(|a| (*a).to_owned()).collect())
}

/// What ping found.
#[derive(Debug, Clone, PartialEq)]
pub struct Ping {
    pub sent: u32,
    pub received: u32,
    /// Milliseconds, of the answers that came.
    pub average: Option<f64>,
}

/// The summary of ping (iputils, run with LC_ALL=C):
/// "4 packets transmitted, 3 received, 25% packet loss, time 3004ms" and
/// "rtt min/avg/max/mdev = 0.021/0.022/0.024/0.001 ms". That of macOS:
/// "4 packets transmitted, 3 packets received, 25.0% packet loss" and
/// "round-trip min/avg/max/stddev = 0.021/0.022/0.024/0.001 ms".
pub fn ping_summary(output: &str) -> Option<Ping> {
    let mut found = None;
    let mut average = None;
    for line in output.lines() {
        if let Some((sent, rest)) = line.split_once(" packets transmitted, ") {
            let received = rest.split(' ').next()?;
            found = Some((sent.trim().parse().ok()?, received.parse().ok()?));
        }
        let times = line
            .strip_prefix("rtt min/avg/max/mdev = ")
            .or_else(|| line.strip_prefix("round-trip min/avg/max/stddev = "));
        if let Some(values) = times {
            average = values
                .split('/')
                .nth(1)
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| v.is_finite() && *v >= 0.0);
        }
    }
    let (sent, received): (u32, u32) = found?;
    (received <= sent).then_some(Ping {
        sent,
        received,
        average: average.filter(|_| received > 0),
    })
}

/// The kinds of keys that the dialog offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Ed25519,
    Rsa,
    Ecdsa,
}

impl KeyKind {
    pub const ALL: [Self; 3] = [Self::Ed25519, Self::Rsa, Self::Ecdsa];

    /// The usual file name in ~/.ssh.
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Ed25519 => "id_ed25519",
            Self::Rsa => "id_rsa",
            Self::Ecdsa => "id_ecdsa",
        }
    }

    fn options(self) -> &'static [&'static str] {
        match self {
            Self::Ed25519 => &["-t", "ed25519"],
            Self::Rsa => &["-t", "rsa", "-b", "4096"],
            Self::Ecdsa => &["-t", "ecdsa", "-b", "521"],
        }
    }
}

/// The longest passphrase that ssh-keygen takes whole from an askpass
/// program; it would cut a longer one.
pub const MAX_PASSPHRASE: usize = 1023;

/// Why a key is not made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyError {
    /// The path is not absolute or has no plain file name.
    Path,
    /// A comment with line breaks or other control characters, or too long.
    Comment,
    /// A passphrase with a line break, or longer than ssh-keygen takes: it
    /// could not be handed over whole.
    Passphrase,
}

/// The command line of ssh-keygen. The passphrase is not in it: an empty one
/// is `-N ""`, any other comes from the askpass helper.
pub fn keygen_arguments(
    kind: KeyKind,
    path: &str,
    comment: &str,
    passphrase: &str,
) -> Result<Vec<String>, KeyError> {
    let file = std::path::Path::new(path);
    let plain_name = file
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| !n.starts_with('-') && !n.ends_with(".pub"));
    if !file.is_absolute() || !plain_name || path.chars().any(char::is_control) {
        return Err(KeyError::Path);
    }
    if comment.len() > 200 || comment.chars().any(char::is_control) {
        return Err(KeyError::Comment);
    }
    if passphrase.contains(['\n', '\r', '\0']) || passphrase.len() > MAX_PASSPHRASE {
        return Err(KeyError::Passphrase);
    }
    let mut argv = vec!["ssh-keygen".to_owned(), "-q".to_owned()];
    argv.extend(kind.options().iter().map(|o| (*o).to_owned()));
    argv.extend(["-f".to_owned(), path.to_owned()]);
    argv.extend(["-C".to_owned(), comment.to_owned()]);
    if passphrase.is_empty() {
        argv.extend(["-N".to_owned(), String::new()]);
    }
    Ok(argv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plain::{Ftp, Plain, Serial};
    use crate::rdp::profile::Profile;
    use crate::ssh_config::SshHost;

    #[test]
    fn places_of_all_kinds_of_sessions() {
        let ssh = Host::Ssh(SshHost {
            alias: "web".into(),
            hostname: Some("10.0.0.1".into()),
            ..SshHost::default()
        });
        assert_eq!(place_of(&ssh), Some(Place::Ssh(Target::alias("web"))));
        let rdp = Host::Rdp(Profile {
            host: "ts".into(),
            port: 3390,
            ..Profile::default()
        });
        let direct = |host: &str, port| Place::Direct {
            host: host.into(),
            port,
        };
        assert_eq!(place_of(&rdp), Some(direct("ts", 3390)));
        let plain = |link| {
            Host::Plain(Plain {
                id: "x".into(),
                name: "x".into(),
                link,
                folder: String::new(),
                favorite: false,
                extras: crate::extras::Extras::default(),
            })
        };
        let telnet = plain(Link::Telnet {
            host: "sw".into(),
            port: 23,
        });
        assert_eq!(place_of(&telnet), Some(direct("sw", 23)));
        let ftp = plain(Link::Ftp(Ftp {
            host: "files".into(),
            port: 2121,
            user: String::new(),
            secure: true,
        }));
        assert_eq!(place_of(&ftp), Some(direct("files", 2121)));
        let target = Target::parse("me@box:2200").expect("target");
        let sftp = plain(Link::Sftp(target.clone()));
        assert_eq!(place_of(&sftp), Some(Place::Ssh(target.clone())));
        let serial = plain(Link::Serial(Serial::default()));
        assert_eq!(place_of(&serial), None);
        assert_eq!(
            resolve_arguments(&target),
            ["ssh", "-G", "-l", "me", "-p", "2200", "--", "box"]
        );
        assert_eq!(
            resolve_arguments_with_config(&target, Some("/c/ssh_config")),
            [
                "ssh",
                "-G",
                "-F",
                "/c/ssh_config",
                "-l",
                "me",
                "-p",
                "2200",
                "--",
                "box"
            ]
        );
    }

    #[test]
    fn what_ssh_resolves_to() {
        let output = "user me\nhostname 10.0.0.1\nport 2200\nhostname other\n";
        assert_eq!(resolved(output), Some(("10.0.0.1".into(), 2200)));
        assert_eq!(resolved("hostname x\n"), None);
        assert_eq!(resolved("hostname -oProxy\nport 22\n"), None);
        assert_eq!(resolved("port 22\n"), None);
    }

    #[test]
    fn ping_lines_and_summaries() {
        assert_eq!(
            ping_arguments("host.example"),
            Some(
                [
                    "ping",
                    "-n",
                    "-c",
                    "4",
                    "-W",
                    PING_WAIT,
                    "--",
                    "host.example"
                ]
                .map(str::to_owned)
                .to_vec()
            )
        );
        for bad in ["", "-f", "a b", "a\nb", &"a".repeat(254)] {
            assert_eq!(ping_arguments(bad), None, "{bad:?}");
        }
        let output = "PING 127.0.0.1 (127.0.0.1) 56(84) bytes of data.\n\
            64 bytes from 127.0.0.1: icmp_seq=1 ttl=64 time=0.021 ms\n\n\
            --- 127.0.0.1 ping statistics ---\n\
            4 packets transmitted, 3 received, 25% packet loss, time 3004ms\n\
            rtt min/avg/max/mdev = 0.021/0.022/0.024/0.001 ms\n";
        assert_eq!(
            ping_summary(output),
            Some(Ping {
                sent: 4,
                received: 3,
                average: Some(0.022)
            })
        );
        let output = "--- 127.0.0.1 ping statistics ---\n\
            4 packets transmitted, 3 packets received, 25.0% packet loss\n\
            round-trip min/avg/max/stddev = 0.050/0.071/0.094/0.016 ms\n";
        assert_eq!(
            ping_summary(output),
            Some(Ping {
                sent: 4,
                received: 3,
                average: Some(0.071)
            })
        );
        let lost = "4 packets transmitted, 0 received, 100% packet loss, time 3060ms\n";
        assert_eq!(
            ping_summary(lost),
            Some(Ping {
                sent: 4,
                received: 0,
                average: None
            })
        );
        // With errors in between, as ping says for unreachable hosts.
        let errors = "4 packets transmitted, 0 received, +4 errors, 100% packet loss\n";
        assert_eq!(ping_summary(errors).map(|p| p.received), Some(0));
        assert_eq!(ping_summary("ping: unknown host"), None);
        assert_eq!(ping_summary("1 packets transmitted, 5 received, x\n"), None);
    }

    // Absolute paths of Unix; key files on Windows come with the Windows port
    // of the key dialog.
    #[cfg(unix)]
    #[test]
    fn keygen_lines_never_hold_a_passphrase() {
        let argv = keygen_arguments(KeyKind::Ed25519, "/home/me/.ssh/id_x", "me@pc", "secret")
            .expect("argv");
        assert_eq!(
            argv,
            [
                "ssh-keygen",
                "-q",
                "-t",
                "ed25519",
                "-f",
                "/home/me/.ssh/id_x",
                "-C",
                "me@pc"
            ]
        );
        assert!(!argv.iter().any(|a| a.contains("secret")));
        let argv = keygen_arguments(KeyKind::Rsa, "/k/id", "", "").expect("argv");
        assert_eq!(
            argv,
            [
                "ssh-keygen",
                "-q",
                "-t",
                "rsa",
                "-b",
                "4096",
                "-f",
                "/k/id",
                "-C",
                "",
                "-N",
                ""
            ]
        );
        let ecdsa = keygen_arguments(KeyKind::Ecdsa, "/k/id", "c", "").expect("argv");
        assert!(ecdsa.windows(2).any(|w| w == ["-b", "521"]));
        for path in ["id_x", "/k/-x", "/k/id.pub", "/k/a\nb", "/"] {
            let made = keygen_arguments(KeyKind::Ed25519, path, "", "");
            assert_eq!(made, Err(KeyError::Path), "{path:?}");
        }
        let long = "c".repeat(201);
        for comment in ["a\nb", "a\tb", long.as_str()] {
            let made = keygen_arguments(KeyKind::Ed25519, "/k/id", comment, "");
            assert_eq!(made, Err(KeyError::Comment));
        }
        let made = keygen_arguments(KeyKind::Ed25519, "/k/id", "", "a\nb");
        assert_eq!(made, Err(KeyError::Passphrase));
        let longest = "p".repeat(MAX_PASSPHRASE);
        assert!(keygen_arguments(KeyKind::Ed25519, "/k/id", "", &longest).is_ok());
        let longer = "p".repeat(MAX_PASSPHRASE + 1);
        let made = keygen_arguments(KeyKind::Ed25519, "/k/id", "", &longer);
        assert_eq!(made, Err(KeyError::Passphrase));
        assert_eq!(
            KeyKind::ALL.map(KeyKind::file_name),
            ["id_ed25519", "id_rsa", "id_ecdsa"]
        );
    }
}

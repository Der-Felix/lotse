//! An SSH gateway for an RDP or VNC session. Lotse reaches the desktop through
//! a forwarding from a free port on 127.0.0.1, over the shared ssh connection
//! to the gateway (`ssh -O forward`). The gateway is an SSH session of the
//! tree, whose ProxyJump chain ssh follows, or a host with port and user. Keys
//! in the file of the session, see docs/FORMATS.md.

use std::net::{Ipv4Addr, TcpListener};

use crate::i18n::gettext;
use crate::ssh::Target;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gateway {
    /// The alias of an SSH session.
    Session(String),
    /// A host with its port and user, where they are set.
    Host(Target),
}

/// Keys as they are written in TOML files.
pub const SESSION: &str = "gateway";
pub const HOST: &str = "gateway-host";
pub const PORT: &str = "gateway-port";
pub const USER: &str = "gateway-user";
pub const KEYS: [&str; 4] = [SESSION, HOST, PORT, USER];

/// Longest name or host.
const MAX: usize = 255;

/// A word that ssh reads as one argument and never as an option, and that
/// cannot reach a shell through a ProxyCommand with %h or %r: the same rule
/// as `Target::parse`.
fn plain_word(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= MAX
        && !text.starts_with('-')
        && !text.contains(|c: char| {
            c.is_whitespace() || c.is_control() || "'\"`$\\;&<>|(){}!*?#/".contains(c)
        })
}

impl Gateway {
    /// The gateway as an ssh target: the alias, or the host with its user
    /// and port.
    pub fn target(&self) -> Target {
        match self {
            Self::Session(alias) => Target::alias(alias),
            Self::Host(target) => target.clone(),
        }
    }

    /// For the user: the alias or `user@host:port`.
    pub fn label(&self) -> String {
        match self {
            Self::Session(alias) => alias.clone(),
            Self::Host(target) => target.label(),
        }
    }

    /// From the values of the dialog. Empty means none; an error names the
    /// value that is wrong.
    pub fn from_values(
        session: &str,
        host: &str,
        port: &str,
        user: &str,
    ) -> Result<Option<Self>, &'static str> {
        let (session, host, port, user) = (session.trim(), host.trim(), port.trim(), user.trim());
        if !session.is_empty() {
            if !host.is_empty() || !port.is_empty() || !user.is_empty() {
                return Err(HOST);
            }
            return if plain_word(session) && !session.contains('@') {
                Ok(Some(Self::Session(session.to_owned())))
            } else {
                Err(SESSION)
            };
        }
        if host.is_empty() {
            return if port.is_empty() && user.is_empty() {
                Ok(None)
            } else {
                Err(HOST)
            };
        }
        let host_ok = plain_word(host)
            && host
                .chars()
                .all(|c| c.is_alphanumeric() || ".-_:%".contains(c));
        if !host_ok {
            return Err(HOST);
        }
        let port = match port {
            "" => None,
            text => Some(
                text.parse::<u16>()
                    .ok()
                    .filter(|p| *p != 0 && text.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or(PORT)?,
            ),
        };
        if !user.is_empty() && (!plain_word(user) || user.contains('@')) {
            return Err(USER);
        }
        Ok(Some(Self::Host(Target {
            user: Some(user.to_owned()).filter(|u| !u.is_empty()),
            host: host.to_owned(),
            port,
        })))
    }

    /// The values for the dialog: session, host, port, user.
    pub fn values(gateway: Option<&Self>) -> [String; 4] {
        match gateway {
            None => Default::default(),
            Some(Self::Session(alias)) => {
                [alias.clone(), String::new(), String::new(), String::new()]
            }
            Some(Self::Host(target)) => [
                String::new(),
                target.host.clone(),
                target.port.map(|p| p.to_string()).unwrap_or_default(),
                target.user.clone().unwrap_or_default(),
            ],
        }
    }

    /// From a TOML table; none without its keys. An error names the key.
    pub fn from_table(table: &toml::Table) -> Result<Option<Self>, (&'static str, String)> {
        let text = |key: &'static str| -> Result<String, (&'static str, String)> {
            match table.get(key) {
                None => Ok(String::new()),
                Some(value) => value
                    .as_str()
                    .map(str::to_owned)
                    .ok_or((key, format!("\"{key}\" is invalid"))),
            }
        };
        let port = match table.get(PORT) {
            None => String::new(),
            Some(value) => value
                .as_integer()
                .map(|p| p.to_string())
                .ok_or((PORT, format!("\"{PORT}\" is invalid")))?,
        };
        let (session, host, user) = (text(SESSION)?, text(HOST)?, text(USER)?);
        Self::from_values(&session, &host, &port, &user).map_err(|key| {
            let text = if key == HOST && !session.is_empty() {
                format!("\"{SESSION}\" and \"{HOST}\" exclude each other")
            } else {
                format!("\"{key}\" is invalid")
            };
            (key, text)
        })
    }

    /// The keys of a TOML file, set or removed.
    pub fn write(gateway: Option<&Self>, table: &mut toml_edit::Table) {
        for key in KEYS {
            table.remove(key);
        }
        match gateway {
            None => {}
            Some(Self::Session(alias)) => crate::document::set(table, SESSION, alias.as_str()),
            Some(Self::Host(target)) => {
                crate::document::set(table, HOST, target.host.as_str());
                if let Some(port) = target.port {
                    crate::document::set(table, PORT, i64::from(port));
                }
                if let Some(user) = &target.user {
                    crate::document::set(table, USER, user.as_str());
                }
            }
        }
    }

    /// The lines of a new TOML file.
    pub fn lines(gateway: Option<&Self>) -> String {
        let quote = crate::rdp::known::quote;
        match gateway {
            None => String::new(),
            Some(Self::Session(alias)) => format!("{SESSION} = {}\n", quote(alias)),
            Some(Self::Host(target)) => {
                let mut text = format!("{HOST} = {}\n", quote(&target.host));
                if let Some(port) = target.port {
                    text += &format!("{PORT} = {port}\n");
                }
                if let Some(user) = &target.user {
                    text += &format!("{USER} = {}\n", quote(user));
                }
                text
            }
        }
    }
}

/// A port on 127.0.0.1 that is free when asked, chosen by the system. ssh may
/// find it taken by the time it listens: see `taken`.
pub fn free_port() -> std::io::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    Ok(listener.local_addr()?.port())
}

/// How often a new port is tried after ssh found the last one taken.
pub const TRIES: usize = 5;

/// Whether ssh refused a forwarding because its port was taken in the
/// meantime, so that another one is worth a try.
pub fn taken(said: &str) -> bool {
    [
        "Address already in use",
        "Port forwarding failed",
        "cannot listen",
    ]
    .iter()
    .any(|text| said.contains(text))
}

/// What went wrong on the way to the desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The gateway did not answer.
    Unreachable,
    /// The gateway refused the login.
    Refused,
    /// The gateway could not reach the desktop.
    Target,
}

impl Failure {
    pub fn message(self, gateway: &str, target: &str) -> String {
        match self {
            Self::Unreachable => gettext("The SSH gateway {gateway} cannot be reached."),
            Self::Refused => gettext("The SSH gateway {gateway} refused the login."),
            Self::Target => gettext("The SSH gateway {gateway} cannot reach {target}."),
        }
        .replace("{gateway}", gateway)
        .replace("{target}", target)
    }
}

/// What ssh said when it ended before the connection to the gateway stood;
/// `None` if that does not tell.
pub fn login_failure(said: &str) -> Option<Failure> {
    const REFUSED: [&str; 3] = [
        "Permission denied",
        "Too many authentication failures",
        "Authentication failed",
    ];
    const UNREACHABLE: [&str; 8] = [
        "Could not resolve hostname",
        "Connection refused",
        "Connection timed out",
        "No route to host",
        "Network is unreachable",
        "Connection closed by",
        "Connection reset by",
        "kex_exchange_identification",
    ];
    if REFUSED.iter().any(|text| said.contains(text)) {
        Some(Failure::Refused)
    } else if UNREACHABLE.iter().any(|text| said.contains(text)) {
        Some(Failure::Unreachable)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_free_port_is_free_and_another_than_one_in_use() {
        let held = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
        let used = held.local_addr().expect("address").port();
        for _ in 0..20 {
            let port = free_port().expect("port");
            assert_ne!(port, used);
            assert_ne!(port, 0);
            // Nobody holds it: it can be taken.
            drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).expect("free"));
        }
        assert!(taken(
            "bind [127.0.0.1]:40000: Address already in use\nmux_client_forward: forwarding request failed: Port forwarding failed"
        ));
        assert!(!taken(
            "Control socket connect(/run/x): No such file or directory"
        ));
    }

    #[test]
    fn gateways_are_read_written_and_checked() {
        let session = Gateway::from_values("bastion", "", "", "").expect("ok");
        assert_eq!(session, Some(Gateway::Session("bastion".into())));
        let host = Gateway::from_values("", "jump.example.org", "2222", "alice").expect("ok");
        assert_eq!(
            host,
            Some(Gateway::Host(Target {
                user: Some("alice".into()),
                host: "jump.example.org".into(),
                port: Some(2222)
            }))
        );
        assert_eq!(Gateway::from_values("", "", "", ""), Ok(None));
        for (values, key) in [
            (["bastion", "jump", "", ""], HOST),
            (["-oProxyCommand=x", "", "", ""], SESSION),
            (["a b", "", "", ""], SESSION),
            (["", "", "22", ""], HOST),
            (["", "", "", "alice"], HOST),
            (["", "-jump", "", ""], HOST),
            (["", "jump/x", "", ""], HOST),
            (["", "jump", "0", ""], PORT),
            (["", "jump", "+22", ""], PORT),
            (["", "jump", "70000", ""], PORT),
            (["", "jump", "", "-l"], USER),
            (["", "jump", "", "a@b"], USER),
        ] {
            let [s, h, p, u] = values;
            assert_eq!(Gateway::from_values(s, h, p, u), Err(key), "{values:?}");
        }
        for gateway in [session.as_ref(), host.as_ref(), None] {
            let text = Gateway::lines(gateway);
            let table: toml::Table = text.parse().expect("toml");
            assert_eq!(Gateway::from_table(&table).expect("read").as_ref(), gateway);
            assert_eq!(
                Gateway::from_values(
                    &Gateway::values(gateway)[0],
                    &Gateway::values(gateway)[1],
                    &Gateway::values(gateway)[2],
                    &Gateway::values(gateway)[3],
                )
                .expect("values")
                .as_ref(),
                gateway
            );
        }
        let both: toml::Table = "gateway = 'a'\ngateway-host = 'b'\n".parse().expect("toml");
        let (key, text) = Gateway::from_table(&both).expect_err("both");
        assert_eq!(key, HOST);
        assert!(text.contains("exclude each other"), "{text}");
        let wrong: toml::Table = "gateway-host = 'b'\ngateway-port = 'x'\n"
            .parse()
            .expect("toml");
        assert_eq!(Gateway::from_table(&wrong).expect_err("port").0, PORT);
        // Set and removed in an existing file; the rest stays.
        let mut document: toml_edit::DocumentMut = "host = 'h' # here\ngateway = 'old'\n"
            .parse()
            .expect("toml");
        Gateway::write(host.as_ref(), document.as_table_mut());
        let written = document.to_string();
        assert!(written.starts_with("host = 'h' # here\n"), "{written}");
        assert!(!written.contains("old"), "{written}");
        Gateway::write(None, document.as_table_mut());
        assert_eq!(document.to_string(), "host = 'h' # here\n");
        assert_eq!(session.expect("session").target(), Target::alias("bastion"));
        assert_eq!(host.expect("host").label(), "alice@jump.example.org:2222");
    }

    #[test]
    fn gateways_cannot_reach_a_shell() {
        // What a ProxyCommand with %h or %r would hand to a shell.
        for word in [
            "$(id)",
            "a;b",
            "a|b",
            "`id`",
            "a&b",
            "a>b",
            "a/b",
            "-oProxyCommand=x",
        ] {
            assert!(Gateway::from_values(word, "", "", "").is_err(), "{word}");
            assert!(Gateway::from_values("", word, "", "").is_err(), "{word}");
            assert!(
                Gateway::from_values("", "jump", "", word).is_err(),
                "{word}"
            );
        }
        assert!(Gateway::from_values("jump-1.example_org", "", "", "").is_ok());
    }

    #[test]
    fn what_ssh_said_tells_the_failure_apart() {
        let cases = [
            (
                "ssh: connect to host 127.0.0.1 port 3398: Connection refused",
                Some(Failure::Unreachable),
            ),
            (
                "ssh: Could not resolve hostname nowhere.invalid: Name or service not known",
                Some(Failure::Unreachable),
            ),
            (
                "ssh: connect to host 192.0.2.1 port 22: Connection timed out",
                Some(Failure::Unreachable),
            ),
            (
                "nobody@127.0.0.1: Permission denied (publickey).",
                Some(Failure::Refused),
            ),
            (
                "Received disconnect from 127.0.0.1 port 3391:2: Too many authentication failures",
                Some(Failure::Refused),
            ),
            ("Host key verification failed.", None),
            ("", None),
        ];
        for (said, failure) in cases {
            assert_eq!(login_failure(said), failure, "{said}");
        }
        let text = Failure::Target.message("bastion", "desk:3389");
        assert!(
            text.contains("bastion") && text.contains("desk:3389"),
            "{text}"
        );
    }
}

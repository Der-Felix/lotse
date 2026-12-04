// SPDX-License-Identifier: GPL-3.0-or-later
//! An SSH gateway for an RDP or VNC session. Lotse reaches the desktop through
//! a forwarding from a free port on 127.0.0.1, over the shared ssh connection
//! to the gateway (`ssh -O forward`). The gateway is a way of one or more
//! stations (crate::chain): the last one reaches the desktop, the others are
//! its jumps; a station that is the alias of an SSH session brings the
//! ProxyJump of that session along where it is the only one. Keys in the
//! file of the session, see docs/FORMATS.md.

use std::net::{Ipv4Addr, TcpListener};

use crate::chain;
use crate::i18n::gettext;
use crate::ssh::Target;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gateway {
    /// Never empty; each one passes `chain::station_ok`.
    stations: Vec<String>,
}

/// Keys as they are written in TOML files: `gateway` is the list of
/// stations; a single text and the other three keys are the forms before
/// 1.3.0, read and never written.
pub const SESSION: &str = "gateway";
pub const HOST: &str = "gateway-host";
pub const PORT: &str = "gateway-port";
pub const USER: &str = "gateway-user";
pub const KEYS: [&str; 4] = [SESSION, HOST, PORT, USER];

impl Gateway {
    /// From its stations in order; none if there are none, an error with
    /// the place of the first that is not one.
    pub fn new(stations: Vec<String>) -> Result<Option<Self>, usize> {
        let stations: Vec<String> = stations.into_iter().map(|s| s.trim().to_owned()).collect();
        if let Some(wrong) = chain::first_wrong(&stations) {
            return Err(wrong);
        }
        Ok(Some(Self { stations }).filter(|g| !g.stations.is_empty()))
    }

    pub fn stations(&self) -> &[String] {
        &self.stations
    }

    /// The stations for the dialog; none for no gateway.
    pub fn stations_of(gateway: Option<&Self>) -> Vec<String> {
        gateway.map(|g| g.stations.clone()).unwrap_or_default()
    }

    /// The last station as the ssh target, the others as its jumps.
    pub fn target(&self) -> Target {
        chain::last_through(&self.stations).unwrap_or_default()
    }

    /// For the user: the stations in their order.
    pub fn label(&self) -> String {
        chain::arrows(&self.stations)
    }

    /// For people, when the login over the way ended before it stood: what
    /// went wrong, and where. `levels` as for `chain::explain`.
    pub fn login_message(&self, said: &str, desktop: &str, levels: &[Option<String>]) -> String {
        let label = self.label();
        if self.stations.len() > 1 {
            if let Some(text) = chain::explain(&self.stations, said, Some(desktop), levels) {
                return text;
            }
        } else if let Some(failure) = login_failure(said) {
            return failure.message(&label, desktop);
        }
        gettext("The login to the SSH gateway {gateway} failed: {said}")
            .replace("{gateway}", &label)
            .replace(
                "{said}",
                crate::remote::display(said.trim().as_bytes()).as_str(),
            )
    }

    /// For people, when the last station could not reach the desktop.
    pub fn target_message(&self, desktop: &str) -> String {
        if self.stations.len() > 1 {
            let broke = chain::Broken {
                station: self.stations.len() - 1,
                fault: chain::Fault::Onward(String::new()),
            };
            broke.message(&self.stations, Some(desktop))
        } else {
            Failure::Target.message(&self.label(), desktop)
        }
    }

    /// From a TOML table; none without its keys. An error names the key.
    pub fn from_table(table: &toml::Table) -> Result<Option<Self>, (&'static str, String)> {
        let invalid = |key: &'static str| (key, format!("\"{key}\" is invalid"));
        let old = [HOST, PORT, USER]
            .iter()
            .any(|key| table.contains_key(*key));
        let stations = match table.get(SESSION) {
            Some(_) if old => {
                return Err((
                    HOST,
                    format!("\"{SESSION}\" and \"{HOST}\" exclude each other"),
                ));
            }
            Some(toml::Value::Array(list)) => list
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| invalid(SESSION))
                })
                .collect::<Result<Vec<_>, _>>()?,
            // The form before 1.3.0: the alias of an SSH session.
            Some(toml::Value::String(alias)) if !alias.contains(['@', ':', '[']) => {
                vec![alias.clone()]
            }
            Some(_) => return Err(invalid(SESSION)),
            None if !old => return Ok(None),
            // The form before 1.3.0: one host with port and user.
            None => {
                let text = |key: &'static str| match table.get(key) {
                    None => Ok(String::new()),
                    Some(value) => value
                        .as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| invalid(key)),
                };
                let port = match table.get(PORT) {
                    None => String::new(),
                    Some(value) => value
                        .as_integer()
                        .map(|p| p.to_string())
                        .ok_or_else(|| invalid(PORT))?,
                };
                let user = text(USER)?;
                if !user.is_empty() && !chain::station_ok(&format!("{user}@a")) {
                    return Err(invalid(USER));
                }
                if !port.is_empty() && !chain::station_ok(&format!("a:{port}")) {
                    return Err(invalid(PORT));
                }
                match chain::from_parts(&text(HOST)?, &port, &user) {
                    Ok(Some(station)) => vec![station],
                    _ => return Err(invalid(HOST)),
                }
            }
        };
        if stations.is_empty() {
            return Err(invalid(SESSION));
        }
        Self::new(stations).map_err(|_| invalid(SESSION))
    }

    /// Into an existing table, in place of what it said before; the forms
    /// before 1.3.0 go.
    pub fn write(gateway: Option<&Self>, table: &mut toml_edit::Table) {
        for key in KEYS {
            if gateway.is_none() || key != SESSION {
                table.remove(key);
            }
        }
        if let Some(gateway) = gateway {
            let list: toml_edit::Array = gateway.stations.iter().map(String::as_str).collect();
            crate::document::set(table, SESSION, list);
        }
    }

    /// As the lines of a new file; empty for none.
    pub fn lines(gateway: Option<&Self>) -> String {
        let quote = crate::rdp::known::quote;
        match gateway {
            None => String::new(),
            Some(gateway) => {
                let list: Vec<String> = gateway.stations.iter().map(|s| quote(s)).collect();
                format!("{SESSION} = [{}]\n", list.join(", "))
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

    fn stations(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn gateways_are_read_written_and_checked() {
        let one = Gateway::new(stations(&["bastion"]))
            .expect("ok")
            .expect("some");
        let three = Gateway::new(stations(&[
            "bastion",
            "alice@jump.example.org:2222",
            "[2001:db8::1]",
        ]))
        .expect("ok")
        .expect("some");
        assert_eq!(Gateway::new(Vec::new()), Ok(None));
        assert_eq!(Gateway::new(stations(&["a", "b c"])), Err(1));
        assert_eq!(Gateway::new(stations(&["-oProxyCommand=x"])), Err(0));
        // The last station is the target, the others its jumps, in order.
        let target = three.target();
        assert_eq!((target.host.as_str(), target.port), ("2001:db8::1", None));
        assert_eq!(
            target.jump.as_deref(),
            Some("bastion,alice@jump.example.org:2222")
        );
        assert_eq!(one.target(), Target::alias("bastion"));
        assert_eq!(
            three.label(),
            "bastion → alice@jump.example.org:2222 → [2001:db8::1]"
        );
        for gateway in [Some(&one), Some(&three), None] {
            let text = Gateway::lines(gateway);
            let table: toml::Table = text.parse().expect("toml");
            assert_eq!(Gateway::from_table(&table).expect("read").as_ref(), gateway);
        }
        assert_eq!(Gateway::lines(Some(&one)), "gateway = [\"bastion\"]\n");
        // The forms before 1.3.0 are read.
        let read = |text: &str| Gateway::from_table(&text.parse::<toml::Table>().expect("toml"));
        assert_eq!(
            read("gateway = 'bastion'\n").expect("old alias"),
            Some(one.clone())
        );
        let old = read(
            "gateway-host = 'jump.example.org'\ngateway-port = 2222\ngateway-user = 'alice'\n",
        )
        .expect("old host")
        .expect("some");
        assert_eq!(old.stations(), ["alice@jump.example.org:2222"]);
        let (key, text) = read("gateway = 'a'\ngateway-host = 'b'\n").expect_err("both");
        assert_eq!(key, HOST);
        assert!(text.contains("exclude each other"), "{text}");
        assert_eq!(
            read("gateway-host = 'b'\ngateway-port = 'x'\n")
                .expect_err("port")
                .0,
            PORT
        );
        assert_eq!(
            read("gateway-host = 'b'\ngateway-port = 0\n")
                .expect_err("port")
                .0,
            PORT
        );
        assert_eq!(read("gateway-port = 22\n").expect_err("no host").0, HOST);
        assert_eq!(
            read("gateway-host = 'b'\ngateway-user = 'a@b'\n")
                .expect_err("user")
                .0,
            USER
        );
        assert_eq!(read("gateway = []\n").expect_err("empty").0, SESSION);
        assert_eq!(read("gateway = ['a', 1]\n").expect_err("number").0, SESSION);
        assert_eq!(
            read("gateway = ['a', 'b;c']\n").expect_err("wrong").0,
            SESSION
        );
        // An old text with a user or port is no alias.
        assert_eq!(read("gateway = 'me@b'\n").expect_err("old text").0, SESSION);
        // Set and removed in an existing file; the rest stays, old keys go.
        let mut document: toml_edit::DocumentMut =
            "host = 'h' # here\ngateway-host = 'old'\ngateway-port = 22\n"
                .parse()
                .expect("toml");
        Gateway::write(Some(&three), document.as_table_mut());
        let written = document.to_string();
        assert!(written.starts_with("host = 'h' # here\n"), "{written}");
        assert!(
            !written.contains("old") && !written.contains("gateway-port"),
            "{written}"
        );
        assert_eq!(read(&written).expect("again").as_ref(), Some(&three));
        Gateway::write(None, document.as_table_mut());
        assert_eq!(document.to_string(), "host = 'h' # here\n");
    }

    #[test]
    fn messages_name_the_gateway_or_the_station() {
        let one = Gateway::new(stations(&["bastion"]))
            .expect("ok")
            .expect("some");
        let three = Gateway::new(stations(&["j1", "j2", "t"]))
            .expect("ok")
            .expect("some");
        let refused = "nobody@127.0.0.1: Permission denied (publickey).\nConnection closed by UNKNOWN port 65535\n";
        let info = [Some("info".to_owned()), Some("info".to_owned())];
        assert_eq!(
            one.login_message(refused, "desk:3389", &[]),
            "The SSH gateway bastion refused the login."
        );
        assert_eq!(
            three.login_message(refused, "desk:3389", &info),
            "The way through SSH broke at station 2 of 3 (j2): it refused the login."
        );
        assert!(
            three
                .login_message("odd", "desk:3389", &info)
                .contains("failed: odd")
        );
        assert_eq!(
            one.target_message("desk:3389"),
            "The SSH gateway bastion cannot reach desk:3389."
        );
        assert_eq!(
            three.target_message("desk:3389"),
            "The way through SSH broke at station 3 of 3 (t): it cannot reach desk:3389."
        );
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
            "a,b",
        ] {
            assert!(Gateway::new(stations(&[word])).is_err(), "{word}");
            assert!(Gateway::new(stations(&["jump", word])).is_err(), "{word}");
            assert!(
                Gateway::new(stations(&[&format!("{word}@jump")])).is_err(),
                "{word}"
            );
        }
        assert!(Gateway::new(stations(&["jump-1.example_org"])).is_ok());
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

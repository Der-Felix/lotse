// SPDX-License-Identifier: GPL-3.0-or-later
//! A way through SSH: one station after the other, as ssh passes them with
//! ProxyJump. Each station is `[user@]host[:port]`, an IPv6 address (or,
//! as `ssh -G` writes it, an IPv4 address) in brackets; a single word is a host to ssh, which looks it up in its
//! configuration first, so the alias of an SSH session is a station too.
//! The same form serves the jump hosts of an SSH session (ProxyJump, divided
//! by commas) and the SSH gateway of an RDP or VNC session (a list).
//!
//! When the way breaks, ssh does not say where. Every ssh after the station
//! that gave up ends with "Connection closed by UNKNOWN port 65535", so the
//! number of those lines tells the station, as long as none of the later
//! stations logs below INFO (`countable`).

use crate::i18n::gettext;
use crate::ssh::Target;

/// One station: `[user@]host[:port]`, an IPv6 address in brackets. Nothing
/// that ssh would read as an option or that could reach a shell. The user
/// may be one of a domain, `user@domain` or `DOMAIN\user` (GitHub issue 1):
/// ssh takes the last "@" as the end of the user.
pub fn station_ok(part: &str) -> bool {
    let word = |text: &str| {
        !text.is_empty()
            && text.len() <= 255
            && !text.starts_with('-')
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    };
    let user_ok = |user: &str| {
        let plain: String = user.chars().filter(|c| !"@\\".contains(*c)).collect();
        word(&plain)
            && user.len() <= 255
            && !user.starts_with(['-', '@', '\\'])
            && !user.ends_with(['@', '\\'])
    };
    let (user, rest) = match part.rsplit_once('@') {
        Some((user, rest)) => (Some(user), rest),
        None => (None, part),
    };
    let (host, port) = match rest.strip_prefix('[') {
        Some(inner) => {
            let Some((address, after)) = inner.split_once(']') else {
                return false;
            };
            let v6 = address.contains(':')
                && address
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() || ":.".contains(c));
            // ssh -G writes a numeric IPv4 jump host in brackets as well.
            let v4 = address.parse::<std::net::Ipv4Addr>().is_ok();
            let port = match after.strip_prefix(':') {
                Some(port) => Some(port),
                None if after.is_empty() => None,
                None => return false,
            };
            (v6 || v4, port)
        }
        None => match rest.split_once(':') {
            Some((host, port)) => (word(host), Some(port)),
            None => (word(rest), None),
        },
    };
    let port_ok = port.is_none_or(|port| {
        let digits =
            !port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit());
        digits && port.parse::<u16>().is_ok_and(|port| port != 0)
    });
    user.is_none_or(user_ok) && host && port_ok
}

/// The stations of a ProxyJump value, in order; empty for none.
pub fn split(text: &str) -> Vec<String> {
    let text = text.trim();
    if text.is_empty() || text.eq_ignore_ascii_case("none") {
        return Vec::new();
    }
    text.split(',').map(|part| part.trim().to_owned()).collect()
}

/// The ProxyJump value of the stations.
pub fn join(stations: &[String]) -> String {
    stations.join(",")
}

/// The first station that is not one, counted from 0.
pub fn first_wrong(stations: &[String]) -> Option<usize> {
    stations.iter().position(|station| !station_ok(station))
}

/// Parts, or a line to add a station, that make no station.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotStation;

/// A station from its parts in the dialog: host, port and user. Empty host:
/// none. An error if the parts make no station.
pub fn from_parts(host: &str, port: &str, user: &str) -> Result<Option<String>, NotStation> {
    let (host, port, user) = (host.trim(), port.trim(), user.trim());
    if host.is_empty() {
        return if port.is_empty() && user.is_empty() {
            Ok(None)
        } else {
            Err(NotStation)
        };
    }
    let mut text = String::new();
    if !user.is_empty() {
        text.push_str(user);
        text.push('@');
    }
    if host.contains(':') && !host.starts_with('[') {
        text.push_str(&format!("[{host}]"));
    } else {
        text.push_str(host);
    }
    if !port.is_empty() {
        text.push(':');
        text.push_str(port);
    }
    if station_ok(&text) {
        Ok(Some(text))
    } else {
        Err(NotStation)
    }
}

/// The parts of a station for the dialog: host, port, user.
pub fn parts(station: &str) -> (String, String, String) {
    let target = target(station);
    (
        target.host,
        target.port.map(|p| p.to_string()).unwrap_or_default(),
        target.user.unwrap_or_default(),
    )
}

/// A station as an ssh target, without jumps.
pub fn target(station: &str) -> Target {
    let (user, rest) = match station.rsplit_once('@') {
        Some((user, rest)) => (Some(user.to_owned()), rest),
        None => (None, station),
    };
    let (host, port) = match rest.strip_prefix('[') {
        Some(inner) => match inner.split_once(']') {
            Some((address, after)) => (address, after.strip_prefix(':')),
            None => (inner, None),
        },
        None => match rest.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        },
    };
    Target {
        user,
        host: host.to_owned(),
        port: port.and_then(|p| p.parse().ok()),
        jump: None,
    }
}

/// The last station as the target, the others as its jumps.
pub fn last_through(stations: &[String]) -> Option<Target> {
    let (last, before) = stations.split_last()?;
    let mut target = target(last);
    if !before.is_empty() {
        target.jump = Some(join(before));
    }
    Some(target)
}

/// For people: the stations in their order.
pub fn arrows(stations: &[String]) -> String {
    stations.join(" → ")
}

/// What the terminal of a gateway login shows first: the stations in their
/// order and what the last one leads to. Framed with "#" only.
pub fn notice(stations: &[String], beyond: &str) -> String {
    let printable = |text: &str| crate::ssh_config::printable(text).replace('\n', "\u{fffd}");
    let mut rows: Vec<(String, String)> = stations
        .iter()
        .enumerate()
        .map(|(at, station)| {
            let label = gettext("Station {number}").replace("{number}", &(at + 1).to_string());
            (label, printable(station))
        })
        .collect();
    rows.push((gettext("Then"), printable(beyond)));
    crate::ssh::frame(&gettext("Lotse: way through SSH"), &rows)
}

/// Whether ssh writes the line that counts the stations at this LogLevel
/// (`ssh -G` says it in lower case).
pub fn countable(log_level: &str) -> bool {
    let level = log_level.trim().to_ascii_uppercase();
    level == "INFO" || level == "VERBOSE" || level.starts_with("DEBUG")
}

/// What went wrong at a station.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// It cannot be reached: no answer, refused, or the name is unknown.
    Unreachable,
    /// Its name is known neither as a session nor as a host.
    Unknown,
    /// It refused the login.
    Refused,
    /// Its host key differs from the one known.
    HostKey,
    /// It cannot, or may not, open the way to the next station; with the
    /// reason that ssh gives.
    Onward(String),
}

/// Where a way broke: the station, counted from 0, and what happened there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broken {
    pub station: usize,
    pub fault: Fault,
}

const CLOSED: &str = "Connection closed by UNKNOWN port 65535";

/// Where a way of `count` stations broke, from what ssh said. None if ssh
/// said nothing that tells it.
pub fn broken(said: &str, count: usize) -> Option<Broken> {
    if count == 0 {
        return None;
    }
    let lines: Vec<&str> = said.lines().map(str::trim).collect();
    let closed = lines.iter().filter(|line| line.contains(CLOSED)).count();
    let station = count.checked_sub(closed + 1)?;
    let has = |texts: &[&str]| {
        lines
            .iter()
            .any(|line| texts.iter().any(|t| line.contains(t)))
    };
    let fault = if let Some(line) = lines.iter().find(|line| line.contains("open failed")) {
        let reason = line
            .rsplit_once("open failed:")
            .map(|(_, reason)| reason.trim().trim_end_matches(": open failed").to_owned())
            .unwrap_or_default();
        Fault::Onward(reason)
    } else if has(&["Could not resolve hostname"]) {
        Fault::Unknown
    } else if has(&[
        "Permission denied",
        "Too many authentication failures",
        "Authentication failed",
    ]) {
        Fault::Refused
    } else if has(&[
        "Host key verification failed",
        "REMOTE HOST IDENTIFICATION HAS CHANGED",
    ]) {
        Fault::HostKey
    } else if has(&[
        "Connection refused",
        "Connection timed out",
        "No route to host",
        "Network is unreachable",
        "kex_exchange_identification",
        "Connection reset by",
    ]) {
        Fault::Unreachable
    } else {
        return None;
    };
    Some(Broken { station, fault })
}

impl Broken {
    /// For people. `stations` are those of the way, `beyond` what the last
    /// one leads to (the desktop of a gateway, or nothing for an SSH session,
    /// whose last station is the target itself).
    pub fn message(&self, stations: &[String], beyond: Option<&str>) -> String {
        let name = |at: usize| stations.get(at).cloned().unwrap_or_default();
        let station = gettext("station {number} of {count} ({name})")
            .replace("{number}", &(self.station + 1).to_string())
            .replace("{count}", &stations.len().to_string())
            .replace("{name}", &name(self.station));
        let next = if self.station + 1 < stations.len() {
            name(self.station + 1)
        } else {
            beyond.unwrap_or_default().to_owned()
        };
        let text = match &self.fault {
            Fault::Unreachable => {
                gettext("The way through SSH broke at {station}: it cannot be reached.")
            }
            Fault::Unknown => gettext(
                "The way through SSH broke at {station}: it is neither an SSH session nor a host that can be found.",
            ),
            Fault::Refused => {
                gettext("The way through SSH broke at {station}: it refused the login.")
            }
            Fault::HostKey => gettext(
                "The way through SSH broke at {station}: its host key is not the one that is known.",
            ),
            Fault::Onward(reason) if reason.is_empty() => {
                gettext("The way through SSH broke at {station}: it cannot reach {next}.")
            }
            Fault::Onward(reason) => gettext(
                "The way through SSH broke at {station}: it cannot reach {next} ({reason}).",
            )
            .replace("{reason}", reason),
        };
        text.replace("{station}", &station).replace("{next}", &next)
    }
}

/// For people, when ssh said too little: the way broke somewhere, and why
/// Lotse cannot tell where (`quiet` names a station that logs below INFO).
pub fn untold(stations: &[String], quiet: Option<&str>) -> String {
    match quiet {
        Some(name) => gettext(
            "The way through SSH ({way}) broke. Lotse cannot tell at which station, because {name} logs below INFO (LogLevel).",
        )
        .replace("{name}", name),
        None => gettext("The way through SSH ({way}) broke; ssh did not say where."),
    }
    .replace("{way}", &arrows(stations))
}

/// For people: where and why a way of several stations broke, from what ssh
/// said. `levels` are the LogLevels of the stations after the first, as
/// `ssh -G` says them, none where it did not answer: the stations are told
/// apart by lines that those write at INFO. None if ssh said nothing that
/// tells, so that the caller shows what it said.
pub fn explain(
    stations: &[String],
    said: &str,
    beyond: Option<&str>,
    levels: &[Option<String>],
) -> Option<String> {
    let broke = broken(said, stations.len())?;
    let later = stations.iter().skip(1);
    let quiet = later
        .zip(levels)
        .find(|(_, level)| !level.as_deref().is_some_and(countable));
    if levels.len() + 1 < stations.len() {
        return Some(untold(stations, None));
    }
    Some(match quiet {
        None => broke.message(stations, beyond),
        Some((name, Some(_))) => untold(stations, Some(name)),
        Some((_, None)) => untold(stations, None),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stations_are_split_joined_and_checked() {
        let stations = split("me@a.example:22, b ,u@[2001:db8::1]:2222");
        assert_eq!(stations, ["me@a.example:22", "b", "u@[2001:db8::1]:2222"]);
        assert_eq!(join(&stations), "me@a.example:22,b,u@[2001:db8::1]:2222");
        assert_eq!(first_wrong(&stations), None);
        assert!(split("none").is_empty() && split(" ").is_empty());
        for wrong in [
            "",
            "a b",
            "-oProxyCommand=x",
            "a;b",
            "u@",
            "a:0",
            "a:99999",
            "[::1",
            "[abc]",
            "[192.0.2.256]",
            "[1.2.3]",
        ] {
            assert!(!station_ok(wrong), "{wrong}");
        }
        assert_eq!(first_wrong(&split("a,,b")), Some(1));
        // Users of a domain, as ssh reads them.
        for right in [
            "me@corp.example@jump:22",
            "CORP\\me@jump",
            "a.b-c@d@[::1]:22",
        ] {
            assert!(station_ok(right), "{right}");
        }
        assert_eq!(
            target("me@corp.example@jump:22").user.as_deref(),
            Some("me@corp.example")
        );
        for wrong in [
            "@me@jump",
            "me\\@jump",
            "\\me@jump",
            "me$x@jump",
            "me x@jump",
            "a@b;c@jump",
        ] {
            assert!(!station_ok(wrong), "{wrong}");
        }
    }

    #[test]
    fn numeric_hosts_in_brackets_are_stations() {
        // ssh -G writes numeric jump hosts in brackets.
        let stations = split("j1,me@[127.0.0.1]:3401,[192.0.2.5]");
        assert_eq!(first_wrong(&stations), None);
        assert_eq!(target(&stations[1]).host, "127.0.0.1");
        assert_eq!(target(&stations[1]).port, Some(3401));
    }

    #[test]
    fn a_station_is_made_from_and_taken_into_its_parts() {
        assert_eq!(
            from_parts("j.example.org", "2222", "alice"),
            Ok(Some("alice@j.example.org:2222".into()))
        );
        assert_eq!(
            from_parts("2001:db8::1", "22", ""),
            Ok(Some("[2001:db8::1]:22".into()))
        );
        assert_eq!(from_parts("bastion", "", ""), Ok(Some("bastion".into())));
        assert_eq!(from_parts("", "", ""), Ok(None));
        assert_eq!(from_parts("", "22", ""), Err(NotStation));
        assert_eq!(from_parts("a b", "", ""), Err(NotStation));
        assert_eq!(
            parts("alice@[2001:db8::1]:22"),
            ("2001:db8::1".into(), "22".into(), "alice".into())
        );
        assert_eq!(
            parts("bastion"),
            ("bastion".into(), String::new(), String::new())
        );
    }

    #[test]
    fn the_last_station_is_reached_through_the_others() {
        let stations = split("j1,alice@j2:2222,t");
        let target = last_through(&stations).expect("target");
        assert_eq!(target.host, "t");
        assert_eq!(target.jump.as_deref(), Some("j1,alice@j2:2222"));
        let one = last_through(&split("bastion")).expect("target");
        assert_eq!((one.host.as_str(), one.jump), ("bastion", None));
        assert!(last_through(&[]).is_none());
        assert_eq!(arrows(&stations), "j1 → alice@j2:2222 → t");
    }

    // What ssh 10.0 said on the way j1, j2, t through three servers that
    // may each forward only to the next one (scripts/ui-test.sh).
    #[test]
    fn the_station_that_broke_is_found() {
        let stations = split("j1,j2,t");
        let onward = |closed: usize, reason: &str| {
            format!(
                "channel 0: open failed: {reason}: open failed\nstdio forwarding failed\n{}",
                format!("{CLOSED}\n").repeat(closed)
            )
        };
        // j2 down: j1 cannot reach it.
        let said = "channel 0: open failed: connect failed: Connection refused\nstdio forwarding failed\nConnection closed by UNKNOWN port 65535\nConnection closed by UNKNOWN port 65535\n";
        let broke = broken(said, 3).expect("broken");
        assert_eq!(
            broke,
            Broken {
                station: 0,
                fault: Fault::Onward("connect failed: Connection refused".into())
            }
        );
        assert_eq!(
            broke.message(&stations, None),
            "The way through SSH broke at station 1 of 3 (j1): it cannot reach j2 (connect failed: Connection refused)."
        );
        // j2 may not forward to j1 (j2, j1, t: the order swapped).
        let broke = broken(&onward(2, "administratively prohibited"), 3).expect("broken");
        assert_eq!(broke.station, 0);
        // The middle left out (j1, t): j1 may not forward to t.
        assert_eq!(
            broken(&onward(1, "administratively prohibited"), 2)
                .expect("broken")
                .station,
            0
        );
        // A login refused at j2, at j1, at the target.
        let refused = |closed: usize| {
            format!(
                "nobody@127.0.0.1: Permission denied (publickey).\n{}",
                format!("{CLOSED}\n").repeat(closed)
            )
        };
        assert_eq!(
            broken(&refused(1), 3),
            Some(Broken {
                station: 1,
                fault: Fault::Refused
            })
        );
        assert_eq!(
            broken(&refused(2), 3),
            Some(Broken {
                station: 0,
                fault: Fault::Refused
            })
        );
        assert_eq!(
            broken(&refused(0), 3),
            Some(Broken {
                station: 2,
                fault: Fault::Refused
            })
        );
        // The first station does not answer.
        let said = format!(
            "ssh: connect to host 127.0.0.1 port 3401: Connection refused\n{CLOSED}\n{CLOSED}\n"
        );
        assert_eq!(
            broken(&said, 3),
            Some(Broken {
                station: 0,
                fault: Fault::Unreachable
            })
        );
        let said = format!(
            "ssh: Could not resolve hostname nowhere: Name or service not known\n{CLOSED}\n"
        );
        let broke = broken(&said, 2).expect("broken");
        assert_eq!(broke.fault, Fault::Unknown);
        assert!(
            broke
                .message(&split("nowhere,t"), None)
                .contains("station 1 of 2 (nowhere)")
        );
        // More closed lines than stations, or nothing that tells: none.
        assert_eq!(broken(&format!("{CLOSED}\n{CLOSED}\n{CLOSED}\n"), 2), None);
        assert_eq!(broken("something else", 2), None);
    }

    #[test]
    fn the_notice_shows_the_stations_in_order() {
        let text = notice(&split("j1,alice@j2:2222,t"), "desk.example.org:3389");
        let lines: Vec<&str> = text.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(lines.len(), 7, "{text}");
        assert!(lines[2].contains("Station 1: j1 "), "{text}");
        assert!(lines[3].contains("Station 2: alice@j2:2222"), "{text}");
        assert!(lines[4].contains("Station 3: t "), "{text}");
        assert!(
            lines[5].contains("Then:      desk.example.org:3389"),
            "{text}"
        );
        assert!(lines.iter().all(|l| l.starts_with('#') && l.ends_with('#')));
        let odd = notice(&["a\u{1b}[2Jb".to_owned()], "x");
        assert!(
            !odd.chars()
                .any(|c| c.is_control() && c != '\r' && c != '\n')
        );
    }

    #[test]
    fn the_station_is_told_only_where_the_later_ones_count() {
        let stations = split("j1,j2,t");
        let said = format!("nobody@127.0.0.1: Permission denied (publickey).\n{CLOSED}\n");
        let info = |text: &str| Some(text.to_owned());
        let told = explain(
            &stations,
            &said,
            Some("desk:3389"),
            &[info("info"), info("verbose")],
        );
        assert_eq!(
            told.as_deref(),
            Some("The way through SSH broke at station 2 of 3 (j2): it refused the login.")
        );
        // A later station that logs less could hide a line.
        let told = explain(&stations, &said, None, &[info("info"), info("error")]).expect("told");
        assert!(told.contains("because t logs below INFO"), "{told}");
        let told = explain(&stations, &said, None, &[info("info"), None]).expect("told");
        assert!(told.contains("did not say where"), "{told}");
        let told = explain(&stations, &said, None, &[info("info")]).expect("told");
        assert!(told.contains("did not say where"), "{told}");
        assert_eq!(
            explain(&stations, "odd", None, &[info("info"), info("info")]),
            None
        );
        // The target refuses: the last station, the desktop is beyond it.
        let said = "nobody@127.0.0.1: Permission denied (publickey).\n";
        let told = explain(
            &stations,
            said,
            Some("desk:3389"),
            &[info("info"), info("info")],
        );
        assert!(told.expect("told").contains("station 3 of 3 (t)"));
        let onward = "channel 0: open failed: connect failed: Connection refused\n";
        let told = explain(
            &stations,
            onward,
            Some("desk:3389"),
            &[info("info"), info("info")],
        );
        assert!(
            told.expect("told")
                .contains("(t): it cannot reach desk:3389")
        );
    }

    #[test]
    fn only_some_log_levels_count() {
        for level in ["info", "INFO", "verbose", "debug", "debug3"] {
            assert!(countable(level), "{level}");
        }
        for level in ["quiet", "fatal", "error", ""] {
            assert!(!countable(level), "{level}");
        }
        assert!(untold(&split("a,b"), Some("b")).contains("b logs below INFO"));
    }
}

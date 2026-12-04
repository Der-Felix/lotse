//! Sessions of MobaXterm, from a `.mxtsessions` file or from `MobaXterm.ini`.
//! Only what is known for sure is read (docs/FORMATS.md, "Import from
//! MobaXterm"): sections `[Bookmarks]`, `[Bookmarks_1]` and so on, with the
//! folder in `SubRep=`; in them one session per line,
//! `Name= #symbol#fields#terminal#number#comment#-1`, the fields divided by
//! `%`. Type 0 is SSH, type 4 is RDP; all other types are left out. No
//! password, key or host key is ever read, whatever else the file holds.

use crate::gateway::Gateway;
use crate::i18n::gettext;
use crate::import::{Candidate, Folder, Parsed};
use crate::ssh::Target;
use crate::store::{Kind, NewSession};

/// Divides several jump hosts in one field.
const PIPE: &str = "__PIPE__";
/// More lines than this are not read.
const MAX_LINES: usize = 100_000;

/// The text of the file: UTF-8 if it says so with a byte order mark,
/// otherwise Windows-1252, which MobaXterm writes.
pub fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(b"\xef\xbb\xbf") {
        return String::from_utf8_lossy(rest).into_owned();
    }
    bytes.iter().map(|&b| windows_1252(b)).collect()
}

/// One byte of Windows-1252. The five bytes that it leaves free become the
/// control characters of the same number, which no field accepts.
fn windows_1252(byte: u8) -> char {
    const HIGH: [u16; 32] = [
        0x20ac, 0x81, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030, 0x0160,
        0x2039, 0x0152, 0x8d, 0x017d, 0x8f, 0x90, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013,
        0x2014, 0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0x9d, 0x017e, 0x0178,
    ];
    match byte {
        0x80..=0x9f => {
            char::from_u32(u32::from(HIGH[usize::from(byte - 0x80)])).unwrap_or('\u{fffd}')
        }
        _ => char::from(byte),
    }
}

/// Reads the sessions of the file. A line that cannot be read is left out
/// and named with its number; it never ends the reading.
pub fn parse(bytes: &[u8]) -> Parsed {
    let text = decode(bytes);
    let mut parsed = Parsed::default();
    // Inside a section of sessions, with its folder.
    let mut folder: Option<Vec<String>> = None;
    let mut in_bookmarks = false;
    for (index, raw) in text.split('\n').enumerate() {
        let number = index + 1;
        if index == MAX_LINES {
            let text = gettext("The file is read up to this line; the rest is left out.");
            parsed.skip(number, text);
            break;
        }
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.trim().is_empty() {
            continue;
        }
        if let Some(section) = line
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
        {
            in_bookmarks = is_bookmarks(section);
            folder = in_bookmarks.then(Vec::new);
            continue;
        }
        if !in_bookmarks {
            // Other sections of MobaXterm.ini: settings, passwords and the
            // like. Never read.
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            parsed.skip(number, gettext("The line cannot be read."));
            continue;
        };
        match key {
            "SubRep" => {
                let (path, renamed) = folder_path(value);
                if renamed {
                    let text = gettext("A folder name held \"/\", which became \"-\".");
                    parsed.note(number, text);
                }
                if !path.is_empty() && !parsed.folders.iter().any(|f| f.path == path) {
                    parsed.folders.push(Folder {
                        path: path.clone(),
                        icon: None,
                    });
                }
                folder = Some(path);
            }
            // The symbol of the folder: no Lotse symbol is known to match.
            "ImgNum" => {}
            name => match session(name, value, folder.as_deref().unwrap_or_default()) {
                Ok(mut candidate) => {
                    candidate.line = Some(number);
                    parsed.sessions.push(candidate);
                }
                Err(reason) => parsed.skip(number, reason),
            },
        }
    }
    parsed
}

/// `Bookmarks` and `Bookmarks_` with a number.
fn is_bookmarks(section: &str) -> bool {
    match section.strip_prefix("Bookmarks") {
        Some("") => true,
        Some(rest) => rest
            .strip_prefix('_')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())),
        None => false,
    }
}

/// The folders of `SubRep=`, divided by backslashes; whether a name held a
/// slash, which Lotse divides folders with.
fn folder_path(value: &str) -> (Vec<String>, bool) {
    let mut renamed = false;
    let path = value
        .split('\\')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| {
            renamed |= name.contains('/');
            name.replace('/', "-")
        })
        .collect();
    (path, renamed)
}

/// One session line, after the name.
fn session(name: &str, value: &str, folder: &[String]) -> Result<Candidate, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(gettext("The session has no name."));
    }
    let parts: Vec<&str> = value.trim_start().split('#').collect();
    // "", symbol, fields, terminal, number, comment ..., "-1"
    if parts.len() < 7 || !parts[0].is_empty() {
        return Err(gettext("The line is cut off or cannot be read."));
    }
    let fields: Vec<&str> = parts[2].split('%').collect();
    let comment = parts[5..parts.len() - 1].join("#").trim().to_owned();
    let field = |index: usize| fields.get(index).copied().unwrap_or_default();
    let mut candidate = Candidate::default();
    if field(1).contains(PIPE) {
        return Err(gettext("The host field holds several hosts."));
    }
    let mut session = NewSession {
        folder: folder.join("/"),
        host: field(1).trim().to_owned(),
        port: field(2).trim().to_owned(),
        user: field(3).to_owned(),
        ..NewSession::default()
    };
    session.extras.comment = comment;
    // A comment that Lotse cannot keep costs only the comment.
    if !session.extras.comment_ok() {
        session.extras.comment.clear();
        candidate.notes.push(gettext(
            "The comment was left out: it is too long or holds control characters.",
        ));
    }
    match field(0) {
        "0" if fields.len() > 10 => {
            session.kind = Kind::Ssh;
            session.ssh.command = field(7).to_owned();
            if !session.ssh.command.is_empty() {
                let text = gettext("Runs at the start: {command}");
                candidate
                    .notes
                    .push(text.replace("{command}", &session.ssh.command));
            }
            session.ssh.jump = jumps(field(8), field(9), field(10))?;
            let stations = session
                .ssh
                .jump
                .split(',')
                .filter(|s| !s.is_empty())
                .count();
            if stations > 0 {
                let text = gettext("Jump hosts: {count}");
                candidate
                    .notes
                    .push(text.replace("{count}", &stations.to_string()));
            }
        }
        "4" if fields.len() > 15 => {
            session.kind = Kind::Rdp;
            let host = field(13).trim();
            if [13, 14, 15].iter().any(|&i| field(i).contains(PIPE)) {
                // Lotse leads a desktop through one gateway host, or through
                // an SSH session with jump hosts, which the file does not name.
                return Err(gettext(
                    "Its SSH gateway has several stations. Lotse leads a desktop through one gateway host or through an SSH session with jump hosts: make such a session and name it as the gateway.",
                ));
            }
            if !host.is_empty() {
                let values = [
                    String::new(),
                    host.to_owned(),
                    field(14).trim().to_owned(),
                    field(15).to_owned(),
                ];
                let gateway = Gateway::from_values(&values[0], &values[1], &values[2], &values[3])
                    .map_err(|_| gettext("The SSH gateway of the session cannot be used."))?;
                if let Some(gateway) = gateway {
                    let text = gettext("Through the SSH gateway {gateway}");
                    candidate
                        .notes
                        .push(text.replace("{gateway}", &gateway.label()));
                }
                session.gateway = values;
            }
        }
        "0" | "4" => return Err(gettext("The line is cut off or cannot be read.")),
        other => {
            let text = gettext("Sessions of type {type} are not imported.");
            return Err(text.replace("{type}", &printable(other)));
        }
    }
    session.name = name.to_owned();
    if session.kind == Kind::Ssh && !NewSession::valid_alias(name) {
        session.name = alias_of(name);
        let text = gettext("Renamed from \"{name}\": SSH names are one word.");
        candidate.notes.push(text.replace("{name}", name));
    }
    if session.problem().is_some() {
        let text = gettext("The value of \"{field}\" cannot be used.");
        let field = crate::import::field_name(session.problem());
        return Err(text.replace("{field}", &field));
    }
    candidate.session = session;
    Ok(candidate)
}

/// The jump hosts as ProxyJump, in the same order: `[user@]host[:port]`,
/// divided by commas.
fn jumps(hosts: &str, ports: &str, users: &str) -> Result<String, String> {
    if hosts.trim().is_empty() {
        return Ok(String::new());
    }
    let ports: Vec<&str> = ports.split(PIPE).collect();
    let users: Vec<&str> = users.split(PIPE).collect();
    let mut stations = Vec::new();
    for (index, host) in hosts.split(PIPE).enumerate() {
        let host = host.trim();
        if host.is_empty() {
            return Err(gettext("A jump host has no name."));
        }
        let port = ports.get(index).map_or("", |p| p.trim());
        let user = users.get(index).map_or("", |u| u.trim());
        let mut station = String::new();
        if !user.is_empty() {
            station = format!("{user}@");
        }
        if host.contains(':') {
            station += &format!("[{host}]");
        } else {
            station += host;
        }
        if !port.is_empty() {
            station += &format!(":{port}");
        }
        // The same rules as for any target of ssh.
        Target::parse(&station).map_err(|_| gettext("A jump host cannot be used."))?;
        stations.push(station);
    }
    Ok(stations.join(","))
}

/// A name that ssh takes as one alias: umlauts written out, everything else
/// that it does not take as a dash.
fn alias_of(name: &str) -> String {
    let mut alias = String::new();
    for c in name.chars() {
        match c {
            'ä' => alias += "ae",
            'ö' => alias += "oe",
            'ü' => alias += "ue",
            'Ä' => alias += "Ae",
            'Ö' => alias += "Oe",
            'Ü' => alias += "Ue",
            'ß' => alias += "ss",
            c if c.is_ascii_alphanumeric() || "._-".contains(c) => alias.push(c),
            _ if alias.ends_with('-') => {}
            _ => alias.push('-'),
        }
    }
    let alias = alias
        .trim_matches(|c: char| !c.is_ascii_alphanumeric())
        .to_owned();
    if alias.is_empty() {
        "session".into()
    } else {
        alias
    }
}

/// A short value of the file, for a message.
fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(20).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = include_bytes!("../../tests/fixtures/mobaxterm/sample.mxtsessions");

    fn by_name<'a>(parsed: &'a Parsed, name: &str) -> &'a Candidate {
        let found = parsed.sessions.iter().find(|c| c.session.name == name);
        found.expect(name)
    }

    #[test]
    fn the_sample_is_read() {
        let parsed = parse(SAMPLE);
        assert!(parsed.skipped.is_empty(), "{:?}", parsed.skipped);
        let names: Vec<&str> = parsed
            .sessions
            .iter()
            .map(|c| c.session.name.as_str())
            .collect();
        assert_eq!(names, ["GiteaPublic", "RDS Host", "NextcloudDMZ"]);
        let folders: Vec<&Vec<String>> = parsed.folders.iter().map(|f| &f.path).collect();
        assert_eq!(folders, [&vec!["DMZ".to_owned()]]);

        let gitea = by_name(&parsed, "GiteaPublic");
        assert_eq!(gitea.line, Some(4));
        let s = &gitea.session;
        assert_eq!(s.kind, Kind::Ssh);
        assert_eq!(
            (s.host.as_str(), s.port.as_str(), s.user.as_str()),
            ("git.example.org", "22", "alice")
        );
        assert_eq!(s.folder, "");
        // Three stations, in the order of the file.
        assert_eq!(
            s.ssh.jump,
            "alice@jump.example.org:22,alice@jump-dmz.example.org:22,alice-wan@jump-wan.example.org:22"
        );
        assert_eq!(s.ssh.command, "");
        assert_eq!(s.extras.comment, "Gitea Server");
        assert_eq!(s.extras.icon, None);

        let rds = by_name(&parsed, "RDS Host");
        let s = &rds.session;
        assert_eq!(s.kind, Kind::Rdp);
        assert_eq!(
            (s.host.as_str(), s.port.as_str(), s.user.as_str()),
            ("rds.example.org", "3389", ".\\Administrator")
        );
        assert_eq!(
            s.gateway,
            ["", "jump.example.org", "22", "alice"].map(str::to_owned)
        );
        assert_eq!(
            s.gateway().expect("gateway").expect("some").label(),
            "alice@jump.example.org:22"
        );
        assert_eq!(s.extras.comment, "RDS Intern");

        let cloud = by_name(&parsed, "NextcloudDMZ");
        let s = &cloud.session;
        assert_eq!(cloud.line, Some(10));
        assert_eq!(s.folder, "DMZ");
        assert_eq!(s.user, "alice-dmz");
        assert_eq!(s.ssh.command, "apache2 -v");
        // Two stations.
        assert_eq!(
            s.ssh.jump,
            "alice@jump.example.org:22,alice-dmz@jump-dmz.example.org:22"
        );
        assert_eq!(s.extras.comment, "Cloud");
        assert!(
            parsed
                .sessions
                .iter()
                .all(|c| c.session.problem().is_none())
        );
    }

    /// A line of the sample with other values.
    fn ssh_line(name: &str, host: &str, comment: &str) -> String {
        format!(
            "{name}= #109#0%{host}%22%me%%-1%0%%%%%0%-1%0%%%-1%-1%0%0%%1080%%0%0%1%%0%%%%0%-1%-1%0%%%0%#MobaFont%10%0#0#{comment}#-1"
        )
    }

    #[test]
    fn line_ends_encodings_and_broken_lines() {
        // LF alone as well as CRLF.
        let text = format!(
            "[Bookmarks]\nSubRep=\n{}\n",
            ssh_line("one", "a.example.org", "x")
        );
        assert_eq!(parse(text.as_bytes()).sessions.len(), 1);
        // Windows-1252: umlauts in folder, name and comment.
        let mut bytes = b"[Bookmarks_3]\r\nSubRep=B\xfcro\\K\xfcche\r\n".to_vec();
        bytes.extend(
            ssh_line("Gr\u{fc}n", "b.example.org", "Gr\u{fc}\u{df}e \u{80}")
                .chars()
                .map(|c| match c {
                    '\u{fc}' => 0xfc,
                    '\u{df}' => 0xdf,
                    '\u{80}' => 0x80,
                    c => c as u8,
                }),
        );
        bytes.extend(b"\r\n");
        let parsed = parse(&bytes);
        assert!(parsed.skipped.is_empty(), "{:?}", parsed.skipped);
        let s = &parsed.sessions[0].session;
        assert_eq!(s.folder, "Büro/Küche");
        assert_eq!(s.name, "Gruen");
        assert_eq!(s.extras.comment, "Grüße €");
        assert!(parsed.sessions[0].notes.iter().any(|n| n.contains("Grün")));
        // A byte order mark means UTF-8.
        let utf8 = format!(
            "\u{feff}[Bookmarks]\r\nSubRep=Büro\r\n{}\r\n",
            ssh_line("x", "c.example.org", "ü")
        );
        let parsed = parse(utf8.as_bytes());
        assert_eq!(parsed.sessions[0].session.folder, "Büro");
        assert_eq!(parsed.sessions[0].session.extras.comment, "ü");
        // A cut-off line and an unknown type are named; the rest is read.
        let full = ssh_line("whole", "d.example.org", "");
        let cut = &full[..40];
        let telnet =
            "Switch= #98#1%10.0.0.2%23%%%2%%%0%0%0%%%-1%0%0%0%%1080%%0%0%1#MobaFont%10#0# #-1";
        let text =
            format!("[Bookmarks]\r\nSubRep=\r\n{cut}\r\n{telnet}\r\nno equals sign\r\n{full}\r\n");
        let parsed = parse(text.as_bytes());
        let names: Vec<&str> = parsed
            .sessions
            .iter()
            .map(|c| c.session.name.as_str())
            .collect();
        assert_eq!(names, ["whole"]);
        let lines: Vec<usize> = parsed.skipped.iter().map(|s| s.line).collect();
        assert_eq!(lines, [3, 4, 5]);
        assert!(
            parsed.skipped[0].text.contains("cut off"),
            "{:?}",
            parsed.skipped
        );
        assert!(
            parsed.skipped[1].text.contains("type 1"),
            "{:?}",
            parsed.skipped
        );
        assert_eq!(parsed.sessions[0].line, Some(6));
    }

    #[test]
    fn other_sections_and_secrets_are_never_read() {
        let text = format!(
            "[Misc]\r\nPassword=secret\r\n{}\r\n[Passwords]\r\nalice@git.example.org=_P@ss\r\n[Bookmarks]\r\nSubRep=\r\n{}\r\n[SSH_Hostkeys]\r\nk=v\r\n",
            ssh_line("outside", "e.example.org", ""),
            ssh_line("inside", "f.example.org", "")
        );
        let parsed = parse(text.as_bytes());
        let names: Vec<&str> = parsed
            .sessions
            .iter()
            .map(|c| c.session.name.as_str())
            .collect();
        assert_eq!(names, ["inside"]);
        assert!(parsed.skipped.is_empty());
        let all = format!("{:?}", parsed);
        assert!(!all.contains("secret") && !all.contains("_P@ss"));
    }

    #[test]
    fn what_lotse_cannot_take_is_said() {
        let rdp = |gateway: &str, ports: &str, comment: &str| {
            format!(
                "[Bookmarks]\r\nSubRep=\r\nDesk= #91#4%desk.example.org%3389%me%0%0%0%0%-1%0%0%-1%%{gateway}%{ports}%alice%0%0%%-1#MobaFont#0#{comment}#-1\r\n"
            )
        };
        // Several stations to the desktop: no host made of them.
        for (gateway, ports) in [
            ("j1.example.org__PIPE__j2.example.org", ""),
            ("j1.example.org", "22__PIPE__22"),
        ] {
            let parsed = parse(rdp(gateway, ports, "").as_bytes());
            assert!(parsed.sessions.is_empty(), "{gateway}");
            assert!(
                parsed.skipped[0].text.contains("several stations"),
                "{:?}",
                parsed.skipped
            );
        }
        let parsed = parse(rdp("j1.example.org", "22", "").as_bytes());
        assert_eq!(parsed.sessions[0].session.gateway[1], "j1.example.org");
        // A comment with a tab costs the comment only.
        let parsed = parse(rdp("", "", "a\tb").as_bytes());
        assert_eq!(parsed.sessions[0].session.extras.comment, "");
        assert!(parsed.sessions[0].notes[0].contains("comment was left out"));
        let parsed = parse(b"[Bookmarks]\nx= #1#0%a__PIPE__b%22%%%%%%%%%#t#0# #-1\n");
        assert!(
            parsed.skipped[0].text.contains("several hosts"),
            "{:?}",
            parsed.skipped
        );
    }

    #[test]
    fn jump_hosts_keep_their_order() {
        let chain = jumps(
            "a__PIPE__b__PIPE__c",
            "1__PIPE__2__PIPE__3",
            "x__PIPE____PIPE__z",
        );
        assert_eq!(chain.as_deref(), Ok("x@a:1,b:2,z@c:3"));
        assert_ne!(chain.as_deref(), Ok("z@c:3,b:2,x@a:1"));
        assert_eq!(jumps("", "22", "me").as_deref(), Ok(""));
        assert!(jumps("a__PIPE__", "", "").is_err());
        assert!(jumps("$(id)", "", "").is_err());
        assert_eq!(jumps("::1", "22", "").as_deref(), Ok("[::1]:22"));
    }

    #[test]
    fn names_become_aliases() {
        assert_eq!(alias_of("RDS Host"), "RDS-Host");
        assert_eq!(alias_of("Grün & Weiß"), "Gruen-Weiss");
        assert_eq!(alias_of("  "), "session");
        assert!(is_bookmarks("Bookmarks") && is_bookmarks("Bookmarks_12"));
        assert!(
            !is_bookmarks("Bookmarks_") && !is_bookmarks("Bookmarksx") && !is_bookmarks("Misc")
        );
    }
}

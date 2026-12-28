// SPDX-License-Identifier: GPL-3.0-or-later
//! Sessions of MobaXterm, from a `.mxtsessions` file, from `MobaXterm.ini`
//! or from a page of HTML with `mobaxterm:` links (decision 293), and the
//! export back into a `.mxtsessions` file.
//! Only what is known for sure is read (docs/FORMATS.md, "Import from
//! MobaXterm"): sections `[Bookmarks]`, `[Bookmarks_1]` and so on, with the
//! folder in `SubRep=`; in them one session per line,
//! `Name= #symbol#fields#terminal#number#comment#-1`, the fields divided by
//! `%`. Type 0 is SSH, type 4 is RDP; all other types are left out. No
//! password, key or host key is ever read, whatever else the file holds.

use crate::gateway::Gateway;
use crate::i18n::gettext;
use crate::import::{Candidate, Folder, Parsed};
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
    // "" or ";  logout", symbol, fields, terminal, number, comment ..., "-1"
    if parts.len() < 7 || !(parts[0].is_empty() || is_logout(parts[0])) {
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
    // The symbol is kept for an export back, where it is not the default.
    let default = if field(0) == "4" { RDP_ICON } else { SSH_ICON };
    session.extras.mobaxterm_icon = parts[1]
        .trim()
        .parse::<i64>()
        .ok()
        .and_then(crate::extras::mobaxterm_icon)
        .filter(|n| *n != default);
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
            // Jump hosts that cannot be used leave the session without
            // them, marked: the import can remove or replace them.
            match jumps(field(8), field(9), field(10)) {
                Ok(jump) => session.ssh.jump = jump,
                Err(_) => candidate.way_problem = Some(way_problem(field(8), field(10))),
            }
            let stations = crate::chain::split(&session.ssh.jump).len();
            if stations > 0 {
                let text = gettext("Jump hosts: {count}");
                candidate
                    .way_notes
                    .push(text.replace("{count}", &stations.to_string()));
            }
        }
        "4" if fields.len() > 15 => {
            session.kind = Kind::Rdp;
            let host = field(13).trim();
            if !host.is_empty() {
                let stations = jumps(host, field(14), field(15))
                    .ok()
                    .map(|stations| crate::chain::split(&stations));
                match stations.map(|s| (Gateway::new(s.clone()), s)) {
                    Some((Ok(gateway), stations)) => {
                        if let Some(gateway) = gateway {
                            let text = gettext("Through the SSH gateway {gateway}");
                            candidate
                                .way_notes
                                .push(text.replace("{gateway}", &gateway.label()));
                        }
                        session.gateway = stations;
                    }
                    _ => candidate.way_problem = Some(way_problem(host, field(15))),
                }
            }
        }
        "0" | "4" => return Err(gettext("The line is cut off or cannot be read.")),
        other => {
            let text = gettext("Sessions of type {type} are not imported.");
            return Err(text.replace("{type}", &printable(other)));
        }
    }
    session.set_name(name);
    if !session.title.is_empty() {
        candidate.notes.push(alias_note(&session.name));
    }
    // A command that ssh would not take costs only the command.
    if session.problem() == Some(crate::store::Field::Command) {
        let said =
            gettext("Runs at the start: {command}").replace("{command}", &session.ssh.command);
        candidate.notes.retain(|note| *note != said);
        session.ssh.command.clear();
        candidate.notes.push(gettext(
            "The command at the start was left out: ssh would not take it.",
        ));
    }
    if session.problem().is_some() {
        let text = gettext("The value of \"{field}\" cannot be used.");
        let field = crate::import::field_name(session.problem());
        return Err(text.replace("{field}", &field));
    }
    candidate.session = session;
    Ok(candidate)
}

/// Why the jump hosts or the gateway of a line cannot be used, with what
/// it holds, for the preview.
fn way_problem(hosts: &str, users: &str) -> String {
    let shown = |text: &str| -> String {
        let text = text.replace(PIPE, ", ");
        text.chars().filter(|c| !c.is_control()).take(120).collect()
    };
    gettext("Its jump hosts cannot be used: {hosts} (users: {users}). Remove or replace them to import it.")
        .replace("{hosts}", &shown(hosts))
        .replace("{users}", &shown(users))
}

/// `;  logout`, which MobaXterm writes before the symbol of some sessions.
/// It says nothing that Lotse keeps; any other text there is not known.
fn is_logout(text: &str) -> bool {
    text.strip_prefix(';')
        .is_some_and(|rest| rest.trim() == "logout")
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
        // The same rules as for any station of ssh.
        if !crate::chain::station_ok(&station) {
            return Err(gettext("A jump host cannot be used."));
        }
        stations.push(station);
    }
    Ok(stations.join(","))
}

/// A name that ssh takes as one alias: umlauts written out, everything else
/// that it does not take as a dash.
pub(crate) fn alias_of(name: &str) -> String {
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

/// The symbols of MobaXterm where none was kept, and of the folders.
pub const SSH_ICON: u16 = 109;
pub const RDP_ICON: u16 = 91;
const ROOT_FOLDER_ICON: &str = "42";
const FOLDER_ICON: &str = "41";

/// Lines of MobaXterm that an exported one is made from: everything that
/// Lotse does not set stays as it is here (decision 293). They are the SSH
/// and RDP sessions of tests/fixtures/mobaxterm/sample.mxtsessions.
const SSH_TEMPLATE: &str = " #115#0%git.example.org%22%alice%%-1%0%%jump.example.org__PIPE__jump-dmz.example.org__PIPE__jump-wan.example.org%22__PIPE__22__PIPE__22%alice__PIPE__alice__PIPE__alice-wan%0%-1%0%%__PIPE____PIPE__%-1%-1%0%0%%1080%%0%0%1%%0%%%%0%-1%-1%0%%%0%#MobaFont%10%0%0%-1%15%236,236,236%30,30,30%180,180,192%0%-1%0%%xterm%-1%0%_Std_Colors_0_%80%24%0%1%-1%<none>%%0%1%-1%0%#0#Gitea Server #-1";
const RDP_TEMPLATE: &str = " #91#4%rds.example.org%3389%.\\Administrator%0%0%0%0%-1%0%0%-1%%jump.example.org%22%alice%0%0%%-1%%-1%-1%0%-1%0%-1%0%0%0%0%#MobaFont%10%0%0%-1%15%236,236,236%30,30,30%180,180,192%0%-1%0%%xterm%-1%0%_Std_Colors_0_%80%24%0%1%-1%<none>%%0%1%-1%0%#0#RDS Intern #-1";

/// Reads a file of MobaXterm in any of its forms.
pub fn parse_any(bytes: &[u8]) -> Parsed {
    if is_html(bytes) {
        parse_html(bytes)
    } else {
        parse(bytes)
    }
}

/// Whether the file is a page of HTML rather than a list of sections.
pub fn is_html(bytes: &[u8]) -> bool {
    let text = decode(&bytes[..bytes.len().min(4096)]);
    text.trim_start().starts_with('<')
}

/// The sessions of a page of HTML. No script is run: the text of the calls
/// `d.add(number, parent, 'name', 'mobaxterm:...')` of the page that
/// MobaXterm exports is read, with the folders from the parent numbers;
/// without them, every link `href="mobaxterm:..."` is a session in no
/// folder.
pub fn parse_html(bytes: &[u8]) -> Parsed {
    // A page that is UTF-8 is read so (names of folders with umlauts);
    // otherwise as Windows-1252, as MobaXterm's files. The links are
    // Windows-1252 either way.
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.trim_start_matches('\u{feff}').to_owned(),
        Err(_) => decode(bytes),
    };
    let calls = tree_calls(&text);
    if calls.iter().any(Result::is_ok) {
        from_tree(calls)
    } else {
        from_links(&text)
    }
}

/// One call `d.add(...)`: its line, number, parent, name and link.
struct Call {
    line: usize,
    id: i64,
    parent: i64,
    name: String,
    link: String,
}

/// The number of the line at a place of the text, for places that only
/// grow: counted on from the last one.
struct Lines<'a> {
    text: &'a str,
    at: usize,
    line: usize,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            at: 0,
            line: 1,
        }
    }

    fn of(&mut self, at: usize) -> usize {
        self.line += self.text.as_bytes()[self.at..at]
            .iter()
            .filter(|b| **b == b'\n')
            .count();
        self.at = at;
        self.line
    }
}

fn tree_calls(text: &str) -> Vec<Result<Call, (usize, String)>> {
    let mut calls = Vec::new();
    let mut lines = Lines::new(text);
    // `d.add(` itself, not the end of a longer name such as `selected.add(`.
    let starts = text.match_indices("d.add(").filter(|(at, _)| {
        !text[..*at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '.'))
    });
    for (at, _) in starts.take(MAX_LINES) {
        let line = lines.of(at);
        let args = arguments(&text[at + "d.add(".len()..]);
        let call = match args.as_deref() {
            Some(
                [
                    Arg::Number(id),
                    Arg::Number(parent),
                    Arg::Text(name),
                    rest @ ..,
                ],
            ) => {
                let link = match rest.first() {
                    Some(Arg::Text(link)) => link.clone(),
                    _ => String::new(),
                };
                Ok(Call {
                    line,
                    id: *id,
                    parent: *parent,
                    name: name.clone(),
                    link,
                })
            }
            _ => Err((line, gettext("The line cannot be read."))),
        };
        calls.push(call);
    }
    calls
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Arg {
    Number(i64),
    Text(String),
}

/// The arguments of a call up to its closing bracket: numbers and texts in
/// quotes; `None` for anything else.
fn arguments(text: &str) -> Option<Vec<Arg>> {
    let mut args = Vec::new();
    let mut chars = text.chars().peekable();
    loop {
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        match chars.peek().copied()? {
            ')' if args.is_empty() => return Some(args),
            quote @ ('\'' | '"') => {
                chars.next();
                let mut value = String::new();
                loop {
                    match chars.next()? {
                        c if c == quote => break,
                        '\\' => value.push(escaped(&mut chars)?),
                        '\n' => return None,
                        c => value.push(c),
                    }
                }
                args.push(Arg::Text(value));
            }
            c if c == '-' || c.is_ascii_digit() => {
                let mut number = String::new();
                while chars
                    .peek()
                    .is_some_and(|c| *c == '-' || c.is_ascii_digit())
                {
                    number.extend(chars.next());
                }
                args.push(Arg::Number(number.parse().ok()?));
            }
            _ => return None,
        }
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        match chars.next()? {
            ',' => {}
            ')' => return Some(args),
            _ => return None,
        }
        if args.len() > 16 {
            return None;
        }
    }
}

/// The character after a backslash in a text of a script.
fn escaped(chars: &mut std::iter::Peekable<std::str::Chars>) -> Option<char> {
    let hex = |chars: &mut std::iter::Peekable<std::str::Chars>, n: usize| {
        let digits: String = (0..n).filter_map(|_| chars.next()).collect();
        (digits.len() == n)
            .then(|| u32::from_str_radix(&digits, 16).ok())
            .flatten()
            .and_then(char::from_u32)
    };
    match chars.next()? {
        'n' => Some('\n'),
        't' => Some('\t'),
        'r' => Some('\r'),
        'x' => hex(chars, 2),
        'u' => hex(chars, 4),
        c => Some(c),
    }
}

/// The text of a link `mobaxterm:...`: every `%XX` becomes its byte, which
/// is read as Windows-1252, as the file of MobaXterm.
pub fn decode_link(link: &str) -> Result<String, String> {
    let wrong = || gettext("The link cannot be read.");
    let rest = link
        .get(..10)
        .filter(|head| head.eq_ignore_ascii_case("mobaxterm:"))
        .map(|_| &link[10..])
        .ok_or_else(wrong)?;
    let mut bytes = Vec::new();
    let raw = rest.as_bytes();
    let mut at = 0;
    while at < raw.len() {
        if raw[at] == b'%' {
            let hex = rest.get(at + 1..at + 3).ok_or_else(wrong)?;
            bytes.push(u8::from_str_radix(hex, 16).map_err(|_| wrong())?);
            at += 3;
        } else {
            bytes.push(raw[at]);
            at += 1;
        }
    }
    Ok(bytes.iter().map(|&b| windows_1252(b)).collect())
}

/// A link of a page for this line: every byte but letters and digits as
/// `%XX`, as MobaXterm writes it.
pub fn link_of(line: &str) -> Result<String, String> {
    let bytes = encode(line)?;
    let mut link = String::from("mobaxterm:");
    for byte in bytes {
        if byte.is_ascii_alphanumeric() {
            link.push(char::from(byte));
        } else {
            link += &format!("%{byte:02X}");
        }
    }
    Ok(link)
}

/// A line `Name= #...` of a link, as a session in `folder`.
fn from_link(parsed: &mut Parsed, line: usize, link: &str, folder: &[String]) {
    let text = match decode_link(link) {
        Ok(text) => text,
        Err(reason) => return parsed.skip(line, reason),
    };
    let Some((name, value)) = text.split_once('=') else {
        return parsed.skip(line, gettext("The line cannot be read."));
    };
    match session(name, value, folder) {
        Ok(mut candidate) => {
            candidate.line = Some(line);
            parsed.sessions.push(candidate);
        }
        Err(reason) => parsed.skip(line, reason),
    }
}

fn from_tree(calls: Vec<Result<Call, (usize, String)>>) -> Parsed {
    let mut parsed = Parsed::default();
    let mut nodes: Vec<Call> = Vec::new();
    for call in calls {
        match call {
            Ok(call) => nodes.push(call),
            Err((line, reason)) => parsed.skip(line, reason),
        }
    }
    // The first node of each number.
    let mut by_id = std::collections::HashMap::new();
    for (index, node) in nodes.iter().enumerate() {
        by_id.entry(node.id).or_insert(index);
    }
    // The names of the folders above a node; the top node (parent -1) is
    // the page itself, no folder.
    let path_of = |parent: i64| -> Result<Vec<String>, String> {
        let mut path = Vec::new();
        let mut at = parent;
        for _ in 0..=crate::sessions::MAX_DEPTH + 1 {
            if at == -1 {
                path.reverse();
                return Ok(path);
            }
            let Some(node) = by_id.get(&at).map(|index| &nodes[*index]) else {
                return Err(gettext("Its folder is not on the page."));
            };
            // The top node is the page, whatever it holds.
            if node.parent != -1 {
                if !node.link.is_empty() {
                    return Err(gettext("Its folder is not on the page."));
                }
                path.push(node.name.trim().replace('/', "-"));
            }
            at = node.parent;
        }
        Err(gettext("Its folders are nested too deeply."))
    };
    for node in &nodes {
        // The top node is the title of the page; a link there is a session
        // in no folder.
        if node.parent == -1 {
            if !node.link.is_empty() {
                from_link(&mut parsed, node.line, &node.link, &[]);
            }
            continue;
        }
        let path = match path_of(node.parent) {
            Ok(path) => path,
            Err(reason) => {
                parsed.skip(node.line, reason);
                continue;
            }
        };
        if node.link.is_empty() {
            let name = node.name.trim();
            if name.contains('/') {
                let text = gettext("A folder name held \"/\", which became \"-\".");
                parsed.note(node.line, text);
            }
            let mut folder = path;
            folder.push(name.replace('/', "-"));
            if !name.is_empty() && !parsed.folders.iter().any(|f| f.path == folder) {
                parsed.folders.push(Folder {
                    path: folder,
                    icon: None,
                });
            }
        } else {
            from_link(&mut parsed, node.line, &node.link, &path);
        }
    }
    parsed
}

/// Every link `href="mobaxterm:..."` of a page, each a session in no folder.
fn from_links(text: &str) -> Parsed {
    let mut parsed = Parsed::default();
    let lower = text.to_ascii_lowercase();
    let mut lines = Lines::new(text);
    for (at, _) in lower.match_indices("href=").take(MAX_LINES) {
        let rest = &text[at + 5..];
        let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            continue;
        };
        let Some(end) = rest[1..].find(quote) else {
            continue;
        };
        let link = unescape_html(&rest[1..1 + end]);
        if link
            .get(..10)
            .is_some_and(|h| h.eq_ignore_ascii_case("mobaxterm:"))
        {
            from_link(&mut parsed, lines.of(at), &link, &[]);
        }
    }
    if parsed.sessions.is_empty() && parsed.skipped.is_empty() {
        parsed.skip(1, gettext("The page holds no session of MobaXterm."));
    }
    parsed
}

/// The characters of an attribute of HTML that are written as entities.
pub fn unescape_html(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out += &rest[..at];
        rest = &rest[at..];
        let entity = [
            ("&amp;", '&'),
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&quot;", '"'),
            ("&#39;", '\''),
            ("&#x27;", '\''),
            ("&apos;", '\''),
        ]
        .into_iter()
        .find(|(name, _)| rest.starts_with(name));
        match entity {
            Some((name, c)) => {
                out.push(c);
                rest = &rest[name.len()..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

/// The byte of Windows-1252 for a character, if it has one.
fn byte_of(c: char) -> Option<u8> {
    let code = u32::from(c);
    if code < 0x80 || (0xa0..=0xff).contains(&code) {
        return u8::try_from(code).ok();
    }
    (0x80u8..=0x9f).find(|b| windows_1252(*b) == c && !c.is_control())
}

/// The bytes of Windows-1252 for the text; an error names the first
/// character that it has none for.
pub fn encode(text: &str) -> Result<Vec<u8>, String> {
    text.chars()
        .map(byte_of)
        .collect::<Option<Vec<u8>>>()
        .ok_or_else(|| {
            let wrong = text.chars().find(|c| byte_of(*c).is_none()).unwrap_or('?');
            gettext("\"{character}\" cannot be written for MobaXterm (Windows-1252).")
                .replace("{character}", &wrong.to_string())
        })
}

/// What the export of MobaXterm wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exported {
    /// The file, in Windows-1252 with CRLF.
    pub bytes: Vec<u8>,
    /// Sessions that are not in the file, with the reason.
    pub left_out: Vec<(String, String)>,
    /// Sessions in the file without something they have here.
    pub changed: Vec<(String, String)>,
    /// Whether a session without comment was written: MobaXterm's own form
    /// of that is not known (`#0# #-1` is assumed).
    pub empty_comment: bool,
    /// Why no file can be written, if so; then `bytes` is empty.
    pub error: Option<String>,
}

/// A value that the line of MobaXterm cannot hold.
fn unfit(value: &str) -> bool {
    value.contains(['%', '#', '\r', '\n'])
        || value.contains(PIPE)
        || value.chars().any(char::is_control)
}

/// The note of an import on a name that is not one word.
pub(crate) fn alias_note(alias: &str) -> String {
    gettext("ssh knows it as {alias}: there a name is one word.").replace("{alias}", alias)
}

/// The line of a session for MobaXterm, `Name= #...`, from the template of
/// its kind; with what it holds here that the line cannot.
pub fn line_of(session: &NewSession) -> Result<(String, Vec<String>), String> {
    let (template, default) = match session.kind {
        Kind::Ssh => (SSH_TEMPLATE, SSH_ICON),
        Kind::Rdp => (RDP_TEMPLATE, RDP_ICON),
        _ => {
            return Err(gettext(
                "MobaXterm sessions are written for SSH and RDP only.",
            ));
        }
    };
    // Not a key of the section itself, nor a line that an INI reader
    // takes for a section or a comment.
    let fits = |name: &str| {
        let reserved = ["subrep", "imgnum"].contains(&name.to_ascii_lowercase().as_str());
        !name.is_empty()
            && !reserved
            && !name.contains('=')
            && !name.starts_with(['[', ';'])
            && !name.chars().any(char::is_control)
    };
    // The name as it is shown; where MobaXterm cannot take it, the alias.
    let mut name = session.shown_name().trim();
    if !session.title.is_empty() && (!fits(name) || encode(name).is_err()) {
        name = session.name.trim();
    }
    if !fits(name) {
        return Err(gettext("The name cannot be written for MobaXterm."));
    }
    let parts: Vec<&str> = template.split('#').collect();
    let mut fields: Vec<String> = parts[2].split('%').map(str::to_owned).collect();
    let mut notes = Vec::new();
    let port = |port: &str, default: &str| {
        if port.is_empty() {
            default.to_owned()
        } else {
            port.to_owned()
        }
    };
    let user = if session.kind == Kind::Rdp && !session.domain.is_empty() {
        format!("{}\\{}", session.domain, session.user)
    } else {
        session.user.clone()
    };
    let mut set = |index: usize, value: String| -> Result<(), String> {
        if unfit(&value) {
            return Err(gettext(
                "A value holds %, #, __PIPE__ or a line break, which MobaXterm cannot take.",
            ));
        }
        fields[index] = value;
        Ok(())
    };
    match session.kind {
        Kind::Ssh => {
            set(1, session.host.clone())?;
            set(2, port(&session.port, "22"))?;
            set(3, user)?;
            set(7, session.ssh.command.clone())?;
            let stations = crate::chain::split(&session.ssh.jump);
            let (mut hosts, mut ports, mut users) = (Vec::new(), Vec::new(), Vec::new());
            for station in &stations {
                let target = crate::chain::target(station);
                for value in [&target.host, target.user.as_deref().unwrap_or_default()] {
                    if unfit(value) {
                        return Err(gettext("A jump host cannot be written for MobaXterm."));
                    }
                }
                hosts.push(target.host);
                ports.push(target.port.unwrap_or(22).to_string());
                users.push(target.user.unwrap_or_default());
            }
            // An empty value for each station after the first.
            let each = PIPE.repeat(stations.len().saturating_sub(1));
            fields[8] = hosts.join(PIPE);
            fields[9] = ports.join(PIPE);
            fields[10] = users.join(PIPE);
            fields[15] = each;
            let ssh = &session.ssh;
            for (set, what) in [
                (!ssh.key_file.is_empty(), gettext("without its key file")),
                (
                    !ssh.proxy_command.is_empty(),
                    gettext("without its ProxyCommand"),
                ),
                (
                    !ssh.forwards.is_empty(),
                    gettext("without its port forwardings"),
                ),
                (
                    ssh.x11 || ssh.agent || ssh.compression || !ssh.keepalive.is_empty(),
                    gettext("without X11, agent, compression and keepalive as set here"),
                ),
            ] {
                if set {
                    notes.push(what);
                }
            }
        }
        Kind::Rdp => {
            set(1, session.host.clone())?;
            set(2, port(&session.port, "3389"))?;
            set(3, user)?;
            // Several stations as the SSH jump hosts, divided by __PIPE__;
            // field 18 holds a key file for each, empty here, as in the
            // line of GitHub issue 1.
            let (mut hosts, mut ports, mut users) = (Vec::new(), Vec::new(), Vec::new());
            for station in &session.gateway {
                let target = crate::chain::target(station);
                for value in [&target.host, target.user.as_deref().unwrap_or_default()] {
                    if unfit(value) {
                        return Err(gettext("A jump host cannot be written for MobaXterm."));
                    }
                }
                hosts.push(target.host);
                ports.push(target.port.unwrap_or(22).to_string());
                users.push(target.user.unwrap_or_default());
            }
            fields[13] = hosts.join(PIPE);
            fields[14] = ports.join(PIPE);
            fields[15] = users.join(PIPE);
            fields[18] = PIPE.repeat(session.gateway.len().saturating_sub(1));
        }
        _ => {
            return Err(gettext(
                "MobaXterm sessions are written for SSH and RDP only.",
            ));
        }
    }
    let extras = &session.extras;
    if !extras.terminal_font.is_empty()
        || extras.terminal_colors.is_some()
        || !extras.record_to.is_empty()
    {
        notes.push(gettext("without its terminal look and recording"));
    }
    let comment = extras.comment.trim();
    if comment.contains(['\r', '\n']) {
        return Err(gettext("The comment cannot be written for MobaXterm."));
    }
    let icon = extras.mobaxterm_icon.unwrap_or(default);
    let line = format!(
        "{name}= #{icon}#{}#{}#{}#{comment} #-1",
        fields.join("%"),
        parts[3],
        parts[4],
    );
    // Checked once: the file is written in Windows-1252.
    encode(&line)?;
    Ok((line, notes))
}

/// The file of MobaXterm for these sessions (SSH and RDP) and folders:
/// `[Bookmarks]` for those in no folder, `[Bookmarks_N]` for each folder.
/// Sessions that it cannot hold are left out and named.
pub fn export(sessions: &[NewSession], folders: &[Vec<String>]) -> Exported {
    let mut out = Exported::default();
    // The folders, with those above them, in order.
    let mut paths: Vec<Vec<String>> = Vec::new();
    let mut add = |path: &[String]| {
        for depth in 1..=path.len() {
            let wanted = path[..depth].to_vec();
            if !paths.contains(&wanted) {
                paths.push(wanted);
            }
        }
    };
    for path in folders {
        add(path);
    }
    for session in sessions {
        let path: Vec<String> = crate::sessions::split_path(&session.folder)
            .into_iter()
            .map(str::to_owned)
            .collect();
        add(&path);
    }
    let mut sections: Vec<(Vec<String>, Vec<String>)> = vec![(Vec::new(), Vec::new())];
    sections.extend(paths.into_iter().map(|p| (p, Vec::new())));
    for session in sessions {
        let name = session.shown_name().to_owned();
        match line_of(session) {
            Ok((line, notes)) => {
                let path: Vec<String> = crate::sessions::split_path(&session.folder)
                    .into_iter()
                    .map(str::to_owned)
                    .collect();
                if let Some(section) = sections.iter_mut().find(|(p, _)| *p == path) {
                    section.1.push(line);
                }
                out.empty_comment |= session.extras.comment.trim().is_empty();
                out.changed
                    .extend(notes.into_iter().map(|what| (name.clone(), what)));
            }
            Err(reason) => out.left_out.push((name, reason)),
        }
    }
    let mut text = Vec::new();
    for (index, (path, lines)) in sections.iter().enumerate() {
        let mut names = Vec::new();
        for folder in path {
            if folder.contains('\\') {
                let text = gettext("Folder \"{folder}\": \"\\\" became \"-\".")
                    .replace("{folder}", folder);
                if !out.changed.iter().any(|(_, t)| *t == text) {
                    out.changed.push((folder.clone(), text));
                }
            }
            let mut folder = folder.replace('\\', "-");
            if encode(&folder).is_err() {
                let text = gettext(
                    "Folder \"{folder}\": characters that Windows-1252 cannot write became \"-\".",
                )
                .replace("{folder}", &folder);
                if !out.changed.iter().any(|(_, t)| *t == text) {
                    out.changed.push((folder.clone(), text));
                }
                folder = folder
                    .chars()
                    .map(|c| if byte_of(c).is_some() { c } else { '-' })
                    .collect();
            }
            names.push(folder);
        }
        let header = if index == 0 {
            "[Bookmarks]".to_owned()
        } else {
            format!("[Bookmarks_{index}]")
        };
        let icon = if index == 0 {
            ROOT_FOLDER_ICON
        } else {
            FOLDER_ICON
        };
        let mut section = vec![
            header,
            format!("SubRep={}", names.join("\\")),
            format!("ImgNum={icon}"),
        ];
        section.extend(lines.iter().cloned());
        text.push(section.join("\r\n") + "\r\n");
    }
    let joined = text.join("\r\n");
    match encode(&joined) {
        Ok(bytes) => out.bytes = bytes,
        // Not expected: names and lines are checked or mended above.
        Err(reason) => out.error = Some(reason),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::Way;

    const SAMPLE: &[u8] = include_bytes!("../../tests/fixtures/mobaxterm/sample.mxtsessions");
    const PAGE: &[u8] = include_bytes!("../../tests/fixtures/mobaxterm/sample.html");

    /// The sessions without the lines they came from.
    fn sessions(parsed: &Parsed) -> Vec<(NewSession, Vec<String>)> {
        parsed
            .sessions
            .iter()
            .map(|c| (c.session.clone(), c.notes.clone()))
            .collect()
    }

    #[test]
    fn the_page_of_mobaxterm_gives_the_sessions_of_its_file() {
        let page = parse_any(PAGE);
        let file = parse_any(SAMPLE);
        assert!(page.skipped.is_empty(), "{:?}", page.skipped);
        assert_eq!(page.sessions.len(), 3);
        let mut a = sessions(&page);
        let mut b = sessions(&file);
        a.sort_by(|x, y| x.0.name.cmp(&y.0.name));
        b.sort_by(|x, y| x.0.name.cmp(&y.0.name));
        assert_eq!(a, b);
        assert_eq!(page.folders, file.folders);
        // The symbol that is not the default is kept.
        let gitea = by_name(&page, "GiteaPublic");
        assert_eq!(gitea.session.extras.mobaxterm_icon, Some(115));
        assert_eq!(
            by_name(&page, "NextcloudDMZ").session.extras.mobaxterm_icon,
            None
        );
    }

    #[test]
    fn the_exported_file_is_the_one_imported() {
        let parsed = parse(SAMPLE);
        let list: Vec<NewSession> = parsed.sessions.iter().map(|c| c.session.clone()).collect();
        let folders: Vec<Vec<String>> = parsed.folders.iter().map(|f| f.path.clone()).collect();
        let exported = export(&list, &folders);
        assert!(exported.left_out.is_empty(), "{:?}", exported.left_out);
        assert!(exported.changed.is_empty(), "{:?}", exported.changed);
        assert!(!exported.empty_comment);
        // Byte for byte, the three lines and everything around them.
        assert_eq!(
            String::from_utf8_lossy(&exported.bytes),
            String::from_utf8_lossy(SAMPLE)
        );
        assert_eq!(exported.bytes, SAMPLE);
        // Read again: the same sessions.
        assert_eq!(sessions(&parse(&exported.bytes)), sessions(&parsed));
    }

    #[test]
    fn the_links_are_those_of_the_page_of_mobaxterm() {
        let page = String::from_utf8(PAGE.to_vec()).expect("ascii");
        let parsed = parse(SAMPLE);
        for candidate in &parsed.sessions {
            let (line, _) = line_of(&candidate.session).expect("line");
            let link = link_of(&line).expect("link");
            assert!(page.contains(&format!("'{link}'")), "{link}");
            assert_eq!(decode_link(&link).expect("decode"), line);
        }
    }

    #[test]
    fn a_page_of_plain_links_is_read_with_escapes() {
        let parsed = parse(SAMPLE);
        let (line, _) = line_of(&by_name(&parsed, "GiteaPublic").session).expect("line");
        let link = link_of(&line).expect("link");
        let page = format!(
            "<!DOCTYPE html>\n<ul><li><a href=\"{link}\">Gitea</a></li>\n<li><a href='https://example.org/?a=1&amp;b=2'>x</a></li></ul>\n"
        );
        let read = parse_any(page.as_bytes());
        assert_eq!(read.sessions.len(), 1, "{:?}", read.skipped);
        assert_eq!(read.sessions[0].session.name, "GiteaPublic");
        assert_eq!(read.sessions[0].session.folder, "");
        assert!(
            parse_any(b"<html><body>nothing</body></html>")
                .sessions
                .is_empty()
        );
        // Names of the tree in quotes with escapes, and a broken call.
        let tree = format!(
            "<html><script>d.add(0,-1,'Top');\nd.add(1,0,'It\\'s \\u00c4','');\nd.add(2,1,'x','{link}');\nd.add(3,9,'y','{link}');\nd.add(4,0,'broken\n</script></html>"
        );
        let read = parse_any(tree.as_bytes());
        assert_eq!(read.folders.len(), 1);
        assert_eq!(read.folders[0].path, ["It's \u{c4}"]);
        assert_eq!(read.sessions.len(), 1);
        assert_eq!(read.sessions[0].session.folder, "It's \u{c4}");
        assert_eq!(read.skipped.len(), 2, "{:?}", read.skipped);
        // A script with `selected.add(` beside plain links: the links count.
        let mixed =
            format!("<html><script>selected.add(x);</script><a href=\"{link}\">x</a></html>");
        let read = parse_any(mixed.as_bytes());
        assert_eq!(read.sessions.len(), 1, "{:?}", read.skipped);
        // A page in UTF-8 keeps its umlauts; a link on the top node is a
        // session in no folder.
        let utf8 = format!(
            "<html><script>d.add(0,-1,'Top','{link}');\nd.add(1,0,'Büro');\nd.add(2,1,'x','{link}');</script></html>"
        );
        let read = parse_any(utf8.as_bytes());
        assert_eq!(read.folders[0].path, ["Büro"]);
        let folders: Vec<&str> = read
            .sessions
            .iter()
            .map(|c| c.session.folder.as_str())
            .collect();
        assert_eq!(folders, ["", "Büro"]);
        // A line number counts the lines before it.
        let lines: Vec<Option<usize>> = read.sessions.iter().map(|c| c.line).collect();
        assert_eq!(lines, [Some(1), Some(3)]);
    }

    #[test]
    fn what_mobaxterm_cannot_hold_is_named() {
        let parsed = parse(SAMPLE);
        let gitea = by_name(&parsed, "GiteaPublic").session.clone();
        let rds = by_name(&parsed, "RDS Host").session.clone();
        let mut sessions = Vec::new();
        let mut telnet = gitea.clone();
        telnet.kind = Kind::Telnet;
        telnet.name = "switch".into();
        sessions.push(telnet);
        let mut two = rds.clone();
        two.name = "Two".into();
        two.gateway = vec!["a.example.org".into(), "b.example.org".into()];
        sessions.push(two);
        let mut percent = gitea.clone();
        percent.name = "percent".into();
        percent.ssh.command = "echo 100%".into();
        sessions.push(percent);
        let mut emoji = gitea.clone();
        emoji.name = "smile\u{1f600}".into();
        sessions.push(emoji);
        let mut equals = gitea.clone();
        equals.name = "a=b".into();
        sessions.push(equals);
        for reserved in ["SubRep", "imgnum", ";x"] {
            let mut session = gitea.clone();
            session.name = reserved.into();
            sessions.push(session);
        }
        let mut key = gitea.clone();
        key.name = "keyed".into();
        key.ssh.key_file = "~/.ssh/id_x".into();
        key.extras.comment = String::new();
        sessions.push(key);
        let exported = export(&sessions, &[]);
        let names: Vec<&str> = exported.left_out.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            [
                "switch",
                "percent",
                "smile\u{1f600}",
                "a=b",
                "SubRep",
                "imgnum",
                ";x"
            ]
        );
        assert_eq!(exported.changed.len(), 1, "{:?}", exported.changed);
        assert_eq!(exported.changed[0].0, "keyed");
        assert!(exported.empty_comment);
        let text = String::from_utf8_lossy(&exported.bytes);
        // A gateway of two stations, as in the line of GitHub issue 1, and
        // read back the same.
        assert!(
            text.contains(
                "%a.example.org__PIPE__b.example.org%22__PIPE__22%__PIPE__%0%0%__PIPE__%-1%"
            ),
            "{text}"
        );
        let back = parse(&exported.bytes);
        let two = back.sessions.iter().find(|c| c.session.name == "Two");
        assert_eq!(
            two.expect("Two").session.gateway,
            ["a.example.org:22", "b.example.org:22"]
        );
        assert!(text.contains("keyed= #115#"), "{text}");
        assert!(text.contains("#0# #-1\r\n"), "{text}");
        assert!(!text.contains("id_x"));
        // Without jump hosts and with a port of its own.
        let mut plain = gitea.clone();
        plain.ssh.jump = String::new();
        plain.port = "2222".into();
        let (line, _) = line_of(&plain).expect("line");
        let fields: Vec<&str> = line.split('#').nth(2).expect("fields").split('%').collect();
        assert_eq!(&fields[1..4], ["git.example.org", "2222", "alice"]);
        assert_eq!(&fields[8..11], ["", "", ""]);
        assert_eq!(fields[15], "");
        // A folder that Windows-1252 cannot write is named once and mended.
        let mut deep = vec![gitea.clone(), gitea.clone()];
        deep[0].folder = "X\u{1f600}/a".into();
        deep[1].folder = "X\u{1f600}/b".into();
        let exported = export(&deep, &[]);
        assert_eq!(exported.changed.len(), 1, "{:?}", exported.changed);
        assert_eq!(exported.error, None);
        let text = String::from_utf8_lossy(&exported.bytes);
        assert!(text.contains("SubRep=X-\\a\r\n"), "{text}");
    }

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
        assert_eq!(s.gateway, ["alice@jump.example.org:22"]);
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
        assert_eq!((s.name.as_str(), s.title.as_str()), ("Gruen", "Grün"));
        assert_eq!(s.extras.comment, "Grüße €");
        assert!(parsed.sessions[0].notes.iter().any(|n| n.contains("Gruen")));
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
        // Several stations to the desktop, in their order.
        let parsed =
            parse(rdp("j1.example.org__PIPE__j2.example.org", "22__PIPE__2222", "").as_bytes());
        assert_eq!(
            parsed.sessions[0].session.gateway,
            ["alice@j1.example.org:22", "j2.example.org:2222"]
        );
        let parsed = parse(rdp("j1.example.org", "22", "").as_bytes());
        assert_eq!(
            parsed.sessions[0].session.gateway,
            ["alice@j1.example.org:22"]
        );
        // A station without a name, or one that could reach a shell: the
        // session comes without a gateway, marked, and only with another
        // way.
        for gateway in ["j1.example.org__PIPE__", "$(id)"] {
            let parsed = parse(rdp(gateway, "", "").as_bytes());
            assert!(parsed.skipped.is_empty(), "{:?}", parsed.skipped);
            let candidate = &parsed.sessions[0];
            assert!(candidate.session.gateway.is_empty(), "{gateway}");
            let problem = candidate.way_problem.as_deref().expect("problem");
            assert!(problem.contains("cannot be used"), "{problem}");
            assert!(!candidate.usable_with(&Way::AsInFile));
            assert!(candidate.usable_with(&Way::Remove));
            let other = candidate.with_way(&Way::Replace(vec!["me@corp@j9:22".into()]));
            assert_eq!(other.session.gateway, ["me@corp@j9:22"]);
            assert_eq!(other.session.problem(), None);
        }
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

    /// The two lines of GitHub issue 1, with made-up names: one with
    /// `;  logout` and two gateway stations, one without a gateway.
    #[test]
    fn a_line_with_logout_before_the_symbol_is_read() {
        let terminal = "#MobaFont%10%0%0%0%15#0# #-1";
        let text = format!(
            "[Bookmarks]\r\nSubRep=\r\n\
             desk=;  logout#91#4%desk.example.org%3389%me@example.org%0%0%0%0%-1%0%0%-1%%j1.example.org__PIPE__j2.example.org%22__PIPE__22%alice__PIPE__bob%0%0%__PIPE__%-1{terminal}\r\n\
             lab.example.org (me@example.org)=#91#4%lab.example.org%3389%me@example.org%0%0%0%0%-1%0%0%-1%%%22%%0%0%%-1{terminal}\r\n"
        );
        let parsed = parse(text.as_bytes());
        assert!(parsed.skipped.is_empty(), "{:?}", parsed.skipped);
        assert_eq!(parsed.sessions[0].session.name, "desk");
        assert_eq!(parsed.sessions[0].session.host, "desk.example.org");
        assert_eq!(
            parsed.sessions[0].session.gateway,
            ["alice@j1.example.org:22", "bob@j2.example.org:22"]
        );
        assert_eq!(parsed.sessions[1].session.host, "lab.example.org");
        assert!(parsed.sessions[1].session.gateway.is_empty());
        // Other text there is still not read.
        for before in [";  reboot", "logout", ";"] {
            let line = format!("[Bookmarks]\nx={before}#91#4%a%1%u{terminal}\n");
            let parsed = parse(line.as_bytes());
            assert!(parsed.sessions.is_empty(), "{before}");
        }
    }

    /// Users of a domain on jump hosts, gateways and SSH sessions, and a
    /// command that ssh would not take (GitHub issue 1).
    #[test]
    fn users_of_a_domain_are_imported() {
        let ssh = |name: &str, user: &str, command: &str, users: &str| {
            format!(
                "{name}= #109#0%srv.example.org%22%{user}%%-1%-1%{command}%jump.example.org%22%{users}%0%-1%0%%%-1#MobaFont#0# #-1"
            )
        };
        let rdp = |users: &str| {
            format!(
                "desk=;  logout#91#4%desk.example.org%3389%me@corp.example%0%0%0%0%-1%0%0%-1%%j1.example.org__PIPE__j2.example.org%22__PIPE__22%{users}%0%0%__PIPE__%-1#MobaFont#0# #-1"
            )
        };
        let text = [
            "[Bookmarks]".to_owned(),
            "SubRep=".to_owned(),
            ssh("upn", "me@corp.example", "", "jumper@corp.example"),
            ssh("domain", "CORP\\me", "", "CORP\\jumper"),
            ssh("quote", "me", "echo \"a", ""),
            rdp("jumper@corp.example__PIPE__CORP\\jumper"),
        ]
        .join("\r\n");
        let parsed = parse(text.as_bytes());
        assert!(parsed.skipped.is_empty(), "{:?}", parsed.skipped);
        let s = &by_name(&parsed, "upn").session;
        assert_eq!(s.user, "me@corp.example");
        assert_eq!(s.ssh.jump, "jumper@corp.example@jump.example.org:22");
        let s = &by_name(&parsed, "domain").session;
        assert_eq!(s.user, "CORP\\me");
        assert_eq!(s.ssh.jump, "CORP\\jumper@jump.example.org:22");
        let quote = by_name(&parsed, "quote");
        assert_eq!(quote.session.ssh.command, "");
        // The command only as left out; its jump host apart.
        assert_eq!(quote.notes.len(), 1, "{:?}", quote.notes);
        assert!(quote.notes[0].contains("left out"), "{:?}", quote.notes);
        assert_eq!(quote.way_notes, ["Jump hosts: 1"]);
        assert!(!quote.notes.iter().any(|n| n.contains("echo")));
        assert_eq!(
            by_name(&parsed, "desk").session.gateway,
            [
                "jumper@corp.example@j1.example.org:22",
                "CORP\\jumper@j2.example.org:22"
            ]
        );
        // Still no user that could reach a shell: no jump host then, and
        // the session only with another way.
        let text = format!("[Bookmarks]\r\n{}", ssh("x", "me", "", "a$(id)"));
        let shell = parse(text.as_bytes());
        let x = &shell.sessions[0];
        assert_eq!(
            (x.session.ssh.jump.as_str(), x.way_problem.is_some()),
            ("", true)
        );
        // The way of the import, for every session alike.
        let upn = by_name(&parsed, "upn").clone();
        let kept = upn.with_way(&Way::AsInFile);
        assert_eq!(kept.session.ssh.jump, upn.session.ssh.jump);
        assert!(kept.notes.contains(&"Jump hosts: 1".to_owned()));
        let none = upn.with_way(&Way::Remove);
        assert_eq!(none.session.ssh.jump, "");
        assert!(none.notes.iter().any(|n| n.contains("Without jump hosts")));
        let two = vec!["a@corp@j1".to_owned(), "j2:2222".to_owned()];
        let other = upn.with_way(&Way::Replace(two));
        assert_eq!(other.session.ssh.jump, "a@corp@j1,j2:2222");
        assert_eq!(other.session.problem(), None);
        assert!(!other.notes.contains(&"Jump hosts: 1".to_owned()));
        let mut proxied = upn.clone();
        proxied.session.ssh.jump.clear();
        proxied.session.ssh.proxy_command = "nc %h %p".into();
        let proxied = proxied.with_way(&Way::Replace(vec!["j1".into()]));
        assert_eq!(proxied.session.ssh.jump, "");
        assert_eq!(proxied.session.ssh.proxy_command, "nc %h %p");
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
    fn names_of_several_words_are_exported() {
        let mut session = NewSession {
            kind: Kind::Ssh,
            host: "h".into(),
            ..NewSession::default()
        };
        for (typed, written) in [
            ("Web Server 1", "Web Server 1= #"),
            ("Büro 1", "Büro 1= #"),
            // What MobaXterm cannot take: the alias.
            ("a = b", "a-b= #"),
            ("[x] 1", "x-1= #"),
            ("\u{6771}\u{4eac} 1", "1= #"),
        ] {
            session.set_name(typed);
            let (line, _) = line_of(&session).expect("line");
            assert!(line.starts_with(written), "{line}");
        }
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

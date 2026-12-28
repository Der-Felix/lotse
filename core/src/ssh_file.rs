// SPDX-License-Identifier: GPL-3.0-or-later
//! The text of a session file in ~/.ssh/lotse_config.d: reading what the dialog
//! shows and changing exactly that, so that everything else the user wrote into
//! the file stays as it is.

use crate::extras::{Extras, Icon};
use crate::i18n::gettext;
use crate::settings::TerminalColors;
use crate::store::{NewSession, SshOptions};
use crate::tunnels::{Kind, Tunnel};

const TITLE: &str = "# lotse-name:";
const FOLDER: &str = "# lotse-folder:";
const FAVORITE: &str = "# lotse-favorite: yes";
const ICON: &str = "# lotse-icon:";
const FOLLOW: &str = "# lotse-follow-folder: yes";
const LOAD: &str = "# lotse-server-load:";
const FONT: &str = "# lotse-terminal-font:";
const COLORS: &str = "# lotse-terminal-colors:";
const RECORD: &str = "# lotse-record-to:";
const COMMENT: &str = "# lotse-comment:";
const MOBAXTERM_ICON: &str = "# lotse-mobaxterm-icon:";

/// Whether a line is one of Lotse's comments above the block.
fn is_mark(line: &str) -> bool {
    line.starts_with(TITLE)
        || line.starts_with(FOLDER)
        || line.trim_end() == FAVORITE
        || line.trim_end() == FOLLOW
        || [ICON, LOAD, FONT, COLORS, RECORD, COMMENT, MOBAXTERM_ICON]
            .iter()
            .any(|prefix| line.starts_with(prefix))
}
pub const HEADER: &str = "# Managed by Lotse.";

/// Keyword in lower case and the rest of a line, unless it is empty or a
/// comment.
fn keyword(line: &str) -> Option<(String, &str)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let end = line
        .find(|c: char| c.is_whitespace() || c == '=')
        .unwrap_or(line.len());
    let rest = line[end..].trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest).trim_start();
    Some((line[..end].to_ascii_lowercase(), rest))
}

fn unquote(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(value)
}

/// The first argument of a line: what is in quotes, or the first word. What
/// follows it, such as a comment, is not part of the value.
fn argument(rest: &str) -> &str {
    match rest.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next().unwrap_or(quoted),
        None => rest.split_whitespace().next().unwrap_or_default(),
    }
}

/// A forwarding in the notation that is written here; others are not Lotse's.
fn forward(key: &str, rest: &str) -> Option<Tunnel> {
    let kind = match key {
        "localforward" => Kind::Local,
        "remoteforward" => Kind::Remote,
        "dynamicforward" => Kind::Dynamic,
        _ => return None,
    };
    let mut words = rest.split_whitespace();
    let listen = words.next()?.strip_prefix("localhost:")?;
    let target = words.next().unwrap_or_default();
    if words.next().is_some() || (kind == Kind::Dynamic) != target.is_empty() {
        return None;
    }
    Tunnel::parse(kind, listen, target).ok()
}

fn forward_line(tunnel: &Tunnel) -> String {
    let key = match tunnel.kind {
        Kind::Local => "LocalForward",
        Kind::Remote => "RemoteForward",
        Kind::Dynamic => "DynamicForward",
    };
    let target = tunnel.target_text();
    format!("{key} localhost:{} {target}", tunnel.listen)
        .trim_end()
        .to_owned()
}

/// The name of the session where it is not one word (GitHub issue 59), else
/// empty: a comment above the first block. One that cannot be shown counts
/// as none.
pub fn title(text: &str) -> String {
    let starts =
        |line: &&str| matches!(keyword(line), Some((key, _)) if key == "host" || key == "match");
    let mut lines = text.lines().take_while(|line| !starts(line));
    let title = lines.find_map(|line| line.strip_prefix(TITLE));
    let title = title.unwrap_or_default().trim();
    let ok = title.len() <= crate::store::MAX_FIELD && !title.contains(char::is_control);
    if ok { title.to_owned() } else { String::new() }
}

/// Folder and favorite mark of a file: the comments above its first block.
pub fn placement(text: &str) -> (String, bool) {
    let starts =
        |line: &&str| matches!(keyword(line), Some((key, _)) if key == "host" || key == "match");
    let (mut folder, mut favorite) = (String::new(), false);
    for line in text.lines().take_while(|line| !starts(line)) {
        if let Some(name) = line.strip_prefix(FOLDER) {
            folder = name.trim().to_owned();
        } else if line.trim_end() == FAVORITE {
            favorite = true;
        }
    }
    (folder, favorite)
}

/// The text with following of the terminal folder turned on or off: only
/// the line `# lotse-follow-folder: yes` above the first block is added or
/// taken away; everything else stays as it is.
pub fn with_follow(text: &str, alias: &str, on: bool) -> Result<String, String> {
    let crlf = text.contains("\r\n");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let (host, _) = block(&lines, alias)?;
    let starts =
        |line: &String| matches!(keyword(line), Some((key, _)) if key == "host" || key == "match");
    let first = lines.iter().position(starts).unwrap_or(host);
    let found = lines[..first]
        .iter()
        .position(|line| line.trim_end() == FOLLOW);
    match (on, found) {
        (true, None) => {
            // With the other marks, or right above the block.
            let at = lines[..first]
                .iter()
                .rposition(|line| is_mark(line))
                .map_or(first, |at| at + 1);
            lines.insert(at, FOLLOW.to_owned());
        }
        (false, Some(at)) => {
            lines.remove(at);
        }
        _ => return Ok(text.to_owned()),
    }
    let end = if crlf { "\r\n" } else { "\n" };
    let mut new = lines.join(end);
    if text.ends_with('\n') || text.is_empty() {
        new.push_str(end);
    }
    Ok(new)
}

/// Symbol, look, recording and following of a file: the comments above its
/// first block. What is not understood counts as not set.
pub fn extras(text: &str) -> Extras {
    let starts =
        |line: &&str| matches!(keyword(line), Some((key, _)) if key == "host" || key == "match");
    let mut extras = Extras::default();
    for line in text.lines().take_while(|line| !starts(line)) {
        let value = |prefix: &str| line.strip_prefix(prefix).map(str::trim);
        if let Some(name) = value(ICON) {
            extras.icon = Icon::from_name(name);
        } else if line.trim_end() == FOLLOW {
            extras.follow_folder = true;
        } else if let Some(load) = value(LOAD) {
            extras.server_load = match load {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            };
        } else if let Some(font) = value(FONT) {
            extras.terminal_font = font.to_owned();
        } else if let Some(colors) = value(COLORS) {
            extras.terminal_colors = TerminalColors::from_name(colors);
        } else if let Some(folder) = value(RECORD) {
            extras.record_to = folder.to_owned();
        } else if let Some(comment) = value(COMMENT) {
            extras.comment = comment.to_owned();
        } else if let Some(number) = value(MOBAXTERM_ICON) {
            let number = number.parse::<i64>().ok();
            extras.mobaxterm_icon = number.and_then(crate::extras::mobaxterm_icon);
        }
    }
    if !extras.comment_ok() {
        extras.comment.clear();
    }
    if !extras.font_ok() {
        extras.terminal_font.clear();
    }
    if !extras.record_ok() {
        extras.record_to.clear();
    }
    extras
}

/// The comment lines for what `extras` reads, in a fixed order.
fn extras_lines(extras: &Extras) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(icon) = extras.icon {
        lines.push(format!("{ICON} {}", icon.name()));
    }
    if extras.follow_folder {
        lines.push(FOLLOW.to_owned());
    }
    if let Some(load) = extras.server_load {
        lines.push(format!("{LOAD} {}", if load { "yes" } else { "no" }));
    }
    if !extras.terminal_font.is_empty() {
        lines.push(format!("{FONT} {}", extras.terminal_font));
    }
    if let Some(colors) = &extras.terminal_colors {
        lines.push(format!("{COLORS} {}", colors.name()));
    }
    if !extras.record_to.is_empty() {
        lines.push(format!("{RECORD} {}", extras.record_to));
    }
    // One line: `comment_ok` holds no line break.
    if !extras.comment.is_empty() {
        lines.push(format!("{COMMENT} {}", extras.comment.trim()));
    }
    if let Some(number) = extras.mobaxterm_icon {
        lines.push(format!("{MOBAXTERM_ICON} {number}"));
    }
    lines
}

/// Whether the file holds more than the one block of its session.
pub fn has_more_blocks(text: &str, alias: &str) -> Result<bool, String> {
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let (_, end) = block(&lines, alias)?;
    Ok(end < lines.len())
}

/// The lines of the first Host block: its own line and where it ends.
fn block(lines: &[String], alias: &str) -> Result<(usize, usize), String> {
    let starts =
        |line: &String| matches!(keyword(line), Some((key, _)) if key == "host" || key == "match");
    let host = lines.iter().position(starts);
    let own = host.filter(|index| {
        matches!(keyword(&lines[*index]), Some((key, rest)) if key == "host" && unquote(rest) == alias && argument(rest) == alias)
    });
    let Some(host) = own else {
        return Err(gettext(
            "The file of this session was changed in a way that Lotse cannot edit.",
        ));
    };
    let next = lines[host + 1..].iter().position(starts);
    Ok((host, next.map_or(lines.len(), |next| host + 1 + next)))
}

/// What the file says, as the dialog shows it. Name, kind and the like are left
/// at their defaults.
pub fn read(text: &str, alias: &str) -> Result<NewSession, String> {
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let (host, end) = block(&lines, alias)?;
    let mut session = NewSession {
        name: alias.to_owned(),
        ..NewSession::default()
    };
    session.title = title(text);
    if session.title == alias {
        session.title.clear();
    }
    (session.folder, session.favorite) = placement(text);
    session.extras = extras(text);
    let mut seen = Vec::new();
    for line in &lines[host + 1..end] {
        let Some((key, rest)) = keyword(line) else {
            continue;
        };
        if let Some(tunnel) = forward(&key, rest) {
            session.ssh.forwards.push(tunnel);
            continue;
        }
        // As for ssh, the first value counts.
        if seen.contains(&key) {
            continue;
        }
        let value = argument(rest).to_owned();
        let ssh = &mut session.ssh;
        match key.as_str() {
            "hostname" => session.host = value,
            "user" => session.user = value,
            "port" => session.port = value,
            "identityfile" => ssh.key_file = value,
            "proxyjump" => ssh.jump = value,
            "forwardx11" => ssh.x11 = value.eq_ignore_ascii_case("yes"),
            "forwardagent" => ssh.agent = value.eq_ignore_ascii_case("yes"),
            "compression" => ssh.compression = value.eq_ignore_ascii_case("yes"),
            // "none" means no proxy to ssh.
            "proxycommand" if !value.eq_ignore_ascii_case("none") => {
                ssh.proxy_command = rest.to_owned();
            }
            "proxycommand" => {}
            "remotecommand" => ssh.command = rest.replace("%%", "%"),
            "serveraliveinterval" => ssh.keepalive = value,
            _ => continue,
        }
        seen.push(key);
    }
    Ok(session)
}

/// The lines, without the Host line, that say more than `read` makes of
/// them: what the user wrote into the file. Of an option that is there
/// twice the second one, too, and one that is turned off.
pub fn by_hand(text: &str, alias: &str) -> Result<Vec<String>, String> {
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let (host, _) = block(&lines, alias)?;
    let session = read(text, alias)?;
    let wanted = wanted(&session);
    let mut seen = Vec::new();
    let mut own = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if index == host || line.trim().is_empty() {
            continue;
        }
        let known = match keyword(line) {
            None => is_mark(line) || line.trim() == HEADER,
            // Before the block it counts for every host.
            Some(_) if index < host => false,
            Some((key, rest)) if forward(&key, rest).is_some() => true,
            Some((key, rest)) if key == "requesttty" => {
                !session.ssh.command.is_empty() && rest.trim().eq_ignore_ascii_case("yes")
            }
            Some((key, rest)) => {
                let value = wanted.iter().find(|(k, ..)| *k == key).map(|(.., v)| v);
                let first = !seen.contains(&key);
                // All of the line, not only its first word: what follows is
                // a comment, or more keys of an option.
                let whole = |value: &String| match key.as_str() {
                    "remotecommand" => current(&key, rest) == *value,
                    "forwardx11" | "forwardagent" | "compression" => {
                        !value.is_empty() && unquote(rest.trim()).eq_ignore_ascii_case("yes")
                    }
                    _ => unquote(rest.trim()) == value,
                };
                let whole = first && value.is_some_and(whole);
                seen.push(key);
                whole
            }
        };
        if !known {
            own.push(line.trim().to_owned());
        }
    }
    Ok(own)
}

/// In quotes where ssh would otherwise read more or less than the value.
fn quoted(value: &str) -> String {
    if value.contains(char::is_whitespace) || value.contains('#') || value.starts_with('=') {
        format!("\"{value}\"")
    } else {
        value.to_owned()
    }
}

/// Keyword, its spelling, and the value to have (empty for none).
fn wanted(session: &NewSession) -> Vec<(&'static str, &'static str, String)> {
    let SshOptions {
        key_file,
        jump,
        x11,
        agent,
        command,
        keepalive,
        compression,
        // Never written: it stays as the user wrote it.
        proxy_command: _,
        forwards: _,
    } = &session.ssh;
    let yes = |on: &bool| if *on { "yes".to_owned() } else { String::new() };
    vec![
        ("hostname", "HostName", session.host.clone()),
        ("user", "User", session.user.clone()),
        ("port", "Port", session.port.clone()),
        ("identityfile", "IdentityFile", key_file.clone()),
        ("proxyjump", "ProxyJump", jump.clone()),
        ("forwardx11", "ForwardX11", yes(x11)),
        ("forwardagent", "ForwardAgent", yes(agent)),
        ("compression", "Compression", yes(compression)),
        (
            "serveraliveinterval",
            "ServerAliveInterval",
            keepalive.clone(),
        ),
        ("remotecommand", "RemoteCommand", command.clone()),
    ]
}

/// The value of a line as it is compared with the wanted one.
fn current(key: &str, rest: &str) -> String {
    match key {
        "forwardx11" | "forwardagent" | "compression" => {
            if argument(rest).eq_ignore_ascii_case("yes") {
                "yes".to_owned()
            } else {
                String::new()
            }
        }
        "remotecommand" => rest.replace("%%", "%"),
        _ => argument(rest).to_owned(),
    }
}

/// The text with the values of `session` and the name `alias`. Lines that say
/// the same already, and everything that the dialog does not know, stay.
pub fn rewrite(text: &str, alias: &str, session: &NewSession) -> Result<String, String> {
    let crlf = text.contains("\r\n");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let (host, _) = block(&lines, alias)?;
    if session.name != alias {
        lines[host] = format!("Host {}", session.name);
    }
    // The place in the tree, in the comments above the block.
    let folder = session.folder.trim();
    let mut head: Vec<String> = Vec::new();
    let mut placed = None;
    for line in lines.drain(..host) {
        if is_mark(&line) {
            placed.get_or_insert(head.len());
        } else {
            head.push(line);
        }
    }
    let after_header = usize::from(head.first().is_some_and(|line| line.trim_end() == HEADER));
    let mut at = placed.unwrap_or(after_header).min(head.len());
    if !session.title.is_empty() {
        head.insert(at, format!("{TITLE} {}", session.title));
        at += 1;
    }
    if !folder.is_empty() {
        head.insert(at, format!("{FOLDER} {folder}"));
        at += 1;
    }
    if session.favorite {
        head.insert(at, FAVORITE.to_owned());
        at += 1;
    }
    for line in extras_lines(&session.extras) {
        head.insert(at, line);
        at += 1;
    }
    let host = head.len();
    head.append(&mut lines);
    let mut lines = head;
    let (_, mut end) = block(&lines, &session.name)?;

    let indent = lines[host + 1..end]
        .iter()
        .find(|line| keyword(line).is_some())
        .map(|line| line[..line.len() - line.trim_start().len()].to_owned())
        .unwrap_or_else(|| "    ".to_owned());
    let had_command = lines[host + 1..end]
        .iter()
        .any(|line| matches!(keyword(line), Some((key, rest)) if key == "remotecommand" && !rest.is_empty()));
    let old_command = lines[host + 1..end].iter().find_map(|line| {
        keyword(line)
            .filter(|(key, _)| key == "remotecommand")
            .map(|(key, rest)| current(&key, rest))
    });
    let mut add = Vec::new();
    for (key, name, value) in wanted(session) {
        let written = match key {
            "identityfile" => quoted(&value),
            "remotecommand" => value.replace('%', "%%"),
            _ => value.clone(),
        };
        let found = (host + 1..end)
            .find(|index| matches!(keyword(&lines[*index]), Some((k, _)) if k == key));
        match found {
            Some(index) => {
                let same =
                    keyword(&lines[index]).is_some_and(|(_, rest)| current(key, rest) == value);
                if same {
                    continue;
                }
                if value.is_empty() {
                    // A switch that is off is off: also where it is on twice.
                    let switch = matches!(key, "forwardx11" | "forwardagent" | "compression");
                    lines.remove(index);
                    end -= 1;
                    let mut at = index;
                    while switch && at < end {
                        let on = matches!(keyword(&lines[at]), Some((k, rest)) if k == key && !current(key, rest).is_empty());
                        if on {
                            lines.remove(at);
                            end -= 1;
                        } else {
                            at += 1;
                        }
                    }
                } else {
                    lines[index] = format!("{indent}{name} {written}");
                }
            }
            None if !value.is_empty() => add.push(format!("{indent}{name} {written}")),
            None => {}
        }
    }
    // A command needs a terminal to be of use in a tab.
    let tty = (host + 1..end)
        .find(|index| matches!(keyword(&lines[*index]), Some((k, _)) if k == "requesttty"));
    // Only the line that came with the command goes with it.
    let own_tty = tty.is_some_and(|index| {
        matches!(keyword(&lines[index]), Some((_, rest)) if argument(rest).eq_ignore_ascii_case("yes"))
    });
    let command = !session.ssh.command.is_empty();
    match tty {
        // Not for a command that the user wrote without one and left alone.
        None if command && old_command.as_deref() != Some(session.ssh.command.as_str()) => {
            add.push(format!("{indent}RequestTTY yes"));
        }
        Some(index) if !command && had_command && own_tty => {
            lines.remove(index);
            end -= 1;
        }
        _ => {}
    }
    // Forwardings: those that stay keep their line.
    let mut missing = session.ssh.forwards.clone();
    let mut index = host + 1;
    while index < end {
        let known = keyword(&lines[index]).and_then(|(key, rest)| forward(&key, rest));
        match known {
            Some(tunnel) => match missing.iter().position(|wanted| *wanted == tunnel) {
                Some(place) => {
                    missing.remove(place);
                    index += 1;
                }
                None => {
                    lines.remove(index);
                    end -= 1;
                }
            },
            None => index += 1,
        }
    }
    add.extend(
        missing
            .iter()
            .map(|t| format!("{indent}{}", forward_line(t))),
    );
    // New lines go behind the last option of the block: comments and empty
    // lines below it may belong to what follows.
    let last = (host..end)
        .rev()
        .find(|index| keyword(&lines[*index]).is_some())
        .unwrap_or(host);
    lines.splice(last + 1..last + 1, add);

    let end_of_line = if crlf { "\r\n" } else { "\n" };
    let mut out = lines.join(end_of_line);
    if text.ends_with('\n') || text.is_empty() {
        out.push_str(end_of_line);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(name: &str) -> NewSession {
        NewSession {
            name: name.to_owned(),
            host: "web1.example.org".to_owned(),
            ..NewSession::default()
        }
    }

    #[test]
    fn the_server_load_of_a_session_is_a_mark_with_yes_or_no() {
        for (load, line) in [
            (Some(true), Some("yes")),
            (Some(false), Some("no")),
            (None, None),
        ] {
            let set = Extras {
                server_load: load,
                ..Extras::default()
            };
            let lines = extras_lines(&set);
            let written = lines.iter().find(|l| l.starts_with(LOAD));
            assert_eq!(
                written.map(String::as_str),
                line.map(|value| format!("{LOAD} {value}")).as_deref()
            );
            let text = format!(
                "{}\nHost web1\n    HostName web1.example.org\n",
                lines.join("\n")
            );
            assert_eq!(extras(&text).server_load, load, "{text}");
            assert!(lines.iter().all(|l| is_mark(l)));
        }
        // What is not understood counts as not set.
        let odd = "# lotse-server-load: maybe\nHost web1\n";
        assert_eq!(extras(odd).server_load, None);
        // Below the first block it is no mark of Lotse.
        let below = "Host web1\n# lotse-server-load: yes\n";
        assert_eq!(extras(below).server_load, None);
    }

    #[test]
    fn a_new_file_is_written_in_a_fixed_order() {
        let mut new = session("web1");
        new.user = "me".into();
        new.port = "2200".into();
        new.folder = "Office/Floor 1".into();
        new.favorite = true;
        new.ssh = SshOptions {
            key_file: "~/.ssh/my key".into(),
            jump: "me@bastion:22".into(),
            x11: true,
            agent: true,
            command: "date +%F; exec bash -l".into(),
            keepalive: "30".into(),
            compression: false,
            proxy_command: String::new(),
            forwards: vec![
                Tunnel::parse(Kind::Local, "8080", "db:5432").expect("tunnel"),
                Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel"),
                Tunnel::parse(Kind::Remote, "9000", "[::1]:22").expect("tunnel"),
            ],
        };
        let text = rewrite("# Managed by Lotse.\nHost web1\n", "web1", &new).expect("text");
        let expected = "# Managed by Lotse.\n# lotse-folder: Office/Floor 1\n# lotse-favorite: yes\nHost web1\n    HostName web1.example.org\n    User me\n    Port 2200\n    IdentityFile \"~/.ssh/my key\"\n    ProxyJump me@bastion:22\n    ForwardX11 yes\n    ForwardAgent yes\n    ServerAliveInterval 30\n    RemoteCommand date +%%F; exec bash -l\n    RequestTTY yes\n    LocalForward localhost:8080 db:5432\n    DynamicForward localhost:1080\n    RemoteForward localhost:9000 [::1]:22\n";
        assert_eq!(text, expected);
        // Read back, it is the same session, and writing it changes nothing.
        let back = read(&text, "web1").expect("read");
        assert_eq!(
            (
                &back.host,
                &back.user,
                &back.port,
                &back.folder,
                back.favorite
            ),
            (&new.host, &new.user, &new.port, &new.folder, true)
        );
        assert_eq!(back.ssh, new.ssh);
        assert_eq!(rewrite(&text, "web1", &back).expect("text"), text);
    }

    #[test]
    fn what_the_user_wrote_stays() {
        let text = "# Managed by Lotse.\n# mine\n# lotse-folder: A\nHost web1\n\t# the real name\n\tHostName  web1.example.org\n\tCompression yes\n\tIPQoS throughput\n\tuser=me\n\tIdentityFile ~/.ssh/a\n\tIdentityFile ~/.ssh/b\n\tLocalForward 8080 db:5432\n\tLocalForward localhost:1 a:2\n\tForwardAgent no\n\n# another\nHost other\n\tUser x\n";
        let mut read_back = read(text, "web1").expect("read");
        assert_eq!(read_back.user, "me");
        assert_eq!(read_back.ssh.key_file, "~/.ssh/a");
        // A forwarding in another notation is not Lotse's.
        assert_eq!(read_back.ssh.forwards.len(), 1);
        assert_eq!(rewrite(text, "web1", &read_back).expect("same"), text);
        // Changes touch their lines only; the second block is never looked at.
        read_back.user = String::new();
        read_back.folder = "B".into();
        read_back.ssh.agent = true;
        read_back.ssh.forwards.clear();
        read_back.ssh.keepalive = "15".into();
        read_back.name = "web2".into();
        let new = rewrite(text, "web1", &read_back).expect("text");
        let expected = "# Managed by Lotse.\n# mine\n# lotse-folder: B\nHost web2\n\t# the real name\n\tHostName  web1.example.org\n\tCompression yes\n\tIPQoS throughput\n\tIdentityFile ~/.ssh/a\n\tIdentityFile ~/.ssh/b\n\tLocalForward 8080 db:5432\n\tForwardAgent yes\n\tServerAliveInterval 15\n\n# another\nHost other\n\tUser x\n";
        assert_eq!(new, expected);
    }

    #[test]
    fn a_command_brings_its_terminal_and_takes_it_along() {
        let mut new = session("a");
        new.ssh.command = "htop".into();
        let with = rewrite("Host a\r\n", "a", &new).expect("text");
        assert_eq!(
            with,
            "Host a\r\n    HostName web1.example.org\r\n    RemoteCommand htop\r\n    RequestTTY yes\r\n"
        );
        new.ssh.command.clear();
        let without = rewrite(&with, "a", &new).expect("text");
        assert_eq!(without, "Host a\r\n    HostName web1.example.org\r\n");
        // One that the user set to something else stays as well.
        let forced = with.replace("RequestTTY yes", "RequestTTY force");
        assert!(
            rewrite(&forced, "a", &new)
                .expect("text")
                .contains("RequestTTY force")
        );
        // A terminal that was asked for without a command stays.
        let own = "Host a\n    HostName web1.example.org\n    RequestTTY force\n";
        assert_eq!(rewrite(own, "a", &new).expect("text"), own);
    }

    #[test]
    fn files_of_another_shape_are_refused() {
        let new = session("a");
        for text in [
            "",
            "# nothing\n",
            "Host a b\n",
            "Host b\n",
            "Match host a\n",
            "Host *\nHost a\n",
        ] {
            assert!(rewrite(text, "a", &new).is_err(), "{text:?}");
            assert!(read(text, "a").is_err(), "{text:?}");
        }
        assert!(read("host = \"a\"\n", "a").is_ok());
        assert_eq!(has_more_blocks("Host a\n User x\n", "a"), Ok(false));
        assert_eq!(has_more_blocks("Host a\n\nHost b\n", "a"), Ok(true));
    }

    #[test]
    fn compression_is_switched_and_a_proxy_command_stays() {
        let text = "Host a\n    HostName h\n    ProxyCommand nc -X 5 -x proxy:1080 %h %p\n    IPQoS throughput\n";
        let mut session = read(text, "a").expect("read");
        assert!(!session.ssh.compression);
        assert_eq!(session.ssh.proxy_command, "nc -X 5 -x proxy:1080 %h %p");
        assert_eq!(session.problem(), None);
        // Switched on, the line is added; the proxy and the rest stay.
        session.ssh.compression = true;
        let on = rewrite(text, "a", &session).expect("text");
        assert_eq!(on, format!("{text}    Compression yes\n"));
        assert!(read(&on, "a").expect("read").ssh.compression);
        // Off again, it goes, also where it was written twice.
        session.ssh.compression = false;
        let twice = on.replace(
            "Compression yes\n",
            "Compression yes\n    Compression yes\n",
        );
        assert_eq!(rewrite(&twice, "a", &session).expect("text"), text);
        // What the dialog writes never touches the proxy, even when it is
        // emptied there.
        session.ssh.proxy_command.clear();
        assert_eq!(rewrite(text, "a", &session).expect("text"), text);
        // A jump host is never set next to it.
        let mut both = read(text, "a").expect("read");
        both.ssh.jump = "me@bastion".into();
        assert_eq!(both.problem(), Some(crate::store::Field::JumpWithProxy));
    }

    #[test]
    fn comments_behind_values_are_no_values() {
        let text = "Host a\n    HostName h.example # the host\n    ServerAliveInterval 30   # seconds\n    IdentityFile \"~/my key\" # mine\n    ForwardAgent yes # careful\n    ForwardAgent yes\n    RemoteCommand tmux attach # ssh takes this along\n";
        let mut session = read(text, "a").expect("read");
        assert_eq!(session.host, "h.example");
        assert_eq!(session.ssh.keepalive, "30");
        assert_eq!(session.ssh.key_file, "~/my key");
        assert_eq!(session.ssh.command, "tmux attach # ssh takes this along");
        assert_eq!(session.problem(), None);
        assert_eq!(rewrite(text, "a", &session).expect("text"), text);
        // Off means off, also where it was written twice.
        session.ssh.agent = false;
        let off = rewrite(text, "a", &session).expect("text");
        assert!(
            !off.contains("ForwardAgent") && off.contains("ServerAliveInterval 30   # seconds")
        );
        // Of other options only the first one is the dialog's.
        let two = "Host a\n    HostName h\n    IdentityFile ~/one\n    IdentityFile ~/two\n    ForwardAgent no\n    ForwardAgent yes\n";
        let mut session = read(two, "a").expect("read");
        assert!(!session.ssh.agent);
        session.ssh.key_file.clear();
        let one = rewrite(two, "a", &session).expect("text");
        assert_eq!(one, two.replace("    IdentityFile ~/one\n", ""));
    }
}

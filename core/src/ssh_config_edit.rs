// SPDX-License-Identifier: GPL-3.0-or-later
//! Editing a host of ~/.ssh/config (decision 291). Only a simple block can be
//! edited: `Host NAME` with exactly one name and no pattern, outside of Match
//! and of an Include under a Host line, in ~/.ssh/config or in a file below
//! ~/.ssh that it includes and that belongs to the user. Every other block,
//! and every option that Lotse cannot show (set twice, written in another
//! way, a jump host that is not a station), stays as it is and is shown
//! read-only with the reason.
//!
//! What is written: only the options whose value was changed in the dialog,
//! each in its own line, which keeps its indent, the spelling of its key and
//! a comment at its end; a new option goes behind the last option of the
//! block with its indent. Every other byte of the file stays, also the line
//! ends (LF or CRLF) and a missing end of the last line. Nothing changed:
//! nothing is written. Writing goes through a new file and a rename into the
//! file itself (behind a symbolic link), with its access; a copy is made
//! first, once per run of the program and file, and only the last five
//! copies are kept.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::chain;
use crate::files::{self, Access};
use crate::i18n::gettext;
use crate::pattern;
use crate::ssh_config::{read_regular_bytes, split_line};
use crate::store::{Field, Kind, NewSession};
use crate::tunnels::{self, Tunnel};

/// The same limits as for reading the configuration.
const MAX_DEPTH: usize = 16;
const MAX_FILES: usize = 2000;
const MAX_GLOB_ENTRIES: usize = 10_000;
/// Copies of one file that are kept.
pub const KEEP_BACKUPS: usize = 5;
const BACKUP: &str = ".lotse-backup-";

/// What the dialog can change, by the options of ssh behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Opt {
    Host,
    User,
    Port,
    KeyFile,
    Jump,
    X11,
    Agent,
    Compression,
    Keepalive,
    Command,
    Forwards,
}

impl Opt {
    pub const ALL: [Self; 11] = [
        Self::Host,
        Self::User,
        Self::Port,
        Self::KeyFile,
        Self::Jump,
        Self::X11,
        Self::Agent,
        Self::Compression,
        Self::Keepalive,
        Self::Command,
        Self::Forwards,
    ];

    /// The keys in lower case.
    fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Host => &["hostname"],
            Self::User => &["user"],
            Self::Port => &["port"],
            Self::KeyFile => &["identityfile"],
            Self::Jump => &["proxyjump"],
            Self::X11 => &["forwardx11"],
            Self::Agent => &["forwardagent"],
            Self::Compression => &["compression"],
            Self::Keepalive => &["serveraliveinterval"],
            Self::Command => &["remotecommand"],
            Self::Forwards => &["localforward", "remoteforward", "dynamicforward"],
        }
    }

    /// How a new line spells the key.
    fn spelling(self) -> &'static str {
        match self {
            Self::Host => "HostName",
            Self::User => "User",
            Self::Port => "Port",
            Self::KeyFile => "IdentityFile",
            Self::Jump => "ProxyJump",
            Self::X11 => "ForwardX11",
            Self::Agent => "ForwardAgent",
            Self::Compression => "Compression",
            Self::Keepalive => "ServerAliveInterval",
            Self::Command => "RemoteCommand",
            Self::Forwards => "LocalForward",
        }
    }

    /// How the option is named to the user.
    pub fn label(self) -> &'static str {
        match self {
            Self::Forwards => "LocalForward, RemoteForward, DynamicForward",
            other => other.spelling(),
        }
    }

    fn is_switch(self) -> bool {
        matches!(self, Self::X11 | Self::Agent | Self::Compression)
    }

    /// The field of the dialog, where it has one with a message.
    pub fn field(self) -> Option<Field> {
        match self {
            Self::Host => Some(Field::Host),
            Self::User => Some(Field::User),
            Self::Port => Some(Field::Port),
            Self::KeyFile => Some(Field::KeyFile),
            Self::Jump => Some(Field::Jump),
            Self::Keepalive => Some(Field::Keepalive),
            Self::Command => Some(Field::Command),
            Self::X11 | Self::Agent | Self::Compression | Self::Forwards => None,
        }
    }
}

/// One line with its end ("\n", "\r\n" or "" for the last one).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    text: String,
    end: String,
}

fn lines_of(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (line, end, next) = match rest.find('\n') {
            Some(at) => {
                let line = &rest[..at];
                match line.strip_suffix('\r') {
                    Some(bare) => (bare, "\r\n", &rest[at + 1..]),
                    None => (line, "\n", &rest[at + 1..]),
                }
            }
            None => (rest, "", ""),
        };
        out.push(Line {
            text: line.to_owned(),
            end: end.to_owned(),
        });
        rest = next;
    }
    out
}

fn join(lines: &[Line]) -> Vec<u8> {
    let mut out = String::new();
    for line in lines {
        out.push_str(&line.text);
        out.push_str(&line.end);
    }
    out.into_bytes()
}

/// The key of a line in lower case, and where its value begins; none for an
/// empty line or a comment.
fn key_of(text: &str) -> Option<(String, usize)> {
    let start = text.len() - text.trim_start().len();
    let rest = &text[start..];
    if rest.is_empty() || rest.starts_with('#') {
        return None;
    }
    let key_end = rest
        .find(|c: char| c.is_whitespace() || c == '=')
        .unwrap_or(rest.len());
    let key = rest[..key_end].to_ascii_lowercase();
    let mut at = start + key_end;
    let after = &text[at..];
    let skip = after.len() - after.trim_start().len();
    at += skip;
    if text[at..].starts_with('=') {
        at += 1;
        let after = &text[at..];
        at += after.len() - after.trim_start().len();
    }
    Some((key, at))
}

/// The value of a line of one argument: its span (with its quotes) and the
/// value; none where more than a comment follows it or a quote is open.
fn single(text: &str, start: usize) -> Option<(usize, usize, String)> {
    let rest = &text[start..];
    let (len, value) = match rest.strip_prefix('"') {
        Some(inner) => {
            let close = inner.find('"')?;
            (close + 2, inner[..close].to_owned())
        }
        None => {
            let len = rest.find(char::is_whitespace).unwrap_or(rest.len());
            (len, rest[..len].to_owned())
        }
    };
    let tail = &rest[len..];
    let ok = tail.trim().is_empty()
        || (tail.starts_with(char::is_whitespace) && tail.trim_start().starts_with('#'));
    (ok && !value.is_empty() && !value.contains('"')).then_some((start, start + len, value))
}

/// A forwarding as Lotse writes or reads it: `[localhost:]PORT [HOST:PORT]`.
fn forward_of(key: &str, text: &str, start: usize) -> Option<Tunnel> {
    let kind = match key {
        "localforward" => tunnels::Kind::Local,
        "remoteforward" => tunnels::Kind::Remote,
        "dynamicforward" => tunnels::Kind::Dynamic,
        _ => return None,
    };
    let rest = &text[start..];
    let rest = rest.split(" #").next().unwrap_or(rest);
    let rest = rest.split("\t#").next().unwrap_or(rest);
    let mut words = rest.split_whitespace();
    let listen = words.next()?;
    let listen = listen.strip_prefix("localhost:").unwrap_or(listen);
    let target = words.next().unwrap_or_default();
    if words.next().is_some() || (kind == tunnels::Kind::Dynamic) != target.is_empty() {
        return None;
    }
    Tunnel::parse(kind, listen, target).ok()
}

fn forward_line(tunnel: &Tunnel) -> String {
    let key = match tunnel.kind {
        tunnels::Kind::Local => "LocalForward",
        tunnels::Kind::Remote => "RemoteForward",
        tunnels::Kind::Dynamic => "DynamicForward",
    };
    format!("{key} localhost:{} {}", tunnel.listen, tunnel.target_text())
        .trim_end()
        .to_owned()
}

/// Why a whole block cannot be edited.
fn lock_text(reason: Lock) -> String {
    match reason {
        Lock::Off => gettext(
            "Editing ~/.ssh/config is switched off in the settings (\"Edit Hosts of ~/.ssh/config\").",
        ),
        Lock::Patterns => {
            gettext("Its Host line has a pattern (*, ? or !): it applies to more than this host.")
        }
        Lock::Names => gettext("Its Host line names more than this host."),
        Lock::Scoped => gettext(
            "It stands inside a Match block, or in a file that a Host or Match line includes.",
        ),
        Lock::Foreign => gettext(
            "It is in a file that is not below ~/.ssh, not yours, not a regular file, or one of Lotse's own.",
        ),
        Lock::Includes => gettext("The block includes other files."),
        Lock::NotText => gettext("The file is not text that Lotse can read."),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    Off,
    Patterns,
    Names,
    Scoped,
    Foreign,
    Includes,
    NotText,
}

/// An option set before the block for this host, which ssh would use first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Earlier {
    key: String,
    place: String,
    /// False inside a Match block, whose condition is not known here.
    certain: bool,
}

/// A host of the configuration as the dialog shows it.
#[derive(Debug, Clone)]
pub struct Found {
    pub alias: String,
    /// The file as ssh reaches it, for the user.
    pub path: PathBuf,
    /// The file itself, behind symbolic links.
    pub real: PathBuf,
    /// What the file held when it was read.
    pub bytes: Vec<u8>,
    lines: Vec<Line>,
    /// The Host line, and the end of the block (the next Host or Match line).
    host: usize,
    end: usize,
    /// Why nothing of it can be changed, if so.
    pub lock: Option<Lock>,
    /// Options that cannot be changed, with the reason.
    pub read_only: Vec<(Opt, String)>,
    /// The values as the dialog shows them.
    pub session: NewSession,
    earlier: Vec<Earlier>,
    /// Later Host lines that name this host as well, as "file:line".
    pub later: Vec<String>,
    /// Options set for this host by blocks after its own.
    after: Vec<Earlier>,
}

impl Found {
    /// Options that ssh takes for this host from other lines than those of
    /// its block: key, "file:line", and whether the block sets the option
    /// too (it then comes before the block, and ssh takes it instead of the
    /// block's value). Otherwise the block does not set it, and it comes
    /// before or after the block. A Match block counts, as it may apply.
    pub fn elsewhere(&self) -> Vec<(String, String, bool)> {
        let own: Vec<String> = (self.host + 1..self.end)
            .filter_map(|at| key_of(&self.lines[at].text).map(|(key, _)| key))
            .collect();
        let before = self.earlier.iter().map(|e| (e, own.contains(&e.key)));
        let later = self
            .after
            .iter()
            .filter(|e| !own.contains(&e.key))
            .map(|e| (e, false));
        before
            .chain(later)
            .map(|(e, before)| (e.key.clone(), e.place.clone(), before))
            .collect()
    }

    pub fn lock_reason(&self) -> Option<String> {
        self.lock.map(lock_text)
    }

    pub fn is_read_only(&self, opt: Opt) -> bool {
        self.lock.is_some() || self.read_only.iter().any(|(o, _)| *o == opt)
    }

    /// The lines of the block for the user, numbered from 1.
    pub fn block_lines(&self) -> Vec<(usize, String)> {
        (self.host..self.last_option() + 1)
            .map(|at| (at + 1, self.lines[at].text.clone()))
            .collect()
    }

    /// The last line of the block that is an option (or the Host line):
    /// comments and empty lines below it may belong to what follows.
    fn last_option(&self) -> usize {
        (self.host..self.end)
            .rev()
            .find(|at| key_of(&self.lines[*at].text).is_some())
            .unwrap_or(self.host)
    }
}

/// Where a walk through the files stands.
#[derive(Clone, Default)]
struct Scope {
    /// Pattern lists of enclosing Include levels, then of the Host line.
    patterns: Vec<Vec<String>>,
    matched: bool,
}

fn list_matches(list: &[String], alias: &str) -> bool {
    let hit = |p: &str| pattern::matches(p, alias, false);
    list.iter().any(|p| !p.starts_with('!') && hit(p))
        && !list.iter().any(|p| p.strip_prefix('!').is_some_and(hit))
}

/// Where the block was found: the file, the scope around it, its Host
/// line, its names, and the bytes of the file as they were read.
struct Place {
    path: PathBuf,
    outer: Scope,
    host: usize,
    args: Vec<String>,
    bytes: Vec<u8>,
}

struct Walk<'a> {
    ssh_dir: &'a Path,
    home: &'a Path,
    alias: &'a str,
    stack: Vec<PathBuf>,
    files: usize,
    budget: usize,
    earlier: Vec<Earlier>,
    /// The file, the scope around the block, its Host line, its names, and
    /// the bytes of the file as they were read.
    found: Option<Place>,
    /// Later Host lines that name the alias as well, as "file:line".
    later: Vec<String>,
    /// Options for the alias set after its block, by other blocks; ssh
    /// takes them where the block does not set them.
    after: Vec<Earlier>,
    /// The lines read are those of the block itself.
    inside: bool,
}

impl Walk<'_> {
    fn file(&mut self, path: &Path, outer: &Scope) {
        if self.stack.len() >= MAX_DEPTH || self.files >= MAX_FILES {
            return;
        }
        self.files += 1;
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        if self.stack.contains(&canonical) {
            return;
        }
        let Ok(bytes) = read_regular_bytes(path) else {
            return;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        self.stack.push(canonical);
        let mut scope = outer.clone();
        for (number, line) in text.lines().enumerate() {
            let Ok(Some((key, args))) = split_line(line) else {
                continue;
            };
            match key.as_str() {
                "host" => {
                    self.inside = false;
                    scope = outer.clone();
                    scope.patterns.push(args.clone());
                    let outer_ok = !outer.matched
                        && outer
                            .patterns
                            .iter()
                            .all(|list| list_matches(list, self.alias));
                    if outer_ok
                        && args.iter().any(|a| a == self.alias)
                        && list_matches(&args, self.alias)
                    {
                        if self.found.is_some() {
                            self.later
                                .push(format!("{}:{}", path.display(), number + 1));
                        } else {
                            self.inside = true;
                            self.found = Some(Place {
                                path: path.to_owned(),
                                outer: outer.clone(),
                                host: number,
                                args,
                                bytes: bytes.clone(),
                            });
                        }
                    }
                }
                "match" => {
                    self.inside = false;
                    scope = outer.clone();
                    let all = args.len() == 1 && args[0].eq_ignore_ascii_case("all");
                    scope.matched |= !all;
                }
                "include" => {
                    // As ssh: after the included files, the lines here
                    // belong to the block they belonged to before.
                    let inside = self.inside;
                    for pattern in &args {
                        for file in self.include_paths(pattern) {
                            if !file.is_dir() {
                                self.file(&file, &scope);
                                self.inside = inside;
                            }
                        }
                    }
                }
                _ => {
                    let applies = scope
                        .patterns
                        .iter()
                        .all(|list| list_matches(list, self.alias));
                    let interesting = Opt::ALL.iter().any(|o| o.keys().contains(&key.as_str()));
                    let before = self.found.is_none();
                    if before
                        && applies
                        && interesting
                        && !self.earlier.iter().any(|e| e.key == key)
                    {
                        self.earlier.push(Earlier {
                            key: key.clone(),
                            place: format!("{}:{}", path.display(), number + 1),
                            certain: !scope.matched,
                        });
                    }
                    if !before
                        && !self.inside
                        && applies
                        && interesting
                        && !self.after.iter().any(|e| e.key == key)
                    {
                        self.after.push(Earlier {
                            key,
                            place: format!("{}:{}", path.display(), number + 1),
                            certain: !scope.matched,
                        });
                    }
                }
            }
        }
        self.stack.pop();
    }

    fn include_paths(&mut self, pattern: &str) -> Vec<PathBuf> {
        let path = match pattern.strip_prefix("~/") {
            Some(rest) => self.home.join(rest),
            None if pattern.starts_with('~') => return Vec::new(),
            None => self.ssh_dir.join(pattern),
        };
        pattern::expand(&path, &mut self.budget)
    }
}

/// Whether Lotse may write a file that ssh reaches by this path: below
/// ~/.ssh (the main configuration, or a file it includes) but not one of
/// Lotse's own, a regular file behind its links, the user's own, writable,
/// with one name.
fn writable(path: &Path, ssh_dir: &Path) -> bool {
    let own = ssh_dir.join(crate::store::SSH_DIR);
    let below = path.starts_with(ssh_dir)
        && !path.starts_with(&own)
        && !path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir));
    // Behind links as well: ~/.ssh/config may lead into a directory of
    // dotfiles, an included file only to a place below ~/.ssh, and neither
    // into Lotse's own directory.
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_owned());
    let Ok(target) = path.canonicalize() else {
        return false;
    };
    let main = path == ssh_dir.join("config");
    let target_ok = !target.starts_with(real(&own)) && (main || target.starts_with(real(ssh_dir)));
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    below && target_ok && meta.is_file() && files::is_replaceable(&meta)
}

/// Finds the block of `alias`: the first Host line that names it, as ssh
/// reads the files. `editing` is the setting edit_ssh_config.
pub fn find(home: &Path, alias: &str, editing: bool) -> Result<Found, String> {
    let ssh_dir = home.join(".ssh");
    let mut walk = Walk {
        ssh_dir: &ssh_dir,
        home,
        alias,
        stack: Vec::new(),
        files: 0,
        budget: MAX_GLOB_ENTRIES,
        earlier: Vec::new(),
        found: None,
        later: Vec::new(),
        after: Vec::new(),
        inside: false,
    };
    walk.file(&ssh_dir.join("config"), &Scope::default());
    let (earlier, later, after) = (walk.earlier, walk.later, walk.after);
    let Some(Place {
        path,
        outer,
        host,
        args,
        bytes,
    }) = walk.found
    else {
        return Err(gettext("The host {alias} is not in ~/.ssh/config.").replace("{alias}", alias));
    };
    // The bytes in which the Host line was found: a second reading could
    // hold other lines.
    let real = path.canonicalize().map_err(|err| err.to_string())?;
    let text = String::from_utf8(bytes.clone());
    // What is not text is only shown: the lines match those that ssh reads.
    let lines = lines_of(&String::from_utf8_lossy(&bytes));
    if host >= lines.len() {
        return Err(gettext("The file of this host could not be read."));
    }
    let starts = |line: &Line| matches!(split_line(&line.text), Ok(Some((key, _))) if key == "host" || key == "match");
    let end = lines
        .iter()
        .skip(host + 1)
        .position(starts)
        .map_or(lines.len(), |next| host + 1 + next);
    let mut lock = None;
    if text.is_err() {
        lock = Some(Lock::NotText);
    } else if args.len() > 1 && args.iter().any(|a| a.contains(['*', '?', '!'])) {
        lock = Some(Lock::Patterns);
    } else if args.len() > 1 {
        lock = Some(Lock::Names);
    } else if outer.matched || !outer.patterns.is_empty() {
        lock = Some(Lock::Scoped);
    } else if !writable(&path, &ssh_dir) {
        lock = Some(Lock::Foreign);
    } else if (host + 1..end)
        .any(|at| matches!(key_of(&lines[at].text), Some((key, _)) if key == "include"))
    {
        lock = Some(Lock::Includes);
    } else if !editing {
        lock = Some(Lock::Off);
    }
    let mut found = Found {
        alias: alias.to_owned(),
        path,
        real,
        bytes,
        lines,
        host,
        end,
        lock,
        read_only: Vec::new(),
        session: NewSession::default(),
        earlier,
        later,
        after,
    };
    read_values(&mut found);
    Ok(found)
}

/// A session that is valid except for what the change sets: whether that
/// value can stand in the dialog.
fn probe(change: impl FnOnce(&mut NewSession)) -> Option<Field> {
    let mut session = NewSession {
        kind: Kind::Ssh,
        name: "probe".to_owned(),
        host: "localhost".to_owned(),
        ..NewSession::default()
    };
    change(&mut session);
    session.problem()
}

fn read_values(found: &mut Found) {
    let cannot = gettext("written in a way that Lotse cannot show");
    let twice = gettext("set more than once in the block");
    let mut session = NewSession {
        kind: Kind::Ssh,
        name: found.alias.clone(),
        // ssh connects to the alias where no HostName is set.
        host: found.alias.clone(),
        ..NewSession::default()
    };
    let mut read_only = Vec::new();
    let mut forwards = Vec::new();
    let mut forwards_ok = true;
    let lines = &found.lines[found.host + 1..found.end];
    for opt in Opt::ALL {
        if opt == Opt::Forwards {
            continue;
        }
        let mut hits = lines.iter().filter_map(|line| {
            let (key, at) = key_of(&line.text)?;
            opt.keys().contains(&key.as_str()).then_some((line, at))
        });
        let Some((line, at)) = hits.next() else {
            continue;
        };
        if hits.next().is_some() {
            read_only.push((opt, twice.clone()));
        }
        let value = if opt == Opt::Command {
            Some(line.text[at..].trim_end().to_owned())
        } else {
            single(&line.text, at).map(|(_, _, value)| value)
        };
        // What cannot be taken apart is shown as it is written; it can
        // only be read.
        let (value, parsed) = match value {
            Some(value) => (value, true),
            None => (line.text[at..].trim_end().to_owned(), false),
        };
        if !parsed {
            read_only.push((opt, cannot.clone()));
        }
        let shown = value.clone();
        let fits = match opt {
            Opt::X11 | Opt::Agent | Opt::Compression => {
                value.eq_ignore_ascii_case("yes") || value.eq_ignore_ascii_case("no")
            }
            Opt::Host => probe(|s| s.host = value.clone()).is_none(),
            Opt::User => probe(|s| s.user = value.clone()).is_none(),
            Opt::Port => probe(|s| s.port = value.clone()).is_none(),
            Opt::KeyFile => probe(|s| s.ssh.key_file = value.clone()).is_none(),
            Opt::Keepalive => probe(|s| s.ssh.keepalive = value.clone()).is_none(),
            Opt::Command => probe(|s| s.ssh.command = value.clone()).is_none(),
            Opt::Jump => {
                let stations = chain::split(&value);
                !stations.is_empty() && chain::first_wrong(&stations).is_none()
            }
            Opt::Forwards => true,
        };
        if parsed && !fits {
            let reason = if opt == Opt::Jump && !value.eq_ignore_ascii_case("none") {
                gettext(
                    "a jump host that Lotse cannot take as a station, such as an ssh:// address",
                )
            } else {
                cannot.clone()
            };
            read_only.push((opt, reason));
        }
        let on = shown.eq_ignore_ascii_case("yes");
        let ssh = &mut session.ssh;
        match opt {
            Opt::Host => session.host = shown,
            Opt::User => session.user = shown,
            Opt::Port => session.port = shown,
            Opt::KeyFile => ssh.key_file = shown,
            Opt::Jump => ssh.jump = shown,
            Opt::X11 => ssh.x11 = on,
            Opt::Agent => ssh.agent = on,
            Opt::Compression => ssh.compression = on,
            Opt::Keepalive => ssh.keepalive = shown,
            Opt::Command => ssh.command = shown,
            Opt::Forwards => {}
        }
    }
    for line in lines {
        let Some((key, at)) = key_of(&line.text) else {
            continue;
        };
        if Opt::Forwards.keys().contains(&key.as_str()) {
            match forward_of(&key, &line.text, at) {
                Some(tunnel) => forwards.push(tunnel),
                None => forwards_ok = false,
            }
        }
        if key == "proxycommand" {
            let rest = line.text[at..].trim_end();
            if !rest.eq_ignore_ascii_case("none") && session.ssh.proxy_command.is_empty() {
                session.ssh.proxy_command = rest.to_owned();
            }
        }
    }
    if !forwards_ok {
        read_only.push((Opt::Forwards, cannot));
    }
    session.ssh.forwards = forwards;
    found.session = session;
    found.read_only = read_only;
}

/// What a change of the dialog does to the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// The value; empty removes the line.
    Set(Opt, String),
    Forwards {
        gone: Vec<Tunnel>,
        new: Vec<Tunnel>,
    },
}

fn value_of(session: &NewSession, opt: Opt) -> String {
    let yes = |on: bool| if on { "yes" } else { "no" }.to_owned();
    let ssh = &session.ssh;
    match opt {
        Opt::Host => session.host.clone(),
        Opt::User => session.user.clone(),
        Opt::Port => session.port.clone(),
        Opt::KeyFile => ssh.key_file.clone(),
        Opt::Jump => ssh.jump.clone(),
        Opt::X11 => yes(ssh.x11),
        Opt::Agent => yes(ssh.agent),
        Opt::Compression => yes(ssh.compression),
        Opt::Keepalive => ssh.keepalive.clone(),
        Opt::Command => ssh.command.clone(),
        Opt::Forwards => String::new(),
    }
}

/// What the dialog changed, field by field; an error names the first field
/// whose new value cannot be written, or that cannot be changed. Nothing
/// changed: no change.
pub fn changes(found: &Found, edited: &NewSession) -> Result<Vec<Change>, Option<Field>> {
    let mut out = Vec::new();
    for opt in Opt::ALL {
        if opt == Opt::Forwards {
            let old = &found.session.ssh.forwards;
            let new = &edited.ssh.forwards;
            if old == new {
                continue;
            }
            if found.is_read_only(opt) {
                return Err(None);
            }
            let gone = old.iter().filter(|t| !new.contains(t)).cloned().collect();
            let added = new.iter().filter(|t| !old.contains(t)).cloned().collect();
            out.push(Change::Forwards { gone, new: added });
            continue;
        }
        let (old, new) = (value_of(&found.session, opt), value_of(edited, opt));
        // The list of stations says the same however it is spaced.
        let same = match opt {
            Opt::Jump => chain::split(&old) == chain::split(&new),
            _ => old == new,
        };
        if same {
            continue;
        }
        if found.is_read_only(opt) {
            return Err(opt.field());
        }
        // Nothing that could end the line or mean something else to ssh.
        let bad = new.contains(|c: char| c.is_control()) || new.contains('"');
        let problem = match opt {
            Opt::Host => probe(|s| s.host = new.clone()),
            Opt::User => probe(|s| s.user = new.clone()),
            Opt::Port => probe(|s| s.port = new.clone()),
            Opt::KeyFile => probe(|s| s.ssh.key_file = new.clone()),
            Opt::Keepalive => probe(|s| s.ssh.keepalive = new.clone()),
            Opt::Command => probe(|s| s.ssh.command = new.clone()),
            Opt::Jump => probe(|s| {
                s.ssh.jump = new.clone();
                s.ssh.proxy_command = found.session.ssh.proxy_command.clone();
            }),
            _ => None,
        };
        // The host cannot be emptied: ssh would take the alias.
        let empty_host = opt == Opt::Host && new.is_empty();
        if bad || problem.is_some() || empty_host {
            return Err(opt.field());
        }
        out.push(Change::Set(opt, new));
    }
    Ok(out)
}

/// The session with the changes made: what the dialog shows after the file
/// was read again, with the changes of the user on top of what is there now.
pub fn apply(session: &NewSession, changes: &[Change]) -> NewSession {
    let mut out = session.clone();
    for change in changes {
        match change {
            Change::Set(opt, value) => {
                let on = value.eq_ignore_ascii_case("yes");
                let ssh = &mut out.ssh;
                match opt {
                    Opt::Host => out.host = value.clone(),
                    Opt::User => out.user = value.clone(),
                    Opt::Port => out.port = value.clone(),
                    Opt::KeyFile => ssh.key_file = value.clone(),
                    Opt::Jump => ssh.jump = value.clone(),
                    Opt::X11 => ssh.x11 = on,
                    Opt::Agent => ssh.agent = on,
                    Opt::Compression => ssh.compression = on,
                    Opt::Keepalive => ssh.keepalive = value.clone(),
                    Opt::Command => ssh.command = value.clone(),
                    Opt::Forwards => {}
                }
            }
            Change::Forwards { gone, new } => {
                out.ssh.forwards.retain(|t| !gone.contains(t));
                out.ssh.forwards.extend(new.iter().cloned());
            }
        }
    }
    out
}

/// Whether the changes can still be made to the block as it is now: none of
/// them is to an option that can only be read.
pub fn still_possible(found: &Found, changes: &[Change]) -> bool {
    changes.iter().all(|change| match change {
        // Never next to a ProxyCommand that was written meanwhile.
        Change::Set(Opt::Jump, value)
            if !value.is_empty() && !found.session.ssh.proxy_command.is_empty() =>
        {
            false
        }
        Change::Set(opt, _) => !found.is_read_only(*opt),
        Change::Forwards { .. } => !found.is_read_only(Opt::Forwards),
    })
}

/// Whether a copy of the file was made in this run already, so that the
/// next write makes none.
pub fn copied_already(found: &Found) -> bool {
    copied(&found.real)
}

/// What the changes write, for the question before: the lines of the block
/// before and after, numbered from 1, marked where they differ; and options
/// that ssh takes from earlier lines, so that a new value would not count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub file: PathBuf,
    pub new: Vec<u8>,
    /// (number, text, differs)
    pub before: Vec<(usize, String, bool)>,
    pub after: Vec<(usize, String, bool)>,
    pub warnings: Vec<String>,
}

/// The new value as it is written: in quotes where it has a space (ssh
/// takes the quotes away); tokens such as %d and ~ stay as they are.
fn written(opt: Opt, value: &str) -> String {
    if opt != Opt::Command && value.contains(char::is_whitespace) {
        format!("\"{value}\"")
    } else {
        value.to_owned()
    }
}

/// The file with the changes. Lines that are not changed stay byte for byte.
pub fn plan(found: &Found, changes: &[Change]) -> Result<Plan, String> {
    if found.lock.is_some() {
        return Err(found.lock_reason().unwrap_or_default());
    }
    let mut lines = found.lines.clone();
    let (host, end) = (found.host, found.end);
    let file_end = lines
        .get(host)
        .map(|l| l.end.clone())
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| "\n".to_owned());
    let indent = (host + 1..end)
        .find_map(|at| {
            let text = &lines[at].text;
            key_of(text).map(|_| text[..text.len() - text.trim_start().len()].to_owned())
        })
        .unwrap_or_else(|| "    ".to_owned());
    let mut remove: Vec<usize> = Vec::new();
    let mut add: Vec<String> = Vec::new();
    let mut warnings = Vec::new();
    for change in changes {
        match change {
            Change::Set(opt, value) => {
                if value.contains(|c: char| c.is_control()) {
                    return Err(gettext(
                        "A value holds a line break or a control character.",
                    ));
                }
                let at = (host + 1..end).find(|at| {
                    matches!(key_of(&lines[*at].text), Some((key, _)) if opt.keys().contains(&key.as_str()))
                });
                if !value.is_empty() {
                    if let Some(earlier) = found
                        .earlier
                        .iter()
                        .find(|e| opt.keys().contains(&e.key.as_str()))
                    {
                        let text = if earlier.certain {
                            gettext(
                                "{key} is set before, in {place}, for this host; ssh uses that value, not the new one.",
                            )
                        } else {
                            gettext(
                                "{key} may be set before, in {place} (a Match block); ssh would then use that value.",
                            )
                        };
                        warnings.push(
                            text.replace("{key}", opt.spelling())
                                .replace("{place}", &earlier.place),
                        );
                    }
                }
                match at {
                    Some(at) if value.is_empty() && !opt.is_switch() => remove.push(at),
                    Some(at) => {
                        let text = &lines[at].text;
                        let (_, start) = key_of(text).ok_or_else(String::new)?;
                        let (from, to) = if *opt == Opt::Command {
                            (start, start + text[start..].trim_end().len())
                        } else {
                            let (from, to, _) = single(text, start)
                                .ok_or_else(|| gettext("A line of the block cannot be changed."))?;
                            (from, to)
                        };
                        let mut value = written(*opt, value);
                        if text[from..].starts_with('"') && !value.starts_with('"') {
                            value = format!("\"{value}\"");
                        }
                        let new = format!("{}{}{}", &text[..from], value, &text[to..]);
                        lines[at].text = new;
                    }
                    None if value.is_empty() => {}
                    None => add.push(format!(
                        "{indent}{} {}",
                        opt.spelling(),
                        written(*opt, value)
                    )),
                }
            }
            Change::Forwards { gone, new } => {
                for (at, line) in lines.iter().enumerate().take(end).skip(host + 1) {
                    let Some((key, start)) = key_of(&line.text) else {
                        continue;
                    };
                    if forward_of(&key, &line.text, start).is_some_and(|t| gone.contains(&t)) {
                        remove.push(at);
                    }
                }
                add.extend(new.iter().map(|t| format!("{indent}{}", forward_line(t))));
            }
        }
    }
    // New lines behind the last option that stays.
    let last = (host..end)
        .rev()
        .find(|at| !remove.contains(at) && key_of(&lines[*at].text).is_some())
        .unwrap_or(host);
    // Each line of the new file, with the line of the old one it comes from.
    let mut out: Vec<Line> = Vec::new();
    let mut origin: Vec<Option<usize>> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if remove.contains(&at) {
            continue;
        }
        let mut line = line.clone();
        if at == last && !add.is_empty() && line.end.is_empty() {
            line.end = file_end.clone();
        }
        out.push(line);
        origin.push(Some(at));
        if at == last {
            for text in &add {
                out.push(Line {
                    text: text.clone(),
                    end: file_end.clone(),
                });
                origin.push(None);
            }
        }
    }
    // A file whose last line had no end keeps it so.
    if found.lines.last().is_some_and(|l| l.end.is_empty()) {
        if let Some(line) = out.last_mut() {
            line.end.clear();
        }
    }
    if !found.later.is_empty() {
        warnings.push(later_warning(found, false));
    }
    let new = join(&out);
    // The block before and after, to its last option, marked where a line
    // goes, comes or changes.
    let old_last = found.last_option();
    let before = (host..=old_last)
        .map(|at| {
            let differs = remove.contains(&at) || lines[at].text != found.lines[at].text;
            (at + 1, found.lines[at].text.clone(), differs)
        })
        .collect();
    let block_end = origin
        .iter()
        .position(|o| o.is_some_and(|o| o >= end))
        .unwrap_or(out.len());
    let new_last = (host..block_end)
        .rev()
        .find(|at| key_of(&out[*at].text).is_some())
        .unwrap_or(host);
    let after = (host..=new_last)
        .map(|at| {
            let differs = match origin[at] {
                None => true,
                Some(old) => out[at].text != found.lines[old].text,
            };
            (at + 1, out[at].text.clone(), differs)
        })
        .collect();
    Ok(Plan {
        file: found.path.clone(),
        new,
        before,
        after,
        warnings,
    })
}

/// That ssh reads the host from a later Host line as well.
fn later_warning(found: &Found, deleting: bool) -> String {
    let text = if deleting {
        gettext(
            "{alias} is named again in a later Host line ({places}); ssh still knows it from there after this block is deleted.",
        )
    } else {
        gettext(
            "{alias} is named again in a later Host line ({places}); ssh takes from there what this block does not set.",
        )
    };
    text.replace("{alias}", &found.alias)
        .replace("{places}", &found.later.join(", "))
}

/// The file without the block: from its Host line to its last option.
/// Comments above it and comments and empty lines below its last option stay.
pub fn plan_delete(found: &Found) -> Result<Plan, String> {
    if found.lock.is_some() {
        return Err(found.lock_reason().unwrap_or_default());
    }
    let last = found.last_option();
    let mut out: Vec<Line> = Vec::new();
    for (at, line) in found.lines.iter().enumerate() {
        if (found.host..=last).contains(&at) {
            continue;
        }
        out.push(line.clone());
    }
    // The line before keeps the file's last end where the block ended it.
    if last + 1 == found.lines.len() && found.lines[last].end.is_empty() {
        if let Some(previous) = out.last_mut() {
            previous.end.clear();
        }
    }
    let before = (found.host..=last)
        .map(|at| (at + 1, found.lines[at].text.clone(), true))
        .collect();
    Ok(Plan {
        file: found.path.clone(),
        new: join(&out),
        before,
        after: Vec::new(),
        warnings: if found.later.is_empty() {
            Vec::new()
        } else {
            vec![later_warning(found, true)]
        },
    })
}

/// Files that were copied in this run of the program. Only looked at and
/// changed under the lock, never held during I/O: the window asks it.
static COPIED: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

/// Held by a worker for a whole write, copy included, so that a second one
/// waits: it then sees the copy made, or makes it itself, or fails as the
/// first one did. A file is never written without its copy.
static WRITING: Mutex<()> = Mutex::new(());

fn copied(real: &Path) -> bool {
    let copied = COPIED.lock().unwrap_or_else(PoisonError::into_inner);
    copied.as_ref().is_some_and(|set| set.contains(real))
}

/// How writing went.
#[derive(Debug, PartialEq, Eq)]
pub enum Written {
    /// With the copy that was made before, if one was made in this call.
    Done(Option<PathBuf>),
    /// The file is no longer what was read: nothing was written.
    Changed,
}

/// Puts the plan in place: a copy first (once per run and file, named with
/// `stamp`, such as "2026-12-03-143012"), then a new file beside the real
/// one, renamed over it, unless the file changed since it was read.
pub fn write(found: &Found, plan: &Plan, stamp: &str) -> Result<Written, String> {
    let failed = |err: io::Error| {
        gettext("{file} could not be written: {reason}")
            .replace("{file}", &found.path.display().to_string())
            .replace("{reason}", &err.to_string())
    };
    if found.lock.is_some() {
        return Err(found.lock_reason().unwrap_or_default());
    }
    if plan.new == found.bytes {
        return Ok(Written::Done(None));
    }
    // One write at a time, from reading to renaming.
    let _writing = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let now = read_regular_bytes(&found.real)?;
    if now != found.bytes {
        return Ok(Written::Changed);
    }
    let meta = fs::metadata(&found.real).map_err(failed)?;
    if !meta.is_file() || !files::is_replaceable(&meta) {
        return Err(lock_text(Lock::Foreign));
    }
    let mut backup = None;
    if !copied(&found.real) {
        // Without the copy nothing is written.
        let copy = backup_path(&found.path, stamp)
            .and_then(|copy| {
                crate::store::write_new(&copy, &found.bytes, Access::PRIVATE).map(|()| copy)
            })
            .map_err(|err| {
                gettext("No copy of {file} could be made, so nothing was written: {reason}")
                    .replace("{file}", &found.path.display().to_string())
                    .replace("{reason}", &err.to_string())
            })?;
        COPIED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert_with(HashSet::new)
            .insert(found.real.clone());
        prune(&found.path);
        backup = Some(copy);
    }
    let temporary = crate::store::temporary(&found.real);
    crate::store::write_new(&temporary, &plan.new, Access::of(&meta)).map_err(failed)?;
    // Read again just before: somebody may have written meanwhile.
    let mut current = Vec::new();
    let checked = files::open_without_blocking(&found.real)
        .and_then(|mut file| file.read_to_end(&mut current));
    if checked.is_err() || current != found.bytes {
        let _ = fs::remove_file(&temporary);
        return Ok(Written::Changed);
    }
    if let Err(err) = fs::rename(&temporary, &found.real) {
        let _ = fs::remove_file(&temporary);
        return Err(failed(err));
    }
    Ok(Written::Done(backup))
}

/// A free name for a copy of `path`, beside it: `.NAME.lotse-backup-STAMP`,
/// with "-2" and so on where that is taken. The leading dot keeps it out of
/// patterns such as "config.*".
fn backup_path(path: &Path, stamp: &str) -> io::Result<PathBuf> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    for number in 1..100 {
        let suffix = if number == 1 {
            String::new()
        } else {
            format!("-{number}")
        };
        let copy = path.with_file_name(format!(".{name}{BACKUP}{stamp}{suffix}"));
        match copy.symlink_metadata() {
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(copy),
            Err(err) => return Err(err),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// Whether a name is one of Lotse's copies of `name`:
/// `.NAME.lotse-backup-YYYY-MM-DD-hhmmss` and maybe "-N".
fn is_backup_of(file: &str, name: &str) -> bool {
    let Some(rest) = file
        .strip_prefix('.')
        .and_then(|f| f.strip_prefix(name))
        .and_then(|f| f.strip_prefix(BACKUP))
    else {
        return false;
    };
    let (stamp, number) = match rest.get(17..) {
        Some(more) => (&rest[..17], more),
        None => return false,
    };
    let shape = stamp.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 | 10 => b == b'-',
        _ => b.is_ascii_digit(),
    });
    let number_ok = number.is_empty()
        || number.strip_prefix('-').is_some_and(|n| {
            !n.is_empty() && n.len() <= 2 && n.bytes().all(|b| b.is_ascii_digit())
        });
    shape && number_ok
}

/// Removes all but the newest copies of `path` that Lotse made: only regular
/// files of the user with the name of a copy, nothing else.
pub fn prune(path: &Path) {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return;
    };
    let name = name.to_string_lossy();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut copies: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let file = entry.file_name().to_str()?.to_owned();
            let meta = entry.path().symlink_metadata().ok()?;
            (is_backup_of(&file, &name) && meta.is_file() && files::is_replaceable(&meta))
                .then(|| (file, entry.path()))
        })
        .collect();
    // The stamp sorts by time; "-N" after the copy without a number.
    copies.sort_by_key(|(file, _)| {
        let (head, number) = match file.rsplit_once(BACKUP) {
            Some((_, rest)) => (
                rest[..17].to_owned(),
                rest[17..]
                    .trim_start_matches('-')
                    .parse::<u32>()
                    .unwrap_or(1),
            ),
            None => (String::new(), 0),
        };
        (head, number)
    });
    let surplus = copies.len().saturating_sub(KEEP_BACKUPS);
    for (_, path) in copies.into_iter().take(surplus) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::SshOptions;
    use std::os::unix::fs::{PermissionsExt, symlink};

    struct Home(PathBuf);

    impl Home {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("lotse-edit-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join(".ssh")).expect("dir");
            Self(dir)
        }

        fn config(&self, text: &str) -> PathBuf {
            let path = self.0.join(".ssh/config");
            fs::write(&path, text).expect("write");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("mode");
            path
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const SAMPLE: &str = "# Example\n\
        Host *\n\
        \x20   ServerAliveInterval 30\n\
        \n\
        # the web server\n\
        Host web1 # main\n\
        \tHostName 192.0.2.10   # address\n\
        \tUser=admin\n\
        \tPort 2222\n\
        \t# a comment inside\n\
        \tLocalForward localhost:8080 127.0.0.1:80\n\
        \n\
        # the next one\n\
        Host db1 db2\n\
        \x20   User dba\n\
        Match host eq\n\
        \x20   User nobody\n\
        Host last\n\
        \x20   HostName 192.0.2.99";

    fn edited(found: &Found, change: impl FnOnce(&mut NewSession)) -> Vec<u8> {
        let mut session = found.session.clone();
        change(&mut session);
        let changes = changes(found, &session).expect("changes");
        plan(found, &changes).expect("plan").new
    }

    #[test]
    fn a_simple_block_is_read_with_what_it_says() {
        let home = Home::new("read");
        home.config(SAMPLE);
        let found = find(&home.0, "web1", true).expect("found");
        assert_eq!(found.lock, None);
        assert_eq!(found.session.host, "192.0.2.10");
        assert_eq!(found.session.user, "admin");
        assert_eq!(found.session.port, "2222");
        assert_eq!(found.session.ssh.forwards.len(), 1);
        assert!(found.read_only.is_empty(), "{:?}", found.read_only);
        // Host * before it sets ServerAliveInterval.
        assert_eq!(found.earlier.len(), 1);
        assert_eq!(
            find(&home.0, "db1", true).expect("found").lock,
            Some(Lock::Names)
        );
        // A Host line ends the Match block before it.
        assert_eq!(find(&home.0, "last", true).expect("found").lock, None);
        assert_eq!(
            find(&home.0, "web1", false).expect("found").lock,
            Some(Lock::Off)
        );
        assert!(find(&home.0, "nowhere", true).is_err());
    }

    #[test]
    fn nothing_changed_writes_the_same_bytes() {
        let home = Home::new("same");
        let path = home.config(SAMPLE);
        let found = find(&home.0, "web1", true).expect("found");
        let changes = super::changes(&found, &found.session.clone()).expect("changes");
        assert!(changes.is_empty());
        let plan = super::plan(&found, &changes).expect("plan");
        assert_eq!(plan.new, SAMPLE.as_bytes());
        assert_eq!(
            write(&found, &plan, "2026-12-03-120000"),
            Ok(Written::Done(None))
        );
        assert_eq!(fs::read(&path).expect("read"), SAMPLE.as_bytes());
        // No copy either.
        let copies = fs::read_dir(home.0.join(".ssh")).expect("dir").count();
        assert_eq!(copies, 1);
    }

    #[test]
    fn only_the_changed_value_changes_and_its_comment_stays() {
        let home = Home::new("value");
        home.config(SAMPLE);
        let found = find(&home.0, "web1", true).expect("found");
        let new = edited(&found, |s| s.host = "192.0.2.11".into());
        let wanted = SAMPLE.replace("192.0.2.10   # address", "192.0.2.11   # address");
        assert_eq!(String::from_utf8(new).expect("text"), wanted);
        // key=value keeps its spelling.
        let new = edited(&found, |s| s.user = "root".into());
        assert_eq!(
            String::from_utf8(new).expect("text"),
            SAMPLE.replace("User=admin", "User=root")
        );
        // Emptied: the line goes.
        let new = edited(&found, |s| s.port = String::new());
        assert_eq!(
            String::from_utf8(new).expect("text"),
            SAMPLE.replace("\tPort 2222\n", "")
        );
    }

    #[test]
    fn a_new_option_goes_behind_the_last_one_with_its_indent() {
        let home = Home::new("new");
        home.config(SAMPLE);
        let found = find(&home.0, "web1", true).expect("found");
        let new = edited(&found, |s| s.ssh.key_file = "~/.ssh/my key".into());
        let wanted = SAMPLE.replace(
            "\tLocalForward localhost:8080 127.0.0.1:80\n",
            "\tLocalForward localhost:8080 127.0.0.1:80\n\tIdentityFile \"~/.ssh/my key\"\n",
        );
        assert_eq!(String::from_utf8(new).expect("text"), wanted);
        // A switch is written as yes.
        let new = edited(&found, |s| s.ssh.agent = true);
        let wanted = SAMPLE.replace(
            "\tLocalForward localhost:8080 127.0.0.1:80\n",
            "\tLocalForward localhost:8080 127.0.0.1:80\n\tForwardAgent yes\n",
        );
        assert_eq!(String::from_utf8(new).expect("text"), wanted);
        // At the end of a file without a last line end, which stays without.
        let found = find(&home.0, "last", true).expect("found");
        let new = edited(&found, |s| s.port = "22".into());
        let wanted = format!("{SAMPLE}\n    Port 22");
        assert_eq!(String::from_utf8(new).expect("text"), wanted);
    }

    #[test]
    fn crlf_and_tabs_stay() {
        let home = Home::new("crlf");
        let text = "Host a\r\n\tHostName x\r\n\t# keep\r\n\r\nHost b\r\n\tUser u\r\n";
        home.config(text);
        let found = find(&home.0, "a", true).expect("found");
        let new = edited(&found, |s| s.port = "2200".into());
        assert_eq!(
            String::from_utf8(new).expect("text"),
            "Host a\r\n\tHostName x\r\n\tPort 2200\r\n\t# keep\r\n\r\nHost b\r\n\tUser u\r\n"
        );
    }

    #[test]
    fn what_lotse_cannot_show_is_read_only_and_never_touched() {
        let home = Home::new("ro");
        home.config(
            "Host a\n    IdentityFile ~/.ssh/one\n    IdentityFile ~/.ssh/two\n    ProxyJump ssh://me@j:22\n    ForwardX11 maybe\n    Port 22 23\n",
        );
        let found = find(&home.0, "a", true).expect("found");
        for opt in [Opt::KeyFile, Opt::Jump, Opt::X11, Opt::Port] {
            assert!(found.is_read_only(opt), "{opt:?}");
        }
        let mut session = found.session.clone();
        session.ssh.key_file = "~/.ssh/three".into();
        assert_eq!(super::changes(&found, &session), Err(Some(Field::KeyFile)));
        // Saving the rest leaves them alone.
        let new = edited(&found, |s| s.user = "u".into());
        assert_eq!(
            String::from_utf8(new).expect("text"),
            "Host a\n    IdentityFile ~/.ssh/one\n    IdentityFile ~/.ssh/two\n    ProxyJump ssh://me@j:22\n    ForwardX11 maybe\n    Port 22 23\n    User u\n"
        );
    }

    #[test]
    fn a_line_break_never_reaches_the_file() {
        let home = Home::new("break");
        let path = home.config(SAMPLE);
        let found = find(&home.0, "web1", true).expect("found");
        let evil = "192.0.2.10\n    ProxyCommand touch /tmp/x";
        for change in [
            Box::new(|s: &mut NewSession| s.host = evil.into()) as Box<dyn Fn(&mut NewSession)>,
            Box::new(|s: &mut NewSession| s.user = evil.into()),
            Box::new(|s: &mut NewSession| s.ssh.key_file = evil.into()),
            Box::new(|s: &mut NewSession| s.ssh.command = evil.into()),
            Box::new(|s: &mut NewSession| s.ssh.jump = evil.into()),
            Box::new(|s: &mut NewSession| s.ssh.keepalive = evil.into()),
        ] {
            let mut session = found.session.clone();
            change(&mut session);
            assert!(super::changes(&found, &session).is_err());
        }
        // Not even past the check.
        let bad = [Change::Set(Opt::Host, evil.into())];
        assert!(super::plan(&found, &bad).is_err());
        assert_eq!(fs::read(&path).expect("read"), SAMPLE.as_bytes());
    }

    #[test]
    fn included_files_count_where_they_are_the_users_below_ssh() {
        let home = Home::new("include");
        home.config("Include conf.d/*\nHost *\n    User x\n");
        fs::create_dir_all(home.0.join(".ssh/conf.d")).expect("dir");
        let inc = home.0.join(".ssh/conf.d/work");
        fs::write(&inc, "Host w\n    HostName w.example.org\n").expect("write");
        let found = find(&home.0, "w", true).expect("found");
        assert_eq!(found.lock, None);
        assert_eq!(found.path, inc);
        // Outside of ~/.ssh: read-only.
        let outside = home.0.join("elsewhere");
        fs::write(&outside, "Host o\n    HostName o.example.org\n").expect("write");
        home.config(&format!("Include {}\n", outside.display()));
        assert_eq!(
            find(&home.0, "o", true).expect("found").lock,
            Some(Lock::Foreign)
        );
        // Lotse's own directory: read-only.
        let own = home.0.join(".ssh").join(crate::store::SSH_DIR);
        fs::create_dir_all(&own).expect("dir");
        fs::write(own.join("s.conf"), "Host s\n    HostName s.example.org\n").expect("write");
        home.config(&format!("Include {}/*.conf\n", crate::store::SSH_DIR));
        assert_eq!(
            find(&home.0, "s", true).expect("found").lock,
            Some(Lock::Foreign)
        );
        // A pattern, and an Include inside the block.
        home.config("Host p*\n    User x\nHost q\n    Include other\n");
        assert_eq!(
            find(&home.0, "q", true).expect("found").lock,
            Some(Lock::Includes)
        );
    }

    #[test]
    fn the_target_of_a_link_is_written_with_its_access_and_a_copy() {
        let home = Home::new("link");
        let target = home.0.join("dotfiles-config");
        fs::write(&target, "Host a\n    HostName x\n").expect("write");
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).expect("mode");
        let link = home.0.join(".ssh/config");
        symlink(&target, &link).expect("link");
        let found = find(&home.0, "a", true).expect("found");
        assert_eq!(found.lock, None);
        let session = NewSession {
            port: "2222".into(),
            ..found.session.clone()
        };
        let plan =
            super::plan(&found, &super::changes(&found, &session).expect("changes")).expect("plan");
        let written = write(&found, &plan, "2026-12-03-120000").expect("write");
        let Written::Done(Some(copy)) = written else {
            panic!("{written:?}")
        };
        assert_eq!(
            copy,
            home.0.join(".ssh/.config.lotse-backup-2026-12-03-120000")
        );
        assert_eq!(
            fs::read_to_string(&copy).expect("copy"),
            "Host a\n    HostName x\n"
        );
        assert!(
            fs::symlink_metadata(&link)
                .expect("link")
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            fs::read_to_string(&target).expect("target"),
            "Host a\n    HostName x\n    Port 2222\n"
        );
        assert_eq!(
            fs::metadata(&target).expect("meta").permissions().mode() & 0o777,
            0o600
        );
        // A second write in the same run makes no second copy.
        let found = find(&home.0, "a", true).expect("found");
        let session = NewSession {
            port: "2200".into(),
            ..found.session.clone()
        };
        let plan =
            super::plan(&found, &super::changes(&found, &session).expect("changes")).expect("plan");
        assert_eq!(
            write(&found, &plan, "2026-12-03-120001"),
            Ok(Written::Done(None))
        );
    }

    #[test]
    fn without_a_copy_nothing_is_written_in_any_order() {
        let home = Home::new("nocopy");
        let ssh = home.0.join(".ssh");
        // The file itself in a folder that can be written, ~/.ssh not: the
        // new file and the rename would work, the copy cannot be made.
        let target = home.0.join("dotfiles-config");
        let start = "Host a\n    HostName x\n";
        fs::write(&target, start).expect("write");
        symlink(&target, ssh.join("config")).expect("link");
        fs::set_permissions(&ssh, fs::Permissions::from_mode(0o500)).expect("mode");
        // Writable again at the end, also after a failure, so that the
        // folder of the test can be removed.
        struct Writable<'a>(&'a Path);
        impl Drop for Writable<'_> {
            fn drop(&mut self) {
                let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o700));
            }
        }
        let writable = Writable(&ssh);
        let found = find(&home.0, "a", true).expect("found");
        let plans: Vec<Plan> = ["2200", "2300"]
            .iter()
            .map(|port| {
                let session = NewSession {
                    port: (*port).into(),
                    ..found.session.clone()
                };
                super::plan(&found, &super::changes(&found, &session).expect("changes"))
                    .expect("plan")
            })
            .collect();
        // Two dialogs at once, many times: neither writes.
        for round in 0..300 {
            let barrier = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                let runs: Vec<_> = plans
                    .iter()
                    .map(|plan| {
                        let (found, barrier) = (&found, &barrier);
                        scope.spawn(move || {
                            barrier.wait();
                            write(found, plan, "2026-12-03-120000")
                        })
                    })
                    .collect();
                for run in runs {
                    let result = run.join().expect("thread");
                    assert!(result.is_err(), "round {round}: {result:?}");
                }
            });
            assert_eq!(fs::read_to_string(&target).expect("read"), start);
        }
        assert!(!copied_already(&found));
        // Once the copy can be made, it is made and the file written.
        drop(writable);
        let written = write(&found, &plans[0], "2026-12-03-120000").expect("write");
        assert!(matches!(written, Written::Done(Some(_))), "{written:?}");
        assert!(
            fs::read_to_string(&target)
                .expect("read")
                .contains("Port 2200")
        );
    }

    #[test]
    fn a_file_changed_since_reading_is_not_written() {
        let home = Home::new("changed");
        let path = home.config("Host a\n    HostName x\n");
        let found = find(&home.0, "a", true).expect("found");
        let session = NewSession {
            port: "2222".into(),
            ..found.session.clone()
        };
        let plan =
            super::plan(&found, &super::changes(&found, &session).expect("changes")).expect("plan");
        fs::write(&path, "Host a\n    HostName y\n").expect("write");
        assert_eq!(
            write(&found, &plan, "2026-12-03-120000"),
            Ok(Written::Changed)
        );
        assert_eq!(
            fs::read_to_string(&path).expect("read"),
            "Host a\n    HostName y\n"
        );
    }

    #[test]
    fn only_the_last_five_copies_stay_and_nothing_else_goes() {
        let home = Home::new("prune");
        let path = home.config("Host a\n");
        let dir = home.0.join(".ssh");
        for second in 0..8 {
            fs::write(
                dir.join(format!(".config.lotse-backup-2026-12-03-12000{second}")),
                "x",
            )
            .expect("copy");
        }
        let others = [
            ".config.lotse-backup-1",
            ".config.lotse-backup-2026-12-03-1200",
            "config.lotse-backup-2026-12-03-120000",
            ".config.lotse-backup-2026-12-03-120000.txt",
            ".other.lotse-backup-2026-12-03-120000",
        ];
        for name in others {
            fs::write(dir.join(name), "x").expect("other");
        }
        prune(&path);
        let mut left: Vec<String> = fs::read_dir(&dir)
            .expect("dir")
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        for second in 3..8 {
            assert!(
                left.contains(&format!(".config.lotse-backup-2026-12-03-12000{second}")),
                "{left:?}"
            );
        }
        for second in 0..3 {
            assert!(
                !left.contains(&format!(".config.lotse-backup-2026-12-03-12000{second}")),
                "{left:?}"
            );
        }
        for name in others {
            assert!(left.contains(&name.to_owned()), "{name}");
        }
    }

    #[test]
    fn a_block_is_deleted_without_the_comments_around_it() {
        let home = Home::new("delete");
        home.config(SAMPLE);
        let found = find(&home.0, "web1", true).expect("found");
        let plan = plan_delete(&found).expect("plan");
        let wanted = SAMPLE.replace(
            "Host web1 # main\n\tHostName 192.0.2.10   # address\n\tUser=admin\n\tPort 2222\n\t# a comment inside\n\tLocalForward localhost:8080 127.0.0.1:80\n",
            "",
        );
        assert_eq!(String::from_utf8(plan.new).expect("text"), wanted);
        assert_eq!(plan.before.len(), 6);
        assert!(wanted.contains("# the web server\n\n# the next one\nHost db1"));
    }

    #[test]
    fn changes_made_again_after_reading_keep_what_others_wrote() {
        let home = Home::new("again");
        let path = home.config("Host a\n    HostName x\n    User u\n");
        let found = find(&home.0, "a", true).expect("found");
        let session = NewSession {
            port: "2222".into(),
            ..found.session.clone()
        };
        let changes = super::changes(&found, &session).expect("changes");
        // Somebody else changes the user meanwhile.
        fs::write(&path, "Host a\n    HostName x\n    User other\n").expect("write");
        let plan = super::plan(&found, &changes).expect("plan");
        assert_eq!(
            write(&found, &plan, "2026-12-03-120000"),
            Ok(Written::Changed)
        );
        let now = find(&home.0, "a", true).expect("found");
        assert!(still_possible(&now, &changes));
        let shown = apply(&now.session, &changes);
        assert_eq!(
            (shown.user.as_str(), shown.port.as_str()),
            ("other", "2222")
        );
        let plan = super::plan(&now, &changes).expect("plan");
        assert_eq!(
            String::from_utf8(plan.new).expect("text"),
            "Host a\n    HostName x\n    User other\n    Port 2222\n"
        );
        // A list that ssh would split is not touched.
        let home = Home::new("jumps");
        home.config("Host a\n    ProxyJump j1, j2\n");
        let found = find(&home.0, "a", true).expect("found");
        assert!(found.is_read_only(Opt::Jump));
        assert_eq!(
            super::changes(&found, &found.session.clone()),
            Ok(Vec::new())
        );
    }

    #[test]
    fn a_last_line_without_an_end_stays_so_when_a_line_goes() {
        let home = Home::new("noend");
        home.config("Host a\n    HostName x\n    Port 22");
        let found = find(&home.0, "a", true).expect("found");
        let new = edited(&found, |s| s.port = String::new());
        assert_eq!(
            String::from_utf8(new).expect("text"),
            "Host a\n    HostName x"
        );
    }

    #[test]
    fn the_question_shows_the_block_only_and_marks_what_differs() {
        let home = Home::new("marks");
        // Many lines after the block: they are neither shown nor compared.
        let tail = "# old\n".repeat(50_000);
        home.config(&format!("Host a\n    HostName x\n    User u\n{tail}"));
        let found = find(&home.0, "a", true).expect("found");
        let session = NewSession {
            host: "y".into(),
            port: "22".into(),
            ..found.session.clone()
        };
        let changes = super::changes(&found, &session).expect("changes");
        let plan = super::plan(&found, &changes).expect("plan");
        let line = |n: usize, t: &str, d: bool| (n, t.to_owned(), d);
        assert_eq!(
            plan.before,
            [
                line(1, "Host a", false),
                line(2, "    HostName x", true),
                line(3, "    User u", false)
            ]
        );
        assert_eq!(
            plan.after,
            [
                line(1, "Host a", false),
                line(2, "    HostName y", true),
                line(3, "    User u", false),
                line(4, "    Port 22", true)
            ]
        );
    }

    #[test]
    fn a_later_block_of_the_same_name_is_named() {
        let home = Home::new("later");
        home.config("Host a\n    HostName x\n\nHost a\n    User late\n");
        let found = find(&home.0, "a", true).expect("found");
        assert_eq!(found.later.len(), 1);
        assert!(found.later[0].ends_with("config:4"), "{:?}", found.later);
        let new = NewSession {
            port: "22".into(),
            ..found.session.clone()
        };
        let plan = super::plan(&found, &super::changes(&found, &new).expect("changes"));
        assert!(plan.expect("plan").warnings[0].contains("config:4"));
        let delete = plan_delete(&found).expect("plan");
        assert!(delete.warnings[0].contains("after this block is deleted"));
    }

    #[test]
    fn links_lead_neither_out_of_ssh_nor_into_lotses_own_files() {
        let home = Home::new("links");
        let ssh = home.0.join(".ssh");
        let own = ssh.join(crate::store::SSH_DIR);
        fs::create_dir_all(&own).expect("dir");
        fs::create_dir_all(ssh.join("conf.d")).expect("dir");
        fs::write(own.join("s.conf"), "Host s\n    HostName s.example.org\n").expect("write");
        symlink(own.join("s.conf"), ssh.join("conf.d/s")).expect("link");
        let outside = home.0.join("elsewhere");
        fs::write(&outside, "Host o\n    HostName o.example.org\n").expect("write");
        symlink(&outside, ssh.join("conf.d/o")).expect("link");
        fs::write(ssh.join("inside"), "Host i\n    HostName i.example.org\n").expect("write");
        symlink(ssh.join("inside"), ssh.join("conf.d/i")).expect("link");
        home.config("Include conf.d/*\n");
        for (alias, lock) in [
            ("s", Some(Lock::Foreign)),
            ("o", Some(Lock::Foreign)),
            ("i", None),
        ] {
            assert_eq!(
                find(&home.0, alias, true).expect("found").lock,
                lock,
                "{alias}"
            );
        }
    }

    #[test]
    fn a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile() {
        let home = Home::new("proxy");
        let path = home.config("Host a\n    HostName x\n");
        let found = find(&home.0, "a", true).expect("found");
        let mut session = found.session.clone();
        session.ssh.jump = "j1".into();
        let changes = super::changes(&found, &session).expect("changes");
        fs::write(&path, "Host a\n    HostName x\n    ProxyCommand nc %h %p\n").expect("write");
        let now = find(&home.0, "a", true).expect("found");
        assert!(!still_possible(&now, &changes));
    }

    #[test]
    fn values_from_other_lines_are_named() {
        let home = Home::new("elsewhere");
        home.config(
            "Host web*\n    User early\n\nHost web1\n    User own\n    Port 2222\n\nHost *\n    Port 22\n    ServerAliveInterval 30\n\nMatch host web1\n    ForwardAgent yes\n\nHost web1\n    ProxyJump bastion\n",
        );
        let found = find(&home.0, "web1", true).expect("found");
        assert_eq!(found.later.len(), 1);
        let shown = found.elsewhere();
        // User before the block counts; Port after it not, as the block
        // sets it.
        let keys: Vec<(&str, bool)> = shown.iter().map(|(k, _, b)| (k.as_str(), *b)).collect();
        assert_eq!(
            keys,
            [
                ("user", true),
                ("serveraliveinterval", false),
                ("forwardagent", false),
                ("proxyjump", false)
            ],
            "{shown:?}"
        );
        assert!(shown[0].1.ends_with("config:2"), "{shown:?}");
        assert!(shown[1].1.ends_with("config:10"), "{shown:?}");
        // A line after an Include belongs to where it stands, not to the
        // block of the included file.
        let split = Home::new("split");
        fs::create_dir_all(split.0.join(".ssh/hosts")).expect("dir");
        fs::write(split.0.join(".ssh/hosts/web"), "Host web1\n    User own\n").expect("write");
        split.config("Host web*\n    Port 2200\nInclude ~/.ssh/hosts/*\nServerAliveInterval 30\n");
        let found = find(&split.0, "web1", true).expect("found");
        let keys: Vec<(String, bool)> = found
            .elsewhere()
            .into_iter()
            .map(|(k, _, overrides)| (k, overrides))
            .collect();
        // Port before the block, which does not set it: taken along by ssh
        // only, as the later one.
        assert_eq!(
            keys,
            [
                ("port".to_owned(), false),
                ("serveraliveinterval".to_owned(), false)
            ]
        );
        let alone = Home::new("alone");
        alone.config("Host web1\n    User own\n");
        assert!(
            find(&alone.0, "web1", true)
                .expect("found")
                .elsewhere()
                .is_empty()
        );
    }

    #[test]
    fn an_earlier_value_is_named_before_writing() {
        let home = Home::new("earlier");
        home.config(SAMPLE);
        let found = find(&home.0, "web1", true).expect("found");
        let session = NewSession {
            ssh: SshOptions {
                keepalive: "60".into(),
                ..found.session.ssh.clone()
            },
            ..found.session.clone()
        };
        let plan =
            super::plan(&found, &super::changes(&found, &session).expect("changes")).expect("plan");
        assert_eq!(plan.warnings.len(), 1, "{:?}", plan.warnings);
        assert!(plan.warnings[0].contains("config:3"), "{:?}", plan.warnings);
    }
}

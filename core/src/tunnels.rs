// SPDX-License-Identifier: GPL-3.0-or-later
//! Port forwardings on a shared ssh connection, and the ones that the user saved
//! for a session in ~/.config/lotse/tunnels.toml, which Lotse manages itself.

use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Table};

use crate::document::{self, Lines, Step};
use crate::i18n::gettext;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A port of this computer leads to a host as seen from the server.
    Local,
    /// A port of the server leads to a host as seen from this computer.
    Remote,
    /// A port of this computer is a SOCKS proxy through the server.
    Dynamic,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Local, Self::Remote, Self::Dynamic];

    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Remote => "remote",
            Self::Dynamic => "dynamic",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The option of ssh.
    pub fn flag(self) -> &'static str {
        match self {
            Self::Local => "-L",
            Self::Remote => "-R",
            Self::Dynamic => "-D",
        }
    }

    /// For people, with the option of ssh.
    pub fn label(self) -> String {
        match self {
            Self::Local => gettext("Local (-L)"),
            Self::Remote => gettext("Remote (-R)"),
            Self::Dynamic => gettext("Dynamic/SOCKS (-D)"),
        }
    }
}

/// One forwarding. It listens on the loopback address of its side, unless the
/// user turned on that it listens on all addresses.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tunnel {
    pub kind: Kind,
    pub listen: u16,
    /// Host and port that the tunnel leads to; none for a dynamic one.
    pub target: Option<(String, u16)>,
    /// Listens on all addresses of its side, so that other computers of the
    /// network can use it.
    pub bind_all: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Not a port from 1 to 65535.
    ListenPort,
    /// Not `host:port`.
    Target,
    /// Not a host name or an address.
    Host,
    /// Not a port from 1 to 65535.
    Port,
}

/// What is worth saying about a port that was typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortNote {
    /// Not a number from 1 to 65535: it cannot be saved.
    Wrong,
    /// Below 1024: only a program with the rights for it may listen there.
    Privileged,
}

/// Ports below this one need rights to listen on.
pub const FIRST_FREE_PORT: u16 = 1024;

fn port(text: &str) -> Option<u16> {
    let digits = !text.is_empty() && text.len() <= 5 && text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|port| digits && *port != 0)
}

/// What to say about a port as it was typed; `None` if nothing.
pub fn port_note(text: &str) -> Option<PortNote> {
    match port(text.trim()) {
        None => Some(PortNote::Wrong),
        Some(port) if port < FIRST_FREE_PORT => Some(PortNote::Privileged),
        Some(_) => None,
    }
}

/// A host name or an IPv4 address, or an IPv6 address in brackets. Nothing that
/// ssh could read as more than one field of a forwarding.
fn is_host(text: &str) -> bool {
    let name = |text: &str| {
        !text.is_empty()
            && text.len() <= 253
            && !text.starts_with(['-', '.'])
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    };
    match text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        Some(inner) => {
            inner.contains(':')
                && inner.len() <= 45
                && inner
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() || matches!(b, b':' | b'.'))
        }
        None => name(text),
    }
}

/// A host as it is typed into a field of its own: an IPv6 address may come
/// without its brackets.
fn host_of_field(text: &str) -> String {
    let text = text.trim();
    if text.contains(':') && !text.starts_with('[') {
        format!("[{text}]")
    } else {
        text.to_owned()
    }
}

impl Tunnel {
    /// From what the user typed: the port to listen on, and `host:port` or
    /// `[v6]:port` for where it leads. A dynamic tunnel takes no target.
    pub fn parse(kind: Kind, listen: &str, target: &str) -> Result<Self, Problem> {
        let listen = port(listen.trim()).ok_or(Problem::ListenPort)?;
        let target = match kind {
            Kind::Dynamic => None,
            Kind::Local | Kind::Remote => {
                let (host, to) = target.trim().rsplit_once(':').ok_or(Problem::Target)?;
                let to = port(to).ok_or(Problem::Target)?;
                if !is_host(host) {
                    return Err(Problem::Target);
                }
                Some((host.to_owned(), to))
            }
        };
        Ok(Self {
            kind,
            listen,
            target,
            bind_all: false,
        })
    }

    /// From the fields of the dialog: host and port of the target each in a
    /// field of its own. The first field that is wrong counts.
    pub fn from_fields(kind: Kind, listen: &str, host: &str, to: &str) -> Result<Self, Problem> {
        let listen = port(listen.trim()).ok_or(Problem::ListenPort)?;
        let target = match kind {
            Kind::Dynamic => None,
            Kind::Local | Kind::Remote => {
                let host = host_of_field(host);
                if !is_host(&host) {
                    return Err(Problem::Host);
                }
                Some((host, port(to.trim()).ok_or(Problem::Port)?))
            }
        };
        Ok(Self {
            kind,
            listen,
            target,
            bind_all: false,
        })
    }

    /// The same, listening on all addresses or on the loopback address.
    pub fn with_bind_all(mut self, bind_all: bool) -> Self {
        self.bind_all = bind_all;
        self
    }

    /// Whether this is one that `parse` could have made. For what was read from
    /// a file.
    pub(crate) fn is_valid(&self) -> bool {
        let target = match (&self.target, self.kind) {
            (None, Kind::Dynamic) => true,
            (Some((host, port)), Kind::Local | Kind::Remote) => is_host(host) && *port != 0,
            _ => false,
        };
        self.listen != 0 && target
    }

    /// The forwarding as ssh takes it, with the address to listen on in front.
    pub fn spec(&self) -> String {
        let bind = if self.bind_all { "*" } else { "localhost" };
        match &self.target {
            Some((host, port)) => format!("{bind}:{}:{host}:{port}", self.listen),
            None => format!("{bind}:{}", self.listen),
        }
    }

    /// The option of ssh for the command line, as the user may copy it: the
    /// address to listen on only where it is not the usual one, quoted for
    /// the shell.
    pub fn option(&self) -> String {
        let rest = match &self.target {
            Some((host, port)) => format!("{}:{host}:{port}", self.listen),
            None => self.listen.to_string(),
        };
        if self.bind_all {
            format!("{} '*:{rest}'", self.kind.flag())
        } else {
            format!("{} {rest}", self.kind.flag())
        }
    }

    /// `host:port` of where it leads, for showing and for the field.
    pub fn target_text(&self) -> String {
        match &self.target {
            Some((host, port)) => format!("{host}:{port}"),
            None => String::new(),
        }
    }

    /// The host of the target as it goes into a field of its own.
    pub fn target_host_field(&self) -> String {
        let host = self.target.as_ref().map(|(host, _)| host.as_str());
        let host = host.unwrap_or_default();
        host.strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .unwrap_or(host)
            .to_owned()
    }

    /// Where it listens, for people.
    pub fn listen_text(&self) -> String {
        if self.bind_all {
            format!("*:{}", self.listen)
        } else {
            format!("localhost:{}", self.listen)
        }
    }

    /// The way of the data in one line, in the order in which the stations
    /// pass it on: from where it is listened to where it leads. `server` is
    /// the session, `jumps` the jump hosts on the way to it.
    pub fn way(&self, server: &str, jumps: &[String]) -> String {
        let mut stations = Vec::new();
        match self.kind {
            Kind::Local | Kind::Dynamic => {
                stations.push(self.listen_text());
                stations.extend(jumps.iter().cloned());
                stations.push(server.to_owned());
                stations.push(match self.kind {
                    Kind::Dynamic => gettext("any host"),
                    _ => self.target_text(),
                });
            }
            Kind::Remote => {
                stations.push(format!("{server} ({})", self.listen_text()));
                stations.extend(jumps.iter().rev().cloned());
                stations.push(gettext("this computer"));
                stations.push(self.target_text());
            }
        }
        crate::chain::arrows(&stations)
    }

    /// One sentence on how the tunnel is used once it runs.
    pub fn usage(&self, server: &str) -> String {
        let address = format!("localhost:{}", self.listen);
        let text = match (self.kind, &self.target) {
            (Kind::Dynamic, _) => gettext(
                "Set {address} as the SOCKS proxy (SOCKS5) of the browser, or use curl --socks5-hostname {address}.",
            ),
            (Kind::Remote, _) => {
                gettext("Programs on {server} reach {target} at localhost:{listen} there.")
            }
            (Kind::Local, Some((_, port))) => match port {
                80 | 3000 | 5000 | 8000 | 8008 | 8080 | 8888 => {
                    gettext("Open http://{address} in the browser.")
                }
                443 | 8443 => gettext("Open https://{address} in the browser."),
                22 => gettext("Connect with ssh -p {listen} localhost."),
                3389 => gettext("Connect an RDP session to {address}."),
                _ => gettext(
                    "Connect the program to {address}, as if {target} ran on this computer.",
                ),
            },
            (Kind::Local, None) => String::new(),
        };
        text.replace("{address}", &address)
            .replace("{listen}", &self.listen.to_string())
            .replace("{server}", server)
            .replace("{target}", &self.target_text())
    }

    /// Two tunnels cannot listen on the same port of the same side.
    pub fn collides(&self, other: &Self) -> bool {
        let side = |kind| matches!(kind, Kind::Remote);
        self.listen == other.listen && side(self.kind) == side(other.kind)
    }
}

/// The inodes of the sockets that listen on a port, from the text of
/// /proc/net/tcp or /proc/net/tcp6 of Linux.
pub fn listening_inodes(table: &str, port: u16) -> Vec<u64> {
    const LISTEN: &str = "0A";
    table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let local = fields.get(1)?;
            let (_, hex) = local.rsplit_once(':')?;
            let listening = *fields.get(3)? == LISTEN;
            let same = u16::from_str_radix(hex, 16).ok()? == port;
            (listening && same).then(|| fields.get(9)?.parse().ok())?
        })
        .filter(|inode| *inode != 0)
        .collect()
}

/// For people, when the connection for tunnels could not be made: what went
/// wrong and at which station. `stations` are the jump hosts and then the
/// session; `levels` their LogLevels as for `chain::explain`.
pub fn login_failure(stations: &[String], said: &str, levels: &[Option<String>]) -> String {
    let name = stations.last().map(String::as_str).unwrap_or_default();
    if stations.len() > 1 {
        if let Some(text) = crate::chain::explain(stations, said, None, levels) {
            return text;
        }
    }
    let host_key = [
        "Host key verification failed",
        "REMOTE HOST IDENTIFICATION HAS CHANGED",
    ];
    let text = if host_key.iter().any(|text| said.contains(text)) {
        gettext("The host key of {name} was not accepted.")
    } else {
        match crate::gateway::login_failure(said) {
            Some(crate::gateway::Failure::Refused) => {
                gettext("The SSH session {name} refused the login.")
            }
            Some(crate::gateway::Failure::Unreachable) => {
                gettext("The SSH session {name} cannot be reached.")
            }
            _ => {
                let last = said.lines().map(str::trim).rfind(|line| !line.is_empty());
                let said = crate::remote::display(last.unwrap_or_default().as_bytes());
                return gettext("The connection to {name} failed: {said}")
                    .replace("{name}", name)
                    .replace("{said}", &said);
            }
        }
    };
    text.replace("{name}", name)
}

/// The longest name of a tunnel.
pub const MAX_NAME: usize = 100;

/// One line, not too long.
pub fn name_ok(name: &str) -> bool {
    name.chars().count() <= MAX_NAME && !name.contains(char::is_control)
}

/// A tunnel that is kept for a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    /// The alias of the session.
    pub session: String,
    pub tunnel: Tunnel,
    /// What the user called it; empty for none, then its way stands for it.
    pub name: String,
    /// Started with every connection of the session. Off unless the user turned
    /// it on for this very tunnel.
    pub auto: bool,
    /// Started when Lotse starts, without a tab. Off unless the user turned it
    /// on for this very tunnel.
    pub on_start: bool,
}

impl Saved {
    /// Without a name, and starting only when asked.
    pub fn new(session: &str, tunnel: Tunnel) -> Self {
        Self {
            session: session.to_owned(),
            tunnel,
            name: String::new(),
            auto: false,
            on_start: false,
        }
    }

    /// The same tunnel of the same session.
    pub fn is(&self, session: &str, tunnel: &Tunnel) -> bool {
        self.session == session && self.tunnel == *tunnel
    }
}

pub(crate) fn file(config_dir: &Path) -> PathBuf {
    config_dir.join("lotse/tunnels.toml")
}

const MAX_SAVED: usize = 1000;

/// Keys as they are written in the file.
const SESSION: &str = "session";
const NAME: &str = "name";
const KIND: &str = "kind";
const LISTEN: &str = "listen";
const HOST: &str = "host";
const PORT: &str = "port";
const BIND_ALL: &str = "bind-all";
const AUTO: &str = "auto";
const ON_START: &str = "on-start";

/// What a file holds: the tunnels, and what was left out, with the line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Loaded {
    pub saved: Vec<Saved>,
    pub problems: Vec<String>,
}

/// A change of one saved tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The tunnel as it is in the file; if it is not there, `keep` is added.
    pub session: String,
    pub tunnel: Tunnel,
    /// What it becomes, in its place; `None` forgets it.
    pub keep: Option<Saved>,
}

impl Change {
    /// Keeps a tunnel as it is given, or adds it.
    pub fn put(saved: Saved) -> Self {
        Self {
            session: saved.session.clone(),
            tunnel: saved.tunnel.clone(),
            keep: Some(saved),
        }
    }

    /// Forgets a tunnel.
    pub fn forget(session: &str, tunnel: &Tunnel) -> Self {
        Self {
            session: session.to_owned(),
            tunnel: tunnel.clone(),
            keep: None,
        }
    }
}

/// What an entry says, before it is checked.
struct Fields<'a> {
    session: Option<&'a str>,
    kind: Option<&'a str>,
    listen: Option<i64>,
    host: Option<&'a str>,
    port: Option<i64>,
    bind_all: Option<bool>,
}

/// An entry as far as it is valid. The same rules for what is read and for
/// what is looked up to be changed.
fn entry(fields: Fields) -> Option<(String, Tunnel)> {
    let number = |value: Option<i64>| value.and_then(|n| u16::try_from(n).ok());
    let session = fields.session?;
    let tunnel = Tunnel {
        kind: fields.kind.and_then(Kind::from_name)?,
        listen: number(fields.listen)?,
        target: match (fields.host, number(fields.port)) {
            (Some(host), Some(port)) => Some((host.to_owned(), port)),
            _ => None,
        },
        // Only a plain `true` turns it on.
        bind_all: fields.bind_all == Some(true),
    };
    let plain = !session.is_empty() && !session.contains(char::is_control);
    (tunnel.is_valid() && plain).then(|| (session.to_owned(), tunnel))
}

fn fields_of<'a>(
    text: impl Fn(&str) -> Option<&'a str>,
    number: impl Fn(&str) -> Option<i64>,
    flag: impl Fn(&str) -> Option<bool>,
) -> Fields<'a> {
    Fields {
        session: text(SESSION),
        kind: text(KIND),
        listen: number(LISTEN),
        host: text(HOST),
        port: number(PORT),
        bind_all: flag(BIND_ALL),
    }
}

fn entry_of(table: &Table) -> Option<(String, Tunnel)> {
    entry(fields_of(
        |key| table.get(key).and_then(Item::as_str),
        |key| table.get(key).and_then(Item::as_integer),
        |key| table.get(key).and_then(Item::as_bool),
    ))
}

/// A missing file yields none. Entries that are not valid are left out. A file
/// that cannot be read or parsed is an error, so that it is not overwritten.
/// Blocking.
pub fn load(config_dir: &Path) -> Result<Vec<Saved>, String> {
    load_all(config_dir).map(|loaded| loaded.saved)
}

/// The same, and what was left out with its line. Blocking.
pub fn load_all(config_dir: &Path) -> Result<Loaded, String> {
    let path = file(config_dir);
    match document::read(&path).map_err(|p| p.to_string())? {
        Some(text) => read(&path, &text),
        None => Ok(Loaded::default()),
    }
}

fn read(path: &Path, text: &str) -> Result<Loaded, String> {
    let table = document::parse(path, text).map_err(|p| p.to_string())?;
    let lines = Lines::new(text);
    let mut loaded = Loaded::default();
    let mut note = |steps: &[Step], text: &str| {
        let problem = document::Problem::new(path, lines.line(steps), text);
        loaded.problems.push(problem.to_string());
    };
    let entries = match table.get("tunnel") {
        None => return Ok(loaded),
        Some(value) => match value.as_array() {
            Some(entries) => entries,
            None => {
                note(&[Step::Key("tunnel")], &not_a_list());
                return Ok(loaded);
            }
        },
    };
    let mut saved: Vec<Saved> = Vec::new();
    for (index, value) in entries.iter().enumerate() {
        let here = [Step::Key("tunnel"), Step::At(index)];
        if index >= MAX_SAVED {
            note(&here, &gettext("too many tunnels; the rest is not read"));
            break;
        }
        let text = |key: &str| value.get(key).and_then(|v| v.as_str());
        let flag = |key: &str| value.get(key).and_then(|v| v.as_bool());
        let found = entry(fields_of(
            text,
            |key| value.get(key).and_then(|v| v.as_integer()),
            flag,
        ));
        let Some((session, tunnel)) = found else {
            note(&here, &gettext("this tunnel is not valid and is left out"));
            continue;
        };
        if saved.iter().any(|s| s.is(&session, &tunnel)) {
            note(&here, &gettext("this tunnel is there twice"));
            continue;
        }
        let name = text(NAME).unwrap_or_default();
        let name = if name_ok(name) {
            name.to_owned()
        } else {
            note(&here, &gettext("the name of this tunnel is left out"));
            String::new()
        };
        saved.push(Saved {
            session,
            tunnel,
            name,
            // Only a plain `true` turns them on.
            auto: flag(AUTO) == Some(true),
            on_start: flag(ON_START) == Some(true),
        });
    }
    loaded.saved = saved;
    Ok(loaded)
}

const HEADER: &str = "# Tunnels that Lotse keeps for sessions. Change them here or in the program;\n# comments stay. The format is described in docs/FORMATS.md.\n";

/// What stands in front of the first entry and belongs to the file, not to
/// that entry: everything up to the last empty line.
fn file_comment(prefix: &str) -> &str {
    let unix = prefix.rfind("\n\n").map(|end| end + 2);
    let dos = prefix.rfind("\n\r\n").map(|end| end + 3);
    &prefix[..unix.max(dos).unwrap_or(0)]
}

fn not_a_list() -> String {
    gettext("\"tunnel\" must be a list of tables ([[tunnel]])")
}

/// Writes a tunnel into its entry: keys that say the same stay as they are
/// written, with their comments; keys that are not needed any more go.
fn write_into(table: &mut Table, saved: &Saved) {
    let tunnel = &saved.tunnel;
    document::set(table, SESSION, saved.session.as_str());
    if saved.name.is_empty() {
        table.remove(NAME);
    } else {
        document::set(table, NAME, saved.name.as_str());
    }
    document::set(table, KIND, tunnel.kind.name());
    document::set(table, LISTEN, i64::from(tunnel.listen));
    match &tunnel.target {
        Some((host, port)) => {
            document::set(table, HOST, host.as_str());
            document::set(table, PORT, i64::from(*port));
        }
        None => {
            table.remove(HOST);
            table.remove(PORT);
        }
    }
    for (key, on) in [
        (BIND_ALL, tunnel.bind_all),
        (AUTO, saved.auto),
        (ON_START, saved.on_start),
    ] {
        if on {
            document::set(table, key, true);
        } else {
            table.remove(key);
        }
    }
}

fn apply(document: &mut DocumentMut, changes: &[Change]) -> Result<(), String> {
    if document
        .get("tunnel")
        .is_some_and(|item| !item.is_array_of_tables())
    {
        return Err(not_a_list());
    }
    for change in changes {
        let same = |table: &Table, session: &str, tunnel: &Tunnel| {
            entry_of(table).is_some_and(|(s, t)| s == session && t == *tunnel)
        };
        let mut orphan = String::new();
        let list = document
            .entry("tunnel")
            .or_insert(Item::ArrayOfTables(toml_edit::ArrayOfTables::new()))
            .as_array_of_tables_mut()
            .ok_or_else(not_a_list)?;
        let places: Vec<usize> = (0..list.len())
            .filter(|index| {
                matches!(list.get(*index), Some(table) if same(table, &change.session, &change.tunnel))
            })
            .collect();
        match &change.keep {
            Some(saved) => {
                let taken = (0..list.len()).find(|index| {
                    matches!(list.get(*index), Some(table) if same(table, &saved.session, &saved.tunnel))
                });
                // The first of them counts when the file is read.
                let place = match (places.first(), taken) {
                    (Some(old), Some(other)) if *old != other => {
                        return Err(gettext("This tunnel is kept already."));
                    }
                    (Some(old), _) => Some(*old),
                    (None, taken) => taken,
                };
                if let Some(table) = place.and_then(|place| list.get_mut(place)) {
                    write_into(table, saved);
                    continue;
                }
                // More than are read would be written and then not be there.
                if list.len() >= MAX_SAVED {
                    return Err(gettext("there are too many tunnels in the file already"));
                }
                let mut table = Table::new();
                write_into(&mut table, saved);
                list.push(table);
            }
            None => {
                for place in places.into_iter().rev() {
                    // The comment of the file stands in front of the first entry.
                    let kept = (place == 0)
                        .then(|| list.get(0))
                        .flatten()
                        .and_then(|table| table.decor().prefix())
                        .and_then(|prefix| prefix.as_str())
                        .map(|prefix| file_comment(prefix).to_owned())
                        .unwrap_or_default();
                    list.remove(place);
                    if kept.is_empty() {
                        continue;
                    }
                    match list.get_mut(0) {
                        Some(next) => {
                            let own = next.decor().prefix().and_then(|p| p.as_str());
                            let own = own.unwrap_or_default().trim_start_matches(['\n', '\r']);
                            let prefix = format!("{kept}{own}");
                            next.decor_mut().set_prefix(prefix);
                        }
                        None => orphan = kept,
                    }
                }
            }
        }
        // No entry is left to carry the comment of the file.
        if !orphan.is_empty() {
            let rest = document.trailing().as_str().unwrap_or_default();
            let trailing = format!("{orphan}{rest}");
            document.set_trailing(trailing);
        }
    }
    // An empty list would be written as nothing anyway.
    let empty = document
        .get("tunnel")
        .and_then(Item::as_array_of_tables)
        .is_some_and(toml_edit::ArrayOfTables::is_empty);
    if empty {
        document.remove("tunnel");
    }
    Ok(())
}

/// Applies changes to the file as it is now and returns what it holds then.
/// Everything else in it stays as it is. Blocking.
pub fn change(config_dir: &Path, changes: &[Change]) -> Result<Loaded, String> {
    let path = file(config_dir);
    let edit = |document: &mut DocumentMut| apply(document, changes);
    let text = document::update(&path, false, HEADER, edit).map_err(|p| p.to_string())?;
    read(&path, &text)
}

/// Lets the tunnels of a session follow it to a new name, or forgets them with
/// it. Blocking.
pub fn follow(config_dir: &Path, old: &str, new: Option<&str>) -> Result<(), String> {
    let path = file(config_dir);
    if !path.exists() {
        return Ok(());
    }
    let Some(new) = new else {
        let saved = load_all(config_dir)?.saved;
        let gone = saved.into_iter().filter(|saved| saved.session == old);
        let changes: Vec<Change> = gone
            .map(|saved| Change::forget(&saved.session, &saved.tunnel))
            .collect();
        return change(config_dir, &changes).map(|_| ());
    };
    let edit = |document: &mut DocumentMut| {
        let list = document
            .get_mut("tunnel")
            .and_then(Item::as_array_of_tables_mut);
        for table in list.into_iter().flat_map(|list| list.iter_mut()) {
            if table.get(SESSION).and_then(Item::as_str) == Some(old) {
                document::set(table, SESSION, new);
            }
        }
        Ok(())
    };
    document::update(&path, false, HEADER, edit)
        .map(|_| ())
        .map_err(|p| p.to_string())
}

/// Makes the valid tunnels of the file these ones: those that are there stay
/// where they are, others are removed or added. Blocking. For the tests: the
/// program changes single tunnels, so that it never removes what it has not
/// seen.
#[cfg(test)]
pub fn save(config_dir: &Path, saved: &[Saved]) -> Result<(), String> {
    let path = file(config_dir);
    let edit = |document: &mut DocumentMut| {
        let mut changes = Vec::new();
        let list = document.get("tunnel").and_then(Item::as_array_of_tables);
        for (session, tunnel) in list.into_iter().flatten().filter_map(entry_of) {
            if !saved.iter().any(|s| s.is(&session, &tunnel)) {
                changes.push(Change::forget(&session, &tunnel));
            }
        }
        changes.extend(saved.iter().cloned().map(Change::put));
        apply(document, &changes)
    };
    document::update(&path, false, HEADER, edit)
        .map(|_| ())
        .map_err(|p| p.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn local(listen: u16, host: &str, port: u16) -> Tunnel {
        Tunnel {
            kind: Kind::Local,
            listen,
            target: Some((host.into(), port)),
            bind_all: false,
        }
    }

    #[test]
    fn what_the_user_types_becomes_a_forwarding_of_ssh() {
        let tunnel = Tunnel::parse(Kind::Local, " 8080 ", " db.internal:5432 ").expect("tunnel");
        assert_eq!(tunnel, local(8080, "db.internal", 5432));
        assert_eq!(tunnel.spec(), "localhost:8080:db.internal:5432");
        assert_eq!(tunnel.target_text(), "db.internal:5432");
        let remote = Tunnel::parse(Kind::Remote, "9000", "[::1]:22").expect("tunnel");
        assert_eq!(remote.spec(), "localhost:9000:[::1]:22");
        assert_eq!((remote.kind.flag(), Kind::Local.flag()), ("-R", "-L"));
        // A dynamic one has no target, whatever stands in the field.
        let dynamic = Tunnel::parse(Kind::Dynamic, "1080", "ignored").expect("tunnel");
        assert_eq!(
            (dynamic.spec().as_str(), dynamic.kind.flag()),
            ("localhost:1080", "-D")
        );
        assert_eq!(dynamic.target_text(), "");
    }

    #[test]
    fn each_kind_has_its_way_option_and_use() {
        let jumps = ["j1".to_owned(), "me@j2:2222".to_owned()];
        let local = Tunnel::from_fields(Kind::Local, "8080", "db-01", "5432").expect("tunnel");
        assert_eq!(local.option(), "-L 8080:db-01:5432");
        assert_eq!(local.spec(), "localhost:8080:db-01:5432");
        assert_eq!(
            local.way("web-01", &jumps),
            "localhost:8080 \u{2192} j1 \u{2192} me@j2:2222 \u{2192} web-01 \u{2192} db-01:5432"
        );
        assert_eq!(
            local.way("web-01", &[]),
            "localhost:8080 \u{2192} web-01 \u{2192} db-01:5432"
        );
        assert_eq!(
            local.usage("web-01"),
            "Connect the program to localhost:8080, as if db-01:5432 ran on this computer."
        );
        let web = Tunnel::from_fields(Kind::Local, "8080", "intranet", "80").expect("tunnel");
        assert_eq!(
            web.usage("web-01"),
            "Open http://localhost:8080 in the browser."
        );
        let remote =
            Tunnel::from_fields(Kind::Remote, "9000", "localhost", "3000").expect("tunnel");
        assert_eq!(remote.option(), "-R 9000:localhost:3000");
        assert_eq!(remote.spec(), "localhost:9000:localhost:3000");
        // From the port on the server back through the jump hosts.
        assert_eq!(
            remote.way("web-01", &jumps),
            "web-01 (localhost:9000) \u{2192} me@j2:2222 \u{2192} j1 \u{2192} this computer \u{2192} localhost:3000"
        );
        assert_eq!(
            remote.usage("web-01"),
            "Programs on web-01 reach localhost:3000 at localhost:9000 there."
        );
        let socks = Tunnel::from_fields(Kind::Dynamic, "1080", "ignored", "x").expect("tunnel");
        assert_eq!((socks.option().as_str(), &socks.target), ("-D 1080", &None));
        assert_eq!(
            socks.way("web-01", &[]),
            "localhost:1080 \u{2192} web-01 \u{2192} any host"
        );
        assert!(
            socks
                .usage("web-01")
                .contains("--socks5-hostname localhost:1080")
        );
        // On all addresses: in the option quoted for the shell.
        let open = local.clone().with_bind_all(true);
        assert_eq!(open.option(), "-L '*:8080:db-01:5432'");
        assert_eq!(open.spec(), "*:8080:db-01:5432");
        assert!(open.way("web-01", &[]).starts_with("*:8080 \u{2192}"));
        assert_eq!(socks.with_bind_all(true).option(), "-D '*:1080'");
        assert_ne!(open, local);
        // Each kind has its own option: -L and -R are not the same.
        let flags: Vec<&str> = Kind::ALL.iter().map(|k| k.flag()).collect();
        assert_eq!(flags, ["-L", "-R", "-D"]);
        let labels: Vec<String> = Kind::ALL.iter().map(|k| k.label()).collect();
        assert_eq!(labels, ["Local (-L)", "Remote (-R)", "Dynamic/SOCKS (-D)"]);
    }

    #[test]
    fn the_listener_of_a_port_is_found() {
        let table = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 4711 1 0 100 0 0 10 0\n   1: 0100007F:1F90 0100007F:D431 01 00000000:00000000 00:00000000 00000000  1000        0 4712 1 0 20 4 30 10 -1\n   2: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 99 1 0 100 0 0 10 0\n";
        assert_eq!(listening_inodes(table, 8080), [4711]);
        assert_eq!(listening_inodes(table, 22), [99]);
        assert!(listening_inodes(table, 1080).is_empty());
        assert!(listening_inodes("", 8080).is_empty());
    }

    #[test]
    fn a_failed_login_names_the_station() {
        let one = ["db".to_owned()];
        assert_eq!(
            login_failure(&one, "me@127.0.0.1: Permission denied (publickey).\n", &[]),
            "The SSH session db refused the login."
        );
        assert_eq!(
            login_failure(
                &one,
                "ssh: connect to host 127.0.0.1 port 3399: Connection refused\n",
                &[]
            ),
            "The SSH session db cannot be reached."
        );
        assert_eq!(
            login_failure(&one, "Host key verification failed.\r\n", &[]),
            "The host key of db was not accepted."
        );
        assert_eq!(
            login_failure(&one, "odd\n\u{1b}[2Jlast words\n", &[]),
            "The connection to db failed: \u{fffd}[2Jlast words"
        );
        // On a way of three stations the one where it broke is named.
        let three = ["c1".to_owned(), "c2".to_owned(), "db".to_owned()];
        let info = Some("info".to_owned());
        let said =
            "Connection closed by UNKNOWN port 65535\nme@c2: Permission denied (publickey).\n";
        let text = login_failure(&three, said, &[info.clone(), info]);
        assert!(text.contains("station 2 of 3 (c2)"), "{text}");
        assert!(text.contains("refused the login"), "{text}");
    }

    #[test]
    fn ports_and_fields_are_checked() {
        for (text, note) in [
            ("8080", None),
            ("1024", None),
            ("65535", None),
            ("1023", Some(PortNote::Privileged)),
            ("80", Some(PortNote::Privileged)),
            ("1", Some(PortNote::Privileged)),
            ("0", Some(PortNote::Wrong)),
            ("65536", Some(PortNote::Wrong)),
            ("", Some(PortNote::Wrong)),
            ("-1", Some(PortNote::Wrong)),
            ("80a", Some(PortNote::Wrong)),
            (" 8080 ", None),
        ] {
            assert_eq!(port_note(text), note, "{text:?}");
        }
        assert_eq!(
            Tunnel::from_fields(Kind::Local, "0", "db", "1"),
            Err(Problem::ListenPort)
        );
        assert_eq!(
            Tunnel::from_fields(Kind::Local, "1", "-oProxyCommand=x", "1"),
            Err(Problem::Host)
        );
        assert_eq!(
            Tunnel::from_fields(Kind::Remote, "1", "db", "70000"),
            Err(Problem::Port)
        );
        // An IPv6 address may be typed without its brackets.
        let v6 = Tunnel::from_fields(Kind::Local, "2222", "::1", "22").expect("tunnel");
        assert_eq!(v6.target_text(), "[::1]:22");
        assert_eq!(v6.target_host_field(), "::1");
        assert!(name_ok("Database of the office") && name_ok(""));
        assert!(!name_ok("a\nb") && !name_ok(&"x".repeat(MAX_NAME + 1)));
    }

    #[test]
    fn names_and_start_are_kept_and_an_edit_stays_in_its_place() {
        let dir = std::env::temp_dir().join(format!("lotse-tun-edit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("lotse")).expect("dir");
        let text = "# Mine.\n\n[[tunnel]]\nsession = 'db'\nkind = 'local'  # the database\nlisten = 5432\nhost = 'db-01'\nport = 5432\n\n[[tunnel]]\nsession = 'web'\nkind = 'dynamic'\nlisten = 1080\n";
        fs::write(file(&dir), text).expect("write");
        let read = || fs::read_to_string(file(&dir)).expect("read");
        let db = local(5432, "db-01", 5432);
        // A name and the start with Lotse: only these lines are new.
        let named = Saved {
            name: "Database".into(),
            on_start: true,
            ..Saved::new("db", db.clone())
        };
        let loaded = change(&dir, &[Change::put(named.clone())]).expect("change");
        assert_eq!(loaded.saved[0], named);
        assert_eq!(
            read(),
            text.replace(
                "port = 5432\n",
                "port = 5432\nname = \"Database\"\non-start = true\n"
            )
        );
        // Changed into a SOCKS proxy on all addresses: in its place, the
        // comment stays, host and port go.
        let socks = Tunnel::parse(Kind::Dynamic, "5432", "")
            .expect("tunnel")
            .with_bind_all(true);
        let edited = Saved {
            tunnel: socks.clone(),
            ..named.clone()
        };
        change(
            &dir,
            &[Change {
                session: "db".into(),
                tunnel: db.clone(),
                keep: Some(edited.clone()),
            }],
        )
        .expect("change");
        assert_eq!(
            read(),
            "# Mine.\n\n[[tunnel]]\nsession = 'db'\nkind = \"dynamic\"  # the database\nlisten = 5432\nname = \"Database\"\non-start = true\nbind-all = true\n\n[[tunnel]]\nsession = 'web'\nkind = 'dynamic'\nlisten = 1080\n"
        );
        let loaded = load(&dir).expect("load");
        assert_eq!(loaded[0], edited);
        assert_eq!(loaded[1].session, "web");
        // An edit into a tunnel that is kept already is refused.
        let web = Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel");
        let clash = Change {
            session: "db".into(),
            tunnel: socks.clone(),
            keep: Some(Saved::new("web", web.clone())),
        };
        let before = read();
        assert!(change(&dir, &[clash]).is_err());
        assert_eq!(read(), before);
        // A name that is no line is left out with a note; the tunnel stays.
        fs::write(file(&dir), "[[tunnel]]\nsession = 'db'\nname = \"a\\nb\"\nkind = 'dynamic'\nlisten = 1\nbind-all = 'yes'\non-start = 1\n").expect("write");
        let loaded = load_all(&dir).expect("load");
        assert_eq!(loaded.saved.len(), 1);
        assert_eq!(loaded.problems.len(), 1, "{:?}", loaded.problems);
        let one = &loaded.saved[0];
        assert!(one.name.is_empty() && !one.on_start && !one.tunnel.bind_all);
        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn nothing_else_gets_into_the_arguments_of_ssh() {
        for listen in ["", "0", "65536", "-1", "80a", "+80", "8 0", "000080", "1e3"] {
            let parsed = Tunnel::parse(Kind::Dynamic, listen, "");
            assert_eq!(parsed, Err(Problem::ListenPort), "{listen:?}");
        }
        assert!(Tunnel::parse(Kind::Dynamic, "65535", "").is_ok());
        let targets = [
            "",
            "host",
            "host:",
            ":80",
            "host:0",
            "host:99999",
            "-oProxyCommand=x:80",
            "a b:80",
            "a:b:80",
            "host/path:80",
            "h\u{f6}st:80",
            "::1:80",
            "[::1:80",
            "[]:80",
            "[x]:80",
            "[::1]",
            "a\n:80",
            ".host:80",
            "*:80",
        ];
        for target in targets {
            let parsed = Tunnel::parse(Kind::Local, "8080", target);
            assert_eq!(parsed, Err(Problem::Target), "{target:?}");
        }
        for target in [
            "127.0.0.1:80",
            "a_b-c.example:1",
            "[fe80::1]:65535",
            "[::ffff:10.0.0.1]:80",
        ] {
            assert!(
                Tunnel::parse(Kind::Remote, "1", target).is_ok(),
                "{target:?}"
            );
        }
    }

    #[test]
    fn tunnels_collide_on_the_same_port_of_the_same_side() {
        let dynamic = Tunnel::parse(Kind::Dynamic, "8080", "").expect("tunnel");
        let remote = Tunnel::parse(Kind::Remote, "8080", "a:1").expect("tunnel");
        assert!(local(8080, "a", 1).collides(&local(8080, "b", 2)));
        assert!(local(8080, "a", 1).collides(&dynamic));
        assert!(!local(8080, "a", 1).collides(&remote));
        assert!(!local(8080, "a", 1).collides(&local(8081, "a", 1)));
    }

    #[test]
    fn changes_leave_the_rest_of_the_file_alone() {
        let dir = std::env::temp_dir().join(format!("lotse-tun-keep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("lotse")).expect("dir");
        let first = "# My tunnels.\n# Two lines.\n\n# the database\n[[tunnel]]\nsession = 'db'  # prod\nkind = 'local'\nlisten = 5432\nhost = 'localhost'\nport = 5432\n";
        let second = "\n# broken on purpose\n[[tunnel]]\nsession = 'x'\nkind = 'up'\nlisten = 1\n";
        let third = "\n[[tunnel]]\nsession = 'web'\nkind = 'dynamic'\nlisten = 1080\nauto = true # always\n\n[other]\nkey = 1\n";
        let text = format!("{first}{second}{third}");
        fs::write(file(&dir), &text).expect("write");
        let loaded = load_all(&dir).expect("load");
        assert_eq!(loaded.saved.len(), 2);
        let name = file(&dir).display().to_string();
        assert_eq!(loaded.problems.len(), 1);
        assert!(
            loaded.problems[0].starts_with(&format!("{name}:13: ")),
            "{:?}",
            loaded.problems
        );
        let db = local(5432, "localhost", 5432);
        let web = Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel");
        let change = |session: &str, tunnel: &Tunnel, keep: Option<bool>| Change {
            session: session.into(),
            tunnel: tunnel.clone(),
            keep: keep.map(|auto| Saved {
                auto,
                ..Saved::new(session, tunnel.clone())
            }),
        };
        let read = || fs::read_to_string(file(&dir)).expect("read");
        // Turning "auto" on and off touches that line only.
        let after = super::change(&dir, &[change("db", &db, Some(true))]).expect("change");
        assert!(after.saved[0].auto && after.problems.len() == 1);
        assert_eq!(
            read(),
            text.replace("port = 5432\n", "port = 5432\nauto = true\n")
        );
        super::change(&dir, &[change("db", &db, Some(false))]).expect("change");
        assert_eq!(read(), text);
        super::change(&dir, &[change("web", &web, Some(false))]).expect("change");
        assert_eq!(read(), text.replace("auto = true # always\n", ""));
        fs::write(file(&dir), &text).expect("write");
        // A new one goes behind the others of its kind.
        let new = local(8080, "a", 80);
        super::change(&dir, &[change("web", &new, Some(false))]).expect("change");
        let added = "\n[[tunnel]]\nsession = \"web\"\nkind = \"local\"\nlisten = 8080\nhost = \"a\"\nport = 80\n";
        assert_eq!(
            read(),
            text.replace("\n[other]", &format!("{added}\n[other]"))
        );
        // Forgetting the first one keeps the comment of the file, and takes the
        // comment of that entry along.
        fs::write(file(&dir), &text).expect("write");
        super::change(&dir, &[change("db", &db, None)]).expect("change");
        let rest = format!("# My tunnels.\n# Two lines.\n\n{}{third}", &second[1..]);
        assert_eq!(read(), rest);
        // Forgetting all that are valid leaves what is not.
        super::change(&dir, &[change("web", &web, None)]).expect("change");
        assert!(read().contains("# broken on purpose") && read().contains("[other]\nkey = 1\n"));
        assert_eq!(load(&dir), Ok(Vec::new()));
        // The last entry gone: the comment of the file stays.
        let alone = "# Only this.\n\n[[tunnel]]\nsession = 'db'\nkind = 'dynamic'\nlisten = 1\n";
        fs::write(file(&dir), alone).expect("write");
        let one = Tunnel::parse(Kind::Dynamic, "1", "").expect("tunnel");
        super::change(&dir, &[change("db", &one, None)]).expect("change");
        assert_eq!(read(), "# Only this.\n\n");
        // The same with the line ends of Windows.
        let dos = "# Only this.\r\n\r\n# first\r\n[[tunnel]]\r\nsession = 'db'\r\nkind = 'dynamic'\r\nlisten = 1\r\n\r\n[[tunnel]]\r\nsession = 'db'\r\nkind = 'dynamic'\r\nlisten = 2\r\n";
        fs::write(file(&dir), dos).expect("write");
        super::change(&dir, &[change("db", &one, None)]).expect("change");
        let rest = "# Only this.\r\n\r\n[[tunnel]]\r\nsession = 'db'\r\nkind = 'dynamic'\r\nlisten = 2\r\n";
        assert_eq!(read(), rest);
        // A list written in one line is read, but not changed: said, not done.
        let inline = "tunnel = [{ session = 'db', kind = 'dynamic', listen = 1 }]\n";
        fs::write(file(&dir), inline).expect("write");
        assert_eq!(load(&dir).expect("load").len(), 1);
        assert!(super::change(&dir, &[change("db", &one, None)]).is_err());
        assert_eq!(read(), inline);
        // A file that is no list of tunnels, or no TOML, is not touched.
        for broken in ["tunnel = 7\n", "[[tunnel]\n"] {
            fs::write(file(&dir), broken).expect("write");
            let refused = super::change(&dir, &[change("db", &db, Some(true))]);
            assert!(refused.expect_err("refused").starts_with(&name), "{broken}");
            assert_eq!(read(), broken);
        }
        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn saved_tunnels_round_trip_and_bad_entries_are_left_out() {
        let dir = std::env::temp_dir().join(format!("lotse-tun-{}", std::process::id()));
        assert_eq!(load(&dir), Ok(Vec::new()));
        let saved = vec![
            Saved {
                session: "web \"1\" \\ \u{e4}".into(),
                tunnel: local(8080, "127.0.0.1", 80),
                auto: true,
                name: String::new(),
                on_start: false,
            },
            Saved {
                session: "web".into(),
                tunnel: Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel"),
                auto: false,
                name: String::new(),
                on_start: false,
            },
            Saved {
                session: "web".into(),
                tunnel: Tunnel::parse(Kind::Remote, "9000", "[::1]:22").expect("tunnel"),
                auto: false,
                name: String::new(),
                on_start: false,
            },
        ];
        save(&dir, &saved).expect("save");
        assert_eq!(load(&dir), Ok(saved.clone()));
        save(&dir, &[]).expect("save");
        assert_eq!(load(&dir), Ok(Vec::new()));
        // A file that somebody else wrote: only what is valid counts.
        let text = r#"
            [[tunnel]]
            session = "ok"
            kind = "local"
            listen = 8080
            host = "db"
            port = 5432
            auto = "yes"
            [[tunnel]]
            session = "ok"
            kind = "local"
            listen = 8080
            host = "db"
            port = 5432
            [[tunnel]]
            session = "bad host"
            kind = "local"
            listen = 8080
            host = "-oProxyCommand=touch /tmp/x"
            port = 1
            [[tunnel]]
            session = "no target"
            kind = "remote"
            listen = 1
            [[tunnel]]
            session = "target on dynamic"
            kind = "dynamic"
            listen = 1
            host = "a"
            port = 1
            [[tunnel]]
            session = "port"
            kind = "dynamic"
            listen = 70000
            [[tunnel]]
            session = "zero"
            kind = "dynamic"
            listen = 0
            [[tunnel]]
            session = "kind"
            kind = "sideways"
            listen = 1
            [[tunnel]]
            session = ""
            kind = "dynamic"
            listen = 1
            [[tunnel]]
            kind = "dynamic"
            listen = 1
        "#;
        fs::write(file(&dir), text).expect("write");
        let loaded = load(&dir).expect("load");
        assert_eq!(loaded.len(), 1);
        // Starting by itself is off unless the file says a plain true.
        assert!(!loaded[0].auto);
        assert_eq!(
            (loaded[0].session.as_str(), &loaded[0].tunnel),
            ("ok", &local(8080, "db", 5432))
        );
        fs::write(file(&dir), "tunnel = 7").expect("write");
        assert_eq!(load(&dir), Ok(Vec::new()));
        fs::write(file(&dir), "not toml").expect("write");
        assert!(load(&dir).is_err());
        fs::remove_dir_all(&dir).expect("cleanup");
    }
}

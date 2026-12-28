// SPDX-License-Identifier: GPL-3.0-or-later
//! Sessions of Lotse in one file that people can read, to take them to
//! another computer or profile (docs/FORMATS.md, "Exported sessions"): TOML,
//! with each folder and session as a table, the settings of the session
//! dialog and the kept tunnels of SSH sessions. No password is ever in it,
//! and no key: not even the name of a key file, which belongs to this
//! computer.

use std::path::Path;

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};

use crate::extras::{Extras, Icon};
use crate::gateway::Gateway;
use crate::i18n::gettext;
use crate::import::{Candidate, Folder, Parsed};
use crate::manage::{self, Target};
use crate::plain::{Flow, Parity, Serial};
use crate::rdp::proto::{ClipMode, Decode};
use crate::sessions::{self, Host, Node};
use crate::ssh_config_edit;
use crate::store::{Kind, NewSession, SshOptions};
use crate::tunnels::{self, Saved, Tunnel};

/// The first key of the file, with the version of its format.
pub const MARK: &str = "lotse-sessions";
const VERSION: i64 = 1;
/// More sessions than this are not read.
const MAX_SESSIONS: usize = 5000;

pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Ssh => "ssh",
        Kind::Rdp => "rdp",
        Kind::Telnet => "telnet",
        Kind::Serial => "serial",
        Kind::Sftp => "sftp",
        Kind::Ftp => "ftp",
        Kind::Ftps => "ftps",
        Kind::Vnc => "vnc",
    }
}

fn kind_of(name: &str) -> Option<Kind> {
    [
        Kind::Ssh,
        Kind::Rdp,
        Kind::Telnet,
        Kind::Serial,
        Kind::Sftp,
        Kind::Ftp,
        Kind::Ftps,
        Kind::Vnc,
    ]
    .into_iter()
    .find(|kind| kind_name(*kind) == name)
}

/// A session of the tree that can be exported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub target: Target,
    pub name: String,
    pub kind: Kind,
    /// Its folder, "/" between the names.
    pub folder: String,
    /// Why it cannot be exported, if it cannot.
    pub problem: Option<String>,
    /// A host of ~/.ssh/config: exported where the user includes those.
    pub config: bool,
}

/// The sessions and folders of the tree, in its order. Blocking.
pub fn entries(home: &Path, config_dir: &Path) -> (Vec<Entry>, Vec<Vec<String>>) {
    let tree = sessions::load(home, config_dir);
    let mut hosts = Vec::new();
    let mut folders = Vec::new();
    walk(&tree.folders, &mut Vec::new(), &mut hosts, &mut folders);
    // Sessions in no folder come after those in folders, as in the tree.
    let loose = tree
        .ssh_hosts
        .iter()
        .cloned()
        .map(Host::Ssh)
        .chain(tree.rdp_profiles.iter().cloned().map(Host::Rdp))
        .chain(tree.plain.iter().cloned().map(Host::Plain));
    hosts.extend(loose.map(|host| (host, Vec::new())));
    let mut entries: Vec<Entry> = Vec::new();
    for (host, path) in hosts {
        let entry = entry_of(home, &host, &path);
        if !entries.iter().any(|e| e.target == entry.target) {
            entries.push(entry);
        }
    }
    (entries, folders)
}

fn walk(
    nodes: &[Node],
    path: &mut Vec<String>,
    hosts: &mut Vec<(Host, Vec<String>)>,
    folders: &mut Vec<Vec<String>>,
) {
    for node in nodes {
        match node {
            Node::Folder { name, children, .. } => {
                path.push(name.clone());
                folders.push(path.clone());
                walk(children, path, hosts, folders);
                path.pop();
            }
            Node::Host(host) => hosts.push((host.clone(), path.clone())),
        }
    }
}

fn entry_of(home: &Path, host: &Host, path: &[String]) -> Entry {
    let (target, kind) = match host {
        Host::Ssh(h) => (Target::Ssh(h.alias.clone()), Kind::Ssh),
        Host::Rdp(p) => (Target::Rdp(p.id.clone()), Kind::Rdp),
        Host::Plain(p) => (Target::Plain(p.id.clone()), plain_kind(p)),
    };
    let mut entry = Entry {
        target,
        name: host.name().to_owned(),
        kind,
        folder: path.join("/"),
        problem: None,
        config: false,
    };
    if let Target::Ssh(alias) = &entry.target {
        if !manage::is_own(home, alias) {
            entry.config = true;
            entry.problem = match ssh_config_edit::find(home, alias, true) {
                Ok(found) => not_simple(&found),
                Err(reason) => Some(reason),
            };
        }
    }
    entry
}

/// Why a host of ~/.ssh/config is no simple block, which alone is exported
/// (decision 293): one name, no pattern, not in Match, no Include in it.
fn not_simple(found: &ssh_config_edit::Found) -> Option<String> {
    use ssh_config_edit::Lock;
    match found.lock {
        Some(Lock::Patterns | Lock::Names | Lock::Scoped | Lock::Includes | Lock::NotText) => {
            found.lock_reason()
        }
        None | Some(Lock::Off | Lock::Foreign) => None,
    }
}

/// A session and what is said about it.
pub type Named = Vec<(String, String)>;

/// A session chosen for an export, with its saved tunnels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    pub session: NewSession,
    pub tunnels: Vec<Saved>,
}

/// Reads the chosen sessions: those of Lotse, and simple hosts of
/// ~/.ssh/config, without the options of them that Lotse cannot show.
/// Blocking.
pub fn gather(home: &Path, config_dir: &Path, targets: &[Target]) -> (Vec<Chosen>, Named, Named) {
    let kept = tunnels::load(config_dir).unwrap_or_default();
    let (mut chosen, mut left_out, mut changed) = (Vec::new(), Vec::new(), Vec::new());
    for target in targets {
        let name = match target {
            Target::Ssh(n) | Target::Rdp(n) | Target::Plain(n) => n.clone(),
        };
        let read = match target {
            Target::Ssh(alias) if !manage::is_own(home, alias) => {
                manage::read_config_host(home, config_dir, alias, true).and_then(|found| {
                    if let Some(reason) = not_simple(&found) {
                        return Err(reason);
                    }
                    let mut session = found.session.clone();
                    session.name = alias.clone();
                    session.title.clear();
                    // Only the block goes along; ssh takes more for the host.
                    for (option, place, overrides) in found.elsewhere() {
                        let text = if overrides {
                            gettext("{option} as in its block; ssh takes it from {place}")
                        } else {
                            gettext("without {option}, which {place} sets for it")
                        };
                        let text = text.replace("{option}", &option).replace("{place}", &place);
                        changed.push((name.clone(), text));
                    }
                    for (opt, reason) in &found.read_only {
                        let gone = match opt {
                            ssh_config_edit::Opt::Forwards => ssh_config_edit::Change::Forwards {
                                gone: session.ssh.forwards.clone(),
                                new: Vec::new(),
                            },
                            opt => ssh_config_edit::Change::Set(*opt, String::new()),
                        };
                        session = ssh_config_edit::apply(&session, &[gone]);
                        let text = gettext("without {option}: {reason}")
                            .replace("{option}", opt.label())
                            .replace("{reason}", reason);
                        changed.push((name.clone(), text));
                    }
                    Ok(session)
                })
            }
            _ => manage::read(home, config_dir, target),
        };
        match read {
            Ok(session) => {
                let tunnels: Vec<Saved> = match target {
                    Target::Ssh(alias) => kept
                        .iter()
                        .filter(|saved| saved.session == *alias)
                        .cloned()
                        .collect(),
                    _ => Vec::new(),
                };
                chosen.push(Chosen { session, tunnels });
            }
            Err(reason) => left_out.push((name, reason)),
        }
    }
    (chosen, left_out, changed)
}

/// The file of MobaXterm for the chosen sessions and folders. Blocking.
pub fn export_mobaxterm(
    home: &Path,
    config_dir: &Path,
    targets: &[Target],
    folders: &[Vec<String>],
) -> crate::mobaxterm::Exported {
    let (chosen, left_out, changed) = gather(home, config_dir, targets);
    let sessions: Vec<NewSession> = chosen.into_iter().map(|c| c.session).collect();
    let mut exported = crate::mobaxterm::export(&sessions, folders);
    exported.left_out.splice(0..0, left_out);
    exported.changed.splice(0..0, changed);
    exported
}

fn plain_kind(plain: &crate::plain::Plain) -> Kind {
    match &plain.link {
        crate::plain::Link::Telnet { .. } => Kind::Telnet,
        crate::plain::Link::Serial(_) => Kind::Serial,
        crate::plain::Link::Sftp(_) => Kind::Sftp,
        crate::plain::Link::Ftp(ftp) if ftp.secure => Kind::Ftps,
        crate::plain::Link::Ftp(_) => Kind::Ftp,
        crate::plain::Link::Vnc { .. } => Kind::Vnc,
    }
}

/// What an export wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exported {
    pub text: String,
    /// Sessions that are not in the file, with the reason.
    pub left_out: Vec<(String, String)>,
    /// Sessions in the file without something they have here.
    pub changed: Vec<(String, String)>,
}

/// The file of these sessions and folders. Blocking.
pub fn export(
    home: &Path,
    config_dir: &Path,
    targets: &[Target],
    folders: &[Vec<String>],
) -> Exported {
    let (chosen, left_out, changed) = gather(home, config_dir, targets);
    file_of(home, config_dir, &chosen, folders, left_out, changed)
}

/// What the export as a page of HTML wrote.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportedPage {
    pub text: String,
    pub left_out: Named,
    pub changed: Named,
    /// The number of links for MobaXterm on the page.
    pub links: usize,
}

/// The page of HTML for these sessions and folders, with the file of Lotse
/// in it, and links for MobaXterm where `links` (decision 294). Blocking.
pub fn export_page(
    home: &Path,
    config_dir: &Path,
    targets: &[Target],
    folders: &[Vec<String>],
    links: bool,
) -> ExportedPage {
    let (chosen, left_out, changed) = gather(home, config_dir, targets);
    let file = file_of(home, config_dir, &chosen, folders, left_out, changed);
    let sessions: Vec<NewSession> = chosen.into_iter().map(|c| c.session).collect();
    let page = crate::page::write(&file.text, &sessions, folders, links);
    let mut changed = file.changed;
    for (name, what) in page.link_notes {
        let text = gettext("its link for MobaXterm {what}").replace("{what}", &what);
        changed.push((name, text));
    }
    for (name, reason) in page.without_link {
        let text = gettext("no link for MobaXterm: {reason}").replace("{reason}", &reason);
        changed.push((name, text));
    }
    ExportedPage {
        text: page.text,
        left_out: file.left_out,
        changed,
        links: page.links,
    }
}

fn file_of(
    home: &Path,
    config_dir: &Path,
    chosen: &[Chosen],
    folders: &[Vec<String>],
    left_out: Named,
    mut changed: Named,
) -> Exported {
    let tree = sessions::load(home, config_dir);
    let mut document = DocumentMut::new();
    document.insert(MARK, value(VERSION));
    let mut folder_tables = ArrayOfTables::new();
    for path in folders {
        let mut table = Table::new();
        table.insert("path", value(path.join("/")));
        if let Some(icon) = tree.folder_icons.get(path) {
            table.insert("icon", value(icon.name()));
        }
        folder_tables.push(table);
    }
    if !folder_tables.is_empty() {
        document.insert("folder", Item::ArrayOfTables(folder_tables));
    }
    let mut session_tables = ArrayOfTables::new();
    for Chosen { session, tunnels } in chosen {
        let name = session.shown_name().to_owned();
        if !session.ssh.key_file.is_empty() {
            changed.push((name.clone(), gettext("without its key file")));
        }
        if !session.ssh.proxy_command.is_empty() {
            changed.push((name.clone(), gettext("without its ProxyCommand")));
        }
        session_tables.push(table_of(session, tunnels));
    }
    if !session_tables.is_empty() {
        document.insert("session", Item::ArrayOfTables(session_tables));
    }
    let head = "# Sessions of Lotse. No passwords and no keys are in this file.\n# Format: docs/FORMATS.md, \"Exported sessions\".\n";
    Exported {
        text: format!("{head}{document}"),
        left_out,
        changed,
    }
}

fn table_of(session: &NewSession, kept: &[Saved]) -> Table {
    let mut table = Table::new();
    let mut text = |key: &str, text: &str| {
        if !text.is_empty() {
            table.insert(key, value(text));
        }
    };
    text("type", kind_name(session.kind));
    text("name", &session.name);
    // Beside the alias, so that an older Lotse reads the file too.
    text("title", &session.title);
    text("folder", &session.folder);
    let mut table = table;
    if session.favorite {
        table.insert("favorite", value(true));
    }
    let port = session.port.parse::<i64>().ok();
    match session.kind {
        Kind::Serial => {
            let serial = &session.serial;
            table.insert("device", value(serial.device.as_str()));
            table.insert("baud", value(i64::from(serial.baud)));
            table.insert("data-bits", value(i64::from(serial.data_bits)));
            table.insert("parity", value(serial.parity.name()));
            table.insert("stop-bits", value(i64::from(serial.stop_bits)));
            table.insert("flow", value(serial.flow.name()));
        }
        _ => {
            table.insert("host", value(session.host.as_str()));
            if let Some(port) = port {
                table.insert("port", value(port));
            }
            if !session.user.is_empty() {
                table.insert("user", value(session.user.as_str()));
            }
        }
    }
    if session.kind == Kind::Rdp {
        if !session.domain.is_empty() {
            table.insert("domain", value(session.domain.as_str()));
        }
        table.insert("clipboard", value(session.clipboard.name()));
        table.insert("decode", value(session.decode.name()));
        if let Some(on) = session.sign_out {
            table.insert(crate::rdp::profile::SIGN_OUT, value(on));
        }
    }
    if matches!(session.kind, Kind::Rdp | Kind::Vnc) {
        if let Ok(gateway) = session.gateway() {
            Gateway::write(gateway.as_ref(), &mut table);
        }
    }
    if session.kind == Kind::Ssh {
        let ssh = &session.ssh;
        let mut text = |key: &str, text: &str| {
            if !text.is_empty() {
                table.insert(key, value(text));
            }
        };
        text("jump", &ssh.jump);
        text("command", &ssh.command);
        for (key, on) in [
            ("x11", ssh.x11),
            ("agent", ssh.agent),
            ("compression", ssh.compression),
        ] {
            if on {
                table.insert(key, value(true));
            }
        }
        if let Ok(seconds) = ssh.keepalive.parse::<i64>() {
            table.insert("keepalive", value(seconds));
        }
        let forwards = tunnel_tables(ssh.forwards.iter().map(|t| (t, None)));
        if !forwards.is_empty() {
            table.insert("forward", Item::ArrayOfTables(forwards));
        }
        let kept = tunnel_tables(kept.iter().map(|saved| (&saved.tunnel, Some(saved))));
        if !kept.is_empty() {
            table.insert("tunnel", Item::ArrayOfTables(kept));
        }
    }
    let extras = &session.extras;
    for (key, text) in extras.pairs() {
        table.insert(key, value(text));
    }
    if let Some(number) = extras.mobaxterm_icon {
        table.insert(crate::extras::MOBAXTERM_ICON, value(i64::from(number)));
    }
    if extras.follow_folder {
        table.insert("follow-folder", value(true));
    }
    if let Some(load) = extras.server_load {
        table.insert("server-load", value(load));
    }
    table
}

/// Forwardings of the ssh file, or tunnels kept by Lotse with what it keeps
/// of them.
fn tunnel_tables<'a>(
    tunnels: impl Iterator<Item = (&'a Tunnel, Option<&'a Saved>)>,
) -> ArrayOfTables {
    let mut tables = ArrayOfTables::new();
    for (tunnel, kept) in tunnels {
        let mut table = Table::new();
        if let Some(name) = kept
            .map(|saved| saved.name.as_str())
            .filter(|n| !n.is_empty())
        {
            table.insert("name", value(name));
        }
        table.insert("kind", value(tunnel.kind.name()));
        table.insert("listen", value(i64::from(tunnel.listen)));
        if let Some((host, port)) = &tunnel.target {
            table.insert("host", value(host.as_str()));
            table.insert("port", value(i64::from(*port)));
        }
        if tunnel.bind_all {
            table.insert("bind-all", value(true));
        }
        if let Some(saved) = kept {
            table.insert("start", value(saved.auto));
            if saved.on_start {
                table.insert("on-start", value(true));
            }
        }
        tables.push(table);
    }
    tables
}

/// Writes the file for this user alone; the user chose to replace one that
/// is there. Through a new file beside it, so that the old one stays whole
/// until the new one is. Blocking.
pub fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temporary = path.with_file_name(format!(".{name}.{}.new", std::process::id()));
    let written = (|| {
        let mut file = crate::files::create_new(&temporary, crate::files::Access::PRIVATE)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        std::fs::rename(&temporary, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

/// Reads a page of HTML: the file of Lotse on it where it holds one (its
/// links are then not read, decision 294), else the forms of MobaXterm.
pub fn parse_page(bytes: &[u8]) -> Result<Parsed, String> {
    let text = String::from_utf8_lossy(bytes);
    match crate::page::data(&text) {
        Some(found) => {
            let found = std::str::from_utf8(bytes)
                .map_err(|_| gettext("The file is not UTF-8."))
                .and(found)?;
            // The lines named are those of the page, also in an error: the
            // file is read as if it stood where it stands.
            let before = text[..found.start].matches('\n').count();
            let mut parsed = parse(&("\n".repeat(before) + &found.file))?;
            let outside = format!("{}{}", &text[..found.from], &text[found.to..]);
            if outside.contains("mobaxterm:") {
                let note = gettext(
                    "The page holds sessions of Lotse; its links for MobaXterm are not read in addition.",
                );
                parsed.note(1, note);
            }
            Ok(parsed)
        }
        None => Ok(crate::mobaxterm::parse_html(bytes)),
    }
}

/// Reads an exported file. A session that cannot be used is left out and
/// named with its line; the rest is read.
pub fn parse(text: &str) -> Result<Parsed, String> {
    let wrong = || gettext("This is no file of sessions exported by Lotse.");
    let table: toml::Table = text.parse().map_err(|err: toml::de::Error| {
        let before = err.span().and_then(|span| text.get(..span.start));
        let line = before.map_or(0, |before| before.matches('\n').count() + 1);
        let message = gettext("The file cannot be read at line {line}.");
        message.replace("{line}", &line.to_string())
    })?;
    match table.get(MARK).and_then(toml::Value::as_integer) {
        Some(VERSION) => {}
        Some(_) => return Err(gettext("The file was written by a newer Lotse.")),
        None => return Err(wrong()),
    }
    // Where each [[session]] begins, for the report.
    let lines: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let code = line.split('#').next().unwrap_or_default();
            code.split_whitespace().collect::<String>() == "[[session]]"
        })
        .map(|(index, _)| index + 1)
        .collect();
    let mut parsed = Parsed::default();
    let tables = |key: &str| {
        table
            .get(key)
            .and_then(toml::Value::as_array)
            .map(|array| {
                array
                    .iter()
                    .filter_map(toml::Value::as_table)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    for folder in tables("folder") {
        let path = text_of(folder, "path");
        let path: Vec<String> = path
            .split('/')
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect();
        if !path.is_empty() && !parsed.folders.iter().any(|f| f.path == path) {
            let icon = Icon::from_name(&text_of(folder, "icon"));
            parsed.folders.push(Folder { path, icon });
        }
    }
    for (index, session) in tables("session").into_iter().enumerate() {
        let line = lines.get(index).copied().unwrap_or_default();
        if index == MAX_SESSIONS {
            let text = gettext("The file is read up to this session; the rest is left out.");
            parsed.skip(line, text);
            break;
        }
        match candidate(session) {
            Ok(mut candidate) => {
                candidate.line = Some(line);
                parsed.sessions.push(candidate);
            }
            Err(reason) => parsed.skip(line, reason),
        }
    }
    Ok(parsed)
}

fn text_of(table: &toml::Table, key: &str) -> String {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Reads the values of a table; the first key with a value of the wrong
/// type is kept, so that the session is left out with it.
struct Reader<'a> {
    table: &'a toml::Table,
    wrong: Option<String>,
}

impl Reader<'_> {
    fn fail(&mut self, key: &str) {
        if self.wrong.is_none() {
            self.wrong = Some(key.to_owned());
        }
    }

    fn text(&mut self, key: &str) -> String {
        match self.table.get(key) {
            None => String::new(),
            Some(toml::Value::String(text)) => text.clone(),
            Some(_) => {
                self.fail(key);
                String::new()
            }
        }
    }

    /// `None` where the key is missing or not true or false.
    fn optional_flag(&mut self, key: &str) -> Option<bool> {
        match self.table.get(key) {
            None => None,
            Some(toml::Value::Boolean(on)) => Some(*on),
            Some(_) => {
                self.fail(key);
                None
            }
        }
    }

    fn flag(&mut self, key: &str) -> bool {
        match self.table.get(key) {
            None => false,
            Some(toml::Value::Boolean(on)) => *on,
            Some(_) => {
                self.fail(key);
                false
            }
        }
    }

    fn number(&mut self, key: &str) -> Option<i64> {
        match self.table.get(key) {
            None => None,
            Some(toml::Value::Integer(n)) => Some(*n),
            Some(_) => {
                self.fail(key);
                None
            }
        }
    }

    /// A name such as "both" that must be one of a set.
    fn name<T>(&mut self, key: &str, from: impl Fn(&str) -> Option<T>) -> Option<T> {
        let text = self.text(key);
        if text.is_empty() {
            return None;
        }
        let found = from(&text);
        if found.is_none() {
            self.fail(key);
        }
        found
    }

    fn small<T: TryFrom<i64>>(&mut self, key: &str) -> Option<T> {
        let number = self.number(key)?;
        let found = T::try_from(number).ok();
        if found.is_none() {
            self.fail(key);
        }
        found
    }
}

fn candidate(table: &toml::Table) -> Result<Candidate, String> {
    let mut r = Reader { table, wrong: None };
    let kind_text = r.text("type");
    let Some(kind) = kind_of(&kind_text) else {
        let text = gettext("Sessions of type {type} are not imported.");
        return Err(text.replace("{type}", &kind_text.chars().take(20).collect::<String>()));
    };
    // The keys of `Extras` are texts; one of another type is wrong here.
    for key in [
        crate::extras::ICON,
        crate::extras::TERMINAL_FONT,
        crate::extras::TERMINAL_COLORS,
        crate::extras::RECORD_TO,
        crate::extras::COMMENT,
    ] {
        r.text(key);
    }
    r.name(crate::extras::ICON, Icon::from_name);
    r.name(
        crate::extras::TERMINAL_COLORS,
        crate::settings::TerminalColors::from_name,
    );
    let mut extras = Extras::from_table(table);
    extras.follow_folder = r.flag("follow-folder") && kind == Kind::Ssh;
    extras.server_load = r.optional_flag("server-load").filter(|_| kind == Kind::Ssh);
    extras.comment = extras.comment.trim().to_owned();
    let mut session = NewSession {
        kind,
        name: r.text("name"),
        title: if kind == Kind::Ssh {
            r.text("title").trim().to_owned()
        } else {
            String::new()
        },
        host: r.text("host"),
        port: r.number("port").map(|p| p.to_string()).unwrap_or_default(),
        user: r.text("user"),
        domain: r.text("domain"),
        folder: r.text("folder"),
        favorite: r.flag("favorite"),
        extras,
        ..NewSession::default()
    };
    let mut notes = Vec::new();
    let mut way_notes = Vec::new();
    if kind == Kind::Rdp {
        session.clipboard = r.name("clipboard", ClipMode::from_name).unwrap_or_default();
        session.decode = r.name("decode", Decode::from_name).unwrap_or_default();
        session.sign_out = r.optional_flag(crate::rdp::profile::SIGN_OUT);
    }
    if matches!(kind, Kind::Rdp | Kind::Vnc) {
        match Gateway::from_table(r.table) {
            Ok(gateway) => session.gateway = Gateway::stations_of(gateway.as_ref()),
            Err((key, _)) => r.fail(key),
        }
        if let Ok(Some(gateway)) = session.gateway() {
            let text = gettext("Through the SSH gateway {gateway}");
            way_notes.push(text.replace("{gateway}", &gateway.label()));
        }
    }
    if kind == Kind::Serial {
        let defaults = Serial::default();
        session.serial = Serial {
            device: r.text("device"),
            baud: r.small("baud").unwrap_or(defaults.baud),
            data_bits: r.small("data-bits").unwrap_or(defaults.data_bits),
            parity: r
                .name("parity", Parity::from_name)
                .unwrap_or(defaults.parity),
            stop_bits: r.small("stop-bits").unwrap_or(defaults.stop_bits),
            flow: r.name("flow", Flow::from_name).unwrap_or(defaults.flow),
        };
    }
    let mut kept = Vec::new();
    if kind == Kind::Ssh {
        session.ssh = SshOptions {
            jump: r.text("jump"),
            command: r.text("command"),
            x11: r.flag("x11"),
            agent: r.flag("agent"),
            compression: r.flag("compression"),
            keepalive: r
                .number("keepalive")
                .map(|n| n.to_string())
                .unwrap_or_default(),
            forwards: tunnels_of(table, "forward")?
                .into_iter()
                .map(|saved| saved.tunnel)
                .collect(),
            ..SshOptions::default()
        };
        kept = tunnels_of(table, "tunnel")?;
        let stations = crate::chain::split(&session.ssh.jump).len();
        if stations > 0 {
            way_notes
                .push(gettext("Jump hosts: {count}").replace("{count}", &stations.to_string()));
        }
        notes.extend(ssh_notes(&session.ssh, &kept));
    }
    if let Some(key) = r.wrong {
        let text = gettext("The value of \"{field}\" cannot be used.");
        return Err(text.replace("{field}", &key));
    }
    if let Some(field) = session.problem() {
        let text = gettext("The value of \"{field}\" cannot be used.");
        return Err(text.replace("{field}", &crate::import::field_name(Some(field))));
    }
    if !session.extras.record_to.is_empty() {
        let text = gettext("Records every tab into {folder}");
        notes.push(text.replace("{folder}", &session.extras.record_to));
    }
    Ok(Candidate {
        session,
        tunnels: kept,
        notes,
        way_notes,
        ..Candidate::default()
    })
}

/// What an SSH session of a file that someone else wrote would do beyond
/// connecting: the preview names it.
fn ssh_notes(ssh: &SshOptions, kept: &[Saved]) -> Vec<String> {
    let mut notes = Vec::new();
    if !ssh.command.is_empty() {
        notes.push(gettext("Runs at the start: {command}").replace("{command}", &ssh.command));
    }
    if ssh.agent {
        notes.push(gettext("Forwards the SSH agent to the server."));
    }
    if ssh.x11 {
        notes.push(gettext("Forwards X11 to the server."));
    }
    for tunnel in &ssh.forwards {
        notes.push(gettext("Forwarding: {tunnel}").replace("{tunnel}", &describe(tunnel)));
    }
    for saved in kept {
        let text = if saved.auto {
            gettext("Tunnel, started with every connection: {tunnel}")
        } else {
            gettext("Tunnel: {tunnel}")
        };
        notes.push(text.replace("{tunnel}", &describe(&saved.tunnel)));
        if saved.on_start {
            let text = gettext("Tunnel, started with Lotse: {tunnel}");
            notes.push(text.replace("{tunnel}", &describe(&saved.tunnel)));
        }
        if saved.tunnel.bind_all {
            let text = gettext("Tunnel on all addresses, reachable from the network: {tunnel}");
            notes.push(text.replace("{tunnel}", &describe(&saved.tunnel)));
        }
    }
    notes
}

fn describe(tunnel: &Tunnel) -> String {
    match &tunnel.target {
        Some((host, port)) => format!("{} {} → {host}:{port}", tunnel.kind.name(), tunnel.listen),
        None => format!("{} {}", tunnel.kind.name(), tunnel.listen),
    }
}

/// The tunnels of a session in the file. Forwardings of the ssh file
/// (`forward`) listen on the loopback address only and carry nothing else;
/// tunnels kept by Lotse (`tunnel`) also their name and when they start.
fn tunnels_of(table: &toml::Table, key: &str) -> Result<Vec<Saved>, String> {
    let Some(array) = table.get(key).and_then(toml::Value::as_array) else {
        return Ok(Vec::new());
    };
    let kept = key == "tunnel";
    let mut found = Vec::new();
    for item in array {
        let tunnel = item.as_table().and_then(|t| {
            let kind = tunnels::Kind::from_name(t.get("kind")?.as_str()?)?;
            let listen = u16::try_from(t.get("listen")?.as_integer()?).ok()?;
            let target = match (
                t.get("host").and_then(toml::Value::as_str),
                t.get("port").and_then(toml::Value::as_integer),
            ) {
                (Some(host), Some(port)) => Some((host.to_owned(), u16::try_from(port).ok()?)),
                (None, None) => None,
                _ => return None,
            };
            let flag = |key: &str| t.get(key).and_then(toml::Value::as_bool) == Some(true);
            let name = t
                .get("name")
                .and_then(toml::Value::as_str)
                .unwrap_or_default();
            let extras = flag("bind-all") || flag("on-start") || !name.is_empty();
            if (extras && !kept) || !tunnels::name_ok(name) {
                return None;
            }
            let tunnel = Tunnel {
                kind,
                listen,
                target,
                bind_all: flag("bind-all"),
            };
            tunnel.is_valid().then(|| Saved {
                name: name.to_owned(),
                auto: flag("start"),
                on_start: flag("on-start"),
                ..Saved::new("", tunnel)
            })
        });
        found.push(tunnel.ok_or_else(|| gettext("A tunnel of the session cannot be used."))?);
    }
    Ok(found)
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Session tree: hosts from the SSH configuration and RDP profiles, in folders
//! from sessions.toml or from the profile itself.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::iter::Peekable;
use std::path::Path;
use std::str::Chars;

use crate::document::{self, Lines, Step};
use crate::extras::{Extras, Icon};
use crate::i18n::gettext;
use crate::plain::{self, Link, Plain};
use crate::rdp::profile::{self, Profile};
use crate::ssh_config::{self, SshHost, printable};
use crate::store::{self, Placement};

/// Something that a session can be opened to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Host {
    Ssh(SshHost),
    Rdp(Profile),
    /// Telnet, a serial line, or files over SFTP.
    Plain(Plain),
}

impl Host {
    pub fn name(&self) -> &str {
        match self {
            Self::Ssh(host) => host.shown(),
            Self::Rdp(profile) => &profile.name,
            Self::Plain(session) => &session.name,
        }
    }

    /// Identifies the host among all others, for the dots in the tree and the
    /// sessions opened last.
    pub fn key(&self) -> String {
        match self {
            Self::Ssh(host) => host.alias.clone(),
            Self::Rdp(profile) => profile.key(),
            Self::Plain(session) => session.key(),
        }
    }

    /// `user@hostname:port`, leaving out what the configuration does not set.
    pub fn describe(&self) -> String {
        match self {
            Self::Rdp(profile) => profile.label(),
            Self::Plain(session) => session.label(),
            Self::Ssh(host) => {
                let mut text = String::new();
                if let Some(user) = &host.user {
                    text.push_str(user);
                    text.push('@');
                }
                text.push_str(host.hostname.as_deref().unwrap_or(&host.alias));
                if let Some(port) = &host.port {
                    text.push(':');
                    text.push_str(port);
                }
                text
            }
        }
    }

    /// Whether the name or the host name contains the (lower-case) text.
    fn matches(&self, filter: &str) -> bool {
        let address = match self {
            Self::Ssh(host) => host.hostname.as_deref(),
            Self::Rdp(profile) => Some(profile.host.as_str()),
            Self::Plain(session) => match &session.link {
                Link::Telnet { host, .. } | Link::Vnc { host, .. } => Some(host.as_str()),
                Link::Sftp(target) => Some(target.host.as_str()),
                Link::Ftp(ftp) => Some(ftp.host.as_str()),
                Link::Serial(serial) => Some(serial.device.as_str()),
            },
        };
        let also = match self {
            Self::Ssh(host) => host.also.as_slice(),
            Self::Rdp(_) | Self::Plain(_) => &[],
        };
        // The alias as well, where the name shown is another one.
        let alias = match self {
            Self::Ssh(host) => host.alias.as_str(),
            Self::Rdp(_) | Self::Plain(_) => "",
        };
        self.name().to_lowercase().contains(filter)
            || alias.to_lowercase().contains(filter)
            || also.iter().any(|a| a.to_lowercase().contains(filter))
            || address.is_some_and(|a| a.to_lowercase().contains(filter))
            || self.describe().to_lowercase().contains(filter)
    }
}

// The tree is built once per reading, with few folders: a box for every
// host would cost more than the space of the folders.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// `count` is the number of different hosts below the folder.
    Folder {
        name: String,
        children: Vec<Node>,
        count: usize,
    },
    Host(Host),
}

/// The table of sessions.toml for hosts of ~/.ssh/config.
pub const SSH_HOSTS: &str = "ssh-host";

/// The list of sessions.toml with the SSH sessions offered first as jump
/// hosts (GitHub issue 30).
pub const JUMP_HOSTS: &str = "jump-hosts";

/// Folders in a path of a profile beyond this are ignored.
pub(crate) const MAX_DEPTH: usize = 16;

#[derive(Debug, Clone, Default)]
pub struct Tree {
    pub favorites: Vec<Host>,
    /// Aliases of the SSH sessions offered first as jump hosts and SSH
    /// gateways, in the order of sessions.toml.
    pub jump_hosts: Vec<String>,
    pub folders: Vec<Node>,
    /// All hosts from the SSH configuration, whether or not in a folder.
    pub ssh_hosts: Vec<SshHost>,
    pub rdp_profiles: Vec<Profile>,
    /// Telnet, serial and SFTP sessions.
    pub plain: Vec<Plain>,
    /// Aliases of the SSH sessions that Lotse made and may change.
    pub own_ssh: HashSet<String>,
    /// Symbol, terminal look and the like, by the key of the host; only of
    /// those that have any.
    pub extras: HashMap<String, Extras>,
    /// Symbols of folders, by the names that lead to them; only of those
    /// that have one.
    pub folder_icons: HashMap<Vec<String>, Icon>,
    pub problems: Vec<String>,
}

impl Tree {
    /// The session with this key (see `Host::key`), wherever it is.
    pub fn host_by_key(&self, key: &str) -> Option<Host> {
        // A further name of a Host line, as an older version kept it in the
        // recent sessions, means its session.
        let ssh = self.ssh_hosts.iter().find(|h| h.alias == key);
        let ssh = ssh.or_else(|| self.ssh_hosts.iter().find(|h| h.is_named(key)));
        if let Some(host) = ssh {
            return Some(Host::Ssh(host.clone()));
        }
        let rdp = self.rdp_profiles.iter().find(|p| p.key() == key);
        if let Some(profile) = rdp {
            return Some(Host::Rdp(profile.clone()));
        }
        let plain = self.plain.iter().find(|p| p.key() == key)?;
        Some(Host::Plain(plain.clone()))
    }

    /// Hosts and folders matching `filter`: a part of the name, the further
    /// names, the address with user and port, or the comment of the user
    /// (GitHub issue 37), without regard to case.
    pub fn filtered(&self, filter: &str) -> Tree {
        let filter = filter.trim().to_lowercase();
        if filter.is_empty() {
            return self.clone();
        }
        let hit = |host: &Host| {
            host.matches(&filter)
                || self
                    .extras
                    .get(&host.key())
                    .is_some_and(|extras| extras.comment.to_lowercase().contains(&filter))
        };
        Tree {
            favorites: self.favorites.iter().filter(|h| hit(h)).cloned().collect(),
            jump_hosts: self.jump_hosts.clone(),
            folders: filter_nodes(&self.folders, &hit),
            ssh_hosts: self
                .ssh_hosts
                .iter()
                .filter(|h| hit(&Host::Ssh((*h).clone())))
                .cloned()
                .collect(),
            rdp_profiles: self.rdp_profiles.clone(),
            plain: self.plain.clone(),
            own_ssh: self.own_ssh.clone(),
            extras: self.extras.clone(),
            folder_icons: self.folder_icons.clone(),
            problems: self.problems.clone(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.favorites.is_empty() && self.folders.is_empty()
    }

    /// The host that `name` means, by the rules of sessions.toml: an SSH
    /// alias, the name of an RDP profile or `rdp:` and its file name, the name
    /// of another session or its kind and file name, such as `telnet:sw`.
    /// Last, the name of an SSH session that is not one word, which
    /// sessions.toml never uses.
    pub fn host_named(&self, name: &str) -> Option<Host> {
        let hosts: Vec<Host> = self
            .ssh_hosts
            .iter()
            .cloned()
            .map(Host::Ssh)
            .chain(self.rdp_profiles.iter().cloned().map(Host::Rdp))
            .chain(self.plain.iter().cloned().map(Host::Plain))
            .collect();
        let titled = || {
            let mut ssh = self.ssh_hosts.iter();
            let host = ssh.find(|h| !h.title.is_empty() && h.title == name)?;
            Some(Host::Ssh(host.clone()))
        };
        find(&hosts, name).cloned().or_else(titled)
    }

    /// The hosts in the folder at `path` and in its folders, each once, in
    /// the order of the tree. Empty if there is no such folder.
    pub fn hosts_in(&self, path: &[String]) -> Vec<Host> {
        fn collect(nodes: &[Node], seen: &mut HashSet<String>, hosts: &mut Vec<Host>) {
            for node in nodes {
                match node {
                    Node::Host(host) => {
                        if seen.insert(host.key()) {
                            hosts.push(host.clone());
                        }
                    }
                    Node::Folder { children, .. } => collect(children, seen, hosts),
                }
            }
        }
        let mut nodes = self.folders.as_slice();
        for name in path {
            let found = nodes.iter().find_map(|node| match node {
                Node::Folder {
                    name: folder,
                    children,
                    ..
                } if folder == name => Some(children.as_slice()),
                _ => None,
            });
            match found {
                Some(children) => nodes = children,
                None => return Vec::new(),
            }
        }
        if path.is_empty() {
            return Vec::new();
        }
        let mut hosts = Vec::new();
        collect(nodes, &mut HashSet::new(), &mut hosts);
        hosts
    }

    /// The hosts of the SSH configuration that "User sessions" does not hold:
    /// neither made by Lotse nor in a folder (GitHub issue 14).
    pub fn unplaced_ssh_hosts(&self) -> Vec<SshHost> {
        self.ssh_hosts
            .iter()
            .filter(|h| !self.own_ssh.contains(&h.alias))
            .filter(|h| !contains(&self.folders, &Host::Ssh((*h).clone())))
            .cloned()
            .collect()
    }
}

fn filter_nodes(nodes: &[Node], hit: &impl Fn(&Host) -> bool) -> Vec<Node> {
    nodes
        .iter()
        .filter_map(|node| match node {
            Node::Host(host) => hit(host).then(|| node.clone()),
            Node::Folder { name, children, .. } => {
                let children = filter_nodes(children, hit);
                (!children.is_empty()).then(|| Node::Folder {
                    name: name.clone(),
                    count: count(&children),
                    children,
                })
            }
        })
        .collect()
}

/// Orders names as people read them: without regard to case, and numbers by
/// their value, so that "Rack 2" comes before "Rack 10". Names that are equal
/// so are ordered by their characters.
pub fn natural_order(a: &str, b: &str) -> Ordering {
    fn digits(chars: &mut Peekable<Chars>) -> String {
        let mut number = String::new();
        while let Some(digit) = chars.next_if(char::is_ascii_digit) {
            number.push(digit);
        }
        number
    }
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        let order = match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let (m, n) = (digits(&mut x), digits(&mut y));
                let (m, n) = (m.trim_start_matches('0'), n.trim_start_matches('0'));
                m.len().cmp(&n.len()).then_with(|| m.cmp(n))
            }
            (Some(c), Some(d)) => {
                x.next();
                y.next();
                c.to_lowercase().cmp(d.to_lowercase())
            }
        };
        if order != Ordering::Equal {
            return order;
        }
    }
}

/// Puts the folders of `nodes` and of all folders below in the order of
/// their names (GitHub issue 12), before the hosts, which keep their order.
fn sort_folders(nodes: &mut [Node]) {
    nodes.sort_by(|a, b| match (a, b) {
        (Node::Folder { name: x, .. }, Node::Folder { name: y, .. }) => natural_order(x, y),
        (Node::Folder { .. }, Node::Host(_)) => Ordering::Less,
        (Node::Host(_), Node::Folder { .. }) => Ordering::Greater,
        (Node::Host(_), Node::Host(_)) => Ordering::Equal,
    });
    for node in nodes {
        if let Node::Folder { children, .. } = node {
            sort_folders(children);
        }
    }
}

/// Number of different hosts in `nodes`, at any depth.
fn count(nodes: &[Node]) -> usize {
    fn collect(nodes: &[Node], seen: &mut HashSet<String>) {
        for node in nodes {
            match node {
                Node::Host(host) => {
                    seen.insert(host.key());
                }
                Node::Folder { children, .. } => collect(children, seen),
            }
        }
    }
    let mut seen = HashSet::new();
    collect(nodes, &mut seen);
    seen.len()
}

/// Loads both files and builds the tree. Performs blocking file I/O.
pub fn load(home: &Path, config_dir: &Path) -> Tree {
    let mut config = ssh_config::load(&home.join(".ssh"), home);
    let own = store::ssh_placements(home);
    for host in &mut config.hosts {
        if let Some(placement) = own.get(&host.alias) {
            host.title.clone_from(&placement.title);
        }
    }
    let mut problems = config.problems;
    let (rdp_profiles, errors) = profile::load_all(config_dir);
    problems.extend(errors.iter().map(|e| printable(e)));
    let (plain_sessions, errors) = plain::load_all(config_dir);
    problems.extend(errors.iter().map(|e| printable(e)));
    let hosts: Vec<Host> = config
        .hosts
        .iter()
        .cloned()
        .map(Host::Ssh)
        .chain(rdp_profiles.iter().cloned().map(Host::Rdp))
        .chain(plain_sessions.iter().cloned().map(Host::Plain))
        .collect();
    let path = config_dir.join("lotse/sessions.toml");
    let text = match document::read(&path) {
        Ok(text) => text.unwrap_or_default(),
        Err(problem) => {
            problems.push(printable(&problem.to_string()));
            String::new()
        }
    };
    let folders_table = document::parse(&path, &text).unwrap_or_else(|problem| {
        problems.push(printable(&problem.to_string()));
        toml::Table::new()
    });
    let lines = Lines::new(&text);
    let file = path.display().to_string();
    let at = |steps: &[Step]| match lines.line(steps) {
        Some(line) => format!("{file}:{line}"),
        None => file.clone(),
    };
    let mut favorites = Vec::new();
    if let Some(value) = folders_table.get("favorites") {
        let key = Step::Key("favorites");
        match value.as_array() {
            Some(list) => {
                for (index, entry) in list.iter().enumerate() {
                    let place = at(&[key, Step::At(index)]);
                    let Some(alias) = entry.as_str() else {
                        let text = gettext("favorites must be a list of names");
                        problems.push(format!("{place}: {text}"));
                        continue;
                    };
                    match find(&hosts, alias) {
                        Some(host) if favorites.contains(host) => {}
                        Some(host) => favorites.push(host.clone()),
                        None => {
                            let text =
                                gettext("unknown host {host}").replace("{host}", &printable(alias));
                            problems.push(format!("{place}: {text}"));
                        }
                    }
                }
            }
            None => problems.push(format!(
                "{}: {}",
                at(&[key]),
                gettext("favorites must be a list of names")
            )),
        }
    }
    // SSH sessions offered first as jump hosts (GitHub issue 30).
    let mut jump_hosts = Vec::new();
    if let Some(value) = folders_table.get(JUMP_HOSTS) {
        let key = Step::Key(JUMP_HOSTS);
        let wrong = || gettext("jump-hosts must be a list of names of SSH sessions");
        match value.as_array() {
            Some(list) => {
                for (index, entry) in list.iter().enumerate() {
                    let place = at(&[key, Step::At(index)]);
                    match entry.as_str().map(|alias| (alias, find(&hosts, alias))) {
                        Some((_, Some(Host::Ssh(host)))) => {
                            if !jump_hosts.contains(&host.alias) {
                                jump_hosts.push(host.alias.clone());
                            }
                        }
                        Some((alias, _)) => {
                            let text = gettext("unknown SSH session {host}")
                                .replace("{host}", &printable(alias));
                            problems.push(format!("{place}: {text}"));
                        }
                        None => problems.push(format!("{place}: {}", wrong())),
                    }
                }
            }
            None => problems.push(format!("{}: {}", at(&[key]), wrong())),
        }
    }
    let folder_icons = icons_of_folders(&folders_table, &mut Vec::new());
    let mut folders = folders_at(
        &folders_table,
        &hosts,
        &Source {
            file: &file,
            lines: Some(&lines),
        },
        &mut Vec::new(),
        &mut problems,
    );
    // Hosts created here and RDP profiles name their own place.
    let ssh = config.hosts.iter().filter_map(|h| {
        let placement = own.get(&h.alias)?.clone();
        Some((Host::Ssh(h.clone()), placement))
    });
    let rdp = rdp_profiles.iter().map(|p| {
        let placement = Placement {
            title: String::new(),
            folder: p.folder.clone(),
            favorite: p.favorite,
            // Its comment too, for the filter and the tooltip (GitHub
            // issue 40).
            extras: crate::extras::Extras {
                icon: p.icon,
                comment: p.comment.clone(),
                ..crate::extras::Extras::default()
            },
        };
        (Host::Rdp(p.clone()), placement)
    });
    let plain = plain_sessions.iter().map(|p| {
        let placement = Placement {
            title: String::new(),
            folder: p.folder.clone(),
            favorite: p.favorite,
            extras: p.extras.clone(),
        };
        (Host::Plain(p.clone()), placement)
    });
    let mut extras = HashMap::new();
    // Symbol, comment and look of hosts of ~/.ssh/config, which are never
    // written there (decision 291).
    if let Some(value) = folders_table.get(SSH_HOSTS) {
        let key = Step::Key(SSH_HOSTS);
        match value.as_table() {
            Some(table) => {
                for (alias, value) in table {
                    let place = at(&[key, Step::Key(alias.as_str())]);
                    // Also by a further name of its Host line (GitHub issue
                    // 4), unless there is an entry by its first name.
                    let session = config
                        .hosts
                        .iter()
                        .find(|h| h.is_named(alias))
                        .map(|h| h.alias.clone());
                    match value.as_table() {
                        _ if session.is_none() => {
                            let text =
                                gettext("unknown host {host}").replace("{host}", &printable(alias));
                            problems.push(format!("{place}: {text}"));
                        }
                        // A session of Lotse says these itself.
                        Some(_) if own.contains_key(alias) => {}
                        Some(entry) => {
                            let session = session.unwrap_or_default();
                            let found = Extras::from_table(entry);
                            // By the first name, else by the first further
                            // name that has one.
                            let first = session == *alias
                                || !(table.contains_key(&session) || extras.contains_key(&session));
                            if found != Extras::default() && first {
                                extras.insert(session, found);
                            }
                        }
                        None => problems.push(format!(
                            "{place}: {}",
                            gettext("ssh-host must hold a table for each host")
                        )),
                    }
                }
            }
            None => problems.push(format!(
                "{}: {}",
                at(&[key]),
                gettext("ssh-host must hold a table for each host")
            )),
        }
    }
    for (host, placement) in ssh.chain(rdp).chain(plain) {
        if placement.extras != Extras::default() {
            extras.insert(host.key(), placement.extras.clone());
        }
        let listed = favorites.contains(&host);
        if placement.favorite && !listed {
            favorites.push(host.clone());
        }
        let path: Vec<&str> = split_path(&placement.folder);
        // Without any place in the tree it could not be found.
        if !path.is_empty() || !(listed || placement.favorite || contains(&folders, &host)) {
            place(&mut folders, &path, &host);
        }
    }
    sort_folders(&mut folders);
    limit_problems(&mut problems);
    Tree {
        favorites,
        jump_hosts,
        folders,
        own_ssh: own.into_keys().collect(),
        extras,
        folder_icons,
        ssh_hosts: config.hosts,
        rdp_profiles,
        plain: plain_sessions,
        problems,
    }
}

/// The names of the first folder that holds a session.
pub fn folder_of(nodes: &[Node], host: &Host) -> Option<Vec<String>> {
    nodes.iter().find_map(|node| match node {
        Node::Host(_) => None,
        Node::Folder { name, children, .. } => {
            let here = children.contains(&Node::Host(host.clone()));
            let mut path = if here {
                Vec::new()
            } else {
                folder_of(children, host)?
            };
            path.insert(0, name.clone());
            Some(path)
        }
    })
}

/// Names of the folders in a path such as "Office/Floor 1".
pub(crate) fn split_path(path: &str) -> Vec<&str> {
    path.split('/')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .take(MAX_DEPTH)
        .collect()
}

fn contains(nodes: &[Node], host: &Host) -> bool {
    nodes.iter().any(|node| match node {
        Node::Host(h) => h == host,
        Node::Folder { children, .. } => contains(children, host),
    })
}

/// Adds a host below `path`, creating folders as needed.
fn place(nodes: &mut Vec<Node>, path: &[&str], host: &Host) {
    let Some((first, rest)) = path.split_first() else {
        if !nodes.contains(&Node::Host(host.clone())) {
            nodes.push(Node::Host(host.clone()));
        }
        return;
    };
    let first = printable(first);
    let known = nodes
        .iter()
        .position(|node| matches!(node, Node::Folder { name, .. } if *name == first));
    let index = known.unwrap_or_else(|| {
        // Folders come before hosts.
        let index = nodes
            .iter()
            .position(|node| matches!(node, Node::Host(_)))
            .unwrap_or(nodes.len());
        nodes.insert(
            index,
            Node::Folder {
                name: first,
                children: Vec::new(),
                count: 0,
            },
        );
        index
    });
    if let Some(Node::Folder {
        children, count: n, ..
    }) = nodes.get_mut(index)
    {
        place(children, rest, host);
        *n = count(children);
    }
}

/// An alias, or the name or file name of an RDP profile. "rdp:" in front names
/// the profile if there is an alias of the same name.
fn find<'a>(hosts: &'a [Host], name: &str) -> Option<&'a Host> {
    let rdp = |wanted: &str| {
        let profiles = hosts.iter().filter_map(|host| match host {
            Host::Rdp(profile) => Some(profile),
            Host::Ssh(_) | Host::Plain(_) => None,
        });
        let found = profile::find(profiles, wanted)?;
        hosts
            .iter()
            .find(|host| matches!(host, Host::Rdp(p) if p.id == found.id))
    };
    // "telnet:", "serial:" or "sftp:" and the file name; or the name alone, if
    // nothing else is called so.
    let other = |wanted: &str| {
        let keyed = hosts
            .iter()
            .find(|host| matches!(host, Host::Plain(p) if p.key() == wanted));
        keyed.or_else(|| {
            let sessions: Vec<Plain> = hosts
                .iter()
                .filter_map(|host| match host {
                    Host::Plain(session) => Some(session.clone()),
                    _ => None,
                })
                .collect();
            let found = plain::find(&sessions, wanted)?.key();
            hosts
                .iter()
                .find(|host| matches!(host, Host::Plain(p) if p.key() == found))
        })
    };
    name.strip_prefix("rdp:")
        .and_then(rdp)
        .or_else(|| {
            // Any name of its Host line (GitHub issue 4).
            hosts
                .iter()
                .find(|host| matches!(host, Host::Ssh(h) if h.is_named(name)))
        })
        .or_else(|| rdp(name))
        .or_else(|| other(name))
}

/// Keeps the list short enough for a tooltip.
fn limit_problems(problems: &mut Vec<String>) {
    const MAX: usize = 20;
    if problems.len() > MAX {
        problems.truncate(MAX);
        problems.push(gettext("further problems are not shown"));
    }
}

/// Where a table comes from, for saying where something is wrong.
struct Source<'a> {
    file: &'a str,
    lines: Option<&'a Lines>,
}

impl Source<'_> {
    /// `file:line` of what the steps lead to, or the file alone.
    fn at(&self, steps: &[Step]) -> String {
        match self.lines.and_then(|lines| lines.line(steps)) {
            Some(line) => format!("{}:{line}", self.file),
            None => self.file.to_owned(),
        }
    }
}

#[cfg_attr(not(test), expect(dead_code, reason = "the tests have no file"))]
fn folders(
    table: &toml::Table,
    hosts: &[Host],
    file: &str,
    problems: &mut Vec<String>,
) -> Vec<Node> {
    let source = Source { file, lines: None };
    folders_at(table, hosts, &source, &mut Vec::new(), problems)
}

/// The symbols of the folders of `table` and below, by the names that lead to
/// them. A value that is not understood counts as none, without a message:
/// it only changes the look.
fn icons_of_folders(table: &toml::Table, names: &mut Vec<String>) -> HashMap<Vec<String>, Icon> {
    let mut icons = HashMap::new();
    let list = table.get("folder").and_then(|v| v.as_array());
    for entry in list.into_iter().flatten().filter_map(|v| v.as_table()) {
        let Some(name) = entry.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        // Folders deeper than this get no symbol; the tree still shows them.
        if names.len() >= MAX_DEPTH {
            break;
        }
        names.push(printable(name));
        let icon = entry.get("icon").and_then(|v| v.as_str());
        if let Some(icon) = icon.and_then(Icon::from_name) {
            icons.insert(names.clone(), icon);
        }
        icons.extend(icons_of_folders(entry, names));
        names.pop();
    }
    icons
}

/// `path` leads to `table` from the top of the file.
fn folders_at(
    table: &toml::Table,
    hosts: &[Host],
    source: &Source,
    path: &mut Vec<Step<'static>>,
    problems: &mut Vec<String>,
) -> Vec<Node> {
    let mut out = Vec::new();
    let Some(value) = table.get("folder") else {
        return out;
    };
    path.push(Step::Key("folder"));
    let Some(list) = value.as_array() else {
        problems.push(format!(
            "{}: {}",
            source.at(path),
            gettext("\"folder\" must be a list of tables ([[folder]])")
        ));
        path.pop();
        return out;
    };
    for (index, entry) in list.iter().enumerate() {
        path.push(Step::At(index));
        let here = source.at(path);
        let Some(name) = entry.get("name").and_then(|n| n.as_str()) else {
            problems.push(format!("{here}: {}", gettext("a folder has no name")));
            path.pop();
            continue;
        };
        let mut children = entry
            .as_table()
            .map(|t| folders_at(t, hosts, source, path, problems))
            .unwrap_or_default();
        path.push(Step::Key("hosts"));
        let members = match entry.get("hosts") {
            None => &[][..],
            Some(value) => match value.as_array() {
                Some(list) => list.as_slice(),
                None => {
                    let text = gettext("hosts of folder {name} must be a list of names")
                        .replace("{name}", &printable(name));
                    problems.push(format!("{}: {text}", source.at(path)));
                    &[]
                }
            },
        };
        for (place, member) in members.iter().enumerate() {
            path.push(Step::At(place));
            let here = source.at(path);
            path.pop();
            let Some(alias) = member.as_str() else {
                let text = gettext("hosts of folder {name} must be a list of names")
                    .replace("{name}", &printable(name));
                problems.push(format!("{here}: {text}"));
                continue;
            };
            match find(hosts, alias) {
                Some(host) => {
                    // Once, also where two names of one Host line are listed.
                    if !children.contains(&Node::Host(host.clone())) {
                        children.push(Node::Host(host.clone()));
                    }
                }
                None => {
                    let text = gettext("unknown host {host}").replace("{host}", &printable(alias));
                    problems.push(format!("{here}: {text}"));
                }
            }
        }
        path.pop();
        path.pop();
        out.push(Node::Folder {
            name: printable(name),
            count: count(&children),
            children,
        });
    }
    path.pop();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(alias: &str) -> Host {
        Host::Ssh(SshHost {
            alias: alias.into(),
            ..SshHost::default()
        })
    }

    fn tree(text: &str) -> (Vec<Node>, Vec<String>) {
        let table = text.parse().expect("valid TOML");
        let mut problems = Vec::new();
        let nodes = folders(
            &table,
            &[host("a"), host("b"), host("c")],
            "f",
            &mut problems,
        );
        (nodes, problems)
    }

    #[test]
    fn problems_name_file_and_line() {
        let home = crate::testdir::TestDir::new("sess-line");
        let config = home.join(".config");
        std::fs::create_dir_all(config.join("lotse")).expect("dir");
        let file = config.join("lotse/sessions.toml");
        let text = "# mine\nfavorites = [\n  'nobody',\n  7,\n]\n\n[[folder]]\nname = 'A'\nhosts = ['ghost']\n\n[[folder.folder]]\nhosts = []\n\n[[folder]]\nname = 'B'\nhosts = 'x'\n";
        std::fs::write(&file, text).expect("write");
        let tree = load(&home, &config);
        let at = |line: usize| format!("{}:{line}: ", file.display());
        let lines: Vec<bool> = [3, 4, 9, 11, 16]
            .iter()
            .map(|line| tree.problems.iter().any(|p| p.starts_with(&at(*line))))
            .collect();
        assert_eq!(lines, [true; 5], "{:?}", tree.problems);
        assert_eq!(tree.problems.len(), 5);
        // A file that cannot be parsed at all: the line of the error.
        std::fs::write(&file, "favorites = []\n[[folder]\n").expect("write");
        let tree = load(&home, &config);
        assert!(tree.problems[0].starts_with(&at(2)), "{:?}", tree.problems);
    }

    #[test]
    fn hosts_by_name_and_by_folder() {
        let home = crate::testdir::TestDir::new("sess-open");
        let config = home.join(".config");
        std::fs::create_dir_all(home.join(".ssh")).expect("dir");
        std::fs::create_dir_all(config.join("lotse/rdp.d")).expect("dir");
        std::fs::create_dir_all(config.join("lotse/sessions.d")).expect("dir");
        let ssh = "Host web\nHost db\nHost www.example.org www\n";
        std::fs::write(home.join(".ssh/config"), ssh).expect("write");
        std::fs::write(
            config.join("lotse/rdp.d/desk.toml"),
            "name = 'Desk'\nhost = 'ts'\nfolder = 'Office/Floor'\n",
        )
        .expect("write");
        std::fs::write(
            config.join("lotse/sessions.d/sw.toml"),
            "type = 'telnet'\nname = 'web'\nhost = 'sw'\n",
        )
        .expect("write");
        let text = "[[folder]]\nname = 'Office'\nhosts = ['web', 'db', 'web']\n\n\
            [[folder.folder]]\nname = 'Lab'\nhosts = ['telnet:sw', 'db']\n";
        std::fs::write(config.join("lotse/sessions.toml"), text).expect("write");
        let tree = load(&home, &config);
        assert!(tree.problems.is_empty(), "{:?}", tree.problems);
        let key = |host: Option<Host>| host.map(|h| h.key());
        // The rules of sessions.toml: an alias first, then the others.
        assert_eq!(key(tree.host_named("web")), Some("web".into()));
        assert_eq!(key(tree.host_named("telnet:sw")), Some("telnet:sw".into()));
        assert_eq!(key(tree.host_named("Desk")), Some("rdp:desk".into()));
        assert_eq!(key(tree.host_named("rdp:desk")), Some("rdp:desk".into()));
        assert_eq!(tree.host_named("nothing"), None);
        // Each name of a Host line means its one session.
        assert_eq!(key(tree.host_named("www")), Some("www.example.org".into()));
        // A folder with its folders, each host once.
        let names = |path: &[&str]| -> Vec<String> {
            let path: Vec<String> = path.iter().map(|p| (*p).to_owned()).collect();
            tree.hosts_in(&path).iter().map(Host::key).collect()
        };
        // As the tree shows them: its folders first, by name.
        assert_eq!(names(&["Office"]), ["rdp:desk", "telnet:sw", "db", "web"]);
        assert_eq!(names(&["Office", "Lab"]), ["telnet:sw", "db"]);
        assert_eq!(names(&["Office", "Floor"]), ["rdp:desk"]);
        assert!(names(&["Lab"]).is_empty());
        assert!(names(&[]).is_empty());
    }

    #[test]
    fn extras_of_a_further_name_belong_to_its_session() {
        let home = crate::testdir::TestDir::new("sess-also");
        let config = home.join(".config");
        std::fs::create_dir_all(home.join(".ssh")).expect("dir");
        std::fs::create_dir_all(config.join("lotse/rdp.d")).expect("dir");
        std::fs::create_dir_all(config.join("lotse/sessions.d")).expect("dir");
        let ssh = "Host a.example.org a\nHost b.example.org b\n";
        std::fs::write(home.join(".ssh/config"), ssh).expect("write");
        let text = "[ssh-host.a]\ncomment = 'by the short name'\n\n\
                    [ssh-host.b]\ncomment = 'short'\n\n\
                    [ssh-host.'b.example.org']\ncomment = 'first'\n";
        std::fs::write(config.join("lotse/sessions.toml"), text).expect("write");
        let tree = load(&home, &config);
        assert!(tree.problems.is_empty(), "{:?}", tree.problems);
        let comment = |key: &str| tree.extras.get(key).map(|e| e.comment.as_str());
        assert_eq!(comment("a.example.org"), Some("by the short name"));
        // The entry by its first name wins.
        assert_eq!(comment("b.example.org"), Some("first"));
        assert_eq!(tree.extras.len(), 2);
    }

    #[test]
    fn nested_folders_and_counts() {
        let (nodes, problems) = tree(
            "[[folder]]\nname = 'Prod'\nhosts = ['b']\n\
             [[folder.folder]]\nname = 'DB'\nhosts = ['c', 'b']\n",
        );
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(
            nodes,
            [Node::Folder {
                name: "Prod".into(),
                // b is in both places but counts once.
                count: 2,
                children: vec![
                    Node::Folder {
                        name: "DB".into(),
                        children: vec![Node::Host(host("c")), Node::Host(host("b"))],
                        count: 2,
                    },
                    Node::Host(host("b")),
                ],
            }]
        );
    }

    #[test]
    fn bad_entries_are_reported() {
        let (nodes, problems) = tree(
            "[[folder]]\nhosts = ['a']\n[[folder]]\nname = 'X'\nhosts = ['zzz']\n\
             [[folder]]\nname = 'Y'\nhosts = 'a'\n",
        );
        assert_eq!(problems.len(), 3);
        assert_eq!(nodes.len(), 2);
    }

    #[test]
    fn wrong_type_is_reported() {
        let (nodes, problems) = tree("folder = 'x'");
        assert_eq!((nodes.len(), problems.len()), (0, 1));
    }

    #[test]
    fn problem_list_is_limited() {
        let mut problems = vec![String::new(); 500_000];
        limit_problems(&mut problems);
        assert_eq!(problems.len(), 21);
    }

    #[test]
    fn control_characters_never_reach_the_tree() {
        let (nodes, problems) =
            tree("[[folder]]\nname = \"a\\u0000b\"\nhosts = [\"x\\u0000\", 1]\n");
        assert_eq!(problems.len(), 2);
        assert!(problems.iter().all(|p| !p.contains('\0')));
        assert!(matches!(&nodes[0], Node::Folder { name, .. } if !name.contains('\0')));
    }

    fn fixture() -> Tree {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/basic");
        load(&home, &home.join(".config"))
    }

    #[test]
    fn loads_fixture() {
        let tree = fixture();
        assert_eq!(tree.problems, Vec::<String>::new());
        let names: Vec<_> = tree.favorites.iter().map(Host::name).collect();
        assert_eq!(names, ["web1", "rds1", "Desk PC"]);
        // db1 and db2 share a Host line: one session, listed once in its
        // folder although sessions.toml names both.
        assert_eq!(tree.ssh_hosts.len(), 4);
        assert!(
            matches!(&tree.folders[0], Node::Folder { name, count: 1, children }
            if name == "Databases" && children.len() == 1)
        );
        // From the folder of the profile, and one without any place.
        let Node::Folder { name, children, .. } = &tree.folders[1] else {
            panic!("no folder");
        };
        assert_eq!(name, "Office");
        assert!(matches!(&children[0], Node::Folder { name, count: 1, .. } if name == "Floor 1"));
        assert!(matches!(&tree.folders[2], Node::Host(h) if h.key() == "rdp:loose"));
        assert_eq!(tree.folders.len(), 3);
    }

    #[test]
    fn hosts_are_found_by_their_key() {
        let tree = fixture();
        assert_eq!(tree.favorites.len(), 3);
        for host in &tree.favorites {
            assert_eq!(tree.host_by_key(&host.key()).as_ref(), Some(host));
        }
        for plain in &tree.plain {
            let host = Host::Plain(plain.clone());
            assert_eq!(tree.host_by_key(&host.key()), Some(host));
        }
        assert!(matches!(tree.host_by_key("rdp:loose"), Some(Host::Rdp(_))));
        assert_eq!(tree.host_by_key("nothing"), None);
        assert_eq!(tree.host_by_key(""), None);
    }

    #[test]
    fn names_in_natural_order() {
        let mut names = [
            "rack 10", "Rack 2", "rack 2", "b", "A", "333", "4", "04", "1", "", "rack",
        ];
        names.sort_by(|a, b| natural_order(a, b));
        assert_eq!(
            names,
            [
                "", "1", "04", "4", "333", "A", "b", "rack", "Rack 2", "rack 2", "rack 10"
            ]
        );
    }

    #[test]
    fn folders_are_sorted_by_name_at_every_depth() {
        let home = crate::testdir::TestDir::new("sess-sort");
        let config = home.join(".config");
        std::fs::create_dir_all(home.join(".ssh")).expect("dir");
        std::fs::create_dir_all(config.join("lotse/rdp.d")).expect("dir");
        std::fs::write(home.join(".ssh/config"), "Host a\nHost b\n").expect("write");
        // Folders made by a profile come after those of sessions.toml.
        std::fs::write(
            config.join("lotse/rdp.d/p.toml"),
            "host = 'p'\nfolder = '1/Z'\n",
        )
        .expect("write");
        let text = "[[folder]]\nname = '10'\nhosts = ['b']\n\
                    [[folder]]\nname = '2'\nhosts = ['a']\n\
                    [[folder.folder]]\nname = 'y'\n\
                    [[folder.folder]]\nname = 'X'\nhosts = ['b']\n";
        std::fs::write(config.join("lotse/sessions.toml"), text).expect("write");
        let tree = load(&home, &config);
        assert!(tree.problems.is_empty(), "{:?}", tree.problems);
        fn shown(nodes: &[Node]) -> Vec<String> {
            let mut out = Vec::new();
            for node in nodes {
                match node {
                    Node::Folder { name, children, .. } => {
                        out.push(format!("{name}/"));
                        out.extend(shown(children).iter().map(|n| format!("  {n}")));
                    }
                    Node::Host(host) => out.push(host.name().to_owned()),
                }
            }
            out
        }
        assert_eq!(
            shown(&tree.folders),
            [
                "1/", "  Z/", "    p", "2/", "  X/", "    b", "  y/", "  a", "10/", "  b"
            ]
        );
    }

    #[test]
    fn unplaced_hosts_leave_out_sessions_and_folders() {
        let mut tree = fixture();
        let aliases = |tree: &Tree| -> Vec<String> {
            let hosts = tree.unplaced_ssh_hosts();
            hosts.into_iter().map(|h| h.alias).collect()
        };
        // db1 is in a folder; web1 is only a favorite.
        assert_eq!(aliases(&tree), ["web1", "quoted", "eq"]);
        // A session of Lotse, also where it is in no folder.
        tree.own_ssh.insert("quoted".into());
        assert_eq!(aliases(&tree), ["web1", "eq"]);
    }

    #[test]
    fn filter_drops_folders_without_hits() {
        // A further name of a Host line matches too.
        let tree = fixture().filtered("DB2");
        assert!(tree.favorites.is_empty());
        assert!(matches!(&tree.folders[..], [Node::Folder { count: 1, .. }]));
        assert_eq!(tree.ssh_hosts.len(), 1);
        assert_eq!(tree.ssh_hosts[0].alias, "db1");
        // Host names match as well as aliases.
        assert_eq!(fixture().filtered("192.0.2.10").favorites.len(), 1);
        assert!(fixture().filtered("nothing").is_empty());
        assert_eq!(fixture().filtered("desk").favorites.len(), 1);
    }

    /// The filter finds a session also by its user, its port and the
    /// comment of the user (GitHub issue 37).
    #[test]
    fn filter_reads_user_port_and_comment() {
        let names = |tree: Tree| -> Vec<String> {
            tree.favorites.iter().map(|h| h.name().to_owned()).collect()
        };
        assert_eq!(names(fixture().filtered("ADMIN@")), ["web1", "rds1"]);
        assert_eq!(names(fixture().filtered("admin@192.0.2.10")), ["web1"]);
        assert_eq!(names(fixture().filtered(":2222")), ["web1"]);
        let mut tree = fixture();
        assert!(tree.filtered("rack 7").is_empty());
        let comment = Extras {
            comment: "Backup server in Rack 7".into(),
            ..Extras::default()
        };
        tree.extras.insert("rds1".into(), comment);
        let rds = tree
            .favorites
            .iter()
            .find(|h| h.name() == "rds1")
            .expect("rds1");
        let key = rds.key();
        let comment = tree.extras.remove("rds1").expect("comment");
        tree.extras.insert(key, comment);
        assert_eq!(names(tree.filtered("rack 7")), ["rds1"]);
    }

    /// The comment of every kind of session is found, also that of an RDP
    /// profile, which keeps it in its own file (GitHub issue 40).
    #[test]
    fn filter_reads_the_comment_of_every_kind() {
        let home = crate::testdir::TestDir::new("sess-comment");
        let config = home.join(".config");
        std::fs::create_dir_all(home.join(".ssh")).expect("dir");
        std::fs::create_dir_all(config.join("lotse/rdp.d")).expect("dir");
        std::fs::create_dir_all(config.join("lotse/sessions.d")).expect("dir");
        std::fs::write(home.join(".ssh/config"), "Host web\nHost db\n").expect("write");
        std::fs::write(
            config.join("lotse/rdp.d/desk.toml"),
            "name = 'Desk'\nhost = 'ts'\nfolder = 'Net'\ncomment = 'Office VLAN 20'\n",
        )
        .expect("write");
        std::fs::write(
            config.join("lotse/rdp.d/hall.toml"),
            "name = 'Hall'\nhost = 'hall'\nfolder = 'Net'\ncomment = 'no network here'\n",
        )
        .expect("write");
        std::fs::write(
            config.join("lotse/sessions.d/sw.toml"),
            "type = 'telnet'\nname = 'sw'\nhost = 'sw'\nfolder = 'Net'\ncomment = 'vlan trunk'\n",
        )
        .expect("write");
        let text = "[[folder]]\nname = 'Net'\nhosts = ['web', 'db']\n\n\
                    [ssh-host.web]\ncomment = 'VLAN 10'\n";
        std::fs::write(config.join("lotse/sessions.toml"), text).expect("write");
        let tree = load(&home, &config);
        assert!(tree.problems.is_empty(), "{:?}", tree.problems);
        let net = ["Net".to_owned()];
        let keys =
            |tree: Tree| -> Vec<String> { tree.hosts_in(&net).iter().map(Host::key).collect() };
        assert_eq!(
            keys(tree.filtered("vlan")),
            ["web", "rdp:desk", "telnet:sw"]
        );
        assert_eq!(keys(tree.filtered("office")), ["rdp:desk"]);
        // The tooltip of the tree reads it from the same place.
        let comment = |key: &str| tree.extras.get(key).map(|e| e.comment.as_str());
        assert_eq!(comment("rdp:desk"), Some("Office VLAN 20"));
    }

    #[test]
    fn rdp_references_and_places() {
        let rdp = |id: &str| {
            Host::Rdp(Profile {
                id: id.into(),
                name: format!("Name {id}"),
                ..Profile::default()
            })
        };
        let hosts = [host("same"), rdp("same"), rdp("x")];
        assert_eq!(find(&hosts, "same"), Some(&hosts[0]));
        assert_eq!(find(&hosts, "rdp:same"), Some(&hosts[1]));
        assert_eq!(find(&hosts, "Name x"), Some(&hosts[2]));
        assert_eq!(find(&hosts, "rdp:y"), None);
        // Case matters for ssh aliases, as it does for ssh, but not for profiles.
        assert_eq!(find(&hosts, "SAME"), Some(&hosts[1]));
        assert_eq!(find(&hosts, "NAME X"), Some(&hosts[2]));
        assert_eq!(find(&[host("same")], "SAME"), None);
        // A file name wins over another profile's name.
        let named = Host::Rdp(Profile {
            id: "a".into(),
            name: "x".into(),
            ..Profile::default()
        });
        let both = [named, rdp("x")];
        assert_eq!(find(&both, "x"), Some(&both[1]));
        let mut nodes = vec![Node::Host(host("a"))];
        place(&mut nodes, &split_path(" A / B //"), &hosts[2]);
        place(&mut nodes, &["A"], &hosts[1]);
        place(&mut nodes, &["A"], &hosts[1]);
        assert!(matches!(&nodes[..], [
            Node::Folder { count: 2, children, .. },
            Node::Host(_)
        ] if children.len() == 2));
        assert_eq!(split_path(&"x/".repeat(100_000)).len(), MAX_DEPTH);
    }
}

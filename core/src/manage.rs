// SPDX-License-Identifier: GPL-3.0-or-later
//! Changing what is in the session tree: sessions are edited, copied, moved and
//! deleted, folders are made, renamed and deleted. Every function blocks and
//! runs outside the main thread. ~/.ssh/config itself is never touched: hosts
//! from there can only be put into folders.

use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, Value};

use crate::document;
use crate::extras::Extras;
use crate::gateway::Gateway;
use crate::i18n::gettext;
use crate::plain::{self, Link, Plain};
use crate::rdp::profile::{self, Profile, same_name};
use crate::rdp::proto::Decode;
use crate::sessions::{self, Node};
use crate::ssh_config::{self, printable};
use crate::ssh_config_edit;
use crate::ssh_file;
use crate::store::{self, Kind, NewSession};
use crate::tunnels;

mod kind;

pub use kind::{can_become, change_kind, lost_with_kind};

const HEADER: &str = "# Folders and favorites of Lotse. Change them here or in the program; comments\n# stay. The format is described in docs/FORMATS.md.\n";
/// Longest name of a folder.
const MAX_NAME: usize = 255;

/// A session of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// By its alias.
    Ssh(String),
    /// By the name of its file without ".toml".
    Rdp(String),
    /// A telnet, serial or SFTP session, by the name of its file.
    Plain(String),
}

/// The files that a change of this session may touch: its own file,
/// sessions.toml and tunnels.toml.
pub fn files_of(home: &Path, config_dir: &Path, target: &Target) -> [PathBuf; 3] {
    let own = match target {
        Target::Ssh(alias) => ssh_file_of(home, alias),
        Target::Rdp(id) => profile_file(config_dir, id),
        Target::Plain(id) => plain_file(config_dir, id),
    };
    [own, sessions_file(config_dir), tunnels::file(config_dir)]
}

fn sessions_file(config_dir: &Path) -> PathBuf {
    config_dir.join("lotse/sessions.toml")
}

fn ssh_file_of(home: &Path, alias: &str) -> PathBuf {
    let dir = home.join(".ssh").join(store::SSH_DIR);
    dir.join(format!("{alias}.conf"))
}

/// Whether Lotse made this SSH session and may change it.
pub fn is_own(home: &Path, alias: &str) -> bool {
    let plain = !alias.is_empty() && !alias.contains(['/', '\0']) && !alias.starts_with('.');
    let meta = ssh_file_of(home, alias).symlink_metadata();
    plain && meta.is_ok_and(|meta| meta.is_file())
}

fn own_text(home: &Path, alias: &str) -> Result<(PathBuf, String), String> {
    if !is_own(home, alias) {
        return Err(gettext(
            "Lotse has no file for this session: it comes from ~/.ssh/config, or its file was removed meanwhile.",
        ));
    }
    let path = ssh_file_of(home, alias);
    let text = document::read(&path).map_err(|problem| problem.to_string())?;
    Ok((path, text.unwrap_or_default()))
}

/// Replaces a file of ours in one step.
fn replace(path: &Path, text: &str) -> Result<(), String> {
    let temporary = store::temporary(path);
    let access = crate::files::Access::PRIVATE;
    store::write_new(&temporary, text.as_bytes(), access).map_err(|e| e.to_string())?;
    fs::rename(&temporary, path).map_err(|err| {
        let _ = fs::remove_file(&temporary);
        err.to_string()
    })
}

fn profile_of(config_dir: &Path, id: &str) -> Result<(Profile, Vec<Profile>), String> {
    let (profiles, _) = profile::load_all(config_dir);
    match profiles.iter().find(|p| p.id == id) {
        Some(found) => Ok((found.clone(), profiles)),
        None => Err(gettext(
            "This profile cannot be read; repair its file first.",
        )),
    }
}

fn plain_of(config_dir: &Path, id: &str) -> Result<Plain, String> {
    let (sessions, _) = plain::load_all(config_dir);
    let found = sessions.into_iter().find(|p| p.id == id);
    found.ok_or_else(|| gettext("This session cannot be read; repair its file first."))
}

fn plain_file(config_dir: &Path, id: &str) -> PathBuf {
    plain::dir(config_dir).join(format!("{id}.toml"))
}

fn profile_file(config_dir: &Path, id: &str) -> PathBuf {
    profile::dir(config_dir).join(format!("{id}.toml"))
}

/// What the dialog shows for a session that exists.
pub fn read(home: &Path, config_dir: &Path, target: &Target) -> Result<NewSession, String> {
    let mut session = read_own(home, config_dir, target)?;
    // A favorite of sessions.toml is one as well; turning it off ends both.
    session.favorite |= is_favorite(home, config_dir, target);
    if let Target::Ssh(alias) = target {
        let jumps = sessions::load(home, config_dir).jump_hosts;
        session.jump_host = jumps.contains(alias);
    }
    Ok(session)
}

/// Puts an SSH session into the list of jump hosts of sessions.toml, or
/// takes it out (GitHub issue 30). The caller holds the lock of the store.
pub(crate) fn mark_jump_host(config_dir: &Path, alias: &str, on: bool) -> Result<(), String> {
    edit_tree(config_dir, on, |document| {
        let table = document.as_table_mut();
        if on && table.get(sessions::JUMP_HOSTS).is_none() {
            table.insert(
                sessions::JUMP_HOSTS,
                Item::Value(Value::Array(Array::new())),
            );
        }
        let Some(item) = table.get_mut(sessions::JUMP_HOSTS) else {
            return Ok(());
        };
        let list = item.as_array_mut().ok_or_else(not_editable)?;
        let listed = list.iter().any(|v| v.as_str() == Some(alias));
        if on && !listed {
            list.push(alias);
        } else if !on {
            in_list(list, &|name| (name == alias).then_some(None));
        }
        Ok(())
    })
}

/// A renamed or deleted SSH session takes its mark as a jump host along.
fn refer_jump_host(config_dir: &Path, alias: &str, new: Option<&str>) -> Result<(), String> {
    edit_tree(config_dir, false, |document| {
        let list = document
            .get_mut(sessions::JUMP_HOSTS)
            .and_then(Item::as_array_mut);
        if let Some(list) = list {
            in_list(list, &|name| {
                (name == alias).then(|| new.map(str::to_owned))
            });
        }
        Ok(())
    })
}

fn is_favorite(home: &Path, config_dir: &Path, target: &Target) -> bool {
    let favorites = sessions::load(home, config_dir).favorites;
    favorites.iter().any(|host| match (host, target) {
        (sessions::Host::Ssh(host), Target::Ssh(alias)) => host.alias == *alias,
        (sessions::Host::Rdp(found), Target::Rdp(id)) => found.id == *id,
        (sessions::Host::Plain(found), Target::Plain(id)) => found.id == *id,
        _ => false,
    })
}

/// The session as it is written: one that is a favorite through sessions.toml
/// already does not get a second mark of its own.
fn to_write(home: &Path, config_dir: &Path, target: &Target, session: &NewSession) -> NewSession {
    let own = read_own(home, config_dir, target).is_ok_and(|own| own.favorite);
    let mark = session.favorite && (own || !is_favorite(home, config_dir, target));
    NewSession {
        favorite: mark,
        ..session.clone()
    }
}

fn read_own(home: &Path, config_dir: &Path, target: &Target) -> Result<NewSession, String> {
    match target {
        Target::Ssh(alias) => {
            let (_, text) = own_text(home, alias)?;
            ssh_file::read(&text, alias)
        }
        Target::Rdp(id) => {
            let (found, _) = profile_of(config_dir, id)?;
            Ok(of_profile(&found))
        }
        Target::Plain(id) => {
            let found = plain_of(config_dir, id)?;
            Ok(NewSession {
                name: found.name,
                folder: found.folder,
                favorite: found.favorite,
                extras: found.extras,
                ..of_link(found.link)
            })
        }
    }
}

/// What the dialog shows for an SSH connection as it was typed, to save it
/// as a session (GitHub issue 46). Named after its host.
pub fn of_ssh(target: &crate::ssh::Target) -> NewSession {
    NewSession {
        kind: Kind::Ssh,
        name: target.host.clone(),
        host: target.host.clone(),
        port: target.port.map(|p| p.to_string()).unwrap_or_default(),
        user: target.user.clone().unwrap_or_default(),
        ssh: crate::store::SshOptions {
            jump: target.jump.clone().unwrap_or_default(),
            ..crate::store::SshOptions::default()
        },
        ..NewSession::default()
    }
}

/// The same for an RDP profile, also one of a typed rdp:// address.
pub fn of_profile(found: &Profile) -> NewSession {
    NewSession {
        kind: Kind::Rdp,
        name: found.name.clone(),
        host: found.host.clone(),
        port: found.port.to_string(),
        user: found.user.clone(),
        domain: found.domain.clone(),
        folder: found.folder.clone(),
        favorite: found.favorite,
        clipboard: found.clipboard,
        decode: found.decode,
        sign_out: found.sign_out,
        extras: crate::extras::Extras {
            icon: found.icon,
            comment: found.comment.clone(),
            mobaxterm_icon: found.mobaxterm_icon,
            ..crate::extras::Extras::default()
        },
        gateway: Gateway::stations_of(found.gateway.as_ref()),
        ..NewSession::default()
    }
}

/// The same for telnet, serial, SFTP, FTP and VNC: kind, host, port and
/// user; the name is the host, or the device of a serial line.
pub fn of_link(link: Link) -> NewSession {
    let mut session = NewSession::default();
    match link {
        Link::Telnet { host, port } => {
            session.kind = Kind::Telnet;
            session.host = host;
            session.port = port.to_string();
        }
        Link::Vnc {
            host,
            port,
            gateway,
        } => {
            session.kind = Kind::Vnc;
            session.host = host;
            session.port = port.to_string();
            session.gateway = Gateway::stations_of(gateway.as_ref());
        }
        Link::Serial(serial) => {
            session.kind = Kind::Serial;
            session.name = serial.device.clone();
            session.serial = serial;
        }
        Link::Ftp(ftp) => {
            session.kind = if ftp.secure { Kind::Ftps } else { Kind::Ftp };
            session.host = ftp.host;
            session.port = ftp.port.to_string();
            session.user = ftp.user;
        }
        Link::Sftp(target) => {
            session.kind = Kind::Sftp;
            session.host = target.host;
            session.user = target.user.unwrap_or_default();
            session.port = target.port.map(|p| p.to_string()).unwrap_or_default();
        }
    }
    if session.name.is_empty() {
        session.name = session.host.clone();
    }
    session
}

/// Whether a name in sessions.toml means the session.
struct Names {
    exact: Vec<String>,
    /// Names of a profile, without regard to case.
    loose: Vec<String>,
}

impl Names {
    fn ssh(alias: &str) -> Self {
        Self {
            exact: vec![alias.to_owned()],
            loose: Vec::new(),
        }
    }

    /// A host of ~/.ssh/config, by every name of its Host line (GitHub
    /// issue 4): sessions.toml of an older version may name it by another.
    fn config_host(home: &Path, alias: &str) -> Self {
        Self {
            exact: further_names(home, alias)
                .into_iter()
                .chain([alias.to_owned()])
                .collect(),
            loose: Vec::new(),
        }
    }

    /// A profile is meant by its name or file name, unless an SSH host is
    /// called so, and always with "rdp:" in front.
    fn rdp(home: &Path, found: &Profile, file_name: bool) -> Self {
        let hosts = ssh_config::load(&home.join(".ssh"), home).hosts;
        let mut loose = Vec::new();
        let id = file_name.then_some(&found.id);
        for name in std::iter::once(&found.name).chain(id) {
            loose.push(format!("rdp:{name}"));
            if !hosts
                .iter()
                .any(|host| host.names().any(|n| same_name(n, name)))
            {
                loose.push(name.clone());
            }
        }
        Self {
            exact: Vec::new(),
            loose,
        }
    }

    /// A telnet, serial or SFTP session is meant by its kind and file name,
    /// such as "telnet:switch1", and by its name or file name where no SSH
    /// host, RDP profile or other such session has it as well.
    fn plain(home: &Path, config_dir: &Path, found: &Plain, file_name: bool) -> Self {
        let hosts = ssh_config::load(&home.join(".ssh"), home).hosts;
        let (profiles, _) = profile::load_all(config_dir);
        let (others, _) = plain::load_all(config_dir);
        let elsewhere = |name: &str| {
            hosts
                .iter()
                .any(|host| host.names().any(|n| same_name(n, name)))
                || profiles
                    .iter()
                    .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
                || others
                    .iter()
                    .filter(|p| p.id != found.id)
                    .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
        };
        let id = file_name.then_some(&found.id);
        let loose = std::iter::once(&found.name)
            .chain(id)
            .filter(|name| !elsewhere(name))
            .cloned()
            .collect();
        Self {
            exact: vec![found.key()],
            loose,
        }
    }

    fn mean(&self, name: &str) -> bool {
        self.exact.iter().any(|own| own == name)
            || self.loose.iter().any(|own| same_name(own, name))
    }
}

fn not_editable() -> String {
    gettext("sessions.toml lists folders in a way that Lotse cannot change; use [[folder]] tables.")
}

/// The folders of a table, if they are written as tables.
fn folders(table: &mut Table) -> Result<Option<&mut ArrayOfTables>, String> {
    match table.get_mut("folder") {
        None => Ok(None),
        Some(item) => item
            .as_array_of_tables_mut()
            .map(Some)
            .ok_or_else(not_editable),
    }
}

fn names(table: &Table) -> Option<String> {
    table.get("name").and_then(Item::as_str).map(printable)
}

/// The table of a folder, by the names that lead to it.
fn entry<'a>(table: &'a mut Table, path: &[String]) -> Result<Option<&'a mut Table>, String> {
    let Some((first, rest)) = path.split_first() else {
        return Ok(Some(table));
    };
    let Some(list) = folders(table)? else {
        return Ok(None);
    };
    match list.iter_mut().find(|t| names(t).as_ref() == Some(first)) {
        Some(found) => entry(found, rest),
        None => Ok(None),
    }
}

/// The same, making the folders that are missing.
fn ensure<'a>(table: &'a mut Table, path: &[String]) -> Result<&'a mut Table, String> {
    let Some((first, rest)) = path.split_first() else {
        return Ok(table);
    };
    if table.get("folder").is_none() {
        table.insert("folder", Item::ArrayOfTables(ArrayOfTables::new()));
    }
    let list = folders(table)?.ok_or_else(not_editable)?;
    let known = list.iter().position(|t| names(t).as_ref() == Some(first));
    let index = match known {
        Some(index) => index,
        None => {
            let mut new = Table::new();
            new.insert("name", Item::Value(first.as_str().into()));
            list.push(new);
            list.len() - 1
        }
    };
    let found = list.get_mut(index).ok_or_else(not_editable)?;
    ensure(found, rest)
}

/// Changes or removes the names in a list that `change` knows.
fn in_list(list: &mut Array, change: &dyn Fn(&str) -> Option<Option<String>>) {
    for index in (0..list.len()).rev() {
        let Some(new) = list.get(index).and_then(Value::as_str).and_then(change) else {
            continue;
        };
        match (new, list.get_mut(index)) {
            (Some(new), Some(value)) => {
                let decor = value.decor().clone();
                *value = new.into();
                *value.decor_mut() = decor;
            }
            _ => remove(list, index),
        }
    }
}

/// Takes a name out of a list. A comment in front of it stands behind the name
/// before, on its line, and stays there; one behind it goes with it.
fn remove(list: &mut Array, index: usize) {
    let removed = list.remove(index);
    let prefix = removed.decor().prefix().and_then(|p| p.as_str());
    let Some(prefix) = prefix.filter(|prefix| prefix.contains('#')) else {
        return;
    };
    match list.get_mut(index) {
        Some(next) => {
            let own = next.decor().prefix().and_then(|p| p.as_str());
            // What stands on the line of the removed name went with it.
            let own = own.unwrap_or_default();
            let own = own.split_once('\n').map_or("", |(_, rest)| rest);
            let kept = if own.contains('#') {
                format!("{}{own}", prefix.trim_end_matches([' ', '\t']))
            } else {
                prefix.to_owned()
            };
            next.decor_mut().set_prefix(kept);
        }
        None => {
            let line = prefix.rfind('\n').map_or(prefix.len(), |end| end + 1);
            let rest = list.trailing().as_str().unwrap_or_default();
            let rest = rest.strip_prefix("\r\n").or(rest.strip_prefix('\n'));
            let trailing = format!("{}{}", &prefix[..line], rest.unwrap_or_default());
            list.set_trailing(trailing);
        }
    }
}

/// Goes through the lists of hosts of all folders below a table.
fn in_folders(
    table: &mut Table,
    change: &dyn Fn(&str) -> Option<Option<String>>,
) -> Result<(), String> {
    if let Some(list) = table.get_mut("hosts").and_then(Item::as_array_mut) {
        in_list(list, change);
    }
    for folder in folders(table)?.into_iter().flat_map(|list| list.iter_mut()) {
        in_folders(folder, change)?;
    }
    Ok(())
}

/// Changes sessions.toml, if there is one or `create` says so.
fn edit_tree(
    config_dir: &Path,
    create: bool,
    edit: impl FnOnce(&mut DocumentMut) -> Result<(), String>,
) -> Result<(), String> {
    let path = sessions_file(config_dir);
    if !create && !path.exists() {
        return Ok(());
    }
    document::update(&path, false, HEADER, edit)
        .map(|_| ())
        .map_err(|problem| problem.to_string())
}

/// Renames or removes a session wherever sessions.toml names it.
fn refer(
    config_dir: &Path,
    names: &Names,
    new: Option<&str>,
    favorites: bool,
    folders: bool,
) -> Result<(), String> {
    let change = |name: &str| names.mean(name).then(|| new.map(str::to_owned));
    edit_tree(config_dir, false, |document| {
        let favorite = document.get_mut("favorites").and_then(Item::as_array_mut);
        if let Some(list) = favorite.filter(|_| favorites) {
            in_list(list, &change);
        }
        if folders {
            in_folders(document.as_table_mut(), &change)?;
        }
        Ok(())
    })
}

/// Fails if tunnels.toml or sessions.toml cannot be changed, before a session
/// file is touched that they would have to follow.
fn check_followers(config_dir: &Path, with_tunnels: bool) -> Result<(), String> {
    if with_tunnels {
        tunnels::load_all(config_dir)?;
    }
    let path = sessions_file(config_dir);
    let text = document::read(&path).map_err(|problem| problem.to_string())?;
    document::parse(&path, text.as_deref().unwrap_or_default()).map_err(|p| p.to_string())?;
    let mut tree: DocumentMut = text
        .unwrap_or_default()
        .parse()
        .map_err(|_| not_editable())?;
    in_folders(tree.as_table_mut(), &|_| None).map_err(|text| format!("{}: {text}", path.display()))
}

fn taken() -> String {
    gettext("A session of this name exists already.")
}

/// The further names of the Host line of `alias` in ~/.ssh/config.
fn further_names(home: &Path, alias: &str) -> Vec<String> {
    let hosts = ssh_config::load(&home.join(".ssh"), home).hosts;
    let host = hosts.into_iter().find(|h| h.alias == alias);
    host.map(|h| h.also).unwrap_or_default()
}

/// Gives a session whose name is not one word a free alias: that of its
/// name, or with a number where another session has it already, as names
/// such as "A & B" and "A B", or two in another script, give the same. A
/// name that is one word is the alias and stays, and so does the alias of a
/// name that another session shows too: saving then says that it is taken.
/// `target` is the session as it is now, if there is one. Blocking.
pub fn find_alias(
    home: &Path,
    config_dir: &Path,
    target: Option<&Target>,
    session: &mut NewSession,
) {
    let current = match target {
        Some(Target::Ssh(alias)) => Some(alias.as_str()),
        _ => None,
    };
    if session.kind != Kind::Ssh || session.title.is_empty() || current == Some(&session.name) {
        return;
    }
    let except = match target {
        Some(Target::Rdp(id)) => Some(id.as_str()),
        _ => None,
    };
    let shown = |(alias, placement): (String, store::Placement)| {
        current != Some(&alias) && placement.title == session.title
    };
    if store::ssh_placements(home).into_iter().any(shown) {
        return;
    }
    let alias = session.name.clone();
    let numbered = (2..1000).map(|number| format!("{alias}-{number}"));
    let mut names = std::iter::once(alias.clone()).chain(numbered);
    // Its own alias with a number stays, too.
    let free = |name: &String| current == Some(name) || is_free_but(home, config_dir, name, except);
    if let Some(found) = names.find(free) {
        session.name = found;
    }
}

fn ssh_name_is_free(home: &Path, config_dir: &Path, alias: &str) -> bool {
    is_free_but(home, config_dir, alias, None)
}

/// `except`: the RDP profile that is about to go.
fn is_free_but(home: &Path, config_dir: &Path, alias: &str, except: Option<&str>) -> bool {
    let known = ssh_config::load(&home.join(".ssh"), home);
    let (profiles, _) = profile::load_all(config_dir);
    let profile = profiles
        .iter()
        .filter(|p| Some(p.id.as_str()) != except)
        .any(|p| same_name(&p.name, alias) || same_name(&p.id, alias));
    !profile
        && !store::plain_has(config_dir, alias)
        // Also a further name of a Host line, which a session file of
        // lotse_config.d would take over for ssh.
        && !known.hosts.iter().any(|h| h.is_named(alias))
        && ssh_file_of(home, alias).symlink_metadata().is_err()
}

fn set_or_remove(table: &mut Table, key: &str, value: &str) {
    if value.is_empty() {
        table.remove(key);
    } else {
        document::set(table, key, value);
    }
}

/// Turns following of the terminal folder on or off for an SSH session of
/// Lotse, as the check box of the file browser does. Only that line of its
/// file changes.
pub fn set_follow_folder(home: &Path, alias: &str, on: bool) -> Result<(), String> {
    let _guard = store::lock();
    let (path, text) = own_text(home, alias)?;
    let new = ssh_file::with_follow(&text, alias, on)?;
    if new != text {
        replace(&path, &new)?;
    }
    Ok(())
}

/// Stores what the dialog says for a session that exists. A new name of an
/// SSH session is a new file; its tunnels and its places in sessions.toml
/// follow.
pub fn update(
    home: &Path,
    config_dir: &Path,
    target: &Target,
    session: &NewSession,
) -> Result<(), String> {
    if session.problem().is_some() {
        return Err(gettext("The input is not valid."));
    }
    let _guard = store::lock();
    let wanted = session.favorite;
    let session = &to_write(home, config_dir, target, session);
    match target {
        Target::Ssh(alias) => {
            let (path, text) = own_text(home, alias)?;
            // A ProxyCommand may have been written since the dialog read the
            // file: a jump host is never set next to it.
            let on_disk = ssh_file::read(&text, alias)?;
            if !session.ssh.jump.is_empty() && !on_disk.ssh.proxy_command.is_empty() {
                return Err(gettext(
                    "A jump host cannot be set next to the ProxyCommand that was set by hand.",
                ));
            }
            // The port as a plain number, as in a new session.
            let port = session.port().flatten();
            let session = &NewSession {
                port: port.map(|port| port.to_string()).unwrap_or_default(),
                ..session.clone()
            };
            let new = ssh_file::rewrite(&text, alias, session)?;
            // A favorite may have to be taken out of sessions.toml.
            check_followers(config_dir, false)?;
            if session.name == *alias {
                if new != text {
                    replace(&path, &new)?;
                }
            } else {
                if !ssh_name_is_free(home, config_dir, &session.name) {
                    return Err(taken());
                }
                check_followers(config_dir, true)?;
                store::create(&ssh_file_of(home, &session.name), &new).map_err(|err| {
                    if err.kind() == std::io::ErrorKind::AlreadyExists {
                        taken()
                    } else {
                        err.to_string()
                    }
                })?;
                fs::remove_file(&path).map_err(|e| e.to_string())?;
                tunnels::follow(config_dir, alias, Some(&session.name))?;
                refer(
                    config_dir,
                    &Names::ssh(alias),
                    Some(&session.name),
                    true,
                    true,
                )?;
                refer_jump_host(config_dir, alias, Some(&session.name))?;
            }
            if !wanted {
                refer(config_dir, &Names::ssh(&session.name), None, true, false)?;
            }
            mark_jump_host(config_dir, &session.name, session.jump_host)?;
            Ok(())
        }
        Target::Rdp(id) => {
            let (found, profiles) = profile_of(config_dir, id)?;
            let name = session.name.trim();
            let other = profiles.iter().filter(|p| p.id != *id);
            if other
                .clone()
                .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
                || (!same_name(&found.name, name) && store::plain_has(config_dir, name))
            {
                return Err(taken());
            }
            let gateway = session
                .gateway()
                .map_err(|_| gettext("The SSH gateway is not valid."))?;
            // The name of the file stays and keeps meaning the profile.
            let names = Names::rdp(home, &found, false);
            let port: i64 = session
                .port
                .parse()
                .unwrap_or(i64::from(profile::DEFAULT_PORT));
            if !same_name(&found.name, name) {
                check_followers(config_dir, true)?;
            }
            let edit = |document: &mut DocumentMut| {
                let table = document.as_table_mut();
                // What is the default and not written down stays unwritten.
                if name != found.name || table.contains_key("name") {
                    document::set(table, "name", name);
                }
                document::set(table, "host", session.host.as_str());
                if port != i64::from(found.port) || table.contains_key("port") {
                    document::set(table, "port", port);
                }
                set_or_remove(table, "user", &session.user);
                set_or_remove(table, "domain", &session.domain);
                set_or_remove(table, "folder", session.folder.trim());
                if session.favorite != found.favorite || table.contains_key("favorite") {
                    document::set(table, "favorite", session.favorite);
                }
                if session.clipboard != found.clipboard || table.contains_key("clipboard") {
                    document::set(table, "clipboard", session.clipboard.name());
                }
                // The default is not written down, so that it can change.
                if session.decode != Decode::default() || table.contains_key("decode") {
                    document::set(table, "decode", session.decode.name());
                }
                let sign_out = crate::rdp::profile::SIGN_OUT;
                match session.sign_out {
                    Some(on) => document::set(table, sign_out, on),
                    None => {
                        table.remove(sign_out);
                    }
                }
                match session.extras.icon {
                    Some(icon) => document::set(table, crate::extras::ICON, icon.name()),
                    None => {
                        table.remove(crate::extras::ICON);
                    }
                }
                match session.extras.comment.as_str() {
                    "" => {
                        table.remove(crate::extras::COMMENT);
                    }
                    comment => document::set(table, crate::extras::COMMENT, comment),
                }
                match session.extras.mobaxterm_icon {
                    Some(number) => {
                        document::set(table, crate::extras::MOBAXTERM_ICON, i64::from(number));
                    }
                    None => {
                        table.remove(crate::extras::MOBAXTERM_ICON);
                    }
                }
                Gateway::write(gateway.as_ref(), table);
                Ok(())
            };
            document::update(&profile_file(config_dir, id), false, "", edit)
                .map_err(|problem| problem.to_string())?;
            if !same_name(&found.name, name) {
                let new = format!("rdp:{name}");
                refer(config_dir, &names, Some(&new), true, true)?;
            }
            if !wanted {
                let (now, _) = profile_of(config_dir, id)?;
                refer(config_dir, &Names::rdp(home, &now, true), None, true, false)?;
            }
            Ok(())
        }
        Target::Plain(id) => {
            let found = plain_of(config_dir, id)?;
            session
                .gateway()
                .map_err(|_| gettext("The SSH gateway is not valid."))?;
            let new = session.to_plain(id).ok_or_else(not_this_kind)?;
            if new.link.kind() != found.link.kind() {
                return Err(not_this_kind());
            }
            let renamed = !same_name(&found.name, &new.name);
            if renamed && store::plain_name_is_taken(config_dir, &new.name, Some(id)) {
                return Err(taken());
            }
            check_followers(config_dir, false)?;
            let edit = |document: &mut DocumentMut| {
                let table = document.as_table_mut();
                if new.name != found.name || table.contains_key("name") {
                    document::set(table, "name", new.name.as_str());
                }
                match &new.link {
                    Link::Telnet { host, port } => {
                        document::set(table, "host", host.as_str());
                        document::set(table, "port", i64::from(*port));
                    }
                    Link::Vnc {
                        host,
                        port,
                        gateway,
                    } => {
                        document::set(table, "host", host.as_str());
                        document::set(table, "port", i64::from(*port));
                        Gateway::write(gateway.as_ref(), table);
                    }
                    Link::Serial(serial) => {
                        document::set(table, "device", serial.device.as_str());
                        document::set(table, "baud", i64::from(serial.baud));
                        document::set(table, "data-bits", i64::from(serial.data_bits));
                        document::set(table, "parity", serial.parity.name());
                        document::set(table, "stop-bits", i64::from(serial.stop_bits));
                        document::set(table, "flow", serial.flow.name());
                    }
                    Link::Ftp(ftp) => {
                        document::set(table, "host", ftp.host.as_str());
                        document::set(table, "port", i64::from(ftp.port));
                        set_or_remove(table, "user", &ftp.user);
                    }
                    Link::Sftp(target) => {
                        document::set(table, "host", target.host.as_str());
                        set_or_remove(table, "user", target.user.as_deref().unwrap_or_default());
                        match target.port {
                            Some(port) => document::set(table, "port", i64::from(port)),
                            None => {
                                table.remove("port");
                            }
                        }
                    }
                }
                set_or_remove(table, "folder", &new.folder);
                if new.favorite != found.favorite || table.contains_key("favorite") {
                    document::set(table, "favorite", new.favorite);
                }
                new.extras.write(table);
                Ok(())
            };
            document::update(&plain_file(config_dir, id), true, "", edit)
                .map_err(|problem| problem.to_string())?;
            if renamed {
                // What named it by its name names it by its file from now on.
                let names = Names::plain(home, config_dir, &found, false);
                refer(config_dir, &names, Some(&found.key()), true, true)?;
            }
            if !wanted {
                let names = Names::plain(home, config_dir, &new, true);
                refer(config_dir, &names, None, true, false)?;
            }
            Ok(())
        }
    }
}

fn not_this_kind() -> String {
    gettext("The kind of a session cannot be changed.")
}

/// Puts these stations in place of the jump hosts of an SSH session or the
/// SSH gateway of an RDP or VNC session; none removes them. Whether the
/// session changed; an error says why it was left as it is. Blocking.
pub fn set_way(
    home: &Path,
    config_dir: &Path,
    target: &Target,
    stations: &[String],
) -> Result<bool, String> {
    let mut session = read_own(home, config_dir, target)?;
    match session.kind {
        Kind::Ssh => {
            if let Target::Ssh(alias) = target {
                if stations.iter().any(|station| station == alias) {
                    return Err(gettext("It would pass through itself."));
                }
            }
            let jump = crate::chain::join(stations);
            if session.ssh.jump == jump {
                return Ok(false);
            }
            if !jump.is_empty() && !session.ssh.proxy_command.is_empty() {
                return Err(gettext(
                    "A jump host cannot be set next to the ProxyCommand that was set by hand.",
                ));
            }
            session.ssh.jump = jump;
        }
        Kind::Rdp | Kind::Vnc => {
            if session.gateway == stations {
                return Ok(false);
            }
            session.gateway = stations.to_vec();
        }
        _ => return Err(gettext("This kind of session has no jump hosts.")),
    }
    update(home, config_dir, target, &session)?;
    Ok(true)
}

/// Makes a copy under a new name and returns that name. For an SSH session
/// the whole file is copied, with what the user wrote into it; passwords are
/// never copied.
pub fn duplicate(home: &Path, config_dir: &Path, target: &Target) -> Result<String, String> {
    let _guard = store::lock();
    match target {
        Target::Ssh(alias) => {
            let (_, text) = own_text(home, alias)?;
            let mut session = ssh_file::read(&text, alias)?;
            let title = session.title.clone();
            for number in 1..1000 {
                session.name = match number {
                    1 => format!("{alias}-copy"),
                    n => format!("{alias}-copy-{n}"),
                };
                if !title.is_empty() {
                    let name = match number {
                        1 => gettext("{name} (copy)"),
                        _ => gettext("{name} (copy {number})"),
                    };
                    session.title = name
                        .replace("{name}", &title)
                        .replace("{number}", &number.to_string());
                }
                if !ssh_name_is_free(home, config_dir, &session.name) {
                    continue;
                }
                if session.problem().is_some() {
                    return Err(gettext(
                        "The session cannot be copied: its name is too long, or its file holds values that Lotse does not accept.",
                    ));
                }
                let new = ssh_file::rewrite(&text, alias, &session)?;
                let file = ssh_file_of(home, &session.name);
                store::create(&file, &new).map_err(|e| e.to_string())?;
                return Ok(session.name);
            }
            Err(taken())
        }
        Target::Rdp(id) => {
            let (found, profiles) = profile_of(config_dir, id)?;
            let path = profile_file(config_dir, id);
            let text = document::read(&path).map_err(|problem| problem.to_string())?;
            let mut copy: DocumentMut = text
                .unwrap_or_default()
                .parse()
                .map_err(|_| gettext("This profile cannot be read; repair its file first."))?;
            let used = |name: &str| {
                profiles
                    .iter()
                    .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
                    || store::plain_has(config_dir, name)
            };
            for number in 1..1000 {
                let name = match number {
                    1 => gettext("{name} (copy)"),
                    _ => gettext("{name} (copy {number})"),
                };
                let name = name
                    .replace("{name}", &found.name)
                    .replace("{number}", &number.to_string());
                let slug = store::slug(&name);
                if used(&name) || used(&slug) {
                    continue;
                }
                document::set(copy.as_table_mut(), "name", name.as_str());
                let file = profile_file(config_dir, &slug);
                match store::create(&file, &copy.to_string()) {
                    Ok(()) => return Ok(name),
                    Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(err) => return Err(err.to_string()),
                }
            }
            Err(taken())
        }
        Target::Plain(id) => {
            let found = plain_of(config_dir, id)?;
            let path = plain_file(config_dir, id);
            let text = document::read(&path).map_err(|problem| problem.to_string())?;
            let mut copy: DocumentMut = text
                .unwrap_or_default()
                .parse()
                .map_err(|_| gettext("This session cannot be read; repair its file first."))?;
            for number in 1..1000 {
                let name = match number {
                    1 => gettext("{name} (copy)"),
                    _ => gettext("{name} (copy {number})"),
                };
                let name = name
                    .replace("{name}", &found.name)
                    .replace("{number}", &number.to_string());
                let slug = store::slug(&name);
                let taken = |name: &str| store::plain_name_is_taken(config_dir, name, None);
                if taken(&name) || taken(&slug) {
                    continue;
                }
                document::set(copy.as_table_mut(), "name", name.as_str());
                let file = plain_file(config_dir, &slug);
                match store::create(&file, &copy.to_string()) {
                    Ok(()) => return Ok(name),
                    Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(err) => return Err(err.to_string()),
                }
            }
            Err(taken())
        }
    }
}

fn valid_folder(name: &str) -> bool {
    !name.trim().is_empty()
        && name.trim() == name
        && name.len() <= MAX_NAME
        && !name.contains('/')
        && !name.contains(char::is_control)
}

fn bad_folder() -> String {
    gettext("The folder cannot be used.")
}

/// Puts a session into one folder ("A/B"; empty for none) and takes it out of
/// all others. A host from ~/.ssh/config is listed in sessions.toml; other
/// sessions say their folder themselves.
pub fn move_to(
    home: &Path,
    config_dir: &Path,
    target: &Target,
    folder: &str,
) -> Result<(), String> {
    let path = full_path(folder);
    let fits = path.len() <= sessions::MAX_DEPTH && path.iter().all(|name| valid_folder(name));
    if !fits || folder.contains(char::is_control) {
        return Err(bad_folder());
    }
    let folder = path.join("/");
    let _guard = store::lock();
    check_followers(config_dir, false)?;
    match target {
        Target::Ssh(alias) if is_own(home, alias) => {
            let (file, text) = own_text(home, alias)?;
            let mut session = ssh_file::read(&text, alias)?;
            session.folder = folder;
            let new = ssh_file::rewrite(&text, alias, &session)?;
            if new != text {
                replace(&file, &new)?;
            }
            refer(config_dir, &Names::ssh(alias), None, false, true)
        }
        Target::Ssh(alias) => {
            let names = Names::config_host(home, alias);
            let change = |name: &str| names.mean(name).then_some(None);
            edit_tree(config_dir, !path.is_empty(), |document| {
                in_folders(document.as_table_mut(), &change)?;
                if path.is_empty() {
                    return Ok(());
                }
                let table = ensure(document.as_table_mut(), &path)?;
                if table.get("hosts").is_none() {
                    table.insert("hosts", Item::Value(Value::Array(Array::new())));
                }
                let list = table.get_mut("hosts").and_then(Item::as_array_mut);
                list.ok_or_else(not_editable)?.push(alias.as_str());
                Ok(())
            })
        }
        Target::Rdp(id) => {
            let (found, _) = profile_of(config_dir, id)?;
            let edit = |document: &mut DocumentMut| {
                set_or_remove(document.as_table_mut(), "folder", &folder);
                Ok(())
            };
            document::update(&profile_file(config_dir, id), false, "", edit)
                .map_err(|problem| problem.to_string())?;
            refer(
                config_dir,
                &Names::rdp(home, &found, true),
                None,
                false,
                true,
            )
        }
        Target::Plain(id) => {
            let found = plain_of(config_dir, id)?;
            let edit = |document: &mut DocumentMut| {
                set_or_remove(document.as_table_mut(), "folder", &folder);
                Ok(())
            };
            document::update(&plain_file(config_dir, id), true, "", edit)
                .map_err(|problem| problem.to_string())?;
            let names = Names::plain(home, config_dir, &found, true);
            refer(config_dir, &names, None, false, true)
        }
    }
}

/// Deletes a session that Lotse made: its file, its tunnels and its places in
/// sessions.toml. Passwords are for the caller, who knows the password store.
pub fn delete(home: &Path, config_dir: &Path, target: &Target) -> Result<(), String> {
    let _guard = store::lock();
    match target {
        Target::Ssh(alias) => {
            let (path, text) = own_text(home, alias)?;
            // The file goes as a whole: not if it holds more than this session.
            if ssh_file::has_more_blocks(&text, alias)? {
                return Err(gettext(
                    "The file of this session holds further hosts. Delete it by hand.",
                ));
            }
            check_followers(config_dir, true)?;
            fs::remove_file(&path).map_err(|e| e.to_string())?;
            tunnels::follow(config_dir, alias, None)?;
            refer(config_dir, &Names::ssh(alias), None, true, true)?;
            refer_jump_host(config_dir, alias, None)
        }
        Target::Rdp(id) => {
            let (found, _) = profile_of(config_dir, id)?;
            let names = Names::rdp(home, &found, true);
            check_followers(config_dir, true)?;
            fs::remove_file(profile_file(config_dir, id)).map_err(|e| e.to_string())?;
            refer(config_dir, &names, None, true, true)
        }
        Target::Plain(id) => {
            let found = plain_of(config_dir, id)?;
            let names = Names::plain(home, config_dir, &found, true);
            check_followers(config_dir, false)?;
            fs::remove_file(plain_file(config_dir, id)).map_err(|e| e.to_string())?;
            refer(config_dir, &names, None, true, true)
        }
    }
}

/// What the dialog shows for a host of ~/.ssh/config: the block as
/// `ssh_config_edit` reads it, with its place, favorite mark, symbol and look
/// from sessions.toml. `editing` is the setting edit_ssh_config.
pub fn read_config_host(
    home: &Path,
    config_dir: &Path,
    alias: &str,
    editing: bool,
) -> Result<ssh_config_edit::Found, String> {
    let mut found = ssh_config_edit::find(home, alias, editing)?;
    let tree = sessions::load(home, config_dir);
    if let Some(host) = tree.ssh_hosts.iter().find(|h| h.alias == alias) {
        let host = sessions::Host::Ssh(host.clone());
        let folder = sessions::folder_of(&tree.folders, &host).unwrap_or_default();
        found.session.folder = folder.join("/");
        found.session.favorite = tree.favorites.contains(&host);
    }
    found.session.jump_host = tree.jump_hosts.iter().any(|a| a == alias);
    found.session.extras = tree.extras.get(alias).cloned().unwrap_or_default();
    Ok(found)
}

/// Stores the place, the favorite mark, the symbol and the look of a host of
/// ~/.ssh/config in sessions.toml, where they differ from `old`. Nothing of
/// it goes into ~/.ssh/config.
pub fn place_config_host(
    home: &Path,
    config_dir: &Path,
    alias: &str,
    old: &NewSession,
    new: &NewSession,
) -> Result<(), String> {
    let extras = &new.extras;
    if !(extras.comment_ok() && extras.font_ok() && extras.record_ok()) {
        return Err(gettext("The input is not valid."));
    }
    let target = Target::Ssh(alias.to_owned());
    if old.folder.trim() != new.folder.trim() {
        move_to(home, config_dir, &target, new.folder.trim())?;
    }
    let _guard = store::lock();
    if old.jump_host != new.jump_host {
        mark_jump_host(config_dir, alias, new.jump_host)?;
    }
    if old.favorite != new.favorite {
        if new.favorite {
            edit_tree(config_dir, true, |document| {
                let table = document.as_table_mut();
                if table.get("favorites").is_none() {
                    table.insert("favorites", Item::Value(Value::Array(Array::new())));
                }
                let list = table.get_mut("favorites").and_then(Item::as_array_mut);
                let list = list.ok_or_else(not_editable)?;
                if !list.iter().any(|v| v.as_str() == Some(alias)) {
                    list.push(alias);
                }
                Ok(())
            })?;
        } else {
            refer(
                config_dir,
                &Names::config_host(home, alias),
                None,
                true,
                false,
            )?;
        }
    }
    if old.extras != new.extras {
        let none = new.extras.pairs().is_empty() && new.extras.mobaxterm_icon.is_none();
        // Entries by a further name would count again without one by the
        // first name: they go.
        let further = further_names(home, alias);
        edit_tree(config_dir, !none, |document| {
            for name in &further {
                set_config_extras(document.as_table_mut(), name, None)?;
            }
            set_config_extras(document.as_table_mut(), alias, Some(&new.extras))
        })?;
    }
    Ok(())
}

/// Sets or removes the entry of a host in [ssh-host] of sessions.toml; an
/// entry or table that is left empty goes.
fn set_config_extras(
    table: &mut Table,
    alias: &str,
    extras: Option<&Extras>,
) -> Result<(), String> {
    let wanted = extras.filter(|e| !e.pairs().is_empty() || e.mobaxterm_icon.is_some());
    if table.get(sessions::SSH_HOSTS).is_none() {
        if wanted.is_none() {
            return Ok(());
        }
        let mut hosts = Table::new();
        hosts.set_implicit(true);
        table.insert(sessions::SSH_HOSTS, Item::Table(hosts));
    }
    let hosts = table
        .get_mut(sessions::SSH_HOSTS)
        .and_then(Item::as_table_mut)
        .ok_or_else(not_editable)?;
    match wanted {
        Some(extras) => {
            if hosts.get(alias).is_none() {
                hosts.insert(alias, Item::Table(Table::new()));
            }
            let entry = hosts
                .get_mut(alias)
                .and_then(Item::as_table_mut)
                .ok_or_else(not_editable)?;
            extras.write(entry);
        }
        None => {
            hosts.remove(alias);
        }
    }
    if hosts.is_empty() {
        table.remove(sessions::SSH_HOSTS);
    }
    Ok(())
}

/// Deletes the block of a host of ~/.ssh/config, as the plan that was shown
/// says, and then its places, favorite mark and look in sessions.toml, and
/// its saved tunnels where `tunnels` says so. `stamp` names a copy that is
/// made first (once per run and file).
pub fn delete_config_host(
    config_dir: &Path,
    found: &ssh_config_edit::Found,
    plan: &ssh_config_edit::Plan,
    stamp: &str,
    tunnels: bool,
) -> Result<ssh_config_edit::Written, String> {
    let _guard = store::lock();
    check_followers(config_dir, tunnels)?;
    let written = ssh_config_edit::write(found, plan, stamp)?;
    if written == ssh_config_edit::Written::Changed {
        return Ok(written);
    }
    let alias = &found.alias;
    if tunnels {
        tunnels::follow(config_dir, alias, None)?;
    }
    refer(config_dir, &Names::ssh(alias), None, true, true)?;
    refer_jump_host(config_dir, alias, None)?;
    edit_tree(config_dir, false, |document| {
        set_config_extras(document.as_table_mut(), alias, None)
    })?;
    Ok(written)
}

/// How many tunnels are saved for the session `alias`.
pub fn tunnel_count(config_dir: &Path, alias: &str) -> usize {
    tunnels::load(config_dir)
        .map(|saved| saved.iter().filter(|s| s.session == alias).count())
        .unwrap_or(0)
}

/// The sessions that go through `alias` as a jump host or SSH gateway, by
/// their names.
pub fn jump_references(home: &Path, config_dir: &Path, alias: &str) -> Vec<String> {
    let tree = sessions::load(home, config_dir);
    // By any name of its Host line (GitHub issue 4).
    let mut meant = further_names(home, alias);
    meant.push(alias.to_owned());
    let through = |stations: &[String]| {
        stations
            .iter()
            .any(|station| meant.contains(&crate::chain::target(station).host))
    };
    let mut names = Vec::new();
    for host in &tree.ssh_hosts {
        if host.alias == alias {
            continue;
        }
        let jump = if tree.own_ssh.contains(&host.alias) {
            own_text(home, &host.alias)
                .and_then(|(_, text)| ssh_file::read(&text, &host.alias))
                .map(|s| s.ssh.jump)
        } else {
            ssh_config_edit::find(home, &host.alias, false).map(|f| f.session.ssh.jump)
        };
        if jump.is_ok_and(|jump| through(&crate::chain::split(&jump))) {
            names.push(host.alias.clone());
        }
    }
    for profile in &tree.rdp_profiles {
        if profile
            .gateway
            .as_ref()
            .is_some_and(|g| through(g.stations()))
        {
            names.push(profile.name.clone());
        }
    }
    for session in &tree.plain {
        if let Link::Vnc {
            gateway: Some(g), ..
        } = &session.link
        {
            if through(g.stations()) {
                names.push(session.name.clone());
            }
        }
    }
    names
}

fn exists(nodes: &[Node], path: &[String]) -> bool {
    let Some((first, rest)) = path.split_first() else {
        return true;
    };
    nodes.iter().any(|node| {
        matches!(node, Node::Folder { name, children, .. } if name == first && exists(children, rest))
    })
}

fn folder_taken() -> String {
    gettext("A folder of this name exists already.")
}

/// Makes an empty folder; it is written into sessions.toml.
pub fn create_folder(home: &Path, config_dir: &Path, path: &[String]) -> Result<(), String> {
    if path.is_empty() || !path.iter().all(|name| valid_folder(name)) {
        return Err(bad_folder());
    }
    let _guard = store::lock();
    if exists(&sessions::load(home, config_dir).folders, path) {
        return Err(folder_taken());
    }
    edit_tree(config_dir, true, |document| {
        ensure(document.as_table_mut(), path).map(|_| ())
    })
}

/// Gives a folder a symbol, or takes it away. The folder is written into
/// sessions.toml if it is only there through the place of a session.
pub fn set_folder_icon(
    home: &Path,
    config_dir: &Path,
    path: &[String],
    icon: Option<crate::extras::Icon>,
) -> Result<(), String> {
    let _guard = store::lock();
    if path.is_empty() || !exists(&sessions::load(home, config_dir).folders, path) {
        return Err(gettext("The folder does not exist."));
    }
    edit_tree(config_dir, icon.is_some(), |document| {
        let table = document.as_table_mut();
        match icon {
            Some(icon) => document::set(ensure(table, path)?, crate::extras::ICON, icon.name()),
            None => {
                if let Some(found) = entry(table, path)? {
                    found.remove(crate::extras::ICON);
                }
            }
        }
        Ok(())
    })
}

/// The names of a folder path as it is written, however deep.
fn full_path(folder: &str) -> Vec<String> {
    let names = folder.split('/').map(str::trim);
    names
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// New folders for the sessions that name their folder themselves, where `new`
/// has one for the folders they are in. Nothing is written yet, so that a file
/// that cannot be changed stops the whole change before it starts.
struct Plan {
    ssh: Vec<(PathBuf, String)>,
    rdp: Vec<(String, String)>,
}

fn plan_folders(
    home: &Path,
    config_dir: &Path,
    new: &dyn Fn(&[String]) -> Option<Vec<String>>,
) -> Result<Plan, String> {
    check_followers(config_dir, false)?;
    let parts = |folder: &str| -> Vec<String> {
        full_path(folder)
            .iter()
            .map(|name| printable(name))
            .collect()
    };
    let mut plan = Plan {
        ssh: Vec::new(),
        rdp: Vec::new(),
    };
    for (alias, placement) in store::ssh_placements(home) {
        let Some(folder) = new(&parts(&placement.folder)) else {
            continue;
        };
        let named = |text: String| format!("{}: {text}", printable(&alias));
        let (file, text) = own_text(home, &alias).map_err(named)?;
        let mut session = ssh_file::read(&text, &alias).map_err(named)?;
        session.folder = folder.join("/");
        let changed = ssh_file::rewrite(&text, &alias, &session).map_err(named)?;
        plan.ssh.push((file, changed));
    }
    let (profiles, _) = profile::load_all(config_dir);
    for found in profiles {
        if let Some(folder) = new(&parts(&found.folder)) {
            plan.rdp.push((found.id, folder.join("/")));
        }
    }
    Ok(plan)
}

fn carry_out(config_dir: &Path, plan: Plan) -> Result<(), String> {
    for (file, text) in plan.ssh {
        replace(&file, &text)?;
    }
    for (id, folder) in plan.rdp {
        let edit = |document: &mut DocumentMut| {
            set_or_remove(document.as_table_mut(), "folder", &folder);
            Ok(())
        };
        document::update(&profile_file(config_dir, &id), false, "", edit)
            .map_err(|problem| problem.to_string())?;
    }
    Ok(())
}

/// Renames a folder: in sessions.toml and in every session that names it.
pub fn rename_folder(
    home: &Path,
    config_dir: &Path,
    path: &[String],
    name: &str,
) -> Result<(), String> {
    let Some((old, parent)) = path.split_last() else {
        return Err(bad_folder());
    };
    if !valid_folder(name) {
        return Err(bad_folder());
    }
    if old == name {
        return Ok(());
    }
    let _guard = store::lock();
    let mut renamed = parent.to_vec();
    renamed.push(name.to_owned());
    if exists(&sessions::load(home, config_dir).folders, &renamed) {
        return Err(folder_taken());
    }
    let plan = plan_folders(home, config_dir, &|folder| {
        folder.starts_with(path).then(|| {
            let mut new = renamed.clone();
            new.extend_from_slice(&folder[path.len()..]);
            new
        })
    })?;
    edit_tree(config_dir, false, |document| {
        if let Some(table) = entry(document.as_table_mut(), path)? {
            document::set(table, "name", name);
        }
        Ok(())
    })?;
    carry_out(config_dir, plan)
}

/// All names in the lists of a folder and of the folders below it.
fn listed(table: &Table, out: &mut Vec<String>) {
    let hosts = table.get("hosts").and_then(Item::as_array);
    let names = hosts.into_iter().flat_map(Array::iter);
    out.extend(names.filter_map(Value::as_str).map(str::to_owned));
    let below = table.get("folder").and_then(Item::as_array_of_tables);
    for folder in below.into_iter().flat_map(ArrayOfTables::iter) {
        listed(folder, out);
    }
}

/// Deletes a folder and the folders in it. No session is deleted: they all
/// move to the folder above.
pub fn delete_folder(home: &Path, config_dir: &Path, path: &[String]) -> Result<(), String> {
    let Some((name, parent)) = path.split_last() else {
        return Err(bad_folder());
    };
    let _guard = store::lock();
    let plan = plan_folders(home, config_dir, &|folder| {
        folder.starts_with(path).then(|| parent.to_vec())
    })?;
    edit_tree(config_dir, false, |document| {
        let Some(above) = entry(document.as_table_mut(), parent)? else {
            return Ok(());
        };
        let Some(list) = folders(above)? else {
            return Ok(());
        };
        let Some(index) = list.iter().position(|t| names(t).as_ref() == Some(name)) else {
            return Ok(());
        };
        let mut hosts = Vec::new();
        if let Some(table) = list.get(index) {
            listed(table, &mut hosts);
        }
        list.remove(index);
        if list.is_empty() {
            above.remove("folder");
        }
        // At the top there is no list: a session without a folder shows there
        // by itself if it is Lotse's, and under "SSH configuration" otherwise.
        if parent.is_empty() || hosts.is_empty() {
            return Ok(());
        }
        if above.get("hosts").is_none() {
            above.insert("hosts", Item::Value(Value::Array(Array::new())));
        }
        let into = above.get_mut("hosts").and_then(Item::as_array_mut);
        let into = into.ok_or_else(not_editable)?;
        for host in hosts {
            if !into.iter().any(|value| value.as_str() == Some(&host)) {
                into.push(host);
            }
        }
        Ok(())
    })?;
    carry_out(config_dir, plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plain::Parity;

    struct Home(crate::testdir::TestDir);

    const WEB: &str = "# Managed by Lotse.\n# lotse-folder: Prod/Web\nHost web1\n    HostName web1.example.org\n    Compression yes\n";
    const OFFICE: &str = "# my pc\nname = 'Office PC'   # shown\nhost = 'pc17.example.org'\nfolder = 'Prod/Desk'\nextra = 1\n";
    const TREE: &str = "# mine\nfavorites = [\n  'legacy',   # old\n  'web1',\n  'rdp:Office PC',\n]\n\n[[folder]]\nname = 'Prod'\nhosts = ['legacy', 'web1']\n\n# inner\n[[folder.folder]]\nname = 'Old'\nhosts = ['legacy', 'office']\n\n[[folder]]\nname = 'Lab'\n";
    const TUNNELS: &str = "# t\n\n[[tunnel]]\nsession = 'web1'\nkind = 'dynamic'\nlisten = 1080\n\n[[tunnel]]\nsession = 'legacy'\nkind = 'dynamic'\nlisten = 1081\n";

    impl Home {
        fn new(name: &str) -> Self {
            let home = crate::testdir::TestDir::new(&format!("manage-{name}"));
            let this = Self(home);
            fs::create_dir_all(this.0.join(".ssh/lotse_config.d")).expect("dir");
            fs::create_dir_all(this.config().join("lotse/rdp.d")).expect("dir");
            let config =
                "Include lotse_config.d/*.conf\n\nHost legacy\n    HostName l.example.org\n";
            fs::write(this.0.join(".ssh/config"), config).expect("write");
            fs::write(this.ssh("web1"), WEB).expect("write");
            fs::write(this.rdp("office"), OFFICE).expect("write");
            fs::write(sessions_file(&this.config()), TREE).expect("write");
            fs::write(this.config().join("lotse/tunnels.toml"), TUNNELS).expect("write");
            this
        }

        fn config(&self) -> PathBuf {
            self.0.join(".config")
        }

        fn ssh(&self, alias: &str) -> PathBuf {
            ssh_file_of(&self.0, alias)
        }

        fn rdp(&self, id: &str) -> PathBuf {
            profile_file(&self.config(), id)
        }

        fn tree(&self) -> String {
            fs::read_to_string(sessions_file(&self.config())).expect("read")
        }

        fn tunnels(&self) -> String {
            fs::read_to_string(self.config().join("lotse/tunnels.toml")).expect("read")
        }

        /// The folders of the tree as the user sees them: "Prod(Web(web1))".
        fn shown(&self) -> String {
            fn text(nodes: &[Node]) -> String {
                let one = |node: &Node| match node {
                    Node::Host(host) => host.name().to_owned(),
                    Node::Folder { name, children, .. } => format!("{name}({})", text(children)),
                };
                nodes.iter().map(one).collect::<Vec<_>>().join(" ")
            }
            let tree = sessions::load(&self.0, &self.config());
            assert_eq!(tree.problems, Vec::<String>::new());
            text(&tree.folders)
        }

        fn favorites(&self) -> Vec<String> {
            let tree = sessions::load(&self.0, &self.config());
            tree.favorites.iter().map(|h| h.name().to_owned()).collect()
        }
    }

    fn path(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    const START: &str = "Lab() Prod(Desk(Office PC) Old(legacy Office PC) Web(web1) legacy web1)";

    /// A name that is not one word (GitHub issue 59): ssh gets a word, Lotse
    /// shows the name; edited, copied and filtered.
    #[test]
    fn an_ssh_session_has_a_name_of_several_words() {
        let home = Home::new("title");
        let (h, c) = (&home.0, &home.config());
        let mut session = read(h, c, &Target::Ssh("web1".into())).expect("read");
        assert_eq!((session.title.as_str(), session.shown_name()), ("", "web1"));
        session.set_name(" Web Server 1 ");
        assert_eq!(
            (session.name.as_str(), session.title.as_str()),
            ("Web-Server-1", "Web Server 1")
        );
        update(h, c, &Target::Ssh("web1".into()), &session).expect("rename");
        let file = || fs::read_to_string(home.ssh("Web-Server-1")).expect("file");
        assert!(
            file().contains("# lotse-name: Web Server 1\n"),
            "{}",
            file()
        );
        assert!(file().contains("\nHost Web-Server-1\n"), "{}", file());
        assert!(home.tunnels().contains("\"Web-Server-1\""));
        assert!(home.favorites().contains(&"Web Server 1".to_owned()));
        let target = Target::Ssh("Web-Server-1".into());
        assert_eq!(read(h, c, &target).expect("read").title, "Web Server 1");
        // Lotse's own comment, not one written by hand.
        let text = file();
        assert!(
            !ssh_file::by_hand(&text, "Web-Server-1")
                .expect("by hand")
                .iter()
                .any(|line| line.contains("lotse-name"))
        );
        // Found by both names.
        let tree = sessions::load(h, c);
        for name in ["Web Server 1", "Web-Server-1"] {
            let host = tree.host_named(name).expect("host");
            assert_eq!(host.key(), "Web-Server-1");
            let found = tree.filtered(&name.to_lowercase()).ssh_hosts;
            assert_eq!(found.len(), 1, "{name}");
        }
        // Copies are named after the name.
        for (alias, title) in [
            ("Web-Server-1-copy", "Web Server 1 (copy)"),
            ("Web-Server-1-copy-2", "Web Server 1 (copy 2)"),
        ] {
            assert_eq!(duplicate(h, c, &target).as_deref(), Ok(alias));
            let copy = read(h, c, &Target::Ssh(alias.into())).expect("copy");
            assert_eq!(copy.title, title);
        }
        // The same word: only the name shown changes, and no file moves.
        let mut session = read(h, c, &target).expect("read");
        session.set_name("Web & Server 1");
        update(h, c, &target, &session).expect("update");
        assert!(file().contains("# lotse-name: Web & Server 1\n"));
        // Another name with the same word gets a number; the same name is
        // refused; the alias of the session itself is no other one.
        let other = |typed: &str, target: Option<&Target>| {
            let mut other = session.clone();
            other.set_name(typed);
            find_alias(h, c, target, &mut other);
            other
        };
        assert_eq!(other("Web, Server 1", None).name, "Web-Server-1-2");
        // Windows and macOS keep "web-server-1" and "Web-Server-1" in one file.
        let one_file = home.ssh("WEB-SERVER-1").exists();
        let lower = ["web-server-1", "web-server-1-2"][usize::from(one_file)];
        assert_eq!(other("web & server 1", None).name, lower);
        assert_eq!(other("Web, Server 1", Some(&target)).name, "Web-Server-1");
        assert_eq!(other("Web & Server 1", None).name, "Web-Server-1");
        assert!(store::save(h, c, &other("Web & Server 1", None), None).is_err());
        assert_eq!(other("\u{6771}\u{4eac}", None).name, "session");
        store::save(h, c, &other("\u{6771}\u{4eac}", None), None).expect("first");
        let second = other("\u{5927}\u{962a}", None);
        assert_eq!(second.name, "session-2");
        store::save(h, c, &second, None).expect("second");
        // One word again: the comment goes.
        session.set_name("Web-Server-1");
        update(h, c, &target, &session).expect("update");
        assert!(!file().contains("lotse-name"), "{}", file());
        // Nothing that would end the line; nothing without a name.
        for typed in ["a\nProxyCommand x", ""] {
            session.set_name(typed);
            assert_eq!(
                session.problem(),
                Some(crate::store::Field::Name),
                "{typed}"
            );
        }
    }

    /// Sessions offered first as jump hosts (GitHub issue 30): marked in the
    /// dialog, renamed and deleted with the session, for both kinds of
    /// hosts, and only in sessions.toml.
    #[test]
    fn jump_host_marks_follow_the_session() {
        let home = Home::new("jump-mark");
        let (h, c) = (&home.0, &home.config());
        let jumps = || sessions::load(h, c).jump_hosts;
        let web = Target::Ssh("web1".into());
        let mut session = read(h, c, &web).expect("read");
        assert!(!session.jump_host);
        session.jump_host = true;
        update(h, c, &web, &session).expect("mark");
        assert_eq!(jumps(), ["web1"]);
        assert!(read(h, c, &web).expect("read").jump_host);
        assert!(
            !fs::read_to_string(home.ssh("web1"))
                .expect("read")
                .contains("jump")
        );
        // Renamed: the mark goes along.
        session.name = "web9".into();
        update(h, c, &web, &session).expect("rename");
        assert_eq!(jumps(), ["web9"]);
        let web9 = Target::Ssh("web9".into());
        session.jump_host = false;
        update(h, c, &web9, &session).expect("off");
        assert!(jumps().is_empty());
        // Deleted: the mark goes too.
        session.jump_host = true;
        update(h, c, &web9, &session).expect("mark");
        delete(h, c, &web9).expect("delete");
        assert!(jumps().is_empty());
        assert!(!home.tree().contains("web9"), "{}", home.tree());
        // A host of ~/.ssh/config: in sessions.toml, never in its file.
        let found = read_config_host(h, c, "legacy", true).expect("legacy");
        assert!(!found.session.jump_host);
        let mut marked = found.session.clone();
        marked.jump_host = true;
        place_config_host(h, c, "legacy", &found.session, &marked).expect("place");
        assert_eq!(jumps(), ["legacy"]);
        let found = read_config_host(h, c, "legacy", true).expect("legacy");
        assert!(found.session.jump_host);
        let config = fs::read_to_string(h.join(".ssh/config")).expect("config");
        assert!(!config.contains("jump"), "{config}");
        // What sessions.toml says otherwise stays.
        assert!(home.tree().starts_with("# mine\n"), "{}", home.tree());
        // A value that is no list, and a name that is no SSH session.
        let tree = home
            .tree()
            .replace("jump-hosts = [\"legacy\"]", "jump-hosts = 'legacy'");
        fs::write(sessions_file(c), tree).expect("write");
        let problems = sessions::load(h, c).problems;
        assert!(
            problems
                .iter()
                .any(|p| p.contains("jump-hosts must be a list")),
            "{problems:?}"
        );
        let tree = home.tree().replace(
            "jump-hosts = 'legacy'",
            "jump-hosts = ['rdp:Office PC', 'ghost']",
        );
        fs::write(sessions_file(c), tree).expect("write");
        let loaded = sessions::load(h, c);
        assert!(loaded.jump_hosts.is_empty());
        assert_eq!(loaded.problems.len(), 2, "{:?}", loaded.problems);
    }

    /// Jump hosts and gateways set, replaced and removed afterwards, as for
    /// a folder or a selection.
    #[test]
    fn jump_hosts_and_gateways_are_set_and_removed() {
        let home = Home::new("set-way");
        let (h, c) = (&home.0, &home.config());
        let web = Target::Ssh("web1".into());
        let office = Target::Rdp("office".into());
        let two = path(&["CORP\\me@bastion.example.org:2222", "inner"]);
        assert_eq!(set_way(h, c, &web, &two), Ok(true));
        assert_eq!(set_way(h, c, &web, &two), Ok(false));
        let text = fs::read_to_string(home.ssh("web1")).expect("read");
        assert!(
            text.contains("    ProxyJump CORP\\me@bastion.example.org:2222,inner\n"),
            "{text}"
        );
        // What else the file says stays.
        assert!(text.contains("    Compression yes\n"), "{text}");
        assert_eq!(set_way(h, c, &office, &two), Ok(true));
        assert_eq!(read(h, c, &office).expect("read").gateway, two);
        let rdp = fs::read_to_string(home.rdp("office")).expect("read");
        assert!(rdp.contains("extra = 1"), "{rdp}");
        // Removed.
        assert_eq!(set_way(h, c, &web, &[]), Ok(true));
        assert_eq!(read(h, c, &web).expect("read").ssh.jump, "");
        assert_eq!(set_way(h, c, &office, &[]), Ok(true));
        assert!(read(h, c, &office).expect("read").gateway.is_empty());
        // Not through itself, not beside a ProxyCommand set by hand.
        assert!(set_way(h, c, &web, &path(&["web1"])).is_err());
        let with_proxy = WEB.replace("Compression yes", "ProxyCommand nc %h %p");
        fs::write(home.ssh("web1"), with_proxy).expect("write");
        assert!(set_way(h, c, &web, &path(&["j1"])).is_err());
        assert_eq!(set_way(h, c, &web, &[]), Ok(false));
        assert_eq!(home.shown(), START);
    }

    #[test]
    fn a_host_of_the_ssh_configuration_is_edited_placed_and_deleted() {
        let home = Home::new("config-host");
        let config = home.config();
        let ssh_config = home.0.join(".ssh/config");
        let found = read_config_host(&home.0, &config, "legacy", true).expect("read");
        assert_eq!(found.lock, None);
        assert_eq!(found.session.host, "l.example.org");
        assert_eq!(found.session.folder, "Prod");
        assert!(found.session.favorite);
        // Symbol, comment, place and mark go into sessions.toml only.
        let before = fs::read(&ssh_config).expect("read");
        let mut new = found.session.clone();
        new.extras.icon = Some(crate::extras::Icon::Database);
        new.extras.comment = "old box".into();
        new.favorite = false;
        new.folder = "Lab".into();
        place_config_host(&home.0, &config, "legacy", &found.session, &new).expect("place");
        assert_eq!(fs::read(&ssh_config).expect("read"), before);
        let again = read_config_host(&home.0, &config, "legacy", true).expect("read");
        assert_eq!(again.session.extras, new.extras);
        assert_eq!(again.session.folder, "Lab");
        assert!(!again.session.favorite);
        let tree = home.tree();
        assert!(tree.contains("[ssh-host.legacy]"), "{tree}");
        // Nothing changed: sessions.toml stays as it is.
        place_config_host(&home.0, &config, "legacy", &again.session, &again.session)
            .expect("place");
        assert_eq!(home.tree(), tree);
        // Who goes through it.
        let web = WEB.replace("Compression yes", "ProxyJump admin@legacy:22");
        fs::write(home.ssh("web1"), web).expect("write");
        assert_eq!(jump_references(&home.0, &config, "legacy"), ["web1"]);
        // Deleted: the block, then its entries in sessions.toml.
        let plan = ssh_config_edit::plan_delete(&again).expect("plan");
        // Its saved tunnel goes only when asked to.
        assert_eq!(tunnel_count(&config, "legacy"), 1);
        let written = delete_config_host(&config, &again, &plan, "2026-12-03-120000", true);
        assert!(
            matches!(written, Ok(ssh_config_edit::Written::Done(Some(_)))),
            "{written:?}"
        );
        assert_eq!(
            fs::read_to_string(&ssh_config).expect("read"),
            "Include lotse_config.d/*.conf\n\n"
        );
        let tree = home.tree();
        assert!(!tree.contains("legacy"), "{tree}");
        assert!(read_config_host(&home.0, &config, "legacy", true).is_err());
        assert_eq!(tunnel_count(&config, "legacy"), 0);
        assert_eq!(tunnel_count(&config, "web1"), 1);
        // Not asked to: its own tunnels stay as well.
        fs::write(&ssh_config, "Host other\n    HostName o.example.org\n").expect("write");
        let saved = fs::read_to_string(home.config().join("lotse/tunnels.toml")).expect("read");
        let saved =
            format!("{saved}\n[[tunnel]]\nsession = 'other'\nkind = 'dynamic'\nlisten = 1082\n");
        fs::write(home.config().join("lotse/tunnels.toml"), saved).expect("write");
        assert_eq!(tunnel_count(&config, "other"), 1);
        let other = read_config_host(&home.0, &config, "other", true).expect("read");
        let plan = ssh_config_edit::plan_delete(&other).expect("plan");
        delete_config_host(&config, &other, &plan, "2026-12-03-120001", false).expect("delete");
        assert_eq!(tunnel_count(&config, "other"), 1);
        assert_eq!(tunnel_count(&config, "web1"), 1);
    }

    /// A Host line of several names is one session (GitHub issue 4): no
    /// name of it is free, and what sessions.toml holds by a further name
    /// belongs to it.
    #[test]
    fn every_name_of_a_host_line_is_its_session() {
        let home = Home::new("further");
        let config = home.config();
        let ssh_config =
            "Include lotse_config.d/*.conf\n\nHost db1 db2\n    HostName db.example.org\n";
        fs::write(home.0.join(".ssh/config"), ssh_config).expect("write");
        // As an older version kept it: by the further name.
        let tree = "favorites = ['db2']\n\n[[folder]]\nname = 'Prod'\nhosts = ['db2']\n\n\
                    [ssh-host.db2]\ncomment = 'old'\n";
        fs::write(sessions_file(&config), tree).expect("write");
        // Neither name is free for another session.
        let web = Target::Ssh("web1".into());
        let mut session = read(&home.0, &config, &web).expect("read");
        for name in ["db1", "db2"] {
            session.name = name.into();
            assert_eq!(update(&home.0, &config, &web, &session), Err(taken()));
            assert!(!home.ssh(name).exists());
        }
        assert_eq!(fs::read_to_string(home.ssh("web1")).expect("read"), WEB);
        // Place, mark and extras by the further name are found.
        let found = read_config_host(&home.0, &config, "db1", true).expect("read");
        assert_eq!(found.session.folder, "Prod");
        assert!(found.session.favorite);
        assert_eq!(found.session.extras.comment, "old");
        // And go when changed: the entries are then by the first name.
        let mut new = found.session.clone();
        new.favorite = false;
        new.extras.comment = "new".into();
        place_config_host(&home.0, &config, "db1", &found.session, &new).expect("place");
        let tree = home.tree();
        assert!(!tree.contains("[ssh-host.db2]"), "{tree}");
        assert!(tree.contains("[ssh-host.db1]"), "{tree}");
        assert!(home.favorites().is_empty(), "{tree}");
        move_to(&home.0, &config, &Target::Ssh("db1".into()), "Lab").expect("move");
        let tree = home.tree();
        assert!(!tree.contains("'db2'"), "{tree}");
        let again = read_config_host(&home.0, &config, "db1", true).expect("read");
        assert_eq!(again.session.folder, "Lab");
        assert_eq!(again.session.extras.comment, "new");
        assert_eq!(home.shown(), "Lab(db1) Prod(Desk(Office PC) Web(web1))");
        // Who goes through it by the further name goes through it.
        let web = WEB.replace("Compression yes", "ProxyJump db2");
        fs::write(home.ssh("web1"), web).expect("write");
        assert_eq!(jump_references(&home.0, &config, "db1"), ["web1"]);
        assert_eq!(
            fs::read_to_string(home.0.join(".ssh/config")).expect("read"),
            ssh_config
        );
    }

    #[test]
    fn a_line_break_never_reaches_a_session_file_of_lotse() {
        let home = Home::new("break");
        let config = home.config();
        let web = Target::Ssh("web1".into());
        let session = read(&home.0, &config, &web).expect("read");
        let evil = "web1.example.org\n    ProxyCommand touch /tmp/x";
        let changes: [&dyn Fn(&mut NewSession); 10] = [
            &|s| s.host = evil.into(),
            &|s| s.user = evil.into(),
            &|s| s.port = evil.into(),
            &|s| s.folder = evil.into(),
            &|s| s.ssh.key_file = evil.into(),
            &|s| s.ssh.jump = evil.into(),
            &|s| s.ssh.command = evil.into(),
            &|s| s.ssh.keepalive = evil.into(),
            &|s| s.extras.comment = evil.into(),
            &|s| s.extras.record_to = format!("/{evil}"),
        ];
        for change in changes {
            let mut wrong = session.clone();
            change(&mut wrong);
            assert!(update(&home.0, &config, &web, &wrong).is_err());
            assert_eq!(fs::read_to_string(home.ssh("web1")).expect("read"), WEB);
        }
        let mut wrong = session.clone();
        wrong.extras.terminal_font = "Hack\nProxyCommand x 12".to_owned();
        assert!(update(&home.0, &config, &web, &wrong).is_err());
        assert_eq!(fs::read_to_string(home.ssh("web1")).expect("read"), WEB);
    }

    #[test]
    fn an_ssh_session_is_edited_renamed_and_deleted() {
        let home = Home::new("ssh");
        let config = home.config();
        assert_eq!(home.shown(), START);
        let web = Target::Ssh("web1".into());
        let mut session = read(&home.0, &config, &web).expect("read");
        assert_eq!(
            (session.host.as_str(), session.folder.as_str()),
            ("web1.example.org", "Prod/Web")
        );
        // Nothing changed: nothing written.
        assert!(session.favorite);
        update(&home.0, &config, &web, &session).expect("update");
        assert_eq!(fs::read_to_string(home.ssh("web1")).expect("read"), WEB);
        assert_eq!(home.favorites(), ["legacy", "web1", "Office PC"]);
        session.user = "me".into();
        session.ssh.agent = true;
        update(&home.0, &config, &web, &session).expect("update");
        let text = fs::read_to_string(home.ssh("web1")).expect("read");
        assert_eq!(text, format!("{WEB}    User me\n    ForwardAgent yes\n"));
        assert_eq!(home.tree(), TREE);
        // A new name: the file, the tunnels and the places follow.
        session.name = "web9".into();
        update(&home.0, &config, &web, &session).expect("update");
        assert!(!home.ssh("web1").exists());
        let moved = fs::read_to_string(home.ssh("web9")).expect("read");
        assert_eq!(moved, text.replace("Host web1", "Host web9"));
        assert_eq!(home.tunnels(), TUNNELS.replace("'web1'", "\"web9\""));
        assert_eq!(home.tree(), TREE.replace("'web1'", "\"web9\""));
        assert_eq!(home.shown(), START.replace("web1", "web9"));
        // Names that are taken, and hosts that are not Lotse's.
        session.name = "legacy".into();
        let web = Target::Ssh("web9".into());
        assert_eq!(update(&home.0, &config, &web, &session), Err(taken()));
        session.name = "office".into();
        assert_eq!(update(&home.0, &config, &web, &session), Err(taken()));
        let legacy = Target::Ssh("legacy".into());
        assert!(read(&home.0, &config, &legacy).is_err());
        assert!(update(&home.0, &config, &legacy, &session).is_err());
        assert!(delete(&home.0, &config, &legacy).is_err());
        assert!(duplicate(&home.0, &config, &legacy).is_err());
        assert!(read(&home.0, &config, &Target::Ssh("../config".into())).is_err());
        // Not a favorite any more: also where sessions.toml said so.
        session.name = "web9".into();
        session.favorite = false;
        update(&home.0, &config, &web, &session).expect("update");
        assert_eq!(home.favorites(), ["legacy", "Office PC"]);
        // A copy has everything, under a free name.
        assert_eq!(
            duplicate(&home.0, &config, &web).as_deref(),
            Ok("web9-copy")
        );
        assert_eq!(
            duplicate(&home.0, &config, &web).as_deref(),
            Ok("web9-copy-2")
        );
        let copy = fs::read_to_string(home.ssh("web9-copy-2")).expect("read");
        assert_eq!(copy, moved.replace("Host web9", "Host web9-copy-2"));
        // Deleted: nothing names it any more, and nothing else is gone.
        delete(&home.0, &config, &web).expect("delete");
        assert!(!home.ssh("web9").exists());
        assert!(!home.tunnels().contains("web9") && home.tunnels().contains("legacy"));
        assert!(!home.tree().contains("web9"));
        assert!(home.tree().contains("'legacy',   # old\n") && home.tree().contains("# inner"));
        // The two copies come in the order of the directory.
        let shown = home
            .shown()
            .replace("web9-copy-2 web9-copy", "web9-copy web9-copy-2");
        assert_eq!(
            shown,
            "Lab() Prod(Desk(Office PC) Old(legacy Office PC) Web(web9-copy web9-copy-2) legacy)"
        );
        // The comment behind a name stays when the name after it goes.
        let listed =
            "favorites = [\n  'legacy',   # old\n  'web9-copy', # new\n  'web9-copy-2',\n]\n";
        fs::write(sessions_file(&config), listed).expect("write");
        delete(&home.0, &config, &Target::Ssh("web9-copy".into())).expect("delete");
        assert_eq!(
            home.tree(),
            "favorites = [\n  'legacy',   # old\n  'web9-copy-2',\n]\n"
        );
        delete(&home.0, &config, &Target::Ssh("web9-copy-2".into())).expect("delete");
        assert_eq!(home.tree(), "favorites = [\n  'legacy',   # old\n]\n");
        let ssh_config = fs::read_to_string(home.0.join(".ssh/config")).expect("read");
        assert!(ssh_config.starts_with("Include lotse_config.d/*.conf\n\nHost legacy\n"));
    }

    #[test]
    fn following_is_turned_on_and_off_with_one_line() {
        let home = Home::new("follow");
        let path = home.ssh("web1");
        set_follow_folder(&home.0, "web1", true).expect("on");
        let on = fs::read_to_string(&path).expect("read");
        assert_eq!(
            on,
            "# Managed by Lotse.\n# lotse-folder: Prod/Web\n# lotse-follow-folder: yes\nHost web1\n    HostName web1.example.org\n    Compression yes\n"
        );
        assert!(ssh_file::extras(&on).follow_folder);
        // Again: nothing changes.
        set_follow_folder(&home.0, "web1", true).expect("on");
        assert_eq!(fs::read_to_string(&path).expect("read"), on);
        set_follow_folder(&home.0, "web1", false).expect("off");
        assert_eq!(fs::read_to_string(&path).expect("read"), WEB);
        // Without marks, with CRLF: right above the block, the ends kept.
        fs::write(&path, "Host web1\r\n    Port 2222\r\n").expect("write");
        set_follow_folder(&home.0, "web1", true).expect("on");
        assert_eq!(
            fs::read_to_string(&path).expect("read"),
            "# lotse-follow-folder: yes\r\nHost web1\r\n    Port 2222\r\n"
        );
        // A host of ~/.ssh/config is not Lotse's to change.
        assert!(set_follow_folder(&home.0, "legacy", true).is_err());
        assert!(
            !fs::read_to_string(home.0.join(".ssh/config"))
                .expect("read")
                .contains("lotse-follow")
        );
    }

    /// What "Bookmark This Session…" of a tab shows (GitHub issue 46).
    #[test]
    fn typed_connections_give_the_values_of_a_session() {
        let target = crate::ssh::Target::parse("me@srv.example:2222").expect("target");
        let ssh = of_ssh(&target);
        assert_eq!(ssh.kind, Kind::Ssh);
        assert_eq!(
            (ssh.name.as_str(), ssh.host.as_str(), ssh.port.as_str()),
            ("srv.example", "srv.example", "2222")
        );
        assert_eq!(ssh.user, "me");
        let telnet = of_link(Link::Telnet {
            host: "192.0.2.7".into(),
            port: 2323,
        });
        assert_eq!(telnet.kind, Kind::Telnet);
        assert_eq!(
            (telnet.name.as_str(), telnet.port.as_str()),
            ("192.0.2.7", "2323")
        );
        let ftp = of_link(Link::Ftp(plain::Ftp {
            host: "files.example".into(),
            port: 21,
            user: String::new(),
            secure: true,
        }));
        assert_eq!((ftp.kind, ftp.name.as_str()), (Kind::Ftps, "files.example"));
        let profile = Profile::from_url("rdp://DOM\\me@desk.example:3390")
            .expect("rdp")
            .expect("valid");
        let rdp = of_profile(&profile);
        assert_eq!(rdp.kind, Kind::Rdp);
        assert_eq!(
            (rdp.host.as_str(), rdp.port.as_str(), rdp.user.as_str()),
            ("desk.example", "3390", "me")
        );
        assert_eq!(rdp.domain, "DOM");
    }

    #[test]
    fn an_rdp_session_is_edited_copied_and_deleted() {
        let home = Home::new("rdp");
        let config = home.config();
        let office = Target::Rdp("office".into());
        let mut session = read(&home.0, &config, &office).expect("read");
        assert_eq!(session.kind, Kind::Rdp);
        assert_eq!(
            (session.name.as_str(), session.port.as_str()),
            ("Office PC", "3389")
        );
        session.user = "me".into();
        session.folder = String::new();
        session.name = "Desk 17".into();
        update(&home.0, &config, &office, &session).expect("update");
        let text = fs::read_to_string(home.rdp("office")).expect("read");
        assert!(
            text.starts_with(
                "# my pc\nname = \"Desk 17\"   # shown\nhost = 'pc17.example.org'\nextra = 1\n"
            ),
            "{text}"
        );
        assert!(text.contains("user = \"me\"") && !text.contains("folder"));
        assert!(!text.contains("sign-out"), "{text}");
        // Signing out is written when the session says it for itself, on or
        // off, and read back (GitHub issue 45); as in the settings, the key
        // goes.
        let mut signing = session.clone();
        signing.sign_out = Some(true);
        update(&home.0, &config, &office, &signing).expect("update");
        let on = fs::read_to_string(home.rdp("office")).expect("read");
        assert!(on.contains("sign-out = true\n"), "{on}");
        let own = || read(&home.0, &config, &office).expect("read").sign_out;
        assert_eq!(own(), Some(true));
        signing.sign_out = Some(false);
        update(&home.0, &config, &office, &signing).expect("update");
        let off = fs::read_to_string(home.rdp("office")).expect("read");
        assert!(off.contains("sign-out = false\n"), "{off}");
        assert_eq!(own(), Some(false));
        update(&home.0, &config, &office, &session).expect("update");
        assert_eq!(own(), None);
        let text = fs::read_to_string(home.rdp("office")).expect("read");
        assert!(!text.contains("sign-out"), "{text}");
        // The names in sessions.toml follow; the file name still means it.
        assert!(home.tree().contains("\"rdp:Desk 17\"") && home.tree().contains("'office'"));
        assert_eq!(home.favorites(), ["legacy", "web1", "Desk 17"]);
        assert_eq!(
            duplicate(&home.0, &config, &office).as_deref(),
            Ok("Desk 17 (copy)")
        );
        let copy = fs::read_to_string(home.rdp("desk-17-copy")).expect("read");
        assert_eq!(copy, text.replace("\"Desk 17\"", "\"Desk 17 (copy)\""));
        session.name = "desk 17 (COPY)".into();
        assert_eq!(update(&home.0, &config, &office, &session), Err(taken()));
        delete(&home.0, &config, &office).expect("delete");
        assert!(!home.rdp("office").exists() && home.rdp("desk-17-copy").exists());
        assert!(!home.tree().contains("Desk 17") && !home.tree().contains("office"));
        assert!(read(&home.0, &config, &office).is_err());
        assert!(read(&home.0, &config, &Target::Rdp("../sessions".into())).is_err());
    }

    #[test]
    fn telnet_serial_and_sftp_sessions_are_edited_copied_moved_and_deleted() {
        let home = Home::new("plain");
        let config = home.config();
        let dir = plain::dir(&config);
        fs::create_dir_all(&dir).expect("dir");
        let switch = "# core switch\ntype = 'telnet'\nname = 'Switch'   # shown\nhost = '10.0.0.2'\nextra = 1\n";
        fs::write(dir.join("switch.toml"), switch).expect("write");
        let console = "type = 'serial'\nname = 'web1'\ndevice = '/dev/ttyUSB0'\n";
        fs::write(dir.join("console.toml"), console).expect("write");
        fs::write(
            dir.join("files.toml"),
            "type = 'sftp'\nhost = 'f'\nuser = 'me'\n",
        )
        .expect("write");
        // Named in sessions.toml by name, by file name and by kind and file.
        let tree = home.tree().replace(
            "[[folder]]\nname = 'Lab'\n",
            "[[folder]]\nname = 'Lab'\nhosts = ['Switch', 'serial:console', 'files']\n",
        );
        let tree = tree.replace("  'rdp:Office PC',\n", "  'rdp:Office PC',\n  'switch',\n");
        fs::write(sessions_file(&config), tree).expect("write");
        assert_eq!(
            home.shown(),
            "Lab(Switch web1 files) Prod(Desk(Office PC) Old(legacy Office PC) Web(web1) legacy web1)"
        );
        assert_eq!(home.favorites(), ["legacy", "web1", "Office PC", "Switch"]);
        let switch_target = Target::Plain("switch".into());
        let mut session = read(&home.0, &config, &switch_target).expect("read");
        assert_eq!(session.kind, Kind::Telnet);
        assert!(session.favorite);
        assert_eq!(
            (session.host.as_str(), session.port.as_str()),
            ("10.0.0.2", "23")
        );
        // A change keeps what the user wrote, and the name in sessions.toml
        // follows as the kind and file name.
        session.name = "Core".into();
        session.port = "2323".into();
        update(&home.0, &config, &switch_target, &session).expect("update");
        let text = fs::read_to_string(dir.join("switch.toml")).expect("read");
        assert!(
            text.starts_with(
                "# core switch\ntype = 'telnet'\nname = \"Core\"   # shown\nhost = '10.0.0.2'\nextra = 1\n"
            ),
            "{text}"
        );
        assert!(
            text.contains("port = 2323") && !text.contains("favorite"),
            "{text}"
        );
        assert!(
            home.tree().contains("\"telnet:switch\"") && !home.tree().contains("'Switch'"),
            "{}",
            home.tree()
        );
        assert_eq!(home.favorites(), ["legacy", "web1", "Office PC", "Core"]);
        // The kind stays, and a name of another session is taken.
        let mut other = session.clone();
        other.kind = Kind::Sftp;
        assert!(update(&home.0, &config, &switch_target, &other).is_err());
        other = session.clone();
        other.name = "FILES".into();
        assert_eq!(
            update(&home.0, &config, &switch_target, &other),
            Err(taken())
        );
        other.name = "office pc".into();
        assert_eq!(
            update(&home.0, &config, &switch_target, &other),
            Err(taken())
        );
        // An RDP profile cannot take the name of such a session.
        let office = Target::Rdp("office".into());
        let mut desk = read(&home.0, &config, &office).expect("read");
        desk.name = "files".into();
        assert_eq!(update(&home.0, &config, &office, &desk), Err(taken()));
        // Its own file name is no other session's.
        other.name = "SWITCH".into();
        update(&home.0, &config, &switch_target, &other).expect("update");
        // Not a favorite any more: out of sessions.toml, and not marked.
        other.favorite = false;
        update(&home.0, &config, &switch_target, &other).expect("update");
        assert_eq!(home.favorites(), ["legacy", "web1", "Office PC"]);
        // The serial session is called like an SSH host: that name in
        // sessions.toml means the host, and stays when the session goes.
        let console_target = Target::Plain("console".into());
        let mut line = read(&home.0, &config, &console_target).expect("read");
        assert_eq!(line.kind, Kind::Serial);
        assert_eq!(line.serial.device, "/dev/ttyUSB0");
        line.serial.baud = 115_200;
        line.serial.parity = Parity::Odd;
        update(&home.0, &config, &console_target, &line).expect("update");
        let text = fs::read_to_string(dir.join("console.toml")).expect("read");
        assert!(text.contains("baud = 115200") && text.contains("parity = \"odd\""));
        assert_eq!(
            duplicate(&home.0, &config, &console_target).as_deref(),
            Ok("web1 (copy)")
        );
        let copy = fs::read_to_string(dir.join("web1-copy.toml")).expect("read");
        assert_eq!(copy, text.replace("'web1'", "\"web1 (copy)\""));
        move_to(&home.0, &config, &console_target, "Lab/Serial").expect("move");
        let text = fs::read_to_string(dir.join("console.toml")).expect("read");
        assert!(text.contains("folder = \"Lab/Serial\""), "{text}");
        assert!(!home.tree().contains("'serial:console'"));
        delete(&home.0, &config, &console_target).expect("delete");
        assert!(!dir.join("console.toml").exists() && dir.join("web1-copy.toml").exists());
        assert!(home.tree().contains("'web1'"));
        // The SFTP session, named by its file name only.
        let files = Target::Plain("files".into());
        let mut sftp = read(&home.0, &config, &files).expect("read");
        assert_eq!(
            (
                sftp.kind,
                sftp.name.as_str(),
                sftp.user.as_str(),
                sftp.port.as_str()
            ),
            (Kind::Sftp, "files", "me", "")
        );
        sftp.user = String::new();
        sftp.port = "2222".into();
        update(&home.0, &config, &files, &sftp).expect("update");
        let text = fs::read_to_string(dir.join("files.toml")).expect("read");
        assert_eq!(text, "type = 'sftp'\nhost = 'f'\nport = 2222\n");
        delete(&home.0, &config, &files).expect("delete");
        assert!(!home.tree().contains("'files'"));
        assert!(read(&home.0, &config, &files).is_err());
        assert!(read(&home.0, &config, &Target::Plain("../rdp.d/office".into())).is_err());
    }

    #[test]
    fn ftp_and_vnc_sessions_are_edited_copied_and_deleted() {
        let home = Home::new("ftp-vnc");
        let config = home.config();
        let dir = plain::dir(&config);
        fs::create_dir_all(&dir).expect("dir");
        fs::write(dir.join("desk.toml"), "type = 'vnc'\nhost = 'desk'\n").expect("write");
        let files = "type = 'ftps'\nname = 'Files'\nhost = 'f'\nuser = 'me@corp'\n";
        fs::write(dir.join("files.toml"), files).expect("write");
        let desk = Target::Plain("desk".into());
        let mut vnc = read(&home.0, &config, &desk).expect("read");
        assert_eq!(
            (
                vnc.kind,
                vnc.name.as_str(),
                vnc.host.as_str(),
                vnc.port.as_str()
            ),
            (Kind::Vnc, "desk", "desk", "5900")
        );
        vnc.port = "5901".into();
        update(&home.0, &config, &desk, &vnc).expect("update");
        let text = fs::read_to_string(dir.join("desk.toml")).expect("read");
        assert_eq!(text, "type = 'vnc'\nhost = 'desk'\nport = 5901\n");
        // A user cannot be given to VNC.
        vnc.user = "me".into();
        assert!(update(&home.0, &config, &desk, &vnc).is_err());
        assert_eq!(
            duplicate(&home.0, &config, &desk).as_deref(),
            Ok("desk (copy)")
        );
        delete(&home.0, &config, &desk).expect("delete");
        assert!(!dir.join("desk.toml").exists() && dir.join("desk-copy.toml").exists());

        let target = Target::Plain("files".into());
        let mut ftps = read(&home.0, &config, &target).expect("read");
        assert_eq!(
            (ftps.kind, ftps.user.as_str(), ftps.port.as_str()),
            (Kind::Ftps, "me@corp", "21")
        );
        // From FTPS to FTP would be another kind: refused, the file stays.
        let mut plain_ftp = ftps.clone();
        plain_ftp.kind = Kind::Ftp;
        assert!(update(&home.0, &config, &target, &plain_ftp).is_err());
        ftps.user = String::new();
        ftps.port = "2121".into();
        update(&home.0, &config, &target, &ftps).expect("update");
        let text = fs::read_to_string(dir.join("files.toml")).expect("read");
        assert_eq!(
            text,
            "type = 'ftps'\nname = 'Files'\nhost = 'f'\nport = 2121\n"
        );
        move_to(&home.0, &config, &target, "Lab").expect("move");
        let text = fs::read_to_string(dir.join("files.toml")).expect("read");
        assert!(text.contains("folder = \"Lab\""), "{text}");
        delete(&home.0, &config, &target).expect("delete");
        assert!(read(&home.0, &config, &target).is_err());
    }

    /// Symbol, look of the terminal, recording and following: written and
    /// read back for SSH, telnet and RDP, and changed in place.
    #[test]
    fn gateways_of_rdp_and_vnc_are_saved_changed_and_removed() {
        let home = Home::new("gateway");
        let config = home.config();
        let values = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        for (kind, name, id, file) in [
            (
                Kind::Rdp,
                "Desk",
                Target::Rdp("desk".into()),
                profile::dir(&config).join("desk.toml"),
            ),
            (
                Kind::Vnc,
                "Screen",
                Target::Plain("screen".into()),
                plain::dir(&config).join("screen.toml"),
            ),
        ] {
            let session = NewSession {
                kind,
                name: name.into(),
                host: "desk.example.org".into(),
                gateway: values(&["bastion"]),
                ..NewSession::default()
            };
            store::save(&home.0, &config, &session, None).expect("save");
            let text = fs::read_to_string(&file).expect("file");
            assert!(text.contains("gateway = [\"bastion\"]\n"), "{text}");
            let mut back = read(&home.0, &config, &id).expect("read");
            assert_eq!(back.gateway, session.gateway);
            // Three stations instead, in their order.
            back.gateway = values(&["bastion", "alice@jump.example.org:2222", "inner"]);
            update(&home.0, &config, &id, &back).expect("update");
            let text = fs::read_to_string(&file).expect("file");
            assert!(
                text.contains(
                    "gateway = [\"bastion\", \"alice@jump.example.org:2222\", \"inner\"]\n"
                ),
                "{text}"
            );
            assert_eq!(
                read(&home.0, &config, &id).expect("read").gateway,
                back.gateway
            );
            // A wrong or empty station is refused unwritten.
            let mut wrong = back.clone();
            wrong.gateway = values(&["bastion", "jump x"]);
            assert_eq!(wrong.problem(), Some(store::Field::Gateway));
            assert!(update(&home.0, &config, &id, &wrong).is_err());
            wrong.gateway = values(&["bastion", ""]);
            assert!(update(&home.0, &config, &id, &wrong).is_err());
            assert_eq!(fs::read_to_string(&file).expect("file"), text);
            // Taken away.
            back.gateway = Default::default();
            update(&home.0, &config, &id, &back).expect("update");
            assert!(!fs::read_to_string(&file).expect("file").contains("gateway"));
        }
        // Other kinds have none, whatever was typed.
        let ssh = NewSession {
            kind: Kind::Ssh,
            gateway: values(&["x y"]),
            ..NewSession::default()
        };
        assert_eq!(ssh.gateway(), Ok(None));
    }

    #[test]
    fn extras_are_kept_for_every_kind() {
        use crate::extras::{Extras, Icon};
        use crate::settings::TerminalColors;
        let home = Home::new("extras");
        let config = home.config();
        // SSH: comments above the block; what the user wrote stays.
        let web = Target::Ssh("web1".into());
        let mut ssh = read(&home.0, &config, &web).expect("read");
        assert_eq!(ssh.extras, Extras::default());
        ssh.extras = Extras {
            icon: Some(Icon::Linux),
            follow_folder: true,
            server_load: None,
            terminal_font: "Hack 12".into(),
            terminal_colors: Some(TerminalColors::Light),
            record_to: "~/logs".into(),
            comment: String::new(),
            mobaxterm_icon: None,
        };
        update(&home.0, &config, &web, &ssh).expect("update");
        let text = fs::read_to_string(home.ssh("web1")).expect("read");
        assert_eq!(
            text,
            "# Managed by Lotse.\n# lotse-folder: Prod/Web\n# lotse-icon: linux\n# lotse-follow-folder: yes\n# lotse-terminal-font: Hack 12\n# lotse-terminal-colors: light\n# lotse-record-to: ~/logs\nHost web1\n    HostName web1.example.org\n    Compression yes\n"
        );
        assert_eq!(read(&home.0, &config, &web).expect("read"), ssh);
        assert_eq!(store::ssh_placements(&home.0)["web1"].extras, ssh.extras);
        // Taken away again, the comments go.
        ssh.extras = Extras::default();
        update(&home.0, &config, &web, &ssh).expect("update");
        assert!(
            !fs::read_to_string(home.ssh("web1"))
                .expect("read")
                .contains("# lotse-icon")
        );
        // An unusable font or folder is refused before anything is written.
        let mut wrong = ssh.clone();
        wrong.extras.record_to = "logs".into();
        assert!(update(&home.0, &config, &web, &wrong).is_err());
        // Telnet: keys of its file.
        let telnet = NewSession {
            kind: Kind::Telnet,
            name: "Switch".into(),
            host: "192.0.2.7".into(),
            extras: Extras {
                icon: Some(Icon::Network),
                terminal_colors: Some(TerminalColors::SolarizedDark),
                ..Extras::default()
            },
            ..NewSession::default()
        };
        store::save(&home.0, &config, &telnet, None).expect("save");
        let target = Target::Plain("switch".into());
        let mut back = read(&home.0, &config, &target).expect("read");
        assert_eq!(back.extras, telnet.extras);
        back.extras.icon = Some(Icon::Star);
        back.extras.terminal_colors = None;
        update(&home.0, &config, &target, &back).expect("update");
        let text = fs::read_to_string(plain::dir(&config).join("switch.toml")).expect("read");
        assert!(
            text.contains("icon = \"star\"") && !text.contains("terminal-colors"),
            "{text}"
        );
        // RDP: the symbol only.
        let office = Target::Rdp("office".into());
        let mut rdp = read(&home.0, &config, &office).expect("read");
        assert_eq!(rdp.extras.icon, None);
        rdp.extras.icon = Some(Icon::Windows);
        update(&home.0, &config, &office, &rdp).expect("update");
        assert_eq!(
            read(&home.0, &config, &office).expect("read").extras.icon,
            Some(Icon::Windows)
        );
        let text = fs::read_to_string(home.rdp("office")).expect("read");
        assert!(text.ends_with("icon = \"windows\"\n"), "{text}");
        // The symbol number of MobaXterm stays through an edit (decision 293).
        let mut ssh = read(&home.0, &config, &web).expect("read");
        ssh.extras.mobaxterm_icon = Some(115);
        update(&home.0, &config, &web, &ssh).expect("update");
        let text = fs::read_to_string(home.ssh("web1")).expect("read");
        assert!(text.contains("# lotse-mobaxterm-icon: 115\n"), "{text}");
        assert_eq!(read(&home.0, &config, &web).expect("read"), ssh);
        let mut rdp = read(&home.0, &config, &office).expect("read");
        rdp.extras.mobaxterm_icon = Some(91);
        update(&home.0, &config, &office, &rdp).expect("update");
        let text = fs::read_to_string(home.rdp("office")).expect("read");
        assert!(text.contains("mobaxterm-icon = 91\n"), "{text}");
        assert_eq!(read(&home.0, &config, &office).expect("read"), rdp);
    }

    /// Folders get a symbol in sessions.toml, also one that was there only
    /// through the place of a session, and lose it again.
    #[test]
    fn folders_get_and_lose_a_symbol() {
        use crate::extras::Icon;
        let home = Home::new("folder-icon");
        let config = home.config();
        let path = |text: &str| text.split('/').map(str::to_owned).collect::<Vec<_>>();
        set_folder_icon(&home.0, &config, &path("Prod/Old"), Some(Icon::Database)).expect("set");
        set_folder_icon(&home.0, &config, &path("Prod/Desk"), Some(Icon::Windows)).expect("set");
        let tree = sessions::load(&home.0, &config);
        assert_eq!(
            tree.folder_icons.get(&path("Prod/Old")),
            Some(&Icon::Database)
        );
        assert_eq!(
            tree.folder_icons.get(&path("Prod/Desk")),
            Some(&Icon::Windows)
        );
        assert_eq!(tree.folder_icons.len(), 2);
        let text = fs::read_to_string(sessions_file(&config)).expect("read");
        assert!(text.contains("# inner\n[[folder.folder]]\nname = 'Old'\nhosts = ['legacy', 'office']\nicon = \"database\"\n"), "{text}");
        set_folder_icon(&home.0, &config, &path("Prod/Old"), None).expect("unset");
        let tree = sessions::load(&home.0, &config);
        assert_eq!(tree.folder_icons.get(&path("Prod/Old")), None);
        assert!(set_folder_icon(&home.0, &config, &path("Nope"), Some(Icon::Star)).is_err());
        assert!(set_folder_icon(&home.0, &config, &[], Some(Icon::Star)).is_err());
        // What is not understood counts as none.
        let wrong = text.replace("icon = \"database\"", "icon = \"cat\"");
        fs::write(sessions_file(&config), wrong).expect("write");
        let tree = sessions::load(&home.0, &config);
        assert_eq!(tree.folder_icons.get(&path("Prod/Old")), None);
        assert!(tree.problems.is_empty(), "{:?}", tree.problems);
    }

    /// A ProxyCommand that was written while the dialog was open still keeps
    /// a jump host away.
    #[test]
    fn a_jump_host_never_joins_a_proxy_command() {
        let home = Home::new("proxy");
        let config = home.config();
        let web = Target::Ssh("web1".into());
        let mut session = read(&home.0, &config, &web).expect("read");
        let by_hand = format!("{WEB}    ProxyCommand nc -x proxy:1080 %h %p\n");
        fs::write(home.ssh("web1"), &by_hand).expect("write");
        session.ssh.jump = "me@bastion".into();
        assert!(update(&home.0, &config, &web, &session).is_err());
        assert_eq!(fs::read_to_string(home.ssh("web1")).expect("read"), by_hand);
        // "none" is no proxy, as for ssh.
        let none = format!("{WEB}    ProxyCommand none\n");
        fs::write(home.ssh("web1"), &none).expect("write");
        assert_eq!(
            read(&home.0, &config, &web)
                .expect("read")
                .ssh
                .proxy_command,
            ""
        );
        update(&home.0, &config, &web, &session).expect("update");
        assert!(
            fs::read_to_string(home.ssh("web1"))
                .expect("read")
                .ends_with("    ProxyCommand none\n    ProxyJump me@bastion\n")
        );
    }

    /// A change over several files does not start if one of them cannot follow.
    #[test]
    fn nothing_is_done_halfway() {
        let home = Home::new("half");
        let config = home.config();
        let web = Target::Ssh("web1".into());
        let office = Target::Rdp("office".into());
        let all = |home: &Home| {
            let web = fs::read_to_string(home.ssh("web1")).expect("read");
            let office = fs::read_to_string(home.rdp("office")).expect("read");
            (web, office, home.tree(), home.tunnels())
        };
        // An RDP profile that is saved as it is stays as it is.
        let session = read(&home.0, &config, &office).expect("read");
        update(&home.0, &config, &office, &session).expect("update");
        assert_eq!(
            fs::read_to_string(home.rdp("office")).expect("read"),
            OFFICE
        );
        // A session file that Lotse cannot edit: no folder is renamed or
        // deleted, not even in part.
        fs::write(
            home.ssh("web1"),
            WEB.replace("Host web1", "Host web1 web1.lan"),
        )
        .expect("write");
        let before = all(&home);
        assert!(rename_folder(&home.0, &config, &path(&["Prod"]), "Live").is_err());
        assert!(delete_folder(&home.0, &config, &path(&["Prod"])).is_err());
        assert_eq!(all(&home), before);
        fs::write(home.ssh("web1"), WEB).expect("write");
        // A file with a second host is not deleted with its session.
        fs::write(home.ssh("web1"), format!("{WEB}\nHost other\n    User x\n")).expect("write");
        let before = all(&home);
        assert!(delete(&home.0, &config, &web).is_err());
        assert_eq!(all(&home), before);
        fs::write(home.ssh("web1"), WEB).expect("write");
        // Tunnels or a tree that cannot follow: nothing is renamed or deleted.
        let mut renamed = read(&home.0, &config, &web).expect("read");
        renamed.name = "web2".into();
        let mut desk = read(&home.0, &config, &office).expect("read");
        desk.name = "Desk".into();
        let tunnels = config.join("lotse/tunnels.toml");
        let broken: [(&Path, &str); 3] = [
            (&tunnels, "[[tunnel]\n"),
            (&sessions_file(&config), "favorites = [\n"),
            (
                &sessions_file(&config),
                "folder = [{ name = 'A', hosts = ['web1'] }]\n",
            ),
        ];
        for (file, text) in broken {
            let good = fs::read_to_string(file).expect("read");
            fs::write(file, text).expect("write");
            let before = all(&home);
            assert!(update(&home.0, &config, &web, &renamed).is_err(), "{text}");
            assert!(update(&home.0, &config, &office, &desk).is_err(), "{text}");
            assert!(delete(&home.0, &config, &web).is_err(), "{text}");
            assert!(delete(&home.0, &config, &office).is_err(), "{text}");
            // Moving and folders have nothing to do with the tunnels.
            if file != tunnels.as_path() {
                assert!(move_to(&home.0, &config, &web, "X").is_err(), "{text}");
                assert!(rename_folder(&home.0, &config, &path(&["Prod"]), "Live").is_err());
                let mut plain = read(&home.0, &config, &web).expect("read");
                plain.favorite = false;
                assert!(update(&home.0, &config, &web, &plain).is_err(), "{text}");
            }
            assert_eq!(all(&home), before, "{text}");
            assert!(!home.ssh("web2").exists());
            fs::write(file, good).expect("write");
        }
        // A folder comment below the Host line is none, for the tree as for
        // the dialog.
        let below = "Host web1\n    HostName h\n# lotse-folder: Hidden\n# lotse-favorite: yes\n";
        fs::write(home.ssh("web1"), below).expect("write");
        assert!(!home.shown().contains("Hidden"));
        let session = read_own(&home.0, &config, &web).expect("read");
        assert_eq!((session.folder.as_str(), session.favorite), ("", false));
        fs::write(home.ssh("web1"), WEB).expect("write");
        // A folder deeper than the tree shows is not cut short by a change.
        let deep = (0..20)
            .map(|n| format!("d{n}"))
            .collect::<Vec<_>>()
            .join("/");
        assert_eq!(move_to(&home.0, &config, &web, &deep), Err(bad_folder()));
        fs::write(home.ssh("web1"), WEB.replace("Prod/Web", &deep)).expect("write");
        rename_folder(&home.0, &config, &path(&["d0"]), "top").expect("rename");
        let moved = fs::read_to_string(home.ssh("web1")).expect("read");
        assert_eq!(
            moved,
            WEB.replace("Prod/Web", &deep.replacen("d0", "top", 1))
        );
    }

    #[test]
    fn sessions_move_between_folders() {
        let home = Home::new("move");
        let config = home.config();
        let (web, legacy, office) = (
            Target::Ssh("web1".into()),
            Target::Ssh("legacy".into()),
            Target::Rdp("office".into()),
        );
        move_to(&home.0, &config, &web, " Lab / New ").expect("move");
        assert_eq!(
            home.shown(),
            "Lab(New(web1)) Prod(Desk(Office PC) Old(legacy Office PC) legacy)"
        );
        assert!(
            fs::read_to_string(home.ssh("web1"))
                .expect("read")
                .contains("# lotse-folder: Lab/New\n")
        );
        // A host of ~/.ssh/config is listed in sessions.toml, once.
        move_to(&home.0, &config, &legacy, "Lab/New").expect("move");
        assert_eq!(
            home.shown(),
            "Lab(New(legacy web1)) Prod(Desk(Office PC) Old(Office PC))"
        );
        assert!(
            home.tree()
                .contains("\n[[folder.folder]]\nname = \"New\"\nhosts = [\"legacy\"]\n")
        );
        assert!(home.tree().contains("'legacy',   # old"));
        move_to(&home.0, &config, &office, "Lab").expect("move");
        assert_eq!(home.shown(), "Lab(New(legacy web1) Office PC) Prod(Old())");
        // Out of all folders.
        move_to(&home.0, &config, &legacy, "").expect("move");
        move_to(&home.0, &config, &web, "").expect("move");
        assert_eq!(home.shown(), "Lab(New() Office PC) Prod(Old())");
        assert!(move_to(&home.0, &config, &web, "a\u{1b}b").is_err());
        // Without a sessions.toml none is made for nothing.
        fs::remove_file(sessions_file(&config)).expect("remove");
        move_to(&home.0, &config, &legacy, "").expect("move");
        move_to(&home.0, &config, &web, "X").expect("move");
        assert!(!sessions_file(&config).exists());
        move_to(&home.0, &config, &legacy, "X").expect("move");
        assert_eq!(home.shown(), "Lab(Office PC) X(legacy web1)");
    }

    #[test]
    fn folders_are_made_renamed_and_deleted() {
        let home = Home::new("folders");
        let config = home.config();
        create_folder(&home.0, &config, &path(&["Prod", "Web", "Blue"])).expect("create");
        create_folder(&home.0, &config, &path(&["Zoo"])).expect("create");
        assert_eq!(
            home.shown(),
            "Lab() Prod(Desk(Office PC) Old(legacy Office PC) Web(Blue() web1) legacy web1) Zoo()"
        );
        assert!(
            home.tree()
                .starts_with(&TREE[..TREE.find("[[folder]]\nname = 'Lab'").expect("lab")])
        );
        for bad in [
            path(&[]),
            path(&["a/b"]),
            path(&[" a"]),
            path(&[""]),
            path(&["a\nb"]),
        ] {
            assert_eq!(
                create_folder(&home.0, &config, &bad),
                Err(bad_folder()),
                "{bad:?}"
            );
        }
        assert_eq!(
            create_folder(&home.0, &config, &path(&["Prod", "Web"])),
            Err(folder_taken())
        );
        // A new name reaches the sessions that name the folder themselves.
        assert_eq!(
            rename_folder(&home.0, &config, &path(&["Prod"]), "Lab"),
            Err(folder_taken())
        );
        rename_folder(&home.0, &config, &path(&["Prod"]), "Live").expect("rename");
        rename_folder(&home.0, &config, &path(&["Live", "Web"]), "Net").expect("rename");
        assert_eq!(
            home.shown(),
            "Lab() Live(Desk(Office PC) Net(Blue() web1) Old(legacy Office PC) legacy web1) Zoo()"
        );
        let web = fs::read_to_string(home.ssh("web1")).expect("read");
        assert_eq!(web, WEB.replace("Prod/Web", "Live/Net"));
        let office = fs::read_to_string(home.rdp("office")).expect("read");
        assert_eq!(office, OFFICE.replace("'Prod/Desk'", "\"Live/Desk\""));
        assert!(
            home.tree()
                .contains("# inner\n[[folder.folder]]\nname = 'Old'")
        );
        // Deleting a folder deletes no session: they go one folder up.
        delete_folder(&home.0, &config, &path(&["Live", "Old"])).expect("delete");
        delete_folder(&home.0, &config, &path(&["Live", "Net"])).expect("delete");
        let web = fs::read_to_string(home.ssh("web1")).expect("read");
        assert_eq!(web, WEB.replace("Prod/Web", "Live"));
        assert_eq!(
            home.shown(),
            "Lab() Live(Desk(Office PC) legacy web1 Office PC) Zoo()"
        );
        delete_folder(&home.0, &config, &path(&["Live"])).expect("delete");
        // At the top Lotse's own sessions show without a folder.
        assert_eq!(home.shown(), "Lab() Zoo()");
        assert_eq!(home.favorites(), ["legacy", "web1", "Office PC"]);
        assert!(home.ssh("web1").exists() && home.rdp("office").exists());
        assert!(
            !fs::read_to_string(home.ssh("web1"))
                .expect("read")
                .contains("lotse-folder")
        );
        assert!(
            home.tree()
                .starts_with("# mine\nfavorites = [\n  'legacy',   # old\n")
        );
        // A list in one line is not changed.
        let inline = "folder = [{ name = 'A', hosts = ['legacy'] }]\n";
        fs::write(sessions_file(&config), inline).expect("write");
        let refused =
            |result: Result<(), String>| result.is_err_and(|e| e.ends_with(&not_editable()));
        assert!(refused(delete_folder(&home.0, &config, &path(&["A"]))));
        assert!(refused(create_folder(&home.0, &config, &path(&["B"]))));
        assert_eq!(home.tree(), inline);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Writing new sessions: SSH hosts to ~/.ssh/lotse_config.d/, RDP profiles to
//! ~/.config/lotse/rdp.d/. All functions block and run outside the main thread.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::extras::Extras;
use crate::files::{self, Access};
use crate::gateway::Gateway;
use crate::i18n::gettext;
use crate::plain::{self, Ftp, Link, Plain, Serial};
use crate::rdp::known::quote;
use crate::rdp::profile::{self, DEFAULT_PORT, same_name};
use crate::rdp::proto::{ClipMode, Decode};
use crate::ssh::Target;
use crate::ssh_config;
use crate::ssh_file;
use crate::tunnels::Tunnel;

/// Directory of our SSH hosts, below ~/.ssh.
pub(crate) const SSH_DIR: &str = "lotse_config.d";
pub const INCLUDE: &str = "Include lotse_config.d/*.conf";
/// Longest value of a field.
pub(crate) const MAX_FIELD: usize = 255;
/// Longest alias: it becomes a file name with additions.
const MAX_ALIAS: usize = 200;
/// More files than this are not read.
const MAX_FILES: usize = ssh_config::MAX_FILES;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Ssh,
    Rdp,
    Telnet,
    Serial,
    /// Files over SFTP, in a tab without a terminal.
    Sftp,
    /// Files over FTP, not encrypted.
    Ftp,
    /// Files over FTP with TLS.
    Ftps,
    /// A desktop over VNC.
    Vnc,
}

impl Kind {
    /// Whether the session is a file in sessions.d.
    pub fn is_plain(self) -> bool {
        matches!(
            self,
            Self::Telnet | Self::Serial | Self::Sftp | Self::Ftp | Self::Ftps | Self::Vnc
        )
    }
}

/// What the dialog asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewSession {
    pub kind: Kind,
    /// Of an SSH session its alias, which is one word (`set_name`).
    pub name: String,
    /// SSH only: the name as it was typed, where it is not one word (GitHub
    /// issue 59); empty where the alias is the name.
    pub title: String,
    pub host: String,
    /// Empty for the default.
    pub port: String,
    pub user: String,
    /// RDP only.
    pub domain: String,
    pub folder: String,
    pub favorite: bool,
    /// SSH only: offered first as a jump host and SSH gateway of other
    /// sessions; kept in sessions.toml (GitHub issue 30).
    pub jump_host: bool,
    /// RDP only.
    pub clipboard: ClipMode,
    /// RDP only.
    pub decode: Decode,
    /// RDP only: whether "Disconnect" signs out on the server first; `None`
    /// as the settings say.
    pub sign_out: Option<bool>,
    /// SSH only.
    pub ssh: SshOptions,
    /// A serial line only; its device is the "host".
    pub serial: Serial,
    /// Symbol, terminal look, recording and following.
    pub extras: Extras,
    /// RDP and VNC: the stations of an SSH gateway in order, each
    /// `[user@]host[:port]` or the alias of an SSH session; empty for none.
    pub gateway: Vec<String>,
}

/// What a session file may say beyond host, user and port. All of it is
/// ordinary configuration of ssh.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SshOptions {
    /// IdentityFile; tokens such as %d mean what they mean to ssh.
    pub key_file: String,
    /// ProxyJump: `[user@]host[:port]`, several divided by commas.
    pub jump: String,
    pub x11: bool,
    pub agent: bool,
    /// RemoteCommand, as it is typed: percent signs are escaped in the file.
    pub command: String,
    /// ServerAliveInterval in seconds; empty for none.
    pub keepalive: String,
    /// LocalForward, RemoteForward and DynamicForward on the loopback address.
    pub forwards: Vec<Tunnel>,
    /// Compression yes.
    pub compression: bool,
    /// ProxyCommand as the user wrote it by hand. Only shown: the dialog
    /// never writes it, and the line stays as it is.
    pub proxy_command: String,
}

/// Which input is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Host,
    Port,
    User,
    Domain,
    Folder,
    KeyFile,
    Jump,
    Command,
    Keepalive,
    /// A jump host next to a ProxyCommand: the dialog never sets both.
    JumpWithProxy,
    Device,
    TerminalFont,
    RecordTo,
    /// RDP and VNC: the SSH gateway.
    Gateway,
    Comment,
}

impl NewSession {
    /// The name of an SSH session is its alias, so it must be one word. It is
    /// the name of the file as well.
    pub(crate) fn valid_alias(name: &str) -> bool {
        name.len() <= MAX_ALIAS
            && name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    }

    /// Takes the name that was typed. ssh knows a session by one word: of
    /// any other name, that word is made, and Lotse shows the name.
    pub fn set_name(&mut self, typed: &str) {
        let typed = typed.trim();
        let plain = self.kind != Kind::Ssh || typed.is_empty() || Self::valid_alias(typed);
        (self.name, self.title) = if plain {
            (typed.to_owned(), String::new())
        } else {
            (crate::mobaxterm::alias_of(typed), typed.to_owned())
        };
    }

    /// The name that Lotse shows.
    pub fn shown_name(&self) -> &str {
        if self.title.is_empty() {
            &self.name
        } else {
            &self.title
        }
    }

    /// The session as a file of sessions.d, for the kinds that are one.
    pub fn to_plain(&self, id: &str) -> Option<Plain> {
        let port = self.port()?;
        let link = match self.kind {
            Kind::Telnet => Link::Telnet {
                host: self.host.clone(),
                port: port.unwrap_or(plain::TELNET_PORT),
            },
            Kind::Vnc => Link::Vnc {
                host: self.host.clone(),
                port: port.unwrap_or(plain::VNC_PORT),
                gateway: self.gateway().ok()?,
            },
            Kind::Serial => Link::Serial(self.serial.clone()),
            Kind::Sftp => Link::Sftp(Target {
                user: Some(self.user.clone()).filter(|user| !user.is_empty()),
                host: self.host.clone(),
                port,
                jump: None,
            }),
            Kind::Ftp | Kind::Ftps => Link::Ftp(Ftp {
                host: self.host.clone(),
                port: port.unwrap_or(plain::FTP_PORT),
                user: self.user.clone(),
                secure: self.kind == Kind::Ftps,
            }),
            Kind::Ssh | Kind::Rdp => return None,
        };
        Some(Plain {
            id: id.to_owned(),
            name: self.name.trim().to_owned(),
            link,
            folder: self.folder.trim().to_owned(),
            favorite: self.favorite,
            extras: self.extras.clone(),
        })
    }

    /// The SSH gateway of an RDP or VNC session, or none; an error if what
    /// was typed is no gateway.
    pub fn gateway(&self) -> Result<Option<Gateway>, Field> {
        if !matches!(self.kind, Kind::Rdp | Kind::Vnc) {
            return Ok(None);
        }
        Gateway::new(self.gateway.clone()).map_err(|_| Field::Gateway)
    }

    /// What is wrong in the symbol, look and recording, if anything.
    fn extras_problem(&self) -> Option<Field> {
        if !self.extras.font_ok() {
            Some(Field::TerminalFont)
        } else if !self.extras.record_ok() {
            Some(Field::RecordTo)
        } else if !self.extras.comment_ok() {
            Some(Field::Comment)
        } else {
            None
        }
    }

    /// The first field with an unusable value.
    pub fn problem(&self) -> Option<Field> {
        let plain = |s: &str| s.len() <= MAX_FIELD && !s.contains(char::is_control);
        if self.kind == Kind::Serial {
            return if !plain(&self.name) || self.name.trim().is_empty() || names_a_kind(&self.name)
            {
                Some(Field::Name)
            } else if !self.serial.is_valid() {
                Some(Field::Device)
            } else if !plain(&self.folder) {
                Some(Field::Folder)
            } else {
                self.extras_problem()
            };
        }
        let ssh = self.kind == Kind::Ssh;
        let name_ok = plain(&self.name)
            && if ssh {
                // One line of the file, without spaces around it.
                Self::valid_alias(&self.name)
                    && plain(&self.title)
                    && self.title.trim() == self.title
            } else {
                !self.name.trim().is_empty() && !names_a_kind(&self.name)
            };
        // Nothing that could end the value or mean something to ssh or a shell.
        let word = |s: &str| {
            plain(s)
                && !s.starts_with('-')
                && !s
                    .contains(|c: char| c.is_whitespace() || "'\"`$\\;&<>|(){}!*?#,/%=".contains(c))
        };
        let user_ok = match self.kind {
            // "@" would be taken for the end of the user.
            Kind::Sftp => word(&self.user) && !self.user.contains('@'),
            // `DOMAIN\user`, which ssh takes as it is (GitHub issue 1); "@"
            // is allowed by `word` already.
            Kind::Ssh => match self.user.split_once('\\') {
                Some((domain, user)) => {
                    !domain.is_empty() && !user.is_empty() && word(domain) && word(user)
                }
                None => word(&self.user),
            },
            // Telnet asks for the user by itself; VNC has none.
            Kind::Telnet | Kind::Vnc => self.user.is_empty(),
            Kind::Ftp | Kind::Ftps => Ftp::valid_user(&self.user),
            Kind::Rdp | Kind::Serial => plain(&self.user),
        };
        let host_ok =
            profile::valid_host(&self.host) && plain(&self.host) && !self.host.contains('%');
        if !name_ok {
            Some(Field::Name)
        } else if !host_ok {
            Some(Field::Host)
        } else if self.port().is_none() {
            Some(Field::Port)
        } else if !user_ok {
            Some(Field::User)
        } else if self.kind == Kind::Rdp && !plain(&self.domain) {
            Some(Field::Domain)
        } else if !plain(&self.folder) {
            Some(Field::Folder)
        } else if self.gateway().is_err() {
            Some(Field::Gateway)
        } else if ssh {
            self.ssh.problem().or_else(|| self.extras_problem())
        } else {
            self.extras_problem()
        }
    }

    /// `Some(None)` for the default, `None` if the port is invalid.
    pub(crate) fn port(&self) -> Option<Option<u16>> {
        if self.port.is_empty() {
            return Some(None);
        }
        let digits = self.port.bytes().all(|b| b.is_ascii_digit());
        let port = self.port.parse().ok().filter(|p| digits && *p != 0)?;
        Some(Some(port))
    }
}

impl SshOptions {
    fn problem(&self) -> Option<Field> {
        let plain = |s: &str| s.len() <= MAX_FIELD && !s.contains(char::is_control);
        // One argument for ssh: it is written in quotes where needed, so it
        // holds none itself, nor the backslash that would escape one, and it
        // is never an option.
        let key_ok = plain(&self.key_file)
            && !self.key_file.contains(['"', '\'', '\\'])
            && !self.key_file.starts_with('-')
            && self.key_file.trim() == self.key_file;
        // ssh parses it when it reads the file, and refuses the file if it
        // cannot.
        let jump_ok = plain(&self.jump)
            && (self.jump.is_empty() || self.jump.split(',').all(crate::chain::station_ok));
        // ssh checks the quotes of every line, also of this one, and refuses the
        // whole file otherwise: for every host.
        let command_ok = plain(&self.command)
            && self.command.trim() == self.command
            && !self.command.starts_with(['=', '#'])
            && quotes_balance(&self.command);
        let digits = self.keepalive.bytes().all(|b| b.is_ascii_digit());
        let seconds = self.keepalive.parse::<u32>().ok();
        let keepalive_ok = self.keepalive.is_empty()
            || (digits && seconds.is_some_and(|s| (1..=86_400).contains(&s)));
        if !key_ok {
            Some(Field::KeyFile)
        } else if !jump_ok {
            Some(Field::Jump)
        } else if !self.jump.is_empty() && !self.proxy_command.is_empty() {
            Some(Field::JumpWithProxy)
        } else if !command_ok {
            Some(Field::Command)
        } else if !keepalive_ok {
            Some(Field::Keepalive)
        } else {
            None
        }
    }
}

/// Whether ssh can split a line into arguments: every quote is closed. A
/// backslash takes the quote or backslash behind it along, as in ssh.
fn quotes_balance(text: &str) -> bool {
    let mut open = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, open) {
            ('\\', _) if chars.peek().is_some_and(|next| "'\"\\".contains(*next)) => {
                chars.next();
            }
            ('\'' | '"', None) => open = Some(c),
            (c, Some(quote)) if c == quote => open = None,
            _ => {}
        }
    }
    open.is_none()
}

/// Where a session belongs in the tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Placement {
    /// The name of an SSH session that is not one word, else empty.
    pub title: String,
    pub folder: String,
    pub favorite: bool,
    pub extras: Extras,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Saved {
    pub file: PathBuf,
    /// Copy of ~/.ssh/config from before the Include line was added.
    pub backup: Option<PathBuf>,
    /// Saved, but something beside it could not be done.
    pub warning: Option<String>,
}

impl Saved {
    pub fn new(file: PathBuf) -> Self {
        Self {
            file,
            backup: None,
            warning: None,
        }
    }
}

/// A change of ~/.ssh/config that the user has to confirm. It is only made if
/// nothing has changed since it was shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Include {
    pub line: &'static str,
    /// The file that gets the line, links resolved.
    pub config: PathBuf,
    /// Where its copy will be; `None` if there is no file yet.
    pub backup: Option<PathBuf>,
    old: Vec<u8>,
    access: Access,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Saved(Saved),
    /// Nothing has been written. Call again with this once the user agrees.
    Confirm(Include),
}

/// One change of the session files at a time, so that the checks for existing
/// names hold.
pub(crate) fn lock() -> MutexGuard<'static, ()> {
    static SAVING: Mutex<()> = Mutex::new(());
    SAVING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Stores the session in a file of its own. Never overwrites one.
pub fn save(
    home: &Path,
    config_dir: &Path,
    session: &NewSession,
    confirmed: Option<&Include>,
) -> Result<Outcome, String> {
    if session.problem().is_some() {
        return Err(gettext("The input is not valid."));
    }
    let _guard = lock();
    let port = session.port().flatten();
    match session.kind {
        Kind::Rdp => {
            save_rdp(config_dir, session, port.unwrap_or(DEFAULT_PORT)).map(Outcome::Saved)
        }
        Kind::Ssh => {
            let outcome = save_ssh(home, config_dir, session, port, confirmed, None)?;
            if session.jump_host && matches!(outcome, Outcome::Saved(_)) {
                crate::manage::mark_jump_host(config_dir, session.name.trim(), true)?;
            }
            Ok(outcome)
        }
        Kind::Telnet | Kind::Serial | Kind::Sftp | Kind::Ftp | Kind::Ftps | Kind::Vnc => {
            save_plain(config_dir, session).map(Outcome::Saved)
        }
    }
}

/// File name for an RDP profile.
pub(crate) fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().take(64) {
        if c.is_ascii_alphanumeric() || "._-".contains(c) {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches(['-', '.']).to_owned();
    if out.is_empty() {
        "session".into()
    } else {
        out
    }
}

/// Whether a telnet, serial or SFTP session or an RDP profile has this name
/// or file name; `except` is the file name of one that does not count.
pub(crate) fn plain_name_is_taken(config_dir: &Path, name: &str, except: Option<&str>) -> bool {
    let (sessions, _) = plain::load_all(config_dir);
    let (profiles, _) = profile::load_all(config_dir);
    sessions
        .iter()
        .filter(|p| Some(p.id.as_str()) != except)
        .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
        || profiles
            .iter()
            .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
}

/// Whether a telnet, serial or SFTP session has this name or file name.
pub(crate) fn plain_has(config_dir: &Path, name: &str) -> bool {
    let (sessions, _) = plain::load_all(config_dir);
    sessions
        .iter()
        .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
}

/// Whether a name looks like the way sessions.toml names a session by its
/// kind and file, such as "telnet:switch": as a name it would mean another.
pub(crate) fn names_a_kind(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    [
        "rdp:", "telnet:", "serial:", "sftp:", "ftp:", "ftps:", "vnc:",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
}

fn save_plain(config_dir: &Path, session: &NewSession) -> Result<Saved, String> {
    let taken = || gettext("A session of this name exists already.");
    let name = session.name.trim();
    if plain_name_is_taken(config_dir, name, None) {
        return Err(taken());
    }
    let dir = plain::dir(config_dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let slug = slug(name);
    for number in 1..1000 {
        let id = if number == 1 {
            slug.clone()
        } else {
            format!("{slug}-{number}")
        };
        if plain_name_is_taken(config_dir, &id, None) {
            continue;
        }
        let text = session.to_plain(&id).ok_or_else(taken)?.to_text();
        let file = dir.join(format!("{id}.toml"));
        match create(&file, &text) {
            Ok(()) => return Ok(Saved::new(file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err.to_string()),
        }
    }
    Err(taken())
}

pub(crate) fn save_rdp(
    config_dir: &Path,
    session: &NewSession,
    port: u16,
) -> Result<Saved, String> {
    let (existing, _) = profile::load_all(config_dir);
    let name = session.name.trim();
    if existing
        .iter()
        .any(|p| same_name(&p.name, name) || same_name(&p.id, name))
        || plain_has(config_dir, name)
    {
        return Err(gettext("A session of this name exists already."));
    }
    let mut text = String::from("# Managed by Lotse.\n");
    let mut field = |key: &str, value: &str| {
        if !value.is_empty() {
            text += &format!("{key} = {}\n", quote(value));
        }
    };
    field("name", name);
    field("host", &session.host);
    field("user", &session.user);
    field("domain", &session.domain);
    field("folder", session.folder.trim());
    text += &format!(
        "port = {port}\nfavorite = {}\nclipboard = {}\n",
        session.favorite,
        quote(session.clipboard.name())
    );
    // The default is not written down, so that it can change.
    if session.decode != Decode::default() {
        text += &format!("decode = {}\n", quote(session.decode.name()));
    }
    if let Some(on) = session.sign_out {
        text += &format!("{} = {on}\n", crate::rdp::profile::SIGN_OUT);
    }
    if let Some(icon) = session.extras.icon {
        text += &format!("{} = {}\n", crate::extras::ICON, quote(icon.name()));
    }
    if !session.extras.comment.is_empty() {
        let comment = quote(&session.extras.comment);
        text += &format!("{} = {comment}\n", crate::extras::COMMENT);
    }
    if let Some(number) = session.extras.mobaxterm_icon {
        text += &format!("{} = {number}\n", crate::extras::MOBAXTERM_ICON);
    }
    let gateway = session
        .gateway()
        .map_err(|_| gettext("The SSH gateway is not valid."))?;
    text += &Gateway::lines(gateway.as_ref());
    let dir = profile::dir(config_dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let slug = slug(name);
    for number in 1..1000 {
        let id = if number == 1 {
            slug.clone()
        } else {
            format!("{slug}-{number}")
        };
        // A file name wins over the name of another profile.
        if existing
            .iter()
            .any(|p| same_name(&p.name, &id) || same_name(&p.id, &id))
            || plain_has(config_dir, &id)
        {
            continue;
        }
        let file = dir.join(format!("{id}.toml"));
        match create(&file, &text) {
            Ok(()) => return Ok(Saved::new(file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err.to_string()),
        }
    }
    Err(gettext("A session of this name exists already."))
}

/// Never overwrites a session; `except` is the file name of a profile that
/// becomes this one, whose name is free therefore.
pub(crate) fn save_ssh(
    home: &Path,
    config_dir: &Path,
    session: &NewSession,
    port: Option<u16>,
    confirmed: Option<&Include>,
    except: Option<&str>,
) -> Result<Outcome, String> {
    let alias = &session.name;
    let ssh_dir = home.join(".ssh");
    let known = ssh_config::load(&ssh_dir, home);
    // sessions.toml may mean an RDP profile by this name, which must stay so.
    let (profiles, _) = profile::load_all(config_dir);
    let is_profile = profiles
        .iter()
        .filter(|p| Some(p.id.as_str()) != except)
        .any(|p| same_name(&p.name, alias) || same_name(&p.id, alias));
    // So may it mean a telnet, serial or SFTP session.
    let is_plain = plain_has(config_dir, alias);
    // Also a further name of a Host line, which this file would take over.
    if is_profile || is_plain || known.hosts.iter().any(|h| h.is_named(alias)) {
        return Err(gettext("A session of this name exists already."));
    }
    let empty = format!("{}\nHost {alias}\n", ssh_file::HEADER);
    // The port as a plain number.
    let normal = NewSession {
        port: port.map(|port| port.to_string()).unwrap_or_default(),
        ..session.clone()
    };
    let text = ssh_file::rewrite(&empty, alias, &normal)?;
    let file = ssh_dir.join(SSH_DIR).join(format!("{alias}.conf"));
    if file.symlink_metadata().is_ok() {
        return Err(gettext("A session of this name exists already."));
    }
    let failed = |err: io::Error| {
        let text = gettext("~/.ssh/config could not be extended: {reason}");
        text.replace("{reason}", &err.to_string())
    };
    let include = plan_include(&ssh_dir, crate::ssh::own_config().is_some()).map_err(failed)?;
    if let Some(include) = include.as_ref().filter(|i| confirmed != Some(*i)) {
        return Ok(Outcome::Confirm(include.clone()));
    }
    for dir in [&ssh_dir, &ssh_dir.join(SSH_DIR)] {
        match files::create_private_dir(dir) {
            Err(err) if err.kind() != io::ErrorKind::AlreadyExists => return Err(err.to_string()),
            _ => {}
        }
    }
    // First, because a session file without it would have no effect. The other
    // way round the line is harmless.
    if let Some(include) = &include {
        add_include(include).map_err(failed)?;
    }
    let backup = include.and_then(|i| i.backup);
    create(&file, &text).map_err(|err| {
        let reason = if err.kind() == io::ErrorKind::AlreadyExists {
            gettext("A session of this name exists already.")
        } else {
            err.to_string()
        };
        match &backup {
            None => reason,
            // The configuration has changed although there is no session.
            Some(backup) => {
                let text = gettext("~/.ssh/config was extended. Backup: {file}");
                let text = text.replace("{file}", &backup.display().to_string());
                format!("{reason} {text}")
            }
        }
    })?;
    Ok(Outcome::Saved(Saved {
        backup,
        ..Saved::new(file)
    }))
}

/// Writes a new file that only the user can read. It appears complete or not at
/// all, and never replaces another one.
pub(crate) fn create(path: &Path, text: &str) -> io::Result<()> {
    let temporary = temporary(path);
    write_new(&temporary, text.as_bytes(), Access::PRIVATE)?;
    // Unlike rename, this fails if the target exists.
    let written = fs::hard_link(&temporary, path);
    let _ = fs::remove_file(&temporary);
    written
}

/// A new name next to `path`. The leading dot keeps it out of patterns such as
/// "config.*" or "*", with which ssh would read it.
pub(crate) fn temporary(path: &Path) -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let number = COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.lotse-{}-{number}", std::process::id()))
}

/// Creates a file. Removes it again if it could not be written completely.
pub(crate) fn write_new(path: &Path, bytes: &[u8], access: Access) -> io::Result<()> {
    let mut file = files::create_new(path, access)?;
    let written = file
        .write_all(bytes)
        // Not limited by the umask.
        .and_then(|()| files::set_access(&file, access))
        .and_then(|()| file.sync_all());
    if written.is_err() {
        let _ = fs::remove_file(path);
    }
    written
}

/// Whether a configuration includes our directory for every host: before the
/// first Host or Match line.
fn includes_us(text: &str, ssh_dir: &Path) -> bool {
    let pattern = format!("{SSH_DIR}/*.conf");
    let absolute = ssh_dir.join(&pattern).display().to_string();
    for line in text.lines() {
        let Ok(Some((keyword, args))) = ssh_config::split_line(line) else {
            continue;
        };
        match keyword.as_str() {
            "host" | "match" => return false,
            "include" => {
                let ours = |arg: &String| {
                    *arg == pattern || *arg == format!("~/.ssh/{pattern}") || *arg == absolute
                };
                if args.iter().any(ours) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// Paths in the question have to be shown exactly as they are.
fn showable(path: &Path) -> io::Result<()> {
    match path.to_str() {
        Some(text) if !text.contains(char::is_control) => Ok(()),
        _ => Err(io::Error::other(gettext("the path cannot be displayed"))),
    }
}

/// The Include line that an SSH session of Lotse needs, if it is missing.
pub fn include_needed(home: &Path) -> Result<Option<Include>, String> {
    plan_include(&home.join(".ssh"), crate::ssh::own_config().is_some()).map_err(|err| {
        let text = gettext("~/.ssh/config could not be extended: {reason}");
        text.replace("{reason}", &err.to_string())
    })
}

/// Lotse's own ssh configuration, below the configuration folder: what every
/// ssh of Lotse reads (`ssh -F`) where ~/.ssh/config keeps no Include line
/// (settings: ssh_config_include, decision 359).
pub const OWN_CONFIG: &str = "lotse/ssh_config";

/// The text of that file: the sessions of Lotse first, as the Include line
/// at the top of ~/.ssh/config reads them, then the configuration of the
/// user and of the system, which ssh does not read by itself once it is
/// given a file. `None` for a system file that cannot stand in it.
pub fn own_config_text(system: &Path) -> Option<String> {
    // ssh reads "/" on Windows as well, and a backslash may escape.
    let system = system.to_str()?.replace('\\', "/");
    if system.is_empty() || system.contains(['"', '\n', '\r']) {
        return None;
    }
    Some(format!(
        "# Written by Lotse for \"ssh -F\" (ssh_config_include = false in\n\
         # settings.toml): its sessions, then the configuration of the user and\n\
         # of the system. Changes here are overwritten.\n\
         Include ~/.ssh/{SSH_DIR}/*.conf\n\
         Include ~/.ssh/config\n\
         Include \"{system}\"\n"
    ))
}

/// Where ssh keeps the configuration of the system.
pub fn system_ssh_config() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("PROGRAMDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
            .join(r"ssh\ssh_config")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/etc/ssh/ssh_config")
    }
}

/// Writes Lotse's own ssh configuration if it is missing or not as it should
/// be, and returns its path.
pub fn write_own_config(config_dir: &Path) -> io::Result<PathBuf> {
    let path = config_dir.join(OWN_CONFIG);
    let text = own_config_text(&system_ssh_config())
        .ok_or_else(|| io::Error::other(gettext("the path cannot be displayed")))?;
    match fs::read(&path) {
        Ok(old) if old == text.as_bytes() => return Ok(path),
        Ok(_) => {}
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err),
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temporary = temporary(&path);
    write_new(&temporary, text.as_bytes(), Access::PRIVATE)?;
    let renamed = fs::rename(&temporary, &path);
    if renamed.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    renamed.map(|()| path)
}

/// The path of Lotse's own ssh configuration as ssh is given it: the same
/// path, or one of the system that ssh can use better (on Windows the short
/// name of a path with a space); an error is a note for the user, and the
/// path is used as it is.
pub type ForSsh = fn(&Path) -> Result<PathBuf, String>;

/// Follows ssh_config_include of settings.toml: with false, writes Lotse's
/// own ssh configuration and hands it to every ssh of Lotse; with true, or
/// settings that cannot be read, ssh reads its own files. Runs before the
/// first ssh of a start, and again when the settings are read. Returns the
/// note of `for_ssh`, if any. Blocking.
pub fn apply_own_config(config_dir: &Path, for_ssh: ForSsh) -> Result<Option<String>, String> {
    let include = crate::settings::load(config_dir).map_or(true, |s| s.ssh_config_include);
    if include {
        crate::ssh::set_own_config(None);
        return Ok(None);
    }
    match write_own_config(config_dir) {
        Ok(path) => {
            let (path, note) = match for_ssh(&path) {
                Ok(usable) => (usable, None),
                Err(note) => (path, Some(note)),
            };
            crate::ssh::set_own_config(Some(&path));
            Ok(note)
        }
        Err(err) => {
            crate::ssh::set_own_config(None);
            let text = gettext("The ssh configuration of Lotse could not be written: {reason}");
            Err(text.replace("{reason}", &err.to_string()))
        }
    }
}

/// "Only in Lotse" in the question about the Include line: ~/.ssh/config
/// stays as it is. Stores that in settings.toml and hands Lotse's own
/// configuration to every ssh of Lotse from now on. Blocking.
pub fn keep_ssh_config(config_dir: &Path, for_ssh: ForSsh) -> Result<Option<String>, String> {
    crate::settings::decline_include(config_dir)?;
    apply_own_config(config_dir, for_ssh)
}

/// The change that is needed so that ssh reads our files, if any. Writes
/// nothing. None where every ssh of Lotse reads its own configuration
/// (`own_config`): ~/.ssh/config stays as it is.
fn plan_include(ssh_dir: &Path, own_config: bool) -> io::Result<Option<Include>> {
    if own_config {
        return Ok(None);
    }
    let config = ssh_dir.join("config");
    match fs::symlink_metadata(&config) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            showable(&config)?;
            return Ok(Some(Include {
                line: INCLUDE,
                config,
                backup: None,
                old: Vec::new(),
                access: Access::PRIVATE,
            }));
        }
        Err(err) => return Err(err),
        Ok(_) => {}
    }
    // The configuration may be a link into a directory of dotfiles.
    let config = config.canonicalize()?;
    let mut file = open_regular(&config)?;
    let meta = file.metadata()?;
    // Replacing the file would break these.
    let mut old = Vec::new();
    file.read_to_end(&mut old)?;
    if includes_us(&String::from_utf8_lossy(&old), ssh_dir) {
        return Ok(None);
    }
    if !files::is_replaceable(&meta) {
        let text = gettext("the file is read-only, linked or belongs to somebody else");
        return Err(io::Error::other(text));
    }
    let backup = free_backup(ssh_dir)?;
    showable(&config)?;
    showable(&backup)?;
    Ok(Some(Include {
        line: INCLUDE,
        config,
        backup: Some(backup),
        old,
        access: Access::of(&meta),
    }))
}

/// Adds the Include line at the top of ~/.ssh/config. The rest of the file stays
/// byte for byte as it is, and a copy is made before.
fn add_include(include: &Include) -> io::Result<()> {
    let line = format!("{}\n", include.line);
    let Some(backup) = &include.backup else {
        return create(&include.config, &line);
    };
    write_new(backup, &include.old, Access::PRIVATE)?;
    let mut new = line.into_bytes();
    new.extend_from_slice(&include.old);
    let temporary = temporary(&include.config);
    write_new(&temporary, &new, include.access)?;
    let replaced = replace(&temporary, &include.config, &include.old);
    if replaced.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    replaced
}

/// Opens a regular file; anything else could block.
fn open_regular(path: &Path) -> io::Result<fs::File> {
    let file = files::open_without_blocking(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other(gettext("not a regular file")));
    }
    Ok(file)
}

/// Puts the new file in place, unless somebody has edited the old one meanwhile.
fn replace(new: &Path, target: &Path, expected: &[u8]) -> io::Result<()> {
    let mut current = Vec::new();
    open_regular(target)?.read_to_end(&mut current)?;
    if current != expected {
        return Err(io::Error::other(gettext("the file has just been changed")));
    }
    fs::rename(new, target)
}

/// The first free name for a copy. The leading dot keeps the copy out of
/// patterns such as "config.*".
fn free_backup(ssh_dir: &Path) -> io::Result<PathBuf> {
    for number in 1..1000 {
        let path = ssh_dir.join(format!(".config.lotse-backup-{number}"));
        match path.symlink_metadata() {
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(path),
            Err(err) => return Err(err),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// Places of the sessions in ~/.ssh/lotse_config.d, by alias.
pub fn ssh_placements(home: &Path) -> BTreeMap<String, Placement> {
    let dir = home.join(".ssh").join(SSH_DIR);
    let mut out = BTreeMap::new();
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let ours = entries
        .map(|e| e.path())
        .filter(|path| path.extension().is_some_and(|e| e == "conf"));
    for path in ours.take(MAX_FILES) {
        let Some(alias) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Ok(text) = ssh_config::read_regular(&path) else {
            continue;
        };
        let (folder, favorite) = ssh_file::placement(&text);
        let extras = ssh_file::extras(&text);
        let placement = Placement {
            title: ssh_file::title(&text),
            folder,
            favorite,
            extras,
        };
        out.insert(alias.to_owned(), placement);
    }
    out
}

// The tests rely on modes, symbolic links and the ssh of Unix.
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    struct Home(crate::testdir::TestDir);

    impl Home {
        fn new(name: &str) -> Self {
            let dir = crate::testdir::TestDir::new(&format!("st-{name}"));
            Self(dir)
        }

        fn save(&self, session: &NewSession) -> Result<Saved, String> {
            // As a user who agrees to every question.
            let mut include = None;
            loop {
                let config_dir = self.0.join(".config");
                match save(&self.0, &config_dir, session, include.as_ref())? {
                    Outcome::Saved(saved) => return Ok(saved),
                    Outcome::Confirm(new) => include = Some(new),
                }
            }
        }

        fn ssh(&self, name: &str) -> PathBuf {
            self.0.join(".ssh").join(name)
        }

        fn read(&self, name: &str) -> String {
            fs::read_to_string(self.ssh(name)).expect(name)
        }

        /// Names in ~/.ssh, sorted.
        fn names(&self) -> Vec<String> {
            let entries = fs::read_dir(self.0.join(".ssh")).expect("dir").flatten();
            let mut names: Vec<_> = entries
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }
    }

    fn ssh(name: &str) -> NewSession {
        NewSession {
            name: name.into(),
            host: "192.0.2.50".into(),
            port: "2222".into(),
            user: "me".into(),
            folder: "Prod/Web".into(),
            favorite: true,
            ..NewSession::default()
        }
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).expect("meta").permissions().mode() & 0o777
    }

    #[test]
    fn ssh_session_without_a_configuration() {
        let home = Home::new("none");
        let saved = home.save(&ssh("web9")).expect("save");
        assert_eq!(saved.backup, None);
        assert_eq!(home.names(), ["config", "lotse_config.d"]);
        assert_eq!(mode(&home.ssh("config")), 0o600);
        assert_eq!(mode(&home.0.join(".ssh")), 0o700);
        assert_eq!(mode(&saved.file), 0o600);
        // What is written is found again, through the Include line.
        let config = ssh_config::load(&home.0.join(".ssh"), &home.0);
        assert_eq!(config.problems, Vec::<String>::new());
        let host = &config.hosts[0];
        assert_eq!(host.alias, "web9");
        assert_eq!(host.hostname.as_deref(), Some("192.0.2.50"));
        assert_eq!(host.port.as_deref(), Some("2222"));
        let expected = Placement {
            title: String::new(),
            folder: "Prod/Web".into(),
            favorite: true,
            extras: Extras::default(),
        };
        assert_eq!(ssh_placements(&home.0).get("web9"), Some(&expected));
        // A second one only adds its own file.
        let before = home.read("config");
        home.save(&ssh("web10")).expect("save");
        assert_eq!(home.read("config"), before);
        assert!(home.save(&ssh("web9")).is_err());
    }

    /// The real client must understand the file. `-G` only prints the result.
    #[test]
    fn openssh_understands_the_file() {
        let home = Home::new("client");
        let saved = home.save(&ssh("web9")).expect("save");
        let Some(text) = ssh_g(&saved.file, "web9") else {
            return;
        };
        for line in ["hostname 192.0.2.50", "port 2222", "user me"] {
            assert!(text.lines().any(|l| l == line), "{line}");
        }
    }

    /// The same for what only ssh knows, with values that try to be more than
    /// one option. Every one of them must arrive as it was typed.
    #[test]
    fn openssh_takes_the_options_as_they_were_typed() {
        use crate::tunnels::{Kind as Way, Tunnel};
        let home = Home::new("options");
        let command = "echo 100% \"done\" # no comment; ls -l 'a b' \\ $HOME";
        let session = NewSession {
            ssh: SshOptions {
                key_file: "~/.ssh/my key # 1".into(),
                jump: "me@bastion:2222,[2001:db8::1]:22".into(),
                x11: true,
                agent: true,
                command: command.into(),
                keepalive: "45".into(),
                compression: true,
                proxy_command: String::new(),
                forwards: vec![
                    Tunnel::parse(Way::Local, "8080", "db:5432").expect("tunnel"),
                    Tunnel::parse(Way::Remote, "9000", "[::1]:22").expect("tunnel"),
                    Tunnel::parse(Way::Dynamic, "1080", "").expect("tunnel"),
                ],
            },
            ..ssh("web9")
        };
        // What cannot be written safely is refused before anything is written.
        let bad = |change: &dyn Fn(&mut SshOptions)| {
            let mut session = ssh("web10");
            change(&mut session.ssh);
            session.problem()
        };
        assert_eq!(
            bad(&|o| o.key_file = "a\nUser x".into()),
            Some(Field::KeyFile)
        );
        assert_eq!(bad(&|o| o.key_file = "a\" b".into()), Some(Field::KeyFile));
        assert_eq!(
            bad(&|o| o.key_file = "-oProxyCommand=x".into()),
            Some(Field::KeyFile)
        );
        assert_eq!(bad(&|o| o.jump = "a b".into()), Some(Field::Jump));
        assert_eq!(
            bad(&|o| o.jump = "-oProxyCommand=x".into()),
            Some(Field::Jump)
        );
        assert_eq!(bad(&|o| o.jump = "a;b".into()), Some(Field::Jump));
        // ssh refuses the file for these, and with it every host.
        for jump in [
            "a,", "a,,b", "a@", "@", ":22", "a:0", "a:99999", "a:b", "[", "[::1", "a,-b", "u@-b",
            "-u@b", "[::1]x", "[abc]", "a:22:33", ",",
        ] {
            assert_eq!(bad(&|o| o.jump = jump.into()), Some(Field::Jump), "{jump}");
        }
        for jump in [
            "a",
            "none",
            "me@a.example:22,b",
            "u@[2001:db8::1]:22",
            "[::1]",
        ] {
            assert_eq!(bad(&|o| o.jump = jump.into()), None, "{jump}");
        }
        assert_eq!(
            bad(&|o| o.command = "a\nUser x".into()),
            Some(Field::Command)
        );
        assert_eq!(bad(&|o| o.command = " a".into()), Some(Field::Command));
        // ssh refuses a file with such a line, and with it every host.
        for key in ["~/.ssh/o'brien", "my dir\\", "a\\\\b"] {
            assert_eq!(
                bad(&|o| o.key_file = key.into()),
                Some(Field::KeyFile),
                "{key}"
            );
        }
        for command in ["echo it's", "echo \"open", "=x", "#x", "a 'b\\' c"] {
            assert_eq!(
                bad(&|o| o.command = command.into()),
                Some(Field::Command),
                "{command}"
            );
        }
        for command in ["echo 'it is'", "a \\' b", "echo \"a 'b\" c", "a\\\\"] {
            assert_eq!(bad(&|o| o.command = command.into()), None, "{command}");
        }
        for keepalive in ["0", "86401", "1 ", "+5", "x"] {
            assert_eq!(
                bad(&|o| o.keepalive = keepalive.into()),
                Some(Field::Keepalive)
            );
        }
        assert_eq!(bad(&|o| o.keepalive = "86400".into()), None);
        assert_eq!(session.problem(), None);
        let saved = home.save(&session).expect("save");
        let Some(text) = ssh_g(&saved.file, "web9") else {
            return;
        };
        // Values at the edge of what is accepted: ssh reads the file, also for
        // another host, and gets them as typed.
        let edge = [
            ("#key", "echo 'it is' # x"),
            ("=key", "a \\' b"),
            ("a#b c", "echo \"a 'b\" c"),
            ("%d/key", "a\\\\"),
        ];
        let jumps = ["a", "me@a.example:22,b", "u@[2001:db8::1]:22", "[::1]"];
        for (number, (key, command)) in edge.into_iter().enumerate() {
            let alias = format!("edge{number}");
            let mut session = ssh(&alias);
            session.ssh.key_file = key.into();
            session.ssh.command = command.into();
            session.ssh.jump = jumps[number].into();
            assert_eq!(session.problem(), None, "{key} {command}");
            let saved = home.save(&session).expect("save");
            let text = ssh_g(&saved.file, &alias).expect("ssh");
            for line in [
                format!("identityfile {key}"),
                format!("remotecommand {command}"),
                format!("proxyjump {}", jumps[number]),
            ] {
                assert!(text.lines().any(|l| l == line), "{line} not in:\n{text}");
            }
            let other = ssh_g(&saved.file, "elsewhere").expect("ssh");
            assert!(other.lines().any(|l| l == "hostname elsewhere"));
        }
        for line in [
            "hostname 192.0.2.50".to_owned(),
            "identityfile ~/.ssh/my key # 1".to_owned(),
            "proxyjump me@bastion:2222,[2001:db8::1]:22".to_owned(),
            "forwardx11 yes".to_owned(),
            "forwardagent yes".to_owned(),
            "serveraliveinterval 45".to_owned(),
            format!("remotecommand {command}"),
            "requesttty true".to_owned(),
            "localforward [localhost]:8080 [db]:5432".to_owned(),
            "remoteforward [localhost]:9000 [::1]:22".to_owned(),
            "dynamicforward [localhost]:1080".to_owned(),
        ] {
            assert!(text.lines().any(|l| l == line), "{line} not in:\n{text}");
        }
    }

    #[test]
    fn existing_configuration_is_backed_up_and_kept() {
        let home = Home::new("backup");
        fs::create_dir(home.0.join(".ssh")).expect("dir");
        // Not even UTF-8, and without a final line end.
        let old = b"Host a\n    User \xff\n# end".to_vec();
        fs::write(home.ssh("config"), &old).expect("write");
        fs::set_permissions(home.ssh("config"), Permissions::from_mode(0o644)).expect("mode");
        let saved = home.save(&ssh("web9")).expect("save");
        let backup = saved.backup.expect("backup");
        assert_eq!(fs::read(&backup).expect("backup"), old);
        assert_eq!(mode(&backup), 0o600);
        let new = fs::read(home.ssh("config")).expect("config");
        assert!(new.ends_with(&old));
        let added = String::from_utf8(new[..new.len() - old.len()].to_vec()).expect("text");
        assert_eq!(added, format!("{INCLUDE}\n"), "exactly one line");
        assert_eq!(mode(&home.ssh("config")), 0o644);
        assert_eq!(
            home.names(),
            [".config.lotse-backup-1", "config", "lotse_config.d"]
        );
        // The line is there now, so nothing is touched any more.
        assert_eq!(home.save(&ssh("web10")).expect("save").backup, None);
        assert_eq!(fs::read(home.ssh("config")).expect("config"), new);
    }

    #[test]
    fn include_inside_a_host_block_does_not_count() {
        let dir = Path::new("/h/.ssh");
        for text in [
            INCLUDE,
            "include \"lotse_config.d/*.conf\"",
            "User x\nInclude other ~/.ssh/lotse_config.d/*.conf\n",
            "Include=/h/.ssh/lotse_config.d/*.conf",
        ] {
            assert!(includes_us(text, dir), "{text}");
        }
        for text in [
            "",
            "#Include lotse_config.d/*.conf",
            "Host *\n  Include lotse_config.d/*.conf",
            "Match all\nInclude lotse_config.d/*.conf",
            "Include lotse_config.d/a.conf",
        ] {
            assert!(!includes_us(text, dir), "{text}");
        }
    }

    #[test]
    fn linked_configuration_stays_a_link() {
        let home = Home::new("link");
        fs::create_dir(home.0.join(".ssh")).expect("dir");
        fs::create_dir(home.0.join("dotfiles")).expect("dir");
        let target = home.0.join("dotfiles/ssh");
        fs::write(&target, "Host a\n").expect("write");
        std::os::unix::fs::symlink(&target, home.ssh("config")).expect("link");
        home.save(&ssh("web9")).expect("save");
        let meta = fs::symlink_metadata(home.ssh("config")).expect("meta");
        assert!(meta.is_symlink());
        assert!(fs::read_to_string(&target).expect("read").contains(INCLUDE));
        // A dangling link is an error and leaves nothing behind.
        fs::remove_file(&target).expect("remove");
        assert!(home.save(&ssh("web10")).is_err());
        assert!(!home.ssh("lotse_config.d/web10.conf").exists());
        assert!(fs::symlink_metadata(&target).is_err());
    }

    fn ssh_g(config: &Path, host: &str) -> Option<String> {
        let run = std::process::Command::new("ssh")
            .arg("-F")
            .arg(config)
            .args(["-G", host])
            .output();
        // The client may be missing where the package is built.
        let run = run.ok()?;
        assert!(run.status.success(), "{:?}", run.stderr);
        Some(String::from_utf8_lossy(&run.stdout).into_owned())
    }

    #[test]
    fn without_the_include_line_ssh_reads_the_configuration_of_lotse() {
        let home = Home::new("own-config");
        let dir = home.0.join(".ssh");
        fs::create_dir_all(dir.join(SSH_DIR)).expect("dir");
        fs::write(home.ssh("config"), "Host work\n  User w\n").expect("write");
        // Nothing to ask: ~/.ssh/config stays as it is.
        assert_eq!(plan_include(&dir, true).expect("plan"), None);
        assert!(plan_include(&dir, false).expect("plan").is_some());

        let config_dir = home.0.join(".config");
        let path = write_own_config(&config_dir).expect("write");
        assert_eq!(path, config_dir.join("lotse/ssh_config"));
        let text = fs::read_to_string(&path).expect("read");
        let system = system_ssh_config().display().to_string().replace('\\', "/");
        assert!(
            text.ends_with(&format!(
                "Include ~/.ssh/lotse_config.d/*.conf\nInclude ~/.ssh/config\nInclude \"{system}\"\n"
            )),
            "{text}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).expect("meta").permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        // Changed by hand: written anew; as it should be: left alone.
        fs::write(&path, "Include /elsewhere\n").expect("write");
        write_own_config(&config_dir).expect("write");
        assert_eq!(fs::read_to_string(&path).expect("read"), text);
        let before = fs::metadata(&path)
            .and_then(|m| m.modified())
            .expect("time");
        write_own_config(&config_dir).expect("write");
        let after = fs::metadata(&path)
            .and_then(|m| m.modified())
            .expect("time");
        assert_eq!(before, after);

        // ssh finds the sessions of Lotse and the hosts of the user. "~" is
        // the real home, so the copy names this one.
        fs::write(
            home.ssh("lotse_config.d/web9.conf"),
            "Host web9\n  User me\n",
        )
        .expect("write");
        let copy = home.0.join("ssh_config-copy");
        fs::write(&copy, text.replace("~/.ssh", &dir.display().to_string())).expect("copy");
        for (host, user) in [("web9", "me"), ("work", "w")] {
            if let Some(out) = ssh_g(&copy, host) {
                assert!(out.lines().any(|l| l == format!("user {user}")), "{host}");
            }
        }

        // The system file is written with "/", and one that cannot be quoted
        // is refused.
        let windows = own_config_text(Path::new(r"C:\ProgramData\ssh\ssh_config"));
        assert!(
            windows
                .expect("text")
                .ends_with("Include \"C:/ProgramData/ssh/ssh_config\"\n")
        );
        assert_eq!(own_config_text(Path::new("/etc/a\"b")), None);
        assert_eq!(own_config_text(Path::new("")), None);
    }

    /// Neither the backup nor anything else may match the user's patterns.
    #[test]
    fn backup_is_not_included_by_the_user() {
        let home = Home::new("glob");
        let dir = home.0.join(".ssh");
        fs::create_dir(&dir).expect("dir");
        let old = format!("Include {0}/config.*\nHost old\n  User u\n", dir.display());
        fs::write(home.ssh("config"), &old).expect("write");
        fs::write(home.ssh("config.work"), "Host work\n  User w\n").expect("write");
        home.save(&ssh("web9")).expect("save");
        // ssh looks for relative names in the real home, so make it absolute.
        let text = home.read("config");
        let ours = format!("Include {}/lotse_config.d/*.conf", dir.display());
        let copy = home.0.join("config-copy");
        fs::write(&copy, text.replace(INCLUDE, &ours)).expect("copy");
        for (host, user) in [("web9", "me"), ("work", "w"), ("old", "u")] {
            if let Some(out) = ssh_g(&copy, host) {
                assert!(out.lines().any(|l| l == format!("user {user}")), "{host}");
            }
        }
    }

    #[test]
    fn nothing_is_written_without_confirmation() {
        let home = Home::new("confirm");
        let ask = |confirmed: Option<&Include>| {
            save(&home.0, &home.0.join(".config"), &ssh("web9"), confirmed)
        };
        let plan = |confirmed: Option<&Include>| match ask(confirmed) {
            Ok(Outcome::Confirm(include)) => include,
            other => panic!("{other:?}"),
        };
        // Without a file: not even the directories.
        let first = plan(None);
        assert_eq!(first.line, "Include lotse_config.d/*.conf");
        assert_eq!((&first.config, &first.backup), (&home.ssh("config"), &None));
        assert!(!home.0.join(".ssh").exists());

        fs::create_dir(home.0.join(".ssh")).expect("dir");
        fs::write(home.ssh("config"), "Host a\n").expect("write");
        // A file has appeared: what was confirmed no longer holds.
        let second = plan(Some(&first));
        assert_eq!(second.backup, Some(home.ssh(".config.lotse-backup-1")));
        // Edited, or the name of the backup taken: the same.
        fs::write(home.ssh("config"), "Host b\n").expect("write");
        let third = plan(Some(&second));
        fs::write(home.ssh(".config.lotse-backup-1"), "other").expect("write");
        let fourth = plan(Some(&third));
        assert_eq!(fourth.backup, Some(home.ssh(".config.lotse-backup-2")));
        assert_eq!(home.names(), [".config.lotse-backup-1", "config"]);
        assert_eq!(home.read("config"), "Host b\n");

        let Ok(Outcome::Saved(saved)) = ask(Some(&fourth)) else {
            panic!("not saved");
        };
        // Exactly what was shown.
        assert_eq!(saved.backup, fourth.backup);
        assert_eq!(home.read(".config.lotse-backup-2"), "Host b\n");
        assert_eq!(home.read(".config.lotse-backup-1"), "other");
        assert_eq!(home.read("config"), format!("{INCLUDE}\nHost b\n"));
        // With the line in place there is no question any more.
        let next = save(&home.0, &home.0.join(".config"), &ssh("web10"), None);
        assert!(matches!(next, Ok(Outcome::Saved(_))));
    }

    #[test]
    fn paths_that_cannot_be_shown_are_refused() {
        let home = Home::new("odd");
        let odd = home.0.join("a\nb");
        let ask = || save(&odd, &odd.join(".config"), &ssh("web9"), None);
        // Without a file, and with one.
        assert!(ask().is_err());
        fs::create_dir_all(odd.join(".ssh")).expect("dir");
        fs::write(odd.join(".ssh/config"), "Host a\n").expect("write");
        assert!(ask().is_err());
        // Nothing has to be shown if the line is there already.
        fs::write(odd.join(".ssh/config"), format!("{INCLUDE}\n")).expect("write");
        assert!(matches!(ask(), Ok(Outcome::Saved(_))));
    }

    #[test]
    fn changed_file_is_not_replaced() {
        let home = Home::new("changed");
        let (new, target) = (home.0.join("new"), home.0.join("target"));
        fs::write(&new, "new").expect("write");
        fs::write(&target, "edited").expect("write");
        assert!(replace(&new, &target, b"old").is_err());
        assert_eq!(fs::read(&target).expect("read"), b"edited");
        replace(&new, &target, b"edited").expect("replace");
        assert_eq!(fs::read(&target).expect("read"), b"new");
    }

    #[test]
    fn files_that_cannot_be_replaced_safely_are_left_alone() {
        let home = Home::new("refuse");
        fs::create_dir(home.0.join(".ssh")).expect("dir");
        fs::write(home.ssh("config"), "Host a\n").expect("write");
        let set = |mode| {
            fs::set_permissions(home.ssh("config"), Permissions::from_mode(mode)).expect("mode");
        };
        set(0o444);
        assert!(home.save(&ssh("web9")).is_err());
        set(0o600);
        fs::hard_link(home.ssh("config"), home.0.join("other")).expect("link");
        assert!(home.save(&ssh("web9")).is_err());
        assert_eq!(home.read("config"), "Host a\n");
        // No backup, no temporary file, no session.
        assert_eq!(home.names(), ["config"]);
        assert!(!home.ssh("lotse_config.d/web9.conf").exists());
    }

    #[test]
    fn parallel_saves_do_not_disturb_each_other() {
        let home = Home::new("parallel");
        fs::create_dir(home.0.join(".ssh")).expect("dir");
        fs::write(home.ssh("config"), "Host a\n").expect("write");
        std::thread::scope(|scope| {
            for i in 0..8 {
                let home = &home;
                scope.spawn(move || home.save(&ssh(&format!("web{i}"))).expect("save"));
            }
        });
        assert_eq!(home.read("config").matches(INCLUDE).count(), 1);
        assert_eq!(
            home.names(),
            [".config.lotse-backup-1", "config", "lotse_config.d"]
        );
        let config = ssh_config::load(&home.0.join(".ssh"), &home.0);
        assert_eq!(config.hosts.len(), 9);
    }

    /// Names in sessions.toml keep their meaning.
    #[test]
    fn names_of_other_kinds_are_taken() {
        let home = Home::new("names");
        let rdp = NewSession {
            kind: Kind::Rdp,
            name: "foo".into(),
            host: "srv".into(),
            ..NewSession::default()
        };
        let dir = profile::dir(&home.0.join(".config"));
        fs::create_dir_all(&dir).expect("dir");
        fs::write(dir.join("x.toml"), "name = 'foo'\nhost = 'h'\n").expect("write");
        assert!(home.save(&ssh("foo")).is_err());
        assert!(home.save(&ssh("x")).is_err());
        let save = |name: &str| {
            home.save(&NewSession {
                name: name.into(),
                ..rdp.clone()
            })
        };
        // In any spelling.
        assert!(home.save(&ssh("FOO")).is_err() && save("Foo").is_err() && save("X").is_err());
        // The file name would be the name of another profile, or differ in case.
        fs::write(dir.join("y.toml"), "name = 'A-b'\nhost = 'h'\n").expect("write");
        fs::write(dir.join("C-D.toml"), "name = 'other'\nhost = 'h'\n").expect("write");
        assert!(save("a/b").expect("save").file.ends_with("a-b-2.toml"));
        assert!(save("c/d").expect("save").file.ends_with("c-d-2.toml"));
    }

    /// A further name of a Host line is a session already (GitHub issue 4):
    /// a file of lotse_config.d by that name would take it over for ssh.
    #[test]
    fn further_names_of_a_host_line_are_taken() {
        let home = Home::new("further");
        fs::create_dir_all(home.ssh("")).expect("dir");
        let config = "Host db1 db2\n    HostName db.example.org\n";
        fs::write(home.ssh("config"), config).expect("write");
        let taken = Err(gettext("A session of this name exists already."));
        assert_eq!(home.save(&ssh("db1")).map(|_| ()), taken);
        assert_eq!(home.save(&ssh("db2")).map(|_| ()), taken);
        assert!(!home.ssh("lotse_config.d/db2.conf").exists());
        assert_eq!(home.read("config"), config);
    }

    #[test]
    fn telnet_serial_and_sftp_sessions() {
        let home = Home::new("plain");
        let config = home.0.join(".config");
        let telnet = NewSession {
            kind: Kind::Telnet,
            name: "Switch 1".into(),
            host: "10.0.0.2".into(),
            folder: "Network".into(),
            ..NewSession::default()
        };
        let saved = home.save(&telnet).expect("save");
        assert!(
            saved
                .file
                .ends_with(".config/lotse/sessions.d/switch-1.toml")
        );
        assert_eq!(mode(&saved.file), 0o600);
        let text = fs::read_to_string(&saved.file).expect("read");
        let expected = "# Managed by Lotse.\ntype = \"telnet\"\nname = \"Switch 1\"\nhost = \"10.0.0.2\"\nport = 23\nfolder = \"Network\"\nfavorite = false\n";
        assert_eq!(text, expected);
        // The name is taken, in any spelling and as a file name.
        assert!(home.save(&telnet).is_err());
        let again = NewSession {
            name: "switch-1".into(),
            ..telnet.clone()
        };
        assert!(home.save(&again).is_err());
        let serial = NewSession {
            kind: Kind::Serial,
            name: "Console".into(),
            serial: Serial {
                device: "/dev/ttyUSB0".into(),
                baud: 115_200,
                ..Serial::default()
            },
            favorite: true,
            ..NewSession::default()
        };
        home.save(&serial).expect("save");
        let sftp = NewSession {
            kind: Kind::Sftp,
            name: "Files".into(),
            host: "files.example".into(),
            port: "2222".into(),
            user: "me".into(),
            ..NewSession::default()
        };
        home.save(&sftp).expect("save");
        let (sessions, errors) = plain::load_all(&config);
        assert!(errors.is_empty(), "{errors:?}");
        let labels: Vec<String> = sessions.iter().map(Plain::label).collect();
        let expected = [
            "/dev/ttyUSB0 (115200 8N1)",
            "me@files.example:2222",
            "10.0.0.2",
        ];
        assert_eq!(labels, expected);
        assert!(sessions[0].favorite && sessions[2].folder == "Network");
        // What cannot be meant is refused, field by field.
        let bad = |change: &dyn Fn(&mut NewSession), base: &NewSession| {
            let mut session = base.clone();
            change(&mut session);
            session.problem()
        };
        assert_eq!(bad(&|s| s.host = "-x".into(), &telnet), Some(Field::Host));
        assert_eq!(bad(&|s| s.port = "0".into(), &telnet), Some(Field::Port));
        assert_eq!(bad(&|s| s.user = "me".into(), &telnet), Some(Field::User));
        assert_eq!(bad(&|s| s.name = " ".into(), &telnet), Some(Field::Name));
        assert_eq!(
            bad(&|s| s.serial.device = "ttyS0".into(), &serial),
            Some(Field::Device)
        );
        assert_eq!(bad(&|s| s.serial.baud = 1234, &serial), Some(Field::Device));
        assert_eq!(
            bad(&|s| s.serial.data_bits = 9, &serial),
            Some(Field::Device)
        );
        assert_eq!(bad(&|s| s.name = String::new(), &serial), Some(Field::Name));
        assert_eq!(bad(&|s| s.user = "a b".into(), &sftp), Some(Field::User));
        assert_eq!(bad(&|s| s.user = "a@b".into(), &sftp), Some(Field::User));
        assert_eq!(bad(&|s| s.host = "a%b".into(), &sftp), Some(Field::Host));
        assert_eq!(
            telnet.problem().or(serial.problem()).or(sftp.problem()),
            None
        );
        // A name that sessions.toml would read as kind and file.
        assert_eq!(
            bad(&|s| s.name = "Telnet:x".into(), &telnet),
            Some(Field::Name)
        );
        assert_eq!(
            bad(&|s| s.name = "sftp:files".into(), &serial),
            Some(Field::Name)
        );
        let rdp = NewSession {
            kind: Kind::Rdp,
            name: "rdp:desk".into(),
            host: "desk".into(),
            ..NewSession::default()
        };
        assert_eq!(rdp.problem(), Some(Field::Name));
        // The names of these sessions are taken for the other kinds as well.
        for name in ["switch 1", "SWITCH-1"] {
            let rdp = NewSession {
                name: name.into(),
                ..rdp.clone()
            };
            assert!(home.save(&rdp).is_err(), "{name}");
        }
        assert!(home.save(&ssh("switch-1")).is_err());
        let profile = NewSession {
            name: "Files 2".into(),
            ..rdp.clone()
        };
        home.save(&profile).expect("save");
        // And a profile's file name is taken for them.
        let named = NewSession {
            name: "files-2".into(),
            ..telnet.clone()
        };
        assert!(home.save(&named).is_err());
    }

    #[test]
    fn ftp_and_vnc_sessions() {
        let home = Home::new("ftp-vnc");
        let config = home.0.join(".config");
        let vnc = NewSession {
            kind: Kind::Vnc,
            name: "Desk".into(),
            host: "192.0.2.5".into(),
            ..NewSession::default()
        };
        let saved = home.save(&vnc).expect("save");
        let text = fs::read_to_string(&saved.file).expect("read");
        let expected = "# Managed by Lotse.\ntype = \"vnc\"\nname = \"Desk\"\nhost = \"192.0.2.5\"\nport = 5900\nfavorite = false\n";
        assert_eq!(text, expected);
        let ftps = NewSession {
            kind: Kind::Ftps,
            name: "Files".into(),
            host: "files.example".into(),
            port: "2121".into(),
            user: "me@corp".into(),
            ..NewSession::default()
        };
        home.save(&ftps).expect("save");
        let ftp = NewSession {
            kind: Kind::Ftp,
            name: "Mirror".into(),
            host: "mirror".into(),
            ..NewSession::default()
        };
        home.save(&ftp).expect("save");
        let (sessions, errors) = plain::load_all(&config);
        assert!(errors.is_empty(), "{errors:?}");
        let found: Vec<(String, &str)> = sessions
            .iter()
            .map(|s| (s.label(), s.link.kind()))
            .collect();
        let expected = [
            ("192.0.2.5".to_owned(), "vnc"),
            ("me@corp@files.example:2121".to_owned(), "ftps"),
            ("mirror".to_owned(), "ftp"),
        ];
        assert_eq!(found, expected);
        let bad = |change: &dyn Fn(&mut NewSession), base: &NewSession| {
            let mut session = base.clone();
            change(&mut session);
            session.problem()
        };
        // VNC knows no user; FTP takes one with "@", but none that starts
        // or ends with a space.
        assert_eq!(bad(&|s| s.user = "me".into(), &vnc), Some(Field::User));
        assert_eq!(bad(&|s| s.port = "0".into(), &vnc), Some(Field::Port));
        assert_eq!(bad(&|s| s.host = "-x".into(), &vnc), Some(Field::Host));
        assert_eq!(
            bad(&|s| s.name = "vnc:desk".into(), &ftp),
            Some(Field::Name)
        );
        assert_eq!(bad(&|s| s.user = " me".into(), &ftps), Some(Field::User));
        assert_eq!(bad(&|s| s.port = "x".into(), &ftp), Some(Field::Port));
        assert_eq!(vnc.problem().or(ftp.problem()).or(ftps.problem()), None);
        // The names are taken for the other kinds.
        assert!(home.save(&ssh("desk")).is_err());
    }

    #[test]
    fn rdp_session() {
        let home = Home::new("rdp");
        let session = NewSession {
            kind: Kind::Rdp,
            name: "Büro \"1\"".into(),
            host: "srv.example".into(),
            user: "DOM\\me".into(),
            folder: "Office".into(),
            clipboard: ClipMode::FromServer,
            ..NewSession::default()
        };
        let saved = home.save(&session).expect("save");
        // The usual way of decoding is not written down, another one is.
        let written = fs::read_to_string(&saved.file).expect("profile");
        assert!(!written.contains("decode"), "{written}");
        assert!(!written.contains("sign-out"), "{written}");
        let cpu = NewSession {
            name: "cpu only".into(),
            decode: Decode::Cpu,
            sign_out: Some(true),
            ..session.clone()
        };
        let cpu = home.save(&cpu).expect("save");
        let written = fs::read_to_string(&cpu.file).expect("profile");
        assert!(written.contains("decode = \"cpu\"\n"), "{written}");
        assert!(written.contains("sign-out = true\n"), "{written}");
        let (profiles, _) = profile::load_all(&home.0.join(".config"));
        let read = profiles.iter().find(|p| p.name == "cpu only").expect("cpu");
        assert_eq!(read.sign_out, Some(true));
        fs::remove_file(&cpu.file).expect("remove");
        assert!(saved.file.ends_with("lotse/rdp.d/b-ro-1.toml"));
        assert_eq!(mode(&saved.file), 0o600);
        let (profiles, errors) = profile::load_all(&home.0.join(".config"));
        assert_eq!(errors, Vec::<String>::new());
        let p = &profiles[0];
        assert_eq!(p.name, session.name);
        assert_eq!((p.domain.as_str(), p.user.as_str()), ("DOM", "me"));
        assert_eq!((p.port, p.folder.as_str()), (DEFAULT_PORT, "Office"));
        assert_eq!(p.clipboard, ClipMode::FromServer);
        assert!(home.save(&session).is_err());
        // Another name that leads to the same file name.
        let other = NewSession {
            name: "b/ro 1".into(),
            ..session
        };
        let saved = home.save(&other).expect("save");
        assert!(saved.file.ends_with("b-ro-1-2.toml"));
        assert!(!home.0.join(".ssh").exists());
    }

    #[test]
    fn unusable_input_is_refused() {
        let check = |change: &dyn Fn(&mut NewSession)| {
            let mut session = ssh("ok");
            change(&mut session);
            session.problem()
        };
        assert_eq!(check(&|_| {}), None);
        for name in ["", "a b", "*", "-x", "a/b", "../x", "a\nHost *", ".x", "ä"] {
            assert_eq!(
                check(&|s| s.name = name.into()),
                Some(Field::Name),
                "{name}"
            );
        }
        for host in ["", "a b", "-oX", "h\nProxyCommand x", "$(id)", "%h", "a/b"] {
            assert_eq!(
                check(&|s| s.host = host.into()),
                Some(Field::Host),
                "{host}"
            );
        }
        for port in ["0", "65536", "x", "+22", " 22"] {
            assert_eq!(
                check(&|s| s.port = port.into()),
                Some(Field::Port),
                "{port}"
            );
        }
        for user in ["-x", "a b", "a\nPort 1", "$x", "a#b", "=", "=foo"] {
            assert_eq!(
                check(&|s| s.user = user.into()),
                Some(Field::User),
                "{user}"
            );
        }
        assert_eq!(
            check(&|s| s.folder = "a\nHost x".into()),
            Some(Field::Folder)
        );
        assert_eq!(
            check(&|s| {
                s.kind = Kind::Rdp;
                s.domain = "a\nb".into();
            }),
            Some(Field::Domain)
        );
        let home = Home::new("refused");
        assert!(home.save(&ssh("a b")).is_err());
        assert!(!home.0.join(".ssh").exists());
    }
}

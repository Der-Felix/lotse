// SPDX-License-Identifier: GPL-3.0-or-later
//! RDP connection profiles: one TOML file each in ~/.config/lotse/rdp.d/.

use std::fs;
use std::path::{Path, PathBuf};

use super::proto::{ClipMode, Decode, MAX_SHORT};
use crate::document::{self, Lines, Step};
use crate::extras::Icon;
use crate::ssh::{Target, TargetError};
use crate::ssh_config;

/// More profiles than this are not read.
const MAX_FILES: usize = 1000;
pub const DEFAULT_PORT: u16 = 3389;
/// The key of `Profile::sign_out`.
pub const SIGN_OUT: &str = "sign-out";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Profile {
    /// Name of the file without ".toml".
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub domain: String,
    pub folder: String,
    pub favorite: bool,
    /// Windows keyboard layout (such as 0x0407), 0 for the local one.
    pub layout: u32,
    pub clipboard: ClipMode,
    pub decode: Decode,
    /// "Disconnect" signs out on the server first (GitHub issue 45).
    pub sign_out: bool,
    /// The symbol of the profile in the tree.
    pub icon: Option<Icon>,
    /// An SSH gateway that the desktop is reached through.
    pub gateway: Option<crate::gateway::Gateway>,
    /// A note of the user, one line; empty for none.
    pub comment: String,
    /// The symbol number of MobaXterm, kept from an import.
    pub mobaxterm_icon: Option<u16>,
}

impl Profile {
    #[cfg(test)]
    fn parse(id: &str, text: &str) -> Result<Self, String> {
        Self::parse_at(id, text).map_err(|(_, text)| text)
    }

    /// The same, with the line of what is wrong, where there is one.
    fn parse_at(id: &str, text: &str) -> Result<Self, (Option<usize>, String)> {
        let table: toml::Table = text.parse().map_err(|e: toml::de::Error| {
            let line = e.span().map(|span| document::line_at(text, span.start));
            (line, e.message().to_owned())
        })?;
        let lines = Lines::new(text);
        Self::read(id, &table).map_err(|(key, text)| (lines.line(&[Step::Key(key)]), text))
    }

    /// The values of a parsed file; an error names the key it is about.
    fn read(id: &str, table: &toml::Table) -> Result<Self, (&'static str, String)> {
        let string = |key: &str| table.get(key).and_then(|v| v.as_str()).unwrap_or_default();
        let host = string("host");
        for key in ["host", "name", "user", "domain", "folder"] {
            let value = string(key);
            if value.len() > MAX_SHORT || value.contains(char::is_control) {
                return Err((key, format!("\"{key}\" is invalid")));
            }
        }
        if !valid_host(host) {
            return Err(("host", "\"host\" is missing or invalid".to_owned()));
        }
        let port = match table.get("port") {
            None => DEFAULT_PORT,
            Some(value) => value
                .as_integer()
                .and_then(|p| u16::try_from(p).ok())
                .filter(|p| *p != 0)
                .ok_or(("port", "\"port\" is invalid".to_owned()))?,
        };
        // Never a silent fallback to more than was meant.
        let clipboard = match table.get("clipboard") {
            None => ClipMode::default(),
            Some(value) => value.as_str().and_then(ClipMode::from_name).ok_or((
                "clipboard",
                "\"clipboard\" must be \"off\", \"from-server\" or \"both\"".to_owned(),
            ))?,
        };
        let decode = match table.get("decode") {
            None => Decode::default(),
            Some(value) => value.as_str().and_then(Decode::from_name).ok_or((
                "decode",
                "\"decode\" must be \"auto\", \"gpu\" or \"cpu\"".to_owned(),
            ))?,
        };
        // The usual Windows notation is accepted in "user" as well.
        let (domain, user) = match string("user").split_once('\\') {
            Some((domain, user)) if string("domain").is_empty() => (domain, user),
            _ => (string("domain"), string("user")),
        };
        let name = match string("name") {
            "" => id,
            name => name,
        };
        Ok(Self {
            id: id.to_owned(),
            name: name.to_owned(),
            host: host.to_owned(),
            port,
            user: user.to_owned(),
            domain: domain.to_owned(),
            folder: string("folder").to_owned(),
            favorite: table
                .get("favorite")
                .and_then(|v| v.as_bool())
                .unwrap_or_default(),
            layout: table
                .get("keyboard-layout")
                .and_then(|v| v.as_integer())
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or_default(),
            clipboard,
            decode,
            sign_out: table
                .get(SIGN_OUT)
                .and_then(|v| v.as_bool())
                .unwrap_or_default(),
            icon: table
                .get(crate::extras::ICON)
                .and_then(|v| v.as_str())
                .and_then(Icon::from_name),
            gateway: crate::gateway::Gateway::from_table(table)?,
            comment: crate::extras::Extras::from_table(table).comment,
            mobaxterm_icon: crate::extras::Extras::from_table(table).mobaxterm_icon,
        })
    }

    /// Parses `rdp://[[domain\\]user@]host[:port]`. `None` if it is no rdp URL.
    pub fn from_url(input: &str) -> Option<Result<Self, TargetError>> {
        let input = input.trim();
        let scheme = "rdp://";
        if !input.get(..scheme.len())?.eq_ignore_ascii_case(scheme) {
            return None;
        }
        let rest = input[scheme.len()..].trim_end_matches('/');
        // Only the RDP user may have a domain in front.
        let (domain, rest) = match rest.split_once('\\') {
            Some((domain, rest)) if rest.contains('@') => (domain, rest),
            _ => ("", rest),
        };
        Some(Target::parse_plain(rest).and_then(|target| {
            let user = target.user.as_deref().unwrap_or_default();
            let usable = |s: &str| s.len() <= MAX_SHORT && !s.contains(char::is_control);
            if !valid_host(&target.host) || ![&target.host, user, domain].into_iter().all(usable) {
                return Err(TargetError::Invalid);
            }
            Ok(Self {
                name: target.host.clone(),
                host: target.host,
                port: target.port.unwrap_or(DEFAULT_PORT),
                user: target.user.unwrap_or_default(),
                domain: domain.to_owned(),
                ..Self::default()
            })
        }))
    }

    /// The SSH login on the computer of the desktop, for its files (GitHub
    /// issue 48): its host and user on port 22, through its gateway. A
    /// domain is written as Windows' OpenSSH takes it, `DOMAIN\user`.
    pub fn ssh_target(&self) -> Target {
        let user = match (self.user.is_empty(), self.domain.is_empty()) {
            (true, _) => None,
            (false, true) => Some(self.user.clone()),
            (false, false) => Some(format!("{}\\{}", self.domain, self.user)),
        };
        Target {
            user,
            host: self.host.clone(),
            port: Some(22),
            jump: self
                .gateway
                .as_ref()
                .map(|gateway| crate::chain::join(gateway.stations())),
        }
    }

    /// Identifies a stored profile among all hosts.
    pub fn key(&self) -> String {
        format!("rdp:{}", self.id)
    }

    /// `user@host:port` for display and as the title of a tab without a name.
    pub fn label(&self) -> String {
        let mut text = String::new();
        if !self.user.is_empty() {
            text += &format!("{}@", self.user);
        }
        if self.host.contains(':') {
            text += &format!("[{}]", self.host);
        } else {
            text += &self.host;
        }
        if self.port != DEFAULT_PORT {
            text += &format!(":{}", self.port);
        }
        text
    }
}

pub fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('-')
        && host
            .chars()
            .all(|c| c.is_alphanumeric() || ".-_:%".contains(c))
}

pub fn dir(config_dir: &Path) -> PathBuf {
    config_dir.join("lotse/rdp.d")
}

/// Names of profiles and hosts are compared without regard to case.
pub fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Whether two host names mean the same host, as far as that can be told
/// without asking a name server.
fn same_host(a: &str, b: &str) -> bool {
    let plain = |host: &str| host.strip_suffix('.').unwrap_or(host).to_lowercase();
    let (a, b) = (plain(a), plain(b));
    let address = |host: &str| {
        let host = host.split('%').next().unwrap_or_default();
        let address: std::net::IpAddr = host.parse().ok()?;
        Some(address.to_canonical())
    };
    a == b || address(&a).is_some_and(|address_a| address(&b) == Some(address_a))
}

/// The profile with this file name, or else this name. What is spelt exactly
/// like that comes first, then what differs only in case.
pub fn find<'a, I>(profiles: I, name: &str) -> Option<&'a Profile>
where
    I: Iterator<Item = &'a Profile> + Clone,
{
    let first = |hit: &dyn Fn(&Profile) -> bool| profiles.clone().find(|p| hit(p));
    first(&|p| p.id == name)
        .or_else(|| first(&|p| p.name == name))
        .or_else(|| first(&|p| same_name(&p.id, name)))
        .or_else(|| first(&|p| same_name(&p.name, name)))
}

/// What rdp.d contains.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Loaded {
    /// In order of their file names.
    pub profiles: Vec<Profile>,
    pub errors: Vec<String>,
    broken: Vec<Broken>,
    /// The directory exists but could not be read.
    unreadable: bool,
}

/// A file that gave no profile.
#[derive(Debug, PartialEq, Eq)]
struct Broken {
    id: String,
    /// Its contents, as far as they could be read.
    text: String,
}

impl Broken {
    /// Whether `name` may mean this file or its host. The text can be invalid
    /// TOML, so the name is also searched for as a quoted word.
    fn is_called(&self, name: &str) -> bool {
        let table = self.text.parse::<toml::Table>().unwrap_or_default();
        let host = table.get("host").and_then(|h| h.as_str());
        let name = name.to_lowercase();
        let text = self.text.to_lowercase();
        same_name(&self.id, &name)
            || host.is_some_and(|host| same_host(host, &name))
            || ['"', '\'']
                .iter()
                .any(|q| text.contains(&format!("{q}{name}{q}")))
    }
}

impl Loaded {
    /// What a typed address means. The plain form names a profile, if there is one,
    /// which keeps its own setting unless the name is also its host. Anything else is a connection of its own, with the strictest clipboard
    /// setting of all profiles for the same host and port.
    ///
    /// `None` if a profile that could not be read may be meant: connecting with the
    /// defaults instead would drop its restrictions.
    pub fn resolve(&self, typed: &Profile) -> Option<Profile> {
        if self.unreadable {
            return None;
        }
        let plain = typed.user.is_empty() && typed.domain.is_empty() && typed.port == DEFAULT_PORT;
        if let Some(found) = find(self.profiles.iter(), &typed.name).filter(|_| plain) {
            // A file name would have won over this one.
            let hidden = |b: &Broken| same_name(&b.id, &typed.name);
            let hidden = found.id != typed.name && self.broken.iter().any(hidden);
            if hidden {
                return None;
            }
            // What was typed may be the host of this profile as well, and then it
            // is an address.
            if !same_host(&found.host, &typed.host) {
                return Some(found.clone());
            }
        }
        let called = |b: &Broken| b.is_called(&typed.name) || b.is_called(&typed.host);
        if self.broken.iter().any(called) {
            return None;
        }
        let named = find(self.profiles.iter(), &typed.name).filter(|_| plain);
        Some(self.restricted(named.unwrap_or(typed)))
    }

    /// With the strictest clipboard setting for the same host and port.
    fn restricted(&self, profile: &Profile) -> Profile {
        let same_place = |p: &&Profile| p.port == profile.port && same_host(&p.host, &profile.host);
        let modes = self.profiles.iter().filter(same_place).map(|p| p.clipboard);
        let clipboard = modes.chain([profile.clipboard]).min().unwrap_or_default();
        Profile {
            clipboard,
            ..profile.clone()
        }
    }
}

/// The profiles and the files that could not be read. Blocking.
pub fn load_all(config_dir: &Path) -> (Vec<Profile>, Vec<String>) {
    let loaded = load(config_dir);
    (loaded.profiles, loaded.errors)
}

/// Everything in rdp.d. A missing directory is an empty one. Blocking.
pub fn load(config_dir: &Path) -> Loaded {
    let mut loaded = Loaded::default();
    let dir = dir(config_dir);
    let entries = fs::read_dir(&dir).and_then(Iterator::collect::<Result<Vec<_>, _>>);
    let entries = match entries {
        Ok(entries) => entries,
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                loaded.unreadable = true;
                loaded.errors.push(format!("{}: {err}", dir.display()));
            }
            return loaded;
        }
    };
    let mut files: Vec<PathBuf> = entries.iter().map(fs::DirEntry::path).collect();
    files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
    files.sort();
    for (number, path) in files.iter().enumerate() {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let mut fail_at = |text: String, line: Option<usize>, err: String| {
            let problem = document::Problem::new(path, line, err);
            loaded.errors.push(problem.to_string());
            let id = stem.clone().into_owned();
            loaded.broken.push(Broken { id, text });
        };
        let mut fail = |text: String, err: String| fail_at(text, None, err);
        if number >= MAX_FILES {
            fail(String::new(), format!("only {MAX_FILES} profiles are read"));
            continue;
        }
        if path.file_stem().is_none_or(|s| s.to_str().is_none()) || stem.contains(char::is_control)
        {
            fail(String::new(), "the file name is not usable".to_owned());
            continue;
        }
        match ssh_config::read_regular(path) {
            Ok(text) => match Profile::parse_at(&stem, &text) {
                Ok(profile) => loaded.profiles.push(profile),
                Err((line, err)) => {
                    fail_at(text, line, err);
                }
            },
            Err(err) => fail(String::new(), err),
        }
    }
    loaded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_of_a_desktop_go_over_ssh_on_port_22() {
        let profile = Profile::from_url("rdp://me@desk.example:3390")
            .expect("rdp")
            .expect("valid");
        let target = profile.ssh_target();
        assert_eq!(
            target,
            Target {
                user: Some("me".into()),
                host: "desk.example".into(),
                port: Some(22),
                jump: None,
            }
        );
        let mut profile = profile;
        profile.domain = "LAB".into();
        profile.gateway =
            crate::gateway::Gateway::new(vec!["bastion".into(), "inner".into()]).expect("stations");
        let target = profile.ssh_target();
        assert_eq!(target.user.as_deref(), Some("LAB\\me"));
        assert_eq!(target.jump.as_deref(), Some("bastion,inner"));
        profile.user.clear();
        assert_eq!(profile.ssh_target().user, None);
    }

    #[test]
    fn urls() {
        let parse =
            |text: &str| Profile::from_url(text).map(|r| r.map(|p| (p.domain.clone(), p.label())));
        let ok = |domain: &str, label: &str| Some(Ok((domain.to_owned(), label.to_owned())));
        assert_eq!(parse("rdp://me@srv:3390"), ok("", "me@srv:3390"));
        assert_eq!(parse(" RDP://srv/ "), ok("", "srv"));
        assert_eq!(parse("rdp://[::1]:3389"), ok("", "[::1]"));
        assert_eq!(parse("rdp://DOM\\me@srv"), ok("DOM", "me@srv"));
        assert_eq!(
            parse("rdp://me@corp.example@srv"),
            ok("", "me@corp.example@srv")
        );
        assert_eq!(parse("me@srv"), None);
        assert_eq!(parse("rdp:/"), None);
        for bad in [
            "rdp://",
            "rdp://h:0",
            "rdp://u@",
            "rdp://a b",
            "rdp://-x",
            "rdp://h\\",
        ] {
            assert_eq!(parse(bad), Some(Err(TargetError::Invalid)), "{bad}");
        }
    }

    #[test]
    fn profiles_are_read_and_bad_files_reported() {
        let config = crate::testdir::TestDir::new("prof");
        assert_eq!(load_all(&config), (vec![], vec![]));
        fs::create_dir_all(dir(&config)).expect("dir");
        let write = |name: &str, text: &str| fs::write(dir(&config).join(name), text).expect("w");
        write(
            "b.toml",
            "host = 'srv'\nport = 3390\nuser = 'me'\nname = 'B'\nfavorite = true\nfolder = 'Work'\nkeyboard-layout = 0x407\n",
        );
        write("a.toml", "host = '2001:db8::1'\n");
        write("bad.toml", "host = '-x'\n");
        write("port.toml", "host = 'x'\nport = 70000\n");
        write("note.txt", "ignored");
        let (profiles, errors) = load_all(&config);
        let names: Vec<_> = profiles.iter().map(|p| p.label()).collect();
        assert_eq!(names, ["[2001:db8::1]", "me@srv:3390"]);
        assert_eq!(profiles[1].layout, 0x407);
        assert!(profiles[1].favorite && profiles[1].folder == "Work");
        assert_eq!(profiles[0].name, "a");
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn problems_name_file_and_line() {
        let config = crate::testdir::TestDir::new("prof-line");
        fs::create_dir_all(dir(&config)).expect("dir");
        let write = |name: &str, text: &str| fs::write(dir(&config).join(name), text).expect("w");
        write("a.toml", "# note\nhost = 'h'\n\nclipboard = 'of'\n");
        write("b.toml", "host = 'h'\nport = = 1\n");
        write("c.toml", "name = 'x'\n");
        let loaded = load(&config);
        let at = |name: &str| dir(&config).join(name).display().to_string();
        assert_eq!(loaded.errors.len(), 3);
        assert!(
            loaded.errors[0].starts_with(&format!("{}:4: ", at("a.toml"))),
            "{:?}",
            loaded.errors
        );
        assert!(
            loaded.errors[1].starts_with(&format!("{}:2: ", at("b.toml"))),
            "{:?}",
            loaded.errors
        );
        // A key that is missing has no line.
        assert!(
            loaded.errors[2].starts_with(&format!("{}: ", at("c.toml"))),
            "{:?}",
            loaded.errors
        );
    }

    #[test]
    fn ways_of_decoding() {
        let decode = |line: &str| {
            let text = format!("host = 'h'\n{line}\n");
            Profile::parse("x", &text).map(|p| p.decode)
        };
        assert_eq!(decode(""), Ok(Decode::Auto));
        assert_eq!(decode("decode = 'auto'"), Ok(Decode::Auto));
        assert_eq!(decode("decode = 'gpu'"), Ok(Decode::Gpu));
        assert_eq!(decode("decode = 'cpu'"), Ok(Decode::Cpu));
        for bad in ["'GPU'", "''", "1", "true", "'hardware'"] {
            assert!(decode(&format!("decode = {bad}")).is_err(), "{bad}");
        }
    }

    #[test]
    fn clipboard_modes() {
        let mode = |line: &str| {
            let text = format!("host = 'srv'\n{line}\n");
            Profile::parse("x", &text).map(|p| p.clipboard)
        };
        assert_eq!(mode(""), Ok(ClipMode::Both));
        assert_eq!(mode("clipboard = 'off'"), Ok(ClipMode::Off));
        assert_eq!(mode("clipboard = 'from-server'"), Ok(ClipMode::FromServer));
        assert_eq!(mode("clipboard = 'both'"), Ok(ClipMode::Both));
        for bad in ["'OFF'", "''", "'none'", "false", "0", "['off']"] {
            assert!(mode(&format!("clipboard = {bad}")).is_err(), "{bad}");
        }
    }

    #[test]
    fn names_of_broken_profiles() {
        let config = crate::testdir::TestDir::new("st-broken");
        fs::create_dir_all(dir(&config)).expect("dir");
        let write = |file: &str, text: &str| fs::write(dir(&config).join(file), text).expect(file);
        write(
            "office.toml",
            "host = 'h'\nname = \"Office PC\"\nclipboard = 'of'\n",
        );
        // Not even TOML.
        write("b.toml", "host = 'h'\nname = 'Plant'\nclipboard = off\n");
        write("ok.toml", "host = 'h'\nname = 'Fine'\nclipboard = 'off'\n");
        write("c.toml", "host = 'ok'\nport = 0\n");
        let loaded = load(&config);
        assert_eq!(loaded.profiles.len(), 1);
        let refused = |loaded: &Loaded, name: &str| {
            let typed = Profile {
                name: name.into(),
                host: name.into(),
                port: DEFAULT_PORT,
                ..Profile::default()
            };
            loaded.resolve(&typed).is_none()
        };
        for name in [
            "office",
            "Office PC",
            "OFFICE",
            "b",
            "Plant",
            "plant",
            "c",
            "H",
            "h.",
        ] {
            assert!(refused(&loaded, name), "{name}");
        }
        // Taken by a working profile, but the file name comes first.
        write("d.toml", "host = 'h'\nname = 'c'\n");
        assert!(refused(&load(&config), "c"));
        assert!(refused(&load(&config), "C"));
        // A working profile is used even if a broken file mentions its name.
        for name in ["ok", "Fine", "other", "Plan", "offic"] {
            assert!(!refused(&loaded, name), "{name}");
        }
        // Not a directory: nothing is known, so nothing is opened.
        let _ = fs::remove_dir_all(dir(&config));
        fs::write(dir(&config), "").expect("file");
        assert!(refused(&load(&config), "other"));
        let _ = fs::remove_file(dir(&config));
        assert!(!refused(&load(&config), "other"));
    }

    fn stored(id: &str, name: &str, host: &str, port: u16, clipboard: ClipMode) -> Profile {
        Profile {
            id: id.into(),
            name: name.into(),
            host: host.into(),
            port,
            clipboard,
            ..Profile::default()
        }
    }

    #[test]
    fn typed_addresses_take_the_strictest_setting() {
        let p = DEFAULT_PORT;
        let loaded = Loaded {
            profiles: vec![
                stored("a", "Open", "srv.example", p, ClipMode::Both),
                stored("b", "Mid", "SRV.example", p, ClipMode::FromServer),
                stored("c", "Shut", "srv.example", 3390, ClipMode::Off),
                stored("v6", "V6", "2001:db8::1", p, ClipMode::Off),
                stored("v4", "V4", "192.0.2.9", p, ClipMode::Off),
                stored("ll", "LL", "fe80::1%eth0", p, ClipMode::Off),
                stored("d", "twin.example", "twin.example", p, ClipMode::Both),
                stored("e", "Other twin", "TWIN.example", p, ClipMode::Off),
            ],
            ..Loaded::default()
        };
        let mode = |url: &str| {
            let typed = Profile::from_url(url).expect("rdp").expect("valid");
            loaded.resolve(&typed).expect("resolved").clipboard
        };
        // By host and port, whatever the profile or the case.
        assert_eq!(mode("rdp://srv.example"), ClipMode::FromServer);
        assert_eq!(mode("rdp://me@Srv.Example"), ClipMode::FromServer);
        assert_eq!(mode("rdp://DOM\\me@srv.example."), ClipMode::FromServer);
        assert_eq!(mode("rdp://me@srv.example:3390"), ClipMode::Off);
        assert_eq!(mode("rdp://srv.example:3390"), ClipMode::Off);
        assert_eq!(mode("rdp://me@[2001:DB8:0::1]"), ClipMode::Off);
        // Another port or host has nothing to do with it.
        assert_eq!(mode("rdp://me@srv.example:3391"), ClipMode::Both);
        assert_eq!(mode("rdp://other.example"), ClipMode::Both);
        // A named profile has its own setting.
        assert_eq!(mode("rdp://open"), ClipMode::Both);
        assert_eq!(mode("rdp://SHUT"), ClipMode::Off);
        // Other spellings of the same address.
        assert_eq!(mode("rdp://me@[::ffff:192.0.2.9]"), ClipMode::Off);
        assert_eq!(mode("rdp://me@[FE80:0::1]"), ClipMode::Off);
        // A name that is also the host is an address.
        assert_eq!(mode("rdp://twin.example"), ClipMode::Off);
        assert_eq!(mode("rdp://D"), ClipMode::Both);
        // The name with a user is a host.
        assert_eq!(mode("rdp://me@Shut"), ClipMode::Both);
    }

    #[test]
    fn names_without_regard_to_case() {
        let list = [
            stored("office", "Desk", "h", 1, ClipMode::Both),
            stored("x", "Office", "h", 1, ClipMode::Both),
            stored("b\u{fc}ro", "Y", "h", 1, ClipMode::Both),
        ];
        let id = |name: &str| find(list.iter(), name).map(|p| p.id.as_str());
        assert_eq!(id("office"), Some("office"));
        // Spelt exactly like that comes first, then the file name.
        assert_eq!(id("Office"), Some("x"));
        assert_eq!(id("OFFICE"), Some("office"));
        assert_eq!(id("DESK"), Some("office"));
        assert_eq!(id("B\u{dc}RO"), Some("b\u{fc}ro"));
        assert_eq!(id("none"), None);
        assert!(same_host("SRV.", "srv") && !same_host("srv", "srv.x"));
    }

    /// A broken profile may restrict the same host, also where a working profile is
    /// named after it.
    #[test]
    fn broken_profile_with_the_host_of_a_named_one() {
        let broken = || Broken {
            id: "b".into(),
            text: "host = 'srv.example'\nclipboard = 'of'\n".into(),
        };
        let named = stored(
            "a",
            "srv.example",
            "srv.example",
            DEFAULT_PORT,
            ClipMode::Both,
        );
        let resolve = |broken: Vec<Broken>, url: &str| {
            let loaded = Loaded {
                profiles: vec![named.clone()],
                broken,
                ..Loaded::default()
            };
            loaded.resolve(&Profile::from_url(url).expect("rdp").expect("valid"))
        };
        for url in [
            "rdp://srv.example",
            "rdp://SRV.example",
            "rdp://me@srv.example",
        ] {
            assert_eq!(resolve(vec![broken()], url), None, "{url}");
            assert!(resolve(vec![], url).is_some(), "{url}");
        }
        // Without it, the profile itself is opened; a mere name stays usable.
        let id = |broken, url| resolve(broken, url).map(|p| p.id);
        assert_eq!(id(vec![], "rdp://srv.example"), Some("a".into()));
        assert_eq!(id(vec![broken()], "rdp://a"), Some("a".into()));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Sessions that are neither an SSH host nor an RDP profile: telnet, a serial
//! line, and files over SFTP without a terminal. One file each in
//! ~/.config/lotse/sessions.d/.

use std::fs;
use std::path::{Path, PathBuf};

use crate::document::{self, Lines, Step};
use crate::extras::Extras;
use crate::i18n::gettext;
use crate::rdp::profile::{same_name, valid_host};
use crate::ssh::{Target, TargetError};
use crate::ssh_config;

pub const TELNET_PORT: u16 = 23;
/// For FTP and for FTPS with AUTH TLS alike.
pub const FTP_PORT: u16 = 21;
pub const VNC_PORT: u16 = 5900;
/// What most devices are set to when they are new.
pub const DEFAULT_BAUD: u32 = 9600;
/// The speeds that a serial line of this system can be set to.
pub const BAUD_RATES: [u32; 20] = [
    300, 600, 1200, 2400, 4800, 9600, 19_200, 38_400, 57_600, 115_200, 230_400, 460_800, 500_000,
    576_000, 921_600, 1_000_000, 1_152_000, 1_500_000, 2_000_000, 4_000_000,
];
/// Longest value of a field.
const MAX_FIELD: usize = 255;
const MAX_FILES: usize = ssh_config::MAX_FILES;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Parity {
    #[default]
    None,
    Even,
    Odd,
}

impl Parity {
    pub const ALL: [Self; 3] = [Self::None, Self::Even, Self::Odd];

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Even => "even",
            Self::Odd => "odd",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Flow {
    #[default]
    None,
    /// RTS/CTS.
    Hardware,
    /// XON/XOFF.
    Software,
}

impl Flow {
    pub const ALL: [Self; 3] = [Self::None, Self::Hardware, Self::Software];

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Hardware => "hardware",
            Self::Software => "software",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }
}

/// A serial line and how it is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Serial {
    /// The device file, such as /dev/ttyUSB0, or a port of Windows, such as
    /// COM3.
    pub device: String,
    pub baud: u32,
    pub data_bits: u8,
    pub parity: Parity,
    pub stop_bits: u8,
    pub flow: Flow,
}

impl Default for Serial {
    fn default() -> Self {
        Self {
            device: String::new(),
            baud: DEFAULT_BAUD,
            data_bits: 8,
            parity: Parity::None,
            stop_bits: 1,
            flow: Flow::None,
        }
    }
}

impl Serial {
    /// A device is a path from the root without anything that could mean
    /// something else to a program that gets it as an argument, or a port of
    /// Windows from COM1 to COM256. Both are taken on every system: sessions
    /// are the same files everywhere, and the wrong kind fails to open.
    pub fn valid_device(device: &str) -> bool {
        let path = device.starts_with('/')
            && device.len() > 1
            && device.len() <= MAX_FIELD
            && !device.contains(char::is_control);
        path || Self::port_number(device).is_some()
    }

    /// The number of a port of Windows, such as 3 for COM3 or com3.
    pub fn port_number(device: &str) -> Option<u16> {
        let prefix = device.get(..3)?;
        let digits = device.get(3..)?;
        if !prefix.eq_ignore_ascii_case("com")
            || digits.is_empty()
            || digits.len() > 3
            || digits.starts_with('0')
            || !digits.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let number: u16 = digits.parse().ok()?;
        (1..=256).contains(&number).then_some(number)
    }

    pub fn is_valid(&self) -> bool {
        Self::valid_device(&self.device)
            && BAUD_RATES.contains(&self.baud)
            && (5..=8).contains(&self.data_bits)
            && (1..=2).contains(&self.stop_bits)
    }

    /// Such as "9600 8N1".
    pub fn describe(&self) -> String {
        let parity = match self.parity {
            Parity::None => 'N',
            Parity::Even => 'E',
            Parity::Odd => 'O',
        };
        format!("{} {}{parity}{}", self.baud, self.data_bits, self.stop_bits)
    }
}

/// Where a session goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Telnet {
        host: String,
        port: u16,
    },
    Serial(Serial),
    /// Files of an SSH host, in a tab without a terminal.
    Sftp(Target),
    /// Files over FTP, encrypted with TLS or not.
    Ftp(Ftp),
    /// A desktop over VNC. Its password is in the password store.
    Vnc {
        host: String,
        port: u16,
        /// An SSH gateway that the desktop is reached through.
        gateway: Option<crate::gateway::Gateway>,
    },
}

/// An FTP server. Its password is in the password store, never here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ftp {
    pub host: String,
    pub port: u16,
    /// Empty for "anonymous".
    pub user: String,
    /// FTPS: TLS with AUTH TLS on the usual port, for commands and data.
    pub secure: bool,
}

impl Ftp {
    /// What the server is told as the user.
    pub fn login_name(&self) -> &str {
        if self.user.is_empty() {
            "anonymous"
        } else {
            &self.user
        }
    }

    /// A user that the protocol can carry: one line, not too long.
    pub fn valid_user(user: &str) -> bool {
        user.len() <= MAX_FIELD && !user.contains(char::is_control) && user.trim() == user
    }
}

impl Link {
    /// The word for the kind in files and addresses.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Telnet { .. } => "telnet",
            Self::Serial(_) => "serial",
            Self::Sftp(_) => "sftp",
            Self::Ftp(ftp) if ftp.secure => "ftps",
            Self::Ftp(_) => "ftp",
            Self::Vnc { .. } => "vnc",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plain {
    /// Name of the file without ".toml"; empty for a typed address.
    pub id: String,
    pub name: String,
    pub link: Link,
    pub folder: String,
    pub favorite: bool,
    pub extras: Extras,
}

fn bracketed(host: &str) -> String {
    if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_owned()
    }
}

impl Plain {
    fn typed(link: Link) -> Self {
        let mut this = Self {
            id: String::new(),
            name: String::new(),
            link,
            folder: String::new(),
            favorite: false,
            extras: Extras::default(),
        };
        this.name = this.label();
        this
    }

    /// Parses `telnet://host[:port]`, `vnc://host[:port]`,
    /// `sftp://[user@]host[:port]`,
    /// `ftp://` and `ftps://` like SFTP, and
    /// `serial:/dev/name[:speed]`. `None` if it is none of them.
    pub fn from_url(input: &str) -> Option<Result<Self, TargetError>> {
        let input = input.trim();
        let lower = input.to_ascii_lowercase();
        let rest = |scheme: &str| {
            lower
                .starts_with(scheme)
                .then(|| input[scheme.len()..].trim_end_matches('/'))
        };
        if let Some(rest) = rest("telnet://") {
            let target = Target::parse_plain(rest).ok().filter(|t| t.user.is_none());
            return Some(target.ok_or(TargetError::Invalid).map(|target| {
                Self::typed(Link::Telnet {
                    host: target.host,
                    port: target.port.unwrap_or(TELNET_PORT),
                })
            }));
        }
        if let Some(rest) = rest("vnc://") {
            let target = Target::parse_plain(rest).ok().filter(|t| t.user.is_none());
            return Some(target.ok_or(TargetError::Invalid).map(|target| {
                Self::typed(Link::Vnc {
                    host: target.host,
                    port: target.port.unwrap_or(VNC_PORT),
                    gateway: None,
                })
            }));
        }
        for (scheme, secure) in [("ftp://", false), ("ftps://", true)] {
            if let Some(rest) = rest(scheme) {
                let target = Target::parse_plain(rest).ok();
                let ftp = target.map(|target| Ftp {
                    host: target.host,
                    port: target.port.unwrap_or(FTP_PORT),
                    user: target.user.unwrap_or_default(),
                    secure,
                });
                let ftp = ftp.filter(|ftp| Ftp::valid_user(&ftp.user));
                return Some(
                    ftp.ok_or(TargetError::Invalid)
                        .map(|ftp| Self::typed(Link::Ftp(ftp))),
                );
            }
        }
        if let Some(rest) = rest("sftp://") {
            return Some(Target::parse_plain(rest).map(|target| Self::typed(Link::Sftp(target))));
        }
        if lower.starts_with("serial:") {
            let rest = &input["serial:".len()..];
            // The speed is what follows the last colon, if it is a number.
            let (device, baud) = match rest.rsplit_once(':') {
                Some((device, baud))
                    if !baud.is_empty() && baud.bytes().all(|b| b.is_ascii_digit()) =>
                {
                    (device, baud.parse().ok())
                }
                _ => (rest, Some(DEFAULT_BAUD)),
            };
            let serial = baud.map(|baud| Serial {
                device: device.to_owned(),
                baud,
                ..Serial::default()
            });
            let serial = serial.filter(Serial::is_valid).ok_or(TargetError::Invalid);
            return Some(serial.map(|serial| Self::typed(Link::Serial(serial))));
        }
        None
    }

    /// Identifies a stored session among all hosts.
    pub fn key(&self) -> String {
        format!("{}:{}", self.link.kind(), self.id)
    }

    /// The address, for display and as the title of a tab without a name.
    pub fn label(&self) -> String {
        match &self.link {
            Link::Telnet { host, port } if *port == TELNET_PORT => bracketed(host),
            Link::Telnet { host, port } => format!("{}:{port}", bracketed(host)),
            Link::Vnc { host, port, .. } if *port == VNC_PORT => bracketed(host),
            Link::Vnc { host, port, .. } => format!("{}:{port}", bracketed(host)),
            Link::Serial(serial) => format!("{} ({})", serial.device, serial.describe()),
            Link::Sftp(target) => target.label(),
            Link::Ftp(ftp) => {
                let mut text = String::new();
                if !ftp.user.is_empty() {
                    text += &format!("{}@", ftp.user);
                }
                text += &bracketed(&ftp.host);
                if ftp.port != FTP_PORT {
                    text += &format!(":{}", ftp.port);
                }
                text
            }
        }
    }

    /// The arguments with which Lotse itself is the program in the terminal
    /// of a telnet or serial session. None for a session without a terminal.
    pub fn helper_arguments(&self) -> Option<Vec<String>> {
        match &self.link {
            Link::Telnet { host, port } => {
                Some(vec!["--telnet".to_owned(), host.clone(), port.to_string()])
            }
            Link::Serial(serial) => Some(vec![
                "--serial".to_owned(),
                serial.device.clone(),
                serial.baud.to_string(),
                serial.data_bits.to_string(),
                serial.parity.name().to_owned(),
                serial.stop_bits.to_string(),
                serial.flow.name().to_owned(),
            ]),
            Link::Sftp(_) | Link::Ftp(_) | Link::Vnc { .. } => None,
        }
    }

    /// Reads a serial line from the arguments that `helper_arguments` made.
    pub fn serial_from_arguments(arguments: &[String]) -> Option<Serial> {
        let [device, baud, data_bits, parity, stop_bits, flow] = arguments else {
            return None;
        };
        let serial = Serial {
            device: device.clone(),
            baud: baud.parse().ok()?,
            data_bits: data_bits.parse().ok()?,
            parity: Parity::from_name(parity)?,
            stop_bits: stop_bits.parse().ok()?,
            flow: Flow::from_name(flow)?,
        };
        serial.is_valid().then_some(serial)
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
        let invalid = |key: &'static str| (key, format!("\"{key}\" is missing or invalid"));
        for key in ["name", "host", "user", "device", "folder"] {
            let value = string(key);
            if value.len() > MAX_FIELD || value.contains(char::is_control) {
                return Err(invalid(key));
            }
        }
        // A number in a range, or the default where the key is not there.
        let number =
            |key: &'static str, default: i64, range: std::ops::RangeInclusive<i64>| match table
                .get(key)
            {
                None => Ok(default),
                Some(value) => value
                    .as_integer()
                    .filter(|n| range.contains(n))
                    .ok_or_else(|| invalid(key)),
            };
        let host = || {
            Some(string("host"))
                .filter(|h| valid_host(h))
                .ok_or(invalid("host"))
        };
        let link = match string("type") {
            "telnet" => {
                let port = number("port", i64::from(TELNET_PORT), 1..=65_535)?;
                Link::Telnet {
                    host: host()?.to_owned(),
                    port: u16::try_from(port).map_err(|_| invalid("port"))?,
                }
            }
            "serial" => {
                let baud = number("baud", i64::from(DEFAULT_BAUD), 1..=4_000_000)?;
                let parity = match table.get("parity") {
                    None => Parity::None,
                    Some(value) => value.as_str().and_then(Parity::from_name).ok_or((
                        "parity",
                        "\"parity\" must be \"none\", \"even\" or \"odd\"".to_owned(),
                    ))?,
                };
                let flow = match table.get("flow") {
                    None => Flow::None,
                    Some(value) => value.as_str().and_then(Flow::from_name).ok_or((
                        "flow",
                        "\"flow\" must be \"none\", \"hardware\" or \"software\"".to_owned(),
                    ))?,
                };
                let serial = Serial {
                    device: string("device").to_owned(),
                    baud: u32::try_from(baud).map_err(|_| invalid("baud"))?,
                    data_bits: u8::try_from(number("data-bits", 8, 5..=8)?).unwrap_or(8),
                    parity,
                    stop_bits: u8::try_from(number("stop-bits", 1, 1..=2)?).unwrap_or(1),
                    flow,
                };
                if !Serial::valid_device(&serial.device) {
                    return Err(invalid("device"));
                }
                if !BAUD_RATES.contains(&serial.baud) {
                    return Err(invalid("baud"));
                }
                Link::Serial(serial)
            }
            "sftp" => {
                let port = match table.get("port") {
                    None => None,
                    Some(_) => Some(number("port", 22, 1..=65_535)?),
                };
                let user = string("user");
                let word = |s: &str| {
                    !s.starts_with('-')
                        && !s.contains(|c: char| {
                            c.is_whitespace() || "'\"`$\\;&<>|(){}!*?#,/%=@".contains(c)
                        })
                };
                if !word(user) {
                    return Err(invalid("user"));
                }
                let host = host()?;
                if host.contains('%') {
                    return Err(invalid("host"));
                }
                Link::Sftp(Target {
                    user: Some(user.to_owned()).filter(|u| !u.is_empty()),
                    host: host.to_owned(),
                    port: port.and_then(|p| u16::try_from(p).ok()),
                    jump: None,
                })
            }
            "vnc" => {
                let port = number("port", i64::from(VNC_PORT), 1..=65_535)?;
                Link::Vnc {
                    host: host()?.to_owned(),
                    port: u16::try_from(port).map_err(|_| invalid("port"))?,
                    gateway: crate::gateway::Gateway::from_table(table)
                        .map_err(|(key, _)| invalid(key))?,
                }
            }
            kind @ ("ftp" | "ftps") => {
                let port = number("port", i64::from(FTP_PORT), 1..=65_535)?;
                let user = string("user");
                if !Ftp::valid_user(user) {
                    return Err(invalid("user"));
                }
                Link::Ftp(Ftp {
                    host: host()?.to_owned(),
                    port: u16::try_from(port).map_err(|_| invalid("port"))?,
                    user: user.to_owned(),
                    secure: kind == "ftps",
                })
            }
            _ => {
                let text = "\"type\" must be \"telnet\", \"serial\", \"sftp\", \"ftp\", \"ftps\" or \"vnc\"";
                return Err(("type", text.to_owned()));
            }
        };
        let name = match string("name") {
            "" => id,
            name => name,
        };
        // sessions.toml would read such a name as the kind and file of another.
        if crate::store::names_a_kind(name) {
            return Err(invalid("name"));
        }
        Ok(Self {
            id: id.to_owned(),
            name: name.to_owned(),
            link,
            folder: string("folder").to_owned(),
            favorite: table
                .get("favorite")
                .and_then(|v| v.as_bool())
                .unwrap_or_default(),
            extras: Extras::from_table(table),
        })
    }

    /// The file of a new session.
    pub fn to_text(&self) -> String {
        let quote = crate::rdp::known::quote;
        let mut text = String::from("# Managed by Lotse.\n");
        text += &format!("type = {}\n", quote(self.link.kind()));
        text += &format!("name = {}\n", quote(self.name.trim()));
        match &self.link {
            Link::Telnet { host, port } => {
                text += &format!("host = {}\nport = {port}\n", quote(host));
            }
            Link::Vnc {
                host,
                port,
                gateway,
            } => {
                text += &format!("host = {}\nport = {port}\n", quote(host));
                text += &crate::gateway::Gateway::lines(gateway.as_ref());
            }
            Link::Serial(serial) => {
                text += &format!("device = {}\n", quote(&serial.device));
                text += &format!("baud = {}\ndata-bits = {}\n", serial.baud, serial.data_bits);
                text += &format!("parity = {}\n", quote(serial.parity.name()));
                text += &format!("stop-bits = {}\n", serial.stop_bits);
                text += &format!("flow = {}\n", quote(serial.flow.name()));
            }
            Link::Ftp(ftp) => {
                text += &format!("host = {}\nport = {}\n", quote(&ftp.host), ftp.port);
                if !ftp.user.is_empty() {
                    text += &format!("user = {}\n", quote(&ftp.user));
                }
            }
            Link::Sftp(target) => {
                text += &format!("host = {}\n", quote(&target.host));
                if let Some(user) = &target.user {
                    text += &format!("user = {}\n", quote(user));
                }
                if let Some(port) = target.port {
                    text += &format!("port = {port}\n");
                }
            }
        }
        if !self.folder.trim().is_empty() {
            text += &format!("folder = {}\n", quote(self.folder.trim()));
        }
        text += &format!("favorite = {}\n", self.favorite);
        for (key, value) in self.extras.pairs() {
            text += &format!("{key} = {}\n", quote(&value));
        }
        text
    }
}

pub fn dir(config_dir: &Path) -> PathBuf {
    config_dir.join("lotse/sessions.d")
}

/// The session of this name or file name.
pub fn find<'a>(sessions: &'a [Plain], name: &str) -> Option<&'a Plain> {
    let first = |test: &dyn Fn(&Plain) -> bool| sessions.iter().find(|p| test(p));
    first(&|p| p.id == name)
        .or_else(|| first(&|p| p.name == name))
        .or_else(|| first(&|p| same_name(&p.id, name)))
        .or_else(|| first(&|p| same_name(&p.name, name)))
}

/// Everything in sessions.d, in order of the file names, and what could not
/// be read. A missing directory is an empty one. Blocking.
pub fn load_all(config_dir: &Path) -> (Vec<Plain>, Vec<String>) {
    let (mut sessions, mut errors) = (Vec::new(), Vec::new());
    let dir = dir(config_dir);
    let entries = fs::read_dir(&dir).and_then(Iterator::collect::<Result<Vec<_>, _>>);
    let entries = match entries {
        Ok(entries) => entries,
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                errors.push(format!("{}: {err}", dir.display()));
            }
            return (sessions, errors);
        }
    };
    let mut files: Vec<PathBuf> = entries.iter().map(fs::DirEntry::path).collect();
    files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
    files.sort();
    for (number, path) in files.iter().enumerate() {
        let mut fail = |line: Option<usize>, err: String| {
            errors.push(document::Problem::new(path, line, err).to_string());
        };
        if number >= MAX_FILES {
            fail(None, format!("only {MAX_FILES} sessions are read"));
            break;
        }
        let stem = path.file_stem().and_then(|s| s.to_str());
        let Some(stem) = stem.filter(|s| !s.contains(char::is_control)) else {
            fail(None, gettext("the file name is not usable"));
            continue;
        };
        match ssh_config::read_regular(path) {
            Ok(text) => match Plain::parse_at(stem, &text) {
                Ok(session) => sessions.push(session),
                Err((line, err)) => fail(line, err),
            },
            Err(err) => fail(None, err),
        }
    }
    (sessions, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Plain, String> {
        Plain::parse_at("id", text).map_err(|(line, text)| format!("{line:?}: {text}"))
    }

    #[test]
    fn addresses() {
        let label = |text: &str| Plain::from_url(text).map(|r| r.map(|p| p.label()));
        let ok = |text: &str| Some(Ok(text.to_owned()));
        assert_eq!(label("telnet://switch1"), ok("switch1"));
        assert_eq!(label(" TELNET://switch1:2323/ "), ok("switch1:2323"));
        assert_eq!(label("telnet://[::1]:23"), ok("[::1]"));
        assert_eq!(label("sftp://me@files:2222"), ok("me@files:2222"));
        assert_eq!(label("sftp://files"), ok("files"));
        assert_eq!(label("serial:/dev/ttyUSB0"), ok("/dev/ttyUSB0 (9600 8N1)"));
        assert_eq!(label("serial:COM3"), ok("COM3 (9600 8N1)"));
        assert_eq!(label("serial:com256:115200"), ok("com256 (115200 8N1)"));
        assert_eq!(
            label("serial:/dev/ttyS0:115200"),
            ok("/dev/ttyS0 (115200 8N1)")
        );
        assert_eq!(label("me@web1"), None);
        assert_eq!(label("rdp://srv"), None);
        for bad in [
            "telnet://",
            "telnet://me@host",
            "telnet://h:0",
            "telnet://a b",
            "telnet://-x",
            "sftp://",
            "sftp://-x",
            "serial:",
            "serial:ttyUSB0",
            "serial:/dev/ttyUSB0:1234",
            "serial:/dev/ttyUSB0:99999999999999999999",
            "serial:/",
            "serial:/dev/a\u{7}",
            "serial:COM0",
            "serial:COM257",
            "serial:COM03",
            "serial:COM",
            "serial:COM+1",
            "serial:LPT1",
        ] {
            assert_eq!(label(bad), Some(Err(TargetError::Invalid)), "{bad}");
        }
        assert_eq!(label("ftp://files.example"), ok("files.example"));
        assert_eq!(
            label("FTPS://me@corp.example@files:2121/"),
            ok("me@corp.example@files:2121")
        );
        let ftps = Plain::from_url("ftps://files")
            .expect("url")
            .expect("session");
        assert_eq!((ftps.link.kind(), ftps.key()), ("ftps", "ftps:".to_owned()));
        for bad in ["ftp://", "ftps://-x", "ftp://a b", "ftp://h:0"] {
            assert_eq!(label(bad), Some(Err(TargetError::Invalid)), "{bad}");
        }
        let typed = Plain::from_url("telnet://switch1")
            .expect("url")
            .expect("session");
        assert_eq!((typed.id.as_str(), typed.name.as_str()), ("", "switch1"));
        // VNC: port 5900 unless given; no user.
        assert_eq!(label("vnc://desk"), ok("desk"));
        assert_eq!(label("VNC://desk:5901/"), ok("desk:5901"));
        assert_eq!(label("vnc://[::1]:5900"), ok("[::1]"));
        let vnc = Plain::from_url("vnc://desk:5901")
            .expect("url")
            .expect("session");
        let link = Link::Vnc {
            host: "desk".into(),
            port: 5901,
            gateway: None,
        };
        assert_eq!((vnc.link.kind(), &vnc.link), ("vnc", &link));
        assert_eq!(vnc.helper_arguments(), None);
        for bad in [
            "vnc://",
            "vnc://me@desk",
            "vnc://desk:0",
            "vnc://-x",
            "vnc://a b",
        ] {
            assert_eq!(label(bad), Some(Err(TargetError::Invalid)), "{bad}");
        }
    }

    #[test]
    fn files_round_trip_and_say_what_is_wrong() {
        let serial = Plain {
            id: "id".into(),
            name: "Console \"A\"".into(),
            link: Link::Serial(Serial {
                device: "/dev/ttyUSB0".into(),
                baud: 115_200,
                data_bits: 7,
                parity: Parity::Even,
                stop_bits: 2,
                flow: Flow::Hardware,
            }),
            folder: "Lab/Rack 1".into(),
            favorite: true,
            extras: Extras::default(),
        };
        assert_eq!(parse(&serial.to_text()), Ok(serial.clone()));
        assert_eq!(serial.key(), "serial:id");
        assert_eq!(serial.label(), "/dev/ttyUSB0 (115200 7E2)");
        let arguments = serial.helper_arguments().expect("arguments");
        assert_eq!(arguments[0], "--serial");
        let Link::Serial(line) = &serial.link else {
            panic!("no serial line")
        };
        assert_eq!(
            Plain::serial_from_arguments(&arguments[1..]).as_ref(),
            Some(line)
        );
        assert_eq!(Plain::serial_from_arguments(&arguments[2..]), None);
        let telnet = Plain {
            id: "id".into(),
            name: "id".into(),
            link: Link::Telnet {
                host: "10.0.0.2".into(),
                port: 2323,
            },
            folder: String::new(),
            favorite: false,
            extras: Extras::default(),
        };
        assert_eq!(parse(&telnet.to_text()), Ok(telnet.clone()));
        let arguments = ["--telnet", "10.0.0.2", "2323"].map(str::to_owned);
        assert_eq!(telnet.helper_arguments(), Some(arguments.to_vec()));
        let sftp = Plain {
            link: Link::Sftp(Target {
                user: Some("me".into()),
                host: "files".into(),
                port: Some(2222),
                jump: None,
            }),
            ..telnet.clone()
        };
        assert_eq!(parse(&sftp.to_text()), Ok(sftp.clone()));
        for secure in [false, true] {
            let ftp = Plain {
                link: Link::Ftp(Ftp {
                    host: "files".into(),
                    port: 2121,
                    user: "me@corp".into(),
                    secure,
                }),
                ..telnet.clone()
            };
            assert_eq!(parse(&ftp.to_text()), Ok(ftp.clone()));
            assert_eq!(ftp.helper_arguments(), None);
        }
        let short = parse("type = 'ftp'\nhost = 'f'\n").expect("ftp");
        let Link::Ftp(ftp) = &short.link else {
            panic!("no ftp")
        };
        assert_eq!(
            (ftp.port, ftp.login_name(), ftp.secure),
            (21, "anonymous", false)
        );
        assert_eq!(short.label(), "f");
        assert_eq!(sftp.helper_arguments(), None);
        // Defaults, and the name of the file where none is given.
        let short = parse("type = 'serial'\ndevice = '/dev/ttyS0'\n").expect("serial");
        assert_eq!(short.name, "id");
        assert_eq!(short.label(), "/dev/ttyS0 (9600 8N1)");
        let short = parse("type = 'telnet'\nhost = 'a'\n").expect("telnet");
        assert_eq!(short.label(), "a");
        let short = parse("type = 'sftp'\nhost = 'a'\n").expect("sftp");
        assert_eq!(short.link, Link::Sftp(Target::alias("a")));
        let short = parse("type = 'vnc'\nhost = 'a'\n").expect("vnc");
        let link = Link::Vnc {
            host: "a".into(),
            port: VNC_PORT,
            gateway: None,
        };
        assert_eq!((short.label().as_str(), &short.link), ("a", &link));
        let vnc = Plain {
            link: Link::Vnc {
                host: "desk".into(),
                port: 5901,
                gateway: None,
            },
            ..telnet.clone()
        };
        assert_eq!(parse(&vnc.to_text()), Ok(vnc.clone()));
        assert_eq!(vnc.label(), "desk:5901");
        // Errors name their line.
        for (text, line) in [
            ("host = 'a'\n", "None"),
            ("type = 'gopher'\nhost = 'a'\n", "Some(1)"),
            ("type = 'telnet'\n", "None"),
            ("type = 'telnet'\nhost = '-a'\n", "Some(2)"),
            ("type = 'telnet'\nhost = 'a'\nport = 0\n", "Some(3)"),
            ("type = 'vnc'\n", "None"),
            ("type = 'vnc'\nhost = 'a'\nport = 65536\n", "Some(3)"),
            ("type = 'telnet'\nhost = 'a'\nport = '23'\n", "Some(3)"),
            ("type = 'serial'\ndevice = 'ttyS0'\n", "Some(2)"),
            (
                "type = 'serial'\ndevice = '/dev/ttyS0'\nbaud = 1234\n",
                "Some(3)",
            ),
            (
                "type = 'serial'\ndevice = '/dev/ttyS0'\ndata-bits = 9\n",
                "Some(3)",
            ),
            (
                "type = 'serial'\ndevice = '/dev/ttyS0'\nparity = 'mark'\n",
                "Some(3)",
            ),
            (
                "type = 'serial'\ndevice = '/dev/ttyS0'\nstop-bits = 3\n",
                "Some(3)",
            ),
            (
                "type = 'serial'\ndevice = '/dev/ttyS0'\nflow = 'x'\n",
                "Some(3)",
            ),
            ("type = 'sftp'\nhost = 'a'\nuser = 'a b'\n", "Some(3)"),
            ("type = 'sftp'\nhost = 'a%b'\n", "Some(2)"),
            ("type = 'sftp'\nhost = 'a'\nport = 70000\n", "Some(3)"),
            ("type = \n", "Some(1)"),
            ("type = 'ftps'\nhost = 'f'\nuser = ' me'\n", "Some(3)"),
            ("type = 'ftp'\nhost = 'f'\nport = 0\n", "Some(3)"),
            (
                "type = 'telnet'\nname = 'Telnet:sw'\nhost = 'a'\n",
                "Some(2)",
            ),
        ] {
            let err = parse(text).expect_err(text);
            assert!(err.starts_with(&format!("{line}: ")), "{text}: {err}");
        }
    }

    #[test]
    fn the_directory_is_read_in_order_and_broken_files_are_named() {
        let config = crate::testdir::TestDir::new("plain");
        assert_eq!(load_all(&config), (Vec::new(), Vec::new()));
        let dir = dir(&config);
        fs::create_dir_all(&dir).expect("dir");
        fs::write(dir.join("b.toml"), "type = 'telnet'\nhost = 'b'\n").expect("write");
        fs::write(
            dir.join("a.toml"),
            "type = 'telnet'\nname = 'Switch'\nhost = 'a'\n",
        )
        .expect("write");
        fs::write(dir.join("c.toml"), "type = 'telnet'\nhost = \n").expect("write");
        fs::write(dir.join("notes.txt"), "not a session").expect("write");
        let (sessions, errors) = load_all(&config);
        let names: Vec<&str> = sessions.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Switch", "b"]);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("c.toml:2: "), "{errors:?}");
        assert_eq!(find(&sessions, "switch").map(|s| s.id.as_str()), Some("a"));
        assert_eq!(find(&sessions, "B").map(|s| s.id.as_str()), Some("b"));
        assert_eq!(find(&sessions, "c"), None);
    }
}

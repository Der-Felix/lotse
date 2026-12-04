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
}

/// One forwarding. The listening side is always the loopback address: a tunnel
/// that others on the network can use is not offered.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tunnel {
    pub kind: Kind,
    pub listen: u16,
    /// Host and port that the tunnel leads to; none for a dynamic one.
    pub target: Option<(String, u16)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Not a port from 1 to 65535.
    ListenPort,
    /// Not `host:port`.
    Target,
}

fn port(text: &str) -> Option<u16> {
    let digits = !text.is_empty() && text.len() <= 5 && text.bytes().all(|b| b.is_ascii_digit());
    text.parse().ok().filter(|port| digits && *port != 0)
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
        })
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

    /// The forwarding as ssh writes it, with the loopback address in front.
    pub fn spec(&self) -> String {
        match &self.target {
            Some((host, port)) => format!("localhost:{}:{host}:{port}", self.listen),
            None => format!("localhost:{}", self.listen),
        }
    }

    /// `host:port` of where it leads, for showing and for the field.
    pub fn target_text(&self) -> String {
        match &self.target {
            Some((host, port)) => format!("{host}:{port}"),
            None => String::new(),
        }
    }

    /// Two tunnels cannot listen on the same port of the same side.
    pub fn collides(&self, other: &Self) -> bool {
        let side = |kind| matches!(kind, Kind::Remote);
        self.listen == other.listen && side(self.kind) == side(other.kind)
    }
}

/// A tunnel that is kept for a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    /// The alias of the session.
    pub session: String,
    pub tunnel: Tunnel,
    /// Started with every connection of the session. Off unless the user turned
    /// it on for this very tunnel.
    pub auto: bool,
}

pub(crate) fn file(config_dir: &Path) -> PathBuf {
    config_dir.join("lotse/tunnels.toml")
}

const MAX_SAVED: usize = 1000;

/// What a file holds: the tunnels, and what was left out, with the line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Loaded {
    pub saved: Vec<Saved>,
    pub problems: Vec<String>,
}

/// A change of one saved tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub session: String,
    pub tunnel: Tunnel,
    /// Kept, with whether it starts by itself; `None` forgets it.
    pub keep: Option<bool>,
}

/// An entry as far as it is valid. The same rules for what is read and for
/// what is looked up to be changed.
fn entry(
    session: Option<&str>,
    kind: Option<&str>,
    listen: Option<i64>,
    host: Option<&str>,
    port: Option<i64>,
) -> Option<(String, Tunnel)> {
    let number = |value: Option<i64>| value.and_then(|n| u16::try_from(n).ok());
    let session = session?;
    let tunnel = Tunnel {
        kind: kind.and_then(Kind::from_name)?,
        listen: number(listen)?,
        target: match (host, number(port)) {
            (Some(host), Some(port)) => Some((host.to_owned(), port)),
            _ => None,
        },
    };
    let plain = !session.is_empty() && !session.contains(char::is_control);
    (tunnel.is_valid() && plain).then(|| (session.to_owned(), tunnel))
}

fn entry_of(table: &Table) -> Option<(String, Tunnel)> {
    let text = |key: &str| table.get(key).and_then(Item::as_str);
    let number = |key: &str| table.get(key).and_then(Item::as_integer);
    entry(
        text("session"),
        text("kind"),
        number("listen"),
        text("host"),
        number("port"),
    )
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
        let number = |key: &str| value.get(key).and_then(|v| v.as_integer());
        let found = entry(
            text("session"),
            text("kind"),
            number("listen"),
            text("host"),
            number("port"),
        );
        let Some((session, tunnel)) = found else {
            note(&here, &gettext("this tunnel is not valid and is left out"));
            continue;
        };
        if saved
            .iter()
            .any(|s| s.session == session && s.tunnel == tunnel)
        {
            note(&here, &gettext("this tunnel is there twice"));
            continue;
        }
        saved.push(Saved {
            session,
            tunnel,
            // Only a plain `true` turns it on.
            auto: value.get("auto").and_then(|v| v.as_bool()) == Some(true),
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

fn apply(document: &mut DocumentMut, changes: &[Change]) -> Result<(), String> {
    if document
        .get("tunnel")
        .is_some_and(|item| !item.is_array_of_tables())
    {
        return Err(not_a_list());
    }
    for change in changes {
        let same = |table: &Table| {
            entry_of(table).is_some_and(|(session, tunnel)| {
                session == change.session && tunnel == change.tunnel
            })
        };
        let mut orphan = String::new();
        let list = document
            .entry("tunnel")
            .or_insert(Item::ArrayOfTables(toml_edit::ArrayOfTables::new()))
            .as_array_of_tables_mut()
            .ok_or_else(not_a_list)?;
        let places: Vec<usize> = (0..list.len())
            .filter(|index| matches!(list.get(*index), Some(table) if same(table)))
            .collect();
        match change.keep {
            Some(auto) => {
                // The first of them counts when the file is read.
                if let Some(table) = places.first().and_then(|place| list.get_mut(*place)) {
                    if auto {
                        document::set(table, "auto", true);
                    } else {
                        table.remove("auto");
                    }
                    continue;
                }
                // More than are read would be written and then not be there.
                if list.len() >= MAX_SAVED {
                    return Err(gettext("there are too many tunnels in the file already"));
                }
                let mut table = Table::new();
                let tunnel = &change.tunnel;
                document::set(&mut table, "session", change.session.as_str());
                document::set(&mut table, "kind", tunnel.kind.name());
                document::set(&mut table, "listen", i64::from(tunnel.listen));
                if let Some((host, port)) = &tunnel.target {
                    document::set(&mut table, "host", host.as_str());
                    document::set(&mut table, "port", i64::from(*port));
                }
                if auto {
                    document::set(&mut table, "auto", true);
                }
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
            .map(|saved| Change {
                session: saved.session,
                tunnel: saved.tunnel,
                keep: None,
            })
            .collect();
        return change(config_dir, &changes).map(|_| ());
    };
    let edit = |document: &mut DocumentMut| {
        let list = document
            .get_mut("tunnel")
            .and_then(Item::as_array_of_tables_mut);
        for table in list.into_iter().flat_map(|list| list.iter_mut()) {
            if table.get("session").and_then(Item::as_str) == Some(old) {
                document::set(table, "session", new);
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
            if !saved
                .iter()
                .any(|s| s.session == session && s.tunnel == tunnel)
            {
                changes.push(Change {
                    session,
                    tunnel,
                    keep: None,
                });
            }
        }
        changes.extend(saved.iter().map(|s| Change {
            session: s.session.clone(),
            tunnel: s.tunnel.clone(),
            keep: Some(s.auto),
        }));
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
        let change = |session: &str, tunnel: &Tunnel, keep| Change {
            session: session.into(),
            tunnel: tunnel.clone(),
            keep,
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
            },
            Saved {
                session: "web".into(),
                tunnel: Tunnel::parse(Kind::Dynamic, "1080", "").expect("tunnel"),
                auto: false,
            },
            Saved {
                session: "web".into(),
                tunnel: Tunnel::parse(Kind::Remote, "9000", "[::1]:22").expect("tunnel"),
                auto: false,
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

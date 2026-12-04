// SPDX-License-Identifier: GPL-3.0-or-later
//! Certificates the user trusts (trust on first use), stored in
//! ~/.config/lotse/rdp_known_hosts.toml for RDP and ftp_known_hosts.toml for
//! FTPS, as `"host:port" = "sha256 fingerprint"`.

use std::path::{Path, PathBuf};

use crate::document;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Known {
    /// The same certificate was accepted before.
    Same,
    New,
    /// Another certificate was accepted before: this fingerprint.
    Changed(String),
}

/// Which servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Rdp,
    Ftp,
    /// Only for the password store: VNC has no certificates of its own here.
    Vnc,
}

impl Service {
    fn file(self, config_dir: &Path) -> PathBuf {
        config_dir.join(match self {
            Self::Rdp => "lotse/rdp_known_hosts.toml",
            Self::Ftp => "lotse/ftp_known_hosts.toml",
            Self::Vnc => "lotse/vnc_known_hosts.toml",
        })
    }

    fn header(self) -> &'static str {
        match self {
            Self::Rdp => HEADER,
            Self::Ftp | Self::Vnc => FTP_HEADER,
        }
    }
}

fn key(host: &str, port: u16) -> String {
    // Only ASCII: folding Unicode would merge look-alikes into other hosts.
    format!("{}:{port}", host.to_ascii_lowercase())
}

/// The entry of a host, in whatever case it was written into the file.
fn entry<'a>(table: &'a toml::Table, key: &str) -> Option<(&'a String, &'a toml::Value)> {
    let exact = table.get_key_value(key);
    exact.or_else(|| {
        table
            .iter()
            .find(|(name, _)| name.to_ascii_lowercase() == key)
    })
}

/// Lowercase hex digits only, so that the notation does not matter.
fn normal(fingerprint: &str) -> String {
    fingerprint
        .chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn load(config_dir: &Path, service: Service) -> Result<toml::Table, String> {
    let path = service.file(config_dir);
    match document::read(&path).map_err(|problem| problem.to_string())? {
        Some(text) => document::parse(&path, &text).map_err(|problem| problem.to_string()),
        None => Ok(toml::Table::new()),
    }
}

/// Looks a certificate up. A file that cannot be read is an error, not an
/// empty store. Blocking.
pub fn check(config_dir: &Path, host: &str, port: u16, fingerprint: &str) -> Result<Known, String> {
    check_for(Service::Rdp, config_dir, host, port, fingerprint)
}

/// The same for a service.
pub fn check_for(
    service: Service,
    config_dir: &Path,
    host: &str,
    port: u16,
    fingerprint: &str,
) -> Result<Known, String> {
    let table = load(config_dir, service)?;
    Ok(
        match entry(&table, &key(host, port)).map(|(_, value)| value) {
            None => Known::New,
            Some(value) => {
                let known = value.as_str().unwrap_or_default();
                let given = normal(fingerprint);
                if given.len() == 64 && normal(known) == given {
                    Known::Same
                } else {
                    Known::Changed(known.to_owned())
                }
            }
        },
    )
}

/// The fingerprint that was accepted for a host, if there is one that is a
/// fingerprint. Blocking.
pub fn accepted(
    service: Service,
    config_dir: &Path,
    host: &str,
    port: u16,
) -> Result<Option<String>, String> {
    let table = load(config_dir, service)?;
    let found = entry(&table, &key(host, port)).and_then(|(_, value)| value.as_str());
    Ok(found.map(normal).filter(|print| print.len() == 64))
}

/// Stores a certificate as trusted, replacing an older one of this host.
/// Blocking; the caller runs one at a time.
pub fn trust(config_dir: &Path, host: &str, port: u16, fingerprint: &str) -> Result<(), String> {
    trust_for(Service::Rdp, config_dir, host, port, fingerprint)
}

/// The same for a service.
pub fn trust_for(
    service: Service,
    config_dir: &Path,
    host: &str,
    port: u16,
    fingerprint: &str,
) -> Result<(), String> {
    let fingerprint = normal(fingerprint);
    if fingerprint.len() != 64 {
        return Err("unexpected fingerprint".to_owned());
    }
    let key = key(host, port);
    let edit = |document: &mut toml_edit::DocumentMut| {
        let table = document.as_table_mut();
        // The entry of this host, however it is written there, is replaced
        // where it stands; others and all comments stay.
        let same: Vec<String> = table
            .iter()
            .map(|(name, _)| name.to_owned())
            .filter(|name| name.to_ascii_lowercase() == key)
            .collect();
        let (first, rest) = match same.split_first() {
            Some((first, rest)) => (first.as_str(), rest),
            None => (key.as_str(), &[][..]),
        };
        match table.get(first).is_some_and(toml_edit::Item::is_value) {
            true => document::set(table, first, fingerprint.as_str()),
            false => {
                table.remove(first);
                document::set(table, &key, fingerprint.as_str());
            }
        }
        for name in rest {
            table.remove(name);
        }
        Ok(())
    };
    document::update(&service.file(config_dir), true, service.header(), edit)
        .map(|_| ())
        .map_err(|problem| problem.to_string())
}

const HEADER: &str = "# Certificates of RDP servers that were accepted (SHA-256), one line per\n# \"host:port\". Remove a line to be asked again.\n";
const FTP_HEADER: &str = "# Certificates of FTPS servers that were accepted (SHA-256), one line per\n# \"host:port\". Remove a line to be asked again.\n";

/// A TOML basic string.
pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn first_use_then_same_then_changed() {
        let dir = std::env::temp_dir().join(format!("lotse-known-{}", std::process::id()));
        let (a, b) = ("AB:".repeat(32), "cd".repeat(32));
        assert_eq!(check(&dir, "Host", 3389, &a), Ok(Known::New));
        trust(&dir, "Host", 3389, &a).expect("trust");
        trust(&dir, "fe80::1", 3389, &b).expect("trust");
        assert_eq!(check(&dir, "host", 3389, &"ab".repeat(32)), Ok(Known::Same));
        assert_eq!(check(&dir, "host", 3390, &a), Ok(Known::New));
        let old = "ab".repeat(32);
        assert_eq!(check(&dir, "host", 3389, &b), Ok(Known::Changed(old)));
        trust(&dir, "host", 3389, &b).expect("trust");
        assert_eq!(check(&dir, "host", 3389, &b), Ok(Known::Same));
        assert!(trust(&dir, "host", 3389, "").is_err());
        // FTPS servers have their own file.
        let ftp = |fingerprint: &str| check_for(Service::Ftp, &dir, "host", 3389, fingerprint);
        assert_eq!(ftp(&b), Ok(Known::New));
        trust_for(Service::Ftp, &dir, "host", 3389, &a).expect("trust");
        assert_eq!(ftp(&a), Ok(Known::Same));
        assert_eq!(check(&dir, "host", 3389, &b), Ok(Known::Same));
        let print = accepted(Service::Ftp, &dir, "HOST", 3389).expect("read");
        assert_eq!(print, Some("ab".repeat(32)));
        assert_eq!(accepted(Service::Ftp, &dir, "host", 21), Ok(None));
        let text = fs::read_to_string(Service::Ftp.file(&dir)).expect("read");
        assert!(text.starts_with("# Certificates of FTPS servers"), "{text}");
        // Broken stores never count as "first use".
        fs::write(Service::Rdp.file(&dir), "\"host:3389\" = 5\n").expect("write");
        assert!(matches!(
            check(&dir, "host", 3389, &b),
            Ok(Known::Changed(_))
        ));
        fs::write(Service::Rdp.file(&dir), "broken").expect("write");
        assert!(check(&dir, "host", 3389, &b).is_err());
        assert!(trust(&dir, "host", 3389, &b).is_err());
        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    fn quoting_survives_the_parser() {
        for text in ["", "a\"b\\c", "tab\tnewline\n\u{1}", "ä = [x]"] {
            let table: toml::Table = format!("k = {}", quote(text)).parse().expect("TOML");
            assert_eq!(table["k"].as_str(), Some(text));
        }
    }

    #[test]
    fn trusting_a_host_leaves_the_rest_of_the_file_alone() {
        let dir = std::env::temp_dir().join(format!("lotse-known-keep-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("lotse")).expect("dir");
        let (old, new) = ("00".repeat(32), "11".repeat(32));
        let text = format!(
            "# mine\n\"b:3389\" = \"{old}\" # office\n\n# the old one\n\"A:3389\" = \"{old}\"\n\"c:1\" = 5\n"
        );
        fs::write(Service::Rdp.file(&dir), &text).expect("write");
        trust(&dir, "a", 3389, &new).expect("trust");
        let expected = text.replace(
            &format!("\"A:3389\" = \"{old}\""),
            &format!("\"A:3389\" = \"{new}\""),
        );
        assert_eq!(
            fs::read_to_string(Service::Rdp.file(&dir)).expect("read"),
            expected
        );
        trust(&dir, "d", 3389, &new).expect("trust");
        let added = format!("{expected}\"d:3389\" = \"{new}\"\n");
        assert_eq!(
            fs::read_to_string(Service::Rdp.file(&dir)).expect("read"),
            added
        );
        // A broken store is reported with its line and stays as it is.
        fs::write(Service::Rdp.file(&dir), "# x\n\"a:1\" = \n").expect("write");
        let error = trust(&dir, "a", 3389, &new).expect_err("broken");
        let name = Service::Rdp.file(&dir).display().to_string();
        assert!(error.starts_with(&format!("{name}:2: ")), "{error}");
        let error = check(&dir, "a", 3389, &new).expect_err("broken");
        assert!(error.starts_with(&format!("{name}:2: ")), "{error}");
        assert_eq!(
            fs::read_to_string(Service::Rdp.file(&dir)).expect("read"),
            "# x\n\"a:1\" = \n"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// A changed certificate must not look like a new host because of the case.
    #[test]
    fn hosts_without_regard_to_case() {
        let dir = std::env::temp_dir().join(format!("lotse-st-case-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("lotse")).expect("dir");
        let old = "00".repeat(32);
        let text = format!("\"SRV-K:3389\" = \"{old}\"\n");
        fs::write(Service::Rdp.file(&dir), text).expect("write");
        for host in ["srv-k", "SRV-K", "Srv-k"] {
            let known = check(&dir, host, 3389, &"11".repeat(32));
            assert_eq!(known, Ok(Known::Changed(old.clone())), "{host}");
        }
        // The Kelvin sign is another host, although its lower case is a "k".
        let alike = "srv-\u{212a}";
        assert_eq!(check(&dir, alike, 3389, &old), Ok(Known::New));
        trust(&dir, alike, 3389, &"22".repeat(32)).expect("trust");
        assert_eq!(check(&dir, "srv-k", 3389, &old), Ok(Known::Same));
        trust(&dir, "Srv-k", 3389, &"11".repeat(32)).expect("trust");
        assert_eq!(load(&dir, Service::Rdp).expect("store").len(), 2);
        assert_eq!(
            check(&dir, "SRV-K", 3389, &"11".repeat(32)),
            Ok(Known::Same)
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

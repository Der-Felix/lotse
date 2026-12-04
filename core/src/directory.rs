// SPDX-License-Identifier: GPL-3.0-or-later
//! The directory that a shell reports with OSC 7.

/// A directory, usually on another machine, with `/` between its parts whatever
/// the local system is. Both fields are a claim: anything that runs in the
/// terminal can make it. The host must never decide where to connect to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directory {
    pub host: Option<String>,
    pub path: String,
}

impl Directory {
    /// Reads a claimed `file://host/path`. Refuses everything that is not an
    /// absolute path: control characters, "..", invalid UTF-8, queries and
    /// fragments. The path is not normalized otherwise, has no limited length and
    /// may hold invisible characters. A directory that is refused is unknown; a
    /// previous one no longer holds.
    pub fn parse_claim(uri: &str) -> Option<Self> {
        let rest = uri.strip_prefix("file://")?;
        let (host, path) = rest.split_at(rest.find('/')?);
        let host_char = |c: char| c.is_ascii_alphanumeric() || "._-:[]".contains(c);
        if host.starts_with('-') || !host.chars().all(host_char) || path.contains(['?', '#']) {
            return None;
        }
        let path = decode(path)?;
        if path.contains(char::is_control) || path.split('/').any(|part| part == "..") {
            return None;
        }
        Some(Self {
            host: (!host.is_empty()).then(|| host.to_owned()),
            path,
        })
    }
}

/// Undoes percent encoding.
fn decode(text: &str) -> Option<String> {
    let mut out = Vec::with_capacity(text.len());
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        if byte != b'%' {
            out.push(byte);
            continue;
        }
        let mut digit = || char::from(bytes.next()?).to_digit(16);
        let value = digit()? * 16 + digit()?;
        out.push(u8::try_from(value).ok()?);
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_absolute_paths_are_accepted() {
        let parse = |uri: &str| Directory::parse_claim(uri).map(|d| (d.host, d.path));
        let result = |host: Option<&str>, path: &str| Some((host.map(str::to_owned), path.into()));
        assert_eq!(
            parse("file://web1/srv/a%20b"),
            result(Some("web1"), "/srv/a b")
        );
        assert_eq!(parse("file:///srv/%C3%A4%25"), result(None, "/srv/\u{e4}%"));
        assert_eq!(
            parse("file://[2001:db8::1]/"),
            result(Some("[2001:db8::1]"), "/")
        );
        assert_eq!(parse("file:///a..b/..c"), result(None, "/a..b/..c"));
        // Not translated to the rules of the local system.
        assert_eq!(parse("file:///C:/x\\y"), result(None, "/C:/x\\y"));
    }

    #[test]
    fn everything_else_is_refused() {
        for uri in [
            "",
            "/srv",
            "file:/srv",
            "file://web1",
            "http://web1/srv",
            "file://web1/a%00b",
            "file://web1/a%0ab",
            "file://web1/a%1bb",
            "file://web1/a\u{7}b",
            "file://web1/%c2%9b",
            "file://web1/%ff",
            "file://web1/%zz",
            "file://web1/%4",
            "file://web1/%",
            "file://web1/%+1",
            "file://web1/../etc",
            "file://web1/srv/%2e%2e/etc",
            "file://web1/srv/%2e.",
            "file://web1/srv%2f..%2fetc",
            "file://web1/srv?x",
            "file://web1/srv#x",
            "file://we b1/srv",
            "file://-lroot/srv",
            "file://me@web1/srv",
            "file://w%65b1/srv",
        ] {
            assert_eq!(Directory::parse_claim(uri), None, "{uri:?}");
        }
    }
}

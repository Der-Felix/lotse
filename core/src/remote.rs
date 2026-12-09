// SPDX-License-Identifier: GPL-3.0-or-later
//! Names and texts that a server sent. They are bytes of unknown meaning and may be
//! chosen to mislead.

/// Longer texts are cut off.
const MAX_DISPLAY: usize = 1024;

/// Text of a server for the user interface: never control characters, also not
/// those that change the direction of writing, and never more than a few lines'
/// worth.
pub fn display(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out: String = text
        .chars()
        .take(MAX_DISPLAY)
        .map(|c| if is_harmless(c) { c } else { '\u{fffd}' })
        .collect();
    if text.chars().nth(MAX_DISPLAY).is_some() {
        out.push('\u{2026}');
    }
    out
}

fn is_harmless(c: char) -> bool {
    !(c.is_control()
        || matches!(
            c,
            '\u{00ad}'
                | '\u{034f}'
                | '\u{061c}'
                | '\u{115f}'..='\u{1160}'
                | '\u{180b}'..='\u{180f}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{3164}'
                | '\u{feff}'
                | '\u{ffa0}'
                | '\u{fff9}'..='\u{fffb}'
                | '\u{1d173}'..='\u{1d17a}'
                | '\u{e0000}'..='\u{e0fff}'
        ))
}

/// Whether this can be the name of one entry of a directory. A server may send
/// anything, such as `..` or `a/b`, to make the client leave the directory.
pub fn is_plain_name(name: &[u8]) -> bool {
    !(name.is_empty() || name == b"." || name == b".." || name.contains(&b'/') || name.contains(&0))
}

/// The name under which an entry of a server is stored on this computer, or
/// `None` if it cannot be one name here. Together with `is_plain_name` this is
/// what keeps a download inside its target folder.
#[cfg(unix)]
pub fn local_name(name: &[u8]) -> Option<std::ffi::OsString> {
    use std::os::unix::ffi::OsStringExt;
    is_plain_name(name).then(|| std::ffi::OsString::from_vec(name.to_vec()))
}

/// Windows: names in UTF-8 without the characters that Windows does not take
/// in a name, without a dot or space at the end (Windows would drop it, and
/// `a.txt.` would become `a.txt`), and no name of a device: `NUL` or
/// `com1.txt` of a server would be written to the device (decision 378).
#[cfg(not(unix))]
pub fn local_name(name: &[u8]) -> Option<std::ffi::OsString> {
    let text = std::str::from_utf8(name).ok()?;
    let plain = is_plain_name(name)
        && !text.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
        && !text.ends_with(['.', ' '])
        && !is_device_name(text);
    plain.then(|| text.into())
}

/// Whether Windows takes this name as a device, with any extension.
#[cfg(not(unix))]
fn is_device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let stem = stem.to_ascii_uppercase();
    let numbered = |prefix: &str| {
        stem.strip_prefix(prefix).is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!(
                (chars.next(), chars.next()),
                (Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'), None)
            )
        })
    };
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || numbered("COM")
        || numbered("LPT")
}

/// The name of the file that a download is written to before it gets its real
/// name. Hidden, in the same folder, never longer than a name may be, and
/// different for every `token`.
pub fn part_name(name: &[u8], token: u64) -> Vec<u8> {
    let tail = format!(".lotse-part-{token:016x}");
    let room = 255 - 1 - tail.len();
    let mut out = vec![b'.'];
    out.extend_from_slice(&name[..name.len().min(room)]);
    out.extend_from_slice(tail.as_bytes());
    out
}

/// Bytes per second over the last few seconds.
#[derive(Debug, Default)]
pub struct Speed {
    /// Time and bytes, oldest first.
    marks: std::collections::VecDeque<(std::time::Duration, u64)>,
}

impl Speed {
    const SPAN: std::time::Duration = std::time::Duration::from_secs(3);

    /// Notes the total number of bytes at a time, both of which only grow.
    pub fn note(&mut self, time: std::time::Duration, bytes: u64) {
        self.marks.push_back((time, bytes));
        while self.marks.len() > 2
            && self
                .marks
                .front()
                .is_some_and(|(old, _)| time.saturating_sub(*old) > Self::SPAN)
        {
            self.marks.pop_front();
        }
    }

    pub fn per_second(&self) -> Option<u64> {
        let (first, last) = (self.marks.front()?, self.marks.back()?);
        let time = last.0.saturating_sub(first.0).as_secs_f64();
        if time < 0.2 {
            return None;
        }
        Some((last.1.saturating_sub(first.1) as f64 / time) as u64)
    }
}

/// What kind of file the permission bits name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Directory,
    Link,
    Other,
}

impl Kind {
    pub fn of_mode(mode: Option<u32>) -> Self {
        match mode.map(|mode| mode & 0o170_000) {
            Some(0o100_000) => Self::File,
            Some(0o040_000) => Self::Directory,
            Some(0o120_000) => Self::Link,
            _ => Self::Other,
        }
    }
}

/// One entry of a directory. The name is a single component (see
/// `is_plain_name`), in the bytes of the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: Vec<u8>,
    pub attributes: Attributes,
}

/// What the server says about a file. Nothing of it has to be true.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attributes {
    pub kind: Kind,
    pub size: Option<u64>,
    /// Seconds since 1970.
    pub modified: Option<u32>,
    pub mode: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Size,
    Modified,
}

/// Whether a name is hidden by the convention of Unix.
pub fn is_hidden(name: &[u8]) -> bool {
    name.starts_with(b".")
}

/// Sorts a listing. Directories always come first; equal entries are in the
/// order of their names, and names that differ only in case stay together.
pub fn sort(entries: &mut [Entry], key: SortKey, descending: bool) {
    let name = |entry: &Entry| {
        let lower = String::from_utf8_lossy(&entry.name).to_lowercase();
        (lower, entry.name.clone())
    };
    entries.sort_by_cached_key(name);
    let by_key = |a: &Entry, b: &Entry| match key {
        SortKey::Name => std::cmp::Ordering::Equal,
        SortKey::Size => a.attributes.size.cmp(&b.attributes.size),
        SortKey::Modified => a.attributes.modified.cmp(&b.attributes.modified),
    };
    if descending {
        entries.reverse();
        // Stable: the names stay in descending order within equal keys.
        entries.sort_by(|a, b| by_key(b, a));
    } else {
        entries.sort_by(by_key);
    }
    entries.sort_by_key(|entry| entry.attributes.kind != Kind::Directory);
}

/// The name of a new folder as typed: one name, not a path. None for what
/// cannot be a name of its own.
pub fn new_folder_name(typed: &str) -> Option<Vec<u8>> {
    let usable = !typed.is_empty()
        && typed.len() <= 255
        && typed != "."
        && typed != ".."
        && !typed.contains('/')
        // A path separator for servers on Windows.
        && !typed.contains('\\')
        && !typed.contains(char::is_control);
    usable.then(|| typed.as_bytes().to_vec())
}

/// The path of an entry of a directory.
pub fn join(directory: &[u8], name: &[u8]) -> Vec<u8> {
    let mut path = directory.to_vec();
    if !path.ends_with(b"/") {
        path.push(b'/');
    }
    path.extend_from_slice(name);
    path
}

/// The directory above an absolute path that has no `.` or `..` in it; the root
/// is its own parent.
pub fn parent(path: &[u8]) -> Vec<u8> {
    let path = match path.strip_suffix(b"/") {
        Some(rest) if !rest.is_empty() => rest,
        _ => path,
    };
    match path.iter().rposition(|&byte| byte == b'/') {
        Some(0) | None => b"/".to_vec(),
        Some(end) => path[..end].to_vec(),
    }
}

/// What the user typed into the path field, seen from the current directory.
/// The server resolves the rest. `None` for nothing.
pub fn typed_path(current: &[u8], text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if text.is_empty() || text.contains('\0') {
        return None;
    }
    Some(if text.starts_with('/') {
        text.as_bytes().to_vec()
    } else {
        join(current, text.as_bytes())
    })
}

/// The size of a file as a column shows it: bytes below 1024, then K, M, G
/// and T in steps of 1024, with one decimal below 10 ("2.2 K", "35 M").
pub fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["K", "M", "G", "T"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    // Rounded as shown: 1023.6 K is 1.0 M, not 1024 K.
    while unit + 1 < UNITS.len() && value.round() >= 1024.0 {
        value /= 1024.0;
        unit += 1;
    }
    let tenths = (value * 10.0).round() as u64;
    if tenths < 100 {
        // Translators: a size with one decimal, such as "2.2 K"; only the
        // separator between {whole} and {tenth} changes.
        crate::i18n::gettext("{whole}.{tenth} {unit}")
            .replace("{whole}", &(tenths / 10).to_string())
            .replace("{tenth}", &(tenths % 10).to_string())
            .replace("{unit}", UNITS[unit])
    } else {
        format!("{} {}", value.round() as u64, UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, kind: Kind, size: u64, modified: u32) -> Entry {
        Entry {
            name: name.as_bytes().to_vec(),
            attributes: Attributes {
                kind,
                size: Some(size),
                modified: Some(modified),
                mode: None,
            },
        }
    }

    fn names(entries: &[Entry]) -> Vec<String> {
        let name = |e: &Entry| String::from_utf8_lossy(&e.name).into_owned();
        entries.iter().map(name).collect()
    }

    #[test]
    fn listings_sort_with_directories_first() {
        let mut entries = vec![
            entry("b.txt", Kind::File, 5, 300),
            entry("Zeta", Kind::Directory, 4096, 100),
            entry("a.txt", Kind::File, 9, 200),
            entry("alpha", Kind::Directory, 4096, 400),
            entry("B.txt", Kind::File, 5, 100),
            entry("link", Kind::Link, 1, 500),
        ];
        sort(&mut entries, SortKey::Name, false);
        assert_eq!(
            names(&entries),
            ["alpha", "Zeta", "a.txt", "B.txt", "b.txt", "link"]
        );
        sort(&mut entries, SortKey::Name, true);
        assert_eq!(
            names(&entries),
            ["Zeta", "alpha", "link", "b.txt", "B.txt", "a.txt"]
        );
        sort(&mut entries, SortKey::Size, false);
        assert_eq!(
            names(&entries),
            ["alpha", "Zeta", "link", "B.txt", "b.txt", "a.txt"]
        );
        sort(&mut entries, SortKey::Size, true);
        assert_eq!(
            names(&entries),
            ["Zeta", "alpha", "a.txt", "b.txt", "B.txt", "link"]
        );
        sort(&mut entries, SortKey::Modified, false);
        assert_eq!(
            names(&entries),
            ["Zeta", "alpha", "B.txt", "a.txt", "b.txt", "link"]
        );
        sort(&mut entries, SortKey::Modified, true);
        assert_eq!(
            names(&entries),
            ["alpha", "Zeta", "link", "b.txt", "a.txt", "B.txt"]
        );
        // Names that are no text, and attributes that are missing.
        let mut odd = vec![entry("x", Kind::File, 1, 1), entry("x", Kind::File, 1, 1)];
        odd[0].name = b"\xff\xfe".to_vec();
        odd[1].attributes.size = None;
        sort(&mut odd, SortKey::Size, false);
        assert_eq!(odd[0].attributes.size, None);
    }

    #[test]
    fn paths_are_joined_and_split_as_bytes() {
        assert_eq!(join(b"/", b"etc"), b"/etc");
        assert_eq!(join(b"/var/www", b"shop"), b"/var/www/shop");
        assert_eq!(join(b"/var/www/", b"\xff"), b"/var/www/\xff");
        assert_eq!(parent(b"/var/www/shop"), b"/var/www");
        assert_eq!(parent(b"/var/www/"), b"/var");
        assert_eq!(parent(b"/var"), b"/");
        assert_eq!(parent(b"/"), b"/");
        assert_eq!(parent(b""), b"/");
        assert_eq!(parent(b"relative"), b"/");
        assert!(is_hidden(b".bashrc") && is_hidden(b"..x") && !is_hidden(b"a.b"));
        assert_eq!(new_folder_name("Neu ä"), Some("Neu ä".as_bytes().to_vec()));
        assert_eq!(new_folder_name(".hidden"), Some(b".hidden".to_vec()));
        for bad in ["", ".", "..", "a/b", "/", "a\\b", "a\nb", "a\0b", "\u{1b}x"] {
            assert_eq!(new_folder_name(bad), None, "{bad:?}");
        }
        assert!(new_folder_name(&"x".repeat(255)).is_some());
        assert!(new_folder_name(&"x".repeat(256)).is_none());
    }

    #[test]
    fn typed_paths_are_absolute_or_seen_from_the_current_directory() {
        assert_eq!(typed_path(b"/home/me", " /etc "), Some(b"/etc".to_vec()));
        assert_eq!(
            typed_path(b"/home/me", "docs/a b"),
            Some(b"/home/me/docs/a b".to_vec())
        );
        assert_eq!(typed_path(b"/home/me", ".."), Some(b"/home/me/..".to_vec()));
        assert_eq!(typed_path(b"/", "tmp"), Some(b"/tmp".to_vec()));
        assert_eq!(typed_path(b"/home/me", "  "), None);
        assert_eq!(typed_path(b"/home/me", "a\0b"), None);
    }

    #[test]
    fn control_characters_never_reach_the_interface() {
        assert_eq!(display(b"plain name.txt"), "plain name.txt");
        assert_eq!(
            display("gr\u{fc}n \u{4e2d}".as_bytes()),
            "gr\u{fc}n \u{4e2d}"
        );
        // Escape sequences, line breaks, the C1 range and invalid bytes.
        assert_eq!(
            display(b"a\x1b[31mb\nc\rd\te\x7f"),
            "a\u{fffd}[31mb\u{fffd}c\u{fffd}d\u{fffd}e\u{fffd}"
        );
        assert_eq!(display("a\u{9b}b".as_bytes()), "a\u{fffd}b");
        assert_eq!(display(b"a\xff\xfeb"), "a\u{fffd}\u{fffd}b");
        // "exe.txt" that reads as "txt.exe", and other invisible characters.
        for c in [
            '\u{202e}', '\u{2066}', '\u{200f}', '\u{2028}', '\u{feff}', '\u{061c}',
        ] {
            let text = format!("a{c}b");
            assert_eq!(display(text.as_bytes()), "a\u{fffd}b", "{c:?}");
        }
        // Characters that show nothing, which make two names look the same.
        for c in [
            '\u{ad}',
            '\u{34f}',
            '\u{3164}',
            '\u{206a}',
            '\u{e0041}',
            '\u{1d173}',
        ] {
            let text = format!("a{c}b");
            assert_eq!(display(text.as_bytes()), "a\u{fffd}b", "{c:?}");
        }
        // Part of some emoji; replacing it would spoil harmless names.
        assert_eq!(display("\u{2764}\u{fe0f}".as_bytes()), "\u{2764}\u{fe0f}");
        let long = vec![b'x'; 5000];
        assert_eq!(display(&long).chars().count(), MAX_DISPLAY + 1);
    }

    #[test]
    fn only_single_components_are_plain_names() {
        for name in [
            &b"a"[..],
            b"a b",
            b".hidden",
            b"...",
            b"a\nb",
            b"\xff",
            b"-rf",
            b"~",
        ] {
            assert!(is_plain_name(name), "{name:?}");
        }
        for name in [
            &b""[..],
            b".",
            b"..",
            b"a/b",
            b"/",
            b"/etc",
            b"../x",
            b"a\0b",
        ] {
            assert!(!is_plain_name(name), "{name:?}");
        }
    }

    #[cfg(not(unix))]
    #[test]
    fn names_that_windows_cannot_take_are_refused() {
        for good in [
            "a b.txt", "cons.d", "console", "com10", "lpt", "nul-x", "a.b.c",
        ] {
            assert!(local_name(good.as_bytes()).is_some(), "{good}");
        }
        for bad in [
            "",
            ".",
            "..",
            "a/b",
            "a\\b",
            "c:x",
            "a:stream",
            "x<y",
            "x>y",
            "a\"b",
            "a|b",
            "a?",
            "a*",
            "a.",
            "a ",
            "...",
            "CON",
            "con",
            "nul.txt",
            "Aux.tar.gz",
            "PRN",
            "com1",
            "COM9.log",
            "lpt0",
            "COM\u{b9}",
            "conin$",
            "CONOUT$",
            "nul .txt",
        ] {
            assert!(local_name(bad.as_bytes()).is_none(), "{bad:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn local_names_are_single_components() {
        use std::os::unix::ffi::OsStrExt;
        let name = local_name(b"a b\xff.txt").expect("name");
        assert_eq!(name.as_bytes(), b"a b\xff.txt");
        for bad in [
            &b""[..],
            b".",
            b"..",
            b"../x",
            b"a/b",
            b"/etc/passwd",
            b"x\0",
        ] {
            assert_eq!(local_name(bad), None, "{bad:?}");
        }
        // With it, a joined path has exactly one more component.
        let path = std::path::Path::new("/target").join(local_name(b"...").expect("name"));
        assert_eq!(path.parent(), Some(std::path::Path::new("/target")));
    }

    #[test]
    fn part_names_are_hidden_bounded_and_distinct() {
        let part = part_name(b"backup.tar.gz", 0xabc);
        assert_eq!(part, b".backup.tar.gz.lotse-part-0000000000000abc");
        assert!(is_plain_name(&part));
        assert_ne!(part, part_name(b"backup.tar.gz", 0xabd));
        let long = vec![b'x'; 255];
        let part = part_name(&long, u64::MAX);
        assert_eq!(part.len(), 255);
        assert!(part.ends_with(b".lotse-part-ffffffffffffffff"));
        assert_eq!(part_name(b"", 1).len(), 29);
    }

    #[test]
    fn speed_is_measured_over_the_last_seconds() {
        use std::time::Duration;
        let mut speed = Speed::default();
        assert_eq!(speed.per_second(), None);
        speed.note(Duration::from_millis(0), 0);
        speed.note(Duration::from_millis(100), 1000);
        // Too little time to say anything.
        assert_eq!(speed.per_second(), None);
        speed.note(Duration::from_millis(1000), 10_000);
        assert_eq!(speed.per_second(), Some(10_000));
        // A fast start does not count for ever.
        for second in 2..=10 {
            speed.note(Duration::from_secs(second), 10_000 + (second - 1) * 100);
        }
        assert_eq!(speed.per_second(), Some(100));
        assert!(speed.marks.len() <= 5);
        // A pause shows as no speed, not as the old one.
        speed.note(Duration::from_secs(60), 10_900);
        speed.note(Duration::from_secs(61), 10_900);
        assert_eq!(speed.per_second(), Some(0));
    }

    #[test]
    fn kinds_come_from_the_type_bits_only() {
        assert_eq!(Kind::of_mode(Some(0o100_644)), Kind::File);
        assert_eq!(Kind::of_mode(Some(0o040_755)), Kind::Directory);
        assert_eq!(Kind::of_mode(Some(0o120_777)), Kind::Link);
        assert_eq!(Kind::of_mode(Some(0o010_644)), Kind::Other);
        assert_eq!(Kind::of_mode(Some(0o644)), Kind::Other);
        assert_eq!(Kind::of_mode(None), Kind::Other);
        // Bits above the known ones do not turn something into a file.
        assert_eq!(Kind::of_mode(Some(0o1_100_644)), Kind::File);
        assert_eq!(Kind::of_mode(Some(0o160_644)), Kind::Other);
    }

    #[test]
    fn sizes_are_short_and_in_steps_of_1024() {
        let cases = [
            (0, "0 B"),
            (4, "4 B"),
            (1023, "1023 B"),
            (1024, "1.0 K"),
            (2300, "2.2 K"),
            (10 * 1024 - 1, "10 K"),
            (35 * 1024 * 1024, "35 M"),
            (1024 * 1024 - 1, "1.0 M"),
            (2_254_857_830, "2.1 G"),
            (5 * (1 << 40), "5.0 T"),
            (u64::MAX, "16777216 T"),
        ];
        for (bytes, text) in cases {
            assert_eq!(size_text(bytes), text, "{bytes}");
        }
    }
}

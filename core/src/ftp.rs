// SPDX-License-Identifier: GPL-3.0-or-later
//! The FTP protocol as text: replies of the server, the answers to PASV and
//! EPSV, and directory listings. Everything here comes from the server and is
//! untrusted: lengths are limited, names stay bytes and are checked like those
//! of SFTP, and nothing the server says about addresses is used.

use crate::remote::{self, Attributes, Entry, Kind};

/// Longest line of a reply or a listing that is read.
pub const MAX_LINE: usize = 8192;
/// Longest reply, all lines together.
const MAX_REPLY: usize = 64 * 1024;
/// Most lines of a reply.
const MAX_REPLY_LINES: usize = 200;

/// A reply of the server: its code and its text, lines joined with "\n".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub code: u16,
    pub text: String,
    /// The bytes of the last line after the code, as sent: a folder in the
    /// answer to PWD need not be UTF-8.
    pub raw: Vec<u8>,
}

impl Reply {
    /// 1xx: more is to come.
    pub fn is_preliminary(&self) -> bool {
        (100..200).contains(&self.code)
    }

    /// 2xx.
    pub fn is_done(&self) -> bool {
        (200..300).contains(&self.code)
    }

    /// 3xx: the server wants the next command, such as PASS after USER.
    pub fn is_intermediate(&self) -> bool {
        (300..400).contains(&self.code)
    }

    /// The text of the server for the user: one line, printable, short.
    pub fn shown(&self) -> String {
        let first = self.text.lines().next().unwrap_or_default();
        let text = remote::display(first.as_bytes());
        let text: String = text.chars().take(200).collect();
        format!("{} {text}", self.code)
    }
}

/// What a reply cannot be read for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyError {
    /// Longer than this program reads.
    TooLong,
    /// Not a reply of FTP.
    Invalid,
}

/// Collects the bytes of the control connection into replies.
#[derive(Debug, Default)]
pub struct Replies {
    pending: Vec<u8>,
    /// The lines of a reply of several lines so far, and its code.
    open: Option<(u16, Vec<String>)>,
    size: usize,
}

fn code_of(line: &[u8]) -> Option<u16> {
    let digits = line.get(..3)?;
    if !digits.iter().all(u8::is_ascii_digit) || !(b'1'..=b'5').contains(&digits[0]) {
        return None;
    }
    std::str::from_utf8(digits).ok()?.parse().ok()
}

impl Replies {
    /// Adds what was read.
    pub fn push(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
    }

    /// Whether bytes were read that belong to no reply yet.
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty() || self.open.is_some()
    }

    /// The next complete reply, if there is one.
    pub fn take(&mut self) -> Result<Option<Reply>, ReplyError> {
        loop {
            let Some(end) = self.pending.iter().position(|b| *b == b'\n') else {
                if self.pending.len() > MAX_LINE {
                    return Err(ReplyError::TooLong);
                }
                return Ok(None);
            };
            let mut line: Vec<u8> = self.pending.drain(..=end).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            if line.len() > MAX_LINE {
                return Err(ReplyError::TooLong);
            }
            self.size += line.len();
            let text = String::from_utf8_lossy(&line).into_owned();
            match self.open.take() {
                None => {
                    let code = code_of(&line).ok_or(ReplyError::Invalid)?;
                    match line.get(3) {
                        Some(b'-') => {
                            self.open = Some((code, vec![text[4..].to_owned()]));
                        }
                        Some(b' ') | None => {
                            self.size = 0;
                            let text = text.get(4..).unwrap_or_default().to_owned();
                            let raw = line.get(4..).unwrap_or_default().to_vec();
                            return Ok(Some(Reply { code, text, raw }));
                        }
                        Some(_) => return Err(ReplyError::Invalid),
                    }
                }
                Some((code, mut lines)) => {
                    // The last line repeats the code with a space.
                    let last =
                        code_of(&line) == Some(code) && matches!(line.get(3), Some(b' ') | None);
                    if last {
                        lines.push(text.get(4..).unwrap_or_default().to_owned());
                        self.size = 0;
                        return Ok(Some(Reply {
                            code,
                            text: lines.join("\n"),
                            raw: line.get(4..).unwrap_or_default().to_vec(),
                        }));
                    }
                    lines.push(text);
                    if lines.len() > MAX_REPLY_LINES || self.size > MAX_REPLY {
                        return Err(ReplyError::TooLong);
                    }
                    self.open = Some((code, lines));
                }
            }
        }
    }
}

/// From the facts a server names after MLST in its FEAT reply, those it
/// sends now (marked with `*`) and unix.mode, for OPTS MLST; `None` where
/// unix.mode is sent already or not known.
pub fn facts_with_mode(offered: &str) -> Option<String> {
    let mut chosen = Vec::new();
    let mut mode = false;
    for fact in offered.split(';').map(str::trim).filter(|f| !f.is_empty()) {
        let (name, current) = match fact.strip_suffix('*') {
            Some(name) => (name, true),
            None => (fact, false),
        };
        if name.eq_ignore_ascii_case("unix.mode") {
            if current {
                return None;
            }
            mode = true;
            chosen.push(name);
        } else if current {
            chosen.push(name);
        }
    }
    mode.then(|| chosen.iter().map(|f| [*f, ";"].concat()).collect())
}

/// A command line. `None` if the argument could end the line or the command
/// early: a server's name with a line break would otherwise send a command of
/// the server's choice.
pub fn command(verb: &str, argument: Option<&[u8]>) -> Option<Vec<u8>> {
    // Never grown: the argument may be a password, and a copy left behind by
    // growing could not be wiped.
    let length = verb.len() + 1 + argument.map_or(0, <[u8]>::len) + 2;
    let mut line = Vec::with_capacity(length);
    line.extend_from_slice(verb.as_bytes());
    if let Some(argument) = argument {
        if argument.iter().any(|b| matches!(b, b'\r' | b'\n' | 0)) || argument.len() > MAX_LINE {
            return None;
        }
        line.push(b' ');
        line.extend_from_slice(argument);
    }
    line.extend_from_slice(b"\r\n");
    Some(line)
}

/// The port of an answer to EPSV: "Entering Extended Passive Mode (|||6446|)".
pub fn epsv_port(text: &str) -> Option<u16> {
    let start = text.find('(')?;
    let inner = &text[start + 1..];
    let inner = &inner[..inner.find(')')?];
    let delimiter = inner.chars().next()?;
    if !(33..=126).contains(&u32::from(delimiter)) {
        return None;
    }
    let parts: Vec<&str> = inner.split(delimiter).collect();
    match parts.as_slice() {
        ["", "", "", port, ""] => port.parse().ok().filter(|p| *p != 0),
        _ => None,
    }
}

/// The port of an answer to PASV: "Entering Passive Mode (h1,h2,h3,h4,p1,p2)".
/// The address in it is not used: the data connection goes to the host of the
/// control connection, so that a server cannot send it elsewhere.
pub fn pasv_port(text: &str) -> Option<u16> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let numbers: Vec<u8> = text[start..]
        .split(|c: char| !c.is_ascii_digit())
        .take(6)
        .map(|n| n.parse().ok())
        .collect::<Option<_>>()?;
    let [_, _, _, _, high, low] = numbers.as_slice() else {
        return None;
    };
    let port = (u16::from(*high) << 8) | u16::from(*low);
    (port != 0).then_some(port)
}

/// The folder of an answer to PWD: `257 "/a ""quoted"" name" is current`.
pub fn pwd_path(bytes: &[u8]) -> Option<Vec<u8>> {
    let start = bytes.iter().position(|b| *b == b'"')? + 1;
    let mut path = Vec::new();
    let mut i = start;
    loop {
        match (bytes.get(i), bytes.get(i + 1)) {
            (Some(b'"'), Some(b'"')) => {
                path.push(b'"');
                i += 2;
            }
            (Some(b'"'), _) => break,
            (Some(byte), _) => {
                path.push(*byte);
                i += 1;
            }
            (None, _) => return None,
        }
    }
    let usable = path.starts_with(b"/") && !path.contains(&0);
    usable.then_some(path)
}

/// Days since 1970 of a date, for times of listings.
fn days(year: i64, month: i64, day: i64) -> i64 {
    // From the algorithm "days from civil" by Howard Hinnant.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let of_era_day = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_era_day - 719_468
}

/// "YYYYMMDDHHMMSS[.sss]" of MLSD, in UTC.
fn mlsd_time(text: &str) -> Option<u32> {
    let digits = text.get(..14)?;
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let part = |range: std::ops::Range<usize>| digits[range].parse::<i64>().ok();
    let (year, month, day) = (part(0..4)?, part(4..6)?, part(6..8)?);
    let (hour, minute, second) = (part(8..10)?, part(10..12)?, part(12..14)?);
    let valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second < 61;
    if !valid {
        return None;
    }
    let seconds = days(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    u32::try_from(seconds).ok()
}

/// The time for MFMT, in the notation of MLSD.
pub fn mlsd_time_text(seconds: u32) -> String {
    let seconds = i64::from(seconds);
    let (days_since, rest) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    // The inverse of `days`, "civil from days" by Howard Hinnant.
    let z = days_since + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z - era * 146_097;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}{:02}{:02}{:02}",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// The facts of an answer to MLST, "type=file;size=12; /full/path", without
/// the name, which is the path that was asked for.
pub fn mlst_attributes(line: &[u8]) -> Option<Attributes> {
    let space = line.iter().position(|b| *b == b' ')?;
    // A folder calls itself "cdir" here.
    let facts = String::from_utf8_lossy(&line[..space])
        .to_ascii_lowercase()
        .replace("type=cdir", "type=dir")
        .replace("type=pdir", "type=dir");
    mlsd_entry(format!("{facts} x").as_bytes()).map(|entry| entry.attributes)
}

/// One line of MLSD: "type=file;size=12;modify=20240101120000; name". The
/// entries of the folder itself and of its parent are left out, and so is
/// every name that is not one plain component.
pub fn mlsd_entry(line: &[u8]) -> Option<Entry> {
    let space = line.iter().position(|b| *b == b' ')?;
    let (facts, name) = (&line[..space], &line[space + 1..]);
    if !remote::is_plain_name(name) {
        return None;
    }
    let facts = String::from_utf8_lossy(facts);
    let mut attributes = Attributes {
        kind: Kind::Other,
        size: None,
        modified: None,
        mode: None,
    };
    for fact in facts.split(';').filter(|f| !f.is_empty()) {
        let (key, value) = fact.split_once('=')?;
        match key.to_ascii_lowercase().as_str() {
            "type" => {
                attributes.kind = match value.to_ascii_lowercase().as_str() {
                    "file" => Kind::File,
                    "dir" => Kind::Directory,
                    "cdir" | "pdir" => return None,
                    "os.unix=symlink" | "os.unix=slink" => Kind::Link,
                    _ => Kind::Other,
                }
            }
            "size" => attributes.size = value.parse().ok(),
            "modify" => attributes.modified = mlsd_time(value),
            "unix.mode" => {
                // Octal, by some servers written as "0o644".
                let digits = value.strip_prefix("0o").unwrap_or(value);
                attributes.mode = u32::from_str_radix(digits, 8).ok().filter(|m| *m <= 0o7777)
            }
            _ => {}
        }
    }
    // A type such as "OS.unix=symlink:/target" is split at its "=" above.
    if attributes.kind == Kind::Other {
        let lower = facts.to_ascii_lowercase();
        if lower.contains("type=os.unix=symlink") || lower.contains("type=os.unix=slink") {
            attributes.kind = Kind::Link;
        }
    }
    Some(Entry {
        name: name.to_vec(),
        attributes,
    })
}

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

/// One line of LIST in the form of `ls -l`, which most servers send:
/// "drwxr-xr-x 2 user group 4096 Jan  1 12:00 name". The time of a line
/// without a year is left out, because its year is a guess. A link loses its
/// target: "name -> target" is the name "name".
pub fn list_entry(line: &[u8]) -> Option<Entry> {
    let mut fields = Vec::new();
    let mut rest = line;
    // Eight fields before the name; the name may contain spaces.
    while fields.len() < 8 {
        let start = rest.iter().position(|b| *b != b' ')?;
        rest = &rest[start..];
        let end = rest.iter().position(|b| *b == b' ').unwrap_or(rest.len());
        fields.push(&rest[..end]);
        rest = &rest[end..];
    }
    let name = rest.strip_prefix(b" ")?;
    let mode = fields[0];
    let kind = match mode.first()? {
        b'-' => Kind::File,
        b'd' => Kind::Directory,
        b'l' => Kind::Link,
        _ => Kind::Other,
    };
    if mode.len() < 10 {
        return None;
    }
    let name = if kind == Kind::Link {
        let arrow = name.windows(4).position(|w| w == b" -> ");
        arrow.map_or(name, |at| &name[..at])
    } else {
        name
    };
    if !remote::is_plain_name(name) {
        return None;
    }
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let size = text(fields[4]).parse().ok();
    let month = MONTHS
        .iter()
        .position(|m| text(fields[5]).to_ascii_lowercase() == *m)?;
    let day: i64 = text(fields[6])
        .parse()
        .ok()
        .filter(|d| (1..=31).contains(d))?;
    let year = text(fields[7]).parse::<i64>().ok();
    // Any other number is not a year, and could overflow the calculation.
    let year = year.filter(|year| (1970..=9999).contains(year));
    let modified = year.and_then(|year| {
        let month = i64::try_from(month).ok()? + 1;
        u32::try_from(days(year, month, day) * 86_400).ok()
    });
    let mut permissions = 0;
    for (index, byte) in mode[1..10].iter().enumerate() {
        // S and T: set-id or sticky, but not executable; l: a lock.
        if !matches!(byte, b'-' | b'S' | b'T' | b'l') {
            permissions |= 1 << (8 - index);
        }
    }
    Some(Entry {
        name: name.to_vec(),
        attributes: Attributes {
            kind,
            size,
            modified,
            mode: Some(permissions),
        },
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn unix_mode_is_asked_for_only_where_it_is_offered_and_not_sent() {
        assert_eq!(
            super::facts_with_mode("type*;perm*;size*;modify*;unix.mode;unix.uid;").as_deref(),
            Some("type;perm;size;modify;unix.mode;")
        );
        assert_eq!(super::facts_with_mode("type*;size*;UNIX.mode*;"), None);
        assert_eq!(super::facts_with_mode("type*;size*;modify*;"), None);
        let entry = super::mlsd_entry(b"type=file;unix.mode=0o640; a").expect("entry");
        assert_eq!(entry.attributes.mode, Some(0o640));
    }

    use super::*;

    fn reply(code: u16, text: &str) -> Reply {
        Reply {
            code,
            text: text.to_owned(),
            raw: text.lines().last().unwrap_or_default().as_bytes().to_vec(),
        }
    }

    #[test]
    fn replies_of_one_and_of_several_lines() {
        let mut replies = Replies::default();
        replies.push(b"220 Welcome\r\n230-Hello\r\n there\r\n230-more\r\n230 done\r\n33");
        assert_eq!(replies.take(), Ok(Some(reply(220, "Welcome"))));
        assert_eq!(
            replies.take(),
            Ok(Some(reply(230, "Hello\n there\n230-more\ndone")))
        );
        assert_eq!(replies.take(), Ok(None));
        replies.push(b"1 Need password\n");
        assert_eq!(replies.take(), Ok(Some(reply(331, "Need password"))));
        assert!(reply(331, "").is_intermediate() && reply(150, "").is_preliminary());
        assert!(reply(226, "").is_done() && !reply(550, "").is_done());
        let mut replies = Replies::default();
        replies.push(b"hello\r\n");
        assert_eq!(replies.take(), Err(ReplyError::Invalid));
        let mut replies = Replies::default();
        replies.push(b"600 no\r\n");
        assert_eq!(replies.take(), Err(ReplyError::Invalid));
        let mut replies = Replies::default();
        replies.push(&vec![b'2'; MAX_LINE + 1]);
        assert_eq!(replies.take(), Err(ReplyError::TooLong));
        let mut replies = Replies::default();
        replies.push(b"220-a\r\n");
        for _ in 0..MAX_REPLY_LINES {
            replies.push(b"x\r\n");
        }
        assert_eq!(replies.take(), Err(ReplyError::TooLong));
        // What the user sees is one printable line.
        let shown = reply(550, "No \u{1b}[31mway\nsecond").shown();
        assert!(
            !shown.contains('\u{1b}') && !shown.contains("second"),
            "{shown}"
        );
        assert!(shown.starts_with("550 No "));
    }

    #[test]
    fn commands_cannot_be_ended_by_a_name() {
        assert_eq!(command("PWD", None).as_deref(), Some(&b"PWD\r\n"[..]));
        assert_eq!(
            command("RETR", Some(b"/a b")).as_deref(),
            Some(&b"RETR /a b\r\n"[..])
        );
        for bad in [&b"a\r\nDELE x"[..], b"a\nb", b"a\0"] {
            assert_eq!(command("RETR", Some(bad)), None);
        }
    }

    #[test]
    fn passive_ports_and_folders() {
        assert_eq!(
            epsv_port("Entering Extended Passive Mode (|||6446|)"),
            Some(6446)
        );
        assert_eq!(epsv_port("ok (!!!21!)"), Some(21));
        for bad in ["(|||0|)", "(||1.2.3.4|5|)", "(|||x|)", "no", "(|||99999|)"] {
            assert_eq!(epsv_port(bad), None, "{bad}");
        }
        assert_eq!(
            pasv_port("Entering Passive Mode (192,168,1,2,19,137)."),
            Some(19 * 256 + 137)
        );
        assert_eq!(pasv_port("Entering Passive Mode 10,0,0,1,0,21"), Some(21));
        for bad in ["(1,2,3,4,0,0)", "(1,2,3,4,300,1)", "(1,2,3)", ""] {
            assert_eq!(pasv_port(bad), None, "{bad}");
        }
        assert_eq!(
            pwd_path(b"\"/a \"\"b\"\"\" is current").as_deref(),
            Some(&b"/a \"b\""[..])
        );
        assert_eq!(pwd_path(b"\"relative\""), None);
        assert_eq!(pwd_path(b"\"/open"), None);
        assert_eq!(pwd_path(b"none"), None);
        // Not UTF-8: the bytes as the server has them.
        let mut replies = Replies::default();
        replies.push(b"257 \"/caf\xe9\" is current\r\n");
        let reply = replies.take().expect("read").expect("reply");
        assert_eq!(pwd_path(&reply.raw).as_deref(), Some(&b"/caf\xe9"[..]));
    }

    #[test]
    fn times_go_both_ways_and_single_entries() {
        for seconds in [0, 1_709_210_096, 951_782_400, 4_102_444_799] {
            let text = mlsd_time_text(seconds);
            assert_eq!(mlsd_time(&text), Some(seconds), "{text}");
        }
        assert_eq!(mlsd_time_text(1_709_210_096), "20240229123456");
        let file = mlst_attributes(b"type=file;size=7; /a b/c").expect("file");
        assert_eq!((file.kind, file.size), (Kind::File, Some(7)));
        let own = mlst_attributes(b"Type=cdir;modify=19700101000001; /a").expect("folder");
        assert_eq!((own.kind, own.modified), (Kind::Directory, Some(1)));
        assert_eq!(mlst_attributes(b"nothing"), None);
        let mut replies = Replies::default();
        assert!(!replies.has_pending());
        replies.push(b"234 go\r\nx");
        assert!(replies.take().is_ok());
        assert!(replies.has_pending());
    }

    #[test]
    fn listings_in_both_forms() {
        let entry = mlsd_entry(b"type=file;size=12;modify=20240229123456;UNIX.mode=0644; a b.txt")
            .expect("file");
        assert_eq!(entry.name, b"a b.txt");
        assert_eq!(entry.attributes.kind, Kind::File);
        assert_eq!(entry.attributes.size, Some(12));
        assert_eq!(entry.attributes.modified, Some(1_709_210_096));
        assert_eq!(entry.attributes.mode, Some(0o644));
        let dir = mlsd_entry(b"Type=dir;Modify=19700101000000; sub").expect("dir");
        assert_eq!(dir.attributes.kind, Kind::Directory);
        assert_eq!(dir.attributes.modified, Some(0));
        let link = mlsd_entry(b"type=OS.unix=symlink;size=4; ln").expect("link");
        assert_eq!(link.attributes.kind, Kind::Link);
        for left_out in [
            &b"type=cdir; ."[..],
            b"type=pdir; ..",
            b"type=file; ../x",
            b"type=file; a/b",
            b"type=file; ..",
            b"no space",
            b"type=file;broken; x",
        ] {
            assert_eq!(
                mlsd_entry(left_out),
                None,
                "{}",
                String::from_utf8_lossy(left_out)
            );
        }
        let bad_time = mlsd_entry(b"type=file;modify=20241340000000; x").expect("file");
        assert_eq!(bad_time.attributes.modified, None);

        let entry =
            list_entry(b"-rw-r--r--   1 me  staff  1234 Feb 29  2024 two  spaces").expect("file");
        assert_eq!(entry.name, b"two  spaces");
        assert_eq!(entry.attributes.size, Some(1234));
        assert_eq!(entry.attributes.modified, Some(1_709_164_800));
        assert_eq!(entry.attributes.mode, Some(0o644));
        let recent = list_entry(b"drwxr-x---  2 me me 4096 Jan  1 12:00 dir").expect("dir");
        assert_eq!(recent.attributes.kind, Kind::Directory);
        assert_eq!(recent.attributes.modified, None);
        assert_eq!(recent.attributes.mode, Some(0o750));
        let link = list_entry(b"lrwxrwxrwx 1 me me 7 Jan 1 2020 ln -> /etc/x").expect("link");
        assert_eq!(
            (link.name.as_slice(), link.attributes.kind),
            (&b"ln"[..], Kind::Link)
        );
        // A hostile year is no year, and no overflow.
        for year in [
            "9000000000000000000",
            "-9000000000000000000",
            "1969",
            "10000",
        ] {
            let line = format!("-rwSr-sr-T 1 a b 1 Jan 1 {year} x");
            let entry = list_entry(line.as_bytes()).expect("entry");
            assert_eq!(entry.attributes.modified, None, "{year}");
            assert_eq!(entry.attributes.mode, Some(0o654), "{year}");
        }
        let entry = list_entry(b"-rw-r--r-- 1 a b 1 Jan 1 9999 x").expect("entry");
        assert!(entry.attributes.modified.is_none_or(|t| t > 0));
        // The password goes into a line that is never grown.
        let line = command("PASS", Some(b"a long secret of many bytes")).expect("line");
        assert_eq!(line.capacity(), line.len());
        assert_eq!(line, b"PASS a long secret of many bytes\r\n");
        for left_out in [
            &b"total 12"[..],
            b"drwxr-xr-x 2 me me 4096 Jan 1 2020 ..",
            b"-rw-r--r-- 1 me me 1 Jan 1 2020 a/b",
            b"-rw-r--r-- 1 me me 1 Foo 1 2020 x",
            b"-rw 1 me me 1 Jan 1 2020 x",
        ] {
            assert_eq!(
                list_entry(left_out),
                None,
                "{}",
                String::from_utf8_lossy(left_out)
            );
        }
    }
}

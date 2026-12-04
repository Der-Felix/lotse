// SPDX-License-Identifier: GPL-3.0-or-later
//! Questions of ssh that Lotse answers for connections without a terminal
//! (SSH_ASKPASS): what such a question is, what of its text is shown, and how
//! the helper and the program talk over their socket.
//!
//! The text of a question comes from ssh, and with some ways of logging in
//! from the server: it is never read as markup, loses its control
//! characters and is cut to a length. The answer is never written anywhere
//! but into the socket.

use crate::i18n::gettext;

/// The longest question that is read; the rest is not.
pub const MAX_REQUEST: usize = 16 * 1024;
/// The longest text of a question that is shown.
pub const MAX_PROMPT: usize = 2000;
/// The most lines of a question that are shown.
pub const MAX_LINES: usize = 30;
/// The longest answer: as for a passphrase of ssh-keygen.
pub const MAX_ANSWER: usize = 4096;

/// The first line of a request; another one is not answered.
pub const MAGIC: &str = "LOTSE-ASKPASS 1";

/// What ssh asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
    /// A password, a passphrase or a code: typed, not shown.
    Secret,
    /// Whether a host whose key is not known yet may be trusted, with its
    /// fingerprint. The answer is "yes" or "no"; no is the default.
    HostKey { fingerprint: String },
    /// Yes or no, without text (SSH_ASKPASS_PROMPT=confirm).
    Confirm,
    /// Only a notice; nothing is answered (SSH_ASKPASS_PROMPT=none).
    Notice,
}

/// The text of a question as it may be shown: lines without control
/// characters, not too many and not too long. Never markup.
pub fn clean(text: &str) -> String {
    // Every break of a line counts against the lines.
    let text = text
        .replace("\r\n", "\n")
        .replace(['\u{2028}', '\u{2029}'], "\n");
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            line.chars()
                .map(|c| if c == '\t' { ' ' } else { c })
                .filter(|c| !c.is_control() && !is_invisible(*c))
                .collect::<String>()
        })
        .collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    let cut = lines.len() > MAX_LINES;
    lines.truncate(MAX_LINES);
    let mut shown = lines.join("\n");
    let long = shown.chars().count() > MAX_PROMPT;
    if long {
        shown = shown.chars().take(MAX_PROMPT).collect();
    }
    if cut || long {
        shown.push('\u{2026}');
    }
    shown
}

/// Characters that change the direction or hide text: a server could turn
/// what is shown around with them.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00ad}'
            | '\u{061c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{e0001}'..='\u{e007f}'
    )
}

/// The fingerprint in the question about an unknown host, as ssh writes it
/// ("SHA256:..." or "MD5:...").
pub fn fingerprint(text: &str) -> Option<String> {
    text.split_whitespace()
        .map(|word| word.trim_end_matches(['.', ',', ')']))
        .find(|word| {
            (word.starts_with("SHA256:") || word.starts_with("MD5:"))
                && word.len() > 8
                && word
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+/=:".contains(c))
        })
        .map(str::to_owned)
}

/// What a question is, from its text and the hint of ssh.
pub fn question(text: &str, hint: &str) -> Question {
    match hint {
        "confirm" => return Question::Confirm,
        "none" => return Question::Notice,
        _ => {}
    }
    let host_key =
        text.contains("authenticity of host") || text.contains("continue connecting (yes/no");
    match fingerprint(text).filter(|_| host_key) {
        Some(fingerprint) => Question::HostKey { fingerprint },
        None => Question::Secret,
    }
}

/// A request as the helper sends it: the hint of ssh, the host that the
/// asking ssh connects to, and the question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub hint: String,
    pub host: String,
    pub text: String,
}

impl Request {
    pub fn encode(&self) -> Vec<u8> {
        let line = |text: &str| text.replace(['\n', '\r'], " ");
        let mut bytes =
            format!("{MAGIC}\n{}\n{}\n", line(&self.hint), line(&self.host)).into_bytes();
        bytes.extend_from_slice(self.text.as_bytes());
        bytes.truncate(MAX_REQUEST);
        bytes
    }

    /// `None` for what no helper of this program sent.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let bytes = &bytes[..bytes.len().min(MAX_REQUEST)];
        let text = String::from_utf8_lossy(bytes);
        let mut parts = text.splitn(4, '\n');
        if parts.next()? != MAGIC {
            return None;
        }
        let hint = parts.next()?.to_owned();
        let host = parts.next()?.to_owned();
        let text = parts.next().unwrap_or_default().to_owned();
        Some(Self { hint, host, text })
    }
}

/// The first byte of an answer: what follows is the answer.
pub const YES: u8 = b'y';
/// The first byte of an answer: the question was cancelled.
pub const NO: u8 = b'n';

/// For which station of a way the asking ssh connects: the host that the
/// helper found in its arguments, compared with the stations (jump hosts
/// first, the session last). `None` if it is none of them.
pub fn station_of(host: &str, stations: &[String]) -> Option<usize> {
    let host = host.strip_prefix("ssh://").unwrap_or(host);
    stations.iter().position(|station| station == host)
}

/// For people: the station that a question is about.
pub fn station_text(at: Option<usize>, host: &str, stations: &[String]) -> String {
    let printable = |text: &str| clean(text).replace('\n', " ");
    match at {
        Some(at) if at + 1 == stations.len() => {
            gettext("the server {name}").replace("{name}", &printable(&stations[at]))
        }
        Some(at) => gettext("jump host {number} of {count} ({name})")
            .replace("{number}", &(at + 1).to_string())
            .replace("{count}", &(stations.len() - 1).to_string())
            .replace("{name}", &printable(&stations[at])),
        None => printable(host),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_are_shown_as_plain_short_text() {
        assert_eq!(clean("me@host's password: "), "me@host's password: ");
        // Escapes of the terminal, other control characters and the marks
        // that turn the text around are gone; markup stays text.
        assert_eq!(
            clean("\u{1b}[31mPass\u{7}word\u{202e}:\r\n<b>x</b>\t1\n\n"),
            "[31mPassword:\n<b>x</b> 1"
        );
        let long = "a".repeat(MAX_PROMPT + 10);
        assert_eq!(clean(&long).chars().count(), MAX_PROMPT + 1);
        let many = "line\n".repeat(MAX_LINES + 5);
        assert_eq!(clean(&many).lines().count(), MAX_LINES);
        assert!(clean(&many).ends_with('\u{2026}'));
        // Separators of lines and paragraphs are lines too.
        let separated = "line\u{2028}".repeat(MAX_LINES + 5);
        assert_eq!(clean(&separated).lines().count(), MAX_LINES);
        assert_eq!(clean("a\u{2029}b"), "a\nb");
        // Marks that are not seen are gone.
        assert_eq!(
            clean("p\u{061c}a\u{180e}s\u{2060}s\u{2064}\u{ad}\u{206a}\u{fffa}\u{e0041}:"),
            "pass:"
        );
    }

    #[test]
    fn the_kind_of_question_is_told_apart() {
        let unknown = "The authenticity of host '[127.0.0.1]:3391 ([127.0.0.1]:3391)' can't be established.\nED25519 key fingerprint is SHA256:dGhpcyBpcyBhIHRlc3Qgb2YgbG90c2UgYW5k/MS4.\nThis key is not known by any other names.\nAre you sure you want to continue connecting (yes/no/[fingerprint])? ";
        assert_eq!(
            question(unknown, ""),
            Question::HostKey {
                fingerprint: "SHA256:dGhpcyBpcyBhIHRlc3Qgb2YgbG90c2UgYW5k/MS4".into()
            }
        );
        assert_eq!(
            question("Enter passphrase for key '/k': ", ""),
            Question::Secret
        );
        // A server cannot make a question about a password look like one
        // about a host key without the words of ssh and a fingerprint.
        assert_eq!(question("Password (SHA256:abc):", ""), Question::Secret);
        assert_eq!(question("Allow?", "confirm"), Question::Confirm);
        assert_eq!(question("Touch the key", "none"), Question::Notice);
    }

    #[test]
    fn requests_go_through_the_socket_unchanged() {
        let request = Request {
            hint: "confirm".into(),
            host: "ssh://me@j1:22".into(),
            text: "Line one\nline two: ".into(),
        };
        assert_eq!(Request::decode(&request.encode()), Some(request));
        assert_eq!(Request::decode(b"GET / HTTP/1.0\n\n"), None);
        let odd = Request {
            hint: "a\nb".into(),
            host: "h\r".into(),
            text: String::new(),
        };
        let decoded = Request::decode(&odd.encode()).expect("request");
        assert_eq!(
            (decoded.hint.as_str(), decoded.host.as_str()),
            ("a b", "h ")
        );
    }

    #[test]
    fn the_station_is_named() {
        let stations = ["c1".to_owned(), "me@c2:2222".to_owned(), "db".to_owned()];
        assert_eq!(station_of("c1", &stations), Some(0));
        assert_eq!(station_of("ssh://me@c2:2222", &stations), Some(1));
        assert_eq!(station_of("db", &stations), Some(2));
        assert_eq!(station_of("other", &stations), None);
        assert_eq!(station_text(Some(2), "db", &stations), "the server db");
        assert_eq!(
            station_text(Some(1), "x", &stations),
            "jump host 2 of 2 (me@c2:2222)"
        );
        assert_eq!(station_text(None, "evil\u{1b}[2J", &stations), "evil[2J");
    }
}

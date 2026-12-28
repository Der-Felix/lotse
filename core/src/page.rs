// SPDX-License-Identifier: GPL-3.0-or-later
//! A page of HTML with the exported sessions (decision 294): a nested list
//! of folders and sessions to read in a browser, with no script and no file
//! besides it; per SSH and RDP session a link `mobaxterm:` where wanted;
//! and the exported file of Lotse itself, escaped in a hidden `<pre>`, from
//! which an import takes the sessions without loss.

use crate::i18n::gettext;
use crate::store::{Kind, NewSession};

/// The element that holds the file of Lotse.
const DATA_START: &str = "<pre id=\"lotse-sessions\" hidden>";
const DATA_END: &str = "</pre>";

/// Text for HTML, in an element or an attribute in double or single quotes.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            '\'' => out += "&#39;",
            c => out.push(c),
        }
    }
    out
}

/// What the page holds beyond the file of Lotse.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    pub text: String,
    /// Sessions of SSH and RDP without a link, with the reason.
    pub without_link: Vec<(String, String)>,
    /// What the link of a session lacks that the session has here.
    pub link_notes: Vec<(String, String)>,
    /// The number of links for MobaXterm.
    pub links: usize,
}

/// The page for these sessions and folders; `data` is the exported file of
/// Lotse for the same sessions.
pub fn write(data: &str, sessions: &[NewSession], folders: &[Vec<String>], links: bool) -> Written {
    let mut written = Written::default();
    // Every folder, with those above it, in the order given.
    let mut paths: Vec<Vec<String>> = Vec::new();
    let mut add = |path: &[String]| {
        for depth in 1..=path.len() {
            let wanted = path[..depth].to_vec();
            if !paths.contains(&wanted) {
                paths.push(wanted);
            }
        }
    };
    for path in folders {
        add(path);
    }
    let folder_of = |session: &NewSession| -> Vec<String> {
        crate::sessions::split_path(&session.folder)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    for session in sessions {
        add(&folder_of(session));
    }
    // The line of each session, and its link where it gets one.
    let mut items: Vec<(Vec<String>, String)> = Vec::new();
    for session in sessions {
        let mut link = None;
        if links && matches!(session.kind, Kind::Ssh | Kind::Rdp) {
            let made = crate::mobaxterm::line_of(session).and_then(|(line, notes)| {
                crate::mobaxterm::link_of(&line).map(|link| (link, notes))
            });
            match made {
                Ok((found, notes)) => {
                    link = Some(found);
                    let name = session.shown_name();
                    written
                        .link_notes
                        .extend(notes.into_iter().map(|what| (name.to_owned(), what)));
                }
                Err(reason) => written
                    .without_link
                    .push((session.shown_name().to_owned(), reason)),
            }
        }
        written.links += usize::from(link.is_some());
        items.push((folder_of(session), item(session, link.as_deref())));
    }
    let title = escape(&gettext("Sessions of Lotse"));
    let mut body = String::new();
    list(&mut body, &[], &paths, &items, 0);
    let note = if written.links > 0 {
        gettext(
            "No passwords and no keys are on this page. A link starts the session in MobaXterm, with its command, if MobaXterm is installed.",
        )
    } else {
        gettext("No passwords and no keys are on this page.")
    };
    written.text = format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"generator\" content=\"Lotse {version}\">\n<title>{title}</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n<h1>{title}</h1>\n<p class=\"note\">{note}</p>\n{body}{DATA_START}{data}{DATA_END}\n</body>\n</html>\n",
        version = escape(env!("CARGO_PKG_VERSION")),
        note = escape(&note),
        data = escape(data),
    );
    written
}

/// The look of DESIGN.md: window ground, text and secondary text, the
/// colors of the kinds.
const STYLE: &str = "body { background: #1b1e24; color: #d7dae0; font: 13px system-ui, sans-serif; margin: 24px; }
h1 { font-size: 18px; margin: 0 0 8px; }
.note { color: #9aa3b2; margin: 0 0 16px; }
ul { list-style: none; margin: 0; padding-left: 18px; }
body > ul { padding-left: 0; }
li { padding: 3px 6px; border-radius: 4px; }
.folder > .name { font-weight: bold; }
.kind { display: inline-block; min-width: 46px; font-size: 11px; font-weight: bold; color: #fff; text-align: center; border-radius: 3px; padding: 0 4px; margin-right: 6px; }
.ssh { background: #1f7fa8; } .sftp { background: #178a8a; } .ftp, .ftps { background: #b7791f; }
.rdp { background: #c2611f; } .vnc { background: #7c4dbf; } .telnet { background: #5b6573; } .serial { background: #3b8f52; }
.target, .comment { color: #9aa3b2; margin-left: 8px; }
a { color: #4fb3d9; }
";

/// One session: kind, name (a link where it has one), where it goes and its
/// comment.
fn item(session: &NewSession, link: Option<&str>) -> String {
    let kind = crate::exchange::kind_name(session.kind);
    let name = escape(session.shown_name());
    let name = match link {
        Some(link) => format!("<a href=\"{}\">{name}</a>", escape(link)),
        None => format!("<span class=\"name\">{name}</span>"),
    };
    let mut target = session.host.clone();
    if !session.user.is_empty() {
        target = format!("{}@{target}", session.user);
    }
    if !session.port.is_empty() {
        target = format!("{target}:{}", session.port);
    }
    let mut line = format!(
        "<li class=\"session\"><span class=\"kind {kind}\">{}</span>{name}",
        kind.to_ascii_uppercase()
    );
    if !target.is_empty() {
        line += &format!("<span class=\"target\">{}</span>", escape(&target));
    }
    let comment = session.extras.comment.trim();
    if !comment.is_empty() {
        line += &format!("<span class=\"comment\">{}</span>", escape(comment));
    }
    line + "</li>\n"
}

/// The folders below `path` and its sessions, as a list.
fn list(
    out: &mut String,
    path: &[String],
    paths: &[Vec<String>],
    items: &[(Vec<String>, String)],
    depth: usize,
) {
    let below: Vec<&Vec<String>> = paths
        .iter()
        .filter(|p| p.len() == path.len() + 1 && p.starts_with(path))
        .collect();
    let here: Vec<&String> = items
        .iter()
        .filter(|(p, _)| p == path)
        .map(|(_, i)| i)
        .collect();
    if below.is_empty() && here.is_empty() {
        return;
    }
    out.push_str("<ul>\n");
    for folder in below {
        let name = escape(folder.last().map(String::as_str).unwrap_or_default());
        out.push_str(&format!(
            "<li class=\"folder\"><span class=\"name\">{name}</span>\n"
        ));
        if depth < crate::sessions::MAX_DEPTH {
            list(out, folder, paths, items, depth + 1);
        }
        out.push_str("</li>\n");
    }
    for item in here {
        out.push_str(item);
    }
    out.push_str("</ul>\n");
}

/// The file of Lotse on a page, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Data {
    pub file: String,
    /// The element that holds it, from `<pre` to `</pre>`, in bytes.
    pub from: usize,
    pub to: usize,
    /// Where the file itself starts.
    pub start: usize,
}

/// The file of Lotse that a page holds, if it holds one. The element is
/// found by its id, so that a page saved again by a browser (which writes
/// `hidden=""`, or other quotes) is still read. `Err` for one that is cut
/// off, and for a page that Lotse wrote whose file is not found.
pub fn data(text: &str) -> Option<Result<Data, String>> {
    let lower = text.to_ascii_lowercase();
    let cut = || Err(gettext("The sessions of Lotse on the page are cut off."));
    // Only start tags `<pre ...>`: values on the page never hold a `<` of
    // their own, so a text that reads like the id is not taken for it.
    let ids = [
        "id=\"lotse-sessions\"",
        "id='lotse-sessions'",
        "id=lotse-sessions",
    ];
    let mut found = None;
    // The end of the tag read last: a `<pre` inside it is no tag of its
    // own, and each part of the text is searched once.
    let mut next = 0;
    for (from, _) in lower.match_indices("<pre") {
        if from < next {
            continue;
        }
        let after = lower[from + 4..].chars().next();
        if !after.is_some_and(|c| c.is_ascii_whitespace() || c == '>') {
            continue;
        }
        let Some(start) = lower[from..].find('>').map(|end| from + end + 1) else {
            return Some(cut());
        };
        next = start;
        let tag = &lower[from..start - 1];
        if tag.split_ascii_whitespace().any(|part| ids.contains(&part)) {
            found = Some((from, start));
            break;
        }
    }
    let Some((from, start)) = found else {
        let ours = lower.contains("<meta name=\"generator\" content=\"lotse");
        return ours.then(|| {
            Err(gettext(
                "The page was written by Lotse, but its sessions of Lotse are not on it.",
            ))
        });
    };
    let Some(end) = lower[start..].find(DATA_END).map(|end| start + end) else {
        return Some(cut());
    };
    Some(Ok(Data {
        file: crate::mobaxterm::unescape_html(&text[start..end]),
        from,
        to: end + DATA_END.len(),
        start,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_is_escaped_and_read_back() {
        let tricky = "a<b>&'\"c &amp; </pre>";
        assert_eq!(
            escape(tricky),
            "a&lt;b&gt;&amp;&#39;&quot;c &amp;amp; &lt;/pre&gt;"
        );
        assert_eq!(crate::mobaxterm::unescape_html(&escape(tricky)), tricky);
        let session = NewSession {
            kind: Kind::Rdp,
            name: "Desk <1> & 'two' \"three\"".into(),
            host: "desk.example.org".into(),
            folder: "A&B/<C>".into(),
            extras: crate::extras::Extras {
                comment: tricky.into(),
                ..crate::extras::Extras::default()
            },
            ..NewSession::default()
        };
        let file = format!(
            "name = \"{}\"\n# {tricky}\n",
            session.name.replace('"', "\\\"")
        );
        let page = write(&file, std::slice::from_ref(&session), &[], false);
        for raw in [
            "<1>",
            "<b>",
            "'two'",
            "\"three\"",
            "<C>",
            "&B",
            "</pre>\n# ",
        ] {
            assert!(!page.text.contains(raw), "{raw}: {}", page.text);
        }
        assert!(page.text.contains("A&amp;B"), "{}", page.text);
        let found = data(&page.text).expect("data").expect("whole");
        assert_eq!(found.file, file);
        // Saved again by a browser, the element looks otherwise.
        let saved = page
            .text
            .replace(DATA_START, "<PRE hidden=\"\" ID='lotse-sessions'>");
        assert_eq!(data(&saved).expect("data").expect("whole").file, file);
        // A value that reads like the id is not taken for it.
        let mut odd = session.clone();
        odd.extras.comment = "see id=lotse-sessions <pre id=lotse-sessions>".into();
        odd.name = "id='lotse-sessions'".into();
        let odd_page = write(&file, &[odd], &[], false);
        let read = data(&odd_page.text).expect("data").expect("whole");
        assert_eq!(read.file, file);
        // Many tags in one are read in linear time.
        let crafted = format!("{}>{}", "<pre ".repeat(400_000), page.text);
        let clock = std::time::Instant::now();
        assert_eq!(data(&crafted).expect("data").expect("whole").file, file);
        assert!(clock.elapsed() < std::time::Duration::from_secs(2));
        // Without it, a page of Lotse says so.
        let gone = page.text.replace(DATA_START, "<pre>");
        assert!(matches!(data(&gone), Some(Err(_))));
        assert!(!page.text.contains("mobaxterm:"));
        assert!(!page.text.contains("<script"));
        assert!(page.text.contains(&format!(
            "<meta name=\"generator\" content=\"Lotse {}\">",
            env!("CARGO_PKG_VERSION")
        )));
        // Cut off, it is not read.
        let cut = &page.text[..page.text.find("</pre>").expect("end")];
        assert!(matches!(data(cut), Some(Err(_))));
        assert_eq!(data("<html></html>"), None);
    }
}

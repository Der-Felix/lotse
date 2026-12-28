// SPDX-License-Identifier: GPL-3.0-or-later
//! The documentation and the small helps of the dialogs: the pages open in
//! the browser, from the copy installed with Lotse if there is one, else
//! from the website; a "?" in a dialog opens the page about it, an "i"
//! next to a setting says in a sentence or two what it does, and a dialog
//! begins with a sentence about what it is for.

use std::path::Path;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::i18n::gettext;
use crate::platform;

/// The website, which has the same pages.
pub const SITE: &str = "https://der-felix.github.io/lotse/";

/// A page of the documentation (docs/site/pages.txt), and a heading on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Topic {
    pub page: &'static str,
    pub anchor: Option<&'static str>,
}

const fn topic(page: &'static str, anchor: Option<&'static str>) -> Topic {
    Topic { page, anchor }
}

pub const START: Topic = topic("index", None);
pub const SESSION: Topic = topic("session-types", Some("the-new-session-dialog"));
pub const SSH_CONFIG: Topic = topic("session-types", Some("editing-hosts-of-sshconfig"));
pub const INCLUDE: Topic = topic("session-types", Some("the-one-change-to-sshconfig"));
pub const CERTIFICATES: Topic = topic("session-types", Some("certificates"));
pub const PASSWORDS: Topic = topic("session-types", Some("passwords"));
pub const SIGN_OUT: Topic = topic("session-types", Some("signing-out-when-disconnecting"));
pub const FTP: Topic = topic("session-types", Some("ftp-and-ftps"));
pub const VNC: Topic = topic("session-types", Some("vnc"));
pub const TUNNELS: Topic = topic("tunnels", Some("tunnels"));
pub const IMPORT: Topic = topic("import", None);
pub const EXPORT: Topic = topic("import", Some("import-and-export"));
pub const SETTINGS: Topic = topic("first-steps", Some("settings"));
pub const TOOLS: Topic = topic("first-steps", Some("tools"));
pub const PORTS: Topic = topic("first-steps", Some("checking-ports"));
pub const MULTIEXEC: Topic = topic("multiexec", None);
pub const SHORTCUTS: Topic = topic("shortcuts", None);

/// Every topic that the program links to, for the test that the headings
/// are there.
#[cfg(test)]
pub const ALL: &[Topic] = &[
    START,
    SESSION,
    SSH_CONFIG,
    INCLUDE,
    CERTIFICATES,
    PASSWORDS,
    SIGN_OUT,
    FTP,
    VNC,
    TUNNELS,
    IMPORT,
    EXPORT,
    SETTINGS,
    TOOLS,
    PORTS,
    MULTIEXEC,
    SHORTCUTS,
];

/// The address of a topic: in the installed pages if `installed`, else on
/// the website.
pub fn address(topic: Topic, installed: Option<&Path>) -> String {
    let file = format!("{}.html", topic.page);
    let anchor = topic.anchor.map(|a| format!("#{a}")).unwrap_or_default();
    match installed {
        Some(dir) => format!("{}{anchor}", gio::File::for_path(dir.join(file)).uri()),
        None => format!("{SITE}{file}{anchor}"),
    }
}

/// Opens a topic in the browser. Whether the pages are installed is asked
/// off the main thread.
pub fn open(parent: Option<gtk::Window>, topic: Topic) {
    let dir = platform::paths().docs();
    glib::spawn_future_local(async move {
        let index = dir.join("index.html");
        let installed = gio::spawn_blocking(move || index.is_file())
            .await
            .unwrap_or(false);
        let uri = address(topic, installed.then_some(dir.as_path()));
        launch(parent, uri);
    });
}

#[cfg(not(test))]
fn launch(parent: Option<gtk::Window>, uri: String) {
    if uri.starts_with("file:") {
        glib::spawn_future_local(async move {
            if launch_page(parent.as_ref(), &uri).await.is_err() {
                not_opened(parent.as_ref(), &uri);
            }
        });
        return;
    }
    let launcher = gtk::UriLauncher::new(&uri);
    let window = parent.clone();
    launcher.launch(parent.as_ref(), gio::Cancellable::NONE, move |result| {
        match result {
            // The choice of a program was closed: that is no failure.
            Err(error) if error.matches(gtk::DialogError::Dismissed) => {}
            Err(_) => not_opened(window.as_ref(), &uri),
            Ok(()) => {}
        }
    });
}

/// An installed page, at its heading, in the program for web pages. Under
/// GNOME `gtk::UriLauncher` asks the portal of the desktop, which opens no
/// file:// address at all (GitHub issue 38), and its way for files knows no
/// heading: the program is started as GTK does without the portal.
#[cfg_attr(test, allow(dead_code))]
async fn launch_page(parent: Option<&gtk::Window>, uri: &str) -> Result<(), glib::Error> {
    let display = match parent {
        Some(window) => WidgetExt::display(window),
        None => gtk::gdk::Display::default()
            .ok_or_else(|| glib::Error::new(gio::IOErrorEnum::NotConnected, "no display"))?,
    };
    let context = display.app_launch_context();
    gio::AppInfo::launch_default_for_uri_future(uri, Some(&context)).await
}

/// In the tests no browser is started; the address is kept.
#[cfg(test)]
fn launch(_parent: Option<gtk::Window>, uri: String) {
    tests::OPENED.with_borrow_mut(|opened| opened.push(uri));
}

/// No program opened it: the address, to be copied.
#[cfg_attr(test, allow(dead_code))]
fn not_opened(parent: Option<&gtk::Window>, uri: &str) {
    let dialog = adw::AlertDialog::builder()
        .heading(gettext("The Documentation Could Not Be Opened"))
        .body(gettext(
            "No program for web pages opened it. The address, to copy into a browser:",
        ))
        .build();
    let address = gtk::Label::builder()
        .label(uri)
        .selectable(true)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::Char)
        .build();
    dialog.set_extra_child(Some(&address));
    dialog.add_response("close", &gettext("_Close"));
    dialog.present(parent);
}

/// The "?" of a dialog: opens the page about it.
pub fn button(topic: Topic) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(crate::icons::HELP)
        .tooltip_text(gettext("Documentation"))
        .valign(gtk::Align::Center)
        .css_classes(["flat"])
        .build();
    button.update_property(&[gtk::accessible::Property::Label(&gettext("Documentation"))]);
    button.connect_clicked(move |button| {
        let parent = button.root().and_downcast::<gtk::Window>();
        open(parent, topic);
    });
    #[cfg(test)]
    tests::TOPICS.with_borrow_mut(|topics| {
        topics.push((button.upcast_ref::<gtk::Widget>().downgrade(), topic))
    });
    button
}

/// The same in a question, which has no header for a "?": a button with
/// the word, below what it shows.
pub fn link(topic: Topic) -> gtk::Button {
    let button = gtk::Button::builder()
        .label(gettext("Documentation"))
        .halign(gtk::Align::Start)
        .css_classes(["flat", "help-link"])
        .build();
    button.connect_clicked(move |button| {
        let parent = button.root().and_downcast::<gtk::Window>();
        open(parent, topic);
    });
    #[cfg(test)]
    tests::TOPICS.with_borrow_mut(|topics| {
        topics.push((button.upcast_ref::<gtk::Widget>().downgrade(), topic))
    });
    button
}

/// The "i" next to a setting: a sentence or two about it, in a popover,
/// which the keyboard reaches as well (a tooltip it does not).
pub fn info(name: &str, text: &str) -> gtk::MenuButton {
    let label = gtk::Label::builder()
        .label(text)
        .wrap(true)
        .max_width_chars(40)
        .xalign(0.0)
        .margin_top(6)
        .margin_bottom(6)
        .margin_start(6)
        .margin_end(6)
        .build();
    let popover = gtk::Popover::builder().child(&label).build();
    let button = gtk::MenuButton::builder()
        .icon_name(crate::icons::INFO)
        .popover(&popover)
        .valign(gtk::Align::Center)
        .tooltip_text(gettext("What is this?"))
        .css_classes(["flat", "info-button"])
        .build();
    // The screen reader says which setting it is about.
    let about = gettext("About “{name}”").replace("{name}", &name.replace('_', ""));
    button.update_property(&[gtk::accessible::Property::Label(&about)]);
    button
}

/// The sentence at the top of a dialog: what it is for.
pub fn intro(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .wrap(true)
        .xalign(0.0)
        .css_classes(["dialog-intro"])
        .build()
}

#[cfg(test)]
pub mod tests {
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::path::PathBuf;

    use super::*;

    thread_local! {
        /// The addresses that would have been opened.
        pub static OPENED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        /// The "?" buttons made, with their topic.
        pub static TOPICS: RefCell<Vec<(glib::WeakRef<gtk::Widget>, Topic)>> =
            const { RefCell::new(Vec::new()) };
    }

    /// The topic of the "?" (or the link) inside this widget, if there is
    /// one.
    pub fn topic_in(widget: &impl IsA<gtk::Widget>) -> Option<Topic> {
        TOPICS.with_borrow(|topics| {
            topics.iter().find_map(|(button, topic)| {
                let button = button.upgrade()?;
                button.is_ancestor(widget).then_some(*topic)
            })
        })
    }

    /// The "?" (or the link) inside this widget.
    pub fn button_in(widget: &impl IsA<gtk::Widget>) -> Option<gtk::Button> {
        TOPICS.with_borrow(|topics| {
            topics.iter().find_map(|(button, _)| {
                let button = button.upgrade()?;
                button
                    .is_ancestor(widget)
                    .then(|| button.downcast::<gtk::Button>().ok())
                    .flatten()
            })
        })
    }

    /// The addresses opened so far, which are forgotten.
    pub fn opened() -> Vec<String> {
        OPENED.with_borrow_mut(std::mem::take)
    }

    /// An installed page goes to the program for web pages with its
    /// heading, past the portal that refuses file:// addresses (GitHub
    /// issue 38). The program here writes down what it got.
    /// Run with: scripts/ui-test.sh
    #[cfg(unix)]
    #[test]
    #[ignore = "needs a display"]
    fn installed_pages_open_at_their_heading() {
        use std::os::unix::fs::PermissionsExt;
        gtk::init().expect("display");
        let home = glib::home_dir();
        let seen = home.join("browser-got.txt");
        let program = home.join("browser.sh");
        let script = format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n", seen.display());
        std::fs::write(&program, script).expect("write");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("mode");
        let apps = glib::user_data_dir().join("applications");
        std::fs::create_dir_all(&apps).expect("dir");
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=Pages\nExec={} %u\nMimeType=text/html;\n",
            program.display()
        );
        std::fs::write(apps.join("lotse-test-pages.desktop"), entry).expect("write");
        let config = glib::user_config_dir();
        std::fs::create_dir_all(&config).expect("dir");
        let list = "[Default Applications]\ntext/html=lotse-test-pages.desktop\n";
        std::fs::write(config.join("mimeapps.list"), list).expect("write");
        let pages = home.join("installed-pages");
        std::fs::create_dir_all(&pages).expect("dir");
        let file = format!("{}.html", SESSION.page);
        std::fs::write(pages.join(file), "<html></html>\n").expect("write");

        let uri = address(SESSION, Some(&pages));
        assert!(uri.starts_with("file://") && uri.ends_with("#the-new-session-dialog"));
        let launched = glib::MainContext::default().block_on(launch_page(None, &uri));
        assert!(launched.is_ok(), "{launched:?}");
        let started = std::time::Instant::now();
        while !seen.exists() && started.elapsed().as_secs() < 10 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let got = std::fs::read_to_string(&seen).expect("the program got nothing");
        assert_eq!(got.trim_end(), uri);
    }

    /// The id that Python-Markdown's extension "toc" gives a heading
    /// (scripts/build-site.py): letters, digits, "_", " " and "-" kept,
    /// lower case, runs of spaces and "-" as one "-"; the same id again
    /// gets "_1", "_2".
    fn slug(heading: &str, used: &mut HashSet<String>) -> String {
        let kept: String = heading
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ' ' | '-'))
            .collect();
        let mut id = String::new();
        let mut gap = false;
        for c in kept.trim().to_lowercase().chars() {
            if c == ' ' || c == '-' {
                gap = true;
            } else {
                if gap && !id.is_empty() {
                    id.push('-');
                }
                gap = false;
                id.push(c);
            }
        }
        let mut unique = id.clone();
        let mut n = 1;
        while used.contains(&unique) {
            unique = format!("{id}_{n}");
            n += 1;
        }
        used.insert(unique.clone());
        unique
    }

    /// The pages of the site: name and source.
    fn pages() -> Vec<(String, PathBuf)> {
        let site = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/site");
        let listed = std::fs::read_to_string(site.join("pages.txt")).expect("pages.txt");
        listed
            .lines()
            .map(|line| line.split('#').next().unwrap_or_default().trim())
            .filter(|line| !line.is_empty())
            .map(|line| {
                let mut words = line.split_whitespace();
                let name = words.next().expect("name").to_owned();
                let source = words.next().map_or(format!("{name}.md"), str::to_owned);
                (name, site.join(source))
            })
            .collect()
    }

    fn headings(source: &Path) -> HashSet<String> {
        let text = std::fs::read_to_string(source).expect("page");
        let mut used = HashSet::new();
        let mut fenced = false;
        for line in text.lines() {
            if line.starts_with("```") {
                fenced = !fenced;
            }
            if fenced {
                continue;
            }
            let level = line.chars().take_while(|c| *c == '#').count();
            if (1..=6).contains(&level) && line[level..].starts_with(' ') {
                slug(&line[level..], &mut used);
            }
        }
        used
    }

    /// The names in bold in the guides are those of the program: each is a
    /// text of po/lotse.pot, without the underscore of its key and with
    /// "..." as "…". The names of file formats and of the kind RDP are not
    /// translated.
    #[test]
    fn bold_names_of_the_guides_are_those_of_the_program() {
        const NOT_TRANSLATED: &[&str] =
            &["Lotse (TOML)", "HTML", "MobaXterm (.mxtsessions)", "RDP"];
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let pot = std::fs::read_to_string(root.join("po/lotse.pot")).expect("lotse.pot");
        let plain = |text: &str| text.replace('_', "").replace("...", "\u{2026}");
        let mut texts = HashSet::new();
        let mut current: Option<String> = None;
        for line in pot.lines() {
            let quoted = |line: &str| {
                let inner = line.trim().trim_start_matches('"').trim_end_matches('"');
                inner.replace("\\\"", "\"").replace("\\n", "\n")
            };
            if let Some(rest) = line.strip_prefix("msgid ") {
                current = Some(quoted(rest));
            } else if line.starts_with('"') {
                if let Some(text) = current.as_mut() {
                    text.push_str(&quoted(line));
                }
            } else if let Some(text) = current.take() {
                texts.insert(plain(&text));
            }
        }
        assert!(
            texts.contains("Start MultiExec"),
            "the catalog was not read"
        );
        let mut used = HashSet::new();
        let mut wrong = Vec::new();
        for page in ["guides.md", "troubleshooting.md", "tunnels.md"] {
            let text = std::fs::read_to_string(root.join("docs/site").join(page)).expect(page);
            let mut parts = text.split("**");
            parts.next();
            while let (Some(bold), Some(_)) = (parts.next(), parts.next()) {
                let name = plain(&bold.split_whitespace().collect::<Vec<_>>().join(" "));
                if NOT_TRANSLATED.contains(&name.as_str()) {
                    used.insert(name);
                    continue;
                }
                // A name may leave out the "…" of the program, not add one.
                let known = texts.contains(&name) || texts.contains(&format!("{name}\u{2026}"));
                if !known {
                    wrong.push(format!("{page}: {name}"));
                }
            }
        }
        assert!(wrong.is_empty(), "not a text of the program: {wrong:?}");
        assert_eq!(
            used.len(),
            NOT_TRANSLATED.len(),
            "an exception that is not used"
        );
    }

    #[test]
    fn slugs_are_those_of_python_markdown() {
        let mut used = HashSet::new();
        assert_eq!(
            slug(" Editing hosts of ~/.ssh/config", &mut used),
            "editing-hosts-of-sshconfig"
        );
        assert_eq!(
            slug(" The \"New session\" dialog", &mut used),
            "the-new-session-dialog"
        );
        assert_eq!(slug(" Tunnels", &mut used), "tunnels");
        assert_eq!(slug(" Tunnels", &mut used), "tunnels_1");
        assert_eq!(slug(" FTP and FTPS", &mut used), "ftp-and-ftps");
        assert_eq!(slug(" A - B", &mut used), "a-b");
    }

    #[test]
    fn every_topic_is_a_page_with_that_heading() {
        let pages = pages();
        for topic in ALL {
            let (_, source) = pages
                .iter()
                .find(|(name, _)| name == topic.page)
                .unwrap_or_else(|| panic!("no page {}", topic.page));
            if let Some(anchor) = topic.anchor {
                let ids = headings(source);
                assert!(
                    ids.contains(anchor),
                    "no #{anchor} on {}: {ids:?}",
                    topic.page
                );
            }
        }
    }

    #[test]
    fn addresses_go_to_the_installed_pages_or_the_website() {
        assert_eq!(
            address(TUNNELS, None),
            "https://der-felix.github.io/lotse/tunnels.html#tunnels"
        );
        assert_eq!(address(START, None), format!("{SITE}index.html"));
        let local = address(SESSION, Some(Path::new("/usr/share/doc/lotse/html")));
        assert_eq!(
            local,
            "file:///usr/share/doc/lotse/html/session-types.html#the-new-session-dialog"
        );
    }
}

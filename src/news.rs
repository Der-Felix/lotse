// SPDX-License-Identifier: GPL-3.0-or-later
//! What is new in a version: shown once after an update, and under Help.

use adw::prelude::*;

use crate::i18n::gettext;

/// The versions that have news, newest first.
pub const VERSIONS: &[&str] = &["1.11.0", "1.10.0", "1.9.0", "1.8.1", "1.8.0", "1.7.0"];

/// Where all changes are listed.
const CHANGES: &str = "https://github.com/Der-Felix/lotse/blob/main/CHANGELOG.md";

/// The news of a version, a line each; the same lines as in the release
/// notes of the metainfo, so they share their translation.
pub fn items(version: &str) -> Vec<String> {
    match version {
        "1.11.0" => vec![
            gettext("The ports of a computer can be checked: the usual ones, or any"),
            gettext("A session can change between SSH and RDP in its dialog"),
            gettext("The name of an SSH session can have spaces"),
            gettext("The menu of the session tree deletes and opens all selected folders"),
            gettext("RDP: signing out when disconnecting can be set for all sessions at once"),
            gettext(
                "An arrow beside Split with all ways to split, and Ctrl+Shift with an arrow key goes to the pane at that side",
            ),
            gettext(
                "Settings close with a click beside them, and Keyboard Shortcuts in Help leads there",
            ),
            gettext("The icon of Lotse is the compass alone"),
        ],
        "1.10.0" => vec![
            gettext("The folder field of a session offers the folders that exist"),
            gettext("Sessions are dragged onto a folder of the tree, also several at once"),
            gettext("Files copied here are pasted on an RDP server, for example in its Explorer"),
        ],
        "1.9.0" => vec![
            gettext(
                "Settings in a window of their own, with Ctrl+Comma, a page for each area and a search",
            ),
            gettext(
                "Looks that set the window and the terminals in one click, and an accent color",
            ),
            gettext(
                "More terminal colors: Dracula, Nord, Gruvbox, One Dark, Tango, and your own as files",
            ),
            gettext("Keyboard shortcuts are changed in the settings"),
            gettext("The note of what is new after an update can be switched off"),
        ],
        "1.8.1" => vec![gettext(
            "A split is one tab with up to four panes, each with its name, Move to Own Tab and Close",
        )],
        "1.8.0" => {
            let mut items = vec![
                gettext("Ctrl+C and Ctrl+V in the session tree copy sessions"),
                gettext("A menu on tabs: Bookmark This Session, Edit Session, Close Tab"),
                gettext("MultiExec: Only Here for a while, and All open terminals in its dialog"),
                gettext("RDP sessions can sign out on the server when disconnecting"),
                gettext("RDP tabs show the files of their computer over SSH in the sidebar"),
                gettext(
                    "The files of the sidebar open in two columns, also with a second server on the left",
                ),
                gettext(
                    "The session of a tab once more beside it: View, Same session side by side or one above the other",
                ),
                gettext("Enter in the session filter opens the session it found, if it found one"),
                gettext("F2 on a session opens its dialog on the name, and Escape closes it"),
                gettext("The session filter also finds RDP sessions by their comment"),
                gettext("In the question before pasting several lines, Enter pastes"),
                gettext("A logoff on the RDP server ends the session as a regular end"),
            ];
            if cfg!(not(windows)) {
                items.push(gettext(
                    "The documentation installed with Lotse opens under GNOME too",
                ));
            }
            items
        }
        "1.7.0" => {
            let mut items = vec![
                gettext("After an update, a note of what is new; again under Help, What's New"),
                gettext("A text size for the window, in View"),
                gettext("F2 in the session tree renames a folder or edits a session"),
                gettext("The session filter also finds sessions by user, port and comment"),
                gettext(
                    "Keyboard Shortcuts names each shortcut and opens settings.toml with all of them",
                ),
                gettext(
                    "The questions of RDP, VNC and FTP connections have their help at the top right",
                ),
            ];
            if cfg!(windows) {
                items.push(gettext(
                    "Windows: Cascadia Mono or Consolas for text of fixed width and the terminals",
                ));
            }
            items
        }
        _ => Vec::new(),
    }
}

/// The dialog with the news of these versions, oldest first; the title names
/// the newest.
pub fn dialog(versions: &[&str]) -> adw::Dialog {
    let newest = versions
        .last()
        .copied()
        .unwrap_or(env!("CARGO_PKG_VERSION"));
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    content.set_margin_top(12);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);
    for version in versions.iter().rev() {
        if versions.len() > 1 {
            content.append(
                &gtk::Label::builder()
                    .label(format!("Lotse {version}"))
                    .xalign(0.0)
                    .css_classes(["heading"])
                    .build(),
            );
        }
        for item in items(version) {
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            line.append(
                &gtk::Label::builder()
                    .label("•")
                    .valign(gtk::Align::Start)
                    .build(),
            );
            line.append(
                &gtk::Label::builder()
                    .label(item)
                    .wrap(true)
                    .xalign(0.0)
                    .hexpand(true)
                    .build(),
            );
            content.append(&line);
        }
    }
    let all = gtk::LinkButton::builder()
        .uri(CHANGES)
        .label(gettext("All Changes"))
        .halign(gtk::Align::Start)
        .margin_top(8)
        .build();
    content.append(&all);
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&content)
            .build(),
    ));
    let dialog = adw::Dialog::builder()
        .title(gettext("What's New in Lotse {version}").replace("{version}", newest))
        .content_width(460)
        .child(&view)
        .build();
    crate::widgets::close_beside(&dialog);
    dialog
}

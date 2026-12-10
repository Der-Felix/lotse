// SPDX-License-Identifier: GPL-3.0-or-later
//! What is new in a version: shown once after an update, and under Help.

use adw::prelude::*;

use crate::i18n::gettext;

/// The versions that have news, newest first.
pub const VERSIONS: &[&str] = &["1.7.0"];

/// Where all changes are listed.
const CHANGES: &str = "https://github.com/Der-Felix/lotse/blob/main/CHANGELOG.md";

/// The news of a version, a line each; the same lines as in the release
/// notes of the metainfo, so they share their translation.
pub fn items(version: &str) -> Vec<String> {
    match version {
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

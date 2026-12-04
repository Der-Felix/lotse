// SPDX-License-Identifier: GPL-3.0-or-later
//! The start page, behind the fixed first tab: quick connect, the sessions
//! that were opened last as tiles, and buttons for a new session and a local
//! terminal.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use crate::i18n::gettext;
use crate::sessions::{Host, Tree};
use crate::sidebar::{host_icon, host_kind};
use crate::tabstrip::kind_name;
use crate::widgets;

pub struct Home {
    root: gtk::ScrolledWindow,
    entry: gtk::Entry,
    tiles: gtk::FlowBox,
    recent: gtk::Stack,
    shown: RefCell<Vec<(Host, gtk::Button)>>,
    on_open: Rc<dyn Fn(&Host)>,
}

impl Home {
    /// `on_connect` gets the entry when its address is to be connected to;
    /// `on_open` a session that was picked.
    pub fn new(
        on_connect: impl Fn(&gtk::Entry) + 'static,
        on_open: impl Fn(&Host) + 'static,
    ) -> Rc<Self> {
        let heading = |text: &str| {
            gtk::Label::builder()
                .label(text)
                .xalign(0.0)
                .css_classes(["home-heading"])
                .build()
        };
        let entry = gtk::Entry::builder()
            .placeholder_text(gettext("Quick connect: user@host:port or rdp://host"))
            .hexpand(true)
            .build();
        let connect = widgets::button(crate::icons::GO_NEXT, &gettext("Connect"));
        connect.add_css_class("suggested-action");
        // A wrong address is marked until it is changed.
        entry.connect_changed(|entry| entry.remove_css_class("error"));
        let on_connect = Rc::new(on_connect);
        entry.connect_activate({
            let on_connect = on_connect.clone();
            move |entry| on_connect(entry)
        });
        connect.connect_clicked({
            let entry = entry.clone();
            move |_| on_connect(&entry)
        });
        let quick = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        quick.add_css_class("quick-connect");
        quick.add_css_class("home-quick");
        quick.append(&entry);
        quick.append(&connect);

        let new = widgets::button(crate::icons::ADD, &gettext("New session"));
        new.set_action_name(Some("win.new-session"));
        let local = widgets::button(crate::icons::TERMINAL, &gettext("Local terminal"));
        local.set_action_name(Some("win.new-tab"));
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        actions.add_css_class("home-actions");
        actions.append(&new);
        actions.append(&local);

        let tiles = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .homogeneous(true)
            .min_children_per_line(2)
            .max_children_per_line(6)
            .column_spacing(8)
            .row_spacing(8)
            .css_classes(["recent-tiles"])
            .build();
        let empty = widgets::empty_state(
            crate::icons::RECENT,
            &gettext(
                "Sessions that you open appear here. Open one from the session tree, or connect above.",
            ),
        );
        let recent = gtk::Stack::new();
        recent.set_vhomogeneous(false);
        recent.add_named(&tiles, Some("tiles"));
        recent.add_named(&empty, Some("empty"));
        recent.set_visible_child_name("empty");

        // Sessions from elsewhere, below everything else.
        let moba = widgets::button(
            crate::icons::FOLDER_OPEN,
            &gettext("Import from MobaXterm…"),
        );
        moba.set_action_name(Some("win.import-mobaxterm"));
        let file = widgets::button(crate::icons::FOLDER_OPEN, &gettext("Import Sessions…"));
        file.set_action_name(Some("win.import-sessions"));
        let imports = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        imports.add_css_class("home-imports");
        imports.append(&moba);
        imports.append(&file);

        let page = gtk::Box::new(gtk::Orientation::Vertical, 10);
        page.add_css_class("home");
        page.append(&heading(&gettext("Quick connect")));
        page.append(&quick);
        page.append(&actions);
        page.append(&heading(&gettext("Recent sessions")));
        page.append(&recent);
        page.append(&heading(&gettext("Bring sessions along")));
        page.append(&imports);
        let clamp = adw::Clamp::builder().maximum_size(820).child(&page).build();
        let root = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&clamp)
            .vexpand(true)
            .build();
        Rc::new(Self {
            root,
            entry,
            tiles,
            recent,
            shown: RefCell::default(),
            on_open: Rc::new(on_open),
        })
    }

    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.root
    }

    /// Puts the keyboard into the quick connect field.
    pub fn focus(&self) {
        self.entry.grab_focus();
    }

    /// Shows the sessions of these keys, newest first; those that are not in
    /// the tree any more are left out.
    pub fn show_recent(&self, keys: &[String], tree: &Tree) {
        while let Some(child) = self.tiles.first_child() {
            self.tiles.remove(&child);
        }
        let mut shown = Vec::new();
        for host in keys.iter().filter_map(|key| tree.host_by_key(key)) {
            let button = tile(&host, tree);
            let on_open = self.on_open.clone();
            let picked = host.clone();
            button.connect_clicked(move |_| on_open(&picked));
            self.tiles.append(&button);
            // The keyboard goes to the button, which shows its frame, not to
            // the place around it.
            if let Some(child) = button.parent() {
                child.set_focusable(false);
            }
            shown.push((host, button));
        }
        let empty = shown.is_empty();
        self.recent
            .set_visible_child_name(if empty { "empty" } else { "tiles" });
        *self.shown.borrow_mut() = shown;
    }
}

/// A session as a tile: its symbol, its name and where it leads.
fn tile(host: &Host, tree: &Tree) -> gtk::Button {
    let image = gtk::Image::builder()
        .icon_name(host_icon(host, tree))
        .pixel_size(32)
        .build();
    let name = gtk::Label::builder()
        .label(host.name())
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(18)
        .build();
    let target = host.describe();
    let detail = gtk::Label::builder()
        .label(&target)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .max_width_chars(18)
        .css_classes(["detail"])
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.append(&image);
    content.append(&name);
    content.append(&detail);
    let tip = format!("{} · {target}", kind_name(host_kind(host)));
    gtk::Button::builder()
        .child(&content)
        .tooltip_text(tip)
        .css_classes(["recent-tile", "flat"])
        .build()
}

#[cfg(test)]
impl Home {
    pub fn entry(&self) -> gtk::Entry {
        self.entry.clone()
    }

    /// Names and symbols of the tiles, in order.
    pub fn tiles(&self) -> Vec<(String, String)> {
        self.shown
            .borrow()
            .iter()
            .map(|(host, button)| {
                let image = button
                    .child()
                    .and_then(|c| c.first_child())
                    .and_downcast::<gtk::Image>();
                let icon = image.and_then(|i| i.icon_name()).unwrap_or_default();
                (host.name().to_owned(), icon.to_string())
            })
            .collect()
    }

    pub fn press_tile(&self, name: &str) {
        let shown = self.shown.borrow();
        let found = shown.iter().find(|(host, _)| host.name() == name);
        let button = found.map(|(_, button)| button.clone()).expect("tile");
        drop(shown);
        button.emit_clicked();
    }

    /// Whether the keyboard can stop around a tile instead of on it.
    pub fn places_take_focus(&self) -> bool {
        self.shown
            .borrow()
            .iter()
            .any(|(_, button)| button.parent().is_some_and(|p| p.is_focusable()))
    }

    pub fn shows_empty(&self) -> bool {
        self.recent.visible_child_name().as_deref() == Some("empty")
    }

    /// The texts of the buttons below quick connect.
    pub fn action_texts(&self) -> Vec<String> {
        self.texts_of("home-actions")
    }

    /// The texts of the import buttons at the bottom.
    pub fn import_texts(&self) -> Vec<String> {
        self.texts_of("home-imports")
    }

    fn texts_of(&self, class: &str) -> Vec<String> {
        let mut texts = Vec::new();
        let mut widget = Some(self.root.clone().upcast::<gtk::Widget>());
        // Depth first, to the box of the buttons.
        let mut stack = Vec::new();
        while let Some(current) = widget.take().or_else(|| stack.pop()) {
            if current.has_css_class(class) {
                let mut child = current.first_child();
                while let Some(button) = child {
                    if let Some(button) = button.downcast_ref::<gtk::Button>() {
                        texts.extend(widgets::text(button));
                    }
                    child = button.next_sibling();
                }
                break;
            }
            let mut child = current.first_child();
            while let Some(inner) = child {
                stack.push(inner.clone());
                child = inner.next_sibling();
            }
        }
        texts
    }
}

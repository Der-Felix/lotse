// SPDX-License-Identifier: GPL-3.0-or-later
//! The rail at the left edge of the window: a double arrow that collapses
//! and expands the sidebar, and below it vertical tabs with a symbol and
//! text turned to read from bottom to top: Sessions, Tools, Sftp. Also the
//! list of the tab Tools. See DESIGN.md, "Sidebar".

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

use crate::i18n::gettext;

mod imp {
    use super::*;
    use std::cell::RefCell;

    /// Holds one widget and shows it turned by a quarter to the left.
    #[derive(Default)]
    pub struct Turned {
        pub child: RefCell<Option<gtk::Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Turned {
        const NAME: &'static str = "LotseTurned";
        type Type = super::Turned;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Turned {
        fn dispose(&self) {
            if let Some(child) = self.child.take() {
                child.unparent();
            }
        }
    }

    // The request mode is the child's (its default), which is right for a
    // label that never wraps; one that wraps would need it the other way.
    impl WidgetImpl for Turned {
        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = &*self.child.borrow() else {
                return (0, 0, -1, -1);
            };
            // Its width is the height of the child, and the other way round.
            let other = match orientation {
                gtk::Orientation::Horizontal => gtk::Orientation::Vertical,
                _ => gtk::Orientation::Horizontal,
            };
            let (minimum, natural, _, _) = child.measure(other, for_size);
            (minimum, natural, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            if let Some(child) = &*self.child.borrow() {
                // The start of the text at the bottom.
                let turn = gsk::Transform::new()
                    .translate(&graphene::Point::new(0.0, height as f32))
                    .rotate(-90.0);
                child.allocate(height, width, -1, Some(turn));
            }
        }
    }
}

glib::wrapper! {
    pub struct Turned(ObjectSubclass<imp::Turned>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Turned {
    pub fn new(child: &impl IsA<gtk::Widget>) -> Self {
        let this: Self = glib::Object::new();
        child.set_parent(&this);
        this.imp().child.replace(Some(child.clone().upcast()));
        this
    }
}

/// One vertical tab: turned text above its symbol.
fn tab(icon: &str, text: &str) -> gtk::ToggleButton {
    let label = gtk::Label::new(Some(text));
    let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
    content.append(&Turned::new(&label));
    content.append(&gtk::Image::builder().icon_name(icon).pixel_size(16).build());
    gtk::ToggleButton::builder()
        .child(&content)
        .css_classes(["rail-tab"])
        .build()
}

pub const HIDE_ICON: &str = crate::icons::SIDEBAR_HIDE;
pub const SHOW_ICON: &str = crate::icons::SIDEBAR_SHOW;

pub struct Rail {
    pub root: gtk::Box,
    /// The double arrow.
    pub collapse: gtk::Button,
    pub sessions: gtk::ToggleButton,
    pub tools: gtk::ToggleButton,
    pub sftp: gtk::ToggleButton,
}

impl Rail {
    pub fn new() -> Self {
        let collapse = gtk::Button::builder()
            .icon_name(HIDE_ICON)
            .action_name("win.toggle-sidebar")
            .tooltip_text(gettext("Hide sidebar"))
            .css_classes(["rail-collapse"])
            .build();
        let sessions = tab(crate::icons::SERVER, &gettext("Sessions"));
        let tools = tab(crate::icons::APPLICATIONS_UTILITIES, &gettext("Tools"));
        let sftp = tab(crate::icons::FOLDER_REMOTE, &gettext("Sftp"));
        sessions.set_active(true);
        sftp.set_visible(false);
        let root = gtk::Box::new(gtk::Orientation::Vertical, 2);
        root.add_css_class("rail");
        root.append(&collapse);
        root.append(&sessions);
        root.append(&tools);
        root.append(&sftp);
        Self {
            root,
            collapse,
            sessions,
            tools,
            sftp,
        }
    }

    /// The double arrow points the way the sidebar would go.
    pub fn set_collapsed(&self, collapsed: bool) {
        let (icon, tip) = if collapsed {
            (SHOW_ICON, gettext("Show sidebar"))
        } else {
            (HIDE_ICON, gettext("Hide sidebar"))
        };
        self.collapse.set_icon_name(icon);
        self.collapse.set_tooltip_text(Some(&tip));
    }
}

/// The tab Tools: the tools that exist, each a row with symbol and text that
/// runs its action.
pub fn tools_list() -> gtk::ScrolledWindow {
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["tool-list"])
        .build();
    for (action, icon, text) in tools() {
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        line.append(&gtk::Image::builder().icon_name(icon).pixel_size(16).build());
        line.append(
            &gtk::Label::builder()
                .label(text)
                .xalign(0.0)
                .wrap(true)
                .build(),
        );
        list.append(
            &gtk::ListBoxRow::builder()
                .child(&line)
                .action_name(action)
                .build(),
        );
    }
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&list)
        .build()
}

/// The tools of the tab Tools: action, symbol, text.
pub fn tools() -> Vec<(&'static str, &'static str, String)> {
    vec![
        (
            "win.ping-selected",
            crate::icons::WIRELESS,
            gettext("Ping the Selected Session"),
        ),
        (
            "win.check-port-selected",
            crate::icons::WIRED,
            gettext("Check the Port of the Selected Session"),
        ),
        (
            "win.open-folder-selected",
            crate::icons::FOLDER_OPEN,
            gettext("Open All Sessions of the Selected Folder"),
        ),
        (
            "win.folder-symbol-selected",
            crate::icons::STARRED,
            gettext("Symbol of the Selected Folder…"),
        ),
        (
            "win.tunnel",
            crate::icons::TRANSMIT_RECEIVE,
            gettext("Tunnels…"),
        ),
        (
            "win.ssh-keygen",
            crate::icons::PASSWORD,
            gettext("Generate SSH Key…"),
        ),
        ("win.find", crate::icons::FIND, gettext("Find…")),
        (
            "win.record",
            crate::icons::RECORD,
            gettext("Record the Output / Stop"),
        ),
        (
            "win.multi-exec",
            crate::icons::KEYBOARD,
            gettext("MultiExec: Send Input to Several Terminals…"),
        ),
        (
            "win.import-mobaxterm",
            crate::icons::FOLDER_OPEN,
            gettext("Import from MobaXterm…"),
        ),
        (
            "win.import-sessions",
            crate::icons::FOLDER_OPEN,
            gettext("Import Sessions…"),
        ),
        (
            "win.export-sessions",
            crate::icons::SAVE,
            gettext("Export Sessions…"),
        ),
    ]
}

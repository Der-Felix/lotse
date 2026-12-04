// SPDX-License-Identifier: GPL-3.0-or-later
//! The split view: a second pane beside the tab view, in a GtkPaned. It shows
//! the content of one other tab, which stays a tab; nothing is detached, so a
//! tab in the second pane keeps its session, its connection and its place.

use std::cell::{Cell, RefCell};

use adw::prelude::*;

use crate::i18n::gettext;

/// The child of a tab page: a frame that the content can leave and come back to.
pub fn wrap(content: &impl IsA<gtk::Widget>) -> adw::Bin {
    adw::Bin::builder().child(content).build()
}

fn slot(page: &adw::TabPage) -> Option<adw::Bin> {
    page.child().downcast().ok()
}

pub struct Split {
    paned: gtk::Paned,
    holder: adw::Bin,
    /// The tab in the second pane, and its content.
    shown: RefCell<Option<(adw::TabPage, gtk::Widget)>>,
    /// The second pane is the one that the user works in.
    active: Cell<bool>,
}

impl Split {
    pub fn new(tabs: &adw::TabView) -> Self {
        let holder = adw::Bin::builder()
            .css_classes(["split-pane"])
            .visible(false)
            .build();
        let paned = gtk::Paned::builder()
            .start_child(tabs)
            .end_child(&holder)
            .shrink_start_child(false)
            .shrink_end_child(false)
            .vexpand(true)
            .build();
        Self {
            paned,
            holder,
            shown: RefCell::default(),
            active: Cell::new(false),
        }
    }

    pub fn widget(&self) -> &gtk::Paned {
        &self.paned
    }

    /// The second pane, for watching the focus.
    pub fn holder(&self) -> &adw::Bin {
        &self.holder
    }

    /// The tab in the second pane.
    pub fn page(&self) -> Option<adw::TabPage> {
        self.shown.borrow().as_ref().map(|(page, _)| page.clone())
    }

    /// How the view is split, if it is.
    pub fn orientation(&self) -> Option<gtk::Orientation> {
        self.shown
            .borrow()
            .as_ref()
            .map(|_| self.paned.orientation())
    }

    /// The content of a tab, wherever it is shown.
    pub fn content(&self, page: &adw::TabPage) -> Option<gtk::Widget> {
        match &*self.shown.borrow() {
            Some((shown, content)) if shown == page => Some(content.clone()),
            _ => slot(page)?.child(),
        }
    }

    /// Shows a tab in the second pane, in place of what was there.
    pub fn show(&self, page: &adw::TabPage, orientation: gtk::Orientation) {
        let fresh = self.orientation() != Some(orientation);
        self.paned.set_orientation(orientation);
        if self.page().as_ref() != Some(page) {
            self.clear();
            let Some(slot) = slot(page) else { return };
            let Some(content) = slot.child() else { return };
            let note = gtk::Label::builder()
                .label(gettext("Shown in the split view"))
                .css_classes(["dim-label"])
                .build();
            slot.set_child(Some(&note));
            self.holder.set_child(Some(&content));
            self.holder.set_visible(true);
            *self.shown.borrow_mut() = Some((page.clone(), content));
        }
        if fresh {
            // Halves, as far as the size is known already.
            let size = match orientation {
                gtk::Orientation::Horizontal => self.paned.width(),
                _ => self.paned.height(),
            };
            if size > 0 {
                self.paned.set_position(size / 2);
            }
        }
    }

    /// Ends the split: the content goes back into its tab.
    pub fn clear(&self) {
        let Some((page, content)) = self.shown.take() else {
            return;
        };
        self.active.set(false);
        self.holder.set_child(None::<&gtk::Widget>);
        self.holder.set_visible(false);
        if let Some(slot) = slot(&page) {
            slot.set_child(Some(&content));
        }
    }

    /// The tab in the second pane was closed: its content goes with it.
    pub fn forget(&self, page: &adw::TabPage) -> bool {
        if self.page().as_ref() != Some(page) {
            return false;
        }
        self.shown.take();
        self.active.set(false);
        self.holder.set_child(None::<&gtk::Widget>);
        self.holder.set_visible(false);
        true
    }

    /// Whether the second pane is the one that the user works in: where the
    /// keyboard was last, of the two panes. A click on a button elsewhere in the
    /// window does not change it.
    pub fn is_active(&self) -> bool {
        self.active.get() && self.shown.borrow().is_some()
    }

    pub fn set_active(&self, active: bool) {
        self.active.set(active);
    }
}

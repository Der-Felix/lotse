// SPDX-License-Identifier: GPL-3.0-or-later
//! The split view: a second pane beside the tab view, in a GtkPaned. It shows
//! the content of one other tab, which stays a tab; nothing is detached, so a
//! tab in the second pane keeps its session, its connection and its place.
//! The tiles of MultiExec work the same way for all its terminals at once.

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
    /// "panes": the tab view and the second pane; "tiles": the tiles.
    root: gtk::Stack,
    paned: gtk::Paned,
    holder: adw::Bin,
    /// The tab in the second pane, and its content.
    shown: RefCell<Option<(adw::TabPage, gtk::Widget)>>,
    /// The second pane is the one that the user works in.
    active: Cell<bool>,
    /// The terminals of MultiExec side by side (GitHub issue 25).
    grid: gtk::Grid,
    /// The tabs in the tiles, their contents, and the tile around each.
    tiled: RefCell<Vec<(adw::TabPage, gtk::Widget, gtk::Box)>>,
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
        // Not homogeneous: each tile expands, which shares the room equally
        // without the rounding of a homogeneous grid below a tile's minimum.
        let grid = gtk::Grid::builder()
            .row_spacing(4)
            .column_spacing(4)
            .css_classes(["multiexec-tiles"])
            .build();
        let root = gtk::Stack::builder()
            .vexpand(true)
            .hhomogeneous(false)
            .vhomogeneous(false)
            .build();
        root.add_named(&paned, Some("panes"));
        root.add_named(&grid, Some("tiles"));
        root.set_visible_child_name("panes");
        Self {
            root,
            paned,
            holder,
            shown: RefCell::default(),
            active: Cell::new(false),
            grid,
            tiled: RefCell::default(),
        }
    }

    /// What goes into the window: the panes, or the tiles in their place.
    pub fn root(&self) -> &gtk::Stack {
        &self.root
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
        let tiled = self.tiled.borrow();
        if let Some((_, content, _)) = tiled.iter().find(|(tiled, _, _)| tiled == page) {
            return Some(content.clone());
        }
        match &*self.shown.borrow() {
            Some((shown, content)) if shown == page => Some(content.clone()),
            _ => slot(page)?.child(),
        }
    }

    /// Shows these tabs in tiles, as many columns as rows or one more; each
    /// tile has the name of its tab above. The second pane ends first: the
    /// caller says so.
    pub fn tile(&self, pages: &[adw::TabPage]) {
        self.untile();
        self.clear();
        let count = pages.len();
        let mut columns = 1;
        while columns * columns < count {
            columns += 1;
        }
        let mut tiled = Vec::new();
        for (index, page) in pages.iter().enumerate() {
            let Some(slot) = slot(page) else { continue };
            let Some(content) = slot.child() else {
                continue;
            };
            let note = gtk::Label::builder()
                .label(gettext("Shown in the tiles of MultiExec"))
                .css_classes(["dim-label"])
                .build();
            slot.set_child(Some(&note));
            let title = gtk::Label::builder()
                .label(page.title())
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .css_classes(["multiexec-tile-title"])
                .build();
            let tile = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .hexpand(true)
                .vexpand(true)
                .css_classes(["multiexec-tile"])
                .build();
            tile.append(&title);
            tile.append(&content);
            content.set_vexpand(true);
            let (column, row) = (index % columns, index / columns);
            let at = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
            self.grid.attach(&tile, at(column), at(row), 1, 1);
            tiled.push((page.clone(), content, tile));
        }
        if !tiled.is_empty() {
            *self.tiled.borrow_mut() = tiled;
            self.root.set_visible_child_name("tiles");
        }
    }

    /// The tiles end: each content goes back into its tab.
    pub fn untile(&self) {
        for (page, content, tile) in self.tiled.take() {
            tile.remove(&content);
            self.grid.remove(&tile);
            if let Some(slot) = slot(&page) {
                slot.set_child(Some(&content));
            }
        }
        self.root.set_visible_child_name("panes");
    }

    pub fn is_tiled(&self) -> bool {
        !self.tiled.borrow().is_empty()
    }

    /// The tiles show while a tab of theirs is selected, the panes for any
    /// other. Returns whether the tiles are shown.
    pub fn follow_selection(&self, selected: Option<&adw::TabPage>) -> bool {
        let in_tiles = selected.is_some_and(|page| {
            self.tiled
                .borrow()
                .iter()
                .any(|(tiled, _, _)| tiled == page)
        });
        self.root
            .set_visible_child_name(if in_tiles { "tiles" } else { "panes" });
        in_tiles
    }

    /// The tab of the tile that holds this widget, such as the one with the
    /// keyboard.
    pub fn tiled_page_of(&self, widget: &gtk::Widget) -> Option<adw::TabPage> {
        if self.root.visible_child_name().as_deref() != Some("tiles") {
            return None;
        }
        self.tiled
            .borrow()
            .iter()
            .find(|(_, _, tile)| widget.is_ancestor(tile))
            .map(|(page, _, _)| page.clone())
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

    /// The tab in the second pane was closed: its content goes with it. So
    /// does the tile of a tab that was closed.
    pub fn forget(&self, page: &adw::TabPage) -> bool {
        let mut tiled = self.tiled.borrow_mut();
        if let Some(index) = tiled.iter().position(|(tiled, _, _)| tiled == page) {
            let (_, _, tile) = tiled.remove(index);
            self.grid.remove(&tile);
        }
        drop(tiled);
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

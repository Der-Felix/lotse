// SPDX-License-Identifier: GPL-3.0-or-later
//! The split view: a tab split into up to four panes (GitHub issue 42). The
//! tab of the strip is the first pane; the other panes show the contents of
//! further tabs, which are hidden from the strip while they belong to the
//! split. Nothing is detached, so each keeps its session, its connection and
//! its place among the tabs. The tiles of MultiExec work the same way for all
//! its terminals at once.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;

use crate::i18n::gettext;

/// The most panes of one tab.
pub const MOST: usize = 4;

/// The child of a tab page: a frame that the content can leave and come back to.
pub fn wrap(content: &impl IsA<gtk::Widget>) -> adw::Bin {
    adw::Bin::builder().child(content).build()
}

fn slot(page: &adw::TabPage) -> Option<adw::Bin> {
    page.child().downcast().ok()
}

/// What the buttons above a pane ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneAction {
    /// Closes the tab of the pane.
    Close,
    /// The tab leaves the split and is a tab of the strip again.
    TakeOut,
}

type PaneHandler = Rc<dyn Fn(PaneAction, &adw::TabPage)>;

/// How the panes stand: for 2 the way chosen; for 3 one large pane and two
/// beside it, the other way; for 4 two rows of two. The ways of the
/// dividers, outermost first.
pub fn arrangement(count: usize, orientation: gtk::Orientation) -> Vec<gtk::Orientation> {
    let other = match orientation {
        gtk::Orientation::Horizontal => gtk::Orientation::Vertical,
        _ => gtk::Orientation::Horizontal,
    };
    match count {
        0 | 1 => Vec::new(),
        2 => vec![orientation],
        3 => vec![orientation, other],
        _ => vec![
            gtk::Orientation::Vertical,
            gtk::Orientation::Horizontal,
            gtk::Orientation::Horizontal,
        ],
    }
}

/// Where the keyboard goes from a pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];

    /// The action without "win.", which is the name of the shortcut as well.
    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "pane-left",
            Self::Right => "pane-right",
            Self::Up => "pane-up",
            Self::Down => "pane-down",
        }
    }
}

/// The panes as they stand in an area of two by two: column, row, width and
/// height of each, in the order of `arrangement`.
fn places(count: usize, orientation: gtk::Orientation) -> Vec<(i32, i32, i32, i32)> {
    let wide = orientation == gtk::Orientation::Horizontal;
    match (count, wide) {
        (2, true) => vec![(0, 0, 1, 2), (1, 0, 1, 2)],
        (2, false) => vec![(0, 0, 2, 1), (0, 1, 2, 1)],
        (3, true) => vec![(0, 0, 1, 2), (1, 0, 1, 1), (1, 1, 1, 1)],
        (3, false) => vec![(0, 0, 2, 1), (0, 1, 1, 1), (1, 1, 1, 1)],
        (4, _) => vec![(0, 0, 1, 1), (1, 0, 1, 1), (0, 1, 1, 1), (1, 1, 1, 1)],
        _ => Vec::new(),
    }
}

/// The pane next to pane `from` in this direction; of two, the upper or left
/// one.
pub fn neighbour(
    count: usize,
    orientation: gtk::Orientation,
    from: usize,
    direction: Direction,
) -> Option<usize> {
    let places = places(count, orientation);
    let (x, y, width, height) = *places.get(from)?;
    places.iter().position(|&(left, top, w, h)| {
        let beside = top < y + height && y < top + h;
        let above = left < x + width && x < left + w;
        match direction {
            Direction::Left => beside && left + w == x,
            Direction::Right => beside && left == x + width,
            Direction::Up => above && top + h == y,
            Direction::Down => above && top == y + height,
        }
    })
}

/// One pane: a line with the name of its tab and two buttons, above the
/// content.
struct Pane {
    frame: gtk::Box,
    header: gtk::Box,
    title: gtk::Label,
    holder: adw::Bin,
}

impl Pane {
    fn new(
        index: usize,
        members: &Rc<RefCell<Vec<adw::TabPage>>>,
        handler: &Rc<RefCell<Option<PaneHandler>>>,
    ) -> Self {
        let title = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["split-pane-title"])
            .build();
        let header = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .css_classes(["split-pane-header"])
            .visible(false)
            .build();
        header.append(&title);
        for (icon, tip, action) in [
            (
                crate::icons::GO_UP,
                gettext("Move to Own Tab"),
                PaneAction::TakeOut,
            ),
            (crate::icons::CLOSE, gettext("Close"), PaneAction::Close),
        ] {
            let button = gtk::Button::builder()
                .icon_name(icon)
                .tooltip_text(&tip)
                .css_classes(["flat", "split-pane-button"])
                .valign(gtk::Align::Center)
                // The keyboard stays in the terminals; Ctrl+W and the tab
                // menu do the same.
                .focusable(false)
                .focus_on_click(false)
                .build();
            button.update_property(&[gtk::accessible::Property::Label(&tip)]);
            let (members, handler) = (Rc::downgrade(members), Rc::downgrade(handler));
            button.connect_clicked(move |_| {
                let (Some(members), Some(handler)) = (members.upgrade(), handler.upgrade()) else {
                    return;
                };
                let page = members.borrow().get(index).cloned();
                let handler = handler.borrow().clone();
                if let (Some(page), Some(handler)) = (page, handler) {
                    handler(action, &page);
                }
            });
            header.append(&button);
        }
        let holder = adw::Bin::builder().vexpand(true).hexpand(true).build();
        let frame = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["split-pane"])
            .build();
        frame.append(&header);
        frame.append(&holder);
        Self {
            frame,
            header,
            title,
            holder,
        }
    }
}

/// The tabs of one split tab: the first is the one in the strip.
struct Group {
    members: Vec<adw::TabPage>,
    orientation: gtk::Orientation,
}

pub struct Split {
    /// "panes": the panes of the selected tab; "tiles": the tiles.
    root: gtk::Stack,
    /// Holds the first pane alone, or the dividers between the panes.
    area: adw::Bin,
    panes: Vec<Pane>,
    /// The dividers that stand now, outermost first.
    dividers: RefCell<Vec<gtk::Paned>>,
    /// How many panes stand now, and which way.
    layout: Cell<(usize, gtk::Orientation)>,
    groups: RefCell<Vec<Group>>,
    /// The tabs in the panes now, the first one in the first pane: shared
    /// with the buttons of the panes.
    members: Rc<RefCell<Vec<adw::TabPage>>>,
    /// The contents taken into panes 2 and on, by tab.
    taken: RefCell<Vec<(adw::TabPage, gtk::Widget)>>,
    /// The pane that the user works in: where the keyboard was last.
    active: Cell<usize>,
    handler: Rc<RefCell<Option<PaneHandler>>>,
    /// The terminals of MultiExec side by side (GitHub issue 25).
    grid: gtk::Grid,
    /// The tabs in the tiles, their contents, and the tile around each.
    tiled: RefCell<Vec<(adw::TabPage, gtk::Widget, gtk::Box)>>,
}

impl Split {
    pub fn new(tabs: &adw::TabView) -> Self {
        let members = Rc::new(RefCell::new(Vec::new()));
        let handler = Rc::new(RefCell::new(None));
        let panes: Vec<Pane> = (0..MOST)
            .map(|index| Pane::new(index, &members, &handler))
            .collect();
        panes[0].holder.set_child(Some(tabs));
        let area = adw::Bin::builder().vexpand(true).build();
        area.set_child(Some(&panes[0].frame));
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
        root.add_named(&area, Some("panes"));
        root.add_named(&grid, Some("tiles"));
        root.set_visible_child_name("panes");
        Self {
            root,
            area,
            panes,
            dividers: RefCell::default(),
            layout: Cell::new((1, gtk::Orientation::Horizontal)),
            groups: RefCell::default(),
            members,
            taken: RefCell::default(),
            active: Cell::new(0),
            handler,
            grid,
            tiled: RefCell::default(),
        }
    }

    /// What goes into the window: the panes, or the tiles in their place.
    pub fn root(&self) -> &gtk::Stack {
        &self.root
    }

    /// The panes, for knowing whether the keyboard is in one of them.
    pub fn area(&self) -> &adw::Bin {
        &self.area
    }

    /// Each pane, for watching the focus: the first holds the tab view.
    pub fn holders(&self) -> Vec<gtk::Widget> {
        self.panes
            .iter()
            .map(|pane| pane.holder.clone().upcast())
            .collect()
    }

    /// The dividers that stand now, outermost first.
    #[cfg(test)]
    pub fn dividers(&self) -> Vec<gtk::Paned> {
        self.dividers.borrow().clone()
    }

    /// What runs for the buttons above a pane.
    pub fn connect_pane(&self, handler: impl Fn(PaneAction, &adw::TabPage) + 'static) {
        self.handler.replace(Some(Rc::new(handler)));
    }

    /// The tabs of the split that this tab belongs to, the one of the strip
    /// first.
    pub fn group_of(&self, page: &adw::TabPage) -> Option<Vec<adw::TabPage>> {
        let groups = self.groups.borrow();
        let group = groups.iter().find(|g| g.members.contains(page))?;
        Some(group.members.clone())
    }

    /// The tab of the strip for this one: itself, or the first of its split.
    pub fn main_of(&self, page: &adw::TabPage) -> adw::TabPage {
        self.group_of(page)
            .and_then(|members| members.first().cloned())
            .unwrap_or_else(|| page.clone())
    }

    /// Whether the tab is in a pane of another one, and so not in the strip.
    pub fn is_hidden(&self, page: &adw::TabPage) -> bool {
        self.main_of(page) != *page
    }

    /// All splits, the tabs of each with the one of the strip first.
    pub fn groups(&self) -> Vec<Vec<adw::TabPage>> {
        self.groups
            .borrow()
            .iter()
            .map(|g| g.members.clone())
            .collect()
    }

    /// The tabs in the panes now, the one of the strip first; empty when the
    /// selected tab is not split.
    pub fn members(&self) -> Vec<adw::TabPage> {
        self.members.borrow().clone()
    }

    /// How the selected tab is split, if it is.
    pub fn orientation(&self) -> Option<gtk::Orientation> {
        let (count, orientation) = self.layout.get();
        (count > 1).then_some(orientation)
    }

    /// One more tab in a pane of `main`, which is split if it was not.
    /// False when it has the most panes already.
    pub fn add(
        &self,
        main: &adw::TabPage,
        page: &adw::TabPage,
        orientation: gtk::Orientation,
    ) -> bool {
        let mut groups = self.groups.borrow_mut();
        match groups.iter_mut().find(|g| g.members.first() == Some(main)) {
            Some(group) if group.members.len() >= MOST => false,
            Some(group) => {
                group.members.push(page.clone());
                true
            }
            None => {
                groups.push(Group {
                    members: vec![main.clone(), page.clone()],
                    orientation,
                });
                true
            }
        }
    }

    /// Which way the split of `main` stands.
    pub fn set_orientation(&self, main: &adw::TabPage, orientation: gtk::Orientation) {
        let mut groups = self.groups.borrow_mut();
        if let Some(group) = groups.iter_mut().find(|g| g.members.first() == Some(main)) {
            group.orientation = orientation;
        }
    }

    /// The tab leaves its split; a split of one tab is none. Returns the tab
    /// of the strip for the rest of the split, if there is a rest. The panes
    /// change at the next `show_for`.
    pub fn remove(&self, page: &adw::TabPage) -> Option<adw::TabPage> {
        self.give_back(page);
        let mut groups = self.groups.borrow_mut();
        let index = groups.iter().position(|g| g.members.contains(page))?;
        groups[index].members.retain(|member| member != page);
        if groups[index].members.len() < 2 {
            groups.remove(index);
            return None;
        }
        groups[index].members.first().cloned()
    }

    /// Ends the split of `main`: its tabs are tabs of the strip again.
    pub fn dissolve(&self, main: &adw::TabPage) {
        let members = self.group_of(main).unwrap_or_default();
        for member in &members {
            self.give_back(member);
        }
        self.groups
            .borrow_mut()
            .retain(|g| g.members.first() != Some(main));
    }

    /// Ends every split.
    pub fn dissolve_all(&self) {
        for (page, content) in self.taken.take() {
            if let Some(slot) = slot(&page) {
                slot.set_child(Some(&content));
            }
        }
        self.groups.borrow_mut().clear();
    }

    /// The content of a tab in a pane goes back into its tab.
    fn give_back(&self, page: &adw::TabPage) {
        let mut taken = self.taken.borrow_mut();
        let Some(index) = taken.iter().position(|(p, _)| p == page) else {
            return;
        };
        let (page, content) = taken.remove(index);
        for pane in &self.panes[1..] {
            if pane.holder.child().as_ref() == Some(&content) {
                pane.holder.set_child(None::<&gtk::Widget>);
            }
        }
        if let Some(slot) = slot(&page) {
            slot.set_child(Some(&content));
        }
    }

    /// Shows the panes of the selected tab: its split, or it alone.
    pub fn show_for(&self, selected: Option<&adw::TabPage>) {
        let group = selected.and_then(|page| {
            let groups = self.groups.borrow();
            let group = groups.iter().find(|g| g.members.first() == Some(page))?;
            Some((group.members.clone(), group.orientation))
        });
        let (members, orientation) = group.unwrap_or_else(|| (Vec::new(), self.layout.get().1));
        let before = self.members.replace(members.clone());
        if before.first() != members.first() {
            self.active.set(0);
        }
        let others: Vec<adw::TabPage> = members.iter().skip(1).cloned().collect();
        let taken: Vec<adw::TabPage> = self.taken.borrow().iter().map(|(p, _)| p.clone()).collect();
        // Each in its pane: after a pane closed, those after it move up.
        let placed = self
            .taken
            .borrow()
            .iter()
            .enumerate()
            .all(|(index, (_, content))| {
                self.panes[index + 1].holder.child().as_ref() == Some(content)
            });
        if taken != others || !placed {
            for page in &taken {
                self.give_back(page);
            }
            for (index, page) in others.iter().enumerate() {
                let Some(slot) = slot(page) else { continue };
                let Some(content) = slot.child() else {
                    continue;
                };
                let note = gtk::Label::builder()
                    .label(gettext("Shown in the split view"))
                    .css_classes(["dim-label"])
                    .build();
                slot.set_child(Some(&note));
                self.panes[index + 1].holder.set_child(Some(&content));
                self.taken.borrow_mut().push((page.clone(), content));
            }
        }
        let count = members.len().max(1);
        if self.active.get() >= count {
            self.active.set(0);
        }
        for (index, pane) in self.panes.iter().enumerate() {
            pane.header.set_visible(count > 1 && index < count);
            if let Some(page) = members.get(index) {
                pane.title.set_label(&page.title());
            }
            pane.frame.remove_css_class("active");
        }
        if count > 1 {
            self.panes[self.active.get()].frame.add_css_class("active");
        }
        self.arrange(count, orientation);
    }

    /// Puts the panes in place, if they are not so already.
    fn arrange(&self, count: usize, orientation: gtk::Orientation) {
        let orientation = if count > 1 {
            orientation
        } else {
            self.layout.get().1
        };
        if self.layout.get() == (count, orientation) {
            return;
        }
        self.layout.set((count, orientation));
        // Out of the window first: a divider that loses a child while it is
        // in the window looks for the keyboard there, and warns when it is
        // elsewhere.
        self.area.set_child(None::<&gtk::Widget>);
        for divider in self.dividers.take() {
            divider.set_start_child(None::<&gtk::Widget>);
            divider.set_end_child(None::<&gtk::Widget>);
        }
        let frame = |index: usize| self.panes[index].frame.clone().upcast::<gtk::Widget>();
        let ways = arrangement(count, orientation);
        let divider = |way: gtk::Orientation, start: &gtk::Widget, end: &gtk::Widget| {
            let paned = gtk::Paned::builder()
                .orientation(way)
                .start_child(start)
                .end_child(end)
                .shrink_start_child(false)
                .shrink_end_child(false)
                .resize_start_child(true)
                .resize_end_child(true)
                .vexpand(true)
                .hexpand(true)
                .build();
            halve(&paned);
            paned
        };
        let (top, all) = match count {
            0 | 1 => (frame(0), Vec::new()),
            2 => {
                let outer = divider(ways[0], &frame(0), &frame(1));
                (outer.clone().upcast(), vec![outer])
            }
            3 => {
                let inner = divider(ways[1], &frame(1), &frame(2));
                let outer = divider(ways[0], &frame(0), inner.upcast_ref());
                (outer.clone().upcast(), vec![outer, inner])
            }
            _ => {
                let upper = divider(ways[1], &frame(0), &frame(1));
                let lower = divider(ways[2], &frame(2), &frame(3));
                let outer = divider(ways[0], upper.upcast_ref(), lower.upcast_ref());
                (outer.clone().upcast(), vec![outer, upper, lower])
            }
        };
        self.area.set_child(Some(&top));
        *self.dividers.borrow_mut() = all;
    }

    /// The content of a tab, wherever it is shown.
    pub fn content(&self, page: &adw::TabPage) -> Option<gtk::Widget> {
        let tiled = self.tiled.borrow();
        if let Some((_, content, _)) = tiled.iter().find(|(tiled, _, _)| tiled == page) {
            return Some(content.clone());
        }
        let taken = self.taken.borrow();
        if let Some((_, content)) = taken.iter().find(|(p, _)| p == page) {
            return Some(content.clone());
        }
        slot(page)?.child()
    }

    /// Shows these tabs in tiles, as many columns as rows or one more; each
    /// tile has the name of its tab above. The splits end first: the caller
    /// says so.
    pub fn tile(&self, pages: &[adw::TabPage]) {
        self.untile();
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

    /// A tab was closed: it leaves its split and its tile. The content goes
    /// with it. Returns the tab of the strip for the rest of its split, if
    /// there is a rest.
    pub fn forget(&self, page: &adw::TabPage) -> Option<adw::TabPage> {
        let mut tiled = self.tiled.borrow_mut();
        if let Some(index) = tiled.iter().position(|(tiled, _, _)| tiled == page) {
            let (_, _, tile) = tiled.remove(index);
            self.grid.remove(&tile);
        }
        drop(tiled);
        let mut taken = self.taken.borrow_mut();
        if let Some(index) = taken.iter().position(|(p, _)| p == page) {
            let (_, content) = taken.remove(index);
            for pane in &self.panes[1..] {
                if pane.holder.child().as_ref() == Some(&content) {
                    pane.holder.set_child(None::<&gtk::Widget>);
                }
            }
        }
        drop(taken);
        self.remove(page)
    }

    /// The tab of the pane that the user works in, when it is not the first
    /// pane.
    pub fn active_member(&self) -> Option<adw::TabPage> {
        let index = self.active.get();
        (index > 0).then(|| self.members.borrow().get(index).cloned())?
    }

    /// The tab in the pane next to pane `from`.
    pub fn beside(&self, from: usize, direction: Direction) -> Option<adw::TabPage> {
        let members = self.members.borrow();
        let index = neighbour(members.len(), self.layout.get().1, from, direction)?;
        members.get(index).cloned()
    }

    /// The index of the pane that the user works in.
    pub fn active(&self) -> usize {
        self.active.get()
    }

    /// The keyboard went into pane `index`.
    pub fn set_active(&self, index: usize) {
        let count = self.members.borrow().len();
        let index = if index < count { index } else { 0 };
        self.active.set(index);
        for (i, pane) in self.panes.iter().enumerate() {
            if count > 1 && i == index {
                pane.frame.add_css_class("active");
            } else {
                pane.frame.remove_css_class("active");
            }
        }
    }

    /// The names above the panes, after a tab got another one.
    pub fn retitle(&self) {
        for (pane, page) in self.panes.iter().zip(self.members.borrow().iter()) {
            pane.title.set_label(&page.title());
        }
    }
}

/// A new divider in the middle, as soon as its size is known.
fn halve(paned: &gtk::Paned) {
    paned.add_tick_callback(|paned, _| {
        let size = match paned.orientation() {
            gtk::Orientation::Horizontal => paned.width(),
            _ => paned.height(),
        };
        if size > 0 {
            paned.set_position(size / 2);
            gtk::glib::ControlFlow::Break
        } else {
            gtk::glib::ControlFlow::Continue
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_lead_to_the_pane_beside() {
        use Direction::{Down, Left, Right, Up};
        let across = gtk::Orientation::Horizontal;
        let down = gtk::Orientation::Vertical;
        // From each pane: left, right, up, down.
        let ways = |count, orientation| {
            (0..count)
                .map(|from| Direction::ALL.map(|to| neighbour(count, orientation, from, to)))
                .collect::<Vec<_>>()
        };
        assert_eq!(Direction::ALL, [Left, Right, Up, Down]);
        assert!(ways(1, across).iter().flatten().all(Option::is_none));
        assert_eq!(
            ways(2, across),
            [[None, Some(1), None, None], [Some(0), None, None, None]]
        );
        assert_eq!(
            ways(2, down),
            [[None, None, None, Some(1)], [None, None, Some(0), None]]
        );
        assert_eq!(
            ways(3, across),
            [
                [None, Some(1), None, None],
                [Some(0), None, None, Some(2)],
                [Some(0), None, Some(1), None]
            ]
        );
        assert_eq!(
            ways(3, down),
            [
                [None, None, None, Some(1)],
                [None, Some(2), Some(0), None],
                [Some(1), None, Some(0), None]
            ]
        );
        for orientation in [across, down] {
            assert_eq!(
                ways(4, orientation),
                [
                    [None, Some(1), None, Some(2)],
                    [Some(0), None, None, Some(3)],
                    [None, Some(3), Some(0), None],
                    [Some(2), None, Some(1), None]
                ]
            );
        }
    }

    #[test]
    fn panes_stand_two_three_and_four_ways() {
        use gtk::Orientation::{Horizontal, Vertical};
        assert!(arrangement(1, Horizontal).is_empty());
        assert_eq!(arrangement(2, Horizontal), [Horizontal]);
        assert_eq!(arrangement(2, Vertical), [Vertical]);
        // Three: a large pane, and two beside it the other way.
        assert_eq!(arrangement(3, Horizontal), [Horizontal, Vertical]);
        assert_eq!(arrangement(3, Vertical), [Vertical, Horizontal]);
        // Four: two rows of two, whichever way was chosen.
        assert_eq!(
            arrangement(4, Horizontal),
            [Vertical, Horizontal, Horizontal]
        );
        assert_eq!(arrangement(4, Vertical), arrangement(4, Horizontal));
    }
}

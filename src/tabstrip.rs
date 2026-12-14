// SPDX-License-Identifier: GPL-3.0-or-later
//! Compact, left-aligned tab strip on top of AdwTabView. AdwTabBar can show
//! neither Lotse's symbols in its own way nor a "+" button right after the
//! last tab.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, glib};

use crate::i18n::gettext;

/// The name of the gesture of the middle button, by which the tests find it.
const MIDDLE_CLICK: &str = "lotse-middle-click";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Local,
    Ssh,
    Rdp,
    Telnet,
    Serial,
    /// Files over SFTP, without a terminal once logged in.
    Sftp,
    /// Files over FTP, not encrypted.
    Ftp,
    /// Files over FTP with TLS.
    Ftps,
    /// A desktop over VNC.
    Vnc,
}

/// Lotse's own symbol of a kind of session; a terminal for a local one.
pub const fn kind_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Local => crate::icons::TERMINAL,
        Kind::Ssh => "io.github.der_felix.lotse.kind-ssh",
        Kind::Rdp => "io.github.der_felix.lotse.kind-rdp",
        Kind::Telnet => "io.github.der_felix.lotse.kind-telnet",
        Kind::Serial => "io.github.der_felix.lotse.kind-serial",
        Kind::Sftp => "io.github.der_felix.lotse.kind-sftp",
        Kind::Ftp => "io.github.der_felix.lotse.kind-ftp",
        Kind::Ftps => "io.github.der_felix.lotse.kind-ftps",
        Kind::Vnc => "io.github.der_felix.lotse.kind-vnc",
    }
}

/// The name of a kind, for the tooltip of its symbol.
pub fn kind_name(kind: Kind) -> String {
    match kind {
        Kind::Local => gettext("Local terminal"),
        Kind::Ssh => "SSH".into(),
        Kind::Rdp => "RDP".into(),
        Kind::Telnet => "Telnet".into(),
        Kind::Serial => gettext("Serial line"),
        Kind::Sftp => "SFTP".into(),
        Kind::Ftp => gettext("FTP (not encrypted)"),
        Kind::Ftps => "FTPS".into(),
        Kind::Vnc => "VNC".into(),
    }
}

/// The symbol of a kind, 16 pixels, with its name as tooltip.
pub fn kind_image(kind: Kind) -> gtk::Image {
    gtk::Image::builder()
        .icon_name(kind_icon(kind))
        .pixel_size(16)
        .tooltip_text(kind_name(kind))
        .valign(gtk::Align::Center)
        .css_classes(["kind-icon"])
        .build()
}

/// Opens the menu of a tab, on its widget at a point of it.
type MenuHandler = Box<dyn Fn(&adw::TabPage, &gtk::Widget, f64, f64)>;

/// Closes a tab of the strip, with the tabs in its panes (GitHub issue 42).
type CloseHandler = Box<dyn Fn(&adw::TabPage)>;

#[derive(Clone)]
pub struct TabStrip {
    root: gtk::ScrolledWindow,
    row: gtk::Box,
    tabs: adw::TabView,
    widgets: Rc<RefCell<Vec<(adw::TabPage, gtk::Box)>>>,
    home: Rc<HomeTab>,
    /// The right mouse button, the menu key or Shift+F10 on a tab (GitHub
    /// issue 46).
    on_menu: Rc<RefCell<Option<MenuHandler>>>,
    /// The close button, the middle button and Delete on a tab.
    on_close: Rc<RefCell<Option<CloseHandler>>>,
}

type HomeHandler = Box<dyn Fn(bool)>;

/// The fixed first tab: the start page, which is no page of the tab view.
struct HomeTab {
    tab: gtk::Box,
    shown: Cell<bool>,
    on_change: RefCell<Option<HomeHandler>>,
}

impl TabStrip {
    /// `on_new` runs for the "+" button.
    pub fn new(tabs: &adw::TabView, on_new: impl Fn() + 'static) -> Self {
        let row = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .accessible_role(gtk::AccessibleRole::TabList)
            .build();
        let plus = gtk::Button::from_icon_name(crate::icons::ADD);
        plus.add_css_class("new-tab");
        plus.add_css_class("flat");
        // On the line of the tabs, which stand on the bottom edge.
        plus.set_valign(gtk::Align::End);
        plus.set_tooltip_text(Some(&gettext("New local terminal")));
        plus.connect_clicked(move |_| on_new());
        let home_tab = gtk::Box::builder()
            .focusable(true)
            .accessible_role(gtk::AccessibleRole::Tab)
            .valign(gtk::Align::End)
            .tooltip_text(gettext("Start page"))
            .css_classes(["tab", "home-tab"])
            .build();
        home_tab.update_property(&[gtk::accessible::Property::Label(&gettext("Start page"))]);
        home_tab.append(
            &gtk::Image::builder()
                .icon_name(crate::icons::HOME)
                .pixel_size(16)
                .build(),
        );
        row.append(&home_tab);
        row.append(&plus);
        let root = gtk::ScrolledWindow::builder()
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hscrollbar_policy(gtk::PolicyType::External)
            .propagate_natural_height(true)
            .css_classes(["tab-strip"])
            .child(&row)
            .build();
        let strip = Self {
            root,
            row,
            tabs: tabs.clone(),
            widgets: Rc::default(),
            on_menu: Rc::default(),
            on_close: Rc::default(),
            home: Rc::new(HomeTab {
                tab: home_tab.clone(),
                shown: Cell::new(false),
                on_change: RefCell::default(),
            }),
        };
        let click = gtk::GestureClick::new();
        let weak = strip.downgrade();
        click.connect_released(move |_, _, _, _| {
            if let Some(strip) = weak.upgrade() {
                strip.show_home(true);
            }
        });
        home_tab.add_controller(click);
        let keys = gtk::EventControllerKey::new();
        let weak = strip.downgrade();
        keys.connect_key_pressed(move |_, key, _, state| {
            let plain = (state & gtk::accelerator_get_default_mod_mask()).is_empty();
            let Some(strip) = weak.upgrade().filter(|_| plain) else {
                return glib::Propagation::Proceed;
            };
            match key {
                gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::space => {
                    strip.show_home(true);
                    glib::Propagation::Stop
                }
                gdk::Key::Right | gdk::Key::KP_Right => {
                    let first = strip
                        .shown_position(0, 1)
                        .and_then(|first| strip.tab_of(&strip.tabs.nth_page(first)));
                    if let Some(tab) = first {
                        tab.grab_focus();
                    }
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        home_tab.add_controller(keys);
        // Weak references to the strip's parts: the tab view must not own the
        // widgets that own the tab view.
        let widgets = Rc::downgrade(&strip.widgets);
        let row_weak = strip.row.downgrade();
        tabs.connect_page_detached(move |_, page, _| {
            if let (Some(widgets), Some(row)) = (widgets.upgrade(), row_weak.upgrade()) {
                widgets.borrow_mut().retain(|(p, widget)| {
                    if p == page {
                        row.remove(widget);
                    }
                    p != page
                });
            }
        });
        // The strip follows the order of the pages, whoever changed it.
        let widgets = Rc::downgrade(&strip.widgets);
        let row_weak = strip.row.downgrade();
        let home_weak = home_tab.downgrade();
        tabs.connect_page_reordered(move |tabs, _, _| {
            if let (Some(widgets), Some(row)) = (widgets.upgrade(), row_weak.upgrade()) {
                let mut widgets = widgets.borrow_mut();
                widgets.sort_by_key(|(page, _)| tabs.page_position(page));
                // Behind the tab of the start page, which stays first.
                let mut before: Option<gtk::Box> = home_weak.upgrade();
                for (_, tab) in widgets.iter() {
                    row.reorder_child_after(tab, before.as_ref());
                    before = Some(tab.clone());
                }
            }
        });
        let weak = strip.downgrade();
        tabs.connect_page_attached(move |_, _, _| {
            if let Some(strip) = weak.upgrade() {
                strip.show_home(false);
            }
        });
        let weak = strip.downgrade();
        tabs.connect_selected_page_notify(move |tabs| {
            if let Some(strip) = weak.upgrade() {
                // The start page stays, also when the tab behind it closes;
                // it gives way to a tab that is chosen or new.
                let _ = tabs;
                strip.mark();
                reveal_active(&strip.root, &strip.widgets);
            }
        });
        strip
    }

    /// Runs when the start page is shown or gives way to the tabs.
    pub fn connect_menu(&self, handler: impl Fn(&adw::TabPage, &gtk::Widget, f64, f64) + 'static) {
        *self.on_menu.borrow_mut() = Some(Box::new(handler));
    }

    /// What closes a tab of the strip, in place of closing only its page.
    pub fn connect_close(&self, handler: impl Fn(&adw::TabPage) + 'static) {
        *self.on_close.borrow_mut() = Some(Box::new(handler));
    }

    /// Closes a tab as its close button does.
    pub fn close(&self, page: &adw::TabPage) {
        match &*self.on_close.borrow() {
            Some(handler) => handler(page),
            None => self.tabs.close_page(page),
        }
    }

    fn open_menu(&self, page: &adw::TabPage, x: f64, y: f64) {
        let Some(tab) = self.tab_of(page) else { return };
        if let Some(handler) = &*self.on_menu.borrow() {
            handler(page, tab.upcast_ref(), x, y);
        }
    }

    /// The menu of a tab, as the right mouse button opens it.
    #[cfg(test)]
    pub fn press_menu(&self, page: &adw::TabPage) {
        self.open_menu(page, 4.0, 4.0);
    }

    pub fn connect_home(&self, handler: impl Fn(bool) + 'static) {
        *self.home.on_change.borrow_mut() = Some(Box::new(handler));
    }

    /// Shows the start page instead of the selected tab, or the tab again.
    pub fn show_home(&self, shown: bool) {
        if self.home.shown.replace(shown) == shown {
            return;
        }
        self.mark();
        if let Some(handler) = &*self.home.on_change.borrow() {
            handler(shown);
        }
    }

    pub fn home_shown(&self) -> bool {
        self.home.shown.get()
    }

    /// Marks the tab that is shown: that of the start page, or the selected one.
    fn mark(&self) {
        let home = self.home.shown.get();
        if home {
            self.home.tab.add_css_class("active");
        } else {
            self.home.tab.remove_css_class("active");
        }
        self.home
            .tab
            .update_state(&[gtk::accessible::State::Selected(Some(home))]);
        mark_active(&self.tabs, &self.widgets.borrow(), home);
    }

    /// Whether the tab of the start page shows that it is the one shown.
    #[cfg(test)]
    pub fn home_marked(&self) -> bool {
        self.home.tab.has_css_class("active")
    }

    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.root
    }

    /// Adds the tab for a page. Called by the window right after append().
    pub fn add(&self, page: &adw::TabPage, kind: Kind) {
        let tab = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(6)
            .focusable(true)
            .accessible_role(gtk::AccessibleRole::Tab)
            .build();
        tab.add_css_class("tab");
        tab.update_property(&[gtk::accessible::Property::Label(&page.title())]);
        page.connect_title_notify(glib::clone!(
            #[weak]
            tab,
            move |page| tab.update_property(&[gtk::accessible::Property::Label(&page.title())])
        ));
        tab.set_valign(gtk::Align::End);
        tab.append(&kind_image(kind));
        let label = gtk::Label::builder()
            .label(page.title())
            // The room kept for the bold text stays behind it, not around it.
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(28)
            // Titles must stay readable: the strip scrolls instead of shrinking.
            .width_chars(title_width(&page.title()))
            .build();
        page.bind_property("title", &label, "label").build();
        tab.append(&label);

        let close = gtk::Button::from_icon_name(crate::icons::CLOSE);
        close.add_css_class("flat");
        close.set_valign(gtk::Align::Center);
        close.set_tooltip_text(Some(&gettext("Close tab")));
        let strip = self.downgrade();
        close.connect_clicked(glib::clone!(
            #[weak]
            page,
            move |_| {
                if let Some(strip) = strip.upgrade() {
                    strip.close(&page);
                }
            }
        ));
        tab.append(&close);

        let click = gtk::GestureClick::new();
        let strip = self.downgrade();
        click.connect_released(glib::clone!(
            #[weak]
            page,
            move |_, _, _, _| {
                if let Some(strip) = strip.upgrade() {
                    strip.show_home(false);
                    strip.tabs.set_selected_page(&page);
                }
            }
        ));
        tab.add_controller(click);

        // The middle button closes the tab, as in browsers (GitHub issue 13):
        // when it is let go over the tab, as the close button does.
        let middle = gtk::GestureClick::builder()
            .button(gdk::BUTTON_MIDDLE)
            .name(MIDDLE_CLICK)
            .build();
        let strip = self.downgrade();
        middle.connect_released(glib::clone!(
            #[weak]
            page,
            #[weak]
            tab,
            move |click, _, x, y| {
                click.set_state(gtk::EventSequenceState::Claimed);
                match strip.upgrade() {
                    Some(strip) if tab.contains(x, y) => strip.close(&page),
                    _ => {}
                }
            }
        ));
        tab.add_controller(middle);

        // The right button opens the menu of the tab (GitHub issue 46).
        let right = gtk::GestureClick::builder()
            .button(gdk::BUTTON_SECONDARY)
            .build();
        let strip = self.downgrade();
        right.connect_pressed(glib::clone!(
            #[weak]
            page,
            move |click, _, x, y| {
                click.set_state(gtk::EventSequenceState::Claimed);
                if let Some(strip) = strip.upgrade() {
                    strip.open_menu(&page, x, y);
                }
            }
        ));
        tab.add_controller(right);

        let keys = gtk::EventControllerKey::new();
        let strip = self.downgrade();
        keys.connect_key_pressed(glib::clone!(
            #[weak]
            page,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, state| match strip.upgrade() {
                Some(strip) if strip.key(&page, key, state) => glib::Propagation::Stop,
                _ => glib::Propagation::Proceed,
            }
        ));
        tab.add_controller(keys);

        // Dragging a tab onto another one moves it there.
        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        drag.connect_prepare(glib::clone!(
            #[weak]
            page,
            #[upgrade_or]
            None,
            move |_, _, _| Some(gdk::ContentProvider::for_value(&page.to_value()))
        ));
        drag.connect_drag_begin(glib::clone!(
            #[weak]
            tab,
            move |drag, _| drag.set_icon(Some(&gtk::WidgetPaintable::new(Some(&tab))), 0, 0)
        ));
        tab.add_controller(drag);
        let target = gtk::DropTarget::new(adw::TabPage::static_type(), gdk::DragAction::MOVE);
        let strip = self.downgrade();
        target.connect_drop(glib::clone!(
            #[weak]
            page,
            #[upgrade_or]
            false,
            move |_, value, _, _| {
                let dragged = value.get::<adw::TabPage>().ok();
                match (strip.upgrade(), dragged) {
                    (Some(strip), Some(dragged)) => strip.move_onto(&dragged, &page),
                    _ => false,
                }
            }
        ));
        tab.add_controller(target);

        // Before the "+" button, which is always last.
        let plus = self.row.last_child();
        tab.insert_before(&self.row, plus.as_ref());
        self.widgets.borrow_mut().push((page.clone(), tab));
        self.mark();
        reveal_active(&self.root, &self.widgets);
    }

    fn downgrade(&self) -> WeakStrip {
        WeakStrip {
            root: self.root.downgrade(),
            row: self.row.downgrade(),
            tabs: self.tabs.downgrade(),
            widgets: Rc::downgrade(&self.widgets),
            home: Rc::downgrade(&self.home),
            on_menu: Rc::downgrade(&self.on_menu),
            on_close: Rc::downgrade(&self.on_close),
        }
    }

    fn tab_of(&self, page: &adw::TabPage) -> Option<gtk::Box> {
        let widgets = self.widgets.borrow();
        let (_, tab) = widgets.iter().find(|(p, _)| p == page)?;
        Some(tab.clone())
    }

    /// Moves a tab to the place of another tab of this strip. False for a page
    /// that is not one of this strip, wherever it was dragged from.
    pub fn move_onto(&self, dragged: &adw::TabPage, onto: &adw::TabPage) -> bool {
        if self.tab_of(dragged).is_none() || self.tab_of(onto).is_none() {
            return false;
        }
        self.tabs
            .reorder_page(dragged, self.tabs.page_position(onto))
    }

    /// Puts the keyboard on the tab of the selected page.
    pub fn focus_active(&self) {
        let tab = self
            .tabs
            .selected_page()
            .and_then(|page| self.tab_of(&page));
        if let Some(tab) = tab {
            tab.grab_focus();
        }
    }

    /// Marks a tab whose terminal wrote something while it was not looked at.
    pub fn set_activity(&self, page: &adw::TabPage, activity: bool) {
        if let Some(tab) = self.tab_of(page) {
            if activity {
                tab.add_css_class("activity");
            } else {
                tab.remove_css_class("activity");
            }
        }
    }

    /// Marks a tab whose terminal gets the input of MultiExec.
    pub fn set_multi(&self, page: &adw::TabPage, multi: bool) {
        if let Some(tab) = self.tab_of(page) {
            if multi {
                tab.add_css_class("multi");
            } else {
                tab.remove_css_class("multi");
            }
        }
    }

    #[cfg(test)]
    pub fn is_multi(&self, page: &adw::TabPage) -> bool {
        self.tab_of(page)
            .is_some_and(|tab| tab.has_css_class("multi"))
    }

    #[cfg(test)]
    pub fn has_activity(&self, page: &adw::TabPage) -> bool {
        self.tab_of(page)
            .is_some_and(|tab| tab.has_css_class("activity"))
    }

    /// Hides the tab of a page that is in a pane of another tab, or shows it
    /// again (GitHub issue 42).
    pub fn set_hidden(&self, page: &adw::TabPage, hidden: bool) {
        if let Some(tab) = self.tab_of(page) {
            tab.set_visible(!hidden);
        }
    }

    #[cfg(test)]
    pub fn is_hidden(&self, page: &adw::TabPage) -> bool {
        self.tab_of(page).is_some_and(|tab| !tab.is_visible())
    }

    /// The tab of a split: the name of the pane that is worked in, and how
    /// many panes more, with the names of all as tooltip. None: the tab of
    /// its page alone.
    pub fn set_group(&self, page: &adw::TabPage, group: Option<(&str, usize, &str)>) {
        let Some(tab) = self.tab_of(page) else { return };
        let label = tab
            .first_child()
            .and_then(|image| image.next_sibling())
            .and_downcast::<gtk::Label>();
        let mut count = None;
        let mut child = tab.first_child();
        while let Some(widget) = child {
            if widget.has_css_class("split-count") {
                count = widget.downcast::<gtk::Label>().ok();
                break;
            }
            child = widget.next_sibling();
        }
        match group {
            Some((title, more, names)) => {
                if let Some(label) = &label {
                    label.set_label(title);
                }
                let count = count.unwrap_or_else(|| {
                    let count = gtk::Label::builder()
                        .css_classes(["split-count"])
                        .valign(gtk::Align::Center)
                        .build();
                    // Before the close button, which is last.
                    count.insert_before(&tab, tab.last_child().as_ref());
                    count
                });
                count.set_label(&format!("+{more}"));
                count.set_tooltip_text(Some(names));
                tab.add_css_class("split");
                tab.update_property(&[gtk::accessible::Property::Label(&format!(
                    "{title} +{more}"
                ))]);
            }
            None => {
                if let Some(label) = &label {
                    label.set_label(&page.title());
                }
                if let Some(count) = count {
                    tab.remove(&count);
                }
                tab.remove_css_class("split");
                tab.update_property(&[gtk::accessible::Property::Label(&page.title())]);
            }
        }
    }

    /// The text of the tab of a page, and its count of panes more.
    #[cfg(test)]
    pub fn shown_label(&self, page: &adw::TabPage) -> Option<(String, Option<String>)> {
        let tab = self.tab_of(page)?;
        let label = tab
            .first_child()?
            .next_sibling()
            .and_downcast::<gtk::Label>()?;
        let mut count = None;
        let mut child = tab.first_child();
        while let Some(widget) = child {
            if widget.has_css_class("split-count") {
                count = widget
                    .downcast_ref::<gtk::Label>()
                    .map(|l| l.label().to_string());
            }
            child = widget.next_sibling();
        }
        Some((label.label().to_string(), count))
    }

    /// The position of the first tab from `from` on, going by `step`, that is
    /// shown in the strip.
    fn shown_position(&self, from: i32, step: i32) -> Option<i32> {
        let mut position = from;
        while (0..self.tabs.n_pages()).contains(&position) {
            let shown = self
                .tab_of(&self.tabs.nth_page(position))
                .is_some_and(|tab| tab.is_visible());
            if shown {
                return Some(position);
            }
            position += step;
        }
        None
    }

    /// A key on the tab of `page`. True if it was used.
    fn key(&self, page: &adw::TabPage, key: gdk::Key, state: gdk::ModifierType) -> bool {
        let position = self.tabs.page_position(page);
        let last = self.tabs.n_pages() - 1;
        // Other combinations belong to somebody else.
        let state = state & gtk::accelerator_get_default_mod_mask();
        let menu = (key == gdk::Key::Menu && state.is_empty())
            || (key == gdk::Key::F10 && state == gdk::ModifierType::SHIFT_MASK);
        if menu {
            if let Some(tab) = self.tab_of(page) {
                let (width, height) = (tab.width(), tab.height());
                self.open_menu(page, f64::from(width) / 2.0, f64::from(height) / 2.0);
            }
            return true;
        }
        let moves = state == gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::SHIFT_MASK;
        if !moves && !state.is_empty() {
            return false;
        }
        let step = match key {
            gdk::Key::Left | gdk::Key::KP_Left if position == 0 && !moves => {
                self.home.tab.grab_focus();
                return true;
            }
            gdk::Key::Left | gdk::Key::KP_Left => Some((position - 1).max(0)),
            gdk::Key::Right | gdk::Key::KP_Right => Some((position + 1).min(last)),
            gdk::Key::Home | gdk::Key::KP_Home => Some(0),
            gdk::Key::End | gdk::Key::KP_End => Some(last),
            _ => None,
        };
        // Past the tabs that are in the panes of another one.
        let step = step.map(|to| {
            let way = if to < position { -1 } else { 1 };
            self.shown_position(to, way)
                .or_else(|| self.shown_position(to, -way))
                .unwrap_or(position)
        });
        match (key, step) {
            // With Ctrl+Shift the tab itself moves and keeps the keyboard.
            (_, Some(to)) if moves => {
                self.tabs.reorder_page(page, to);
                if let Some(tab) = self.tab_of(page) {
                    tab.grab_focus();
                }
            }
            (_, Some(to)) => {
                if let Some(tab) = self.tab_of(&self.tabs.nth_page(to)) {
                    tab.grab_focus();
                }
            }
            (_, None) if moves => return false,
            // The way back into the tab: the one chosen, or the one that was.
            (gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::space, _) => {
                self.show_home(false);
                self.tabs.set_selected_page(page);
                page.child().grab_focus();
            }
            (gdk::Key::Escape, _) => {
                if let Some(selected) = self.tabs.selected_page() {
                    selected.child().grab_focus();
                }
            }
            (gdk::Key::Delete | gdk::Key::KP_Delete, _) => {
                self.close(page);
                self.focus_active();
            }
            _ => return false,
        }
        true
    }

    /// Returns a function that shows the title set by the shell as a tooltip.
    /// It only holds a weak reference, so terminals can keep it.
    pub fn tooltip_setter(&self, page: &adw::TabPage) -> impl Fn(Option<&str>) + use<> {
        let widgets = Rc::downgrade(&self.widgets);
        let page = page.downgrade();
        move |title| {
            let (Some(widgets), Some(page)) = (widgets.upgrade(), page.upgrade()) else {
                return;
            };
            let title = title.filter(|t| !t.is_empty());
            for (p, tab) in widgets.borrow().iter() {
                if *p == page {
                    tab.set_tooltip_text(title);
                }
            }
        }
    }

    #[cfg(test)]
    pub fn tooltip(&self, page: &adw::TabPage) -> Option<String> {
        let widgets = self.widgets.borrow();
        let (_, tab) = widgets.iter().find(|(p, _)| p == page)?;
        tab.tooltip_text().map(String::from)
    }

    /// The name of the symbol in front of the title of a tab.
    #[cfg(test)]
    pub fn icon_of(&self, page: &adw::TabPage) -> Option<String> {
        let widgets = self.widgets.borrow();
        let (_, tab) = widgets.iter().find(|(p, _)| p == page)?;
        let image = tab.first_child().and_downcast::<gtk::Image>()?;
        image.icon_name().map(String::from)
    }

    #[cfg(test)]
    pub fn active_label(&self) -> Option<String> {
        let widgets = self.widgets.borrow();
        let (page, _) = widgets
            .iter()
            .find(|(_, tab)| tab.has_css_class("active"))?;
        Some(page.title().to_string())
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.widgets.borrow().len()
    }

    /// Lets the middle button go at (x, y) of the tab of `page`, as GTK
    /// does after a click with it.
    #[cfg(test)]
    pub fn middle_click(&self, page: &adw::TabPage, x: f64, y: f64) {
        let tab = self.tab_of(page).expect("tab");
        let controllers = tab.observe_controllers();
        let middle = (0..controllers.n_items())
            .filter_map(|i| controllers.item(i).and_downcast::<gtk::GestureClick>())
            .find(|c| c.name().as_deref() == Some(MIDDLE_CLICK))
            .expect("gesture of the middle button");
        assert_eq!(middle.button(), gdk::BUTTON_MIDDLE);
        middle.emit_by_name::<()>("released", &[&1_i32, &x, &y]);
    }
}

/// The strip without owning it, for the handlers of its own tabs.
struct WeakStrip {
    root: glib::WeakRef<gtk::ScrolledWindow>,
    row: glib::WeakRef<gtk::Box>,
    tabs: glib::WeakRef<adw::TabView>,
    widgets: std::rc::Weak<RefCell<Vec<(adw::TabPage, gtk::Box)>>>,
    home: std::rc::Weak<HomeTab>,
    on_menu: std::rc::Weak<RefCell<Option<MenuHandler>>>,
    on_close: std::rc::Weak<RefCell<Option<CloseHandler>>>,
}

impl WeakStrip {
    fn upgrade(&self) -> Option<TabStrip> {
        Some(TabStrip {
            root: self.root.upgrade()?,
            row: self.row.upgrade()?,
            tabs: self.tabs.upgrade()?,
            widgets: self.widgets.upgrade()?,
            home: self.home.upgrade()?,
            on_menu: self.on_menu.upgrade()?,
            on_close: self.on_close.upgrade()?,
        })
    }
}

fn title_width(title: &str) -> i32 {
    i32::try_from(title.chars().count().clamp(3, 20)).unwrap_or(20)
}

/// Scrolls the strip so that the active tab is visible, after layout.
fn reveal_active(root: &gtk::ScrolledWindow, widgets: &Rc<RefCell<Vec<(adw::TabPage, gtk::Box)>>>) {
    let root = root.downgrade();
    let widgets = Rc::downgrade(widgets);
    glib::timeout_add_local_once(std::time::Duration::from_millis(50), move || {
        let (Some(root), Some(widgets)) = (root.upgrade(), widgets.upgrade()) else {
            return;
        };
        let widgets = widgets.borrow();
        let active = widgets.iter().find(|(_, tab)| tab.has_css_class("active"));
        let bounds = active.and_then(|(_, tab)| tab.compute_bounds(&tab.parent()?));
        if let Some(bounds) = bounds {
            let start = f64::from(bounds.x());
            let end = start + f64::from(bounds.width());
            root.hadjustment().clamp_page(start, end);
            // With the last tab active, show the "+" behind it as well.
            if widgets
                .last()
                .is_some_and(|(_, tab)| tab.has_css_class("active"))
            {
                let adjustment = root.hadjustment();
                adjustment.set_value(adjustment.upper() - adjustment.page_size());
            }
        }
    });
}

fn mark_active(tabs: &adw::TabView, widgets: &[(adw::TabPage, gtk::Box)], home: bool) {
    let selected = tabs.selected_page();
    for (page, tab) in widgets {
        let active = !home && Some(page) == selected.as_ref();
        if active {
            tab.add_css_class("active");
        } else {
            tab.remove_css_class("active");
        }
        tab.update_state(&[gtk::accessible::State::Selected(Some(active))]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(millis: u64) {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(millis);
        while std::time::Instant::now() < end {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    impl TabStrip {
        /// The titles of the tabs as they stand in the strip.
        fn titles(&self) -> Vec<String> {
            let mut titles = Vec::new();
            let mut child = self.row.first_child();
            while let Some(widget) = child {
                let widgets = self.widgets.borrow();
                let found = widgets.iter().find(|(_, tab)| *tab == widget);
                titles.extend(found.map(|(page, _)| page.title().to_string()));
                child = widget.next_sibling();
            }
            titles
        }

        fn focused(&self) -> Option<String> {
            let widgets = self.widgets.borrow();
            let (page, _) = widgets.iter().find(|(_, tab)| tab.has_focus())?;
            Some(page.title().to_string())
        }
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn tabs_take_the_keyboard_and_change_places() {
        adw::init().expect("display");
        let tabs = adw::TabView::new();
        let strip = TabStrip::new(&tabs, || {});
        let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
        column.append(strip.widget());
        column.append(&tabs);
        let window = gtk::Window::builder()
            .child(&column)
            .default_width(600)
            .build();
        let pages: Vec<adw::TabPage> = ["a", "b", "c", "d"]
            .iter()
            .map(|title| {
                let page = tabs.append(&gtk::Entry::new());
                page.set_title(title);
                strip.add(&page, Kind::Local);
                page
            })
            .collect();
        window.present();
        turn(300);
        let none = gdk::ModifierType::empty();
        // Whether the keyboard is in the content of a tab.
        let inside = |page: &adw::TabPage| {
            let focus = gtk::prelude::RootExt::focus(&window);
            focus.is_some_and(|widget| widget.is_ancestor(&page.child()))
        };
        let moving = gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::SHIFT_MASK;
        assert_eq!(strip.titles(), ["a", "b", "c", "d"]);
        for (_, tab) in strip.widgets.borrow().iter() {
            assert!(tab.is_focusable());
            assert_eq!(tab.accessible_role(), gtk::AccessibleRole::Tab);
        }

        // The keyboard reaches the tab of the selected page and walks from there.
        tabs.set_selected_page(&pages[1]);
        strip.focus_active();
        turn(100);
        assert_eq!(strip.focused().as_deref(), Some("b"));
        assert!(strip.key(&pages[1], gdk::Key::Right, none));
        assert_eq!(strip.focused().as_deref(), Some("c"));
        assert!(strip.key(&pages[2], gdk::Key::End, none));
        assert_eq!(strip.focused().as_deref(), Some("d"));
        assert!(strip.key(&pages[3], gdk::Key::Right, none));
        assert_eq!(strip.focused().as_deref(), Some("d"));
        assert!(strip.key(&pages[3], gdk::Key::Home, none));
        assert_eq!(strip.focused().as_deref(), Some("a"));
        // Walking does not select; Enter does.
        assert_eq!(tabs.selected_page().as_ref(), Some(&pages[1]));
        assert!(strip.key(&pages[0], gdk::Key::Return, none));
        assert_eq!(tabs.selected_page().as_ref(), Some(&pages[0]));
        assert_eq!(strip.active_label().as_deref(), Some("a"));
        // And puts the keyboard into the tab; Escape does so without choosing.
        turn(50);
        assert!(inside(&pages[0]) && strip.focused().is_none());
        strip.focus_active();
        assert!(strip.key(&pages[0], gdk::Key::Right, none));
        assert!(strip.key(&pages[1], gdk::Key::Escape, none));
        turn(50);
        assert!(inside(&pages[0]));
        assert!(!strip.key(&pages[0], gdk::Key::x, none));
        // Keys with other modifiers are not for the strip.
        let alt = gdk::ModifierType::ALT_MASK;
        let control = gdk::ModifierType::CONTROL_MASK;
        assert!(!strip.key(&pages[0], gdk::Key::Left, alt));
        assert!(!strip.key(&pages[0], gdk::Key::Delete, moving));
        assert!(!strip.key(&pages[0], gdk::Key::Home, control));
        assert!(!strip.key(&pages[0], gdk::Key::space, control));
        assert_eq!(tabs.n_pages(), 4);

        // With Ctrl+Shift the tab moves, in the view and in the strip.
        strip.focus_active();
        assert!(strip.key(&pages[0], gdk::Key::Right, moving));
        assert_eq!(strip.titles(), ["b", "a", "c", "d"]);
        assert_eq!(tabs.page_position(&pages[0]), 1);
        assert_eq!(strip.focused().as_deref(), Some("a"));
        assert!(strip.key(&pages[0], gdk::Key::End, moving));
        assert_eq!(strip.titles(), ["b", "c", "d", "a"]);
        assert!(strip.key(&pages[0], gdk::Key::Right, moving));
        assert_eq!(strip.titles(), ["b", "c", "d", "a"]);

        // What a drop does: the dragged tab takes the place of the other.
        assert!(strip.move_onto(&pages[3], &pages[1]));
        assert_eq!(strip.titles(), ["d", "b", "c", "a"]);
        assert!(strip.move_onto(&pages[3], &pages[0]));
        assert_eq!(strip.titles(), ["b", "c", "a", "d"]);
        // The "+" stays last, and a page of another view is refused.
        assert!(
            strip
                .row
                .last_child()
                .is_some_and(|w| w.is::<gtk::Button>())
        );
        let foreign = adw::TabView::new();
        let stranger = foreign.append(&gtk::Entry::new());
        assert!(!strip.move_onto(&stranger, &pages[0]));
        assert_eq!(strip.titles(), ["b", "c", "a", "d"]);
        // Whoever reorders the pages, the strip follows.
        tabs.reorder_first(&pages[3]);
        assert_eq!(strip.titles(), ["d", "b", "c", "a"]);

        // Delete closes the tab.
        assert!(strip.key(&pages[2], gdk::Key::Delete, none));
        turn(100);
        assert_eq!(strip.titles(), ["d", "b", "a"]);
        // The keyboard stays in the strip, on the selected tab.
        assert_eq!(strip.focused().as_deref(), Some("a"));
        // The middle button closes the tab it is let go over (GitHub issue
        // 13); beside the tab it closes nothing.
        let page = tabs.append(&gtk::Entry::new());
        page.set_title("e");
        strip.add(&page, Kind::Local);
        turn(100);
        strip.middle_click(&page, -50.0, -50.0);
        turn(100);
        assert_eq!(strip.titles(), ["d", "b", "a", "e"]);
        strip.middle_click(&page, 4.0, 4.0);
        turn(100);
        assert_eq!(strip.titles(), ["d", "b", "a"]);
        // A split tab (GitHub issue 42): the tab in its pane is hidden, and
        // the arrow keys go past it; the tab says how many panes more.
        let (d, b, a) = (tabs.nth_page(0), tabs.nth_page(1), tabs.nth_page(2));
        strip.set_hidden(&b, true);
        strip.set_group(&d, Some(("b", 1, "d\nb")));
        assert!(strip.is_hidden(&b) && !strip.is_hidden(&a));
        assert_eq!(strip.shown_label(&d), Some(("b".into(), Some("+1".into()))));
        assert!(strip.key(&d, gdk::Key::Right, none));
        assert_eq!(strip.focused().as_deref(), Some("a"));
        assert!(strip.key(&a, gdk::Key::Left, none));
        assert_eq!(strip.focused().as_deref(), Some("d"));
        // Closing goes to the window, which closes the whole split.
        let closed = Rc::new(RefCell::new(Vec::new()));
        let seen = closed.clone();
        strip.connect_close(move |page| seen.borrow_mut().push(page.title().to_string()));
        assert!(strip.key(&d, gdk::Key::Delete, none));
        assert_eq!(*closed.borrow(), ["d"]);
        assert_eq!(strip.titles(), ["d", "b", "a"]);
        strip.set_group(&d, None);
        strip.set_hidden(&b, false);
        assert_eq!(strip.shown_label(&d), Some(("d".into(), None)));
        window.destroy();
        turn(100);
    }
}

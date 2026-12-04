// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of SSH stations in their order: the jump hosts of an SSH session,
//! the gateway of an RDP or VNC session. A station is an SSH session of the
//! tree or a host with port and user; it is added below, moved up or down
//! and removed. What the line to add one holds when the dialog is saved
//! counts as added (`stations`), so that nothing typed is lost.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use crate::chain;

use crate::i18n::gettext;
use crate::widgets;

pub struct StationList {
    pub root: gtk::Box,
    /// "Host" first, then the SSH sessions of the tree.
    kind: gtk::DropDown,
    sessions: RefCell<Vec<String>>,
    host: gtk::Entry,
    port: gtk::Entry,
    user: gtk::Entry,
    add: gtk::Button,
    list: gtk::ListBox,
    stations: RefCell<Vec<String>>,
    on_changed: RefCell<Option<Rc<dyn Fn()>>>,
}

impl StationList {
    pub fn new() -> Rc<Self> {
        let kind = gtk::DropDown::from_strings(&[&gettext("Host")]);
        kind.set_tooltip_text(Some(&gettext("A host, or an SSH session of the tree")));
        let host = gtk::Entry::builder()
            .placeholder_text(gettext("Host"))
            .hexpand(true)
            .build();
        let port = gtk::Entry::builder()
            .placeholder_text(gettext("Port"))
            .width_chars(6)
            .build();
        let user = gtk::Entry::builder()
            .placeholder_text(gettext("User"))
            .width_chars(10)
            .build();
        let add = widgets::button(crate::icons::ADD, &gettext("Add"));
        let line = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(6)
            .css_classes(["forward-add"])
            .build();
        for widget in [
            kind.upcast_ref::<gtk::Widget>(),
            host.upcast_ref(),
            port.upcast_ref(),
            user.upcast_ref(),
            add.upcast_ref(),
        ] {
            line.append(widget);
        }
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .visible(false)
            .css_classes(["boxed-list"])
            .build();
        let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
        root.append(&line);
        root.append(&list);
        let this = Rc::new(Self {
            root,
            kind,
            sessions: RefCell::default(),
            host,
            port,
            user,
            add,
            list,
            stations: RefCell::default(),
            on_changed: RefCell::default(),
        });
        let weak = Rc::downgrade(&this);
        this.add.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.add_typed();
            }
        });
        for entry in [&this.host, &this.port, &this.user] {
            let weak = Rc::downgrade(&this);
            entry.connect_changed(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.check();
                }
            });
            let weak = Rc::downgrade(&this);
            entry.connect_activate(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.add_typed();
                }
            });
        }
        let weak = Rc::downgrade(&this);
        this.kind.connect_selected_notify(move |_| {
            if let Some(this) = weak.upgrade() {
                this.check();
            }
        });
        this.check();
        this
    }

    /// The SSH sessions that may be chosen, by their aliases.
    pub fn set_sessions(self: &Rc<Self>, aliases: Vec<String>) {
        let mut names = vec![gettext("Host")];
        names.extend(aliases.iter().cloned());
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        self.kind.set_model(Some(&gtk::StringList::new(&names)));
        self.kind.set_selected(0);
        *self.sessions.borrow_mut() = aliases;
        self.show_list();
    }

    /// `f` runs whenever the stations or the line to add one change.
    pub fn connect_changed(&self, f: impl Fn() + 'static) {
        *self.on_changed.borrow_mut() = Some(Rc::new(f));
    }

    /// The session chosen in front, if one is.
    fn chosen_session(&self) -> Option<String> {
        let index = self.kind.selected() as usize;
        index
            .checked_sub(1)
            .and_then(|at| self.sessions.borrow().get(at).cloned())
    }

    /// What the line to add one holds: none if it is empty, an error if it
    /// is no station.
    pub fn typed(&self) -> Result<Option<String>, chain::NotStation> {
        if let Some(alias) = self.chosen_session() {
            return if chain::station_ok(&alias) {
                Ok(Some(alias))
            } else {
                Err(chain::NotStation)
            };
        }
        chain::from_parts(&self.host.text(), &self.port.text(), &self.user.text())
    }

    fn check(&self) {
        let session = self.chosen_session().is_some();
        for entry in [&self.host, &self.port, &self.user] {
            entry.set_visible(!session);
        }
        self.add
            .set_sensitive(self.root.is_sensitive() && matches!(self.typed(), Ok(Some(_))));
        self.changed();
    }

    fn changed(&self) {
        let handler = self.on_changed.borrow().clone();
        if let Some(handler) = handler {
            handler();
        }
    }

    fn add_typed(self: &Rc<Self>) {
        let Ok(Some(station)) = self.typed() else {
            return;
        };
        self.stations.borrow_mut().push(station);
        for entry in [&self.host, &self.port, &self.user] {
            entry.set_text("");
        }
        self.kind.set_selected(0);
        self.show_list();
        self.host.grab_focus();
    }

    /// The stations in their order, with what the line to add one holds;
    /// an error if that is no station.
    pub fn stations(&self) -> Result<Vec<String>, chain::NotStation> {
        let mut stations = self.stations.borrow().clone();
        if let Some(station) = self.typed()? {
            stations.push(station);
        }
        Ok(stations)
    }

    pub fn set(self: &Rc<Self>, stations: &[String]) {
        *self.stations.borrow_mut() = stations.to_vec();
        for entry in [&self.host, &self.port, &self.user] {
            entry.set_text("");
        }
        self.kind.set_selected(0);
        self.show_list();
    }

    fn move_station(self: &Rc<Self>, from: usize, to: usize) {
        {
            let mut stations = self.stations.borrow_mut();
            if from >= stations.len() || to >= stations.len() {
                return;
            }
            stations.swap(from, to);
        }
        self.show_list();
    }

    fn remove(self: &Rc<Self>, at: usize) {
        {
            let mut stations = self.stations.borrow_mut();
            if at >= stations.len() {
                return;
            }
            stations.remove(at);
        }
        self.show_list();
    }

    /// Rows for the stations in their order; an empty list is not shown.
    fn show_list(self: &Rc<Self>) {
        while let Some(row) = self.list.first_child() {
            self.list.remove(&row);
        }
        let stations = self.stations.borrow().clone();
        let count = stations.len();
        for (at, station) in stations.iter().enumerate() {
            let title = format!("{}. {}", at + 1, crate::ssh_config::printable(station));
            let row = adw::ActionRow::builder()
                .title(title)
                .use_markup(false)
                .build();
            if self.sessions.borrow().contains(station) {
                row.set_subtitle(&gettext("SSH session"));
            }
            let buttons = [
                (crate::icons::GO_UP, gettext("Move up"), at > 0),
                (crate::icons::GO_DOWN, gettext("Move down"), at + 1 < count),
                (crate::icons::REMOVE, gettext("Remove"), true),
            ];
            for (index, (icon, tip, possible)) in buttons.into_iter().enumerate() {
                let button = widgets::button(icon, &tip);
                button.set_valign(gtk::Align::Center);
                button.add_css_class("flat");
                button.set_sensitive(possible);
                let weak = Rc::downgrade(self);
                button.connect_clicked(move |_| {
                    let Some(this) = weak.upgrade() else { return };
                    match index {
                        0 => {
                            if let Some(up) = at.checked_sub(1) {
                                this.move_station(at, up);
                            }
                        }
                        1 => this.move_station(at, at + 1),
                        _ => this.remove(at),
                    }
                });
                row.add_suffix(&button);
            }
            self.list.append(&row);
        }
        self.list.set_visible(count > 0);
        self.check();
    }

    #[cfg(test)]
    pub fn type_host(&self, host: &str, port: &str, user: &str) {
        self.kind.set_selected(0);
        self.host.set_text(host);
        self.port.set_text(port);
        self.user.set_text(user);
    }

    #[cfg(test)]
    pub fn choose_session(&self, alias: &str) {
        let at = self.sessions.borrow().iter().position(|a| a == alias);
        let at = at.expect("session") + 1;
        self.kind.set_selected(u32::try_from(at).expect("index"));
    }

    #[cfg(test)]
    pub fn press_add(&self) {
        self.add.emit_clicked();
    }

    /// Presses a button of a row: 0 up, 1 down, 2 remove.
    #[cfg(test)]
    pub fn press(&self, at: usize, button: usize) {
        let row = self
            .list
            .row_at_index(i32::try_from(at).expect("index"))
            .and_downcast::<adw::ActionRow>()
            .expect("row");
        let mut buttons = Vec::new();
        let mut child = row.first_child();
        collect_buttons(&mut child, &mut buttons);
        buttons[button].emit_clicked();
    }

    #[cfg(test)]
    pub fn titles(&self) -> Vec<String> {
        let mut titles = Vec::new();
        let mut at = 0;
        while let Some(row) = self.list.row_at_index(at) {
            if let Some(row) = row.downcast_ref::<adw::ActionRow>() {
                titles.push(row.title().to_string());
            }
            at += 1;
        }
        titles
    }
}

#[cfg(test)]
fn collect_buttons(child: &mut Option<gtk::Widget>, buttons: &mut Vec<gtk::Button>) {
    while let Some(widget) = child.take() {
        if let Some(button) = widget.downcast_ref::<gtk::Button>() {
            buttons.push(button.clone());
        } else {
            let mut inner = widget.first_child();
            collect_buttons(&mut inner, buttons);
        }
        *child = widget.next_sibling();
    }
}

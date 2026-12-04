// SPDX-License-Identifier: GPL-3.0-or-later
//! Host suggestions below the quick-connect entry.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

const MAX: usize = 8;

#[derive(Clone)]
pub struct Suggestions {
    popover: gtk::Popover,
    list: gtk::ListBox,
    hosts: Rc<RefCell<Vec<String>>>,
    /// Set while the entry text is changed by the program.
    quiet: Rc<Cell<bool>>,
}

impl Suggestions {
    /// `on_pick` runs when a suggestion is chosen with the mouse or Enter.
    pub fn new(entry: &gtk::Entry, on_pick: impl Fn(&str) + 'static) -> Self {
        let list = gtk::ListBox::new();
        let popover = gtk::Popover::builder()
            .autohide(false)
            .has_arrow(false)
            .halign(gtk::Align::Start)
            .position(gtk::PositionType::Bottom)
            .can_focus(false)
            .css_classes(["suggestions"])
            .child(&list)
            .build();
        popover.set_parent(entry);
        let this = Self {
            popover,
            list,
            hosts: Rc::default(),
            quiet: Rc::default(),
        };
        let on_pick: Rc<dyn Fn(&str)> = Rc::new(on_pick);
        this.list.connect_row_activated(glib::clone!(
            #[weak(rename_to = popover)]
            this.popover,
            #[strong]
            on_pick,
            move |_, row| {
                popover.popdown();
                if let Some(label) = row.child().and_downcast::<gtk::Label>() {
                    on_pick(&label.label());
                }
            }
        ));
        entry.connect_changed(glib::clone!(
            #[strong]
            this,
            move |entry| this.update(&entry.text())
        ));
        let keys = gtk::EventControllerKey::new();
        // Before the entry's own Enter binding, which would emit "activate".
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(glib::clone!(
            #[strong]
            this,
            move |_, key, _, _| this.key(key, &on_pick)
        ));
        entry.add_controller(keys);
        let focus = gtk::EventControllerFocus::new();
        focus.connect_leave(glib::clone!(
            #[strong(rename_to = popover)]
            this.popover,
            move |_| popover.popdown()
        ));
        entry.add_controller(focus);
        this
    }

    pub fn set_hosts(&self, hosts: Vec<String>) {
        *self.hosts.borrow_mut() = hosts;
    }

    /// Popovers must be detached before their parent is destroyed.
    pub fn detach(&self) {
        self.popover.unparent();
    }

    /// Runs `change` without reacting to the entry's "changed" signal.
    pub fn quietly(&self, change: impl FnOnce()) {
        self.quiet.set(true);
        change();
        self.quiet.set(false);
        self.popover.popdown();
    }

    fn update(&self, text: &str) {
        if self.quiet.get() {
            return;
        }
        self.list.remove_all();
        let text = text.trim().to_lowercase();
        let mut found = 0;
        if !text.is_empty() {
            for host in self.hosts.borrow().iter() {
                if found < MAX && host.to_lowercase().contains(&text) {
                    let label = gtk::Label::builder().label(host).xalign(0.0).build();
                    self.list.append(&label);
                    found += 1;
                }
            }
        }
        if found > 0 {
            self.popover.popup();
        } else {
            self.popover.popdown();
        }
    }

    fn key(&self, key: gdk::Key, on_pick: &Rc<dyn Fn(&str)>) -> glib::Propagation {
        if !self.popover.is_visible() {
            return glib::Propagation::Proceed;
        }
        let index = self.list.selected_row().map(|row| row.index());
        match key {
            gdk::Key::Down | gdk::Key::Up => {
                let next = match (key, index) {
                    (gdk::Key::Down, None) => 0,
                    (gdk::Key::Down, Some(i)) => i + 1,
                    (_, Some(i)) => i - 1,
                    (_, None) => -1,
                };
                if next < 0 {
                    self.list.unselect_all();
                } else if let Some(row) = self.list.row_at_index(next) {
                    self.list.select_row(Some(&row));
                }
                glib::Propagation::Stop
            }
            gdk::Key::Escape => {
                self.popover.popdown();
                glib::Propagation::Stop
            }
            gdk::Key::Return | gdk::Key::KP_Enter => {
                let label = self
                    .list
                    .selected_row()
                    .and_then(|row| row.child())
                    .and_downcast::<gtk::Label>();
                match label {
                    Some(label) => {
                        self.popover.popdown();
                        on_pick(&label.label());
                        glib::Propagation::Stop
                    }
                    None => glib::Propagation::Proceed,
                }
            }
            _ => glib::Propagation::Proceed,
        }
    }

    #[cfg(test)]
    pub fn visible_hosts(&self) -> Vec<String> {
        let mut hosts = Vec::new();
        let mut index = 0;
        while let Some(row) = self.list.row_at_index(index) {
            hosts.extend(
                row.child()
                    .and_downcast::<gtk::Label>()
                    .map(|l| l.label().to_string()),
            );
            index += 1;
        }
        hosts
    }
}

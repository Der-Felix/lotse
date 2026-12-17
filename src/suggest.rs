// SPDX-License-Identifier: GPL-3.0-or-later
//! Suggestions below an entry: hosts below the quick-connect entry, the
//! folders of the sessions below the entry of a folder (GitHub issue 52).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::i18n::gettext;

/// Suggestions shown for a typed text.
const MAX: usize = 8;

/// The list is scrolled beyond this height, when all are shown.
const MAX_HEIGHT: i32 = 320;

#[derive(Clone)]
pub struct Suggestions {
    popover: gtk::Popover,
    list: gtk::ListBox,
    /// What may be suggested, in the order shown.
    items: Rc<RefCell<Vec<String>>>,
    /// Set while the entry text is changed by the program.
    quiet: Rc<Cell<bool>>,
    /// The down arrow shows every item while the list is closed.
    on_down_all: Rc<Cell<bool>>,
}

impl Suggestions {
    /// `on_pick` runs when a suggestion is chosen with the mouse or Enter.
    pub fn new(entry: &gtk::Entry, on_pick: impl Fn(&str) + 'static) -> Self {
        let list = gtk::ListBox::new();
        let scrolled = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .max_content_height(MAX_HEIGHT)
            .child(&list)
            .build();
        let popover = gtk::Popover::builder()
            .autohide(false)
            .has_arrow(false)
            .halign(gtk::Align::Start)
            .position(gtk::PositionType::Bottom)
            .can_focus(false)
            .css_classes(["suggestions"])
            .child(&scrolled)
            .build();
        popover.set_parent(entry);
        // A popover must leave its parent before that is finalized.
        entry.connect_destroy(glib::clone!(
            #[weak]
            popover,
            move |_| {
                if popover.parent().is_some() {
                    popover.unparent();
                }
            }
        ));
        let this = Self {
            popover,
            list,
            items: Rc::default(),
            quiet: Rc::default(),
            on_down_all: Rc::default(),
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
        *self.items.borrow_mut() = hosts;
    }

    /// Popovers must be detached before their parent is destroyed.
    pub fn detach(&self) {
        if self.popover.parent().is_some() {
            self.popover.unparent();
        }
    }

    /// Shows every item, whatever the entry says.
    pub fn show_all(&self) {
        let items = self.items.borrow().clone();
        self.show(&items);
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
        let shown = matching(&self.items.borrow(), text, self.on_down_all.get());
        self.show(&shown);
    }

    fn show(&self, items: &[String]) {
        self.list.remove_all();
        for item in items {
            let label = gtk::Label::builder().label(item).xalign(0.0).build();
            self.list.append(&label);
        }
        if items.is_empty() {
            self.popover.popdown();
        } else {
            self.popover.popup();
        }
    }

    fn key(&self, key: gdk::Key, on_pick: &Rc<dyn Fn(&str)>) -> glib::Propagation {
        // An entry for folders opens its whole list with the down arrow.
        if key == gdk::Key::Down && !self.popover.is_visible() && self.on_down_all.get() {
            self.show_all();
            return glib::Propagation::Stop;
        }
        let index = self.list.selected_row().map(|row| row.index());
        match key {
            _ if !self.popover.is_visible() => glib::Propagation::Proceed,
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

    /// Suggestions for an entry of a folder ("A/B"), from `folders` (GitHub
    /// issue 52). A typed text shows the folders that contain it; the down
    /// arrow, or the symbol at the end of the entry, shows them all. A new
    /// folder can still be typed.
    pub fn folders(entry: &gtk::Entry, folders: Vec<String>) -> Self {
        let this = Self::new(
            entry,
            glib::clone!(
                #[weak]
                entry,
                move |folder| {
                    // The folders below it are offered next, if any.
                    entry.set_text(folder);
                    entry.set_position(-1);
                }
            ),
        );
        this.on_down_all.set(true);
        this.set_hosts(folders);
        entry.set_secondary_icon_name(Some(crate::icons::PAN_DOWN));
        entry.set_secondary_icon_tooltip_text(Some(&gettext("Show Folders")));
        entry.set_secondary_icon_activatable(true);
        entry.connect_icon_press(glib::clone!(
            #[strong]
            this,
            move |entry, position| {
                if position == gtk::EntryIconPosition::Secondary {
                    if this.popover.is_visible() {
                        this.popover.popdown();
                    } else {
                        entry.grab_focus_without_selecting();
                        this.show_all();
                    }
                }
            }
        ));
        this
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

/// The items that contain `text`, the first `MAX` of them; none for no text.
/// With `skip_exact`, an item that is the text itself is not offered again:
/// it was just picked or typed in full.
fn matching(items: &[String], text: &str, skip_exact: bool) -> Vec<String> {
    let text = text.trim().to_lowercase();
    if text.is_empty() {
        return Vec::new();
    }
    items
        .iter()
        .filter(|item| {
            let item = item.to_lowercase();
            item.contains(&text) && !(skip_exact && item == text)
        })
        .take(MAX)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::matching;

    #[test]
    fn suggestions_contain_the_text_and_skip_what_is_typed_in_full() {
        let items: Vec<String> = ["Office", "Office/Floor 1", "Home", "Lab/office-old"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(matching(&items, "  ", false).is_empty());
        assert_eq!(
            matching(&items, "office", false),
            ["Office", "Office/Floor 1", "Lab/office-old"]
        );
        // A picked folder offers only what is below it, or like it.
        assert_eq!(
            matching(&items, "Office", true),
            ["Office/Floor 1", "Lab/office-old"]
        );
        assert!(matching(&items, "home", true).is_empty());
        let many: Vec<String> = (0..20).map(|i| format!("F{i}")).collect();
        assert_eq!(matching(&many, "f", false).len(), super::MAX);
    }
}

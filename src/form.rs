// SPDX-License-Identifier: GPL-3.0-or-later
//! A form of fields in two columns, each label right-aligned before its
//! field. A hidden field takes its label with it, and the fields after it
//! close up, so that the form has no gaps.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

/// One place of the form.
struct Item {
    label: Option<gtk::Widget>,
    field: gtk::Widget,
    /// Over the whole width, in a line of its own.
    wide: bool,
}

pub struct Form {
    grid: gtk::Grid,
    items: RefCell<Vec<Item>>,
    /// The labels, shared with other forms that should line up.
    labels: gtk::SizeGroup,
    /// The fields of both columns, shared as well: every column of every
    /// form begins at the same place.
    fields: gtk::SizeGroup,
}

/// A label for a field: right-aligned, and named by the field for the
/// screen reader and the mnemonic.
pub fn label(text: &str, field: &impl IsA<gtk::Widget>) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .use_underline(true)
        .xalign(1.0)
        .halign(gtk::Align::End)
        .valign(gtk::Align::Center)
        .css_classes(["form-label"])
        .build();
    label.set_mnemonic_widget(Some(field));
    label
}

impl Form {
    /// `labels` and `fields` line up the labels and the fields with those
    /// of other forms.
    pub fn new(labels: &gtk::SizeGroup, fields: &gtk::SizeGroup) -> Rc<Self> {
        let grid = gtk::Grid::builder()
            .column_spacing(12)
            .row_spacing(8)
            .css_classes(["form"])
            .build();
        Rc::new(Self {
            grid,
            items: RefCell::default(),
            labels: labels.clone(),
            fields: fields.clone(),
        })
    }

    pub fn widget(&self) -> &gtk::Grid {
        &self.grid
    }

    /// A field with its label, in the next free column.
    pub fn add(self: &Rc<Self>, text: &str, field: &impl IsA<gtk::Widget>) -> gtk::Label {
        let label = label(text, field);
        self.push(Some(label.clone().upcast()), field.as_ref().clone(), false);
        label
    }

    /// A field over the whole width, with or without a label.
    pub fn add_wide(self: &Rc<Self>, text: Option<&str>, field: &impl IsA<gtk::Widget>) {
        // At the top of a field of several lines, level with its first.
        let label = text.map(|text| {
            let label = label(text, field);
            label.set_valign(gtk::Align::Start);
            label.add_css_class("wide");
            label.upcast()
        });
        self.push(label, field.as_ref().clone(), true);
    }

    fn push(self: &Rc<Self>, label: Option<gtk::Widget>, field: gtk::Widget, wide: bool) {
        field.set_hexpand(true);
        if let Some(label) = &label {
            field
                .bind_property("visible", label, "visible")
                .sync_create()
                .build();
            self.grid.attach(label, 0, 0, 1, 1);
            self.labels.add_widget(label);
        }
        // A switch keeps its own size; its column gets the width from the
        // other fields in it.
        if !wide && !field.is::<gtk::Switch>() {
            self.fields.add_widget(&field);
        }
        self.grid.attach(&field, 0, 0, 1, 1);
        let weak = Rc::downgrade(self);
        field.connect_visible_notify(move |_| {
            if let Some(this) = weak.upgrade() {
                this.arrange();
            }
        });
        self.items.borrow_mut().push(Item { label, field, wide });
        self.arrange();
    }

    /// Puts the shown fields one after the other: two in a line, a wide one
    /// in a line of its own. Only what moves is moved, so that a field keeps
    /// the focus.
    fn arrange(&self) {
        let place = |widget: &gtk::Widget, column: i32, row: i32, width: i32| {
            let child = self.grid.layout_manager().map(|m| m.layout_child(widget));
            let Some(child) = child.and_downcast::<gtk::GridLayoutChild>() else {
                return;
            };
            if (child.column(), child.row(), child.column_span()) != (column, row, width) {
                child.set_column(column);
                child.set_row(row);
                child.set_column_span(width);
            }
        };
        let (mut row, mut column) = (0, 0);
        // Hidden ones below all others, where they take no room.
        let mut hidden = 1000;
        for item in self.items.borrow().iter() {
            if !item.field.is_visible() {
                if let Some(label) = &item.label {
                    place(label, 0, hidden, 1);
                }
                place(&item.field, 1, hidden, 1);
                hidden += 1;
                continue;
            }
            if item.wide {
                if column != 0 {
                    row += 1;
                    column = 0;
                }
                match &item.label {
                    Some(label) => {
                        place(label, 0, row, 1);
                        place(&item.field, 1, row, 3);
                    }
                    None => place(&item.field, 0, row, 4),
                }
                row += 1;
                continue;
            }
            if let Some(label) = &item.label {
                place(label, column * 2, row, 1);
            }
            place(&item.field, column * 2 + 1, row, 1);
            column += 1;
            if column == 2 {
                column = 0;
                row += 1;
            }
        }
    }

    /// The labels of the shown fields, in the order of the form.
    #[cfg(test)]
    pub fn shown(&self) -> Vec<(String, gtk::Widget)> {
        let items = self.items.borrow();
        items
            .iter()
            .filter(|item| item.field.is_visible())
            .filter_map(|item| {
                let label = item.label.clone().and_downcast::<gtk::Label>()?;
                Some((label.text().to_string(), item.field.clone()))
            })
            .collect()
    }

    /// Where a field is: column and line.
    #[cfg(test)]
    pub fn position(&self, field: &impl IsA<gtk::Widget>) -> Option<(i32, i32)> {
        let manager = self.grid.layout_manager()?;
        let child = manager.layout_child(field);
        let child = child.downcast::<gtk::GridLayoutChild>().ok()?;
        Some((child.column(), child.row()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run with: scripts/ui-test.sh. Hidden fields leave no gap, and their
    /// labels go with them.
    #[test]
    #[ignore = "needs a display"]
    fn the_shown_fields_close_up() {
        gtk::init().expect("display");
        let group = || gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        let form = Form::new(&group(), &group());
        let entries: Vec<gtk::Entry> = (0..5).map(|_| gtk::Entry::new()).collect();
        for (index, entry) in entries.iter().enumerate() {
            form.add(&format!("Field {index}"), entry);
        }
        let wide = gtk::Label::new(Some("note"));
        form.add_wide(None, &wide);
        let at = |entry: &gtk::Entry| form.position(entry);
        assert_eq!(at(&entries[0]), Some((1, 0)));
        assert_eq!(at(&entries[1]), Some((3, 0)));
        assert_eq!(at(&entries[2]), Some((1, 1)));
        assert_eq!(form.position(&wide), Some((0, 3)));
        entries[1].set_visible(false);
        assert_eq!(at(&entries[2]), Some((3, 0)));
        assert_eq!(at(&entries[3]), Some((1, 1)));
        assert_eq!(at(&entries[4]), Some((3, 1)));
        assert_eq!(form.position(&wide), Some((0, 2)));
        let labels: Vec<String> = form.shown().into_iter().map(|(text, _)| text).collect();
        let label = entries[0].prev_sibling().and_downcast::<gtk::Label>();
        let label = label.expect("label");
        assert_eq!((label.xalign(), label.halign()), (1.0, gtk::Align::End));
        assert_eq!(labels, ["Field 0", "Field 2", "Field 3", "Field 4"]);
        entries[1].set_visible(true);
        assert_eq!(at(&entries[1]), Some((3, 0)));
    }
}

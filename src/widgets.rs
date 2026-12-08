// SPDX-License-Identifier: GPL-3.0-or-later
//! Buttons that show a symbol and a text. A button with a symbol alone is for
//! places without room, and carries a tooltip. And the click beside a dialog
//! that closes it. And the report at the end of an import or export.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::graphene;

use crate::i18n::gettext;

/// The name of the gesture of `close_beside`, by which the tests find it.
pub const BESIDE: &str = "lotse-beside";

/// The class of a part of a dialog that is saved as soon as it changes: no
/// input that closing would lose.
pub const SAVED_AT_ONCE: &str = "saved-at-once";

/// Lets a click beside the dialog close it, as Escape does. For a dialog
/// without input of its own. Dialogs that ask a question get none of this.
pub fn close_beside(dialog: &impl IsA<adw::Dialog>) {
    add_beside(dialog.upcast_ref(), |_| false);
}

/// The same for a dialog with input: it stays open once its fields, or what
/// `more` says about the rest, differ from when it was shown, so that no
/// click loses input.
pub fn close_beside_unchanged(dialog: &impl IsA<adw::Dialog>, more: impl Fn() -> String + 'static) {
    let dialog = dialog.upcast_ref::<adw::Dialog>();
    // As a bottom sheet, in a small window, libadwaita would close it by
    // itself and not ask.
    dialog.set_presentation_mode(adw::DialogPresentationMode::Floating);
    let state = Rc::new(move |dialog: &adw::Dialog| {
        let mut state = values(dialog);
        state.push(more());
        state
    });
    let shown: Rc<RefCell<Option<Vec<String>>>> = Rc::default();
    let (first, take) = (shown.clone(), state.clone());
    // What a dialog holds is filled in before it is shown. Not later in an
    // idle: while a dialog moves in, that may wait.
    dialog.connect_map(move |dialog| {
        if first.borrow().is_none() {
            first.replace(Some(take(dialog)));
        }
    });
    add_beside(dialog, move |dialog| {
        let shown = shown.borrow();
        shown.as_ref().is_some_and(|shown| *shown != state(dialog))
    });
}

fn add_beside(dialog: &adw::Dialog, changed: impl Fn(&adw::Dialog) -> bool + 'static) {
    let click = gtk::GestureClick::new();
    click.set_name(Some(BESIDE));
    click.set_propagation_phase(gtk::PropagationPhase::Capture);
    // A drag from a field to beside the dialog is no click beside it.
    let began = Rc::new(Cell::new(false));
    let pressed = began.clone();
    click.connect_pressed(move |click, _, x, y| {
        if let Some(dialog) = click.widget().and_downcast::<adw::Dialog>() {
            pressed.set(is_beside(&dialog, click, x, y));
        }
    });
    click.connect_released(move |click, _, x, y| {
        let Some(dialog) = click.widget().and_downcast::<adw::Dialog>() else {
            return;
        };
        if began.take() && is_beside(&dialog, click, x, y) && !changed(&dialog) {
            dialog.close();
        }
    });
    dialog.add_controller(click);
}

/// Whether the point of the dialog, which covers its window, is outside of
/// what it shows. A list that opens from a field may reach beyond that, but
/// is a surface of its own.
fn is_beside(dialog: &adw::Dialog, click: &gtk::GestureClick, x: f64, y: f64) -> bool {
    let surface = click.current_event().and_then(|event| event.surface());
    let own = dialog.native().and_then(|native| native.surface());
    if surface.is_some() && surface != own {
        return false;
    }
    let point = graphene::Point::new(x as f32, y as f32);
    dialog
        .child()
        .and_then(|child| child.compute_bounds(dialog))
        .is_some_and(|bounds| !bounds.contains_point(&point))
}

/// What the fields of the dialog hold, in their order.
fn values(dialog: &adw::Dialog) -> Vec<String> {
    fn below(widget: &gtk::Widget, found: &mut Vec<String>) {
        // Which tab is in front is no input.
        if widget.is::<adw::ViewSwitcher>() || widget.has_css_class(SAVED_AT_ONCE) {
            return;
        }
        if let Some(list) = widget.downcast_ref::<gtk::DropDown>() {
            found.push(list.selected().to_string());
            return;
        }
        if let Some(font) = widget.downcast_ref::<gtk::FontDialogButton>() {
            let font = font.font_desc().map(|font| font.to_str().to_string());
            found.push(font.unwrap_or_default());
            return;
        }
        if let Some(text) = widget.downcast_ref::<gtk::Text>() {
            found.push(text.text().to_string());
        } else if let Some(view) = widget.downcast_ref::<gtk::TextView>() {
            let buffer = view.buffer();
            let (start, end) = buffer.bounds();
            found.push(buffer.text(&start, &end, true).to_string());
        } else if let Some(check) = widget.downcast_ref::<gtk::CheckButton>() {
            found.push(check.is_active().to_string());
        } else if let Some(switch) = widget.downcast_ref::<gtk::Switch>() {
            found.push(switch.is_active().to_string());
        } else if let Some(toggle) = widget.downcast_ref::<gtk::ToggleButton>() {
            found.push(toggle.is_active().to_string());
        }
        let mut next = widget.first_child();
        while let Some(child) = next {
            below(&child, found);
            next = child.next_sibling();
        }
    }
    let mut found = Vec::new();
    if let Some(child) = dialog.child() {
        below(&child, &mut found);
    }
    found
}

/// What a button shows: its symbol in front of its text. An underscore marks
/// the key for Alt.
pub fn content(icon: &str, text: &str) -> adw::ButtonContent {
    adw::ButtonContent::builder()
        .icon_name(icon)
        .label(text)
        .use_underline(true)
        .build()
}

pub fn button(icon: &str, text: &str) -> gtk::Button {
    gtk::Button::builder().child(&content(icon, text)).build()
}

pub fn toggle(icon: &str, text: &str) -> gtk::ToggleButton {
    gtk::ToggleButton::builder()
        .child(&content(icon, text))
        .build()
}

/// Changes the text of a button made here.
pub fn set_text(button: &impl IsA<gtk::Button>, text: &str) {
    let content = button.as_ref().child().and_downcast::<adw::ButtonContent>();
    if let Some(content) = content {
        content.set_label(text);
    }
}

/// The text of a button, made here or plain.
#[cfg(test)]
pub fn text(button: &impl IsA<gtk::Button>) -> Option<String> {
    let button = button.as_ref();
    let content = button.child().and_downcast::<adw::ButtonContent>();
    content
        .map(|content| content.label().to_string())
        .or_else(|| button.label().map(Into::into))
}

/// What an empty list shows: a symbol and one sentence.
pub fn empty_state(icon: &str, text: &str) -> gtk::Box {
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(32);
    let label = gtk::Label::builder()
        .label(text)
        .wrap(true)
        .justify(gtk::Justification::Center)
        .build();
    let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
    root.add_css_class("empty-state");
    root.set_valign(gtk::Align::Center);
    root.append(&image);
    root.append(&label);
    root
}

/// An empty list where room is short: a small symbol and its sentence in
/// one line.
pub fn empty_line(icon: &str, text: &str) -> gtk::Box {
    let root = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    root.add_css_class("empty-line");
    root.set_halign(gtk::Align::Center);
    root.append(&gtk::Image::from_icon_name(icon));
    root.append(&gtk::Label::builder().label(text).wrap(true).build());
    root
}

/// A symbol before a text, outside of a button (`content` is for buttons).
pub fn icon_label(icon: &str, text: &str) -> gtk::Box {
    let root = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    root.append(&gtk::Image::from_icon_name(icon));
    root.append(&gtk::Label::new(Some(text)));
    root
}

/// The report at the end of an import or export: its text can be selected
/// and copied, as elsewhere in Lotse (GitHub issue 10), and scrolls where it
/// is long. The response "close" closes it.
pub fn report_dialog(heading: &str, text: &str) -> adw::AlertDialog {
    let label = gtk::Label::builder()
        .label(text)
        .selectable(true)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .xalign(0.0)
        .yalign(0.0)
        .build();
    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(360)
        .child(&label)
        .build();
    let alert = adw::AlertDialog::builder()
        .heading(heading)
        .extra_child(&scrolled)
        .build();
    alert.add_response("close", &gettext("_Close"));
    // The button has the focus, not the text: a selectable label that gets
    // it would select all of it.
    alert.set_default_response(Some("close"));
    alert.set_close_response("close");
    alert
}

/// The text of a `report_dialog`, if it can be selected.
#[cfg(test)]
pub fn report_of(alert: &adw::AlertDialog) -> Option<String> {
    fn label_in(widget: &gtk::Widget) -> Option<gtk::Label> {
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            return Some(label.clone());
        }
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(label) = label_in(&widget) {
                return Some(label);
            }
            child = widget.next_sibling();
        }
        None
    }
    let label = label_in(&alert.extra_child()?)?;
    label.is_selectable().then(|| label.label().to_string())
}

/// A row that shows its symbol in front of its text.
pub fn with_icons(icons: &'static [&'static str]) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        content.append(&gtk::Image::new());
        content.append(&gtk::Label::new(None));
        if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
            item.set_child(Some(&content));
        }
    });
    factory.connect_bind(move |_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let text = item.item().and_downcast::<gtk::StringObject>();
        let icon = item.child().and_then(|content| content.first_child());
        let label = icon.as_ref().and_then(|icon| icon.next_sibling());
        let name = icons.get(item.position() as usize).copied();
        let name = name.filter(|name| !name.is_empty());
        if let Some(icon) = icon.and_downcast::<gtk::Image>() {
            // No empty image: an entry without a symbol keeps its room.
            icon.set_icon_name(name);
            icon.set_visible(name.is_some());
        }
        if let (Some(label), Some(text)) = (label.and_downcast::<gtk::Label>(), text) {
            label.set_label(&text.string());
            // The 16 px of a symbol and the 8 px after it.
            label.set_margin_start(if name.is_some() { 0 } else { 24 });
        }
    });
    factory
}

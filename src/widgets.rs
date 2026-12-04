// SPDX-License-Identifier: GPL-3.0-or-later
//! Buttons that show a symbol and a text. A button with a symbol alone is for
//! places without room, and carries a tooltip.

use adw::prelude::*;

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

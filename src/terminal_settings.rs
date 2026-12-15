// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog for how the terminals look: colors and font.

use std::rc::Rc;

use adw::prelude::*;
use gtk::pango;

use crate::i18n::gettext;
use crate::settings::{TERMINAL_FONT, TerminalColors};
use crate::widgets;

pub struct TerminalSettings {
    dialog: adw::Dialog,
    colors: adw::ComboRow,
    /// What the list of colors offers, in its order.
    choices: Vec<TerminalColors>,
    font: gtk::FontDialogButton,
}

/// A font chooser that offers only fonts in which all characters are equally
/// wide.
pub fn font_dialog() -> gtk::FontDialog {
    let fixed = gtk::CustomFilter::new(|item| {
        let family = item.downcast_ref::<pango::FontFamily>();
        let face = item.downcast_ref::<pango::FontFace>();
        let family = family.cloned().or_else(|| face.map(|face| face.family()));
        family.is_some_and(|family| family.is_monospace())
    });
    gtk::FontDialog::builder()
        .title(gettext("Font of the Terminals"))
        .modal(true)
        .filter(&fixed)
        .build()
}

impl TerminalSettings {
    /// `on_change` runs with every change, which applies at once.
    pub fn new(
        colors: TerminalColors,
        font: &str,
        on_change: impl Fn(TerminalColors, String) + 'static,
    ) -> Rc<Self> {
        let (choices, names): (Vec<TerminalColors>, Vec<String>) =
            crate::theme::color_choices().into_iter().unzip();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let chosen = choices.iter().position(|c| *c == colors);
        let colors = adw::ComboRow::builder()
            .title(gettext("Colors"))
            .model(&gtk::StringList::new(&names))
            .selected(chosen.and_then(|i| u32::try_from(i).ok()).unwrap_or(0))
            .build();
        let font_button = gtk::FontDialogButton::builder()
            .dialog(&font_dialog())
            .font_desc(&pango::FontDescription::from_string(font))
            .valign(gtk::Align::Center)
            .build();
        let reset = widgets::button(crate::icons::UNDO, &gettext("Default"));
        reset.set_valign(gtk::Align::Center);
        let font_row = adw::ActionRow::builder().title(gettext("Font")).build();
        font_row.add_suffix(&font_button);
        font_row.add_suffix(&reset);
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        list.append(&colors);
        list.append(&font_row);
        let intro = crate::help::intro(&gettext(
            "Colors and font of the terminal tabs. A change applies at once and is kept; a session can have its own in its dialog.",
        ));
        intro.set_margin_top(12);
        intro.set_margin_start(12);
        intro.set_margin_end(12);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&intro);
        content.append(&list);
        let header = adw::HeaderBar::new();
        header.pack_end(&crate::help::button(crate::help::SETTINGS));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&content));
        let dialog = adw::Dialog::builder()
            .title(gettext("Terminal"))
            .content_width(460)
            .child(&view)
            .build();
        crate::widgets::close_beside(&dialog);
        let this = Rc::new(Self {
            dialog,
            colors,
            choices,
            font: font_button,
        });
        let weak = Rc::downgrade(&this);
        let changed: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(this) = weak.upgrade() {
                on_change(this.chosen_colors(), this.chosen_font());
            }
        });
        this.colors.connect_selected_notify({
            let changed = changed.clone();
            move |_| changed()
        });
        this.font.connect_font_desc_notify({
            let changed = changed.clone();
            move |_| changed()
        });
        let weak = Rc::downgrade(&this);
        reset.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.set_font(TERMINAL_FONT);
            }
        });
        // The dialog keeps its state alive while it is shown.
        let keep = std::cell::RefCell::new(Some(this.clone()));
        this.dialog.connect_closed(move |_| {
            keep.take();
        });
        this
    }

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
    }

    fn chosen_colors(&self) -> TerminalColors {
        let chosen = self.choices.get(self.colors.selected() as usize);
        chosen.cloned().unwrap_or_default()
    }

    fn chosen_font(&self) -> String {
        let font = self.font.font_desc();
        font.map_or_else(|| TERMINAL_FONT.to_owned(), |font| font.to_string())
    }

    pub fn set_font(&self, font: &str) {
        self.font
            .set_font_desc(&pango::FontDescription::from_string(font));
    }

    #[cfg(test)]
    pub fn choose_colors(&self, colors: TerminalColors) {
        let index = self.choices.iter().position(|c| *c == colors);
        self.colors
            .set_selected(index.and_then(|i| u32::try_from(i).ok()).unwrap_or(0));
    }

    #[cfg(test)]
    pub fn close(&self) {
        self.dialog.force_close();
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! The font chooser for the terminals, which the settings window and the
//! session dialog share.

use gtk::pango;
use gtk::prelude::*;

use crate::i18n::gettext;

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

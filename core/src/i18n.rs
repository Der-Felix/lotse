// SPDX-License-Identifier: GPL-3.0-or-later
//! Translations. This crate does not know how they are looked up; the program
//! tells it at startup.

use std::sync::OnceLock;

pub type Translator = fn(&str) -> String;

static TRANSLATOR: OnceLock<Translator> = OnceLock::new();

/// Sets the lookup. Only the first call counts.
pub fn set_translator(translator: Translator) {
    let _ = TRANSLATOR.set(translator);
}

/// Translates a source string; without a translator it stays as it is.
pub fn gettext(msgid: &str) -> String {
    match TRANSLATOR.get() {
        Some(translate) => translate(msgid),
        None => msgid.to_owned(),
    }
}

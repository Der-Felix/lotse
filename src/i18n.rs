// SPDX-License-Identifier: GPL-3.0-or-later
//! Thin gettext layer: glib for lookups, the platform for binding the domain.

use crate::platform;

const DOMAIN: &str = "lotse";

/// Selects the locale and binds the translation domain.
/// Must run before any other thread is started.
pub fn init() {
    lotse_core::i18n::set_translator(gettext);
    platform::bind_translations(DOMAIN, &platform::paths().locale());
}

/// Translates a source string.
pub fn gettext(msgid: &str) -> String {
    gtk::glib::dgettext(Some(DOMAIN), msgid).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run with: scripts/ui-test.sh, which builds the German catalog.
    #[test]
    #[ignore = "needs LOTSE_LOCALEDIR and a German locale"]
    fn german_translation_is_used() {
        assert!(std::env::var_os("LOTSE_LOCALEDIR").is_some());
        init();
        assert_eq!(gettext("Settings"), "Einstellungen");
    }

    /// The core has no lookup of its own.
    #[test]
    #[ignore = "needs LOTSE_LOCALEDIR and a German locale"]
    fn german_translation_reaches_the_core() {
        let message = || lotse_core::ssh::TargetError::Empty.message();
        assert_eq!(message(), "Enter a host.");
        init();
        assert_ne!(message(), "Enter a host.");
        assert_eq!(message(), gettext("Enter a host."));
    }
}

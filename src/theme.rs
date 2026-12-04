// SPDX-License-Identifier: GPL-3.0-or-later
//! Stylesheet and color scheme. VTE does not read CSS, so the terminal colors
//! are taken from the `--term-*` variables of the same stylesheet.

use gtk::{gdk, gio, glib};

use crate::settings::{Scheme, TerminalColors};
use crate::terminal::Look;

const CSS: &str = include_str!("../data/style.css");

/// Where Lotse's own symbols are, in the bundle that build.rs makes.
const ICONS: &str = "/io/github/der_felix/lotse/icons";

pub fn install() {
    // Compiled in: it cannot be missing at run time.
    if let Err(err) = gio::resources_register_include!("lotse.gresource") {
        glib::g_warning!("lotse", "symbols not available: {err}");
    }
    if let Some(display) = gdk::Display::default() {
        gtk::IconTheme::for_display(&display).add_resource_path(ICONS);
        crate::icons::watch_theme(&display);
    }
    let provider = gtk::CssProvider::new();
    provider.load_from_string(CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

pub fn apply_scheme(scheme: Scheme) {
    adw::StyleManager::default().set_color_scheme(match scheme {
        Scheme::Dark => adw::ColorScheme::ForceDark,
        Scheme::System => adw::ColorScheme::Default,
        Scheme::Light => adw::ColorScheme::ForceLight,
    });
}

/// Foreground, background and the 16 colors of a scheme that is not in the
/// stylesheet.
type Scheme16 = (&'static str, &'static str, [&'static str; 16]);

const LIGHT: Scheme16 = (
    "#1d1f21",
    "#ffffff",
    [
        "#000000", "#c01c28", "#26a269", "#a2734c", "#12488b", "#a347ba", "#2aa1b3", "#d0cfcc",
        "#5e5c64", "#f66151", "#33d17a", "#e9ad0c", "#2a7bde", "#c061cb", "#33c7de", "#ffffff",
    ],
);
const SOLARIZED: [&str; 16] = [
    "#073642", "#dc322f", "#859900", "#b58900", "#268bd2", "#d33682", "#2aa198", "#eee8d5",
    "#002b36", "#cb4b16", "#586e75", "#657b83", "#839496", "#6c71c4", "#93a1a1", "#fdf6e3",
];
const SOLARIZED_DARK: Scheme16 = ("#839496", "#002b36", SOLARIZED);
const SOLARIZED_LIGHT: Scheme16 = ("#657b83", "#fdf6e3", SOLARIZED);

/// The value of the CSS variable `--term-<name>` as it is written.
fn variable_text(name: &str) -> Option<&'static str> {
    let key = format!("--term-{name}:");
    let (_, rest) = CSS.split_once(&key)?;
    let (value, _) = rest.split_once(';')?;
    Some(value.trim())
}

/// How the terminals look with these settings. The dark colors are the ones of
/// the stylesheet.
pub fn terminal_look(colors: TerminalColors, font: &str) -> Look {
    let fixed = |(foreground, background, palette): Scheme16| Look {
        font: font.to_owned(),
        foreground: foreground.to_owned(),
        background: background.to_owned(),
        palette: palette.iter().map(|c| (*c).to_owned()).collect(),
    };
    match colors {
        TerminalColors::Dark => {
            let text = |name: &str| variable_text(name).unwrap_or_default().to_owned();
            Look {
                font: font.to_owned(),
                foreground: text("fg"),
                background: text("bg"),
                palette: (0..16).map(|i| text(&i.to_string())).collect(),
            }
        }
        TerminalColors::Light => fixed(LIGHT),
        TerminalColors::SolarizedDark => fixed(SOLARIZED_DARK),
        TerminalColors::SolarizedLight => fixed(SOLARIZED_LIGHT),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stylesheet_defines_all_terminal_colors() {
        let look = terminal_look(TerminalColors::Dark, "Monospace 11");
        let color = |text: &String| gdk::RGBA::parse(text.as_str()).ok();
        let colors = look.palette.iter().filter_map(color);
        assert_eq!(colors.count(), 16);
        assert_eq!(color(&look.foreground), gdk::RGBA::parse("#cfd4dc").ok());
        assert_eq!(color(&look.background), gdk::RGBA::parse("#0f1115").ok());
    }

    #[test]
    fn every_scheme_is_complete_and_readable() {
        let color = |text: &String| gdk::RGBA::parse(text.as_str()).expect("color");
        for colors in TerminalColors::ALL {
            let look = terminal_look(colors, "Hack 10");
            assert_eq!(look.font, "Hack 10");
            assert_eq!(look.palette.len(), 16, "{colors:?}");
            look.palette.iter().for_each(|c| {
                color(c);
            });
            // Text must stand out from its background.
            let light = |c: gdk::RGBA| 0.2126 * c.red() + 0.7152 * c.green() + 0.0722 * c.blue();
            let contrast = (light(color(&look.foreground)) - light(color(&look.background))).abs();
            assert!(contrast > 0.3, "{colors:?}: {contrast}");
        }
        let dark = terminal_look(TerminalColors::Dark, "x");
        let light = terminal_look(TerminalColors::Light, "x");
        assert_ne!(dark.background, light.background);
    }
}

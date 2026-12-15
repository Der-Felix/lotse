// SPDX-License-Identifier: GPL-3.0-or-later
//! Stylesheet and color scheme. VTE does not read CSS, so the terminal colors
//! are taken from the `--term-*` variables of the same stylesheet.

use std::cell::Cell;

use gtk::{gdk, gio, glib};

use crate::i18n::gettext;
use crate::settings::{Accent, Scheme, TerminalColors};
use crate::terminal::Look;
use lotse_core::themes::OwnScheme;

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
    PROVIDER.with(|(provider, size)| {
        provider.load_from_string(&full_stylesheet(size.get()));
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
    });
    // The accent of the desktop, while it is the one chosen.
    adw::StyleManager::default().connect_accent_color_notify(|_| {
        if ACCENT.with(Cell::get) == Accent::System {
            reload();
        }
    });
}

thread_local! {
    /// The stylesheet as installed, and the size of its text in percent.
    static PROVIDER: (gtk::CssProvider, Cell<u32>) =
        (gtk::CssProvider::new(), Cell::new(crate::settings::TEXT_SIZE));
    /// The accent color of the stylesheet.
    static ACCENT: Cell<Accent> = const { Cell::new(Accent::Lotse) };
}

/// Loads the stylesheet again with the text at this size, in percent of
/// the sizes in the file (decision 382).
pub fn set_text_size(percent: u32) {
    let changed = PROVIDER.with(|(_, size)| size.replace(percent) != percent);
    if changed {
        reload();
    }
}

/// Lotse's accent color, that of the desktop, or one of GNOME's.
pub fn set_accent(accent: Accent) {
    if ACCENT.with(|chosen| chosen.replace(accent)) != accent {
        reload();
    }
}

fn reload() {
    PROVIDER.with(|(provider, size)| provider.load_from_string(&full_stylesheet(size.get())));
}

/// The stylesheet at this size of text, with the accent color chosen.
fn full_stylesheet(percent: u32) -> String {
    let mut css = stylesheet(monospace_family(), percent);
    let color = match ACCENT.with(Cell::get) {
        Accent::Lotse => None,
        Accent::System => Some(adw::StyleManager::default().accent_color_rgba()),
        named => adw_accent(named).map(adw::AccentColor::to_rgba),
    };
    if let Some(color) = color {
        css.push_str(&accent_rule(&color));
    }
    css
}

fn adw_accent(accent: Accent) -> Option<adw::AccentColor> {
    Some(match accent {
        Accent::Lotse | Accent::System => return None,
        Accent::Blue => adw::AccentColor::Blue,
        Accent::Teal => adw::AccentColor::Teal,
        Accent::Green => adw::AccentColor::Green,
        Accent::Yellow => adw::AccentColor::Yellow,
        Accent::Orange => adw::AccentColor::Orange,
        Accent::Red => adw::AccentColor::Red,
        Accent::Pink => adw::AccentColor::Pink,
        Accent::Purple => adw::AccentColor::Purple,
        Accent::Slate => adw::AccentColor::Slate,
    })
}

/// The accent color of the window in both schemes, as libadwaita draws its
/// own: white text on it.
fn accent_rule(color: &gdk::RGBA) -> String {
    format!(
        "\nwindow.lotse, window.lotse.light {{ --accent: {}; --accent-text: #ffffff; }}\n",
        hex(color)
    )
}

/// The color of the ground of the window, and its accent, in the light or
/// the dark scheme with this accent setting: for small pictures of a look.
pub fn window_colors(light: bool, accent: Accent) -> (gdk::RGBA, gdk::RGBA) {
    let variable = |name: &str| {
        let key = format!("--{name}:");
        let block = if light {
            CSS.split_once("window.lotse.light {")
                .map_or(CSS, |(_, rest)| rest)
        } else {
            CSS
        };
        let value = block
            .split_once(&key)
            .and_then(|(_, rest)| rest.split_once(';'))
            .map_or("#808080", |(value, _)| value.trim());
        gdk::RGBA::parse(value).unwrap_or(gdk::RGBA::BLACK)
    };
    let accent = match accent {
        Accent::Lotse => variable("accent"),
        Accent::System => adw::StyleManager::default().accent_color_rgba(),
        named => adw_accent(named).map_or(gdk::RGBA::BLACK, adw::AccentColor::to_rgba),
    };
    (variable("ground"), accent)
}

/// "#rrggbb", without the transparency.
pub fn hex(color: &gdk::RGBA) -> String {
    let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(color.red()),
        byte(color.green()),
        byte(color.blue())
    )
}

/// The font with fixed width for fields and terminals. Elsewhere the generic
/// name; Pango on Windows makes Courier New of it, so there the first of the
/// fonts made for the screen that is installed (decision 381). Call it on
/// the main thread.
pub fn monospace_family() -> &'static str {
    #[cfg(windows)]
    {
        use gtk::prelude::*;
        static FAMILY: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
        FAMILY.get_or_init(|| {
            let installed: Vec<String> = gtk::Label::new(None)
                .pango_context()
                .font_map()
                .map(|map| {
                    map.list_families()
                        .iter()
                        .map(|family| family.name().to_string())
                        .collect()
                })
                .unwrap_or_default();
            windows_monospace(&installed)
        })
    }
    #[cfg(not(windows))]
    {
        "monospace"
    }
}

/// Cascadia Mono comes with Windows 11 and Windows Terminal, Consolas with
/// every Windows since Vista.
#[cfg(any(windows, test))]
fn windows_monospace(installed: &[String]) -> &'static str {
    ["Cascadia Mono", "Consolas"]
        .into_iter()
        .find(|wanted| {
            installed
                .iter()
                .any(|name| name.eq_ignore_ascii_case(wanted))
        })
        .unwrap_or("Consolas")
}

/// The stylesheet with this font for the fields of fixed width, and for the
/// class `monospace` of libadwaita, unless it is the generic name; and with
/// every size of text in pixels at `percent` of its size in the file.
fn stylesheet(monospace: &str, percent: u32) -> String {
    const GENERIC: &str = "font-family: monospace;";
    let mut css = scaled(CSS, percent);
    if monospace != "monospace" {
        let family = format!("font-family: \"{monospace}\";");
        css = css.replace(GENERIC, &family);
        css.push_str(&format!("\n.monospace {{ {family} }}\n"));
    }
    css
}

/// The CSS with each `font-size: Npx` at `percent` of N. Other units are
/// relative to these and follow them.
fn scaled(css: &str, percent: u32) -> String {
    const KEY: &str = "font-size: ";
    if percent == 100 {
        return css.to_owned();
    }
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(at) = rest.find(KEY) {
        let (before, after) = rest.split_at(at + KEY.len());
        out.push_str(before);
        rest = after;
        let pixels = after
            .split_once("px")
            .and_then(|(number, _)| number.parse::<f64>().ok());
        if let Some(pixels) = pixels {
            let size = (pixels * f64::from(percent)).round() / 100.0;
            out.push_str(&size.to_string());
            rest = &after[after.find("px").unwrap_or_default()..];
        }
    }
    out.push_str(rest);
    out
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
// The colors as their authors give them for terminals: Dracula, Nord,
// Gruvbox and One Dark under the MIT license, Tango in the public domain.
const DRACULA: Scheme16 = (
    "#f8f8f2",
    "#282a36",
    [
        "#21222c", "#ff5555", "#50fa7b", "#f1fa8c", "#bd93f9", "#ff79c6", "#8be9fd", "#f8f8f2",
        "#6272a4", "#ff6e6e", "#69ff94", "#ffffa5", "#d6acff", "#ff92df", "#a4ffff", "#ffffff",
    ],
);
const NORD: Scheme16 = (
    "#d8dee9",
    "#2e3440",
    [
        "#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0",
        "#4c566a", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#8fbcbb", "#eceff4",
    ],
);
const GRUVBOX_DARK: Scheme16 = (
    "#ebdbb2",
    "#282828",
    [
        "#282828", "#cc241d", "#98971a", "#d79921", "#458588", "#b16286", "#689d6a", "#a89984",
        "#928374", "#fb4934", "#b8bb26", "#fabd2f", "#83a598", "#d3869b", "#8ec07c", "#ebdbb2",
    ],
);
const GRUVBOX_LIGHT: Scheme16 = (
    "#3c3836",
    "#fbf1c7",
    [
        "#fbf1c7", "#cc241d", "#98971a", "#d79921", "#458588", "#b16286", "#689d6a", "#7c6f64",
        "#928374", "#9d0006", "#79740e", "#b57614", "#076678", "#8f3f71", "#427b58", "#3c3836",
    ],
);
const ONE_DARK: Scheme16 = (
    "#abb2bf",
    "#282c34",
    [
        "#282c34", "#e06c75", "#98c379", "#e5c07b", "#61afef", "#c678dd", "#56b6c2", "#abb2bf",
        "#5c6370", "#e06c75", "#98c379", "#e5c07b", "#61afef", "#c678dd", "#56b6c2", "#ffffff",
    ],
);
const TANGO: [&str; 16] = [
    "#2e3436", "#cc0000", "#4e9a06", "#c4a000", "#3465a4", "#75507b", "#06989a", "#d3d7cf",
    "#555753", "#ef2929", "#8ae234", "#fce94f", "#729fcf", "#ad7fa8", "#34e2e2", "#eeeeec",
];
const TANGO_DARK: Scheme16 = ("#d3d7cf", "#2e3436", TANGO);
const TANGO_LIGHT: Scheme16 = ("#2e3436", "#eeeeec", TANGO);

thread_local! {
    /// The user's own schemes as last read (~/.config/lotse/themes/).
    static OWN: std::cell::RefCell<Vec<OwnScheme>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Takes over the own schemes as read from their files.
pub fn set_own_schemes(schemes: Vec<OwnScheme>) {
    OWN.with(|own| own.replace(schemes));
}

/// Every scheme that can be chosen, with what the lists show: those of
/// Lotse, then the user's own.
pub fn color_choices() -> Vec<(TerminalColors, String)> {
    let mut choices: Vec<(TerminalColors, String)> = TerminalColors::BUILT_IN
        .into_iter()
        .map(|colors| {
            let title = built_in_title(&colors);
            (colors, title)
        })
        .collect();
    OWN.with(|own| {
        for scheme in own.borrow().iter() {
            choices.push((TerminalColors::Own(scheme.id.clone()), scheme.title.clone()));
        }
    });
    choices
}

fn built_in_title(colors: &TerminalColors) -> String {
    match colors {
        TerminalColors::Dark => gettext("Dark"),
        TerminalColors::Light => gettext("Light"),
        TerminalColors::SolarizedDark => gettext("Solarized dark"),
        TerminalColors::SolarizedLight => gettext("Solarized light"),
        // Names of their own.
        TerminalColors::Dracula => "Dracula".to_owned(),
        TerminalColors::Nord => "Nord".to_owned(),
        TerminalColors::GruvboxDark => gettext("Gruvbox dark"),
        TerminalColors::GruvboxLight => gettext("Gruvbox light"),
        TerminalColors::OneDark => "One Dark".to_owned(),
        TerminalColors::TangoDark => gettext("Tango dark"),
        TerminalColors::TangoLight => gettext("Tango light"),
        TerminalColors::Own(id) => id.clone(),
    }
}

/// The value of the CSS variable `--term-<name>` as it is written.
fn variable_text(name: &str) -> Option<&'static str> {
    let key = format!("--term-{name}:");
    let (_, rest) = CSS.split_once(&key)?;
    let (value, _) = rest.split_once(';')?;
    Some(value.trim())
}

/// How the terminals look with these settings. The dark colors are the ones of
/// the stylesheet.
/// An own scheme whose file is gone or broken looks as the dark one.
pub fn terminal_look(colors: &TerminalColors, font: &str) -> Look {
    let fixed = |(foreground, background, palette): Scheme16| Look {
        font: font.to_owned(),
        foreground: foreground.to_owned(),
        background: background.to_owned(),
        palette: palette.iter().map(|c| (*c).to_owned()).collect(),
    };
    let dark = || {
        let text = |name: &str| variable_text(name).unwrap_or_default().to_owned();
        Look {
            font: font.to_owned(),
            foreground: text("fg"),
            background: text("bg"),
            palette: (0..16).map(|i| text(&i.to_string())).collect(),
        }
    };
    match colors {
        TerminalColors::Dark => dark(),
        TerminalColors::Light => fixed(LIGHT),
        TerminalColors::SolarizedDark => fixed(SOLARIZED_DARK),
        TerminalColors::SolarizedLight => fixed(SOLARIZED_LIGHT),
        TerminalColors::Dracula => fixed(DRACULA),
        TerminalColors::Nord => fixed(NORD),
        TerminalColors::GruvboxDark => fixed(GRUVBOX_DARK),
        TerminalColors::GruvboxLight => fixed(GRUVBOX_LIGHT),
        TerminalColors::OneDark => fixed(ONE_DARK),
        TerminalColors::TangoDark => fixed(TANGO_DARK),
        TerminalColors::TangoLight => fixed(TANGO_LIGHT),
        TerminalColors::Own(id) => OWN.with(|own| {
            let own = own.borrow();
            let scheme = own.iter().find(|scheme| scheme.id == *id);
            scheme.map_or_else(dark, |scheme| Look {
                font: font.to_owned(),
                foreground: scheme.colors.foreground.clone(),
                background: scheme.colors.background.clone(),
                palette: scheme.colors.palette.clone(),
            })
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stylesheet_defines_all_terminal_colors() {
        let look = terminal_look(&TerminalColors::Dark, "Monospace 11");
        let color = |text: &String| gdk::RGBA::parse(text.as_str()).ok();
        let colors = look.palette.iter().filter_map(color);
        assert_eq!(colors.count(), 16);
        assert_eq!(color(&look.foreground), gdk::RGBA::parse("#cfd4dc").ok());
        assert_eq!(color(&look.background), gdk::RGBA::parse("#0f1115").ok());
    }

    #[test]
    fn fields_of_fixed_width_get_a_font_of_windows() {
        assert_eq!(stylesheet("monospace", 100), CSS);
        assert!(CSS.matches("font-family: monospace;").count() >= 5);
        let windows = stylesheet("Consolas", 100);
        assert!(!windows.contains("monospace;"), "{windows}");
        assert!(windows.contains(".quick-connect entry { font-family: \"Consolas\"; }"));
        assert!(windows.ends_with("\n.monospace { font-family: \"Consolas\"; }\n"));
        let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        let both = names(&["Arial", "Consolas", "cascadia mono"]);
        assert_eq!(windows_monospace(&both), "Cascadia Mono");
        assert_eq!(windows_monospace(&names(&["Consolas"])), "Consolas");
        assert_eq!(windows_monospace(&[]), "Consolas");
    }

    #[test]
    fn the_accent_is_written_over_both_schemes() {
        let color = gdk::RGBA::new(0.2, 0.5176, 0.894, 1.0);
        assert_eq!(hex(&color), "#3384e4");
        assert_eq!(
            accent_rule(&color),
            "\nwindow.lotse, window.lotse.light { --accent: #3384e4; --accent-text: #ffffff; }\n"
        );
        // Both schemes set the variables that the rule replaces.
        assert_eq!(CSS.matches("--accent: #").count(), 2);
        assert_eq!(CSS.matches("--accent-text: #").count(), 2);
        let named = Accent::ALL.iter().filter_map(|a| adw_accent(*a)).count();
        assert_eq!(named, Accent::ALL.len() - 2);
    }

    #[test]
    fn sizes_of_text_follow_the_percentage() {
        let css =
            "a { font-size: 12.5px; } b { color: red; font-size: 11px; } c { font-size: 80%; }";
        assert_eq!(scaled(css, 100), css);
        assert_eq!(
            scaled(css, 120),
            "a { font-size: 15px; } b { color: red; font-size: 13.2px; } c { font-size: 80%; }"
        );
        assert_eq!(scaled("x { font-size: 11px", 90), "x { font-size: 9.9px");
        // Every size in the stylesheet is in pixels, and each one changes.
        let sizes = CSS.matches("font-size: ").count();
        assert!(sizes >= 19, "{sizes}");
        let larger = stylesheet("monospace", 150);
        assert_eq!(larger.matches("font-size: ").count(), sizes);
        assert!(larger.contains("window.lotse {") && larger.contains("font-size: 18.75px;"));
        assert_eq!(larger.matches("px;").count(), CSS.matches("px;").count());
        assert!(!larger.contains("font-size: 12.5px"));
    }

    #[test]
    fn every_scheme_is_complete_and_readable() {
        let color = |text: &String| gdk::RGBA::parse(text.as_str()).expect("color");
        for colors in TerminalColors::BUILT_IN {
            let look = terminal_look(&colors, "Hack 10");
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
        let dark = terminal_look(&TerminalColors::Dark, "x");
        let light = terminal_look(&TerminalColors::Light, "x");
        assert_ne!(dark.background, light.background);
        // An own scheme, and one whose file is gone.
        let own = |id: &str| TerminalColors::Own(id.to_owned());
        assert_eq!(terminal_look(&own("mine"), "x"), dark);
        set_own_schemes(vec![OwnScheme {
            id: "mine".to_owned(),
            title: "Mine".to_owned(),
            colors: lotse_core::themes::Colors {
                foreground: "#ffffff".to_owned(),
                background: "#000000".to_owned(),
                palette: vec!["#123456".to_owned(); 16],
            },
        }]);
        let mine = terminal_look(&own("mine"), "x");
        assert_eq!(
            (mine.background.as_str(), mine.palette[3].as_str()),
            ("#000000", "#123456")
        );
        assert_eq!(terminal_look(&own("gone"), "x"), dark);
        let choices = color_choices();
        assert_eq!(choices.len(), TerminalColors::BUILT_IN.len() + 1);
        assert_eq!(choices.last(), Some(&(own("mine"), "Mine".to_owned())));
        set_own_schemes(Vec::new());
    }
}

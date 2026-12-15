// SPDX-License-Identifier: GPL-3.0-or-later
//! Looks that set the scheme of the window, the accent color and the colors
//! of the terminals in one step. No preset is stored: the settings keep the
//! three values, and a preset counts as chosen while all three match it.

use crate::settings::{Accent, Scheme, Settings, TerminalColors};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
    /// For tests and the names of widgets; the title is the GUI's.
    pub id: &'static str,
    pub scheme: Scheme,
    pub accent: Accent,
    pub terminal_colors: TerminalColors,
}

/// In the order of the window: Lotse's own first.
pub static PRESETS: [Preset; 11] = [
    preset(
        "lotse-dark",
        Scheme::Dark,
        Accent::Lotse,
        TerminalColors::Dark,
    ),
    preset(
        "lotse-light",
        Scheme::Light,
        Accent::Lotse,
        TerminalColors::Light,
    ),
    preset(
        "system",
        Scheme::System,
        Accent::System,
        TerminalColors::Dark,
    ),
    preset(
        "solarized-dark",
        Scheme::Dark,
        Accent::Blue,
        TerminalColors::SolarizedDark,
    ),
    preset(
        "solarized-light",
        Scheme::Light,
        Accent::Blue,
        TerminalColors::SolarizedLight,
    ),
    preset(
        "dracula",
        Scheme::Dark,
        Accent::Purple,
        TerminalColors::Dracula,
    ),
    preset("nord", Scheme::Dark, Accent::Teal, TerminalColors::Nord),
    preset(
        "gruvbox-dark",
        Scheme::Dark,
        Accent::Orange,
        TerminalColors::GruvboxDark,
    ),
    preset(
        "gruvbox-light",
        Scheme::Light,
        Accent::Orange,
        TerminalColors::GruvboxLight,
    ),
    preset(
        "one-dark",
        Scheme::Dark,
        Accent::Blue,
        TerminalColors::OneDark,
    ),
    preset(
        "tango",
        Scheme::Light,
        Accent::Blue,
        TerminalColors::TangoLight,
    ),
];

const fn preset(
    id: &'static str,
    scheme: Scheme,
    accent: Accent,
    terminal_colors: TerminalColors,
) -> Preset {
    Preset {
        id,
        scheme,
        accent,
        terminal_colors,
    }
}

impl Preset {
    /// Sets the three values of the preset; everything else stays.
    pub fn apply(&self, settings: &mut Settings) {
        settings.scheme = self.scheme;
        settings.accent = self.accent;
        settings.terminal_colors = self.terminal_colors.clone();
    }

    pub fn matches(&self, settings: &Settings) -> bool {
        settings.scheme == self.scheme
            && settings.accent == self.accent
            && settings.terminal_colors == self.terminal_colors
    }
}

/// The preset that the settings are in, if any.
pub fn chosen(settings: &Settings) -> Option<&'static Preset> {
    PRESETS.iter().find(|preset| preset.matches(settings))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_set_three_values_and_are_recognized() {
        let defaults = Settings::default();
        assert_eq!(chosen(&defaults).map(|p| p.id), Some("lotse-dark"));
        let mut settings = Settings {
            text_size: 125,
            ..Settings::default()
        };
        let nord = PRESETS.iter().find(|p| p.id == "nord").expect("nord");
        nord.apply(&mut settings);
        assert_eq!(chosen(&settings).map(|p| p.id), Some("nord"));
        assert_eq!(settings.text_size, 125);
        settings.accent = Accent::Red;
        assert_eq!(chosen(&settings), None);
        // Each one differs from the others, and the ids are unique.
        for (i, a) in PRESETS.iter().enumerate() {
            for b in &PRESETS[i + 1..] {
                assert_ne!(a.id, b.id);
                let mut settings = Settings::default();
                b.apply(&mut settings);
                assert!(!a.matches(&settings), "{} {}", a.id, b.id);
            }
        }
    }
}

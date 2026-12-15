// SPDX-License-Identifier: GPL-3.0-or-later
//! What a session says about itself beyond its connection: its symbol in
//! the tree, the look of its terminal, a folder that its terminals are
//! recorded into, and whether its files follow the terminal. Plain text in
//! the session's own file (see docs/FORMATS.md); nothing here is a secret.

use crate::settings::{TerminalColors, valid_font};

/// Longest folder for recordings.
const MAX_PATH: usize = 4096;
/// Longest comment.
pub const MAX_COMMENT: usize = 500;

/// The symbols that a session or a folder can have, a small fixed set that
/// comes with Lotse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Linux,
    Windows,
    Database,
    Web,
    Network,
    Container,
    Star,
}

impl Icon {
    pub const ALL: [Self; 7] = [
        Self::Linux,
        Self::Windows,
        Self::Database,
        Self::Web,
        Self::Network,
        Self::Container,
        Self::Star,
    ];

    /// As it is written into files.
    pub fn name(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Database => "database",
            Self::Web => "web",
            Self::Network => "network",
            Self::Container => "container",
            Self::Star => "star",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|icon| icon.name() == name)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extras {
    pub icon: Option<Icon>,
    /// SSH: the file browser starts following the terminal folder.
    pub follow_folder: bool,
    /// SSH: the load of the server in the status bar; `None` as the
    /// settings say.
    pub server_load: Option<bool>,
    /// Terminals: a font for this session; empty for the one of the settings.
    pub terminal_font: String,
    /// Terminals: colors for this session; `None` for those of the settings.
    pub terminal_colors: Option<TerminalColors>,
    /// Terminals: every tab of the session is recorded into a new file in
    /// this folder; empty for none. `~/` stands for the home folder.
    pub record_to: String,
    /// A note of the user about the session, one line; empty for none.
    pub comment: String,
    /// The number of the symbol that MobaXterm showed, kept from an import
    /// for an export back (decision 293); `None` for its default.
    pub mobaxterm_icon: Option<u16>,
}

/// The largest symbol number of MobaXterm that is kept.
pub const MAX_MOBAXTERM_ICON: u16 = 9999;

/// Keys as they are written in TOML files.
pub const ICON: &str = "icon";
pub const TERMINAL_FONT: &str = "terminal-font";
pub const TERMINAL_COLORS: &str = "terminal-colors";
pub const RECORD_TO: &str = "record-to";
pub const COMMENT: &str = "comment";
pub const MOBAXTERM_ICON: &str = "mobaxterm-icon";

/// A symbol number of MobaXterm as it is written, if it is one.
pub fn mobaxterm_icon(value: i64) -> Option<u16> {
    u16::try_from(value)
        .ok()
        .filter(|n| *n <= MAX_MOBAXTERM_ICON)
}

impl Extras {
    pub fn font_ok(&self) -> bool {
        self.terminal_font.is_empty() || valid_font(&self.terminal_font)
    }

    /// An absolute folder or one below the home folder, as one line.
    pub fn record_ok(&self) -> bool {
        let path = &self.record_to;
        path.is_empty()
            || (path.len() <= MAX_PATH
                && !path.contains(char::is_control)
                && path.trim() == path
                && (path.starts_with('/') || path.starts_with("~/")))
    }

    /// One line of text, not too long.
    pub fn comment_ok(&self) -> bool {
        self.comment.chars().count() <= MAX_COMMENT && !self.comment.contains(char::is_control)
    }

    /// From a TOML table; values that are not understood count as not set.
    pub fn from_table(table: &toml::Table) -> Self {
        let text = |key: &str| table.get(key).and_then(|v| v.as_str()).unwrap_or_default();
        let mut extras = Self {
            icon: Icon::from_name(text(ICON)),
            follow_folder: false,
            server_load: None,
            terminal_font: text(TERMINAL_FONT).to_owned(),
            terminal_colors: TerminalColors::from_name(text(TERMINAL_COLORS)),
            record_to: text(RECORD_TO).to_owned(),
            comment: text(COMMENT).to_owned(),
            mobaxterm_icon: table
                .get(MOBAXTERM_ICON)
                .and_then(toml::Value::as_integer)
                .and_then(mobaxterm_icon),
        };
        if !extras.comment_ok() {
            extras.comment.clear();
        }
        if !extras.font_ok() {
            extras.terminal_font.clear();
        }
        if !extras.record_ok() {
            extras.record_to.clear();
        }
        extras
    }

    /// The keys that are set, as they are written into a new TOML file.
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(icon) = self.icon {
            pairs.push((ICON, icon.name().to_owned()));
        }
        if !self.terminal_font.is_empty() {
            pairs.push((TERMINAL_FONT, self.terminal_font.clone()));
        }
        if let Some(colors) = &self.terminal_colors {
            pairs.push((TERMINAL_COLORS, colors.name().to_owned()));
        }
        if !self.record_to.is_empty() {
            pairs.push((RECORD_TO, self.record_to.clone()));
        }
        if !self.comment.is_empty() {
            pairs.push((COMMENT, self.comment.clone()));
        }
        pairs
    }

    /// The keys of a TOML file, set or removed, as the other keys of the
    /// file are changed.
    pub fn write(&self, table: &mut toml_edit::Table) {
        match self.mobaxterm_icon {
            Some(number) => crate::document::set(table, MOBAXTERM_ICON, i64::from(number)),
            None => {
                table.remove(MOBAXTERM_ICON);
            }
        }
        let pairs = self.pairs();
        for key in [ICON, TERMINAL_FONT, TERMINAL_COLORS, RECORD_TO, COMMENT] {
            match pairs.iter().find(|(k, _)| *k == key) {
                Some((_, value)) => crate::document::set(table, key, value.as_str()),
                None => {
                    table.remove(key);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_read_and_written_and_wrong_ones_are_left_out() {
        let extras = Extras {
            icon: Some(Icon::Database),
            follow_folder: false,
            server_load: None,
            terminal_font: "Hack 12".into(),
            terminal_colors: Some(TerminalColors::SolarizedDark),
            record_to: "~/logs".into(),
            comment: "Gitea Server".into(),
            mobaxterm_icon: None,
        };
        let mut text = String::new();
        for (key, value) in extras.pairs() {
            text += &format!("{key} = {value:?}\n");
        }
        let table: toml::Table = text.parse().expect("toml");
        assert_eq!(Extras::from_table(&table), extras);
        let wrong: toml::Table =
            "icon = 'cat'\nterminal-font = ''\nterminal-colors = 'pink!'\nrecord-to = 'logs'\n"
                .parse()
                .expect("toml");
        assert_eq!(Extras::from_table(&wrong), Extras::default());
        assert!(Extras::default().pairs().is_empty());
        // The symbol number of MobaXterm is a number of its own.
        let mut document: toml_edit::DocumentMut = "name = 'x'\n".parse().expect("toml");
        let numbered = Extras {
            mobaxterm_icon: Some(115),
            ..Extras::default()
        };
        numbered.write(document.as_table_mut());
        assert_eq!(document.to_string(), "name = 'x'\nmobaxterm-icon = 115\n");
        let table: toml::Table = document.to_string().parse().expect("toml");
        assert_eq!(Extras::from_table(&table), numbered);
        for wrong in [
            "mobaxterm-icon = -1",
            "mobaxterm-icon = 10000",
            "mobaxterm-icon = '7'",
        ] {
            let table: toml::Table = wrong.parse().expect("toml");
            assert_eq!(Extras::from_table(&table), Extras::default(), "{wrong}");
        }
        for (path, ok) in [
            ("", true),
            ("/var/log/me", true),
            ("~/x", true),
            ("x", false),
            ("~x", false),
            (" /x", false),
            ("/a\nb", false),
        ] {
            let extras = Extras {
                record_to: path.into(),
                ..Extras::default()
            };
            assert_eq!(extras.record_ok(), ok, "{path:?}");
        }
        let names: Vec<&str> = Icon::ALL.iter().map(|i| i.name()).collect();
        assert_eq!(
            names,
            [
                "linux",
                "windows",
                "database",
                "web",
                "network",
                "container",
                "star"
            ]
        );
        assert!(
            Icon::ALL
                .iter()
                .all(|i| Icon::from_name(i.name()) == Some(*i))
        );
        // The keys of an existing file are set or removed.
        let mut document: toml_edit::DocumentMut = "name = 'x'\nicon = 'web'\nrecord-to = '/old'\n"
            .parse()
            .expect("toml");
        Extras {
            icon: Some(Icon::Star),
            ..Extras::default()
        }
        .write(document.as_table_mut());
        assert_eq!(document.to_string(), "name = 'x'\nicon = \"star\"\n");
    }
}

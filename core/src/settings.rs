// SPDX-License-Identifier: GPL-3.0-or-later
//! User settings in ~/.config/lotse/settings.toml, which Lotse manages itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::document::{self, Lines, Problem, Step};
use crate::i18n::gettext;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Scheme {
    #[default]
    Dark,
    System,
    Light,
}

impl Scheme {
    pub fn name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::System => "system",
            Self::Light => "light",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Dark, Self::System, Self::Light]
            .into_iter()
            .find(|s| s.name() == name)
    }
}

/// Which buttons the window shows in its title bar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WindowButtons {
    /// What the desktop says: GNOME shows "close" alone.
    #[default]
    System,
    /// Always minimize, maximize and close.
    All,
}

impl WindowButtons {
    pub fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::All => "all",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::System, Self::All]
            .into_iter()
            .find(|s| s.name() == name)
    }

    /// The layout for GTK ("left side:right side"), or none for the system's.
    pub fn layout(self) -> Option<&'static str> {
        match self {
            Self::System => None,
            Self::All => Some(":minimize,maximize,close"),
        }
    }
}

/// How the toolbar under the title bar is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Toolbar {
    /// Symbols of 32 pixels above their text.
    #[default]
    Large,
    /// Symbols of 16 pixels beside their text, in a low row.
    Compact,
}

impl Toolbar {
    pub fn name(self) -> &'static str {
        match self {
            Self::Large => "large",
            Self::Compact => "compact",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Large, Self::Compact]
            .into_iter()
            .find(|s| s.name() == name)
    }
}

/// The color of selections, switches and suggested buttons: Lotse's own, that
/// of the desktop, or one of the nine of GNOME.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Lotse,
    System,
    Blue,
    Teal,
    Green,
    Yellow,
    Orange,
    Red,
    Pink,
    Purple,
    Slate,
}

impl Accent {
    pub const ALL: [Self; 11] = [
        Self::Lotse,
        Self::System,
        Self::Blue,
        Self::Teal,
        Self::Green,
        Self::Yellow,
        Self::Orange,
        Self::Red,
        Self::Pink,
        Self::Purple,
        Self::Slate,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Lotse => "lotse",
            Self::System => "system",
            Self::Blue => "blue",
            Self::Teal => "teal",
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Orange => "orange",
            Self::Red => "red",
            Self::Pink => "pink",
            Self::Purple => "purple",
            Self::Slate => "slate",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.name() == name)
    }
}

/// The colors of the terminals: a scheme of Lotse, or one of the user's own
/// in ~/.config/lotse/themes/ (see `crate::themes`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum TerminalColors {
    #[default]
    Dark,
    Light,
    SolarizedDark,
    SolarizedLight,
    Dracula,
    Nord,
    GruvboxDark,
    GruvboxLight,
    OneDark,
    TangoDark,
    TangoLight,
    /// By the name of its file without ".toml".
    Own(String),
}

impl TerminalColors {
    /// The schemes of Lotse, in the order of the lists.
    pub const BUILT_IN: [Self; 11] = [
        Self::Dark,
        Self::Light,
        Self::SolarizedDark,
        Self::SolarizedLight,
        Self::Dracula,
        Self::Nord,
        Self::GruvboxDark,
        Self::GruvboxLight,
        Self::OneDark,
        Self::TangoDark,
        Self::TangoLight,
    ];

    pub fn name(&self) -> &str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::SolarizedDark => "solarized-dark",
            Self::SolarizedLight => "solarized-light",
            Self::Dracula => "dracula",
            Self::Nord => "nord",
            Self::GruvboxDark => "gruvbox-dark",
            Self::GruvboxLight => "gruvbox-light",
            Self::OneDark => "one-dark",
            Self::TangoDark => "tango-dark",
            Self::TangoLight => "tango-light",
            Self::Own(name) => name,
        }
    }

    /// A scheme of Lotse by its name, otherwise an own one if the name can
    /// be that of a file; whether the file is there is not looked at.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::BUILT_IN
            .into_iter()
            .find(|s| s.name() == name)
            .or_else(|| crate::themes::valid_id(name).then(|| Self::Own(name.to_owned())))
    }
}

/// The font of the terminals unless the user chooses one.
pub const TERMINAL_FONT: &str = "Monospace 11";
/// Longest description of a font.
const MAX_FONT: usize = 200;

/// The text of the window at its size in the stylesheet, in percent.
pub const TEXT_SIZE: u32 = 100;
/// The sizes of the text that the menu offers, in percent.
pub const TEXT_SIZES: [u32; 5] = [90, 100, 110, 125, 150];
/// The sizes that the file may name.
const TEXT_SIZE_RANGE: std::ops::RangeInclusive<u32> = 75..=200;

/// A font description as Pango reads it ("Family Size"). Pango takes anything,
/// so only what cannot be meant is refused.
pub fn valid_font(font: &str) -> bool {
    !font.trim().is_empty() && font.len() <= MAX_FONT && !font.contains(char::is_control)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub scheme: Scheme,
    pub accent: Accent,
    /// After an update, a note of what is new.
    pub whats_new: bool,
    pub show_ssh_hosts: bool,
    pub window_buttons: WindowButtons,
    pub terminal_colors: TerminalColors,
    pub terminal_font: String,
    /// The sidebar shows the files of an SSH tab once it is connected, and
    /// the sessions for every other tab.
    pub sftp_sidebar_auto: bool,
    /// Where the divider of the two columns of a files tab was left, in
    /// pixels from the left; `None` until it was moved.
    pub files_divider: Option<i32>,
    pub toolbar: Toolbar,
    /// The size of the text of the window, in percent of that in the
    /// stylesheet; the terminals have their own font.
    pub text_size: u32,
    /// An SSH tab first shows where it goes, framed with "#".
    pub connection_notice: bool,
    /// SSH tabs show the load of their server; a session may say otherwise.
    pub server_load: bool,
    /// Simple Host blocks of ~/.ssh/config can be edited in the dialog.
    pub edit_ssh_config: bool,
    /// SSH sessions of Lotse are known to ssh through the Include line at the
    /// top of ~/.ssh/config, asked for once. False: ~/.ssh/config stays as it
    /// is, and every ssh of Lotse reads Lotse's own configuration (`-F`).
    pub ssh_config_include: bool,
    /// The vertical tabs at the left (Sessions, Tools, Sftp) are shown.
    pub show_rail: bool,
    /// The quick-connect field above the session tree is shown.
    pub show_quick_connect: bool,
    /// A tab closes when its session ends well: not after an error, and
    /// never a tab whose session could not start (GitHub issue 29).
    pub close_ended_tabs: bool,
    /// "Disconnect" of an RDP tab signs out on the server first, unless the
    /// session says otherwise (GitHub issue 45).
    pub rdp_sign_out: bool,
    /// Keys of the user for shortcuts of the window, by the name of the
    /// shortcut: "<Ctrl>t", or "" for none (GitHub issue 20). Written only
    /// by the user; the program checks names and keys.
    pub shortcuts: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scheme: Scheme::default(),
            accent: Accent::default(),
            whats_new: true,
            show_ssh_hosts: false,
            window_buttons: WindowButtons::default(),
            terminal_colors: TerminalColors::default(),
            terminal_font: TERMINAL_FONT.to_owned(),
            sftp_sidebar_auto: true,
            files_divider: None,
            toolbar: Toolbar::default(),
            text_size: TEXT_SIZE,
            connection_notice: true,
            server_load: false,
            edit_ssh_config: true,
            ssh_config_include: true,
            show_rail: true,
            show_quick_connect: true,
            close_ended_tabs: false,
            rdp_sign_out: false,
            shortcuts: BTreeMap::new(),
        }
    }
}

fn file(config_dir: &Path) -> PathBuf {
    config_dir.join("lotse/settings.toml")
}

const HEADER: &str = "# Settings of Lotse. Change them here or in the program; comments stay.\n";

/// The name the user chose for this key; the others are written with dashes.
const SFTP_SIDEBAR_AUTO: &str = "sftp_sidebar_auto";
/// One word, as the user named it.
const TOOLBAR: &str = "toolbar";
const TEXT_SIZE_KEY: &str = "text-size";
const CONNECTION_NOTICE: &str = "connection-notice";
const SERVER_LOAD: &str = "server-load";
/// The name the user chose for this key.
const EDIT_SSH_CONFIG: &str = "edit_ssh_config";
/// Named like edit_ssh_config.
const SSH_CONFIG_INCLUDE: &str = "ssh_config_include";
/// Both can be hidden (GitHub issues 19 and 21).
const SHOW_RAIL: &str = "show-rail";
const SHOW_QUICK_CONNECT: &str = "show-quick-connect";
const CLOSE_ENDED_TABS: &str = "close-ended-tabs";
const RDP_SIGN_OUT: &str = "rdp-sign-out";
const ACCENT: &str = "accent-color";
const WHATS_NEW: &str = "whats-new";
/// A table: [shortcuts].
const SHORTCUTS: &str = "shortcuts";

/// More than any screen is wide.
const MAX_DIVIDER: i32 = 100_000;

/// A missing file yields the defaults, and so do missing or invalid values
/// (see `problems`). A file that cannot be read or parsed is an error with its
/// line, so that it is not overwritten. Blocking.
pub fn load(config_dir: &Path) -> Result<Settings, String> {
    let path = file(config_dir);
    let Some(text) = document::read(&path).map_err(|p| p.to_string())? else {
        return Ok(Settings::default());
    };
    let table = document::parse(&path, &text).map_err(|p| p.to_string())?;
    Ok(Settings {
        scheme: table
            .get("color-scheme")
            .and_then(|v| v.as_str())
            .and_then(Scheme::from_name)
            .unwrap_or_default(),
        accent: table
            .get(ACCENT)
            .and_then(|v| v.as_str())
            .and_then(Accent::from_name)
            .unwrap_or_default(),
        whats_new: table
            .get(WHATS_NEW)
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        show_ssh_hosts: table
            .get("show-ssh-hosts")
            .and_then(|v| v.as_bool())
            .unwrap_or_default(),
        window_buttons: table
            .get("window-buttons")
            .and_then(|v| v.as_str())
            .and_then(WindowButtons::from_name)
            .unwrap_or_default(),
        terminal_colors: table
            .get("terminal-colors")
            .and_then(|v| v.as_str())
            .and_then(TerminalColors::from_name)
            .unwrap_or_default(),
        terminal_font: table
            .get("terminal-font")
            .and_then(|v| v.as_str())
            .filter(|font| valid_font(font))
            .unwrap_or(TERMINAL_FONT)
            .to_owned(),
        sftp_sidebar_auto: table
            .get(SFTP_SIDEBAR_AUTO)
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        files_divider: table
            .get("files-divider")
            .and_then(|v| v.as_integer())
            .and_then(|v| i32::try_from(v).ok())
            .filter(|v| (0..=MAX_DIVIDER).contains(v)),
        toolbar: table
            .get(TOOLBAR)
            .and_then(|v| v.as_str())
            .and_then(Toolbar::from_name)
            .unwrap_or_default(),
        text_size: table
            .get(TEXT_SIZE_KEY)
            .and_then(|v| v.as_integer())
            .and_then(|v| u32::try_from(v).ok())
            .filter(|v| TEXT_SIZE_RANGE.contains(v))
            .unwrap_or(TEXT_SIZE),
        connection_notice: table
            .get(CONNECTION_NOTICE)
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        server_load: table
            .get(SERVER_LOAD)
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        edit_ssh_config: table
            .get(EDIT_SSH_CONFIG)
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        ssh_config_include: table
            .get(SSH_CONFIG_INCLUDE)
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        show_rail: table
            .get(SHOW_RAIL)
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        show_quick_connect: table
            .get(SHOW_QUICK_CONNECT)
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        close_ended_tabs: table
            .get(CLOSE_ENDED_TABS)
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        rdp_sign_out: table
            .get(RDP_SIGN_OUT)
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        shortcuts: table
            .get(SHORTCUTS)
            .and_then(|v| v.as_table())
            .map(|keys| {
                keys.iter()
                    .filter_map(|(name, keys)| Some((name.clone(), keys.as_str()?.to_owned())))
                    .collect()
            })
            .unwrap_or_default(),
    })
}

/// Values that are not understood and count as the default, with their lines.
/// Empty for a file that cannot be read at all: `load` reports that. Blocking.
pub fn problems(config_dir: &Path) -> Vec<String> {
    let path = file(config_dir);
    let Ok(Some(text)) = document::read(&path) else {
        return Vec::new();
    };
    let Ok(table) = document::parse(&path, &text) else {
        return Vec::new();
    };
    let lines = Lines::new(&text);
    let mut problems = Vec::new();
    let mut note = |key: &str, text: &str| {
        let problem = Problem::new(&path, lines.line(&[Step::Key(key)]), text);
        problems.push(problem.to_string());
    };
    if let Some(value) = table.get("color-scheme") {
        if value.as_str().and_then(Scheme::from_name).is_none() {
            note(
                "color-scheme",
                &gettext("\"color-scheme\" must be \"dark\", \"system\" or \"light\""),
            );
        }
    }
    if let Some(value) = table.get(ACCENT) {
        if value.as_str().and_then(Accent::from_name).is_none() {
            let names: Vec<String> = Accent::ALL
                .iter()
                .map(|accent| format!("\"{}\"", accent.name()))
                .collect();
            let text = gettext("\"accent-color\" must be one of {names}");
            note(ACCENT, &text.replace("{names}", &names.join(", ")));
        }
    }
    if table.get(WHATS_NEW).is_some_and(|v| !v.is_bool()) {
        note(WHATS_NEW, &gettext("\"whats-new\" must be true or false"));
    }
    if table.get("show-ssh-hosts").is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"show-ssh-hosts\" must be true or false");
        note("show-ssh-hosts", &text);
    }
    if let Some(value) = table.get("window-buttons") {
        if value.as_str().and_then(WindowButtons::from_name).is_none() {
            let text = gettext("\"window-buttons\" must be \"system\" or \"all\"");
            note("window-buttons", &text);
        }
    }
    if let Some(value) = table.get("terminal-colors") {
        let colors = value.as_str().and_then(TerminalColors::from_name);
        let usable = match &colors {
            Some(TerminalColors::Own(id)) => crate::themes::exists(config_dir, id),
            Some(_) => true,
            None => false,
        };
        if !usable {
            let names: Vec<String> = TerminalColors::BUILT_IN
                .iter()
                .map(|colors| format!("\"{}\"", colors.name()))
                .collect();
            let text = gettext(
                "\"terminal-colors\" must be one of {names}, or the name of a usable file in {folder} without \".toml\"",
            );
            let folder = crate::themes::folder(config_dir);
            note(
                "terminal-colors",
                &text
                    .replace("{names}", &names.join(", "))
                    .replace("{folder}", &folder.display().to_string()),
            );
        }
    }
    if let Some(value) = table.get("terminal-font") {
        if !value.as_str().is_some_and(valid_font) {
            let text = gettext("\"terminal-font\" must be a font such as \"Monospace 11\"");
            note("terminal-font", &text);
        }
    }
    if let Some(value) = table.get("files-divider") {
        let usable = value
            .as_integer()
            .is_some_and(|v| (0..=i64::from(MAX_DIVIDER)).contains(&v));
        if !usable {
            let text = gettext("\"files-divider\" must be a number of pixels");
            note("files-divider", &text);
        }
    }
    if let Some(value) = table.get(TOOLBAR) {
        if value.as_str().and_then(Toolbar::from_name).is_none() {
            let text = gettext("\"toolbar\" must be \"large\" or \"compact\"");
            note(TOOLBAR, &text);
        }
    }
    if let Some(value) = table.get(TEXT_SIZE_KEY) {
        let usable = value
            .as_integer()
            .and_then(|v| u32::try_from(v).ok())
            .is_some_and(|v| TEXT_SIZE_RANGE.contains(&v));
        if !usable {
            let text =
                gettext("\"text-size\" must be a percentage from {low} to {high}, such as 110")
                    .replace("{low}", &TEXT_SIZE_RANGE.start().to_string())
                    .replace("{high}", &TEXT_SIZE_RANGE.end().to_string());
            note(TEXT_SIZE_KEY, &text);
        }
    }
    if table.get(EDIT_SSH_CONFIG).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"edit_ssh_config\" must be true or false");
        note(EDIT_SSH_CONFIG, &text);
    }
    if table.get(SSH_CONFIG_INCLUDE).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"ssh_config_include\" must be true or false");
        note(SSH_CONFIG_INCLUDE, &text);
    }
    if table.get(SERVER_LOAD).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"server-load\" must be true or false");
        note(SERVER_LOAD, &text);
    }
    if table.get(CONNECTION_NOTICE).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"connection-notice\" must be true or false");
        note(CONNECTION_NOTICE, &text);
    }
    if table.get(SFTP_SIDEBAR_AUTO).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"sftp_sidebar_auto\" must be true or false");
        note(SFTP_SIDEBAR_AUTO, &text);
    }
    if table.get(SHOW_RAIL).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"show-rail\" must be true or false");
        note(SHOW_RAIL, &text);
    }
    if table.get(SHOW_QUICK_CONNECT).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"show-quick-connect\" must be true or false");
        note(SHOW_QUICK_CONNECT, &text);
    }
    if table.get(CLOSE_ENDED_TABS).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"close-ended-tabs\" must be true or false");
        note(CLOSE_ENDED_TABS, &text);
    }
    if table.get(RDP_SIGN_OUT).is_some_and(|v| !v.is_bool()) {
        let text = gettext("\"rdp-sign-out\" must be true or false");
        note(RDP_SIGN_OUT, &text);
    }
    match table.get(SHORTCUTS) {
        Some(toml::Value::Table(keys)) => {
            for (name, keys) in keys {
                if !keys.is_str() {
                    let text = gettext(
                        "\"{name}\" in [shortcuts] must be keys in quotes, such as \"<Ctrl>t\", or \"\" for none",
                    )
                    .replace("{name}", name);
                    let line = lines.line(&[Step::Key(SHORTCUTS), Step::Key(name)]);
                    problems.push(Problem::new(&path, line, &text).to_string());
                }
            }
        }
        Some(_) => {
            let text = gettext("\"shortcuts\" must be a table: [shortcuts]");
            let line = lines.line(&[Step::Key(SHORTCUTS)]);
            problems.push(Problem::new(&path, line, &text).to_string());
        }
        None => {}
    }
    problems
}

/// Writes the settings into the file as it is now: other keys, comments and
/// the order stay. Blocking.
pub fn save(config_dir: &Path, settings: &Settings) -> Result<(), String> {
    let edit = |document: &mut toml_edit::DocumentMut| {
        let table = document.as_table_mut();
        document::set(table, "color-scheme", settings.scheme.name());
        document::set(table, "show-ssh-hosts", settings.show_ssh_hosts);
        // Newer settings are written once they are not the default.
        let buttons = settings.window_buttons;
        if buttons != WindowButtons::default() || table.contains_key("window-buttons") {
            document::set(table, "window-buttons", buttons.name());
        }
        let colors = &settings.terminal_colors;
        if *colors != TerminalColors::default() || table.contains_key("terminal-colors") {
            document::set(table, "terminal-colors", colors.name());
        }
        let font = settings.terminal_font.as_str();
        if font != TERMINAL_FONT || table.contains_key("terminal-font") {
            document::set(table, "terminal-font", font);
        }
        let auto = settings.sftp_sidebar_auto;
        if !auto || table.contains_key(SFTP_SIDEBAR_AUTO) {
            document::set(table, SFTP_SIDEBAR_AUTO, auto);
        }
        if let Some(divider) = settings.files_divider {
            document::set(table, "files-divider", i64::from(divider));
        }
        let toolbar = settings.toolbar;
        if toolbar != Toolbar::default() || table.contains_key(TOOLBAR) {
            document::set(table, TOOLBAR, toolbar.name());
        }
        let size = settings.text_size;
        if size != TEXT_SIZE || table.contains_key(TEXT_SIZE_KEY) {
            document::set(table, TEXT_SIZE_KEY, i64::from(size));
        }
        let notice = settings.connection_notice;
        if !notice || table.contains_key(CONNECTION_NOTICE) {
            document::set(table, CONNECTION_NOTICE, notice);
        }
        let load = settings.server_load;
        if load || table.contains_key(SERVER_LOAD) {
            document::set(table, SERVER_LOAD, load);
        }
        let edit = settings.edit_ssh_config;
        if !edit || table.contains_key(EDIT_SSH_CONFIG) {
            document::set(table, EDIT_SSH_CONFIG, edit);
        }
        let include = settings.ssh_config_include;
        if !include || table.contains_key(SSH_CONFIG_INCLUDE) {
            document::set(table, SSH_CONFIG_INCLUDE, include);
        }
        for (key, shown) in [
            (SHOW_RAIL, settings.show_rail),
            (SHOW_QUICK_CONNECT, settings.show_quick_connect),
        ] {
            if !shown || table.contains_key(key) {
                document::set(table, key, shown);
            }
        }
        let close = settings.close_ended_tabs;
        if close || table.contains_key(CLOSE_ENDED_TABS) {
            document::set(table, CLOSE_ENDED_TABS, close);
        }
        let sign_out = settings.rdp_sign_out;
        if sign_out || table.contains_key(RDP_SIGN_OUT) {
            document::set(table, RDP_SIGN_OUT, sign_out);
        }
        let accent = settings.accent;
        if accent != Accent::default() || table.contains_key(ACCENT) {
            document::set(table, ACCENT, accent.name());
        }
        let news = settings.whats_new;
        if !news || table.contains_key(WHATS_NEW) {
            document::set(table, WHATS_NEW, news);
        }
        // The keys of the shortcuts, as the settings window sets them. The
        // table keeps its comments; a key back at its default goes; what is
        // not text there is the user's to repair and stays.
        if !table.contains_key(SHORTCUTS) && !settings.shortcuts.is_empty() {
            table.insert(SHORTCUTS, toml_edit::Item::Table(toml_edit::Table::new()));
        }
        if let Some(keys) = table.get_mut(SHORTCUTS).and_then(|i| i.as_table_mut()) {
            let gone: Vec<String> = keys
                .iter()
                .filter(|(name, value)| {
                    value.as_str().is_some() && !settings.shortcuts.contains_key(*name)
                })
                .map(|(name, _)| name.to_owned())
                .collect();
            for name in gone {
                keys.remove(&name);
            }
            for (name, value) in &settings.shortcuts {
                document::set(keys, name, value.as_str());
            }
        }
        Ok(())
    };
    document::update(&file(config_dir), false, HEADER, edit)
        .map(|_| ())
        .map_err(|problem| problem.to_string())
}

/// The file of the settings, with a table [shortcuts] in it: where it has
/// none, one is added at the end with every shortcut as a comment, by its
/// name and with its keys, to take the # from (GitHub issue 33). A
/// table that is there stays as it is. Blocking.
pub fn with_shortcuts(config_dir: &Path, defaults: &[(String, String)]) -> Result<PathBuf, String> {
    let edit = |document: &mut toml_edit::DocumentMut| {
        if document.contains_key(SHORTCUTS) {
            return Ok(());
        }
        // An empty line before it, also below the header of a new file.
        let mut text = document.to_string();
        if text.is_empty() {
            text.push('\n');
        } else if !text.ends_with("\n\n") {
            text.push_str(if text.ends_with('\n') { "\n" } else { "\n\n" });
        }
        text.push_str(&format!("[{SHORTCUTS}]\n"));
        text.push_str(
            "# Other keys for the shortcuts of the window: take the # from a line\n\
             # and change its keys, as GTK writes them, or \"\" for none. Refresh\n\
             # (Ctrl+Shift+R) reads them again.\n",
        );
        for (name, keys) in defaults {
            text.push_str(&format!("# {name} = \"{keys}\"\n"));
        }
        *document = text
            .parse()
            .map_err(|err: toml_edit::TomlError| err.to_string())?;
        Ok(())
    };
    let path = file(config_dir);
    document::update(&path, false, HEADER, edit).map_err(|problem| problem.to_string())?;
    Ok(path)
}

/// Stores `ssh_config_include = false` alone, as the question about the
/// Include line is answered with "Only in Lotse"; the other keys stay as
/// they are. Blocking.
pub fn decline_include(config_dir: &Path) -> Result<(), String> {
    let edit = |document: &mut toml_edit::DocumentMut| {
        document::set(document.as_table_mut(), SSH_CONFIG_INCLUDE, false);
        Ok(())
    };
    document::update(&file(config_dir), false, HEADER, edit)
        .map(|_| ())
        .map_err(|problem| problem.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_server_load_is_off_until_switched_on() {
        let dir = crate::testdir::TestDir::new("set-load");
        assert!(!load(&dir).expect("load").server_load);
        let on = Settings {
            server_load: true,
            ..Settings::default()
        };
        save(&dir, &on).expect("save");
        let text = fs::read_to_string(file(&dir)).expect("read");
        assert!(text.contains("server-load = true"), "{text}");
        assert!(load(&dir).expect("load").server_load);
        fs::write(file(&dir), "server-load = 1\n").expect("write");
        assert!(!load(&dir).expect("load").server_load);
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("server-load"),
            "{problems:?}"
        );
    }

    #[test]
    fn accent_and_news_are_kept() {
        let dir = crate::testdir::TestDir::new("set-accent");
        let loaded = load(&dir).expect("load");
        assert_eq!((loaded.accent, loaded.whats_new), (Accent::Lotse, true));
        save(&dir, &Settings::default()).expect("save");
        let text = || fs::read_to_string(file(&dir)).expect("read");
        assert!(
            !text().contains("accent") && !text().contains("whats-new"),
            "{}",
            text()
        );
        let changed = Settings {
            accent: Accent::Purple,
            whats_new: false,
            ..Settings::default()
        };
        save(&dir, &changed).expect("save");
        assert!(
            text().contains("accent-color = \"purple\"\nwhats-new = false\n"),
            "{}",
            text()
        );
        assert_eq!(load(&dir), Ok(changed));
        assert!(
            Accent::ALL
                .iter()
                .all(|a| Accent::from_name(a.name()) == Some(*a))
        );
        fs::write(file(&dir), "accent-color = \"mauve\"\nwhats-new = 0\n").expect("write");
        assert_eq!(load(&dir), Ok(Settings::default()));
        let problems = problems(&dir);
        assert!(
            problems.len() == 2 && problems[0].contains(":1: ") && problems[1].contains(":2: "),
            "{problems:?}"
        );
    }

    #[test]
    fn editing_ssh_config_is_on_until_switched_off() {
        let dir = crate::testdir::TestDir::new("set-edit");
        assert!(load(&dir).expect("load").edit_ssh_config);
        let off = Settings {
            edit_ssh_config: false,
            ..Settings::default()
        };
        save(&dir, &off).expect("save");
        let text = fs::read_to_string(file(&dir)).expect("read");
        assert!(text.contains("edit_ssh_config = false"), "{text}");
        assert!(!load(&dir).expect("load").edit_ssh_config);
        save(&dir, &Settings::default()).expect("save");
        assert!(load(&dir).expect("load").edit_ssh_config);
    }

    #[test]
    fn the_include_line_is_asked_for_until_declined() {
        let dir = crate::testdir::TestDir::new("set-include");
        assert!(load(&dir).expect("load").ssh_config_include);
        save(&dir, &Settings::default()).expect("save");
        let text = fs::read_to_string(file(&dir)).expect("read");
        assert!(!text.contains("ssh_config_include"), "{text}");
        let off = Settings {
            ssh_config_include: false,
            ..Settings::default()
        };
        save(&dir, &off).expect("save");
        let text = fs::read_to_string(file(&dir)).expect("read");
        assert!(text.contains("ssh_config_include = false"), "{text}");
        assert!(!load(&dir).expect("load").ssh_config_include);
        // Declined in the question: that key alone, the others stay.
        fs::write(file(&dir), "# mine\nserver-load = true\n").expect("write");
        decline_include(&dir).expect("decline");
        let text = fs::read_to_string(file(&dir)).expect("read");
        assert_eq!(
            text,
            "# mine\nserver-load = true\nssh_config_include = false\n"
        );
        fs::write(file(&dir), "ssh_config_include = \"no\"\n").expect("write");
        assert!(load(&dir).expect("load").ssh_config_include);
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("ssh_config_include"),
            "{problems:?}"
        );
    }

    #[test]
    fn the_connection_notice_is_on_until_switched_off() {
        let dir = crate::testdir::TestDir::new("set-notice");
        assert!(load(&dir).expect("load").connection_notice);
        let off = Settings {
            connection_notice: false,
            ..Settings::default()
        };
        save(&dir, &off).expect("save");
        let text = fs::read_to_string(file(&dir)).expect("read");
        assert!(text.contains("connection-notice = false"), "{text}");
        assert!(!load(&dir).expect("load").connection_notice);
        fs::write(file(&dir), "connection-notice = 'no'\n").expect("write");
        assert!(load(&dir).expect("load").connection_notice);
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("connection-notice"),
            "{problems:?}"
        );
    }

    /// Keys for shortcuts are read from [shortcuts], never written, and stay
    /// as the user wrote them (GitHub issue 20).
    #[test]
    fn shortcuts_are_read_from_their_table() {
        let dir = crate::testdir::TestDir::new("set-keys");
        fs::create_dir_all(dir.join("lotse")).expect("dir");
        let text = "[shortcuts]\nnew-tab = '<Ctrl>t' # mine\nsplit-vertical = ''\nfind = 3\n";
        fs::write(file(&dir), text).expect("write");
        let loaded = load(&dir).expect("load");
        let keys: Vec<(&str, &str)> = loaded
            .shortcuts
            .iter()
            .map(|(name, keys)| (name.as_str(), keys.as_str()))
            .collect();
        assert_eq!(keys, [("new-tab", "<Ctrl>t"), ("split-vertical", "")]);
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("\"find\"") && problems[0].contains(":4"),
            "{problems:?}"
        );
        save(&dir, &loaded).expect("save");
        let saved = fs::read_to_string(file(&dir)).expect("read");
        assert!(saved.contains("new-tab = '<Ctrl>t' # mine\n"), "{saved}");
        fs::write(file(&dir), "shortcuts = 1\n").expect("write");
        assert_eq!(super::problems(&dir).len(), 1);
        assert!(load(&dir).expect("load").shortcuts.is_empty());
    }

    /// The keys that the settings window gives are written into [shortcuts],
    /// which keeps its comments; a key that is taken out goes, and what is
    /// no text stays for the user to repair (decision 410).
    #[test]
    fn shortcuts_are_written_as_the_window_sets_them() {
        let dir = crate::testdir::TestDir::new("set-keys-save");
        fs::create_dir_all(dir.join("lotse")).expect("dir");
        // No table and no keys: none is added.
        save(&dir, &Settings::default()).expect("save");
        assert!(
            !fs::read_to_string(file(&dir))
                .expect("read")
                .contains("[shortcuts]")
        );
        let mut settings = load(&dir).expect("load");
        settings
            .shortcuts
            .insert("new-tab".into(), "<Control>t".into());
        save(&dir, &settings).expect("save");
        let saved = fs::read_to_string(file(&dir)).expect("read");
        assert!(
            saved.contains("[shortcuts]\nnew-tab = \"<Control>t\"\n"),
            "{saved}"
        );
        // Comments and what is no text stay; a key taken out goes.
        let text = "[shortcuts]\n# close-tab = \"<Ctrl><Shift>w\"\nnew-tab = \"<Ctrl>t\" # mine\nfind = 3\nsplit-vertical = \"\"\n";
        fs::write(file(&dir), text).expect("write");
        let mut settings = load(&dir).expect("load");
        settings.shortcuts.remove("split-vertical");
        settings.shortcuts.insert("new-tab".into(), "<Alt>t".into());
        save(&dir, &settings).expect("save");
        let saved = fs::read_to_string(file(&dir)).expect("read");
        assert!(
            saved.contains("# close-tab = \"<Ctrl><Shift>w\"\n"),
            "{saved}"
        );
        assert!(saved.contains("new-tab = \"<Alt>t\" # mine\n"), "{saved}");
        assert!(saved.contains("find = 3\n"), "{saved}");
        assert!(!saved.contains("split-vertical"), "{saved}");
        let keys = load(&dir).expect("load").shortcuts;
        assert_eq!(keys.get("new-tab").map(String::as_str), Some("<Alt>t"));
        assert_eq!(keys.len(), 1);
    }

    /// A table [shortcuts] with each shortcut as a comment is added where
    /// there is none; it stays through a save, and once there it is not
    /// added again (GitHub issue 33).
    #[test]
    fn shortcuts_are_offered_as_comments() {
        let dir = crate::testdir::TestDir::new("set-offer");
        let defaults = [
            ("new-tab".to_owned(), "<Ctrl><Shift>t".to_owned()),
            ("find".to_owned(), "<Ctrl><Shift>f".to_owned()),
        ];
        // No file yet: the header, then the table.
        let path = with_shortcuts(&dir, &defaults).expect("offer");
        let text = fs::read_to_string(&path).expect("read");
        assert!(
            text.starts_with(&format!("{HEADER}\n[shortcuts]\n")),
            "{text}"
        );
        assert!(
            text.contains("\n[shortcuts]\n# Other keys")
                && text.ends_with("# new-tab = \"<Ctrl><Shift>t\"\n# find = \"<Ctrl><Shift>f\"\n"),
            "{text}"
        );
        assert!(load(&dir).expect("load").shortcuts.is_empty());
        assert!(problems(&dir).is_empty());
        // A save keeps it; a line without its # counts.
        let settings = Settings {
            text_size: 125,
            ..load(&dir).expect("load")
        };
        save(&dir, &settings).expect("save");
        let saved = fs::read_to_string(&path).expect("read");
        assert!(saved.contains("text-size = 125\n"), "{saved}");
        assert!(saved.contains("# find = \"<Ctrl><Shift>f\"\n"), "{saved}");
        fs::write(&path, saved.replace("# find", "find")).expect("write");
        let loaded = load(&dir).expect("load");
        assert_eq!(
            loaded.shortcuts.get("find").map(String::as_str),
            Some("<Ctrl><Shift>f")
        );
        // Not twice.
        let before = fs::read_to_string(&path).expect("read");
        with_shortcuts(&dir, &defaults).expect("offer");
        assert_eq!(fs::read_to_string(&path).expect("read"), before);
        // A file with values but no table gets it after an empty line.
        fs::write(&path, "toolbar = \"compact\"\n").expect("write");
        with_shortcuts(&dir, &defaults).expect("offer");
        let text = fs::read_to_string(&path).expect("read");
        assert!(
            text.starts_with("toolbar = \"compact\"\n\n[shortcuts]\n"),
            "{text}"
        );
    }

    /// Rail and quick-connect field are shown until they are hidden, and
    /// written only then (GitHub issues 19 and 21).
    #[test]
    fn rail_and_quick_connect_can_be_hidden() {
        let dir = crate::testdir::TestDir::new("set-hide");
        let shown = load(&dir).expect("load");
        assert!(shown.show_rail && shown.show_quick_connect);
        save(&dir, &shown).expect("save");
        let text = || fs::read_to_string(file(&dir)).expect("read");
        assert!(!text().contains("show-rail") && !text().contains("show-quick"));
        let hidden = Settings {
            show_rail: false,
            show_quick_connect: false,
            ..Settings::default()
        };
        save(&dir, &hidden).expect("save");
        assert_eq!(load(&dir), Ok(hidden));
        assert!(text().contains("show-rail = false\nshow-quick-connect = false\n"));
        fs::write(file(&dir), "show-rail = 'no'\n").expect("write");
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("show-rail"),
            "{problems:?}"
        );
        assert!(load(&dir).expect("load").show_rail);
    }

    /// The text of the window keeps its size until the user picks another,
    /// which is written only then (decision 382).
    #[test]
    fn the_text_size_is_a_percentage_in_its_range() {
        let dir = crate::testdir::TestDir::new("set-text-size");
        let kept = load(&dir).expect("load");
        assert_eq!(kept.text_size, 100);
        save(&dir, &kept).expect("save");
        let text = || fs::read_to_string(file(&dir)).expect("read");
        assert!(!text().contains("text-size"));
        assert!(TEXT_SIZES.iter().all(|size| TEXT_SIZE_RANGE.contains(size)));
        let larger = Settings {
            text_size: 125,
            ..Settings::default()
        };
        save(&dir, &larger).expect("save");
        assert_eq!(load(&dir), Ok(larger));
        assert!(text().contains(
            "text-size = 125
"
        ));
        for wrong in [
            "text-size = 300
",
            "text-size = -5
",
            "text-size = '110'
",
        ] {
            fs::write(file(&dir), wrong).expect("write");
            let problems = problems(&dir);
            assert!(
                problems.len() == 1 && problems[0].contains("from 75 to 200"),
                "{wrong}: {problems:?}"
            );
            assert_eq!(load(&dir).expect("load").text_size, 100);
        }
    }

    /// Ended tabs stay until the user says otherwise, which is written only
    /// then (GitHub issue 29).
    #[test]
    fn ended_tabs_can_be_closed() {
        let dir = crate::testdir::TestDir::new("set-close-ended");
        let kept = load(&dir).expect("load");
        assert!(!kept.close_ended_tabs);
        save(&dir, &kept).expect("save");
        let text = || fs::read_to_string(file(&dir)).expect("read");
        assert!(!text().contains("close-ended"));
        let closing = Settings {
            close_ended_tabs: true,
            ..Settings::default()
        };
        save(&dir, &closing).expect("save");
        assert_eq!(load(&dir), Ok(closing));
        assert!(text().contains("close-ended-tabs = true\n"));
        fs::write(file(&dir), "close-ended-tabs = 1\n").expect("write");
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("close-ended-tabs"),
            "{problems:?}"
        );
        assert!(!load(&dir).expect("load").close_ended_tabs);
    }

    /// Signing out of RDP sessions is off until the user turns it on
    /// (GitHub issue 45).
    #[test]
    fn rdp_sessions_can_sign_out_by_default() {
        let dir = crate::testdir::TestDir::new("set-sign-out");
        assert!(!load(&dir).expect("load").rdp_sign_out);
        save(&dir, &Settings::default()).expect("save");
        let text = || fs::read_to_string(file(&dir)).expect("read");
        assert!(!text().contains("rdp-sign-out"));
        let on = Settings {
            rdp_sign_out: true,
            ..Settings::default()
        };
        save(&dir, &on).expect("save");
        assert_eq!(load(&dir), Ok(on));
        assert!(text().contains("rdp-sign-out = true\n"));
        fs::write(file(&dir), "rdp-sign-out = \"yes\"\n").expect("write");
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("rdp-sign-out"),
            "{problems:?}"
        );
    }

    #[test]
    fn round_trip_and_defaults() {
        let dir = crate::testdir::TestDir::new("set");
        assert_eq!(load(&dir), Ok(Settings::default()));
        let settings = Settings {
            scheme: Scheme::Light,
            show_ssh_hosts: true,
            ..Settings::default()
        };
        save(&dir, &settings).expect("save");
        assert_eq!(load(&dir), Ok(settings.clone()));
        // A setting that is the default is not written until it is changed,
        // and stays in the file from then on.
        let text = || fs::read_to_string(file(&dir)).expect("read");
        assert!(!text().contains("window-buttons"));
        let all = Settings {
            window_buttons: WindowButtons::All,
            ..settings.clone()
        };
        save(&dir, &all).expect("save");
        assert!(text().ends_with("window-buttons = \"all\"\n"));
        assert_eq!(load(&dir), Ok(all.clone()));
        save(&dir, &settings).expect("save");
        assert!(text().ends_with("window-buttons = \"system\"\n"));
        fs::write(file(&dir), "window-buttons = 'most'\n").expect("write");
        assert_eq!(load(&dir), Ok(Settings::default()));
        let problems = problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains(":1: "),
            "{problems:?}"
        );
        assert_eq!(
            WindowButtons::All.layout(),
            Some(":minimize,maximize,close")
        );
        assert_eq!(WindowButtons::System.layout(), None);
        // The look of the terminals, the same way.
        let _ = fs::remove_file(file(&dir));
        save(&dir, &settings).expect("save");
        assert!(!text().contains("terminal"));
        let look = Settings {
            terminal_colors: TerminalColors::SolarizedLight,
            terminal_font: "DejaVu Sans Mono 13".into(),
            ..settings.clone()
        };
        save(&dir, &look).expect("save");
        let end =
            "terminal-colors = \"solarized-light\"\nterminal-font = \"DejaVu Sans Mono 13\"\n";
        assert!(text().ends_with(end), "{}", text());
        assert_eq!(load(&dir), Ok(look));
        fs::write(
            file(&dir),
            "terminal-colors = 'pink!'\nterminal-font = ''\n",
        )
        .expect("write");
        assert_eq!(load(&dir), Ok(Settings::default()));
        let problems = super::problems(&dir);
        assert!(
            problems.len() == 2 && problems[1].contains(":2: "),
            "{problems:?}"
        );
        // An own scheme is kept by its name; without its file it is told.
        fs::write(file(&dir), "terminal-colors = 'pink'\n").expect("write");
        let own = TerminalColors::Own("pink".into());
        assert_eq!(load(&dir).map(|s| s.terminal_colors), Ok(own.clone()));
        let problems = super::problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("themes"),
            "{problems:?}"
        );
        let themes = crate::themes::folder(&dir);
        fs::create_dir_all(&themes).expect("folder");
        let palette = vec!["\"#000000\""; 16].join(", ");
        let scheme = format!("foreground = '#fff'\nbackground = '#000'\npalette = [{palette}]\n");
        fs::write(themes.join("pink.toml"), scheme).expect("write");
        assert_eq!(super::problems(&dir), Vec::<String>::new());
        save(
            &dir,
            &Settings {
                terminal_colors: own,
                ..Settings::default()
            },
        )
        .expect("save");
        assert!(
            text().starts_with("terminal-colors = 'pink'\n"),
            "{}",
            text()
        );
        fs::remove_dir_all(&themes).expect("remove");
        assert!(!valid_font("a\nb") && !valid_font(&"x".repeat(201)) && valid_font("Hack 10"));
        fs::write(file(&dir), "color-scheme = 7\nshow-ssh-hosts = 'x'\n").expect("write");
        assert_eq!(load(&dir), Ok(Settings::default()));
        // The sidebar that follows the tab: on unless switched off.
        let _ = fs::remove_file(file(&dir));
        save(&dir, &settings).expect("save");
        assert!(!text().contains("sftp_sidebar_auto"));
        let manual = Settings {
            sftp_sidebar_auto: false,
            ..settings.clone()
        };
        save(&dir, &manual).expect("save");
        assert!(
            text().ends_with("sftp_sidebar_auto = false\n"),
            "{}",
            text()
        );
        assert_eq!(load(&dir), Ok(manual));
        save(&dir, &settings).expect("save");
        assert!(text().ends_with("sftp_sidebar_auto = true\n"));
        // The divider of the files tabs: only once it was moved.
        assert!(!text().contains("files-divider"));
        let moved = Settings {
            files_divider: Some(512),
            ..settings.clone()
        };
        save(&dir, &moved).expect("save");
        assert!(text().ends_with("files-divider = 512\n"), "{}", text());
        assert_eq!(load(&dir), Ok(moved));
        for bad in ["-1", "'x'", "100001"] {
            fs::write(file(&dir), format!("files-divider = {bad}\n")).expect("write");
            assert_eq!(load(&dir), Ok(Settings::default()));
            assert_eq!(super::problems(&dir).len(), 1, "{bad}");
        }
        // The toolbar: large unless it is made compact.
        let _ = fs::remove_file(file(&dir));
        save(&dir, &settings).expect("save");
        assert!(!text().contains("toolbar"));
        let compact = Settings {
            toolbar: Toolbar::Compact,
            ..settings.clone()
        };
        save(&dir, &compact).expect("save");
        assert!(text().ends_with("toolbar = \"compact\"\n"), "{}", text());
        assert_eq!(load(&dir), Ok(compact));
        save(&dir, &settings).expect("save");
        assert!(text().ends_with("toolbar = \"large\"\n"), "{}", text());
        fs::write(file(&dir), "toolbar = 'huge'\n").expect("write");
        assert_eq!(load(&dir), Ok(Settings::default()));
        let problems = super::problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("\"toolbar\""),
            "{problems:?}"
        );
        fs::write(file(&dir), "sftp_sidebar_auto = 'no'\n").expect("write");
        assert_eq!(load(&dir), Ok(Settings::default()));
        let problems = super::problems(&dir);
        assert!(
            problems.len() == 1 && problems[0].contains("sftp_sidebar_auto"),
            "{problems:?}"
        );
        fs::write(file(&dir), "not toml").expect("write");
        assert!(load(&dir).is_err());
    }

    #[test]
    fn saving_keeps_what_the_user_wrote() {
        let dir = crate::testdir::TestDir::new("set-keep");
        fs::create_dir_all(dir.join("lotse")).expect("dir");
        let text =
            "# my notes\nshow-ssh-hosts = false # not yet\n\ncolor-scheme = 'light'\nother = 1\n";
        fs::write(file(&dir), text).expect("write");
        assert_eq!(problems(&dir), Vec::<String>::new());
        let settings = Settings {
            scheme: Scheme::Light,
            show_ssh_hosts: true,
            ..Settings::default()
        };
        save(&dir, &settings).expect("save");
        let new = fs::read_to_string(file(&dir)).expect("read");
        assert_eq!(new, text.replace("false # not yet", "true # not yet"));
        // What is not understood is named with its line, and a broken file is
        // neither read nor written.
        fs::write(
            file(&dir),
            "# x\ncolor-scheme = 7\n\nshow-ssh-hosts = 'x'\n",
        )
        .expect("write");
        let found = problems(&dir);
        let name = file(&dir).display().to_string();
        assert_eq!(found.len(), 2);
        assert!(found[0].starts_with(&format!("{name}:2: ")), "{found:?}");
        assert!(found[1].starts_with(&format!("{name}:4: ")), "{found:?}");
        fs::write(file(&dir), "a = 1\nb = \n").expect("write");
        let error = load(&dir).expect_err("broken");
        assert!(error.starts_with(&format!("{name}:2: ")), "{error}");
        let error = save(&dir, &settings).expect_err("broken");
        assert!(error.starts_with(&format!("{name}:2: ")), "{error}");
        assert_eq!(
            fs::read_to_string(file(&dir)).expect("read"),
            "a = 1\nb = \n"
        );
    }
}

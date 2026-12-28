// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings in one window in the middle, a page for each area (see
//! ROADMAP, 1.9). Every change applies at once and is stored in
//! settings.toml by the window, which also hands back what changed
//! elsewhere, so that the rows always show the settings as they are.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, glib, pango};

use crate::i18n::gettext;
use crate::settings::{
    Accent, Scheme, Settings, TERMINAL_FONT, TEXT_SIZES, TerminalColors, Toolbar, WindowButtons,
};
use crate::terminal::Look;
use lotse_core::presets::{self, PRESETS, Preset};

/// The names of the pages, to open one of them.
pub const GENERAL: &str = "general";
pub const APPEARANCE: &str = "appearance";
pub const TERMINAL: &str = "terminal";
pub const SSH: &str = "ssh";
pub const SHORTCUTS: &str = "shortcuts";

/// A change of the settings, which the window applies and stores.
pub type Change = Box<dyn Fn(&mut Settings)>;

/// What the window does for the rows that need more than a change.
pub struct Actions {
    pub change: Box<dyn Fn(Change)>,
    /// The Include line of ~/.ssh/config on (true) or off.
    pub include: Box<dyn Fn(bool)>,
    /// A copy of these colors as an own scheme, opened to change it.
    pub copy_colors: Box<dyn Fn(TerminalColors)>,
}

pub struct Preferences {
    pub dialog: adw::PreferencesDialog,
    /// While the rows are set from the settings: their signals change nothing.
    filling: Cell<bool>,
    actions: Actions,
    // General
    window_buttons: adw::ComboRow,
    close_ended_tabs: adw::SwitchRow,
    rdp_sign_out: adw::SwitchRow,
    whats_new: adw::SwitchRow,
    // Appearance
    presets: Vec<(gtk::ToggleButton, &'static Preset)>,
    scheme: adw::ComboRow,
    accent: adw::ComboRow,
    text_size: adw::ComboRow,
    /// The sizes of `text_size`, in its order.
    text_sizes: RefCell<Vec<u32>>,
    toolbar: adw::ComboRow,
    show_rail: adw::SwitchRow,
    show_quick_connect: adw::SwitchRow,
    // Terminal
    colors: adw::ComboRow,
    /// The schemes of `colors`, in its order.
    color_choices: RefCell<Vec<TerminalColors>>,
    colors_preview: gtk::DrawingArea,
    font: gtk::FontDialogButton,
    connection_notice: adw::SwitchRow,
    server_load: adw::SwitchRow,
    // SSH
    show_ssh_hosts: adw::SwitchRow,
    edit_ssh_config: adw::SwitchRow,
    sftp_sidebar_auto: adw::SwitchRow,
    ssh_config_include: adw::SwitchRow,
    // Keyboard shortcuts
    keys: Vec<KeyRow>,
    /// The settings as last shown, for the pictures of the presets.
    shown: RefCell<Settings>,
}

/// The row of a shortcut: what it does, its name in settings.toml, its keys.
struct KeyRow {
    name: String,
    row: adw::ActionRow,
    keys: gtk::Label,
    /// Shown when another shortcut has the same keys (by hand in the file).
    clash: gtk::Image,
    reset: gtk::Button,
}

/// The keys as GTK shows them, such as "Ctrl+Shift+T"; "None" for none.
fn keys_label(keys: &str) -> String {
    if keys.is_empty() {
        return gettext("None");
    }
    gtk::accelerator_parse(keys)
        .map(|(key, mods)| gtk::accelerator_get_label(key, mods).to_string())
        .unwrap_or_else(|| keys.to_owned())
}

/// Keys that only change others, which are not a shortcut by themselves.
fn only_modifier(key: gdk::Key) -> bool {
    use gdk::Key;
    [
        Key::Shift_L,
        Key::Shift_R,
        Key::Control_L,
        Key::Control_R,
        Key::Alt_L,
        Key::Alt_R,
        Key::Meta_L,
        Key::Meta_R,
        Key::Super_L,
        Key::Super_R,
        Key::Hyper_L,
        Key::Hyper_R,
        Key::ISO_Level3_Shift,
        Key::ISO_Level5_Shift,
        Key::Caps_Lock,
        Key::Num_Lock,
    ]
    .contains(&key)
}

const SCHEMES: [Scheme; 3] = [Scheme::Dark, Scheme::System, Scheme::Light];
const BUTTONS: [WindowButtons; 2] = [WindowButtons::System, WindowButtons::All];
const TOOLBARS: [Toolbar; 2] = [Toolbar::Large, Toolbar::Compact];

fn combo(title: &str, names: &[String]) -> adw::ComboRow {
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    adw::ComboRow::builder()
        .title(title)
        .model(&gtk::StringList::new(&names))
        .build()
}

fn switch(title: &str, subtitle: &str) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder().title(title).build();
    if !subtitle.is_empty() {
        row.set_subtitle(subtitle);
    }
    row
}

fn group(title: &str) -> adw::PreferencesGroup {
    adw::PreferencesGroup::builder().title(title).build()
}

fn page(name: &str, title: &str, icon: &str) -> adw::PreferencesPage {
    adw::PreferencesPage::builder()
        .name(name)
        .title(title)
        .icon_name(icon)
        .build()
}

pub fn scheme_title(scheme: Scheme) -> String {
    match scheme {
        Scheme::Dark => gettext("Dark"),
        Scheme::System => gettext("Follow system"),
        Scheme::Light => gettext("Light"),
    }
}

pub fn accent_title(accent: Accent) -> String {
    match accent {
        Accent::Lotse => gettext("Lotse"),
        Accent::System => gettext("As the system"),
        Accent::Blue => gettext("Blue"),
        Accent::Teal => gettext("Teal"),
        Accent::Green => gettext("Green"),
        Accent::Yellow => gettext("Yellow"),
        Accent::Orange => gettext("Orange"),
        Accent::Red => gettext("Red"),
        Accent::Pink => gettext("Pink"),
        Accent::Purple => gettext("Purple"),
        Accent::Slate => gettext("Slate"),
    }
}

pub fn preset_title(preset: &Preset) -> String {
    match preset.id {
        "lotse-dark" => gettext("Lotse dark"),
        "lotse-light" => gettext("Lotse light"),
        "system" => gettext("As the system"),
        "solarized-dark" => gettext("Solarized dark"),
        "solarized-light" => gettext("Solarized light"),
        "gruvbox-dark" => gettext("Gruvbox dark"),
        "gruvbox-light" => gettext("Gruvbox light"),
        "dracula" => "Dracula".to_owned(),
        "nord" => "Nord".to_owned(),
        "one-dark" => "One Dark".to_owned(),
        "tango" => "Tango".to_owned(),
        other => other.to_owned(),
    }
}

fn set_source(cairo: &gtk::cairo::Context, color: &gdk::RGBA) {
    cairo.set_source_rgba(
        f64::from(color.red()),
        f64::from(color.green()),
        f64::from(color.blue()),
        f64::from(color.alpha()),
    );
}

fn rgba(text: &str) -> gdk::RGBA {
    gdk::RGBA::parse(text).unwrap_or(gdk::RGBA::BLACK)
}

/// A small picture of a look: the ground of the window with a bar in the
/// accent color, and a terminal with lines in its colors.
fn draw_look(
    cairo: &gtk::cairo::Context,
    width: f64,
    height: f64,
    ground: Option<(gdk::RGBA, gdk::RGBA)>,
    look: &Look,
) {
    let (x, y) = match ground {
        Some((ground, accent)) => {
            set_source(cairo, &ground);
            cairo.rectangle(0.0, 0.0, width, height);
            let _ = cairo.fill();
            set_source(cairo, &accent);
            cairo.rectangle(6.0, 6.0, width * 0.35, 6.0);
            let _ = cairo.fill();
            (6.0, 18.0)
        }
        None => (0.0, 0.0),
    };
    let (w, h) = (width - 2.0 * x, height - y - x);
    set_source(cairo, &rgba(&look.background));
    cairo.rectangle(x, y, w, h);
    let _ = cairo.fill();
    // A line of text, then the colors as two rows of squares.
    set_source(cairo, &rgba(&look.foreground));
    cairo.rectangle(x + 6.0, y + 6.0, w * 0.5, 4.0);
    let _ = cairo.fill();
    let size = ((w - 12.0) / 8.0).min((h - 20.0) / 2.0).max(2.0);
    for (index, color) in look.palette.iter().enumerate() {
        let column = (index % 8) as f64;
        let row = (index / 8) as f64;
        set_source(cairo, &rgba(color));
        cairo.rectangle(
            x + 6.0 + column * size,
            y + 16.0 + row * size,
            size - 1.0,
            size - 1.0,
        );
        let _ = cairo.fill();
    }
}

impl Preferences {
    pub fn new(settings: &Settings, actions: Actions) -> Rc<Self> {
        let dialog = adw::PreferencesDialog::builder()
            .title(gettext("Settings"))
            .search_enabled(true)
            .content_width(720)
            .content_height(640)
            .build();
        // Every change is saved at once: a click beside it loses nothing
        // (GitHub issue 54).
        crate::widgets::close_beside(&dialog);

        // General
        let general = page(GENERAL, &gettext("General"), crate::icons::SLIDERS);
        let window_buttons = combo(
            &gettext("Window buttons"),
            &[
                gettext("As the system"),
                gettext("Always minimize, maximize, close"),
            ],
        );
        let close_ended_tabs = switch(
            &gettext("Close tabs when their session ends"),
            &gettext("Not after an error, so that it can be read"),
        );
        let whats_new = switch(
            &gettext("What's new after an update"),
            &gettext("Once after an update; it stays under Help, What's New"),
        );
        let window = group(&gettext("Window"));
        window.add(&window_buttons);
        window.add(&close_ended_tabs);
        window.add(&whats_new);
        window.set_header_suffix(Some(&crate::help::button(crate::help::SETTINGS)));
        general.add(&window);
        let rdp_sign_out = switch(
            &gettext("Sign out when disconnecting"),
            &gettext(
                "\"Disconnect\" signs out on the server first, so that no session goes on there; a session can say otherwise",
            ),
        );
        let rdp_tabs = group(&gettext("RDP tabs"));
        rdp_tabs.add(&rdp_sign_out);
        rdp_tabs.set_header_suffix(Some(&crate::help::button(crate::help::SIGN_OUT)));
        general.add(&rdp_tabs);

        // Appearance
        let appearance = page(APPEARANCE, &gettext("Appearance"), crate::icons::TOOL_VIEW);
        let cards = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .homogeneous(true)
            .min_children_per_line(2)
            .max_children_per_line(4)
            .row_spacing(8)
            .column_spacing(8)
            .build();
        cards.add_css_class("preset-cards");
        let mut preset_buttons: Vec<(gtk::ToggleButton, &'static Preset)> = Vec::new();
        let shown = RefCell::new(settings.clone());
        for preset in PRESETS.iter() {
            let picture = gtk::DrawingArea::builder()
                .content_width(132)
                .content_height(72)
                .build();
            let light = match preset.scheme {
                Scheme::Light => Some(true),
                Scheme::Dark => Some(false),
                Scheme::System => None,
            };
            picture.set_draw_func(move |_, cairo, width, height| {
                let light = light.unwrap_or_else(|| !adw::StyleManager::default().is_dark());
                let ground = crate::theme::window_colors(light, preset.accent);
                let look = crate::theme::terminal_look(&preset.terminal_colors, TERMINAL_FONT);
                draw_look(
                    cairo,
                    f64::from(width),
                    f64::from(height),
                    Some(ground),
                    &look,
                );
            });
            let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
            content.append(&picture);
            content.append(&gtk::Label::new(Some(&preset_title(preset))));
            let button = gtk::ToggleButton::builder()
                .child(&content)
                .css_classes(["preset-card"])
                .tooltip_text(preset_title(preset))
                .build();
            button.set_widget_name(preset.id);
            if let Some((first, _)) = preset_buttons.first() {
                button.set_group(Some(first));
            }
            cards.insert(&button, -1);
            preset_buttons.push((button, preset));
        }
        let looks = adw::PreferencesGroup::builder()
            .title(gettext("Looks"))
            .description(gettext(
                "Each sets the scheme of the window, the accent color and the colors of the terminals at once; below, each can be changed on its own.",
            ))
            .build();
        looks.add(&cards);
        appearance.add(&looks);
        let scheme = combo(&gettext("Color scheme"), &SCHEMES.map(scheme_title));
        let accent = combo(&gettext("Accent color"), &Accent::ALL.map(accent_title));
        let text_size = combo(&gettext("Text size"), &[]);
        let toolbar = combo(
            &gettext("Toolbar"),
            &[gettext("Large symbols"), gettext("Compact")],
        );
        let show_rail = switch(
            &gettext("Sidebar tabs"),
            &gettext("Sessions, Tools and Sftp at the left"),
        );
        let show_quick_connect = switch(&gettext("Quick connect field"), "");
        let own = group(&gettext("Each on its own"));
        for row in [&scheme, &accent, &text_size, &toolbar] {
            own.add(row);
        }
        own.add(&show_rail);
        own.add(&show_quick_connect);
        appearance.add(&own);

        // Terminal
        let terminal = page(TERMINAL, &gettext("Terminal"), crate::icons::TERMINAL);
        let colors = combo(&gettext("Colors"), &[]);
        let colors_preview = gtk::DrawingArea::builder()
            .content_width(160)
            .content_height(48)
            .valign(gtk::Align::Center)
            .build();
        let font = gtk::FontDialogButton::builder()
            .dialog(&crate::terminal_settings::font_dialog())
            .font_desc(&pango::FontDescription::from_string(
                &settings.terminal_font,
            ))
            .valign(gtk::Align::Center)
            .build();
        let font_reset = crate::widgets::button(crate::icons::UNDO, &gettext("Default"));
        font_reset.set_valign(gtk::Align::Center);
        let font_row = adw::ActionRow::builder().title(gettext("Font")).build();
        font_row.add_suffix(&font);
        font_row.add_suffix(&font_reset);
        let copy = gtk::Button::builder()
            .label(gettext("_Copy to Own File…"))
            .use_underline(true)
            .valign(gtk::Align::Center)
            .build();
        let folder = lotse_core::themes::folder(&crate::platform::paths().config());
        let own_row = adw::ActionRow::builder()
            .title(gettext("Own colors"))
            .subtitle(
                gettext("TOML files in {folder}; Ctrl+Shift+R reads them again")
                    .replace("{folder}", &folder.display().to_string()),
            )
            .subtitle_selectable(true)
            .build();
        own_row.add_suffix(&copy);
        let look = group(&gettext("Look"));
        look.set_description(Some(&gettext(
            "A session can have its own colors and font in its dialog.",
        )));
        colors.add_suffix(&colors_preview);
        look.add(&colors);
        look.add(&own_row);
        look.add(&font_row);
        terminal.add(&look);
        let connection_notice = switch(
            &gettext("Connection notice in SSH tabs"),
            &gettext("Where the tab goes, framed with #, before the login"),
        );
        let server_load = switch(
            &gettext("Server load in the status bar"),
            &gettext("For SSH tabs; a session can say otherwise"),
        );
        let ssh_tabs = group(&gettext("SSH tabs"));
        ssh_tabs.add(&connection_notice);
        ssh_tabs.add(&server_load);
        terminal.add(&ssh_tabs);

        // SSH
        let ssh = page(SSH, &gettext("SSH"), crate::icons::SERVER);
        let show_ssh_hosts = switch(&gettext("Show hosts from ~/.ssh/config"), "");
        let edit_ssh_config = switch(
            &gettext("Edit hosts of ~/.ssh/config"),
            &gettext(
                "Simple Host blocks, in the session dialog, after a question with the lines before and after",
            ),
        );
        let sftp_sidebar_auto = switch(
            &gettext("Sidebar follows the tab"),
            &gettext(
                "The files of an SSH tab once it is connected, the sessions for every other tab",
            ),
        );
        let ssh_config_include = switch(
            &gettext("Include line in ~/.ssh/config"),
            &gettext(
                "On: ssh outside of Lotse knows its sessions too; Lotse asks before it adds the line. Off: ~/.ssh/config stays as it is, and Lotse gives its own configuration to ssh.",
            ),
        );
        let hosts = group(&gettext("~/.ssh/config"));
        hosts.add(&show_ssh_hosts);
        hosts.add(&edit_ssh_config);
        hosts.add(&ssh_config_include);
        hosts.set_header_suffix(Some(&crate::help::button(crate::help::INCLUDE)));
        ssh.add(&hosts);
        let files = group(&gettext("Files"));
        files.add(&sftp_sidebar_auto);
        ssh.add(&files);

        // Keyboard shortcuts
        let keyboard = page(
            SHORTCUTS,
            &gettext("Keyboard Shortcuts"),
            crate::icons::KEYBOARD,
        );
        let window_keys = group(&gettext("Keys of the window"));
        window_keys.set_description(Some(&gettext(
            "Click a row and press the new keys. They need Ctrl, Alt or Super, so that typing still reaches the tab; keys without Shift are taken before the program in a tab sees them.",
        )));
        let suffix = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let file = gtk::Button::builder()
            .label(gettext("_Open settings.toml…"))
            .use_underline(true)
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .tooltip_text(gettext(
                "Opens settings.toml with every shortcut in it as a comment, by its name and with its keys",
            ))
            .build();
        file.connect_clicked(crate::toolbar::open_settings);
        suffix.append(&file);
        suffix.append(&crate::help::button(crate::help::SHORTCUTS));
        window_keys.set_header_suffix(Some(&suffix));
        let mut keys = Vec::new();
        for shortcut in crate::toolbar::changeable(&settings.shortcuts) {
            let row = adw::ActionRow::builder()
                .title(&shortcut.text)
                .subtitle(&shortcut.name)
                .activatable(true)
                .build();
            let clash = gtk::Image::from_icon_name(crate::icons::WARNING);
            clash.add_css_class("warning");
            clash.set_visible(false);
            let label = gtk::Label::builder()
                .css_classes(["keys", "dim-label"])
                .build();
            let reset = gtk::Button::builder()
                .icon_name(crate::icons::UNDO)
                .valign(gtk::Align::Center)
                .css_classes(["flat"])
                .build();
            row.add_suffix(&clash);
            row.add_suffix(&label);
            row.add_suffix(&reset);
            window_keys.add(&row);
            keys.push(KeyRow {
                name: shortcut.name,
                row,
                keys: label,
                clash,
                reset,
            });
        }
        // F1 belongs to each window and stays.
        let help = crate::toolbar::shortcuts()
            .into_iter()
            .find(|(_, keys, _)| *keys == "F1");
        if let Some((_, keys, text)) = help {
            let row = adw::ActionRow::builder()
                .title(text)
                .subtitle(gettext("Cannot be changed"))
                .build();
            row.add_suffix(
                &gtk::Label::builder()
                    .label(keys)
                    .css_classes(["keys", "dim-label"])
                    .build(),
            );
            window_keys.add(&row);
        }
        keyboard.add(&window_keys);

        for page in [&general, &appearance, &terminal, &ssh, &keyboard] {
            dialog.add(page);
        }
        let this = Rc::new(Self {
            dialog,
            filling: Cell::new(false),
            actions,
            window_buttons,
            close_ended_tabs,
            rdp_sign_out,
            whats_new,
            presets: preset_buttons,
            scheme,
            accent,
            text_size,
            text_sizes: RefCell::default(),
            toolbar,
            show_rail,
            show_quick_connect,
            colors,
            color_choices: RefCell::default(),
            colors_preview,
            font,
            connection_notice,
            server_load,
            show_ssh_hosts,
            edit_ssh_config,
            sftp_sidebar_auto,
            ssh_config_include,
            keys,
            shown,
        });
        this.connect();
        this.connect_keys();
        let weak = Rc::downgrade(&this);
        this.colors_preview
            .set_draw_func(move |_, cairo, width, height| {
                let Some(this) = weak.upgrade() else { return };
                let colors = this.chosen_colors();
                let look = crate::theme::terminal_look(&colors, TERMINAL_FONT);
                draw_look(cairo, f64::from(width), f64::from(height), None, &look);
            });
        let weak = Rc::downgrade(&this);
        font_reset.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.font
                    .set_font_desc(&pango::FontDescription::from_string(TERMINAL_FONT));
            }
        });
        let weak = Rc::downgrade(&this);
        copy.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                (this.actions.copy_colors)(this.chosen_colors());
            }
        });
        this.show(settings);
        // The window keeps its state alive while it is shown.
        let keep = RefCell::new(Some(this.clone()));
        this.dialog.connect_closed(move |_| {
            keep.take();
        });
        this
    }

    /// Opens the window over `parent`, at the page of this name if any.
    pub fn present(&self, parent: &impl IsA<gtk::Widget>, page: Option<&str>) {
        if let Some(page) = page {
            self.dialog.set_visible_page_name(page);
        }
        self.dialog.present(Some(parent));
    }

    fn change(&self, change: impl Fn(&mut Settings) + 'static) {
        if !self.filling.get() {
            (self.actions.change)(Box::new(change));
        }
    }

    /// Calls `change` with the row and the window when the row changes.
    fn on_switch(self: &Rc<Self>, row: &adw::SwitchRow, set: fn(&mut Settings, bool)) {
        let weak = Rc::downgrade(self);
        row.connect_active_notify(move |row| {
            let active = row.is_active();
            if let Some(this) = weak.upgrade() {
                this.change(move |settings| set(settings, active));
            }
        });
    }

    fn on_choice(self: &Rc<Self>, row: &adw::ComboRow, set: fn(&Self, u32) -> Option<Change>) {
        let weak = Rc::downgrade(self);
        row.connect_selected_notify(move |row| {
            let Some(this) = weak.upgrade() else { return };
            if this.filling.get() {
                return;
            }
            if let Some(change) = set(&this, row.selected()) {
                (this.actions.change)(change);
            }
        });
    }

    fn connect(self: &Rc<Self>) {
        self.on_switch(&self.close_ended_tabs, |s, on| s.close_ended_tabs = on);
        self.on_switch(&self.rdp_sign_out, |s, on| s.rdp_sign_out = on);
        self.on_switch(&self.whats_new, |s, on| s.whats_new = on);
        self.on_switch(&self.show_rail, |s, on| s.show_rail = on);
        self.on_switch(&self.show_quick_connect, |s, on| s.show_quick_connect = on);
        self.on_switch(&self.connection_notice, |s, on| s.connection_notice = on);
        self.on_switch(&self.server_load, |s, on| s.server_load = on);
        self.on_switch(&self.show_ssh_hosts, |s, on| s.show_ssh_hosts = on);
        self.on_switch(&self.edit_ssh_config, |s, on| s.edit_ssh_config = on);
        self.on_switch(&self.sftp_sidebar_auto, |s, on| s.sftp_sidebar_auto = on);
        let weak = Rc::downgrade(self);
        self.ssh_config_include.connect_active_notify(move |row| {
            if let Some(this) = weak.upgrade() {
                if !this.filling.get() {
                    (this.actions.include)(row.is_active());
                }
            }
        });
        self.on_choice(&self.window_buttons, |_, index| {
            let buttons = *BUTTONS.get(index as usize)?;
            Some(Box::new(move |s| s.window_buttons = buttons))
        });
        self.on_choice(&self.scheme, |_, index| {
            let scheme = *SCHEMES.get(index as usize)?;
            Some(Box::new(move |s| s.scheme = scheme))
        });
        self.on_choice(&self.accent, |_, index| {
            let accent = *Accent::ALL.get(index as usize)?;
            Some(Box::new(move |s| s.accent = accent))
        });
        self.on_choice(&self.text_size, |this, index| {
            let size = *this.text_sizes.borrow().get(index as usize)?;
            Some(Box::new(move |s| s.text_size = size))
        });
        self.on_choice(&self.toolbar, |_, index| {
            let toolbar = *TOOLBARS.get(index as usize)?;
            Some(Box::new(move |s| s.toolbar = toolbar))
        });
        self.on_choice(&self.colors, |this, index| {
            this.colors_preview.queue_draw();
            let colors = this.color_choices.borrow().get(index as usize)?.clone();
            Some(Box::new(move |s| s.terminal_colors = colors.clone()))
        });
        let weak = Rc::downgrade(self);
        self.font.connect_font_desc_notify(move |button| {
            let Some(this) = weak.upgrade() else { return };
            let font = button
                .font_desc()
                .map_or_else(|| TERMINAL_FONT.to_owned(), |font| font.to_string());
            if crate::settings::valid_font(&font) {
                this.change(move |s| s.terminal_font.clone_from(&font));
            }
        });
        for (button, preset) in &self.presets {
            let preset: &'static Preset = preset;
            let weak = Rc::downgrade(self);
            button.connect_toggled(move |button| {
                let Some(this) = weak.upgrade() else { return };
                if this.filling.get() {
                    return;
                }
                if button.is_active() {
                    this.change(move |s| preset.apply(s));
                } else if !this.presets.iter().any(|(b, _)| b.is_active()) {
                    // A pressed card stays pressed: it is not a switch.
                    this.filling.set(true);
                    button.set_active(true);
                    this.filling.set(false);
                }
            });
        }
    }

    /// Shows the settings as they are; nothing is changed by that.
    fn connect_keys(self: &Rc<Self>) {
        for key in &self.keys {
            let weak = Rc::downgrade(self);
            let name = key.name.clone();
            key.row.connect_activated(move |row| {
                if let Some(this) = weak.upgrade() {
                    this.ask_keys(&name, &row.title());
                }
            });
            let weak = Rc::downgrade(self);
            let name = key.name.clone();
            key.reset.connect_clicked(move |_| {
                if let Some(this) = weak.upgrade() {
                    let default = crate::toolbar::changeable(&Default::default())
                        .into_iter()
                        .find(|s| s.name == name)
                        .map(|s| s.default)
                        .unwrap_or_default();
                    // The default cannot be refused, but keys of another
                    // shortcut that are the same now show as a clash.
                    let _ = this.set_keys(&name, &default, true);
                }
            });
        }
    }

    /// Gives the shortcut `name` these keys ("" for none), unless they
    /// cannot be used, which is said; `anyway` takes them all the same.
    pub fn set_keys(&self, name: &str, keys: &str, anyway: bool) -> Result<(), String> {
        let own = self.shown.borrow().shortcuts.clone();
        if !anyway {
            if let Some(problem) = crate::toolbar::keys_problem(&own, name, keys) {
                return Err(problem);
            }
        }
        let default = crate::toolbar::changeable(&Default::default())
            .into_iter()
            .find(|s| s.name == name)
            .map(|s| s.default)
            .ok_or_else(|| gettext("internal error"))?;
        let at_default = if keys.is_empty() {
            default.is_empty()
        } else {
            crate::toolbar::same_keys(keys, &default)
        };
        let name = name.to_owned();
        let keys = keys.to_owned();
        self.change(move |settings| {
            if at_default {
                settings.shortcuts.remove(&name);
            } else {
                settings.shortcuts.insert(name.clone(), keys.clone());
            }
        });
        Ok(())
    }

    /// A small dialog that takes the next keys pressed for the shortcut.
    fn ask_keys(self: &Rc<Self>, name: &str, what: &str) {
        let ask = adw::AlertDialog::builder()
            .heading(gettext("New Keys for “{what}”").replace("{what}", what))
            .body(gettext("Press the keys. Escape keeps the ones it has."))
            .build();
        ask.add_response("cancel", &gettext("_Cancel"));
        ask.add_response("none", &gettext("_No Keys"));
        ask.set_close_response("cancel");
        let controller = gtk::EventControllerKey::new();
        controller.set_propagation_phase(gtk::PropagationPhase::Capture);
        let weak = Rc::downgrade(self);
        let name_now = name.to_owned();
        let shown = ask.clone();
        controller.connect_key_pressed(move |controller, key, code, state| {
            let mods = state & gtk::accelerator_get_default_mod_mask();
            if only_modifier(key) || (mods.is_empty() && key == gdk::Key::Escape) {
                return glib::Propagation::Proceed;
            }
            // The key without Shift, as the defaults name it ("t", "1").
            let plain = shown
                .display()
                .translate_key(
                    code,
                    state - gdk::ModifierType::SHIFT_MASK,
                    i32::try_from(controller.group()).unwrap_or(0),
                )
                .map(|(plain, ..)| plain)
                .unwrap_or(key)
                .to_lower();
            let keys = gtk::accelerator_name(plain, mods).to_string();
            let Some(this) = weak.upgrade() else {
                return glib::Propagation::Stop;
            };
            match this.set_keys(&name_now, &keys, false) {
                Ok(()) => {
                    shown.close();
                }
                Err(problem) => {
                    let text = format!("{}: {problem}", keys_label(&keys));
                    shown.set_body(&text);
                }
            }
            glib::Propagation::Stop
        });
        ask.add_controller(controller);
        let weak = Rc::downgrade(self);
        let name = name.to_owned();
        ask.connect_response(Some("none"), move |_, _| {
            if let Some(this) = weak.upgrade() {
                let _ = this.set_keys(&name, "", false);
            }
        });
        ask.present(Some(&self.dialog));
    }

    pub fn show(&self, settings: &Settings) {
        self.filling.set(true);
        let index = |found: Option<usize>| found.and_then(|i| u32::try_from(i).ok()).unwrap_or(0);
        self.window_buttons.set_selected(index(
            BUTTONS.iter().position(|b| *b == settings.window_buttons),
        ));
        self.close_ended_tabs.set_active(settings.close_ended_tabs);
        self.rdp_sign_out.set_active(settings.rdp_sign_out);
        self.whats_new.set_active(settings.whats_new);
        let chosen = presets::chosen(settings);
        for (button, preset) in &self.presets {
            button.set_active(chosen.is_some_and(|c| c.id == preset.id));
        }
        self.scheme
            .set_selected(index(SCHEMES.iter().position(|s| *s == settings.scheme)));
        self.accent.set_selected(index(
            Accent::ALL.iter().position(|a| *a == settings.accent),
        ));
        // The sizes of the list, and the one of the file if it is another.
        let mut sizes = TEXT_SIZES.to_vec();
        if !sizes.contains(&settings.text_size) {
            sizes.push(settings.text_size);
            sizes.sort_unstable();
        }
        if *self.text_sizes.borrow() != sizes {
            let names: Vec<String> = sizes
                .iter()
                .map(|size| gettext("{percent}%").replace("{percent}", &size.to_string()))
                .collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            self.text_size
                .set_model(Some(&gtk::StringList::new(&names)));
            self.text_sizes.replace(sizes.clone());
        }
        self.text_size
            .set_selected(index(sizes.iter().position(|s| *s == settings.text_size)));
        self.toolbar
            .set_selected(index(TOOLBARS.iter().position(|t| *t == settings.toolbar)));
        self.show_rail.set_active(settings.show_rail);
        self.show_quick_connect
            .set_active(settings.show_quick_connect);
        // The schemes as they are now, with one of the settings whose file
        // is gone by its name, so that it is not lost.
        let mut choices = crate::theme::color_choices();
        if !choices.iter().any(|(c, _)| *c == settings.terminal_colors) {
            let colors = settings.terminal_colors.clone();
            let name = colors.name().to_owned();
            choices.push((colors, name));
        }
        let (choices, names): (Vec<TerminalColors>, Vec<String>) = choices.into_iter().unzip();
        if *self.color_choices.borrow() != choices {
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            self.colors.set_model(Some(&gtk::StringList::new(&names)));
            self.color_choices.replace(choices.clone());
        }
        self.colors.set_selected(index(
            choices.iter().position(|c| *c == settings.terminal_colors),
        ));
        self.colors_preview.queue_draw();
        let shown = self.font.font_desc().map(|f| f.to_string());
        if shown.as_deref() != Some(settings.terminal_font.as_str()) {
            self.font
                .set_font_desc(&pango::FontDescription::from_string(
                    &settings.terminal_font,
                ));
        }
        self.connection_notice
            .set_active(settings.connection_notice);
        self.server_load.set_active(settings.server_load);
        self.show_ssh_hosts.set_active(settings.show_ssh_hosts);
        self.edit_ssh_config.set_active(settings.edit_ssh_config);
        self.sftp_sidebar_auto
            .set_active(settings.sftp_sidebar_auto);
        self.ssh_config_include
            .set_active(settings.ssh_config_include);
        let shortcuts = crate::toolbar::changeable(&settings.shortcuts);
        for (key, shortcut) in self.keys.iter().zip(&shortcuts) {
            key.keys.set_label(&keys_label(&shortcut.keys));
            let changed = shortcut.keys != shortcut.default;
            key.reset.set_visible(changed);
            key.reset.set_tooltip_text(Some(
                &gettext("Back to {keys}").replace("{keys}", &keys_label(&shortcut.default)),
            ));
            let other = shortcuts.iter().find(|other| {
                other.name != shortcut.name
                    && !shortcut.keys.is_empty()
                    && crate::toolbar::same_keys(&other.keys, &shortcut.keys)
            });
            key.clash.set_visible(other.is_some());
            if let Some(other) = other {
                let text =
                    gettext("These keys are for “{what}” as well; only one of them gets them.")
                        .replace("{what}", &other.text);
                key.clash.set_tooltip_text(Some(&text));
            }
        }
        self.shown.replace(settings.clone());
        self.filling.set(false);
    }

    fn chosen_colors(&self) -> TerminalColors {
        let chosen = self
            .color_choices
            .borrow()
            .get(self.colors.selected() as usize)
            .cloned();
        chosen.unwrap_or_else(|| self.shown.borrow().terminal_colors.clone())
    }

    /// For the tests: the rows by what they are about.
    #[cfg(test)]
    pub fn rows(&self) -> TestRows<'_> {
        TestRows { this: self }
    }
}

#[cfg(test)]
pub struct TestRows<'a> {
    this: &'a Preferences,
}

#[cfg(test)]
impl TestRows<'_> {
    pub fn preset(&self, id: &str) -> gtk::ToggleButton {
        let found = self.this.presets.iter().find(|(_, p)| p.id == id);
        found.map(|(b, _)| b.clone()).expect("preset")
    }

    pub fn pressed_presets(&self) -> Vec<&'static str> {
        let pressed = self.this.presets.iter().filter(|(b, _)| b.is_active());
        pressed.map(|(_, p)| p.id).collect()
    }

    pub fn accent(&self) -> &adw::ComboRow {
        &self.this.accent
    }

    pub fn text_size(&self) -> &adw::ComboRow {
        &self.this.text_size
    }

    pub fn colors(&self) -> &adw::ComboRow {
        &self.this.colors
    }

    pub fn color_choices(&self) -> Vec<TerminalColors> {
        self.this.color_choices.borrow().clone()
    }

    pub fn font(&self) -> &gtk::FontDialogButton {
        &self.this.font
    }

    pub fn whats_new(&self) -> &adw::SwitchRow {
        &self.this.whats_new
    }

    pub fn close_ended_tabs(&self) -> &adw::SwitchRow {
        &self.this.close_ended_tabs
    }

    pub fn rdp_sign_out(&self) -> &adw::SwitchRow {
        &self.this.rdp_sign_out
    }

    fn key(&self, name: &str) -> &KeyRow {
        let found = self.this.keys.iter().find(|k| k.name == name);
        found.expect("shortcut")
    }

    /// The keys shown for the shortcut, whether it can be reset, and
    /// whether it shows a clash.
    pub fn keys(&self, name: &str) -> (String, bool, bool) {
        let key = self.key(name);
        (
            key.keys.label().to_string(),
            key.reset.is_visible(),
            key.clash.is_visible(),
        )
    }

    pub fn reset_keys(&self, name: &str) {
        self.key(name).reset.emit_clicked();
    }

    pub fn key_names(&self) -> Vec<String> {
        self.this.keys.iter().map(|k| k.name.clone()).collect()
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! The "New session" dialog: a row of tiles for the kind of session, the
//! basic settings of that kind, and tabs for the rest. Tabs that a kind does
//! not need are hidden. The same dialog changes a session that exists.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib, pango};

use crate::chain;
use crate::extras::{Extras, Icon};
use crate::form::{self, Form};
use crate::forwards;
use crate::i18n::gettext;
use crate::manage::{self, Target};
use crate::plain::{BAUD_RATES, DEFAULT_BAUD, Flow, Parity, Serial};
use crate::platform::paths;
use crate::rdp::proto::{ClipMode, Decode};
use crate::settings::{TERMINAL_FONT, TerminalColors};
use crate::sidebar::symbol_label;
use crate::ssh_config::printable;
use crate::ssh_config_edit::{self, Change, Found, Opt, Written};
use crate::stations::StationList;
use crate::store::{self, Field, Include, Kind, NewSession, Outcome, Saved, SshOptions};
use crate::suggest::Suggestions;
use crate::tabstrip::{Kind as TabKind, kind_icon};
use crate::terminal_settings;
use crate::tunnel_dialog::TunnelList;
use crate::tunnels::{self, Tunnel};
use crate::widgets;

/// In the order of the list.
const CLIP_MODES: [ClipMode; 3] = [ClipMode::Both, ClipMode::FromServer, ClipMode::Off];

/// The tiles, in their order. The FTP tile means FTPS unless its switch for
/// encryption is off.
const TILES: [Kind; 7] = [
    Kind::Ssh,
    Kind::Sftp,
    Kind::Ftps,
    Kind::Rdp,
    Kind::Vnc,
    Kind::Telnet,
    Kind::Serial,
];
/// Symbols of the tiles, in the same order: Lotse's own.
const TILE_ICONS: [&str; 7] = [
    kind_icon(TabKind::Ssh),
    kind_icon(TabKind::Sftp),
    kind_icon(TabKind::Ftp),
    kind_icon(TabKind::Rdp),
    kind_icon(TabKind::Vnc),
    kind_icon(TabKind::Telnet),
    kind_icon(TabKind::Serial),
];
/// Symbols of the choice of a symbol: none, then those of `Icon::ALL`.
const SYMBOLS: [&str; 8] = crate::sidebar::SYMBOL_ICONS;
/// In the order of the lists.
const DATA_BITS: [u8; 4] = [8, 7, 6, 5];
const STOP_BITS: [u8; 2] = [1, 2];

/// Names of the tabs.
const ADVANCED: &str = "advanced";
const TERMINAL: &str = "terminal";
const NETWORK: &str = "network";
const BOOKMARK: &str = "bookmark";
/// Names of the lines of the basic settings.
const HOST_LINE: &str = "host";
const SERIAL_LINES: &str = "serial";

type OnSaved = Box<dyn FnOnce(Saved)>;

/// Text and tooltip of the tiles, in their order.
fn tile_texts() -> [(String, String); 7] {
    [
        ("SSH".into(), gettext("A terminal over SSH")),
        ("SFTP".into(), gettext("Files over SSH")),
        ("FTP".into(), gettext("Files over FTP, encrypted with FTPS")),
        ("RDP".into(), gettext("A Windows desktop")),
        (
            "VNC".into(),
            gettext("A remote desktop, usually not encrypted"),
        ),
        (
            "Telnet".into(),
            gettext("A terminal over telnet, not encrypted"),
        ),
        (gettext("Serial"), gettext("A serial line of this computer")),
    ]
}

fn symbol_names() -> Vec<String> {
    let mut names = vec![gettext("No symbol")];
    names.extend(Icon::ALL.iter().map(|icon| symbol_label(*icon)));
    names
}

/// A tile: a large symbol above its text.
fn tile(icon: &str, text: &str, tooltip: &str) -> gtk::ToggleButton {
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(48);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.append(&image);
    content.append(&gtk::Label::new(Some(text)));
    gtk::ToggleButton::builder()
        .child(&content)
        .tooltip_text(tooltip)
        .css_classes(["kind-tile"])
        .build()
}

/// A text field; what it is for stands in its label.
/// A serial device as the system names them.
const EXAMPLE_DEVICE: &str = if cfg!(windows) {
    "COM3"
} else {
    "/dev/ttyUSB0"
};

fn entry(placeholder: Option<String>) -> gtk::Entry {
    let entry = gtk::Entry::builder().activates_default(true).build();
    entry.set_placeholder_text(placeholder.as_deref());
    entry
}

fn choice(values: &[&str]) -> gtk::DropDown {
    gtk::DropDown::builder()
        .model(&gtk::StringList::new(values))
        .valign(gtk::Align::Center)
        .build()
}

/// The width of the dialog, if its fields allow it.
const WIDTH: i32 = 860;

/// The entry of a list "As in the settings", "On", "Off".
fn own_choice(own: Option<bool>) -> u32 {
    match own {
        None => 0,
        Some(true) => 1,
        Some(false) => 2,
    }
}

fn chosen_own(list: &gtk::DropDown) -> Option<bool> {
    match list.selected() {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

fn switch() -> gtk::Switch {
    gtk::Switch::builder()
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Center)
        .build()
}

/// A button that chooses a path for the field before it: a button of its
/// own, so that the keyboard and the screen reader reach it.
fn chooser(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .valign(gtk::Align::Center)
        .build()
}

/// A field with something after it, shown and hidden together: a button
/// joined to it, or a short note below it that stays in sight.
fn beside(field: &impl IsA<gtk::Widget>, after: &impl IsA<gtk::Widget>, joined: bool) -> gtk::Box {
    // A button is joined at the end, a note goes below.
    let line = if joined {
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        line.add_css_class("linked");
        line
    } else {
        gtk::Box::new(gtk::Orientation::Vertical, 2)
    };
    line.append(field);
    line.append(after);
    field
        .bind_property("visible", &line, "visible")
        .sync_create()
        .build();
    // The screen reader reads the note with the field.
    if !joined {
        let field: &gtk::Widget = field.upcast_ref();
        let note: &gtk::Widget = after.upcast_ref();
        field.update_relation(&[gtk::accessible::Relation::DescribedBy(&[note.upcast_ref()])]);
    }
    line
}

/// A field with its "i" after it, shown and hidden with the field.
fn with_info(field: &impl IsA<gtk::Widget>, name: &str, text: &str) -> gtk::Box {
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    line.append(field);
    let info = crate::help::info(name, text);
    info.set_valign(gtk::Align::Start);
    line.append(&info);
    field
        .bind_property("visible", &line, "visible")
        .sync_create()
        .build();
    line
}

/// A field with its "i" after it and its note below, which the screen
/// reader reads with the field.
fn noted(field: &impl IsA<gtk::Widget>, name: &str, info: &str, text: &str) -> gtk::Box {
    let note = note(text);
    let line = beside(&with_info(field, name, info), &note, false);
    field
        .as_ref()
        .update_relation(&[gtk::accessible::Relation::DescribedBy(&[note.upcast_ref()])]);
    line
}

/// A forwarding could not become a tunnel of Lotse: why, and where it is.
fn say_not_kept(parent: Option<gtk::Window>, tunnel: &Tunnel, reason: &str, removed: bool) {
    let text = match removed {
        false => gettext(
            "“{tunnel}” stays in the ssh configuration: tunnels.toml cannot be used: {reason}",
        ),
        true => gettext(
            "“{tunnel}” could not be kept as a tunnel of Lotse: {reason} It is no longer in the ssh configuration of the session; create it again with “New Tunnel…”.",
        ),
    };
    let printable = |text: &str| lotse_core::askpass::clean(text).replace('\n', " ");
    let alert = adw::AlertDialog::builder()
        .heading(gettext("Not Turned into a Tunnel"))
        .body(
            text.replace("{tunnel}", &forwards::describe(tunnel))
                .replace("{reason}", &printable(reason)),
        )
        .body_use_markup(false)
        .build();
    alert.add_response("close", &gettext("_Close"));
    alert.present(parent.as_ref());
}

/// A note below a field.
fn note(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .wrap(true)
        // Wrapped, not wider than this: it sets no width of its own.
        .max_width_chars(30)
        .xalign(0.0)
        .hexpand(true)
        .css_classes(["dim-label", "form-note"])
        .build()
}

/// A block with a frame, as the basic settings and the tabs have it.
fn block(child: &impl IsA<gtk::Widget>) -> gtk::Box {
    let block = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .css_classes(["dialog-block"])
        .build();
    block.append(child);
    block
}

pub struct NewSessionDialog {
    dialog: adw::Dialog,
    tiles: Vec<gtk::ToggleButton>,
    /// "Basic SSH settings" and so on.
    basic_heading: gtk::Label,
    /// FTP with or without encryption.
    secure: gtk::Switch,
    /// What the user should know about the kind.
    kind_hint: gtk::Label,
    /// The line of host and port, or the lines of a serial line.
    basic_lines: gtk::Stack,
    pages: adw::ViewStack,
    /// The tabs, and what they hold, by their names.
    tabs: RefCell<Vec<(&'static str, adw::ViewStackPage)>>,
    /// The forms of the tabs, which arrange their fields.
    forms: RefCell<Vec<Rc<Form>>>,
    /// The label of each field, for the tests.
    #[cfg_attr(not(test), allow(dead_code))]
    labels: RefCell<Vec<(gtk::Widget, gtk::Widget)>>,
    name: gtk::Entry,
    host: gtk::Entry,
    port: gtk::Entry,
    /// The user is written only where this is ticked.
    specify_user: gtk::CheckButton,
    user: gtk::Entry,
    domain: gtk::Entry,
    folder: gtk::Entry,
    /// The folders that exist, offered below `folder` (GitHub issue 52).
    folders: Suggestions,
    icon: gtk::DropDown,
    key_file: gtk::Entry,
    key_choose: gtk::Button,
    /// SSH: the jump hosts in their order (ProxyJump).
    jumps: Rc<StationList>,
    /// RDP and VNC: the stations of the SSH gateway in their order.
    gateway: Rc<StationList>,
    keepalive: gtk::Entry,
    command: gtk::Entry,
    x11: gtk::Switch,
    agent: gtk::Switch,
    follow_folder: gtk::Switch,
    /// As the settings say, on, off.
    server_load: gtk::DropDown,
    compression: gtk::Switch,
    /// A ProxyCommand that the user wrote by hand: shown, never changed.
    proxy: gtk::Label,
    proxy_command: RefCell<String>,
    /// What a recording holds.
    recording_note: gtk::Label,
    /// The tunnels of the session that Lotse keeps (tunnels.toml).
    tunnels: Rc<TunnelList>,
    /// Forwardings in the ssh file of the session, each with its button
    /// that turns it into a tunnel of Lotse.
    forwarding: gtk::Box,
    forward_list: gtk::ListBox,
    forwards: RefCell<Vec<(Tunnel, adw::ActionRow, gtk::Button)>>,
    /// Forwardings that become tunnels of Lotse once the session is saved.
    converted: RefCell<Vec<Tunnel>>,
    /// The look of the terminal; an empty font is the one of the settings.
    font_box: gtk::Box,
    font: gtk::FontDialogButton,
    font_reset: gtk::Button,
    /// "As in the settings" while no font of its own is chosen.
    font_state: gtk::Label,
    own_font: RefCell<String>,
    /// While a font is put into the button, which is no choice of the user.
    showing_font: Cell<bool>,
    /// While a session is put into the fields: no focus moves.
    filling: Cell<bool>,
    colors: gtk::DropDown,
    /// The schemes of `colors` after "As in the settings", in its order.
    color_choices: RefCell<Vec<TerminalColors>>,
    record_to: gtk::Entry,
    record_choose: gtk::Button,
    comment: gtk::Entry,
    /// The session that is changed, if it is not a new one.
    editing: Option<Target>,
    /// That session as it was opened: its kind can change (GitHub issue 56).
    original: RefCell<Option<NewSession>>,
    /// The kind that is shown, and the port typed for the other one.
    shown_kind: Cell<Kind>,
    other_port: RefCell<String>,
    /// A host of ~/.ssh/config, as it was read (decision 291).
    config_host: RefCell<Option<Found>>,
    /// Not shown, kept for an export to MobaXterm (decision 293).
    mobaxterm_icon: Cell<Option<u16>>,
    /// Where that host is written, and what of it can only be read.
    config_note: gtk::Label,
    clipboard: gtk::DropDown,
    decode: gtk::DropDown,
    /// RDP: "Disconnect" signs out on the server first (GitHub issue 45).
    sign_out: gtk::DropDown,
    /// A serial line.
    device: gtk::Entry,
    baud: gtk::DropDown,
    data_bits: gtk::DropDown,
    parity: gtk::DropDown,
    stop_bits: gtk::DropDown,
    flow: gtk::DropDown,
    favorite: gtk::Switch,
    /// SSH: offered first as a jump host of other sessions.
    jump_host: gtk::Switch,
    /// Only to look at it; it belongs to the window that shows it.
    confirm: glib::WeakRef<adw::AlertDialog>,
    error: gtk::Label,
    save: gtk::Button,
    cancel: gtk::Button,
    saving: Cell<bool>,
    on_saved: RefCell<Option<OnSaved>>,
}

impl NewSessionDialog {
    pub fn new(on_saved: impl FnOnce(Saved) + 'static) -> Rc<Self> {
        Self::build(None, on_saved)
    }

    /// The SSH sessions that may be a station of the jump hosts or of the
    /// gateway, by their aliases.
    pub fn set_sessions(&self, aliases: Vec<String>) {
        self.jumps.set_sessions(aliases.clone());
        self.gateway.set_sessions(aliases);
    }

    /// The dialog for a session that exists, with what it says now.
    pub fn edit(
        target: Target,
        session: &NewSession,
        on_saved: impl FnOnce(Saved) + 'static,
    ) -> Rc<Self> {
        let this = Self::build(Some(target), on_saved);
        this.show(session);
        this.original.replace(Some(session.clone()));
        this.allow_kinds(true);
        this.secure.set_sensitive(false);
        // On the name where its tab is in front: a field of a tab that is
        // not shown would keep the keys, Escape among them (GitHub issue 39).
        if this.pages.visible_child_name().as_deref() == Some(BOOKMARK) {
            this.dialog.set_focus(Some(&this.name));
        }
        this
    }

    /// A new session with these values, as "Bookmark This Session…" of a
    /// tab gives them (GitHub issue 46).
    pub fn prefill(self: &Rc<Self>, session: &NewSession) {
        self.show(session);
    }

    /// F2 in the tree: the tab of the name in front and the keyboard on the
    /// name, all of it selected (GitHub issues 36 and 39).
    pub fn start_on_name(&self) {
        self.pages.set_visible_child_name(BOOKMARK);
        self.dialog.set_focus(Some(&self.name));
    }

    /// The dialog for a host of ~/.ssh/config: what can be shown can be
    /// changed, unless the block or the option can only be read; the name
    /// stays (decision 291).
    pub fn edit_config_host(found: Found, on_saved: impl FnOnce(Saved) + 'static) -> Rc<Self> {
        let target = Target::Ssh(found.alias.clone());
        let session = found.session.clone();
        let this = Self::edit(target, &session, on_saved);
        this.dialog
            .set_title(&gettext("Edit Host of the SSH Configuration"));
        this.config_host.replace(Some(found));
        this.allow_kinds(true);
        this.show_config_note(None);
        this.apply_read_only();
        // The name of such a host stays; the dialog starts as it would.
        this.dialog.set_focus(None::<&gtk::Widget>);
        this.check();
        this
    }

    /// Says where the host is written and what of it can only be read.
    fn show_config_note(&self, first: Option<&str>) {
        let found = self.config_host.borrow();
        let Some(found) = found.as_ref() else {
            return;
        };
        let mut lines: Vec<String> = first.map(str::to_owned).into_iter().collect();
        lines.push(
            gettext(
                "From {file}. Only what you change is written there. Symbol, comment, look and folder are kept by Lotse in sessions.toml. The name cannot be changed here.",
            )
            .replace("{file}", &shown_path(&found.path)),
        );
        match found.lock_reason() {
            Some(reason) => lines.push(
                gettext("Its options can only be read: {reason}").replace("{reason}", &reason),
            ),
            None => {
                for (opt, reason) in &found.read_only {
                    lines.push(
                        gettext("{option} can only be read: {reason}")
                            .replace("{option}", opt.label())
                            .replace("{reason}", reason),
                    );
                }
            }
        }
        self.config_note.set_label(&printable(&lines.join("\n")));
        self.config_note.set_visible(true);
    }

    /// Fields of a host of ~/.ssh/config that can only be read. Runs after
    /// everything that makes fields editable again.
    fn apply_read_only(&self) {
        let found = self.config_host.borrow();
        let Some(found) = found.as_ref() else {
            return;
        };
        self.name.set_editable(false);
        let fixed = |opt| found.is_read_only(opt);
        for (entry, opt) in [
            (&self.host, Opt::Host),
            (&self.port, Opt::Port),
            (&self.user, Opt::User),
            (&self.key_file, Opt::KeyFile),
            (&self.keepalive, Opt::Keepalive),
            (&self.command, Opt::Command),
        ] {
            if fixed(opt) {
                entry.set_editable(false);
            }
        }
        if fixed(Opt::User) {
            self.specify_user.set_sensitive(false);
        }
        if fixed(Opt::KeyFile) {
            self.key_choose.set_sensitive(false);
        }
        if fixed(Opt::Jump) {
            self.jumps.root.set_sensitive(false);
        }
        for (switch, opt) in [
            (&self.x11, Opt::X11),
            (&self.agent, Opt::Agent),
            (&self.compression, Opt::Compression),
        ] {
            if fixed(opt) {
                switch.set_sensitive(false);
            }
        }
        if fixed(Opt::Forwards) {
            self.forwarding.set_sensitive(false);
        }
        // Kept for the sessions of Lotse only.
        self.follow_folder.set_sensitive(false);
        self.server_load.set_sensitive(false);
    }

    fn build(editing: Option<Target>, on_saved: impl FnOnce(Saved) + 'static) -> Rc<Self> {
        // Tunnels are kept by the name of a session that is saved already.
        let alias = match &editing {
            Some(Target::Ssh(alias)) => Some(alias.clone()),
            _ => None,
        };
        let optional = || Some(gettext("Optional"));
        let save = widgets::button(crate::icons::CHECK, &gettext("_OK"));
        save.add_css_class("suggested-action");
        let cancel = widgets::button(crate::icons::CLOSE, &gettext("_Cancel"));
        let header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .build();
        let tiles: Vec<gtk::ToggleButton> = tile_texts()
            .iter()
            .zip(TILE_ICONS)
            .map(|((text, tooltip), icon)| tile(icon, text, tooltip))
            .collect();
        for tile in &tiles[1..] {
            tile.set_group(Some(&tiles[0]));
        }
        tiles[0].set_active(true);
        let (color_choices, names): (Vec<TerminalColors>, Vec<String>) =
            crate::theme::color_choices().into_iter().unzip();
        let colors: Vec<String> = std::iter::once(gettext("As in the settings"))
            .chain(names)
            .collect();
        let colors: Vec<&str> = colors.iter().map(String::as_str).collect();
        let symbols = symbol_names();
        let symbols: Vec<&str> = symbols.iter().map(String::as_str).collect();
        let icon = choice(&symbols);
        icon.set_factory(Some(&widgets::with_icons(&SYMBOLS)));
        let font = gtk::FontDialogButton::builder()
            .dialog(&terminal_settings::font_dialog())
            .font_desc(&pango::FontDescription::from_string(TERMINAL_FONT))
            .valign(gtk::Align::Center)
            .build();
        // A symbol only: the line of the font is the widest field of the
        // forms, and all fields share its width.
        let font_reset = gtk::Button::builder()
            .icon_name(crate::icons::UNDO)
            .tooltip_text(gettext("Default"))
            .build();
        font_reset.update_property(&[gtk::accessible::Property::Label(&gettext("Default"))]);
        font_reset.set_valign(gtk::Align::Center);
        let key_file = entry(optional());
        key_file.set_hexpand(true);
        let record_to = entry(Some(gettext("Optional, e.g. ~/recordings")));
        record_to.set_hexpand(true);
        let user = entry(None);
        user.set_sensitive(false);
        let port = entry(None);
        port.set_hexpand(false);
        port.set_width_chars(6);
        port.set_max_width_chars(6);

        let folder = entry(Some(gettext("Optional, e.g. Office/Floor 1")));
        let folders = Suggestions::folders(&folder, Vec::new());
        let this = Rc::new(Self {
            dialog: adw::Dialog::builder()
                .title(if editing.is_some() {
                    gettext("Edit Session")
                } else {
                    gettext("New Session")
                })
                // The height of what is shown, also when that changes;
                // the width is held by a clamp around the content.
                .follows_content_size(true)
                .build(),
            tiles,
            basic_heading: gtk::Label::builder()
                .xalign(0.0)
                .css_classes(["dialog-block-heading"])
                .build(),
            secure: {
                let secure = switch();
                secure.set_active(true);
                secure
            },
            kind_hint: gtk::Label::builder()
                .wrap(true)
                .xalign(0.0)
                .hexpand(true)
                .visible(false)
                .max_width_chars(50)
                .css_classes(["dim-label", "kind-hint"])
                .build(),
            basic_lines: gtk::Stack::builder()
                .vhomogeneous(true)
                .hhomogeneous(false)
                .build(),
            // As high as the tab in front, not as the highest one.
            pages: adw::ViewStack::builder().vhomogeneous(false).build(),
            tabs: RefCell::default(),
            forms: RefCell::default(),
            labels: RefCell::default(),
            name: entry(None),
            host: entry(None),
            port,
            specify_user: gtk::CheckButton::builder()
                .label(gettext("Specify _user"))
                .use_underline(true)
                .build(),
            user,
            domain: entry(optional()),
            folder,
            folders,
            icon,
            key_file,
            key_choose: chooser(crate::icons::FOLDER_OPEN, &gettext("Choose a file")),
            jumps: StationList::new(),
            gateway: StationList::new(),
            keepalive: entry(Some(gettext("Optional, in seconds"))),
            command: entry(optional()),
            x11: switch(),
            agent: switch(),
            compression: switch(),
            proxy: gtk::Label::builder()
                .selectable(true)
                .wrap(true)
                .wrap_mode(pango::WrapMode::WordChar)
                .xalign(0.0)
                .use_markup(false)
                .visible(false)
                .build(),
            proxy_command: RefCell::default(),
            recording_note: gtk::Label::builder()
                .label(gettext(
                    "A recording holds what is typed and shown in the terminal as plain text.",
                ))
                .wrap(true)
                .xalign(0.0)
                .css_classes(["dim-label"])
                .build(),
            follow_folder: switch(),
            server_load: choice(&[
                &gettext("As in the settings"),
                &gettext("On"),
                &gettext("Off"),
            ]),
            tunnels: TunnelList::new(
                alias.iter().cloned().collect(),
                Some(alias.as_deref().unwrap_or_default()),
            ),
            forwarding: gtk::Box::new(gtk::Orientation::Vertical, 6),
            forward_list: gtk::ListBox::builder()
                .selection_mode(gtk::SelectionMode::None)
                .css_classes(["boxed-list"])
                .build(),
            forwards: RefCell::default(),
            converted: RefCell::default(),
            font_box: gtk::Box::new(gtk::Orientation::Vertical, 2),
            font,
            font_reset,
            font_state: gtk::Label::builder()
                .css_classes(["dim-label", "form-note"])
                .xalign(0.0)
                .build(),
            own_font: RefCell::default(),
            showing_font: Cell::new(false),
            filling: Cell::new(false),
            colors: choice(&colors),
            color_choices: RefCell::new(color_choices),
            record_to,
            record_choose: chooser(crate::icons::FOLDER_OPEN, &gettext("Choose a folder")),
            comment: entry(optional()),
            editing,
            original: RefCell::default(),
            shown_kind: Cell::default(),
            other_port: RefCell::default(),
            config_host: RefCell::default(),
            mobaxterm_icon: Cell::default(),
            config_note: gtk::Label::builder()
                .wrap(true)
                // Paths are long words.
                .wrap_mode(pango::WrapMode::WordChar)
                .xalign(0.0)
                .visible(false)
                .selectable(true)
                .css_classes(["dim-label", "config-note"])
                .build(),
            clipboard: choice(&[
                &gettext("Both directions"),
                &gettext("Only from the server"),
                &gettext("Off"),
            ]),
            decode: choice(&[
                &gettext("Automatic"),
                &gettext("Graphics hardware (GPU)"),
                &gettext("Processor (CPU)"),
            ]),
            sign_out: choice(&[
                &gettext("As in the settings"),
                &gettext("On"),
                &gettext("Off"),
            ]),
            device: entry(Some(EXAMPLE_DEVICE.to_owned())),
            baud: choice(
                &BAUD_RATES
                    .map(|b| b.to_string())
                    .each_ref()
                    .map(String::as_str),
            ),
            data_bits: choice(&["8", "7", "6", "5"]),
            parity: choice(&[&gettext("None"), &gettext("Even"), &gettext("Odd")]),
            stop_bits: choice(&["1", "2"]),
            flow: choice(&[
                &gettext("None"),
                &gettext("Hardware (RTS/CTS)"),
                &gettext("Software (XON/XOFF)"),
            ]),
            confirm: glib::WeakRef::new(),
            favorite: switch(),
            jump_host: switch(),
            error: gtk::Label::builder()
                .wrap(true)
                .xalign(0.0)
                .visible(false)
                .css_classes(["error"])
                .build(),
            save,
            cancel,
            saving: Cell::new(false),
            on_saved: RefCell::new(Some(Box::new(on_saved))),
        });
        let this = Self::lay_out(this, &header);
        this.connect();
        this.check();
        this
    }

    /// Puts the parts together: tiles, basic settings, tabs, buttons.
    fn lay_out(this: Rc<Self>, header: &adw::HeaderBar) -> Rc<Self> {
        header.pack_end(&crate::help::button(crate::help::SESSION));
        let tiles = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(6)
            .homogeneous(true)
            .css_classes(["kind-tiles"])
            .build();
        for tile in &this.tiles {
            tiles.append(tile);
        }
        let remember = |field: &gtk::Widget, label: &gtk::Widget| {
            this.labels
                .borrow_mut()
                .push((field.clone(), label.clone()));
        };

        // The basic settings: one line, two for a serial line. A field that
        // the kind does not have goes with its label.
        let pair = |label: &gtk::Widget, field: &gtk::Widget| {
            let pair = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            pair.append(label);
            pair.append(field);
            pair.set_hexpand(field.hexpands());
            field
                .bind_property("visible", &pair, "visible")
                .sync_create()
                .build();
            remember(field, label);
            pair
        };
        let labelled =
            |text: String, field: &gtk::Widget| pair(form::label(&text, field).upcast_ref(), field);
        this.host.set_hexpand(true);
        this.user.set_hexpand(true);
        this.domain.set_hexpand(true);
        this.device.set_hexpand(true);
        let first = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        // At the top of the room of the serial lines, the fields not
        // stretched to it.
        first.set_valign(gtk::Align::Start);
        first.append(&labelled(gettext("_Host"), this.host.upcast_ref()));
        first.append(&pair(
            this.specify_user.upcast_ref(),
            this.user.upcast_ref(),
        ));
        first.append(&labelled(gettext("_Domain"), this.domain.upcast_ref()));
        first.append(&labelled(gettext("_Port"), this.port.upcast_ref()));
        first.append(&labelled(
            gettext("Encrypted (FTPS)"),
            this.secure.upcast_ref(),
        ));
        // The serial line: device and line settings in two lines of three,
        // in columns.
        let serial = gtk::Grid::builder()
            .column_spacing(12)
            .row_spacing(8)
            .build();
        let fields = [
            (gettext("De_vice"), this.device.upcast_ref::<gtk::Widget>()),
            (gettext("Speed (baud)"), this.baud.upcast_ref()),
            (gettext("Data bits"), this.data_bits.upcast_ref()),
            (gettext("Parity"), this.parity.upcast_ref()),
            (gettext("Stop bits"), this.stop_bits.upcast_ref()),
            (gettext("Flow control"), this.flow.upcast_ref()),
        ];
        for (index, (text, field)) in (0i32..).zip(fields) {
            let label = form::label(&text, field);
            // Parity shares its column with the device: as wide as its
            // values, not as the device.
            if index == 3 {
                field.set_halign(gtk::Align::Start);
            }
            let (column, row) = (index % 3 * 2, index / 3);
            serial.attach(&label, column, row, 1, 1);
            serial.attach(field, column + 1, row, 1, 1);
            remember(field, label.upcast_ref());
        }
        // One of the two, always at the height of the serial line, so that
        // nothing below moves when the kind changes.
        // The stack measures only what a kind shows: the room of the two
        // serial lines is kept by hand, from the height of a field once
        // the style of the window applies (any field: they are all alike).
        let field = this.name.downgrade();
        this.basic_lines.connect_map(move |stack| {
            if let Some(field) = field.upgrade() {
                let (_, height, _, _) = field.measure(gtk::Orientation::Vertical, -1);
                stack.set_size_request(-1, height * 2 + 8);
            }
        });
        this.basic_lines.add_named(&first, Some(HOST_LINE));
        this.basic_lines.add_named(&serial, Some(SERIAL_LINES));
        // The heading, and beside it what the user should know about the
        // kind: no line of its own that would push the rest down.
        let heading = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        heading.append(&this.basic_heading);
        heading.append(&this.kind_hint);
        let basic = block(&heading);
        basic.append(&this.basic_lines);
        this.show_serial(&Serial::default());

        // The tabs: two columns, each label before its field.
        let add = |form: &Rc<Form>, text: String, field: &gtk::Widget| {
            let label = form.add(&text, field);
            remember(field, label.upcast_ref());
            label
        };
        // A field with a button or a note after it: the label names the
        // field itself, also for the screen reader.
        let add_beside = |form: &Rc<Form>, text: String, field: &gtk::Widget, line: gtk::Box| {
            let notes = line.orientation() == gtk::Orientation::Vertical;
            let label = add(form, text, line.upcast_ref());
            label.set_mnemonic_widget(Some(field));
            // Level with the field, not with the field and its note.
            if notes {
                label.set_valign(gtk::Align::Start);
                let class = if field.is::<gtk::Switch>() {
                    "over-switch"
                } else {
                    "wide"
                };
                label.add_css_class(class);
            }
            remember(field, label.upcast_ref());
        };
        // All forms share the width of their labels, so that the fields of
        // every tab begin at the same place.
        let labels = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        let fields = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        let advanced = Form::new(&labels, &fields);
        add_beside(
            &advanced,
            gettext("Key file"),
            this.key_file.upcast_ref(),
            beside(&this.key_file, &this.key_choose, true),
        );
        add(&advanced, gettext("Keepalive"), this.keepalive.upcast_ref());
        add(
            &advanced,
            gettext("Command at login"),
            this.command.upcast_ref(),
        );
        add_beside(
            &advanced,
            gettext("Forward X11"),
            this.x11.upcast_ref(),
            with_info(
                &this.x11,
                &gettext("Forward X11"),
                &gettext(
                    "Programs that run on the server show their windows on this computer (ssh -X). That needs XWayland or an X server here.",
                ),
            ),
        );
        // What a switch means stays in sight, the warning about the agent
        // above all.
        add_beside(
            &advanced,
            gettext("Forward the agent"),
            this.agent.upcast_ref(),
            noted(
                &this.agent,
                &gettext("Forward the agent"),
                &gettext(
                    "The server may use the keys of your SSH agent to log in further (ssh -A); the keys do not leave this computer. Whoever controls the server can use them while you are connected.",
                ),
                &gettext("Only for servers that you trust"),
            ),
        );
        add_beside(
            &advanced,
            gettext("Compression"),
            this.compression.upcast_ref(),
            beside(
                &this.compression,
                &note(&gettext("For slow connections")),
                false,
            ),
        );
        add_beside(
            &advanced,
            gettext("Follow terminal folder"),
            this.follow_folder.upcast_ref(),
            noted(
                &this.follow_folder,
                &gettext("Follow terminal folder"),
                &gettext(
                    "The file browser goes along to the folder that the shell of the terminal is in. The shell on the server has to report it (OSC 7); the file browser says how to turn that on.",
                ),
                &gettext("Needs the shell integration of the server"),
            ),
        );
        add_beside(
            &advanced,
            gettext("Server load"),
            this.server_load.upcast_ref(),
            noted(
                &this.server_load,
                &gettext("Server load"),
                &gettext(
                    "Lotse logs in to a server once and uses that connection for all tabs, the file browser, tunnels and the server load (ssh ControlMaster). It ends when nothing uses it any more.",
                ),
                &gettext("Reads /proc and df over the shared connection"),
            ),
        );
        add(&advanced, gettext("Clipboard"), this.clipboard.upcast_ref());
        add(&advanced, gettext("Decoding"), this.decode.upcast_ref());
        add_beside(
            &advanced,
            gettext("Sign out when disconnecting"),
            this.sign_out.upcast_ref(),
            noted(
                &this.sign_out,
                &gettext("Sign out when disconnecting"),
                &gettext(
                    "RDP has no way for the client to sign out. Lotse opens Run in the session with Windows+R, types logoff and presses Enter, then waits for the server to end the session. In a locked session the text would go into the password field: unlock it first.",
                ),
                &gettext("\"Disconnect\" signs out on the server first"),
            ),
        );

        // The font and its reset in one line, below it whether it is the
        // one of the settings: a note as under the other fields.
        let font_line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        this.font.set_hexpand(true);
        font_line.append(&this.font);
        font_line.append(&this.font_reset);
        this.font_box.append(&font_line);
        this.font_box.append(&this.font_state);
        let terminal = Form::new(&labels, &fields);
        let font = add(&terminal, gettext("Font"), this.font_box.upcast_ref());
        font.set_valign(gtk::Align::Start);
        font.add_css_class("wide");
        add(&terminal, gettext("Colors"), this.colors.upcast_ref());
        add_beside(
            &terminal,
            gettext("Record into folder"),
            this.record_to.upcast_ref(),
            with_info(
                &beside(&this.record_to, &this.record_choose, true),
                &gettext("Record into folder"),
                &gettext(
                    "What the terminals of this session show is written into a new plain text file in this folder, from the start of each tab. Keep the folder where only you can read it.",
                ),
            ),
        );
        terminal.add_wide(None, &this.recording_note);

        let forward_note = gtk::Label::builder()
            .label(gettext("These forwardings stand in the ssh configuration of the session: ssh starts them with every connection, also in every tab. As tunnels of Lotse they can be started and stopped one by one."))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["field-note"])
            .build();
        this.forwarding.append(&forward_note);
        this.forwarding.append(&this.forward_list);
        this.forwarding.set_visible(false);
        let saved = matches!(&this.editing, Some(Target::Ssh(_)));
        this.tunnels.set_addable(saved);
        if !saved {
            let later = gtk::Label::builder()
                .label(gettext("Tunnels can be added once the session is saved."))
                .xalign(0.0)
                .wrap(true)
                .css_classes(["field-note"])
                .build();
            this.tunnels.widget().append(&later);
        }
        let network = Form::new(&labels, &fields);
        network.add_wide(
            Some(&gettext("SSH gateway, in order")),
            &with_info(
                &this.gateway.root,
                &gettext("SSH gateway, in order"),
                &gettext("For RDP and VNC: the desktop is reached through these SSH stations, one after the other; Lotse leads a port of this computer through them to it."),
            ),
        );
        network.add_wide(
            Some(&gettext("Jump hosts, in order")),
            &with_info(
                &this.jumps.root,
                &gettext("Jump hosts, in order"),
                &gettext("ssh reaches the server through these hosts, one after the other (ProxyJump, ssh -J). You log in to each of them; the last one connects to the server."),
            ),
        );
        network.add_wide(Some(&gettext("ProxyCommand, set by hand")), &this.proxy);
        network.add_wide(Some(&gettext("Tunnels")), this.tunnels.widget());
        network.add_wide(Some(&gettext("ssh forwardings")), &this.forwarding);
        let proxy_label = this.proxy.prev_sibling();
        let forwarding_label = this.forwarding.prev_sibling();
        let tunnels_label = this.tunnels.widget().prev_sibling();
        if let (Some(proxy), Some(forwarding), Some(tunnels)) =
            (proxy_label, forwarding_label, tunnels_label)
        {
            // The command is plain text, without the inner space of a field.
            proxy.remove_css_class("wide");
            remember(this.proxy.upcast_ref(), &proxy);
            remember(this.forwarding.upcast_ref(), &forwarding);
            remember(this.tunnels.widget().upcast_ref(), &tunnels);
        }

        let bookmark = Form::new(&labels, &fields);
        add(&bookmark, gettext("Name"), this.name.upcast_ref());
        add(&bookmark, gettext("Folder"), this.folder.upcast_ref());
        add(&bookmark, gettext("Comment"), this.comment.upcast_ref());
        add(&bookmark, gettext("Symbol"), this.icon.upcast_ref());
        add(&bookmark, gettext("Favorite"), this.favorite.upcast_ref());
        add(
            &bookmark,
            gettext("Offered as jump host"),
            this.jump_host.upcast_ref(),
        );
        this.jump_host.set_tooltip_text(Some(&gettext(
            "Shown first where jump hosts and SSH gateways are chosen",
        )));

        let mut tabs = Vec::new();
        for (name, title, icon, content) in [
            (
                ADVANCED,
                gettext("Advanced"),
                crate::icons::SLIDERS,
                &advanced,
            ),
            (
                TERMINAL,
                gettext("Terminal"),
                crate::icons::TERMINAL,
                &terminal,
            ),
            (
                NETWORK,
                gettext("Network"),
                crate::icons::WORKGROUP,
                &network,
            ),
            (
                BOOKMARK,
                gettext("Bookmark"),
                crate::icons::BOOKMARK,
                &bookmark,
            ),
        ] {
            let page =
                this.pages
                    .add_titled_with_icon(&block(content.widget()), Some(name), &title, icon);
            tabs.push((name, page));
        }
        this.forms
            .replace(vec![advanced, terminal, network, bookmark]);
        // The name is needed first, and it is under the bookmark.
        this.pages.set_visible_child_name(BOOKMARK);
        let switcher = adw::ViewSwitcher::builder()
            .stack(&this.pages)
            .policy(adw::ViewSwitcherPolicy::Wide)
            .build();

        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .css_classes(["session-dialog"])
            .build();
        content.append(&crate::help::intro(&gettext(
            "A session keeps how to reach a computer and how to show it. A new SSH session becomes a host of ssh in ~/.ssh/lotse_config.d/, so that ssh in any terminal knows it too.",
        )));
        content.append(&tiles);
        content.append(&this.config_note);
        content.append(&basic);
        content.append(&switcher);
        content.append(&this.pages);
        content.append(&this.error);
        let buttons = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(12)
            .halign(gtk::Align::Center)
            .css_classes(["dialog-buttons"])
            .build();
        buttons.append(&this.save);
        buttons.append(&this.cancel);
        let view = adw::ToolbarView::new();
        view.add_top_bar(header);
        view.add_bottom_bar(&buttons);
        // For windows that are lower than the form.
        let scrolled = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(true)
            .child(&content)
            .build();
        view.set_content(Some(&scrolled));
        let width = adw::Clamp::builder()
            .maximum_size(WIDTH)
            .tightening_threshold(WIDTH)
            .child(&view)
            .build();
        this.dialog.set_child(Some(&width));
        // What would be saved, too: jump hosts, forwardings and the own
        // font are no fields.
        let weak = Rc::downgrade(&this);
        widgets::close_beside_unchanged(&this.dialog, move || {
            let input = weak.upgrade().map(|this| this.input());
            format!("{input:?}")
        });
        this.dialog.set_default_widget(Some(&this.save));
        this.dialog.set_focus(Some(&this.host));
        // The check box names the field of the user.
        this.user
            .update_relation(&[gtk::accessible::Relation::LabelledBy(&[this
                .specify_user
                .upcast_ref()])]);
        this.tabs.replace(tabs);
        this
    }

    fn connect(self: &Rc<Self>) {
        let this = self;
        let dialog = this.dialog.downgrade();
        this.cancel.connect_clicked(move |_| {
            if let Some(dialog) = dialog.upgrade() {
                dialog.close();
            }
        });
        let weak = Rc::downgrade(this);
        let check = move || {
            if let Some(this) = weak.upgrade() {
                this.check();
            }
        };
        for row in this
            .entries()
            .into_iter()
            .chain([&this.record_to, &this.comment])
        {
            let check = check.clone();
            row.connect_changed(move |_| check());
        }
        for list in [&this.jumps, &this.gateway] {
            let check = check.clone();
            list.connect_changed(check);
        }
        for row in this.serial_rows() {
            let check = check.clone();
            row.connect_selected_notify(move |_| check());
        }
        for tile in &this.tiles {
            let check = check.clone();
            let weak = Rc::downgrade(this);
            tile.connect_toggled(move |tile| {
                if tile.is_active() {
                    if let Some(this) = weak.upgrade() {
                        this.kind_changed();
                    }
                    check();
                }
            });
        }
        this.secure.connect_active_notify(move |_| check());
        let weak = Rc::downgrade(this);
        this.font.connect_font_desc_notify(move |button| {
            let Some(this) = weak.upgrade() else { return };
            if this.showing_font.get() {
                return;
            }
            let font = button.font_desc().map(|font| font.to_string());
            this.own_font.replace(font.unwrap_or_default());
            this.show_font_state();
        });
        let weak = Rc::downgrade(this);
        this.font_reset.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.set_font("");
            }
        });
        let weak = Rc::downgrade(this);
        this.record_choose.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.choose_record_folder();
            }
        });
        let weak = Rc::downgrade(this);
        this.key_choose.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.choose_key();
            }
        });
        let weak = Rc::downgrade(this);
        this.specify_user.connect_toggled(move |specify| {
            let Some(this) = weak.upgrade() else { return };
            this.user.set_sensitive(specify.is_active());
            // Ticked by hand, also with Alt+U: on to the field.
            if specify.is_active() && !this.filling.get() {
                this.user.grab_focus();
            }
            this.check();
        });
        // The button keeps the state alive until the dialog is closed.
        let keep = Rc::new(RefCell::new(Some(this.clone())));
        let state = keep.clone();
        this.save.connect_clicked(move |_| {
            let this = state.borrow().clone();
            if let Some(this) = this {
                this.submit();
            }
        });
        this.dialog.connect_closed(move |_| {
            keep.take();
        });
    }

    /// The font of the terminal, empty for the one of the settings.
    fn set_font(&self, font: &str) {
        self.own_font.replace(font.to_owned());
        self.showing_font.set(true);
        let shown = if font.is_empty() { TERMINAL_FONT } else { font };
        self.font
            .set_font_desc(&pango::FontDescription::from_string(shown));
        self.showing_font.set(false);
        self.show_font_state();
    }

    fn show_font_state(&self) {
        let own = !self.own_font.borrow().is_empty();
        let text = if own {
            String::new()
        } else {
            gettext("As in the settings")
        };
        self.font_state.set_label(&text);
        self.font_reset.set_sensitive(own && !self.saving.get());
    }

    /// The kind of the chosen tile.
    fn kind(&self) -> Kind {
        let index = self.tiles.iter().position(|tile| tile.is_active());
        match TILES[index.unwrap_or(0)] {
            Kind::Ftps if !self.secure.is_active() => Kind::Ftp,
            kind => kind,
        }
    }

    /// The tiles that can be chosen: all for a new session, SSH and RDP for
    /// one of Lotse of these kinds, else none.
    fn allow_kinds(&self, on: bool) {
        for (tile, kind) in self.tiles.iter().zip(TILES) {
            let possible = match &self.editing {
                None => true,
                Some(target) => {
                    self.config_host.borrow().is_none() && manage::can_become(target, kind)
                }
            };
            tile.set_sensitive(on && possible);
        }
    }

    /// A session that exists gets the other kind: each kind keeps the port
    /// that was typed for it, and the way to it goes along. Back again, all is
    /// as it was.
    fn kind_changed(&self) {
        let original = self.original.borrow();
        if original.is_none() || self.filling.get() {
            return;
        }
        let kind = self.kind();
        if self.shown_kind.replace(kind) == kind {
            return;
        }
        let port = self.other_port.replace(self.port.text().into());
        self.port.set_text(&port);
        let (from, to) = match kind {
            Kind::Ssh => (&self.gateway, &self.jumps),
            _ => (&self.jumps, &self.gateway),
        };
        if let Ok(stations) = from.stations() {
            to.set(&stations);
        }
    }

    /// The session that gets another kind with this input, if it does.
    fn changes_kind(&self, input: &NewSession) -> Option<Target> {
        let original = self.original.borrow();
        let changed = original.as_ref().is_some_and(|o| o.kind != input.kind);
        self.editing.clone().filter(|_| changed)
    }

    fn set_kind(&self, kind: Kind) {
        let tile = if kind == Kind::Ftp { Kind::Ftps } else { kind };
        let index = TILES.iter().position(|k| *k == tile).unwrap_or(0);
        self.tiles[index].set_active(true);
        if matches!(kind, Kind::Ftp | Kind::Ftps) {
            self.secure.set_active(kind == Kind::Ftps);
        }
    }

    fn tab(&self, name: &str) -> Option<adw::ViewStackPage> {
        let tabs = self.tabs.borrow();
        tabs.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, page)| page.clone())
    }

    fn show_tab(&self, name: &str, shown: bool) {
        if let Some(page) = self.tab(name) {
            page.set_visible(shown);
            page.child().set_visible(shown);
        }
    }

    /// Asks for the folder of the recordings.
    fn choose_record_folder(self: &Rc<Self>) {
        let dialog = gtk::FileDialog::builder()
            .title(gettext("Choose a Folder for Recordings"))
            .initial_folder(&gio::File::for_path(paths().home()))
            .modal(true)
            .build();
        let weak = Rc::downgrade(self);
        let parent = self.dialog.root().and_downcast::<gtk::Window>();
        dialog.select_folder(parent.as_ref(), gio::Cancellable::NONE, move |chosen| {
            let path = chosen.ok().and_then(|file| file.path());
            let text = path
                .as_deref()
                .and_then(|path| folder_text(path, &paths().home()));
            if let (Some(this), Some(text)) = (weak.upgrade(), text) {
                this.record_to.set_text(&text);
            }
        });
    }

    /// Where a new session goes, if the user does not say otherwise.
    #[cfg(test)]
    pub fn folder_entry(&self) -> gtk::Entry {
        self.folder.clone()
    }

    /// The folders of the tree, offered for the field of the folder.
    pub fn set_folders(&self, folders: Vec<String>) {
        self.folders.set_hosts(folders);
    }

    pub fn set_folder(&self, folder: &str) {
        self.folders.quietly(|| self.folder.set_text(folder));
    }

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
    }

    fn serial_rows(&self) -> [&gtk::DropDown; 5] {
        [
            &self.baud,
            &self.data_bits,
            &self.parity,
            &self.stop_bits,
            &self.flow,
        ]
    }

    fn show_serial(&self, serial: &Serial) {
        let at = |found: Option<usize>| found.and_then(|i| u32::try_from(i).ok()).unwrap_or(0);
        self.device.set_text(&serial.device);
        let baud = BAUD_RATES.iter().position(|b| *b == serial.baud);
        let baud = baud.or_else(|| BAUD_RATES.iter().position(|b| *b == DEFAULT_BAUD));
        self.baud.set_selected(at(baud));
        let bits = DATA_BITS.iter().position(|b| *b == serial.data_bits);
        self.data_bits.set_selected(at(bits));
        self.parity
            .set_selected(at(Parity::ALL.iter().position(|p| *p == serial.parity)));
        let stop = STOP_BITS.iter().position(|b| *b == serial.stop_bits);
        self.stop_bits.set_selected(at(stop));
        self.flow
            .set_selected(at(Flow::ALL.iter().position(|f| *f == serial.flow)));
    }

    fn serial(&self) -> Serial {
        let pick = |row: &gtk::DropDown| row.selected() as usize;
        Serial {
            device: self.device.text().trim().to_owned(),
            baud: BAUD_RATES
                .get(pick(&self.baud))
                .copied()
                .unwrap_or(DEFAULT_BAUD),
            data_bits: DATA_BITS.get(pick(&self.data_bits)).copied().unwrap_or(8),
            parity: Parity::ALL
                .get(pick(&self.parity))
                .copied()
                .unwrap_or_default(),
            stop_bits: STOP_BITS.get(pick(&self.stop_bits)).copied().unwrap_or(1),
            flow: Flow::ALL.get(pick(&self.flow)).copied().unwrap_or_default(),
        }
    }

    fn entries(&self) -> [&gtk::Entry; 10] {
        [
            &self.device,
            &self.name,
            &self.host,
            &self.port,
            &self.user,
            &self.domain,
            &self.folder,
            &self.key_file,
            &self.keepalive,
            &self.command,
        ]
    }

    fn add_forward(self: &Rc<Self>, tunnel: Tunnel) {
        let row = adw::ActionRow::builder()
            .title(forwards::describe(&tunnel))
            .use_markup(false)
            .build();
        let convert = widgets::button(
            crate::icons::TRANSMIT_RECEIVE,
            &gettext("Turn into a Tunnel of Lotse"),
        );
        convert.set_valign(gtk::Align::Center);
        convert.add_css_class("flat");
        // Not for a session that is not saved yet, nor where the option
        // can only be read.
        convert.set_sensitive(self.tunnels.can_add());
        row.add_suffix(&convert);
        let weak = Rc::downgrade(self);
        let which = tunnel.clone();
        convert.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.ask_convert(which.clone());
            }
        });
        self.forward_list.append(&row);
        self.forwards.borrow_mut().push((tunnel, row, convert));
        self.count_forwards();
    }

    fn remove_forward(&self, tunnel: &Tunnel) {
        if self.saving.get() {
            return;
        }
        let mut forwards = self.forwards.borrow_mut();
        if let Some(index) = forwards.iter().position(|(t, ..)| t == tunnel) {
            let (_, row, _) = forwards.remove(index);
            self.forward_list.remove(&row);
        }
        drop(forwards);
        self.count_forwards();
    }

    /// The forwardings of the ssh file are shown only where there are some.
    fn count_forwards(&self) {
        let count = self.forwards.borrow().len();
        let ssh = self.kind() == Kind::Ssh;
        self.forwarding.set_visible(ssh && count > 0);
    }

    /// Asks before a forwarding of the ssh file becomes a tunnel of Lotse.
    fn ask_convert(self: &Rc<Self>, tunnel: Tunnel) {
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("Turn into a Tunnel of Lotse?"))
            .body(
                gettext("“{tunnel}” is removed from the ssh configuration of the session when it is saved, and kept as a tunnel of Lotse that starts with every connection. A host of ~/.ssh/config shows the change before it is written.")
                    .replace("{tunnel}", &forwards::describe(&tunnel)),
            )
            .body_use_markup(false)
            .build();
        dialog.add_responses(&[
            ("cancel", &gettext("_Cancel")),
            ("convert", &gettext("_Turn into a Tunnel")),
        ]);
        dialog.set_default_response(Some("convert"));
        dialog.set_close_response("cancel");
        let weak = Rc::downgrade(self);
        dialog.connect_response(None, move |_, response| {
            if response != "convert" {
                return;
            }
            let Some(this) = weak.upgrade() else { return };
            let tunnel = tunnel.clone();
            glib::spawn_future_local(async move {
                // Only where it can be kept: else it stays in the ssh file.
                forwards::load(false).await;
                match forwards::problem() {
                    None => this.convert(&tunnel),
                    Some(reason) => {
                        let parent = this.dialog.root().and_downcast::<gtk::Window>();
                        say_not_kept(parent, &tunnel, &reason, false);
                    }
                }
            });
        });
        dialog.present(Some(&self.dialog));
    }

    fn convert(&self, tunnel: &Tunnel) {
        self.remove_forward(tunnel);
        self.converted.borrow_mut().push(tunnel.clone());
        self.check();
    }

    /// The session is saved: the forwardings that were turned into tunnels
    /// of Lotse are kept as such, under its name.
    fn keep_converted(&self, name: &str) {
        let converted = self.converted.take();
        if converted.is_empty() {
            return;
        }
        let name = name.to_owned();
        glib::spawn_future_local(async move {
            forwards::load(false).await;
            let mut put = Vec::new();
            for tunnel in converted {
                // Kept already, with its own settings: it stays as it is.
                if forwards::is_saved(&name, &tunnel) {
                    continue;
                }
                let saved = tunnels::Saved {
                    auto: true,
                    ..tunnels::Saved::new(&name, tunnel.clone())
                };
                forwards::put(None, saved);
                put.push(tunnel);
            }
            // Only once it is in the file does it count as kept.
            forwards::settled().await;
            let reason = forwards::problem();
            for tunnel in put {
                if reason.is_none() && forwards::is_saved(&name, &tunnel) {
                    continue;
                }
                // The session dialog may be gone by then.
                let parent = gio::Application::default()
                    .and_downcast::<gtk::Application>()
                    .and_then(|app| app.active_window());
                // Another dialog may have been told the reason already.
                let reason = reason
                    .clone()
                    .unwrap_or_else(|| gettext("The file could not be written."));
                say_not_kept(parent, &tunnel, &reason, true);
            }
        });
    }

    /// Asks for the key file, starting in ~/.ssh.
    fn choose_key(self: &Rc<Self>) {
        let dialog = gtk::FileDialog::builder()
            .title(gettext("Choose a Key File"))
            .initial_folder(&gio::File::for_path(paths().home().join(".ssh")))
            .modal(true)
            .build();
        let weak = Rc::downgrade(self);
        let parent = self.dialog.root().and_downcast::<gtk::Window>();
        dialog.open(parent.as_ref(), gio::Cancellable::NONE, move |chosen| {
            let path = chosen.ok().and_then(|file| file.path());
            // A name that is no text cannot be written into the file as it is.
            let path = path.as_deref().and_then(|path| path.to_str().map(key_path));
            if let (Some(this), Some(path)) = (weak.upgrade(), path) {
                this.key_file.set_text(&path);
            }
        });
    }

    /// Puts a session into the fields.
    fn show(self: &Rc<Self>, session: &NewSession) {
        self.filling.set(true);
        self.set_kind(session.kind);
        self.shown_kind.set(session.kind);
        self.other_port.take();
        self.show_serial(&session.serial);
        self.name.set_text(session.shown_name());
        self.host.set_text(&session.host);
        self.port.set_text(&session.port);
        self.user.set_text(&session.user);
        self.specify_user.set_active(!session.user.is_empty());
        self.domain.set_text(&session.domain);
        self.folder.set_text(&session.folder);
        let mode = CLIP_MODES.iter().position(|m| *m == session.clipboard);
        self.clipboard
            .set_selected(mode.and_then(|m| u32::try_from(m).ok()).unwrap_or(0));
        let decode = Decode::ALL.iter().position(|d| *d == session.decode);
        self.decode
            .set_selected(decode.and_then(|d| u32::try_from(d).ok()).unwrap_or(0));
        self.sign_out.set_selected(own_choice(session.sign_out));
        self.favorite.set_active(session.favorite);
        self.jump_host.set_active(session.jump_host);
        let ssh = &session.ssh;
        self.key_file.set_text(&ssh.key_file);
        self.jumps.set(&chain::split(&ssh.jump));
        self.gateway.set(&session.gateway);
        self.keepalive.set_text(&ssh.keepalive);
        self.command.set_text(&ssh.command);
        self.x11.set_active(ssh.x11);
        self.agent.set_active(ssh.agent);
        let old: Vec<Tunnel> = self
            .forwards
            .borrow()
            .iter()
            .map(|(t, ..)| t.clone())
            .collect();
        for tunnel in &old {
            self.remove_forward(tunnel);
        }
        for tunnel in &ssh.forwards {
            self.add_forward(tunnel.clone());
        }
        let extras = &session.extras;
        let symbol = extras
            .icon
            .and_then(|icon| Icon::ALL.iter().position(|i| *i == icon))
            .map_or(0, |index| index + 1);
        self.icon.set_selected(u32::try_from(symbol).unwrap_or(0));
        self.follow_folder.set_active(extras.follow_folder);
        self.server_load
            .set_selected(own_choice(extras.server_load));
        self.set_font(&extras.terminal_font);
        let colors = extras.terminal_colors.as_ref().map(|colors| {
            let mut choices = self.color_choices.borrow_mut();
            choices.iter().position(|c| c == colors).unwrap_or_else(|| {
                // An own scheme whose file is not there (now): it is
                // offered by its name, so that saving keeps it.
                if let Some(list) = self.colors.model().and_downcast::<gtk::StringList>() {
                    list.append(colors.name());
                }
                choices.push(colors.clone());
                choices.len() - 1
            })
        });
        let colors = colors.map_or(0, |index| index + 1);
        self.colors.set_selected(u32::try_from(colors).unwrap_or(0));
        self.record_to.set_text(&extras.record_to);
        self.comment.set_text(&extras.comment);
        self.mobaxterm_icon.set(extras.mobaxterm_icon);
        // What is set is shown.
        self.compression.set_active(ssh.compression);
        self.proxy_command.replace(ssh.proxy_command.clone());
        self.proxy.set_label(&ssh.proxy_command);
        self.proxy.set_visible(!ssh.proxy_command.is_empty());
        let plain = SshOptions {
            jump: ssh.jump.clone(),
            forwards: ssh.forwards.clone(),
            proxy_command: ssh.proxy_command.clone(),
            ..SshOptions::default()
        };
        let rdp = session.kind == Kind::Rdp
            && (session.clipboard != ClipMode::default()
                || session.decode != Decode::default()
                || session.sign_out.is_some());
        let terminal = !extras.terminal_font.is_empty()
            || extras.terminal_colors.is_some()
            || !extras.record_to.is_empty();
        let wanted = [
            (
                ADVANCED,
                *ssh != plain || extras.follow_folder || extras.server_load.is_some() || rdp,
            ),
            (NETWORK, *ssh != SshOptions::default()),
            (TERMINAL, terminal),
        ];
        self.check();
        // The first tab with something set that this kind has.
        let shown = |name: &str| self.tab(name).is_some_and(|page| page.is_visible());
        let tab = wanted
            .iter()
            .find(|(name, set)| *set && shown(name))
            .map_or(BOOKMARK, |(name, _)| name);
        self.pages.set_visible_child_name(tab);
        // A serial line has no host to start in.
        if session.kind == Kind::Serial {
            self.dialog.set_focus(Some(&self.device));
        }
        self.filling.set(false);
    }

    /// The name as the session gets it: an unchanged one stays as it is,
    /// also that of a host of ~/.ssh/config; ssh gets one word of any other
    /// (GitHub issue 59).
    fn typed_name(&self, kind: Kind) -> (String, String) {
        let typed = self.name.text().trim().to_owned();
        let original = self.original.borrow();
        let same = |o: &&NewSession| o.kind == kind && o.shown_name() == typed;
        if let Some(before) = original.as_ref().filter(same) {
            return (before.name.clone(), before.title.clone());
        }
        let mut named = NewSession {
            kind,
            ..NewSession::default()
        };
        named.set_name(&typed);
        (named.name, named.title)
    }

    fn input(&self) -> NewSession {
        let text = |row: &gtk::Entry| row.text().trim().to_owned();
        let kind = self.kind();
        // What a kind does not show is not part of its session.
        let shown = |row: &gtk::Entry, yes: bool| if yes { text(row) } else { String::new() };
        let serial = kind == Kind::Serial;
        let ssh = kind == Kind::Ssh;
        let terminal = matches!(kind, Kind::Ssh | Kind::Telnet | Kind::Serial);
        let colors = (self.colors.selected() as usize).checked_sub(1);
        let symbol = (self.icon.selected() as usize).checked_sub(1);
        let (name, title) = self.typed_name(kind);
        NewSession {
            kind,
            name,
            title,
            host: shown(&self.host, !serial),
            port: shown(&self.port, !serial),
            user: shown(
                &self.user,
                self.specify_user.is_active()
                    && matches!(
                        kind,
                        Kind::Ssh | Kind::Rdp | Kind::Sftp | Kind::Ftp | Kind::Ftps
                    ),
            ),
            domain: shown(&self.domain, kind == Kind::Rdp),
            serial: if serial {
                self.serial()
            } else {
                Serial::default()
            },
            folder: text(&self.folder),
            favorite: self.favorite.is_active(),
            jump_host: ssh && self.jump_host.is_active(),
            clipboard: CLIP_MODES
                .get(self.clipboard.selected() as usize)
                .copied()
                .unwrap_or(ClipMode::Off),
            decode: Decode::ALL
                .get(self.decode.selected() as usize)
                .copied()
                .unwrap_or_default(),
            sign_out: chosen_own(&self.sign_out).filter(|_| kind == Kind::Rdp),
            // A line to add a station that holds no station: one that is
            // refused, so that the dialog says so.
            gateway: if matches!(kind, Kind::Rdp | Kind::Vnc) {
                self.gateway
                    .stations()
                    .unwrap_or_else(|_| vec![String::new()])
            } else {
                Vec::new()
            },
            ssh: if ssh {
                SshOptions {
                    key_file: text(&self.key_file),
                    jump: self
                        .jumps
                        .stations()
                        .map(|stations| chain::join(&stations))
                        .unwrap_or_else(|_| ",".to_owned()),
                    x11: self.x11.is_active(),
                    agent: self.agent.is_active(),
                    command: text(&self.command),
                    keepalive: text(&self.keepalive),
                    compression: self.compression.is_active(),
                    proxy_command: self.proxy_command.borrow().clone(),
                    forwards: self
                        .forwards
                        .borrow()
                        .iter()
                        .map(|(t, ..)| t.clone())
                        .collect(),
                }
            } else {
                SshOptions::default()
            },
            extras: Extras {
                icon: symbol.and_then(|index| Icon::ALL.get(index).copied()),
                follow_folder: ssh && self.follow_folder.is_active(),
                server_load: chosen_own(&self.server_load).filter(|_| ssh),
                terminal_font: if terminal {
                    self.own_font.borrow().clone()
                } else {
                    String::new()
                },
                terminal_colors: colors
                    .and_then(|index| self.color_choices.borrow().get(index).cloned())
                    .filter(|_| terminal),
                record_to: shown(&self.record_to, terminal),
                comment: self.comment.text().trim().to_owned(),
                mobaxterm_icon: self.mobaxterm_icon.get(),
            },
        }
    }

    /// Shows what the kind needs, and marks the first field with a problem,
    /// but not one that is still empty.
    fn check(&self) {
        let input = self.input();
        let kind = input.kind;
        let rdp = kind == Kind::Rdp;
        let ssh = kind == Kind::Ssh;
        let serial = kind == Kind::Serial;
        self.secure
            .set_visible(matches!(kind, Kind::Ftp | Kind::Ftps));
        self.domain.set_visible(rdp);
        self.clipboard.set_visible(rdp);
        self.decode.set_visible(rdp);
        self.sign_out.set_visible(rdp);
        self.host.set_visible(!serial);
        self.port.set_visible(!serial);
        self.user.set_visible(matches!(
            kind,
            Kind::Ssh | Kind::Rdp | Kind::Sftp | Kind::Ftp | Kind::Ftps
        ));
        self.device.set_visible(serial);
        for row in self.serial_rows() {
            row.set_visible(serial);
        }
        for row in [&self.key_file, &self.keepalive, &self.command] {
            row.set_visible(ssh);
        }
        for row in [
            &self.x11,
            &self.agent,
            &self.compression,
            &self.follow_folder,
        ] {
            row.set_visible(ssh);
        }
        self.server_load.set_visible(ssh);
        self.proxy
            .set_visible(ssh && !self.proxy_command.borrow().is_empty());
        self.show_tab(ADVANCED, ssh || rdp);
        self.show_tab(
            TERMINAL,
            matches!(kind, Kind::Ssh | Kind::Telnet | Kind::Serial),
        );
        let desktop = matches!(kind, Kind::Rdp | Kind::Vnc);
        self.gateway.root.set_visible(desktop);
        self.jumps.root.set_visible(ssh);
        self.jump_host.set_visible(ssh);
        self.tunnels.widget().set_visible(ssh);
        self.count_forwards();
        // RDP and VNC show their gateway there (decision 290).
        self.show_tab(NETWORK, ssh || desktop);
        // A tab that went away leaves the one of the bookmark.
        let selected = self.pages.visible_child_name();
        let gone = selected.is_some_and(|name| !self.tab(&name).is_some_and(|p| p.is_visible()));
        if gone {
            self.pages.set_visible_child_name(BOOKMARK);
        }
        let hint = match kind {
            Kind::Vnc => gettext(
                "VNC is usually not encrypted. Use it through an SSH gateway (tab \"Network\") where you can.",
            ),
            Kind::Ftp => gettext("Without encryption, FTP sends the password as plain text."),
            Kind::Telnet => gettext("Telnet is not encrypted."),
            _ => String::new(),
        };
        self.kind_hint.set_visible(!hint.is_empty());
        self.kind_hint.set_label(&hint);
        let heading = match kind {
            Kind::Ssh => gettext("Basic SSH settings"),
            Kind::Sftp => gettext("Basic SFTP settings"),
            Kind::Ftp | Kind::Ftps => gettext("Basic FTP settings"),
            Kind::Rdp => gettext("Basic RDP settings"),
            Kind::Vnc => gettext("Basic VNC settings"),
            Kind::Telnet => gettext("Basic Telnet settings"),
            Kind::Serial => gettext("Basic serial line settings"),
        };
        self.basic_heading.set_label(&heading);
        self.basic_lines
            .set_visible_child_name(if serial { SERIAL_LINES } else { HOST_LINE });
        // The port that is used when none is given.
        let port = match kind {
            Kind::Ssh | Kind::Sftp => "22",
            Kind::Ftp | Kind::Ftps => "21",
            Kind::Rdp => "3389",
            Kind::Vnc => "5900",
            Kind::Telnet => "23",
            Kind::Serial => "",
        };
        self.port.set_placeholder_text(Some(port));
        // Where the name is not one word: what to type in a terminal.
        let known = (!input.title.is_empty())
            .then(|| gettext("Its name for ssh: {alias}").replace("{alias}", &input.name));
        self.name.set_tooltip_text(known.as_deref());

        // A host of ~/.ssh/config is checked for what is changed in it.
        let (problem, blocked) = match self.config_host.borrow().as_ref() {
            Some(found) => config_problem(found, &input),
            None => (input.problem(), false),
        };
        for row in self
            .entries()
            .into_iter()
            .chain([&self.record_to, &self.comment])
        {
            row.remove_css_class("error");
        }
        for list in [&self.jumps, &self.gateway] {
            list.root.remove_css_class("error");
        }
        let hint = match problem {
            Some(Field::Name) => gettext("The name cannot be used."),
            Some(Field::Host) => gettext("The host is not valid."),
            Some(Field::Port) => gettext("The port must be a number from 1 to 65535."),
            Some(Field::User) => gettext("The user contains characters that cannot be used."),
            Some(Field::Domain) => gettext("The domain cannot be used."),
            Some(Field::Folder) => gettext("The folder cannot be used."),
            Some(Field::KeyFile) => gettext("The key file cannot be used."),
            Some(Field::Jump) => gettext("The jump host is not valid."),
            Some(Field::JumpWithProxy) => {
                gettext("A jump host cannot be set next to the ProxyCommand that was set by hand.")
            }
            Some(Field::Command) => gettext("The command cannot be used."),
            Some(Field::Keepalive) => {
                gettext("The keepalive must be a number of seconds from 1 to 86400.")
            }
            Some(Field::Device) if cfg!(windows) => {
                gettext("The device must be a port such as COM3.")
            }
            Some(Field::Device) => gettext("The device must be a path such as /dev/ttyUSB0."),
            Some(Field::TerminalFont) => gettext("The font cannot be used."),
            Some(Field::RecordTo) => gettext("The folder for recordings must start with / or ~/."),
            Some(Field::Comment) => {
                gettext("The comment must be one line of at most 500 characters.")
            }
            Some(Field::Gateway) => gettext(
                "The SSH gateway is not valid: give the name of an SSH session, or a host with an optional port and user.",
            ),
            None if blocked => gettext("A value that can only be read was changed."),
            None => String::new(),
        };
        let row = problem.and_then(|field| match field {
            Field::Name => Some(&self.name),
            Field::Host => Some(&self.host),
            Field::Port => Some(&self.port),
            Field::User => Some(&self.user),
            Field::Domain => Some(&self.domain),
            Field::Folder => Some(&self.folder),
            Field::KeyFile => Some(&self.key_file),
            Field::Jump | Field::JumpWithProxy => None,
            Field::Command => Some(&self.command),
            Field::Keepalive => Some(&self.keepalive),
            Field::Device => Some(&self.device),
            Field::RecordTo => Some(&self.record_to),
            Field::Comment => Some(&self.comment),
            Field::Gateway => None,
            // Chosen, not typed: there is nothing empty to spare.
            Field::TerminalFont => None,
        });
        let mut marked = row.filter(|row| !row.text().is_empty()).is_some();
        if let Some(row) = row.filter(|row| !row.text().is_empty()) {
            row.add_css_class("error");
        }
        // A list of stations is marked as a whole.
        let list = match problem {
            Some(Field::Jump | Field::JumpWithProxy) => Some(&self.jumps),
            Some(Field::Gateway) => Some(&self.gateway),
            _ => None,
        };
        if let Some(list) = list {
            list.root.add_css_class("error");
            marked = true;
        }
        // Without a host nothing can be reached: marked from the start.
        if !serial && self.host.text().trim().is_empty() {
            self.host.add_css_class("error");
        }
        self.error.set_label(&hint);
        self.error
            .set_visible(marked || blocked || problem == Some(Field::TerminalFont));
        self.save
            .set_sensitive(problem.is_none() && !blocked && !self.saving.get());
    }

    /// While saving, the dialog stays, so that the outcome can be shown.
    fn set_busy(&self, busy: bool) {
        self.saving.set(busy);
        self.dialog.set_can_close(!busy);
        self.cancel.set_sensitive(!busy);
        // Not insensitive: one of the entries has the focus.
        for row in self.entries() {
            row.set_editable(!busy);
        }
        for list in [&self.jumps, &self.gateway] {
            list.root.set_sensitive(!busy);
        }
        self.record_to.set_editable(!busy);
        self.comment.set_editable(!busy);
        self.record_choose.set_sensitive(!busy);
        self.key_choose.set_sensitive(!busy);
        self.specify_user.set_sensitive(!busy);
        let new = self.editing.is_none();
        self.allow_kinds(!busy);
        self.secure.set_sensitive(!busy && new);
        for row in [&self.clipboard, &self.decode, &self.colors, &self.icon] {
            row.set_sensitive(!busy);
        }
        for row in self.serial_rows() {
            row.set_sensitive(!busy);
        }
        for row in [
            &self.favorite,
            &self.jump_host,
            &self.x11,
            &self.agent,
            &self.compression,
            &self.follow_folder,
        ] {
            row.set_sensitive(!busy);
        }
        self.server_load.set_sensitive(!busy);
        self.sign_out.set_sensitive(!busy);
        self.font.set_sensitive(!busy);
        self.show_font_state();
        self.apply_read_only();
        self.check();
    }

    fn submit(self: &Rc<Self>) {
        let input = self.input();
        let found = self.config_host.borrow().clone();
        if let Some(found) = found {
            let Ok(changes) = ssh_config_edit::changes(&found, &input) else {
                return;
            };
            if config_problem(&found, &input) != (None, false) || self.saving.replace(true) {
                return;
            }
            self.set_busy(true);
            self.write_config(found, changes, input, None);
            return;
        }
        if input.problem().is_some() || self.saving.replace(true) {
            return;
        }
        self.set_busy(true);
        match self.changes_kind(&input) {
            Some(target) => self.ask_kind(target, input),
            None => self.save(input, None),
        }
    }

    /// Says what the session loses with its kind. Nothing to lose: no
    /// question.
    fn ask_kind(self: &Rc<Self>, target: Target, input: NewSession) {
        let this = self.clone();
        glib::spawn_future_local(async move {
            let (home, config) = (paths().home(), paths().config());
            let after = input.clone();
            let lost = gio::spawn_blocking(move || {
                manage::lost_with_kind(&home, &config, &target, &after)
            });
            let lost = match lost.await {
                Ok(Ok(lost)) => lost,
                Ok(Err(reason)) => return this.fail(&reason),
                Err(_) => return this.fail(&gettext("The session could not be read.")),
            };
            if lost.is_empty() {
                return this.save(input, None);
            }
            let kind = if input.kind == Kind::Rdp {
                "RDP"
            } else {
                "SSH"
            };
            let list: Vec<String> = lost
                .iter()
                .map(|line| format!("\u{2022} {}", printable(line)))
                .collect();
            let body = [
                gettext(
                    "Name, host, user, folder, symbol and comment stay. A session of the other kind does not have the following; it is removed for good:",
                ),
                list.join("\n"),
                gettext("Open tabs stay open, and a stored password stays in the password store."),
            ];
            let dialog = adw::AlertDialog::builder()
                .heading(gettext("Change to {kind}?").replace("{kind}", kind))
                .body(body.join("\n\n"))
                .body_use_markup(false)
                .build();
            dialog.add_response("cancel", &gettext("_Cancel"));
            dialog.add_response("change", &gettext("C_hange"));
            dialog.set_response_appearance("change", adw::ResponseAppearance::Destructive);
            dialog.set_default_response(Some("cancel"));
            dialog.set_close_response("cancel");
            let question = Cell::new(Some(input));
            let weak = Rc::downgrade(&this);
            dialog.connect_response(None, move |_, response| {
                let (Some(this), Some(input)) = (weak.upgrade(), question.take()) else {
                    return;
                };
                this.confirm.set(None);
                match response {
                    "change" => this.save(input, None),
                    _ => this.set_busy(false),
                }
            });
            this.confirm.set(Some(&dialog));
            dialog.present(Some(&this.dialog));
        });
    }

    fn save(self: &Rc<Self>, input: NewSession, confirmed: Option<Include>) {
        let this = self.clone();
        glib::spawn_future_local(async move {
            let home = paths().home();
            let config_dir = paths().config();
            let mut session = input.clone();
            let editing = this.editing.clone();
            let other_kind = this.changes_kind(&input).is_some();
            let saved = gio::spawn_blocking(move || {
                manage::find_alias(&home, &config_dir, editing.as_ref(), &mut session);
                let saved = match &editing {
                    None => store::save(&home, &config_dir, &session, confirmed.as_ref()),
                    Some(target) if other_kind => manage::change_kind(
                        &home,
                        &config_dir,
                        target,
                        &session,
                        confirmed.as_ref(),
                    ),
                    Some(target) => manage::update(&home, &config_dir, target, &session)
                        .map(|()| Outcome::Saved(Saved::new(std::path::PathBuf::new()))),
                };
                (saved, session.name)
            });
            let (saved, name) = saved.await.unwrap_or_else(|_| {
                (
                    Err(gettext("The session could not be saved.")),
                    String::new(),
                )
            });
            match saved {
                Ok(Outcome::Saved(saved)) => {
                    this.set_busy(false);
                    // Only an SSH session has tunnels.
                    if input.kind == Kind::Ssh {
                        this.keep_converted(&name);
                    }
                    let done = this.on_saved.take();
                    this.dialog.close();
                    if let Some(done) = done {
                        done(saved);
                    }
                }
                Ok(Outcome::Confirm(include)) => this.ask(input, include),
                Err(reason) => {
                    this.set_busy(false);
                    this.error.set_label(&reason);
                    this.error.set_visible(true);
                }
            }
        });
    }

    /// Shows the change of ~/.ssh/config. Without consent nothing is written, and
    /// the input stays.
    fn ask(self: &Rc<Self>, input: NewSession, include: Include) {
        let dialog = include_question(&include);
        let this = self.clone();
        let question = Cell::new(Some((input, include)));
        dialog.connect_response(None, move |_, response| {
            let Some((input, include)) = question.take() else {
                return;
            };
            this.confirm.set(None);
            match response {
                "add" => this.save(input, Some(include)),
                ONLY_IN_LOTSE => this.save_only_in_lotse(input),
                _ => this.set_busy(false),
            }
        });
        self.confirm.set(Some(&dialog));
        dialog.present(Some(&self.dialog));
    }

    /// "Only in Lotse": ~/.ssh/config stays as it is, and the session is
    /// saved for the ssh of Lotse alone.
    fn save_only_in_lotse(self: &Rc<Self>, input: NewSession) {
        let this = self.clone();
        glib::spawn_future_local(async move {
            match keep_ssh_config().await {
                Ok(()) => this.save(input, None),
                Err(reason) => this.fail(&reason),
            }
        });
    }

    fn fail(&self, reason: &str) {
        self.set_busy(false);
        self.error.set_label(&printable(reason));
        self.error.set_visible(true);
    }

    /// Writes the changes into ~/.ssh/config after the question with the
    /// lines before and after, which comes before every write. Nothing
    /// changed there: only sessions.toml, where something changed.
    fn write_config(
        self: &Rc<Self>,
        found: Found,
        changes: Vec<Change>,
        input: NewSession,
        note: Option<String>,
    ) {
        if changes.is_empty() {
            self.place_config(found, input, None);
            return;
        }
        let plan = match ssh_config_edit::plan(&found, &changes) {
            Ok(plan) => plan,
            Err(reason) => return self.fail(&reason),
        };
        let dialog = config_question(&found, &plan, note.as_deref());
        let this = self.clone();
        let question = Cell::new(Some((found, plan, changes, input)));
        dialog.connect_response(None, move |_, response| {
            let Some((found, plan, changes, input)) = question.take() else {
                return;
            };
            this.confirm.set(None);
            if response != "write" {
                this.set_busy(false);
                return;
            }
            let this = this.clone();
            glib::spawn_future_local(async move {
                let stamp = stamp();
                let (home, config) = (paths().home(), paths().config());
                let (base, wanted) = (found.clone(), plan.clone());
                let alias = found.alias.clone();
                // Written, or read again where somebody else wrote meanwhile.
                let work = gio::spawn_blocking(move || {
                    match ssh_config_edit::write(&base, &wanted, &stamp)? {
                        Written::Done(backup) => Ok(Ok(backup)),
                        Written::Changed => {
                            // The setting as it is now: it may have been
                            // switched off meanwhile.
                            let editing = crate::settings::load(&config)
                                .map(|s| s.edit_ssh_config)
                                .unwrap_or(true);
                            manage::read_config_host(&home, &config, &alias, editing).map(Err)
                        }
                    }
                });
                let result = work.await;
                match result.unwrap_or_else(|_| Err(gettext("The session could not be saved."))) {
                    Ok(Ok(backup)) => this.place_config(found, input, backup),
                    Ok(Err(now)) => this.read_again(now, changes, &input),
                    Err(reason) => this.fail(&reason),
                }
            });
        });
        self.confirm.set(Some(&dialog));
        dialog.present(Some(&self.dialog));
    }

    /// The file changed since it was read: the dialog shows it as it is
    /// now with the changes of the user on top, and asks again.
    fn read_again(self: &Rc<Self>, now: Found, changes: Vec<Change>, input: &NewSession) {
        if !ssh_config_edit::still_possible(&now, &changes) {
            self.config_host.replace(Some(now));
            self.show_config_note(None);
            return self.fail(&gettext(
                "The file was changed meanwhile, and a changed value can now only be read. Nothing was written.",
            ));
        }
        let mut shown = ssh_config_edit::apply(&now.session, &changes);
        shown.folder = input.folder.clone();
        shown.favorite = input.favorite;
        shown.jump_host = input.jump_host;
        shown.extras = input.extras.clone();
        self.config_host.replace(Some(now.clone()));
        // While saving, rows of forwardings cannot be removed: here they
        // must, or the old ones would stay beside the new.
        let busy = self.saving.replace(false);
        self.show(&shown);
        self.saving.set(busy);
        let note = gettext(
            "The file was changed meanwhile. It was read again; please check the changes once more.",
        );
        self.show_config_note(Some(&note));
        self.apply_read_only();
        self.write_config(now, changes, shown, Some(note));
    }

    /// Stores folder, favorite mark, symbol and look in sessions.toml and
    /// closes the dialog.
    fn place_config(
        self: &Rc<Self>,
        found: Found,
        input: NewSession,
        backup: Option<std::path::PathBuf>,
    ) {
        let this = self.clone();
        glib::spawn_future_local(async move {
            let (home, config) = (paths().home(), paths().config());
            let file = found.path.clone();
            let alias = found.alias.clone();
            let work = gio::spawn_blocking(move || {
                manage::place_config_host(&home, &config, &found.alias, &found.session, &input)
            });
            match work
                .await
                .unwrap_or_else(|_| Err(gettext("The session could not be saved.")))
            {
                Ok(()) => {
                    this.set_busy(false);
                    this.keep_converted(&alias);
                    let done = this.on_saved.take();
                    this.dialog.close();
                    if let Some(done) = done {
                        done(Saved {
                            backup,
                            ..Saved::new(file)
                        });
                    }
                }
                Err(reason) => this.fail(&reason),
            }
        });
    }
}

/// What the dialog shows wrong for a host of ~/.ssh/config: the field, or
/// that a value was changed that can only be read.
fn config_problem(found: &Found, input: &NewSession) -> (Option<Field>, bool) {
    match ssh_config_edit::changes(found, input) {
        Err(Some(field)) => return (Some(field), false),
        Err(None) => return (None, true),
        Ok(_) => {}
    }
    let extras = &input.extras;
    let field = if input.folder.contains(char::is_control) {
        Some(Field::Folder)
    } else if !extras.comment_ok() {
        Some(Field::Comment)
    } else if !extras.record_ok() {
        Some(Field::RecordTo)
    } else if !extras.font_ok() {
        Some(Field::TerminalFont)
    } else {
        None
    };
    (field, false)
}

/// A path for the user: below the home folder with "~/", which keeps it
/// short enough to break a line around it.
pub fn shown_path(path: &std::path::Path) -> String {
    match path.strip_prefix(paths().home()) {
        Ok(rest) if !rest.as_os_str().is_empty() => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

/// The time for the name of a copy, such as 2026-12-03-143012.
pub fn stamp() -> String {
    glib::DateTime::now_local()
        .and_then(|now| now.format("%Y-%m-%d-%H%M%S"))
        .map(|text| text.to_string())
        .unwrap_or_else(|_| "0000-00-00-000000".to_owned())
}

/// Lines of a block for the question: number and text, "-" before a line
/// that goes, "+" before one that comes.
pub fn numbered(lines: &[(usize, String, bool)], mark: char) -> String {
    lines
        .iter()
        .map(|(number, text, differs)| {
            let mark = if *differs { mark } else { ' ' };
            // A tab looks like one; other control characters are marked.
            let text = printable(&text.replace('\t', "    "));
            format!("{mark} {number:>5}  {text}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Lines shown in a question, in a fixed font, scrolled where there are many.
pub fn lines_view(text: &str) -> gtk::ScrolledWindow {
    let label = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .selectable(true)
        .use_markup(false)
        .css_classes(["monospace"])
        .build();
    // The height comes from the number of lines: a height for a width
    // narrower than the longest line would not fit the label.
    let lines = i32::try_from(text.lines().count()).unwrap_or(i32::MAX);
    gtk::ScrolledWindow::builder()
        .child(&label)
        .propagate_natural_width(true)
        .max_content_width(640)
        .min_content_height(lines.saturating_mul(20).saturating_add(8).min(320))
        .build()
}

/// Asks before a change of a file below ~/.ssh is written, every time:
/// answered with "write" or "cancel".
pub fn config_question(
    found: &Found,
    plan: &ssh_config_edit::Plan,
    note: Option<&str>,
) -> adw::AlertDialog {
    let mut body = Vec::new();
    if let Some(note) = note {
        body.push(note.to_owned());
    }
    body.push(
        gettext("Lotse changes these lines of {file}; everything else stays as it is.")
            .replace("{file}", &shown_path(&plan.file)),
    );
    if !ssh_config_edit::copied_already(found) {
        body.push(gettext(
            "A copy of the file is made first, beside it, as .{name}.lotse-backup-DATE. The last five copies are kept.",
        ).replace("{name}", &found.path.file_name().unwrap_or_default().to_string_lossy()));
    }
    body.extend(plan.warnings.iter().cloned());
    let text = format!(
        "{}\n{}\n\n{}\n{}",
        gettext("Before:"),
        numbered(&plan.before, '-'),
        gettext("After:"),
        numbered(&plan.after, '+'),
    );
    let dialog = adw::AlertDialog::builder()
        .heading(gettext("Change the SSH Configuration?"))
        .body(printable(&body.join("\n\n")))
        .build();
    let extra = gtk::Box::new(gtk::Orientation::Vertical, 6);
    extra.append(&lines_view(&text));
    extra.append(&crate::help::link(crate::help::SSH_CONFIG));
    dialog.set_extra_child(Some(&extra));
    dialog.add_response("cancel", &gettext("_Cancel"));
    dialog.add_response("write", &gettext("_Write"));
    dialog.set_response_appearance("write", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    dialog
}

/// The answer to the question about the Include line that leaves
/// ~/.ssh/config as it is (decision 359).
pub const ONLY_IN_LOTSE: &str = "lotse";

/// After "Only in Lotse": stores the choice and hands Lotse's own ssh
/// configuration to every ssh of Lotse (store::keep_ssh_config). A note
/// about its path is shown by the window when it reads the settings.
pub async fn keep_ssh_config() -> Result<(), String> {
    let config_dir = paths().config();
    gio::spawn_blocking(move || {
        store::keep_ssh_config(&config_dir, crate::platform::ssh_config_path)
    })
    .await
    .unwrap_or_else(|_| Err(gettext("internal error")))
    .map(|_note| ())
}

/// Asks before ~/.ssh/config gets the Include line: answered with "add",
/// `ONLY_IN_LOTSE` or "cancel".
pub fn include_question(include: &Include) -> adw::AlertDialog {
    {
        let body = match &include.backup {
            Some(_) => gettext(
                "So that ssh knows the sessions created here, Lotse adds one line at the top of {config}:\n\n{line}\n\nThe rest of the file stays as it is. A copy is made first:\n\n{backup}",
            ),
            None => gettext(
                "So that ssh knows the sessions created here, Lotse creates {config} with one line:\n\n{line}\n\nThere is no file yet, so there is nothing to back up.",
            ),
        };
        let backup = include.backup.as_ref().map(|b| b.display().to_string());
        let config = include.config.display().to_string();
        let backup = backup.unwrap_or_default();
        let body = fill(
            &body,
            &[
                ("{line}", include.line),
                ("{config}", &config),
                ("{backup}", &backup),
            ],
        );
        let body = format!(
            "{body}\n\n{}",
            gettext(
                "Or leave the file as it is: then only Lotse knows these sessions, ssh outside of Lotse does not. settings.toml keeps the choice (ssh_config_include).",
            )
        );
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("Change the SSH Configuration?"))
            .body(body)
            .extra_child(&crate::help::link(crate::help::INCLUDE))
            .build();
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response(ONLY_IN_LOTSE, &gettext("Only in _Lotse"));
        dialog.add_response("add", &gettext("_Add Line"));
        dialog.set_response_appearance("add", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        dialog
    }
}

/// A chosen folder as it is written down: below the home folder with "~/".
/// A name that is no text cannot be written into the file.
fn folder_text(path: &std::path::Path, home: &std::path::Path) -> Option<String> {
    match path.strip_prefix(home) {
        Ok(rest) if !rest.as_os_str().is_empty() => Some(format!("~/{}", rest.to_str()?)),
        _ => path.to_str().map(str::to_owned),
    }
}

/// A chosen path as ssh wants it: a percent sign would start a token.
fn key_path(path: &str) -> String {
    path.replace('%', "%%")
}

/// Fills in placeholders, but not those that a value happens to contain.
fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some((key, value)) = values.iter().find(|(key, _)| rest.starts_with(key)) {
            out.push_str(value);
            rest = &rest[key.len()..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// The lines that a question shows in a fixed font.
#[cfg(test)]
pub fn question_lines(dialog: &adw::AlertDialog) -> String {
    fn label_in(widget: &gtk::Widget) -> Option<gtk::Label> {
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            return Some(label.clone());
        }
        let mut child = widget.first_child();
        while let Some(inner) = child {
            if let Some(label) = label_in(&inner) {
                return Some(label);
            }
            child = inner.next_sibling();
        }
        None
    }
    let extra = dialog.extra_child().expect("extra child");
    label_in(&extra)
        .map(|l| l.label().to_string())
        .unwrap_or_default()
}

/// The check box that a question holds, if any.
#[cfg(test)]
pub fn question_check(dialog: &adw::AlertDialog) -> Option<gtk::CheckButton> {
    fn check_in(widget: &gtk::Widget) -> Option<gtk::CheckButton> {
        if let Some(check) = widget.downcast_ref::<gtk::CheckButton>() {
            return Some(check.clone());
        }
        let mut child = widget.first_child();
        while let Some(inner) = child {
            if let Some(check) = check_in(&inner) {
                return Some(check);
            }
            child = inner.next_sibling();
        }
        None
    }
    check_in(&dialog.extra_child()?)
}

#[cfg(test)]
impl NewSessionDialog {
    pub fn fill(self: &Rc<Self>, session: &NewSession) {
        self.show(session);
    }

    pub fn shown(&self) -> NewSession {
        self.input()
    }

    /// Whether the row "Offered as jump host" is shown.
    pub fn jump_host_shown(&self) -> bool {
        self.jump_host.is_visible()
    }

    pub fn title(&self) -> String {
        self.dialog.title().to_string()
    }

    /// Whether the tab with the further options of ssh is shown, and whether
    /// it is the one in front.
    pub fn more_shown(&self) -> (bool, bool) {
        let tab = self.tab(ADVANCED).expect("tab");
        let front = self.pages.visible_child_name().as_deref() == Some(ADVANCED);
        (tab.is_visible(), front)
    }

    /// Whether the keyboard is in the field of the name, and it is shown.
    pub fn focus_on_name(&self) -> bool {
        let name: &gtk::Widget = self.name.upcast_ref();
        name.is_mapped()
            && self
                .dialog
                .focus()
                .is_some_and(|focus| focus == *name || focus.is_ancestor(name))
    }

    /// Whether the keyboard is in a field that is not shown, e.g. on a tab
    /// that is not in front: it would keep Escape (GitHub issue 39).
    pub fn focus_hidden(&self) -> bool {
        let root = self.dialog.root().and_then(|root| root.focus());
        root.or_else(|| self.dialog.focus())
            .is_some_and(|focus| !focus.is_mapped())
    }

    /// The texts of the tiles that can be chosen.
    pub fn kinds_offered(&self) -> Vec<String> {
        let tiles = self.tiles.iter().zip(tile_texts());
        let offered = tiles.filter(|(tile, _)| tile.is_sensitive());
        offered.map(|(_, (text, _))| text).collect()
    }

    pub fn kind_can_change(&self) -> bool {
        self.tiles.iter().any(|tile| tile.is_sensitive()) || self.secure.is_sensitive()
    }

    /// The text of the tiles, of the tabs that are shown, and the tab in
    /// front.
    pub fn tabs_shown(&self) -> (Vec<String>, Vec<String>, String) {
        let tiles = self
            .tiles
            .iter()
            .filter_map(|tile| {
                let content = tile.child()?;
                let label = content.last_child().and_downcast::<gtk::Label>()?;
                Some(label.label().to_string())
            })
            .collect();
        let tabs = self
            .tabs
            .borrow()
            .iter()
            .filter(|(_, page)| page.is_visible())
            .map(|(_, page)| page.title().map(|t| t.to_string()).unwrap_or_default())
            .collect();
        let front = self.pages.visible_child_name().unwrap_or_default();
        (tiles, tabs, front.to_string())
    }

    /// The symbols of the tiles, in their order.
    pub fn tile_icons(&self) -> Vec<String> {
        let image = |tile: &gtk::ToggleButton| {
            let content = tile.child()?;
            let image = content.first_child().and_downcast::<gtk::Image>()?;
            image.icon_name().map(String::from)
        };
        self.tiles.iter().filter_map(image).collect()
    }

    /// Which tile is pressed, by its text.
    pub fn chosen_tile(&self) -> Option<String> {
        let index = self.tiles.iter().position(|tile| tile.is_active())?;
        Some(tile_texts()[index].0.clone())
    }

    pub fn type_port(&self, port: &str) {
        self.port.set_text(port);
    }

    pub fn press_tile(&self, index: usize) {
        self.tiles[index].set_active(true);
    }

    /// As a click does: the tile gets the focus as well.
    pub fn click_tile(&self, index: usize) {
        self.tiles[index].grab_focus();
        self.tiles[index].set_active(true);
    }

    pub fn set_encrypted(&self, on: bool) {
        self.secure.set_active(on);
    }

    /// The ProxyCommand that is shown, if any.
    pub fn proxy_shown(&self) -> Option<String> {
        let shown = self.proxy.is_visible();
        shown.then(|| self.proxy.label().to_string())
    }

    pub fn recording_note(&self) -> String {
        self.recording_note.label().to_string()
    }

    pub fn hint_text(&self) -> Option<String> {
        self.kind_hint
            .get_visible()
            .then(|| self.kind_hint.label().to_string())
    }

    pub fn button_texts(&self) -> (String, String) {
        let text = |button: &gtk::Button| {
            let content = button.child().and_downcast::<adw::ButtonContent>();
            content.map(|c| c.label().to_string()).unwrap_or_default()
        };
        (text(&self.cancel), text(&self.save))
    }

    pub fn choose_font(&self, font: &str) {
        self.font
            .set_font_desc(&pango::FontDescription::from_string(font));
    }

    pub fn press_font_reset(&self) {
        self.font_reset.emit_clicked();
    }

    /// Turns a forwarding of the ssh file into a tunnel of Lotse, without
    /// the question; false if its button cannot be used.
    pub fn convert_now(&self, index: usize) -> bool {
        let (tunnel, _, button) = self.forwards.borrow()[index].clone();
        let possible = button.is_sensitive() && self.forwarding.is_sensitive();
        if possible {
            self.convert(&tunnel);
        }
        possible
    }

    /// The tunnels of the session, as the tab Network lists them.
    pub fn tunnel_list(&self) -> Rc<TunnelList> {
        self.tunnels.clone()
    }

    /// Whether the forwardings of the ssh file are shown.
    pub fn forwards_shown(&self) -> bool {
        self.forwarding.is_visible()
    }

    pub fn forward_titles(&self) -> Vec<String> {
        let forwards = self.forwards.borrow();
        forwards
            .iter()
            .map(|(_, row, _)| row.title().to_string())
            .collect()
    }

    /// Whether the lists of the SSH gateway and of the jump hosts are set
    /// to be shown, whether or not their tab is.
    pub fn network_rows(&self) -> (bool, bool) {
        (
            self.gateway.root.get_visible(),
            self.jumps.root.get_visible(),
        )
    }

    pub fn jump_list(&self) -> &Rc<StationList> {
        &self.jumps
    }

    pub fn gateway_list(&self) -> &Rc<StationList> {
        &self.gateway
    }

    pub fn can_save(&self) -> bool {
        self.save.is_sensitive()
    }

    pub fn can_close(&self) -> bool {
        self.dialog.can_close()
    }

    pub fn press_save(&self) {
        self.save.emit_clicked();
    }

    pub fn error_text(&self) -> Option<String> {
        self.error
            .get_visible()
            .then(|| self.error.label().to_string())
    }

    pub fn question(&self) -> Option<adw::AlertDialog> {
        self.confirm.upgrade()
    }

    /// What the note on a host of ~/.ssh/config says, if it is shown.
    pub fn config_note_text(&self) -> Option<String> {
        self.config_note
            .is_visible()
            .then(|| self.config_note.label().to_string())
    }

    /// Whether the dialog was saved and closed.
    pub fn saved(&self) -> bool {
        self.on_saved.borrow().is_none()
    }

    pub fn name_editable(&self) -> bool {
        self.name.is_editable()
    }

    pub fn host_editable(&self) -> bool {
        self.host.is_editable()
    }

    pub fn clipboard_shown(&self) -> bool {
        self.clipboard.get_visible()
    }

    pub fn sign_out_shown(&self) -> bool {
        self.sign_out.get_visible()
    }

    /// The labels of the text and choice fields that are shown, in a fixed
    /// order: name, host, port, user, domain, folder, the serial line, then
    /// key file, jump host, keepalive and command.
    pub fn rows_shown(&self) -> Vec<String> {
        let entries = self.entries();
        let combos = self.serial_rows();
        let widget = |w: &gtk::Widget| w.clone();
        let fields = entries[1..7]
            .iter()
            .map(|e| widget(e.upcast_ref()))
            .chain([widget(entries[0].upcast_ref())])
            .chain(combos.iter().map(|c| widget(c.upcast_ref())))
            .chain(entries[7..].iter().map(|e| widget(e.upcast_ref())));
        // Shown where the field and everything around it is.
        let visible = |field: &gtk::Widget| {
            let mut at = Some(field.clone());
            while let Some(widget) = at {
                if !widget.is_visible() {
                    return false;
                }
                at = widget.parent();
            }
            true
        };
        let labels = self.labels.borrow();
        let text = |field: &gtk::Widget| {
            let (_, label) = labels.iter().find(|(f, _)| f == field)?;
            let text = match label.downcast_ref::<gtk::CheckButton>() {
                Some(check) => check.label().map(|l| l.to_string()),
                None => label
                    .downcast_ref::<gtk::Label>()
                    .map(|l| l.label().to_string()),
            };
            text.map(|t| t.replace('_', ""))
        };
        fields
            .filter(visible)
            .map(|field| text(&field).unwrap_or_else(|| "<no label>".to_owned()))
            .collect()
    }

    /// Ticks "Specify user" and types the user, as one does; `None` takes
    /// the tick away and leaves the text.
    pub fn type_user(&self, user: Option<&str>) {
        self.specify_user.set_active(user.is_some());
        if let Some(user) = user {
            self.user.set_text(user);
        }
    }

    /// Whether the host field is marked, and where each field of the tab in
    /// front is: its label, column and line.
    pub fn layout(&self) -> (bool, Vec<(String, i32, i32)>) {
        let marked = self.host.has_css_class("error");
        let front = self.pages.visible_child_name().unwrap_or_default();
        let index = [ADVANCED, TERMINAL, NETWORK, BOOKMARK]
            .iter()
            .position(|name| *name == front.as_str());
        let forms = self.forms.borrow();
        let fields = index
            .and_then(|index| forms.get(index))
            .map(|form| {
                form.shown()
                    .into_iter()
                    .filter_map(|(text, field)| {
                        let (column, row) = form.position(&field)?;
                        Some((text.replace('_', ""), column, row))
                    })
                    .collect()
            })
            .unwrap_or_default();
        (marked, fields)
    }

    /// The width of the dialog, and the order of its buttons.
    pub fn width_and_buttons(&self) -> (i32, Vec<String>) {
        let width = self.dialog.child().map_or(0, |child| child.width());
        let mut texts = Vec::new();
        let mut at = self.save.parent().and_then(|row| row.first_child());
        while let Some(button) = at {
            if let Some(text) = button.downcast_ref::<gtk::Button>().and_then(widgets::text) {
                texts.push(text);
            }
            at = button.next_sibling();
        }
        (width, texts)
    }

    /// Whether the buttons to choose a key file and a folder for recordings
    /// can take the focus, as the keyboard needs.
    pub fn choosers_focusable(&self) -> bool {
        [&self.key_choose, &self.record_choose]
            .iter()
            .all(|button| button.is_focusable() && button.can_focus() && button.is_sensitive())
    }

    /// Alt+U: the mnemonic of "Specify user". Whether the field of the user
    /// has the focus then.
    pub fn press_specify_user_key(&self) -> bool {
        self.specify_user.mnemonic_activate(false);
        self.has_focus(self.user.upcast_ref())
    }

    /// Whether the focus is in a field: an entry gives it to its text inside.
    fn has_focus(&self, field: &gtk::Widget) -> bool {
        let focus = self.dialog.focus();
        focus.is_some_and(|focus| focus == *field || focus.is_ancestor(field))
    }

    /// Whether the line of the host is shown, and the widget with the focus
    /// is the device field.
    pub fn serial_state(&self) -> (bool, bool) {
        let device = self.has_focus(self.device.upcast_ref());
        let line = self.basic_lines.visible_child_name();
        (line.as_deref() == Some(HOST_LINE), device)
    }

    /// Heights: of the tabs, of a field, and of the room kept for the
    /// lines of the basic settings.
    pub fn heights(&self) -> (i32, i32, i32) {
        let height = |widget: &gtk::Widget| widget.measure(gtk::Orientation::Vertical, -1).1;
        let tabs = self.pages.prev_sibling().map_or(0, |tabs| height(&tabs));
        let field = height(self.name.upcast_ref());
        (tabs, field, self.basic_lines.size_request().1)
    }

    pub fn heading(&self) -> String {
        self.basic_heading.label().to_string()
    }

    pub fn domain_shown(&self) -> bool {
        self.domain.get_visible()
    }

    pub fn close(&self) {
        self.dialog.force_close();
    }

    /// The names of the tabs that the chosen kind shows.
    pub fn tab_names(&self) -> Vec<String> {
        let pages = self.pages.pages();
        (0..pages.n_items())
            .filter_map(|n| pages.item(n).and_downcast::<adw::ViewStackPage>())
            .filter(|page| page.is_visible())
            .filter_map(|page| page.name().map(String::from))
            .collect()
    }

    pub fn open_tab(&self, name: &str) {
        self.pages.set_visible_child_name(name);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_chosen_folder_is_written_below_home() {
        use std::path::Path;
        let home = Path::new("/home/me");
        let text = |path: &str| super::folder_text(Path::new(path), home);
        assert_eq!(text("/home/me/logs/a b").as_deref(), Some("~/logs/a b"));
        assert_eq!(text("/home/me").as_deref(), Some("/home/me"));
        assert_eq!(text("/home/meier").as_deref(), Some("/home/meier"));
        assert_eq!(text("/var/log").as_deref(), Some("/var/log"));
    }

    #[test]
    fn a_chosen_key_file_is_meant_literally() {
        assert_eq!(super::key_path("/home/me/50%/id"), "/home/me/50%%/id");
    }

    #[test]
    fn values_are_not_filled_in_again() {
        let values = [("{a}", "x{b}\u{e4}"), ("{b}", "y")];
        assert_eq!(
            super::fill("{a} {b} {c} \u{fc}", &values),
            "x{b}\u{e4} y {c} \u{fc}"
        );
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! The title bar with the window buttons, and below it the toolbar: one
//! button per function with a colored symbol and its text, large (symbol
//! above the text) or compact (beside it). See DESIGN.md, "Layout".

use adw::prelude::*;
use std::collections::BTreeMap;

use gtk::{gdk, gio, glib};

use crate::i18n::gettext;
use crate::settings::Toolbar as Size;

/// The pixels of a symbol in the large and in the compact toolbar.
const LARGE: i32 = 32;
const COMPACT: i32 = 16;

/// The key for the documentation; it is not a shortcut of the application.
pub const HELP_KEY: &str = "F1";

/// The keyboard shortcuts of the window: action, keys, and what they do.
/// The same table sets them and lists them under "Help".
pub fn shortcuts() -> Vec<(&'static str, &'static str, String)> {
    vec![
        ("win.documentation", HELP_KEY, gettext("Documentation")),
        // Without Shift, as in other programs; no terminal program uses it.
        ("win.preferences", "<Ctrl>comma", gettext("Settings")),
        (
            "win.new-tab",
            "<Ctrl><Shift>t",
            gettext("New local terminal"),
        ),
        ("win.close-tab", "<Ctrl><Shift>w", gettext("Close tab")),
        ("win.copy", "<Ctrl><Shift>c", gettext("Copy")),
        ("win.paste", "<Ctrl><Shift>v", gettext("Paste")),
        (
            "win.find",
            "<Ctrl><Shift>f",
            gettext("Find in the terminal"),
        ),
        (
            "win.next-tab",
            "<Ctrl><Shift>Page_Down",
            gettext("Next tab"),
        ),
        (
            "win.previous-tab",
            "<Ctrl><Shift>Page_Up",
            gettext("Previous tab"),
        ),
        (
            "win.quick-connect",
            "<Ctrl><Shift>l",
            gettext("Quick connect"),
        ),
        (
            "win.other-pane",
            "<Ctrl><Shift>o",
            gettext("Next pane of a split tab"),
        ),
        (
            "win.focus-tabs",
            "<Ctrl><Shift>F6",
            gettext("Go to the tabs"),
        ),
        (
            "win.toggle-sidebar",
            "<Ctrl><Shift>b",
            gettext("Hide or show the sidebar"),
        ),
        (
            "win.reload-sessions",
            "<Ctrl><Shift>r",
            gettext("Read sessions and settings again"),
        ),
        // GitHub issue 24.
        (
            "win.split::horizontal",
            "<Ctrl><Shift>e",
            gettext("Split side by side"),
        ),
        (
            "win.split::vertical",
            "<Ctrl><Shift>d",
            gettext("Split one above the other"),
        ),
        // GitHub issue 42.
        (
            "win.split-same::horizontal",
            "<Ctrl><Alt><Shift>e",
            gettext("Same session again, side by side"),
        ),
        (
            "win.split-same::vertical",
            "<Ctrl><Alt><Shift>d",
            gettext("Same session again, one above the other"),
        ),
    ]
}

/// The name of a shortcut in [shortcuts] of settings.toml: its action
/// without "win.", and "split-horizontal" for "win.split::horizontal".
pub fn shortcut_name(action: &str) -> String {
    action.trim_start_matches("win.").replace("::", "-")
}

/// Whether the keys of [shortcuts] can be used: "" or a combination that
/// GTK reads, such as "<Ctrl>t".
fn usable_keys(keys: &str) -> bool {
    keys.is_empty() || gtk::accelerator_parse(keys).is_some()
}

/// What in [shortcuts] of settings.toml cannot be used: a name that is no
/// shortcut, or keys GTK cannot read. F1 is no shortcut of the application
/// and cannot be changed.
pub fn shortcut_problems(own: &BTreeMap<String, String>) -> Vec<String> {
    let names: Vec<String> = shortcuts()
        .iter()
        .filter(|(_, keys, _)| *keys != HELP_KEY)
        .map(|(action, _, _)| shortcut_name(action))
        .collect();
    let mut problems = Vec::new();
    for (name, keys) in own {
        if !names.contains(name) {
            let text = gettext("\"{name}\" in [shortcuts] is no shortcut of Lotse");
            problems.push(text.replace("{name}", name));
        } else if !usable_keys(keys) {
            let text = gettext(
                "\"{keys}\" for \"{name}\" in [shortcuts] are no keys, such as \"<Ctrl>t\"",
            );
            problems.push(text.replace("{keys}", keys).replace("{name}", name));
        }
    }
    problems
}

/// Sets the keys of the shortcuts of the application: those of [shortcuts]
/// in settings.toml where they can be used, else the defaults (GitHub issue
/// 20). Keys without Shift are taken before a terminal or RDP sees them.
pub fn apply_shortcuts(app: &impl IsA<gtk::Application>, own: &BTreeMap<String, String>) {
    for (action, default, _) in shortcuts() {
        // F1 is a shortcut of each window, see `MainWindow::setup_actions`.
        if default == HELP_KEY {
            continue;
        }
        let keys = own
            .get(&shortcut_name(action))
            .map(String::as_str)
            .filter(|keys| usable_keys(keys))
            .unwrap_or(default);
        let keys: &[&str] = if keys.is_empty() { &[] } else { &[keys] };
        app.set_accels_for_action(action, keys);
    }
}

/// A shortcut that can be changed, as it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    /// Its name in [shortcuts] of settings.toml.
    pub name: String,
    /// What it does.
    pub text: String,
    pub default: String,
    /// The keys in use: the user's, or the default; "" for none.
    pub keys: String,
}

/// Every shortcut that settings.toml and the settings window can change.
pub fn changeable(own: &BTreeMap<String, String>) -> Vec<Shortcut> {
    shortcuts()
        .into_iter()
        .filter(|(_, keys, _)| *keys != HELP_KEY)
        .map(|(action, default, text)| {
            let name = shortcut_name(action);
            let keys = own
                .get(&name)
                .filter(|keys| usable_keys(keys))
                .cloned()
                .unwrap_or_else(|| default.to_owned());
            Shortcut {
                name,
                text,
                default: default.to_owned(),
                keys,
            }
        })
        .collect()
}

/// Whether two descriptions are the same keys ("<Ctrl><Shift>t" and
/// "<Shift><Control>t" are).
pub fn same_keys(a: &str, b: &str) -> bool {
    match (gtk::accelerator_parse(a), gtk::accelerator_parse(b)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// Why these keys cannot be given to the shortcut `name`, if they cannot:
/// without Ctrl, Alt or Super, typing would no longer reach the tab, and
/// keys that another shortcut (or F1) has would do two things.
pub fn keys_problem(own: &BTreeMap<String, String>, name: &str, keys: &str) -> Option<String> {
    if keys.is_empty() {
        return None;
    }
    let Some((_, mods)) = gtk::accelerator_parse(keys) else {
        return Some(gettext("These are no keys of a shortcut."));
    };
    let wanted = gdk::ModifierType::CONTROL_MASK
        | gdk::ModifierType::ALT_MASK
        | gdk::ModifierType::SUPER_MASK;
    if !mods.intersects(wanted) {
        return Some(gettext(
            "Use Ctrl, Alt or Super with them, so that typing still reaches the tab.",
        ));
    }
    if same_keys(keys, HELP_KEY) {
        return Some(gettext("F1 opens the documentation."));
    }
    let other = changeable(own)
        .into_iter()
        .find(|s| s.name != name && same_keys(&s.keys, keys));
    other
        .map(|other| gettext("These keys are for “{what}” already.").replace("{what}", &other.text))
}

/// One button: its content, which turns with the size.
struct Item {
    content: gtk::Box,
    image: gtk::Image,
}

pub struct Toolbar {
    root: gtk::Box,
    items: Vec<Item>,
    /// Makes the large buttons as wide as the widest one.
    widths: gtk::SizeGroup,
    /// Only for SSH tabs.
    pub tunnel: gtk::Button,
    /// The toggle buttons; only to look at them, their actions do the work.
    #[cfg_attr(not(test), allow(dead_code))]
    pub split: gtk::ToggleButton,
    #[cfg_attr(not(test), allow(dead_code))]
    pub multi: gtk::ToggleButton,
}

impl Toolbar {
    pub fn new() -> Self {
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        root.add_css_class("main-toolbar");
        let mut items = Vec::new();
        let mut content = |icon: &str, color: &str, text: &str| {
            let image = gtk::Image::builder()
                .icon_name(icon)
                .pixel_size(LARGE)
                .css_classes(["tool-symbol", color])
                .build();
            let content = gtk::Box::new(gtk::Orientation::Vertical, 2);
            content.set_halign(gtk::Align::Center);
            content.append(&image);
            content.append(&gtk::Label::new(Some(text)));
            items.push(Item {
                content: content.clone(),
                image,
            });
            content
        };
        let button = |child: &gtk::Box, action: &str| {
            gtk::Button::builder()
                .child(child)
                .action_name(action)
                .css_classes(["flat", "tool"])
                .build()
        };
        let menu = |child: &gtk::Box, model: &gio::Menu| {
            gtk::MenuButton::builder()
                .child(child)
                .menu_model(model)
                .css_classes(["flat", "tool"])
                .build()
        };
        let toggle = |child: &gtk::Box, action: &str| {
            gtk::ToggleButton::builder()
                .child(child)
                .action_name(action)
                .css_classes(["flat", "tool"])
                .build()
        };

        let session = button(
            &content(
                crate::icons::TOOL_SESSION,
                "tool-session",
                &gettext("Session"),
            ),
            "win.new-session",
        );
        session.set_tooltip_text(Some(&gettext("New session")));
        root.append(&session);
        root.append(&menu(
            &content(crate::icons::TOOL_TOOLS, "tool-tools", &gettext("Tools")),
            &tools_menu(),
        ));
        root.append(&menu(
            &content(crate::icons::TOOL_VIEW, "tool-view", &gettext("View")),
            &view_menu(),
        ));
        let split = toggle(
            &content(crate::icons::TOOL_SPLIT, "tool-split", &gettext("Split")),
            "win.split-shown",
        );
        split.set_tooltip_text(Some(&gettext("Split the tab, up to four panes")));
        root.append(&split);
        let multi = toggle(
            &content(
                crate::icons::TOOL_MULTIEXEC,
                "tool-multi",
                &gettext("MultiExec"),
            ),
            "win.multi-exec-on",
        );
        multi.set_tooltip_text(Some(&gettext("Send input to several terminals")));
        root.append(&multi);
        let tunnel = button(
            &content(
                crate::icons::TOOL_TUNNELING,
                "tool-tunnel",
                &gettext("Tunneling"),
            ),
            "win.tunnel",
        );
        root.append(&tunnel);
        // A window, not a menu: the settings need room (decision 405).
        let settings = button(
            &content(
                crate::icons::TOOL_SETTINGS,
                "tool-settings",
                &gettext("Settings"),
            ),
            "win.preferences",
        );
        settings.set_tooltip_text(Some(&gettext("Settings (Ctrl+Comma)")));
        root.append(&settings);
        let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        root.append(&spacer);
        root.append(&menu(
            &content(crate::icons::TOOL_HELP, "tool-help", &gettext("Help")),
            &help_menu(),
        ));
        let widths = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        let mut child = root.first_child();
        while let Some(widget) = child {
            if widget.has_css_class("tool") {
                widths.add_widget(&widget);
            }
            child = widget.next_sibling();
        }
        let this = Self {
            root,
            items,
            widths,
            tunnel,
            split,
            multi,
        };
        this.set_size(Size::default());
        this
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn set_size(&self, size: Size) {
        let large = size == Size::Large;
        for item in &self.items {
            item.content.set_orientation(if large {
                gtk::Orientation::Vertical
            } else {
                gtk::Orientation::Horizontal
            });
            item.content.set_spacing(if large { 2 } else { 6 });
            item.image
                .set_pixel_size(if large { LARGE } else { COMPACT });
        }
        let (on, off) = if large {
            ("large", "compact")
        } else {
            ("compact", "large")
        };
        self.widths.set_mode(if large {
            gtk::SizeGroupMode::Horizontal
        } else {
            gtk::SizeGroupMode::None
        });
        self.root.remove_css_class(off);
        self.root.add_css_class(on);
    }

    /// The size the toolbar is drawn in, as the setting names it.
    #[cfg(test)]
    pub fn size(&self) -> Size {
        if self.root.has_css_class("compact") {
            Size::Compact
        } else {
            Size::Large
        }
    }

    /// The texts of the buttons, from left to right.
    #[cfg(test)]
    pub fn texts(&self) -> Vec<String> {
        let label = |item: &Item| {
            item.content
                .last_child()
                .and_downcast::<gtk::Label>()
                .map(|l| l.label().to_string())
                .unwrap_or_default()
        };
        self.items.iter().map(label).collect()
    }

    /// Width and height of each button, with its padding and border
    /// (`width()` leaves those out, and a menu button has them inside).
    #[cfg(test)]
    pub fn button_sizes(&self) -> Vec<(i32, i32)> {
        let mut sizes = Vec::new();
        let mut child = self.root.first_child();
        while let Some(widget) = child {
            if widget.has_css_class("tool") {
                sizes.push(outer_size(&widget, &self.root));
            }
            child = widget.next_sibling();
        }
        sizes
    }

    /// The pixels of each symbol, and whether it is above its text.
    #[cfg(test)]
    pub fn symbols(&self) -> Vec<(i32, bool)> {
        let shape = |item: &Item| {
            let above = item.content.orientation() == gtk::Orientation::Vertical;
            (item.image.pixel_size(), above)
        };
        self.items.iter().map(shape).collect()
    }
}

fn tools_menu() -> gio::Menu {
    let tools = gio::Menu::new();
    let selected = gio::Menu::new();
    selected.append(
        Some(&gettext("Ping the Selected Session")),
        Some("win.ping-selected"),
    );
    selected.append(
        Some(&gettext("Check the Port of the Selected Session")),
        Some("win.check-port-selected"),
    );
    selected.append(
        Some(&gettext("Open All Sessions of the Selected Folder")),
        Some("win.open-folder-selected"),
    );
    selected.append(
        Some(&gettext("Symbol of the Selected Folder…")),
        Some("win.folder-symbol-selected"),
    );
    tools.append_section(None, &selected);
    let terminal = gio::Menu::new();
    terminal.append(Some(&gettext("Find…")), Some("win.find"));
    terminal.append(
        Some(&gettext("Record the Output / Stop")),
        Some("win.record"),
    );
    terminal.append(
        Some(&gettext("MultiExec: Send Input to Several Terminals…")),
        Some("win.multi-exec"),
    );
    tools.append_section(None, &terminal);
    let keys = gio::Menu::new();
    keys.append(Some(&gettext("Generate SSH Key…")), Some("win.ssh-keygen"));
    tools.append_section(None, &keys);
    let exchange = gio::Menu::new();
    exchange.append(
        Some(&gettext("Import from MobaXterm…")),
        Some("win.import-mobaxterm"),
    );
    exchange.append(
        Some(&gettext("Import Sessions…")),
        Some("win.import-sessions"),
    );
    exchange.append(
        Some(&gettext("Export Sessions…")),
        Some("win.export-sessions"),
    );
    tools.append_section(None, &exchange);
    let reload = gio::Menu::new();
    reload.append(
        Some(&gettext("Read Sessions and Settings Again")),
        Some("win.reload-sessions"),
    );
    tools.append_section(None, &reload);
    tools
}

fn view_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    let sidebar = gio::Menu::new();
    sidebar.append(Some(&gettext("Sidebar")), Some("win.sidebar-shown"));
    sidebar.append(Some(&gettext("Sidebar Tabs")), Some("win.show-rail"));
    sidebar.append(
        Some(&gettext("Quick Connect Field")),
        Some("win.show-quick-connect"),
    );
    menu.append_section(None, &sidebar);
    let panes = gio::Menu::new();
    for (name, text) in [
        ("horizontal", gettext("Side by side")),
        ("vertical", gettext("One above the other")),
        ("none", gettext("Single view")),
    ] {
        panes.append(Some(&text), Some(&format!("win.split::{name}")));
    }
    // The tab beside itself: its session once more (GitHub issue 42).
    let same = gio::Menu::new();
    for (name, text) in [
        ("horizontal", gettext("Same session side by side")),
        ("vertical", gettext("Same session one above the other")),
    ] {
        same.append(Some(&text), Some(&format!("win.split-same::{name}")));
    }
    panes.append_section(None, &same);
    menu.append_section(Some(&gettext("Split")), &panes);
    // The look itself is in the settings window (Ctrl+Comma).
    let more = gio::Menu::new();
    more.append(
        Some(&gettext("Appearance Settings…")),
        Some("win.appearance-settings"),
    );
    menu.append_section(None, &more);
    menu
}

fn help_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append(Some(&gettext("Documentation")), Some("win.documentation"));
    menu.append(Some(&gettext("Keyboard Shortcuts")), Some("win.shortcuts"));
    menu.append(Some(&gettext("What's New")), Some("win.whats-new"));
    menu.append(Some(&gettext("About Lotse")), Some("win.about"));
    menu
}

/// The title bar: window buttons at both ends, which follow the button
/// layout of the desktop unless the user wants all three, and the name.
pub fn title_bar() -> (gtk::WindowHandle, [gtk::WindowControls; 2]) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    row.add_css_class("title-row");
    let controls = [gtk::PackType::Start, gtk::PackType::End].map(gtk::WindowControls::new);
    row.append(&controls[0]);
    row.append(
        &gtk::Image::builder()
            .icon_name(crate::icons::SERVER)
            .css_classes(["app-icon"])
            .margin_start(4)
            .build(),
    );
    row.append(
        &gtk::Label::builder()
            .label("Lotse")
            .css_classes(["app-name"])
            .build(),
    );
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    row.append(&spacer);
    row.append(&controls[1]);
    (gtk::WindowHandle::builder().child(&row).build(), controls)
}

/// A button layout of the desktop ("menu:minimize,maximize,close") without
/// the window icon, "icon" or "menu": the title bar shows the icon of Lotse
/// itself beside its name.
pub fn without_window_icon(layout: &str) -> String {
    layout
        .split(':')
        .map(|side| {
            side.split(',')
                .filter(|name| !matches!(name.trim(), "icon" | "menu"))
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join(":")
}

/// The shortcuts that settings.toml can change, by their name, with the
/// keys they have by default.
fn changeable_shortcuts() -> Vec<(String, String)> {
    shortcuts()
        .into_iter()
        .filter(|(_, keys, _)| *keys != HELP_KEY)
        .map(|(action, keys, _)| (shortcut_name(action), keys.to_owned()))
        .collect()
}

/// Opens settings.toml, with a table [shortcuts] of comments added where it
/// has none; off the main thread.
pub(crate) fn open_settings(button: &gtk::Button) {
    let window = button.root().and_downcast::<gtk::Window>();
    let config = crate::platform::paths().config();
    let defaults = changeable_shortcuts();
    glib::spawn_future_local(async move {
        let made = gio::spawn_blocking(move || crate::settings::with_shortcuts(&config, &defaults));
        match made.await {
            Ok(Ok(path)) => open_file(window, path),
            Ok(Err(reason)) => not_opened(window.as_ref(), &reason),
            Err(_) => not_opened(window.as_ref(), &gettext("internal error")),
        }
    });
}

/// In the tests no program is started; the file is kept.
#[cfg(test)]
pub(crate) fn open_file(_window: Option<gtk::Window>, path: std::path::PathBuf) {
    tests::OPENED_FILES.with_borrow_mut(|opened| opened.push(path));
}

/// Windows has no program for .toml files as a rule: Notepad opens it.
#[cfg(all(windows, not(test)))]
pub(crate) fn open_file(window: Option<gtk::Window>, path: std::path::PathBuf) {
    glib::spawn_future_local(async move {
        let reason = match gio::spawn_blocking(move || crate::platform::open_as_text(&path)).await {
            Ok(Ok(())) => return,
            Ok(Err(reason)) => reason,
            Err(_) => gettext("internal error"),
        };
        not_opened(window.as_ref(), &reason);
    });
}

/// The program for text files of the desktop opens it.
#[cfg(all(not(windows), not(test)))]
pub(crate) fn open_file(window: Option<gtk::Window>, path: std::path::PathBuf) {
    let launcher = gtk::FileLauncher::new(Some(&gio::File::for_path(&path)));
    let parent = window.clone();
    launcher.launch(
        window.as_ref(),
        gio::Cancellable::NONE,
        move |done| match done {
            Err(error) if !error.matches(gtk::DialogError::Dismissed) => {
                let reason = format!("{}: {}", path.display(), error.message());
                not_opened(parent.as_ref(), &reason);
            }
            _ => {}
        },
    );
}

#[cfg_attr(test, allow(dead_code))]
fn not_opened(parent: Option<&gtk::Window>, reason: &str) {
    let dialog = adw::AlertDialog::builder()
        .heading(gettext("The File Could Not Be Opened"))
        .body(reason)
        .body_use_markup(false)
        .build();
    dialog.add_response("close", &gettext("_Close"));
    dialog.present(parent);
}

/// The keyboard shortcuts in a dialog, two columns: keys and what they do.
pub fn shortcuts_dialog() -> adw::Dialog {
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    // The keys in use, which settings.toml may have changed.
    let app = gio::Application::default().and_downcast::<gtk::Application>();
    for (action, keys, text) in shortcuts() {
        // The name for [shortcuts] in settings.toml, below what it does
        // (GitHub issue 33); F1 cannot be changed.
        let name = (keys != HELP_KEY).then(|| shortcut_name(action));
        let keys = match &app {
            Some(app) if keys != HELP_KEY => app.accels_for_action(action).first().cloned(),
            _ => Some(keys.into()),
        };
        let shown = match keys {
            Some(keys) => gtk::accelerator_parse(&keys)
                .map(|(key, mods)| gtk::accelerator_get_label(key, mods).to_string())
                .unwrap_or_else(|| keys.to_string()),
            None => gettext("None"),
        };
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        line.set_margin_start(12);
        line.set_margin_end(12);
        line.set_margin_top(6);
        line.set_margin_bottom(6);
        let what = gtk::Box::new(gtk::Orientation::Vertical, 2);
        what.set_hexpand(true);
        what.append(&gtk::Label::builder().label(text).xalign(0.0).build());
        if let Some(name) = name {
            what.append(
                &gtk::Label::builder()
                    .label(name)
                    .xalign(0.0)
                    .selectable(true)
                    .css_classes(["caption", "dim-label", "monospace"])
                    .build(),
            );
        }
        line.append(&what);
        line.append(
            &gtk::Label::builder()
                .label(shown)
                .css_classes(["keys", "dim-label"])
                .build(),
        );
        list.append(
            &gtk::ListBoxRow::builder()
                .activatable(false)
                .child(&line)
                .build(),
        );
    }
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.set_margin_top(12);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);
    let intro = crate::help::intro(&gettext(
        "The keys of the window, all with Ctrl+Shift but F1 and Ctrl+Comma, so that Ctrl and a key stay with the program in a tab. The settings can change them, and so can [shortcuts] in settings.toml, by the names below. In a terminal, RDP or VNC tab, F1 goes to the program there.",
    ));
    intro.set_margin_bottom(12);
    content.append(&intro);
    content.append(&list);
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    buttons.set_margin_top(12);
    // The page of the settings with the keys (decision 410).
    let change = gtk::Button::builder()
        .label(gettext("_Change in the Settings…"))
        .use_underline(true)
        .action_name("win.shortcut-settings")
        .build();
    buttons.append(&change);
    // The file, with every shortcut in it to change (GitHub issue 33).
    let open = gtk::Button::builder()
        .label(gettext("_Change in settings.toml…"))
        .use_underline(true)
        .tooltip_text(gettext(
            "Opens settings.toml with every shortcut in it as a comment, by its name and with its keys",
        ))
        .build();
    open.connect_clicked(open_settings);
    buttons.append(&open);
    content.append(&buttons);
    let header = adw::HeaderBar::new();
    header.pack_end(&crate::help::button(crate::help::SHORTCUTS));
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&content)
            .build(),
    ));
    let dialog = adw::Dialog::builder()
        .title(gettext("Keyboard Shortcuts"))
        .content_width(460)
        .child(&view)
        .build();
    crate::widgets::close_beside(&dialog);
    // The settings take its place.
    let weak = dialog.downgrade();
    change.connect_clicked(move |_| {
        if let Some(dialog) = weak.upgrade() {
            dialog.close();
        }
    });
    dialog
}

pub fn about_dialog() -> adw::AboutDialog {
    let dialog = adw::AboutDialog::builder()
        .application_name("Lotse")
        .application_icon(crate::APP_ID)
        .version(env!("CARGO_PKG_VERSION"))
        .comments(gettext(
            "Remote client for SSH with a file browser, SFTP, FTP, RDP, VNC, telnet and serial lines",
        ))
        .license_type(gtk::License::Gpl30)
        .build();
    crate::widgets::close_beside(&dialog);
    dialog
}

/// Used by the tests and by nothing else: the menus, to check their actions.
#[cfg(test)]
pub fn menus() -> Vec<gio::Menu> {
    vec![tools_menu(), view_menu(), help_menu()]
}

/// The size a widget takes in its parent, frame included.
#[cfg(test)]
pub fn outer_size(widget: &gtk::Widget, parent: &impl IsA<gtk::Widget>) -> (i32, i32) {
    widget
        .compute_bounds(parent)
        .map(|b| (b.width().round() as i32, b.height().round() as i32))
        .unwrap_or_default()
}

#[cfg(test)]
pub mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use super::without_window_icon;

    thread_local! {
        /// The files that would have been opened.
        pub static OPENED_FILES: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    }

    /// Windows says "menu", KDE Plasma "icon": either is the window icon,
    /// which the title bar has already (GitHub issue 26).
    #[test]
    fn the_window_icon_is_left_out_of_the_buttons() {
        for (desktop, ours) in [
            ("menu:minimize,maximize,close", ":minimize,maximize,close"),
            ("icon:minimize,maximize,close", ":minimize,maximize,close"),
            ("appmenu:close", "appmenu:close"),
            ("close,maximize,minimize:menu", "close,maximize,minimize:"),
            (":close", ":close"),
        ] {
            assert_eq!(without_window_icon(desktop), ours, "{desktop}");
        }
    }
}

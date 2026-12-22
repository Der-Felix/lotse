// SPDX-License-Identifier: GPL-3.0-or-later
//! The names of Lotse's own symbols, which build.rs compiles into the program
//! (data/icons/lotse). No symbol of the interface depends on the icon theme
//! of the desktop: every name here starts with the application ID, which no
//! theme has, so the drawing is always Lotse's own.
//!
//! Names ending in `-symbolic` are drawn in one color, and GTK paints them in
//! the color of the text; they are for the small controls. The others keep
//! their colors: the toolbar, the kinds of session, the toolbar of the file
//! browser, folders and files.
//!
//! Folders and files ask the icon theme first, for the look of the desktop,
//! and fall back to the drawings here (see `folder` and `file_type`).

use std::cell::RefCell;
use std::collections::HashMap;

use gtk::gio;
use gtk::prelude::*;

macro_rules! own {
    ($name:literal) => {
        concat!("io.github.der_felix.lotse.", $name)
    };
}

// One color, in the color of the text.
pub const APPLICATIONS_UTILITIES: &str = own!("applications-utilities-symbolic");
pub const AVATAR: &str = own!("avatar-default-symbolic");
pub const COMPUTER: &str = own!("computer-symbolic");
pub const PASSWORD: &str = own!("dialog-password-symbolic");
pub const WARNING: &str = own!("dialog-warning-symbolic");
pub const DOCUMENT_NEW: &str = own!("document-new-symbolic");
pub const RECENT: &str = own!("document-open-recent-symbolic");
pub const SAVE: &str = own!("document-save-symbolic");
pub const COPY: &str = own!("edit-copy-symbolic");
pub const FIND: &str = own!("edit-find-symbolic");
pub const UNDO: &str = own!("edit-undo-symbolic");
pub const FOLDER_SYMBOLIC: &str = own!("folder-symbolic");
pub const FOLDER_DOWNLOAD: &str = own!("folder-download-symbolic");
pub const FOLDER_NEW: &str = own!("folder-new-symbolic");
pub const FOLDER_OPEN: &str = own!("folder-open-symbolic");
pub const FOLDER_REMOTE: &str = own!("folder-remote-symbolic");
pub const GO_UP: &str = own!("go-up-symbolic");
pub const GO_DOWN: &str = own!("go-down-symbolic");
pub const GO_NEXT: &str = own!("go-next-symbolic");
pub const GO_PREVIOUS: &str = own!("go-previous-symbolic");
pub const HOME: &str = own!("go-home-symbolic");
/// A note that explains: a ring with an i.
pub const INFO: &str = own!("help-about-symbolic");
/// The documentation: a ring with a question mark.
pub const HELP: &str = own!("help-browser-symbolic");
pub const KEYBOARD: &str = own!("input-keyboard-symbolic");
pub const ADD: &str = own!("list-add-symbolic");
pub const REMOVE: &str = own!("list-remove-symbolic");
pub const START: &str = own!("media-playback-start-symbolic");
pub const STOP: &str = own!("media-playback-stop-symbolic");
pub const RECORD: &str = own!("media-record-symbolic");
pub const OFFLINE: &str = own!("network-offline-symbolic");
pub const SERVER: &str = own!("network-server-symbolic");
pub const TRANSMIT_RECEIVE: &str = own!("network-transmit-receive-symbolic");
pub const WIRED: &str = own!("network-wired-symbolic");
pub const WIRELESS: &str = own!("network-wireless-symbolic");
pub const WORKGROUP: &str = own!("network-workgroup-symbolic");
pub const STARRED: &str = own!("starred-symbolic");
pub const NON_STARRED: &str = own!("non-starred-symbolic");
pub const CHECK: &str = own!("object-select-symbolic");
pub const PAN_DOWN: &str = own!("pan-down-symbolic");
pub const PAN_UP: &str = own!("pan-up-symbolic");
pub const SLIDERS: &str = own!("preferences-other-symbolic");
pub const CANCEL: &str = own!("process-stop-symbolic");
pub const SEND: &str = own!("send-to-symbolic");
pub const LOCK: &str = own!("system-lock-screen-symbolic");
pub const TEXT: &str = own!("text-x-generic-symbolic");
pub const BOOKMARK: &str = own!("user-bookmarks-symbolic");
pub const TERMINAL: &str = own!("utilities-terminal-symbolic");
pub const FULLSCREEN: &str = own!("view-fullscreen-symbolic");
pub const REFRESH: &str = own!("view-refresh-symbolic");
pub const CLOSE: &str = own!("window-close-symbolic");
pub const ZOOM_FIT: &str = own!("zoom-fit-best-symbolic");
pub const SIDEBAR_HIDE: &str = own!("sidebar-hide-symbolic");
pub const SIDEBAR_SHOW: &str = own!("sidebar-show-symbolic");

// In colors: the toolbar.
pub const TOOL_SESSION: &str = own!("tool-session");
pub const TOOL_TOOLS: &str = own!("tool-tools");
pub const TOOL_VIEW: &str = own!("tool-view");
pub const TOOL_SPLIT: &str = own!("tool-split");
pub const TOOL_MULTIEXEC: &str = own!("tool-multiexec");
pub const TOOL_TUNNELING: &str = own!("tool-tunneling");
pub const TOOL_SETTINGS: &str = own!("tool-settings");
pub const TOOL_HELP: &str = own!("tool-help");

// In colors: the toolbar of the file browser.
pub const FILES_UP: &str = own!("files-up");
pub const FILES_DOWNLOAD: &str = own!("files-download");
pub const FILES_UPLOAD: &str = own!("files-upload");
pub const FILES_REFRESH: &str = own!("files-refresh");
pub const FILES_NEW_FOLDER: &str = own!("files-new-folder");
pub const FILES_NEW_FILE: &str = own!("files-new-file");
pub const FILES_DELETE: &str = own!("files-delete");
pub const FILES_HOME: &str = own!("files-home");
pub const FILES_HIDDEN: &str = own!("files-hidden");
pub const FILES_FOLLOW_NOW: &str = own!("files-follow-now");

// In colors: folders, files, and the mark of a link.
pub const FOLDER: &str = own!("folder");
pub const FILE: &str = own!("file");
pub const LINK: &str = own!("emblem-link");

/// Spares under the names that libadwaita asks for itself, for a theme that
/// lacks them; a theme that has them wins. GTK and libadwaita bring along
/// all other symbols that their widgets draw.
#[cfg(test)]
pub const SPARES: &[&str] = &["document-edit-symbolic"];

/// Every symbol named above, for the tests.
#[cfg(test)]
pub const ALL: &[&str] = &[
    APPLICATIONS_UTILITIES,
    AVATAR,
    COMPUTER,
    PASSWORD,
    WARNING,
    DOCUMENT_NEW,
    RECENT,
    SAVE,
    COPY,
    FIND,
    UNDO,
    FOLDER_SYMBOLIC,
    FOLDER_DOWNLOAD,
    FOLDER_NEW,
    FOLDER_OPEN,
    FOLDER_REMOTE,
    GO_UP,
    GO_DOWN,
    GO_NEXT,
    GO_PREVIOUS,
    HOME,
    INFO,
    HELP,
    KEYBOARD,
    ADD,
    REMOVE,
    START,
    STOP,
    RECORD,
    OFFLINE,
    SERVER,
    TRANSMIT_RECEIVE,
    WIRED,
    WIRELESS,
    WORKGROUP,
    STARRED,
    NON_STARRED,
    CHECK,
    PAN_DOWN,
    PAN_UP,
    SLIDERS,
    CANCEL,
    SEND,
    LOCK,
    TEXT,
    BOOKMARK,
    TERMINAL,
    FULLSCREEN,
    REFRESH,
    CLOSE,
    ZOOM_FIT,
    SIDEBAR_HIDE,
    SIDEBAR_SHOW,
    TOOL_SESSION,
    TOOL_TOOLS,
    TOOL_VIEW,
    TOOL_SPLIT,
    TOOL_MULTIEXEC,
    TOOL_TUNNELING,
    TOOL_SETTINGS,
    TOOL_HELP,
    FILES_UP,
    FILES_DOWNLOAD,
    FILES_UPLOAD,
    FILES_REFRESH,
    FILES_NEW_FOLDER,
    FILES_NEW_FILE,
    FILES_DELETE,
    FILES_HOME,
    FILES_HIDDEN,
    FILES_FOLLOW_NOW,
    FOLDER,
    FILE,
    LINK,
];

/// Whether a symbol keeps its colors: Lotse's colored ones, and those that
/// stand for folders and files.
#[cfg(test)]
pub fn is_colored(name: &str) -> bool {
    !name.ends_with("-symbolic")
}

thread_local! {
    /// For each icon theme and name: whether the theme draws that symbol in
    /// colors at 16 px.
    static IN_COLORS: RefCell<HashMap<(String, String), bool>> = RefCell::default();
}

/// Forgets what was found out about the icon theme when it changes, as on
/// a change of the desktop's theme while Lotse runs. Rows already shown keep
/// their symbol until they are shown again.
pub fn watch_theme(display: &gtk::gdk::Display) {
    gtk::IconTheme::for_display(display).connect_changed(|_| {
        IN_COLORS.with_borrow_mut(HashMap::clear);
    });
}

/// The symbol of a folder: the colored folder of the icon theme, or Lotse's.
pub fn folder() -> gio::Icon {
    themed_or_own(&["folder"], FOLDER)
}

/// The symbol of a file of this content type: the colored one of the icon
/// theme, or Lotse's page.
pub fn file_type(content_type: &str) -> gio::Icon {
    let icon = gio::content_type_get_icon(content_type);
    let names: Vec<String> = icon
        .downcast_ref::<gio::ThemedIcon>()
        .map(|themed| themed.names().iter().map(|n| n.to_string()).collect())
        .unwrap_or_default();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    themed_or_own(&names, FILE)
}

/// A file whose type is not looked at.
pub fn plain_file() -> gio::Icon {
    themed_or_own(&["text-x-generic"], FILE)
}

/// The first of these names that the icon theme draws in colors, then
/// Lotse's own. A theme's one-colored symbol counts as none: Breeze draws
/// folders and files at 16 px in its color of text, which is dark for a light
/// desktop and so not to be seen on Lotse's dark ground; and a theme that
/// lacks a colored symbol would give GTK's one-colored spare.
fn themed_or_own(names: &[&str], own: &'static str) -> gio::Icon {
    let candidates = names.iter().filter(|name| !name.ends_with("-symbolic"));
    let mut chosen: Vec<&str> = match gtk::gdk::Display::default() {
        Some(display) => candidates
            .filter(|name| in_colors(&display, name))
            .take(1)
            .copied()
            .collect(),
        // Nothing to look at: the theme decides as GTK finds it.
        None => candidates.copied().collect(),
    };
    chosen.push(own);
    gio::ThemedIcon::from_names(&chosen).upcast()
}

/// Whether the icon theme of the display has this symbol in more than one
/// color, at 16 px. Found out once for each theme and name, by drawing it.
fn in_colors(display: &gtk::gdk::Display, name: &str) -> bool {
    let theme = gtk::IconTheme::for_display(display);
    let key = (theme.theme_name().to_string(), name.to_owned());
    if let Some(known) = IN_COLORS.with_borrow(|known| known.get(&key).copied()) {
        return known;
    }
    let colored = theme.has_icon(name) && drawn_in_colors(display, &theme, name);
    IN_COLORS.with_borrow_mut(|known| known.insert(key, colored));
    colored
}

fn drawn_in_colors(display: &gtk::gdk::Display, theme: &gtk::IconTheme, name: &str) -> bool {
    const SIZE: i32 = 16;
    let flags = gtk::IconLookupFlags::empty();
    let paintable = theme.lookup_icon(name, &[], SIZE, 1, gtk::TextDirection::Ltr, flags);
    // A spare one of GTK, under another name, is not the theme's.
    if paintable.icon_name().as_deref() != Some(std::path::Path::new(name)) {
        return false;
    }
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, f64::from(SIZE), f64::from(SIZE));
    let Some(node) = snapshot.to_node() else {
        return false;
    };
    let renderer = gtk::gsk::CairoRenderer::new();
    if renderer.realize_for_display(display).is_err() {
        return false;
    }
    let area = gtk::graphene::Rect::new(0.0, 0.0, SIZE as f32, SIZE as f32);
    let texture = renderer.render_texture(&node, Some(&area));
    renderer.unrealize();
    let stride = texture.width() as usize * 4;
    let mut data = vec![0; stride * texture.height() as usize];
    texture.download(&mut data, stride);
    several_colors(&data)
}

/// Whether pixels (four bytes each, alpha last) show more than one color:
/// among the opaque ones, at least two colors of at least two pixels each,
/// told apart in 16 steps per channel. The edges of a one-colored drawing
/// are not opaque and so do not count.
pub fn several_colors(pixels: &[u8]) -> bool {
    let mut colors: HashMap<[u8; 3], usize> = HashMap::new();
    for pixel in pixels.chunks_exact(4).filter(|p| p[3] >= 250) {
        *colors
            .entry([pixel[0] >> 4, pixel[1] >> 4, pixel[2] >> 4])
            .or_default() += 1;
    }
    colors.values().filter(|count| **count >= 2).count() >= 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Every name is drawn and bundled, under the license; one-colored ones
    /// use one color only (GTK replaces it), colored ones more than one.
    #[test]
    fn every_symbol_is_drawn_bundled_and_colored_as_named() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/icons/lotse");
        let bundle = std::fs::read_to_string(root.join("lotse.gresource.xml")).expect("xml");
        for name in ALL.iter().chain(SPARES) {
            let file = format!("scalable/apps/{name}.svg");
            assert!(root.join(&file).is_file(), "{file}");
            assert!(bundle.contains(&format!("<file>{file}</file>")), "{file}");
            let text = std::fs::read_to_string(root.join(&file)).expect("svg");
            assert!(text.contains("GPL-3.0-or-later"), "{file}");
            let mut colors: Vec<&str> = text
                .match_indices('#')
                .filter_map(|(at, _)| text.get(at..at + 7))
                .collect();
            colors.sort_unstable();
            colors.dedup();
            if is_colored(name) {
                assert!(colors.len() > 1, "{file}: {colors:?}");
            } else {
                assert!(colors.len() <= 1, "{file}: {colors:?}");
            }
        }
    }

    #[test]
    fn files_fall_back_to_own_colored_symbols() {
        // Without a display the theme is not asked: all names, then Lotse's.
        // GLib adds a one-colored name for each, behind all of them.
        let names = |icon: gio::Icon| {
            let themed = icon.downcast::<gio::ThemedIcon>().expect("themed");
            let names: Vec<String> = themed.names().iter().map(|n| n.to_string()).collect();
            let colored = names.iter().take_while(|n| !n.ends_with("-symbolic"));
            colored.cloned().collect::<Vec<_>>()
        };
        assert_eq!(names(folder()), ["folder", FOLDER]);
        // GLib of Windows knows types by their file extension, and that of
        // macOS by the identifiers of the system, not by MIME.
        let (kind, first) = if cfg!(windows) {
            ("text/plain", "text-x-generic")
        } else if cfg!(target_os = "macos") {
            ("public.json", "application-json")
        } else {
            ("text/plain", "text-plain")
        };
        let text = names(file_type(kind));
        assert_eq!(text.first().map(String::as_str), Some(first));
        assert_eq!(text.last().map(String::as_str), Some(FILE));
        assert_eq!(names(plain_file()), ["text-x-generic", FILE]);
    }

    #[test]
    fn one_color_is_told_from_several() {
        let pixel = |rgb: [u8; 3], alpha: u8| [rgb[0], rgb[1], rgb[2], alpha];
        let blue = pixel([0x1f, 0x7f, 0xa8], 255);
        let edge = pixel([0x10, 0x40, 0x50], 128);
        let white = pixel([255, 255, 255], 255);
        let one: Vec<u8> = [blue, blue, blue, edge, edge].concat();
        assert!(!several_colors(&one));
        let two: Vec<u8> = [blue, blue, white, white, edge].concat();
        assert!(several_colors(&two));
        // A single stray pixel is not a color.
        let stray: Vec<u8> = [blue, blue, blue, white].concat();
        assert!(!several_colors(&stray));
    }
}

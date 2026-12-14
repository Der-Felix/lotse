// SPDX-License-Identifier: GPL-3.0-or-later
//! The content of an SFTP or FTP tab: two columns, this computer on the left
//! and the server on the right, buttons between them, and the transfers in a
//! list at the bottom that can be folded away. The left column can show
//! another server instead (GitHub issue 49); what goes from one server to
//! the other is downloaded to this computer and uploaded from there.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;

use crate::i18n::gettext;
use crate::sftp_browser::SftpBrowser;

/// Where the divider starts if none was stored: the width of the left column.
pub const DEFAULT_DIVIDER: i32 = 420;

/// The divider is stored this long after it last moved.
const SETTLE: Duration = Duration::from_millis(400);

type DividerMoved = Box<dyn Fn(i32)>;

/// Another server that the left column can show: its name and how its
/// files are reached.
pub struct Server {
    pub name: String,
    pub start: Rc<dyn Fn() -> Option<crate::sftp::Start>>,
}

type Servers = Box<dyn Fn() -> Vec<Server>>;

/// What runs with the view, if it is still there.
type Call<'a> = dyn Fn(&Rc<FilesView>) + 'a;

pub struct FilesView {
    root: gtk::Box,
    paned: gtk::Paned,
    /// This computer, or another server.
    left: RefCell<SftpBrowser>,
    /// What holds the browser of the left column, under its heading.
    left_column: gtk::Box,
    /// The heading of the left column: a menu where other servers can be
    /// chosen.
    left_heading: gtk::MenuButton,
    left_label: gtk::Label,
    left_icon: gtk::Image,
    /// The servers that can be chosen, asked when the menu opens.
    servers: RefCell<Option<Servers>>,
    remote: SftpBrowser,
    expander: gtk::Expander,
    /// The lists of transfers: of the right column, and of the left one
    /// while it is a server.
    lists: gtk::Box,
    to_server: gtk::Button,
    to_local: gtk::Button,
    /// Called with the position of the divider once it rests.
    on_divider: RefCell<Option<DividerMoved>>,
    /// Counts moves, so that only the last one is stored.
    moves: Cell<u64>,
}

impl FilesView {
    pub fn new(remote: &SftpBrowser) -> Rc<Self> {
        let local = SftpBrowser::local();
        let to_server = arrow(crate::icons::GO_NEXT, "");
        let to_local = arrow(crate::icons::GO_PREVIOUS, "");
        let arrows = gtk::Box::new(gtk::Orientation::Vertical, 6);
        arrows.add_css_class("files-arrows");
        arrows.set_valign(gtk::Align::Center);
        arrows.append(&to_server);
        arrows.append(&to_local);

        // The heading of the left column is a menu only where there are
        // servers to choose (`offer_servers`).
        let left_icon = gtk::Image::from_icon_name(crate::icons::COMPUTER);
        let left_label = gtk::Label::new(Some(&gettext("This computer")));
        let heading_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        heading_box.append(&left_icon);
        heading_box.append(&left_label);
        let left_heading = gtk::MenuButton::builder()
            .child(&heading_box)
            .css_classes(["flat", "files-heading"])
            .halign(gtk::Align::Start)
            .sensitive(false)
            .build();
        left_heading.set_always_show_arrow(false);
        let left_column = gtk::Box::new(gtk::Orientation::Vertical, 0);
        left_column.add_css_class("files-column");
        left_column.append(&left_heading);
        left_column.append(local.widget());
        local.widget().set_vexpand(true);

        let right = column(&gettext("Server"), crate::icons::SERVER, remote.widget());
        let right_side = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        right_side.append(&arrows);
        right_side.append(&right);
        right.set_hexpand(true);

        let paned = gtk::Paned::builder()
            .orientation(gtk::Orientation::Horizontal)
            .start_child(&left_column)
            .end_child(&right_side)
            .shrink_start_child(false)
            .shrink_end_child(false)
            // The left column keeps its width when the window changes size:
            // the divider moves only when the user moves it.
            .resize_start_child(false)
            .position(DEFAULT_DIVIDER)
            .vexpand(true)
            .build();

        // The transfers of the server's browser move to the bottom.
        let lists = gtk::Box::new(gtk::Orientation::Vertical, 0);
        move_panel(remote, &lists);
        let expander = gtk::Expander::builder()
            .expanded(true)
            .child(&lists)
            .css_classes(["files-transfers"])
            .build();

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.add_css_class("files-view");
        root.append(&paned);
        root.append(&expander);

        let this = Rc::new(Self {
            root,
            paned,
            left: RefCell::new(local.clone()),
            left_column,
            left_heading,
            left_label,
            left_icon,
            servers: RefCell::default(),
            remote: remote.clone(),
            expander,
            lists,
            to_server,
            to_local,
            on_divider: RefCell::default(),
            moves: Cell::new(0),
        });
        this.show_count();
        this.show_arrows();
        this.show_tooltips();
        this.connect();
        this.connect_left();
        local.start();
        this
    }

    fn with(self: &Rc<Self>) -> impl Fn(&Call<'_>) + Clone + 'static {
        let weak = Rc::downgrade(self);
        move |run: &Call<'_>| {
            if let Some(this) = weak.upgrade() {
                run(&this);
            }
        }
    }

    fn connect(self: &Rc<Self>) {
        let with = self.with();
        let call = with.clone();
        self.to_server
            .connect_clicked(move |_| call(&|this| this.to_right()));
        let call = with.clone();
        self.to_local
            .connect_clicked(move |_| call(&|this| this.to_left()));
        let call = with.clone();
        self.remote
            .connect_file_activated(move |_| call(&|this| this.to_left()));
        let call = with.clone();
        self.remote
            .connect_selection_changed(move || call(&|this| this.show_arrows()));
        let panel = self.remote.transfers();
        let call = with.clone();
        panel.connect_changed(move || call(&|this| this.show_count()));
        // What was downloaded is in the folder of this computer now.
        let call = with.clone();
        panel.connect_finished(move |upload| {
            if !upload {
                call(&|this| {
                    let left = this.left.borrow().clone();
                    if left.is_local() {
                        left.reload();
                    }
                });
            }
        });
        let call = with.clone();
        self.left_heading.set_create_popup_func(move |button| {
            let button = button.clone();
            call(&|this| this.fill_menu(&button));
        });
        let call = with;
        self.paned
            .connect_position_notify(move |_| call(&|this| this.divider_moved()));
    }

    /// The handlers of the browser in the left column, whichever it is.
    fn connect_left(self: &Rc<Self>) {
        let left = self.left.borrow().clone();
        let with = self.with();
        let call = with.clone();
        left.connect_file_activated(move |_| call(&|this| this.to_right()));
        let call = with.clone();
        left.accept_drops_from(&self.remote, move || call(&|this| this.to_left()));
        // The arrows are for a selection.
        let call = with.clone();
        left.connect_selection_changed(move || call(&|this| this.show_arrows()));
        if !left.is_local() {
            let call = with;
            left.transfers()
                .connect_changed(move || call(&|this| this.show_count()));
        }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Lets the left column show one of these servers instead of this
    /// computer: its heading becomes a menu, which asks for them when it
    /// opens.
    pub fn offer_servers(&self, servers: impl Fn() -> Vec<Server> + 'static) {
        *self.servers.borrow_mut() = Some(Box::new(servers));
        self.left_heading.set_sensitive(true);
        self.left_heading.set_always_show_arrow(true);
        self.left_heading.set_tooltip_text(Some(&gettext(
            "Show this computer or another server that is open in a tab",
        )));
    }

    /// The servers that can be chosen now, after this computer.
    fn choices(&self) -> Vec<Server> {
        let servers = self.servers.borrow();
        servers.as_ref().map(|list| list()).unwrap_or_default()
    }

    fn fill_menu(self: &Rc<Self>, button: &gtk::MenuButton) {
        let entries = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let popover = gtk::Popover::builder().child(&entries).build();
        popover.add_css_class("menu");
        let entry = |text: &str, icon: &str| {
            let row = crate::widgets::icon_label(icon, text);
            gtk::Button::builder()
                .child(&row)
                .css_classes(["flat"])
                .build()
        };
        let here = entry(&gettext("This computer"), crate::icons::COMPUTER);
        let call = self.with();
        let shut = popover.downgrade();
        here.connect_clicked(move |_| {
            if let Some(popover) = shut.upgrade() {
                popover.popdown();
            }
            call(&|this| this.show_local());
        });
        entries.append(&here);
        let servers = self.choices();
        if servers.is_empty() {
            let none = gtk::Label::new(Some(&gettext("No other server is open in a tab.")));
            none.add_css_class("dim-label");
            none.set_margin_top(6);
            entries.append(&none);
        }
        for server in servers {
            let button = entry(&server.name, crate::icons::SERVER);
            let call = self.with();
            let shut = popover.downgrade();
            let server = Rc::new(server);
            button.connect_clicked(move |_| {
                if let Some(popover) = shut.upgrade() {
                    popover.popdown();
                }
                let server = server.clone();
                call(&move |this| this.show_server(&server));
            });
            entries.append(&button);
        }
        button.set_popover(Some(&popover));
    }

    /// The left column shows this computer again.
    fn show_local(self: &Rc<Self>) {
        if self.left.borrow().is_local() {
            return;
        }
        let local = SftpBrowser::local();
        self.set_left(local, &gettext("This computer"), crate::icons::COMPUTER);
    }

    /// The left column shows another server.
    fn show_server(self: &Rc<Self>, server: &Server) {
        let start = server.start.clone();
        let browser = SftpBrowser::new(Box::new(move || start()));
        browser.set_server_name(&server.name);
        browser.without_terminal();
        self.set_left(browser, &server.name, crate::icons::SERVER);
    }

    fn set_left(self: &Rc<Self>, browser: SftpBrowser, name: &str, icon: &str) {
        let old = self.left.replace(browser.clone());
        self.left_column.remove(old.widget());
        if !old.is_local() {
            self.lists.remove(old.transfers().widget());
        }
        old.close();
        self.left_column.append(browser.widget());
        browser.widget().set_vexpand(true);
        if !browser.is_local() {
            move_panel(&browser, &self.lists);
        }
        self.left_label.set_label(name);
        self.left_icon.set_icon_name(Some(icon));
        self.connect_left();
        self.show_arrows();
        self.show_tooltips();
        self.show_count();
        browser.start();
    }

    /// Puts the divider where it was left last time.
    pub fn set_divider(&self, position: i32) {
        self.paned.set_position(position);
        // That was not a move of the user.
        self.moves.set(self.moves.get() + 1);
    }

    /// Called with the divider's position once it has rested after a move.
    pub fn connect_divider(&self, f: impl Fn(i32) + 'static) {
        *self.on_divider.borrow_mut() = Some(Box::new(f));
    }

    fn divider_moved(self: &Rc<Self>) {
        let count = self.moves.get() + 1;
        self.moves.set(count);
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(SETTLE, move || {
            let Some(this) = weak.upgrade() else { return };
            if this.moves.get() != count {
                return;
            }
            // A position that GTK only clamped to a narrow window is none
            // the user chose.
            let position = this.paned.position();
            if position >= this.paned.max_position() {
                return;
            }
            if let Some(f) = &*this.on_divider.borrow() {
                f(position);
            }
        });
    }

    fn show_arrows(&self) {
        self.to_server
            .set_sensitive(self.left.borrow().has_selection());
        self.to_local.set_sensitive(self.remote.has_selection());
    }

    fn show_tooltips(&self) {
        let (right, left) = if self.left.borrow().is_local() {
            (
                gettext("Upload the selection to the server"),
                gettext("Download the selection to this computer"),
            )
        } else {
            (
                gettext("Copy the selection to the server on the right, through this computer"),
                gettext("Copy the selection to the server on the left, through this computer"),
            )
        };
        self.to_server.set_tooltip_text(Some(&right));
        self.to_local.set_tooltip_text(Some(&left));
    }

    fn show_count(&self) {
        let left = self.left.borrow();
        let mut count = self.remote.transfers().count();
        if !left.is_local() {
            count += left.transfers().count();
        }
        let text = if count == 0 {
            gettext("Transfers")
        } else {
            gettext("Transfers ({count})").replace("{count}", &count.to_string())
        };
        self.expander.set_label(Some(&text));
    }

    /// The selection of the left column into the folder of the right one.
    fn to_right(&self) {
        let left = self.left.borrow().clone();
        if !left.is_local() {
            relay(&left, &self.remote);
            return;
        }
        let files = left.selected_paths();
        if files.is_empty() {
            return;
        }
        self.remote.upload(files);
    }

    /// The selection of the right column into the folder of the left one.
    fn to_left(&self) {
        let left = self.left.borrow().clone();
        if !left.is_local() {
            relay(&self.remote, &left);
            return;
        }
        let Some(into) = left.local_folder() else {
            return;
        };
        drop(self.remote.download(into));
    }
}

/// From one server to the other: the selection is downloaded into a folder
/// of the cache, uploaded from there, and the folder goes afterwards, also
/// when a step failed or was cancelled.
fn relay(from: &SftpBrowser, to: &SftpBrowser) {
    let (from, to) = (from.clone(), to.clone());
    glib::spawn_future_local(async move {
        let Some((folder, paths)) = from.fetch_selected().await else {
            return;
        };
        if let Some(done) = to.upload_waiting(paths) {
            let _ = done.await;
        }
        remove_relayed(folder).await;
    });
}

async fn remove_relayed(folder: PathBuf) {
    crate::io::run(async move {
        let _ = tokio::fs::remove_dir_all(folder).await;
    })
    .await;
}

/// The transfers of a server's browser go into the list at the bottom.
fn move_panel(browser: &SftpBrowser, lists: &gtk::Box) {
    let panel = browser.transfers().clone();
    if let Some(parent) = panel.widget().parent().and_downcast::<gtk::Box>() {
        parent.remove(panel.widget());
    }
    panel.set_list(true);
    lists.append(panel.widget());
}

fn arrow(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .css_classes(["flat", "circular"])
        .build()
}

/// A column with a heading over its browser.
fn column(title: &str, icon: &str, browser: &gtk::Box) -> gtk::Box {
    let heading = crate::widgets::icon_label(icon, title);
    heading.add_css_class("files-heading");
    heading.set_halign(gtk::Align::Start);
    let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
    column.add_css_class("files-column");
    column.append(&heading);
    column.append(browser);
    browser.set_vexpand(true);
    column
}

// They use the tests of the browser, which run on Unix for now.
#[cfg(all(test, unix))]
pub mod tests {
    use super::*;

    impl FilesView {
        pub fn local(&self) -> SftpBrowser {
            self.left.borrow().clone()
        }

        /// Chooses the server of this place in the menu of the left column.
        pub fn choose_server(self: &Rc<Self>, at: usize) {
            let servers = self.choices();
            self.show_server(&servers[at]);
        }

        pub fn choose_local(self: &Rc<Self>) {
            self.show_local();
        }

        /// The texts of the menu of the left column.
        pub fn menu_texts(self: &Rc<Self>) -> Vec<String> {
            let button = self.left_heading.clone();
            self.fill_menu(&button);
            let popover = button.popover().expect("menu");
            let mut texts = Vec::new();
            let mut next = popover.child().and_then(|c| c.first_child());
            while let Some(entry) = next {
                let label = if let Some(label) = entry.downcast_ref::<gtk::Label>() {
                    Some(label.clone())
                } else {
                    let row = entry.first_child();
                    row.and_then(|row| row.last_child())
                        .and_downcast::<gtk::Label>()
                };
                if let Some(label) = label {
                    texts.push(label.label().to_string());
                }
                next = entry.next_sibling();
            }
            texts
        }

        pub fn heading_text(&self) -> String {
            self.left_label.label().to_string()
        }

        pub fn press_to_server(&self) {
            self.to_server.emit_clicked();
        }

        pub fn press_to_local(&self) {
            self.to_local.emit_clicked();
        }

        pub fn drop_from_server(&self) {
            self.to_left();
        }

        pub fn transfers_label(&self) -> String {
            self.expander.label().unwrap_or_default().to_string()
        }

        pub fn divider(&self) -> &gtk::Paned {
            &self.paned
        }
    }

    use crate::sftp_browser::tests::{pipe_start, scratch, settle, wait};

    /// Run with: scripts/ui-test.sh. The left column shows another server
    /// (GitHub issue 49): chosen in the menu of its heading, files go both
    /// ways through a folder of this computer, which goes afterwards; this
    /// computer comes back.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn two_columns_copy_between_two_servers() {
        gtk::init().expect("display");
        let first = scratch("files-first");
        let second = scratch("files-second");
        std::fs::write(first.join("a.txt"), b"of the first").expect("write");
        std::fs::write(second.join("b.txt"), b"of the second").expect("write");
        let remote = SftpBrowser::on_pipe(&second);
        remote.without_terminal();
        let view = FilesView::new(&remote);
        let window = gtk::Window::builder()
            .child(view.widget())
            .default_width(1000)
            .default_height(600)
            .build();
        window.present();
        remote.start();
        // Without servers to choose, the heading is no menu.
        assert!(!view.left_heading.is_sensitive());
        let at = first.to_path_buf();
        view.offer_servers(move || {
            let at = at.clone();
            vec![Server {
                name: "first".into(),
                start: Rc::new(move || Some(pipe_start(&at))),
            }]
        });
        assert!(view.left_heading.is_sensitive());
        assert_eq!(view.menu_texts(), ["This computer", "first"]);
        assert_eq!(view.heading_text(), "This computer");
        view.choose_server(0);
        assert_eq!(view.heading_text(), "first");
        let left = view.local();
        assert!(!left.is_local());
        wait("first", || left.names() == ["a.txt"]);
        wait("second", || remote.names() == ["b.txt"]);
        let relays = || {
            let base = glib::user_cache_dir().join("lotse").join("drag");
            std::fs::read_dir(base).map(|d| d.count()).unwrap_or(0)
        };
        let before = relays();
        // To the right and to the left, through this computer.
        left.select(&["a.txt"]);
        assert!(view.to_server.is_sensitive());
        let tip = view.to_server.tooltip_text().unwrap_or_default();
        assert!(tip.contains("through this computer"), "{tip}");
        view.press_to_server();
        // Whole, not only begun.
        wait("copied right", || {
            std::fs::read(second.join("a.txt")).is_ok_and(|b| b == b"of the first")
        });
        assert_eq!(
            std::fs::read(second.join("a.txt")).expect("read"),
            b"of the first"
        );
        wait("listed right", || {
            remote.names().contains(&"a.txt".to_owned())
        });
        remote.select(&["b.txt"]);
        view.press_to_local();
        // Whole, not only begun.
        wait("copied left", || {
            std::fs::read(first.join("b.txt")).is_ok_and(|b| b == b"of the second")
        });
        assert_eq!(
            std::fs::read(first.join("b.txt")).expect("read"),
            b"of the second"
        );
        // The copies of this computer are gone again.
        wait("relay removed", || relays() == before);
        wait("idle", || {
            remote.transfers().count() == 0 && left.transfers().count() == 0
        });
        assert_eq!(view.transfers_label(), "Transfers");
        // This computer again, with its own tooltips.
        view.choose_local();
        assert_eq!(view.heading_text(), "This computer");
        assert!(view.local().is_local());
        let tip = view.to_server.tooltip_text().unwrap_or_default();
        assert_eq!(tip, "Upload the selection to the server");
        window.close();
    }

    /// Run with: scripts/ui-test.sh. Both columns against sftp-server on a
    /// pipe and a folder of this computer: the arrows, double clicks, a
    /// drop from the server's column, the list of transfers with a cancel
    /// per row, and the divider.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn two_columns_move_files_both_ways() {
        gtk::init().expect("display");
        let server = scratch("files-server");
        let here = scratch("files-here");
        std::fs::write(server.join("remote.txt"), b"from the server").expect("write");
        std::fs::write(server.join("second.txt"), b"two").expect("write");
        std::fs::write(server.join("big.bin"), vec![7u8; 48 << 20]).expect("write");
        std::fs::write(here.join("local.txt"), b"from here").expect("write");
        std::fs::write(here.join("other.txt"), b"other").expect("write");
        let remote = SftpBrowser::on_pipe(&server);
        remote.without_terminal();
        let view = FilesView::new(&remote);
        let window = gtk::Window::builder()
            .child(view.widget())
            .default_width(1000)
            .default_height(600)
            .build();
        window.present();
        remote.start();
        let local = view.local().clone();
        // The left column is this computer, without transfer buttons of its
        // own; it starts at home and goes where it is told.
        assert!(!local.upload_shown());
        wait("home", || !local.path_text().is_empty());
        assert_eq!(
            local.path_text(),
            glib::home_dir()
                .canonicalize()
                .expect("home")
                .to_str()
                .expect("path")
        );
        local.type_path(here.to_str().expect("path"));
        wait("here", || local.names() == ["local.txt", "other.txt"]);
        wait("server", || {
            remote.names() == ["big.bin", "remote.txt", "second.txt"]
        });
        assert_eq!(view.transfers_label(), "Transfers");
        // The arrows are for a selection.
        assert!(!view.to_server.is_sensitive() && !view.to_local.is_sensitive());
        // To the right with the arrow, to the left with the other.
        local.select(&["local.txt"]);
        assert!(view.to_server.is_sensitive());
        view.press_to_server();
        wait("uploaded", || {
            remote.names().contains(&"local.txt".to_owned())
        });
        assert_eq!(
            std::fs::read(server.join("local.txt")).expect("read"),
            b"from here"
        );
        remote.select(&["remote.txt"]);
        view.press_to_local();
        wait("downloaded", || {
            local.names().contains(&"remote.txt".to_owned())
        });
        assert_eq!(
            std::fs::read(here.join("remote.txt")).expect("read"),
            b"from the server"
        );
        // A double click sends a file to the other column.
        local.activate_row("other.txt");
        wait("other up", || server.join("other.txt").exists());
        remote.activate_row("second.txt");
        wait("second down", || {
            local.names().contains(&"second.txt".to_owned())
        });
        // What a drop from the server's column does.
        std::fs::remove_file(here.join("second.txt")).expect("remove");
        remote.select(&["second.txt"]);
        view.drop_from_server();
        wait("dropped", || here.join("second.txt").exists());
        // The list: a row per transfer with direction, and a cancel each.
        wait("idle", || remote.transfers().count() == 0);
        remote.select(&["big.bin"]);
        view.press_to_local();
        remote.select(&["remote.txt"]);
        std::fs::remove_file(here.join("remote.txt")).expect("remove");
        view.press_to_local();
        assert_eq!(remote.transfers().count(), 2);
        assert_eq!(view.transfers_label(), "Transfers (2)");
        let rows = remote.transfers().rows();
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert!(
            rows[0].contains("big.bin") && rows[0].contains("Download"),
            "{rows:?}"
        );
        assert!(
            rows[1].contains("remote.txt") && rows[1].contains("Waiting"),
            "{rows:?}"
        );
        // The one that waits goes alone; then the running one.
        remote.transfers().press_cancel_row(1);
        assert_eq!(remote.transfers().count(), 1);
        remote.transfers().press_cancel_row(0);
        wait("cancelled", || remote.transfers().count() == 0);
        assert_eq!(view.transfers_label(), "Transfers");
        settle(300);
        assert!(!here.join("remote.txt").exists());
        // The divider reports where it rests, once; the left column keeps
        // its width when the window changes size.
        assert!(!view.divider().resizes_start_child());
        let rested = Rc::new(RefCell::new(Vec::new()));
        let seen = rested.clone();
        view.connect_divider(move |position| seen.borrow_mut().push(position));
        view.set_divider(300);
        settle(600);
        assert!(rested.borrow().is_empty());
        view.divider().set_position(350);
        view.divider().set_position(360);
        settle(600);
        assert_eq!(*rested.borrow(), [360]);
        window.close();
    }
}

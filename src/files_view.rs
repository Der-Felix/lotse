// SPDX-License-Identifier: GPL-3.0-or-later
//! The content of an SFTP or FTP tab: two columns, this computer on the left
//! and the server on the right, buttons between them, and the transfers in a
//! list at the bottom that can be folded away.

use std::cell::{Cell, RefCell};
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

pub struct FilesView {
    root: gtk::Box,
    paned: gtk::Paned,
    local: SftpBrowser,
    remote: SftpBrowser,
    expander: gtk::Expander,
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
        let to_server = arrow(
            crate::icons::GO_NEXT,
            &gettext("Upload the selection to the server"),
        );
        let to_local = arrow(
            crate::icons::GO_PREVIOUS,
            &gettext("Download the selection to this computer"),
        );
        let arrows = gtk::Box::new(gtk::Orientation::Vertical, 6);
        arrows.add_css_class("files-arrows");
        arrows.set_valign(gtk::Align::Center);
        arrows.append(&to_server);
        arrows.append(&to_local);

        let left = column(
            &gettext("This computer"),
            crate::icons::COMPUTER,
            local.widget(),
        );
        let right = column(&gettext("Server"), crate::icons::SERVER, remote.widget());
        let right_side = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        right_side.append(&arrows);
        right_side.append(&right);
        right.set_hexpand(true);

        let paned = gtk::Paned::builder()
            .orientation(gtk::Orientation::Horizontal)
            .start_child(&left)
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
        let panel = remote.transfers().clone();
        if let Some(parent) = panel.widget().parent().and_downcast::<gtk::Box>() {
            parent.remove(panel.widget());
        }
        panel.set_list(true);
        let expander = gtk::Expander::builder()
            .expanded(true)
            .child(panel.widget())
            .css_classes(["files-transfers"])
            .build();

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.add_css_class("files-view");
        root.append(&paned);
        root.append(&expander);

        let this = Rc::new(Self {
            root,
            paned,
            local,
            remote: remote.clone(),
            expander,
            to_server,
            to_local,
            on_divider: RefCell::default(),
            moves: Cell::new(0),
        });
        this.show_count();
        this.show_arrows();
        this.connect();
        this.local.start();
        this
    }

    fn connect(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let with = move |run: &dyn Fn(&Rc<Self>)| {
            if let Some(this) = weak.upgrade() {
                run(&this);
            }
        };
        let call = with.clone();
        self.to_server
            .connect_clicked(move |_| call(&|this| this.upload_selection()));
        let call = with.clone();
        self.to_local
            .connect_clicked(move |_| call(&|this| this.download_selection()));
        let call = with.clone();
        self.local
            .connect_file_activated(move |_| call(&|this| this.upload_selection()));
        let call = with.clone();
        self.remote
            .connect_file_activated(move |_| call(&|this| this.download_selection()));
        let call = with.clone();
        self.local.accept_drops_from(&self.remote, move || {
            call(&|this| this.download_selection())
        });
        // The arrows are for a selection.
        let call = with.clone();
        self.local
            .connect_selection_changed(move || call(&|this| this.show_arrows()));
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
                call(&|this| this.local.reload());
            }
        });
        let call = with;
        self.paned
            .connect_position_notify(move |_| call(&|this| this.divider_moved()));
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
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
        self.to_server.set_sensitive(self.local.has_selection());
        self.to_local.set_sensitive(self.remote.has_selection());
    }

    fn show_count(&self) {
        let count = self.remote.transfers().count();
        let text = if count == 0 {
            gettext("Transfers")
        } else {
            gettext("Transfers ({count})").replace("{count}", &count.to_string())
        };
        self.expander.set_label(Some(&text));
    }

    /// The selection of this computer into the folder of the server.
    fn upload_selection(&self) {
        let files = self.local.selected_paths();
        if files.is_empty() {
            return;
        }
        self.remote.upload(files);
    }

    /// The selection of the server into the folder of this computer.
    fn download_selection(&self) {
        let Some(into) = self.local.local_folder() else {
            return;
        };
        drop(self.remote.download(into));
    }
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

#[cfg(test)]
pub mod tests {
    use super::*;

    impl FilesView {
        pub fn local(&self) -> &SftpBrowser {
            &self.local
        }

        pub fn press_to_server(&self) {
            self.to_server.emit_clicked();
        }

        pub fn press_to_local(&self) {
            self.to_local.emit_clicked();
        }

        pub fn drop_from_server(&self) {
            self.download_selection();
        }

        pub fn transfers_label(&self) -> String {
            self.expander.label().unwrap_or_default().to_string()
        }

        pub fn divider(&self) -> &gtk::Paned {
            &self.paned
        }
    }

    use crate::sftp_browser::tests::{scratch, settle, wait};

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
        for dir in [server, here] {
            std::fs::remove_dir_all(dir).expect("cleanup");
        }
    }
}

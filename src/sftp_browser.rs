// SPDX-License-Identifier: GPL-3.0-or-later
//! The SFTP browser of one SSH tab, shown in the sidebar.
//!
//! Names and paths come from the server. They stay bytes, and whatever is shown
//! goes through `remote::display` into plain text labels, never into markup.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::rc::Rc;

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};
use lotse_core::remote::{self, Entry, Kind, SortKey};

use crate::i18n::gettext;
use crate::io;
use crate::sftp::{Client, Error};
use crate::transfer_panel::TransferPanel;
use crate::transfers::{Item, Request, Summary};
use crate::widgets;

/// The line that makes bash report its folder. Shown to the user, never sent. It
/// adds to what the prompt already runs and comes last, so that an existing
/// command still sees the status of the last program. Needs bash 5.1.
pub const SHELL_LINE: &str =
    r#"PROMPT_COMMAND+=('printf "\033]7;file://%s%s\033\\" "$HOSTNAME" "$PWD"')"#;

/// Returns how the process that speaks SFTP for this tab starts: on its shared
/// connection once that is known, or where none can be shared, with a login of
/// its own.
pub type CommandSource = Box<dyn Fn() -> Option<crate::sftp::Start>>;

enum Target {
    /// Where the session starts, which is the home directory as a rule.
    Start,
    Path(Vec<u8>),
    /// A link, which is entered only if the server says it leads to a folder.
    Link(Vec<u8>),
    Reload,
}

#[derive(Default)]
struct State {
    client: Option<Client>,
    /// The directory that is shown, as the server names it.
    current: Option<Vec<u8>>,
    entries: Vec<Entry>,
    /// Something was asked of the server at least once.
    started: bool,
    /// A request is running. There is never more than one: whatever runs in the
    /// terminal can report folders as fast as it likes.
    running: bool,
    /// Where to go once the running request has ended. The last wish wins.
    next: Option<Target>,
    /// The tab is gone.
    closed: bool,
    /// A folder that was just made, with the folder it is in, to select once
    /// that is listed.
    made: Option<(Vec<u8>, Vec<u8>)>,
    /// How often the server was asked for a listing.
    #[cfg(test)]
    asked: u32,
    /// What the shell last reported.
    claimed: Option<String>,
}

type FileActivated = Box<dyn Fn(&SftpBrowser)>;
type FollowToggled = Box<dyn Fn(bool)>;

struct Inner {
    root: gtk::Box,
    path: gtk::Entry,
    up: gtk::Button,
    home: gtk::Button,
    upload: gtk::MenuButton,
    download: gtk::Button,
    hidden: gtk::ToggleButton,
    follow: gtk::CheckButton,
    /// Goes to the folder typed into the path field.
    go: gtk::Button,
    /// "Open in Two Columns", in the sidebar (GitHub issue 49).
    columns: gtk::Button,
    new_folder: gtk::MenuButton,
    folder_name: gtk::Entry,
    new_file: gtk::MenuButton,
    file_name: gtk::Entry,
    delete: gtk::Button,
    /// The menu of a right click on a row.
    menu: gtk::PopoverMenu,
    actions: gio::SimpleActionGroup,
    /// The question that is open, such as whether to delete.
    question: RefCell<Option<adw::AlertDialog>>,
    hint: gtk::Box,
    message: gtk::Label,
    spinner: gtk::Spinner,
    headers: [gtk::Button; 3],
    store: gio::ListStore,
    selection: gtk::MultiSelection,
    list: gtk::ListView,
    /// The list, or the note that the folder is empty.
    shown: gtk::Stack,
    empty: gtk::Box,
    transfers: TransferPanel,
    /// Rows are being dragged out of the list; they are not dropped into it.
    dragging: Cell<bool>,
    /// The files of this computer, not of a server.
    local: bool,
    /// A new folder is being made.
    making: Cell<bool>,
    /// The selection changed; a files tab enables its arrows.
    on_select: RefCell<Option<Box<dyn Fn()>>>,
    /// A file was double-clicked; a files tab sends it to the other column.
    on_file: RefCell<Option<FileActivated>>,
    sort: Cell<(SortKey, bool)>,
    state: RefCell<State>,
    command: CommandSource,
    /// A connection that a tab made for the browser, such as one of FTP: it
    /// opens its own connections again when they are gone.
    spare: RefCell<Option<Client>>,
    on_change: RefCell<Option<Box<dyn Fn()>>>,
    /// The browser of the sidebar: ".." leads up, and a double click opens a
    /// file with a program of this computer.
    sidebar: Cell<bool>,
    /// Following is set by the program, not by the user.
    quiet: Cell<bool>,
    /// The user turned following on or off.
    on_follow: RefCell<Option<FollowToggled>>,
    /// The files opened with a program of this computer.
    opened: Rc<crate::opened::Opened>,
    /// The server as the tab names it, for questions.
    server_name: RefCell<String>,
}

#[derive(Clone)]
pub struct SftpBrowser(Rc<Inner>);

/// A browser that may be gone.
#[derive(Clone)]
pub struct WeakBrowser(std::rc::Weak<Inner>);

impl WeakBrowser {
    pub fn upgrade(&self) -> Option<SftpBrowser> {
        self.0.upgrade().map(SftpBrowser)
    }
}

/// The row that leads up, first in the list of the sidebar.
const PARENT: &[u8] = b"..";

fn is_parent(entry: &Entry) -> bool {
    entry.name == PARENT
}

const KEYS: [SortKey; 3] = [SortKey::Name, SortKey::Size, SortKey::Modified];

impl SftpBrowser {
    pub fn new(command: CommandSource) -> Self {
        Self::build(command, false)
    }

    /// The files of this computer, for the left column of a files tab: the
    /// same list and tools, without transfers of its own. Dragging rows out
    /// offers the files themselves; drops come only from the other column.
    pub fn local() -> Self {
        let this = Self::build(Box::new(|| None), true);
        this.set_client(Client::Local(crate::sftp::LocalClient));
        this.without_terminal();
        this.0.upload.set_visible(false);
        this.0.download.set_visible(false);
        // Only the server's files are changed here.
        this.0.new_file.set_visible(false);
        this.0.delete.set_visible(false);
        this.0
            .path
            .set_tooltip_text(Some(&gettext("Folder on this computer")));
        this
    }

    fn build(command: CommandSource, local: bool) -> Self {
        let icon_button = |icon: &str, tooltip: String| {
            gtk::Button::builder()
                .icon_name(icon)
                .tooltip_text(tooltip)
                .css_classes(["flat"])
                .build()
        };
        // Small symbols, each in a color of its own (style.css).
        let up = icon_button(crate::icons::FILES_UP, gettext("Parent folder"));
        up.add_css_class("sftp-up");
        let home = icon_button(crate::icons::FILES_HOME, gettext("Home folder"));
        home.add_css_class("sftp-home");
        let upload_files = widgets::button(crate::icons::TEXT, &gettext("Files…"));
        upload_files.add_css_class("flat");
        let upload_folder = widgets::button(crate::icons::FOLDER_SYMBOLIC, &gettext("Folder…"));
        upload_folder.add_css_class("flat");
        let choices = gtk::Box::new(gtk::Orientation::Vertical, 2);
        choices.append(&upload_files);
        choices.append(&upload_folder);
        let popover = gtk::Popover::builder().child(&choices).build();
        let upload = gtk::MenuButton::builder()
            .icon_name(crate::icons::FILES_UPLOAD)
            .tooltip_text(gettext("Upload files or a folder into this folder"))
            .popover(&popover)
            .css_classes(["flat", "sftp-upload"])
            .build();
        let download = icon_button(
            crate::icons::FILES_DOWNLOAD,
            gettext("Download the selection"),
        );
        download.add_css_class("sftp-download");
        let refresh = icon_button(
            crate::icons::FILES_REFRESH,
            gettext("Read the folder again"),
        );
        refresh.add_css_class("sftp-refresh");
        let folder_name = gtk::Entry::builder()
            .placeholder_text(gettext("Name of the new folder"))
            .build();
        let create = widgets::button(crate::icons::FOLDER_NEW, &gettext("Create"));
        create.add_css_class("suggested-action");
        let naming = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        naming.append(&folder_name);
        naming.append(&create);
        let new_folder = gtk::MenuButton::builder()
            .icon_name(crate::icons::FILES_NEW_FOLDER)
            .tooltip_text(gettext("New folder"))
            .popover(&gtk::Popover::builder().child(&naming).build())
            .css_classes(["flat", "sftp-new-folder"])
            .build();
        let file_name = gtk::Entry::builder()
            .placeholder_text(gettext("Name of the new file"))
            .build();
        let create_file = widgets::button(crate::icons::DOCUMENT_NEW, &gettext("Create"));
        create_file.add_css_class("suggested-action");
        let file_naming = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        file_naming.append(&file_name);
        file_naming.append(&create_file);
        let new_file = gtk::MenuButton::builder()
            .icon_name(crate::icons::FILES_NEW_FILE)
            .tooltip_text(gettext("New file"))
            .popover(&gtk::Popover::builder().child(&file_naming).build())
            .css_classes(["flat", "sftp-new-file"])
            .build();
        let delete = icon_button(crate::icons::FILES_DELETE, gettext("Delete the selection"));
        delete.add_css_class("sftp-delete");
        let sync = icon_button(
            crate::icons::FILES_FOLLOW_NOW,
            gettext("Go to the folder of the terminal now, once"),
        );
        let hidden = gtk::ToggleButton::builder()
            .icon_name(crate::icons::FILES_HIDDEN)
            .tooltip_text(gettext("Show hidden files"))
            .css_classes(["flat", "sftp-hidden"])
            .build();
        let spinner = gtk::Spinner::new();
        // Room only while it turns, and in the line of the path, which has
        // room to give: the row of tools fills the sidebar already.
        spinner
            .bind_property("spinning", &spinner, "visible")
            .sync_create()
            .build();
        let tools = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        // The same room for each and the same space between them: 24 px
        // and 2 px, nine of them take 232 of the 234 px of the sidebar.
        tools.set_homogeneous(true);
        tools.set_halign(gtk::Align::Start);
        tools.add_css_class("sftp-tools");
        tools.append(&up);
        tools.append(&download);
        tools.append(&upload);
        tools.append(&refresh);
        tools.append(&new_folder);
        tools.append(&new_file);
        tools.append(&delete);
        tools.append(&home);
        tools.append(&hidden);

        let path = gtk::Entry::builder()
            .css_classes(["sftp-path"])
            .tooltip_text(gettext("Folder on the server"))
            .hexpand(true)
            .build();
        let go = icon_button(crate::icons::GO_NEXT, gettext("Go to this folder"));
        go.add_css_class("sftp-go");
        let path_row = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        path_row.add_css_class("sftp-path-row");
        path_row.append(&path);
        path_row.append(&spinner);
        path_row.append(&go);
        let columns = icon_button(crate::icons::TOOL_SPLIT, gettext("Open in Two Columns"));
        columns.add_css_class("sftp-columns");
        columns.set_visible(false);
        path_row.append(&columns);
        let follow = gtk::CheckButton::with_label(&gettext("Follow terminal folder"));
        follow.set_tooltip_text(Some(&gettext(
            "On: the list goes wherever the shell of the terminal goes",
        )));
        follow.set_hexpand(true);
        // The button belongs to the switch: it does once what that does always.
        let follow_row = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        follow_row.add_css_class("sftp-follow");
        follow_row.append(&follow);
        follow_row.append(&sync);

        let hint = gtk::Box::new(gtk::Orientation::Vertical, 4);
        hint.add_css_class("sftp-hint");
        hint.set_visible(false);
        // One literal on one line: the catalog is extracted by a tool that does not
        // know how Rust continues a string.
        #[rustfmt::skip]
        let text = gettext("The shell on the server does not report its folder. To change that, add this line to ~/.bashrc on the server and open a new shell. Lotse never changes files on the server by itself.");
        hint.append(
            &gtk::Label::builder()
                .label(text)
                .wrap(true)
                .xalign(0.0)
                .build(),
        );
        let line = gtk::Label::builder()
            .label(SHELL_LINE)
            .selectable(true)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::Char)
            .xalign(0.0)
            .css_classes(["monospace"])
            .build();
        hint.append(&line);
        let copy = widgets::button(crate::icons::COPY, &gettext("Copy line"));
        let close = widgets::button(crate::icons::CLOSE, &gettext("Close"));
        let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        buttons.append(&copy);
        buttons.append(&close);
        hint.append(&buttons);
        copy.connect_clicked(|button| button.clipboard().set_text(SHELL_LINE));
        let box_ = hint.downgrade();
        close.connect_clicked(move |_| {
            if let Some(hint) = box_.upgrade() {
                hint.set_visible(false);
            }
        });

        // Texts of a server may be long and without a space.
        let message = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .lines(6)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .xalign(0.0)
            .visible(false)
            .css_classes(["sftp-message"])
            .build();

        let header = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        header.add_css_class("sftp-header");
        // As wide as the columns of the rows, their text at the same side.
        let headers = [
            (gettext("Name"), "name-head", gtk::Align::Start),
            (gettext("Size"), "size-head", gtk::Align::End),
            (gettext("Date"), "date-head", gtk::Align::End),
        ]
        .map(|(text, class, align)| {
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 2);
            content.set_halign(align);
            content.append(&gtk::Label::new(Some(&text)));
            // The arrow of the sort order on the side away from the column
            // edge: right-aligned text ends where the values end.
            if align == gtk::Align::End {
                content.prepend(&gtk::Image::new());
            } else {
                content.append(&gtk::Image::new());
            }
            gtk::Button::builder()
                .child(&content)
                .css_classes(["flat", class])
                .build()
        });
        headers[0].set_hexpand(true);
        for button in &headers {
            header.append(button);
        }

        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::MultiSelection::new(Some(store.clone()));
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(|_, item| {
            if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
                setup_row(item);
            }
        });
        factory.connect_bind(|_, item| {
            if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
                bind_row(item);
            }
        });
        let list = gtk::ListView::builder()
            .model(&selection)
            .factory(&factory)
            .css_classes(["sftp-list"])
            .build();
        let scroller = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let empty = crate::widgets::empty_state(
            crate::icons::FOLDER_SYMBOLIC,
            &gettext("This folder is empty."),
        );
        let shown = gtk::Stack::new();
        shown.set_vexpand(true);
        shown.add_named(&scroller, Some("list"));
        shown.add_named(&empty, Some("empty"));

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.add_css_class("sftp");
        // The check box under the list, as in the file browser of MobaXterm.
        for child in [
            tools.upcast_ref::<gtk::Widget>(),
            path_row.upcast_ref(),
            hint.upcast_ref(),
            message.upcast_ref(),
            header.upcast_ref(),
            shown.upcast_ref(),
            follow_row.upcast_ref(),
        ] {
            root.append(child);
        }
        let transfers = TransferPanel::new();
        root.append(transfers.widget());
        // Nothing is chosen, and no folder is shown yet.
        upload.set_sensitive(false);
        download.set_sensitive(false);
        new_folder.set_sensitive(false);
        new_file.set_sensitive(false);
        delete.set_sensitive(false);
        // The menu of a right click.
        let model = gio::Menu::new();
        let rows = gio::Menu::new();
        rows.append(Some(&gettext("Download")), Some("files.download"));
        rows.append(Some(&gettext("Rename…")), Some("files.rename"));
        rows.append(Some(&gettext("Permissions…")), Some("files.permissions"));
        rows.append(Some(&gettext("Delete…")), Some("files.delete"));
        model.append_section(None, &rows);
        let here = gio::Menu::new();
        here.append(Some(&gettext("New File…")), Some("files.new-file"));
        here.append(Some(&gettext("New Folder…")), Some("files.new-folder"));
        model.append_section(None, &here);
        let menu = gtk::PopoverMenu::from_model(Some(&model));
        menu.set_has_arrow(false);
        menu.set_halign(gtk::Align::Start);

        let this = Self(Rc::new(Inner {
            root,
            path,
            up,
            home: home.clone(),
            upload,
            download,
            hidden,
            follow,
            go,
            columns,
            new_folder,
            folder_name,
            new_file,
            file_name,
            delete,
            menu,
            actions: gio::SimpleActionGroup::new(),
            question: RefCell::default(),
            hint,
            message,
            spinner,
            headers,
            store,
            selection,
            list,
            shown,
            empty,
            transfers,
            dragging: Cell::new(false),
            local,
            making: Cell::new(false),
            on_file: RefCell::default(),
            on_select: RefCell::default(),
            sort: Cell::new((SortKey::Name, false)),
            state: RefCell::default(),
            command,
            spare: RefCell::default(),
            on_change: RefCell::default(),
            sidebar: Cell::new(false),
            quiet: Cell::new(false),
            on_follow: RefCell::default(),
            opened: Rc::default(),
            server_name: RefCell::default(),
        }));
        let weak = Rc::downgrade(&this.0);
        let call = move |run: fn(&Self)| {
            let weak = weak.clone();
            move || {
                if let Some(inner) = weak.upgrade() {
                    run(&Self(inner));
                }
            }
        };
        let run = call(|this| this.go_up());
        this.0.up.connect_clicked(move |_| run());
        let run = call(|this| this.go(Target::Reload));
        refresh.connect_clicked(move |_| run());
        let run = call(|this| this.go(Target::Start));
        home.connect_clicked(move |_| run());
        let run = call(|this| this.make_folder());
        create.connect_clicked(move |_| run());
        let run = call(|this| this.make_folder());
        this.0.folder_name.connect_activate(move |_| run());
        let run = call(|this| this.sync());
        sync.connect_clicked(move |_| run());
        let run = call(|this| this.show());
        this.0.hidden.connect_toggled(move |_| run());
        let run = call(|this| {
            let on = this.0.follow.is_active();
            if on {
                this.sync();
            }
            if !this.0.quiet.get() {
                if let Some(f) = &*this.0.on_follow.borrow() {
                    f(on);
                }
            }
            this.changed();
        });
        this.0.follow.connect_toggled(move |_| run());
        let run = call(|this| this.go_typed());
        this.0.path.connect_activate(move |_| run());
        let run = call(|this| this.go_typed());
        this.0.go.connect_clicked(move |_| run());
        for (index, button) in this.0.headers.iter().enumerate() {
            let weak = Rc::downgrade(&this.0);
            button.connect_clicked(move |_| {
                if let Some(inner) = weak.upgrade() {
                    Self(inner).sort_by(KEYS[index]);
                }
            });
        }
        let weak = Rc::downgrade(&this.0);
        this.0.list.connect_activate(move |_, position| {
            if let Some(inner) = weak.upgrade() {
                Self(inner).open(position);
            }
        });
        let weak = Rc::downgrade(&this.0);
        let with = move |run: &mut dyn FnMut(&Self)| {
            if let Some(inner) = weak.upgrade() {
                run(&Self(inner));
            }
        };
        let call = with.clone();
        let selection = this.0.selection.clone();
        selection.connect_selection_changed(move |_, _, _| {
            call(&mut |this| {
                this.show_buttons();
                if let Some(f) = &*this.0.on_select.borrow() {
                    f();
                }
            })
        });
        let (call, menu) = (with.clone(), popover.clone());
        upload_files.connect_clicked(move |_| {
            menu.popdown();
            call(&mut |this| this.choose_upload(false));
        });
        let (call, menu) = (with.clone(), popover);
        upload_folder.connect_clicked(move |_| {
            menu.popdown();
            call(&mut |this| this.choose_upload(true));
        });
        let call = with.clone();
        let download = this.0.download.clone();
        download.connect_clicked(move |_| call(&mut |this| this.choose_download()));
        let call = with.clone();
        this.0
            .transfers
            .connect_changed(move || call(&mut |this| this.changed()));
        let call = with.clone();
        this.0.transfers.connect_finished(move |upload| {
            // What was uploaded is in the folder now.
            if upload {
                call(&mut |this| this.go(Target::Reload));
            }
        });
        // Files of the file manager, dropped on the list. The column of this
        // computer takes drops of the other column only (`accept_drops_from`).
        let drop = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        // Its own rows are refused before anything is fetched for them.
        let inner = Rc::downgrade(&this.0);
        let action = move || match inner.upgrade() {
            Some(inner) if !inner.dragging.get() => gdk::DragAction::COPY,
            _ => gdk::DragAction::empty(),
        };
        let allowed = action.clone();
        drop.connect_enter(move |_, _, _| allowed());
        drop.connect_motion(move |_, _, _| action());
        let call = with.clone();
        drop.connect_drop(move |_, value, _, _| {
            let Ok(files) = value.get::<gdk::FileList>() else {
                return false;
            };
            let paths: Vec<PathBuf> = files.files().iter().filter_map(|f| f.path()).collect();
            let mut taken = false;
            call(&mut |this| taken = this.upload(paths.clone()));
            taken
        });
        if !this.0.local {
            this.0.list.add_controller(drop);
        }
        // Rows, dragged to the file manager.
        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::COPY)
            .build();
        let call = with.clone();
        drag.connect_prepare(move |_, _, _| {
            let mut provider = None;
            call(&mut |this| provider = this.drag_content());
            provider
        });
        let call = with.clone();
        drag.connect_drag_begin(move |_, _| call(&mut |this| this.0.dragging.set(true)));
        let call = with;
        drag.connect_drag_end(move |_, _, _| call(&mut |this| this.0.dragging.set(false)));
        this.0.list.add_controller(drag);
        this.connect_changes(&create_file, &factory);
        this.show_sort();
        this
    }

    /// The tools that change the server: buttons, keys, the menu of a right
    /// click on a row, and its actions.
    fn connect_changes(&self, create_file: &gtk::Button, factory: &gtk::SignalListItemFactory) {
        let weak = Rc::downgrade(&self.0);
        let call = move |run: fn(&Self)| {
            let weak = weak.clone();
            move || {
                if let Some(inner) = weak.upgrade() {
                    run(&Self(inner));
                }
            }
        };
        let run = call(|this| this.make_file());
        create_file.connect_clicked(move |_| run());
        let run = call(|this| this.make_file());
        self.0.file_name.connect_activate(move |_| run());
        let run = call(|this| this.delete_selected());
        self.0.delete.connect_clicked(move |_| run());
        let entries: [(&str, Run); 6] = [
            ("download", |this| this.choose_download()),
            ("rename", |this| this.rename_selected()),
            ("permissions", |this| this.permissions_selected()),
            ("delete", |this| this.delete_selected()),
            ("new-file", |this| this.0.new_file.popup()),
            ("new-folder", |this| this.0.new_folder.popup()),
        ];
        for (name, run) in entries {
            let action = gio::SimpleAction::new(name, None);
            let run = call(run);
            action.connect_activate(move |_, _| run());
            self.0.actions.add_action(&action);
        }
        self.0
            .root
            .insert_action_group("files", Some(&self.0.actions));
        self.0.menu.set_parent(&self.0.root);
        // A popover must be detached before its parent is destroyed.
        let menu = self.0.menu.downgrade();
        self.0.root.connect_destroy(move |_| {
            if let Some(menu) = menu.upgrade() {
                menu.unparent();
            }
        });
        // Delete and F2 on the list.
        let keys = gtk::EventControllerKey::new();
        let weak = Rc::downgrade(&self.0);
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            let Some(inner) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let this = Self(inner);
            // Caps Lock and Num Lock do not count.
            let held = gdk::ModifierType::CONTROL_MASK
                | gdk::ModifierType::ALT_MASK
                | gdk::ModifierType::SHIFT_MASK
                | gdk::ModifierType::SUPER_MASK
                | gdk::ModifierType::META_MASK;
            if modifiers.intersects(held) {
                return glib::Propagation::Proceed;
            }
            match key {
                gdk::Key::Delete | gdk::Key::KP_Delete => this.delete_selected(),
                gdk::Key::F2 => this.rename_selected(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.0.list.add_controller(keys);
        // A right click selects its row, unless it is selected already, and
        // opens the menu there.
        let weak = Rc::downgrade(&self.0);
        factory.connect_setup(move |_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let Some(row) = item.child() else { return };
            let click = gtk::GestureClick::builder()
                .button(gdk::BUTTON_SECONDARY)
                .build();
            let (weak, item) = (weak.clone(), item.downgrade());
            click.connect_pressed(move |click, _, x, y| {
                let (Some(inner), Some(item)) = (weak.upgrade(), item.upgrade()) else {
                    return;
                };
                let this = Self(inner);
                // Nothing of it is for the files of this computer.
                if this.0.local {
                    return;
                }
                let position = item.position();
                if !this.0.selection.is_selected(position) {
                    this.0.selection.select_item(position, true);
                }
                let Some(row) = click.widget() else { return };
                let point =
                    row.compute_point(&this.0.root, &gtk::graphene::Point::new(x as f32, y as f32));
                this.show_menu(point.map(|p| (p.x() as i32, p.y() as i32)));
            });
            row.add_controller(click);
        });
    }

    /// Opens the menu of rows where the click was.
    fn show_menu(&self, at: Option<(i32, i32)>) {
        self.show_buttons();
        if let Some((x, y)) = at {
            self.0
                .menu
                .set_pointing_to(Some(&gdk::Rectangle::new(x, y, 1, 1)));
        }
        self.0.menu.popup();
    }

    /// The transfers of this browser, to be shown elsewhere.
    pub fn transfers(&self) -> &TransferPanel {
        &self.0.transfers
    }

    /// Called with the browser when a file is double-clicked; it is selected
    /// alone then.
    pub fn connect_file_activated(&self, f: impl Fn(&Self) + 'static) {
        *self.0.on_file.borrow_mut() = Some(Box::new(f));
    }

    /// Called when the selection changes.
    pub fn connect_selection_changed(&self, f: impl Fn() + 'static) {
        *self.0.on_select.borrow_mut() = Some(Box::new(f));
    }

    /// Whether anything is selected.
    pub fn has_selection(&self) -> bool {
        self.0.selection.selection().size() > 0
    }

    /// The folder that is shown, as a path of this computer: for the column
    /// of this computer.
    pub fn local_folder(&self) -> Option<PathBuf> {
        let current = self.0.state.borrow().current.clone()?;
        Some(crate::sftp::local::path_of(&current))
    }

    /// The selected entries as paths of this computer: for the column of
    /// this computer.
    pub fn selected_paths(&self) -> Vec<PathBuf> {
        let Some((folder, entries)) = self.selected() else {
            return Vec::new();
        };
        let folder = crate::sftp::local::path_of(&folder);
        entries
            .iter()
            .map(|entry| folder.join(crate::sftp::local::path_of(&entry.name)))
            .collect()
    }

    /// Reads the folder that is shown again.
    pub fn reload(&self) {
        self.go(Target::Reload);
    }

    /// Takes rows dragged out of `peer` and calls `dropped` instead of
    /// fetching them: a files tab downloads them into this column. Nothing
    /// else is taken.
    pub fn accept_drops_from(&self, peer: &Self, dropped: impl Fn() + 'static) {
        let formats = gdk::ContentFormats::for_type(gdk::FileList::static_type());
        let target = gtk::DropTargetAsync::new(Some(formats), gdk::DragAction::COPY);
        let from = Rc::downgrade(&peer.0);
        let dragging = move || from.upgrade().is_some_and(|peer| peer.dragging.get());
        let accepts = dragging.clone();
        target.connect_accept(move |_, _| accepts());
        let allowed = dragging.clone();
        target.connect_drag_enter(move |_, _, _, _| {
            if allowed() {
                gdk::DragAction::COPY
            } else {
                gdk::DragAction::empty()
            }
        });
        target.connect_drop(move |_, drop, _, _| {
            // The rows are not read: that would download them to the cache.
            if !dragging() {
                return false;
            }
            dropped();
            drop.finish(gdk::DragAction::COPY);
            true
        });
        self.0.list.add_controller(target);
    }

    /// For the status bar.
    pub fn transfer_status(&self) -> Option<String> {
        self.0.transfers.status()
    }

    /// Uploads files and folders of this computer into the folder that is shown.
    /// False if that is not possible now.
    pub fn upload(&self, files: Vec<PathBuf>) -> bool {
        self.upload_waiting(files).is_some()
    }

    /// The same, with the answer that tells how it ended.
    pub fn upload_waiting(
        &self,
        files: Vec<PathBuf>,
    ) -> Option<tokio::sync::oneshot::Receiver<Option<Summary>>> {
        let state = self.0.state.borrow();
        let (Some(client), Some(into)) = (state.client.clone(), state.current.clone()) else {
            return None;
        };
        drop(state);
        if files.is_empty() || self.0.dragging.get() {
            return None;
        }
        Some(
            self.0
                .transfers
                .add(client, Request::Upload { files, into }),
        )
    }

    /// Downloads what is selected into a new folder of the cache, for
    /// another server (GitHub issue 49): that folder and the files that
    /// arrived. The folder is the caller's to remove.
    pub async fn fetch_selected(&self) -> Option<(PathBuf, Vec<PathBuf>)> {
        let items = self.selected_items()?;
        self.fetch_into_cache(items).await
    }

    /// Whether these are the files of this computer.
    pub fn is_local(&self) -> bool {
        self.0.local
    }

    /// Shows "Open in Two Columns", which calls `f`.
    pub fn connect_two_columns(&self, f: impl Fn() + 'static) {
        self.0.columns.set_visible(true);
        self.0.columns.connect_clicked(move |_| f());
    }

    /// Downloads what is selected into a folder of this computer. The answer
    /// tells how it ended.
    pub fn download(
        &self,
        into: PathBuf,
    ) -> Option<tokio::sync::oneshot::Receiver<Option<Summary>>> {
        let client = self.0.state.borrow().client.clone()?;
        let items = self.selected_items()?;
        Some(
            self.0
                .transfers
                .add(client, Request::Download { items, into }),
        )
    }

    fn selected_items(&self) -> Option<Vec<Item>> {
        let (folder, entries) = self.selected()?;
        let items: Vec<Item> = entries
            .into_iter()
            .map(|entry| Item {
                folder: folder.clone(),
                name: entry.name,
                kind: entry.attributes.kind,
            })
            .collect();
        (!items.is_empty()).then_some(items)
    }

    fn window(&self) -> Option<gtk::Window> {
        self.0.root.root().and_downcast()
    }

    fn choose_upload(&self, folder: bool) {
        let dialog = gtk::FileDialog::builder().modal(true).build();
        let (window, this) = (self.window(), self.clone());
        glib::spawn_future_local(async move {
            let chosen = if folder {
                dialog.select_multiple_folders_future(window.as_ref()).await
            } else {
                dialog.open_multiple_future(window.as_ref()).await
            };
            // An error is the user closing the dialog.
            if let Ok(files) = chosen {
                let files = files.iter::<gio::File>().flatten();
                this.upload(files.filter_map(|file| file.path()).collect());
            }
        });
    }

    fn choose_download(&self) {
        let dialog = gtk::FileDialog::builder().modal(true).build();
        let downloads = glib::user_special_dir(glib::UserDirectory::Downloads);
        if let Some(folder) = downloads {
            dialog.set_initial_folder(Some(&gio::File::for_path(folder)));
        }
        let (window, this) = (self.window(), self.clone());
        glib::spawn_future_local(async move {
            let chosen = dialog.select_folder_future(window.as_ref()).await;
            if let Some(into) = chosen.ok().and_then(|folder| folder.path()) {
                let _ = this.download(into);
            }
        });
    }

    /// What a drag out of the list offers: the selected entries as files of this
    /// computer, which are downloaded when the target asks for them.
    fn drag_content(&self) -> Option<gdk::ContentProvider> {
        if self.0.local {
            let paths = self.selected_paths();
            if paths.is_empty() {
                return None;
            }
            let files: Vec<gio::File> = paths.iter().map(gio::File::for_path).collect();
            let list = gdk::FileList::from_array(&files);
            return Some(gdk::ContentProvider::for_value(&list.to_value()));
        }
        let items = self.selected_items()?;
        let this = self.clone();
        let fetch: Rc<RefCell<Fetch>> = Rc::default();
        let provider = RemoteFiles::default();
        let start = move || -> Fetching {
            let (this, items, fetch) = (this.clone(), items.clone(), fetch.clone());
            Box::pin(async move {
                // A target may ask more than once, also before the first answer.
                let wait = match &mut *fetch.borrow_mut() {
                    Fetch::Done(paths) => return paths.clone(),
                    Fetch::Running(waiting) => {
                        let (tell, told) = tokio::sync::oneshot::channel();
                        waiting.push(tell);
                        Some(told)
                    }
                    state @ Fetch::Idle => {
                        *state = Fetch::Running(Vec::new());
                        None
                    }
                };
                if let Some(told) = wait {
                    return told.await.ok().flatten();
                }
                // If the target gives up, whoever waits hears of it.
                let mut guard = FetchGuard(fetch.clone(), false);
                let paths = this.fetch_dragged(items).await;
                let old = std::mem::replace(&mut *fetch.borrow_mut(), Fetch::Done(paths.clone()));
                guard.1 = true;
                drop(guard);
                if let Fetch::Running(waiting) = old {
                    for tell in waiting {
                        let _ = tell.send(paths.clone());
                    }
                }
                paths
            })
        };
        *provider.imp().fetch.borrow_mut() = Some(Box::new(start));
        Some(provider.upcast())
    }

    /// Downloads dragged entries into a new folder of the cache and returns the
    /// files that arrived.
    async fn fetch_dragged(&self, items: Vec<Item>) -> Option<Vec<PathBuf>> {
        self.fetch_into_cache(items).await.map(|(_, paths)| paths)
    }

    /// Downloads entries into a new folder of the cache: the folder and the
    /// files that arrived.
    async fn fetch_into_cache(&self, items: Vec<Item>) -> Option<(PathBuf, Vec<PathBuf>)> {
        let into = io::run(drag_folder()).await??;
        let client = self.0.state.borrow().client.clone()?;
        let names: Vec<_> = items
            .iter()
            .filter_map(|i| remote::local_name(&i.name))
            .collect();
        let request = Request::Download {
            items,
            into: into.clone(),
        };
        let added = self.0.transfers.add(client, request);
        added.await.ok()??;
        io::run(async move {
            let mut paths = Vec::new();
            for name in names {
                let path = into.join(name);
                if tokio::fs::try_exists(&path).await.unwrap_or(false) {
                    paths.push(path);
                }
            }
            (into, paths)
        })
        .await
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.0.root
    }

    /// Called whenever the folder or the following changes.
    pub fn connect_changed(&self, f: impl Fn() + 'static) {
        *self.0.on_change.borrow_mut() = Some(Box::new(f));
    }

    /// Connects, unless that has happened, and shows the first folder.
    pub fn start(&self) {
        let fresh = {
            let state = self.0.state.borrow();
            state.current.is_none() && !state.started
        };
        if fresh {
            let claimed = self.0.state.borrow().claimed.clone();
            match claimed {
                Some(path) if self.0.follow.is_active() => self.go(Target::Path(path.into())),
                _ => self.go(Target::Start),
            }
        }
    }

    /// Uses this connection instead of the command.
    pub fn set_client(&self, client: Client) {
        *self.0.spare.borrow_mut() = Some(client);
    }

    /// The browser of a tab of its own, without a terminal to follow.
    pub fn without_terminal(&self) {
        if let Some(row) = self.0.follow.parent() {
            row.set_visible(false);
        }
        self.0.hint.set_visible(false);
    }

    /// Starts, or reads the folder again if it had started: after the
    /// connection came back, the listing may be old.
    pub fn start_or_reload(&self) {
        if self.0.state.borrow().started {
            self.go(Target::Reload);
        } else {
            self.start();
        }
    }

    /// The folder that the shell of the terminal reports, or that it stopped
    /// reporting one. A claim of whatever runs in the terminal: it only chooses
    /// the folder to show.
    pub fn directory_claimed(&self, path: Option<&str>) {
        let path = path.map(str::to_owned);
        let (same, started) = {
            let mut state = self.0.state.borrow_mut();
            let same = state.claimed == path;
            state.claimed = path.clone();
            (same, state.started)
        };
        // A shell reports its folder with every prompt.
        if let (false, Some(path)) = (same, path) {
            self.0.hint.set_visible(false);
            if self.0.follow.is_active() && started {
                self.go(Target::Path(path.into_bytes()));
            }
        }
        if !same {
            self.changed();
        }
    }

    /// The tab is gone: the connection ends, and whatever still runs is dropped.
    pub fn close(&self) {
        let mut state = self.0.state.borrow_mut();
        state.closed = true;
        state.client = None;
        state.next = None;
        drop(state);
        // With it its connections and the password they log in with.
        self.0.spare.borrow_mut().take();
        self.0.transfers.cancel_all();
        // The files that were opened go with the tab.
        self.0.opened.close();
        // A question about a change goes as well; that counts as no.
        let question = self.0.question.borrow().clone();
        if let Some(question) = question {
            // `close`, not `force_close`: only it gives the close response,
            // which ends the wait for the answer.
            question.close();
        }
    }

    /// Turns following the terminal folder on or off.
    pub fn set_following(&self, on: bool) {
        self.0.quiet.set(true);
        self.0.follow.set_active(on);
        self.0.quiet.set(false);
    }

    /// Called when the user turns following on or off.
    pub fn connect_follow_toggled(&self, f: impl Fn(bool) + 'static) {
        *self.0.on_follow.borrow_mut() = Some(Box::new(f));
    }

    /// A note above the list, such as why a setting was not stored.
    pub fn show_note(&self, text: &str) {
        self.show_message(text);
    }

    /// Without keeping it alive.
    pub fn downgrade(&self) -> WeakBrowser {
        WeakBrowser(Rc::downgrade(&self.0))
    }

    /// The server as the tab names it.
    pub fn set_server_name(&self, name: &str) {
        self.0.server_name.replace(name.to_owned());
    }

    /// The browser of the sidebar: ".." first, and a double click on a file
    /// opens it with a program of this computer.
    pub fn set_sidebar(&self) {
        self.0.sidebar.set(true);
    }

    /// The folder that follows the terminal, for the status bar: only while the
    /// shell reports one.
    pub fn following(&self) -> Option<String> {
        let state = self.0.state.borrow();
        let current = state.current.as_ref()?;
        let follows = self.0.follow.is_active() && state.claimed.is_some();
        follows.then(|| remote::display(current))
    }

    /// The entries that are selected, with the folder they are in.
    pub fn selected(&self) -> Option<(Vec<u8>, Vec<Entry>)> {
        let current = self.0.state.borrow().current.clone()?;
        let count = self.0.store.n_items();
        let entries = (0..count)
            .filter(|&i| self.0.selection.is_selected(i))
            .filter_map(|i| self.entry_at(i))
            .filter(|entry| !is_parent(entry))
            .collect();
        Some((current, entries))
    }

    fn entry_at(&self, position: u32) -> Option<Entry> {
        let object = self
            .0
            .store
            .item(position)
            .and_downcast::<glib::BoxedAnyObject>()?;
        let entry = object.borrow::<Entry>().clone();
        Some(entry)
    }

    fn changed(&self) {
        if let Some(f) = &*self.0.on_change.borrow() {
            f();
        }
    }

    fn go_up(&self) {
        let current = self.0.state.borrow().current.clone();
        if let Some(current) = current {
            self.go(Target::Path(remote::parent(&current)));
        }
    }

    fn go_typed(&self) {
        let current = self
            .0
            .state
            .borrow()
            .current
            .clone()
            .unwrap_or_else(|| b"/".to_vec());
        let text = self.0.path.text();
        // What is shown may differ from the real name, which need not be text.
        if text == remote::display(&current) {
            return self.go(Target::Reload);
        }
        match remote::typed_path(&current, &text) {
            Some(path) => self.go(Target::Path(path)),
            None => self.show_path(),
        }
    }

    /// Goes where the shell says it is, or explains why that is not known.
    fn sync(&self) {
        let claimed = self.0.state.borrow().claimed.clone();
        match claimed {
            Some(path) => self.go(Target::Path(path.into_bytes())),
            None => self.0.hint.set_visible(true),
        }
    }

    fn sort_by(&self, key: SortKey) {
        let (current, descending) = self.0.sort.get();
        self.0.sort.set((key, current == key && !descending));
        self.show_sort();
        self.show();
    }

    fn show_sort(&self) {
        let (key, descending) = self.0.sort.get();
        for (button, own) in self.0.headers.iter().zip(KEYS) {
            // Before or after the text, as the column is aligned.
            let content = button.child();
            let image = [
                content.as_ref().and_then(|c| c.first_child()),
                content.as_ref().and_then(|c| c.last_child()),
            ]
            .into_iter()
            .flatten()
            .find_map(|w| w.downcast::<gtk::Image>().ok());
            if let Some(image) = image {
                let icon = if descending {
                    crate::icons::PAN_DOWN
                } else {
                    crate::icons::PAN_UP
                };
                // Only the column that sorts shows one; the others no empty
                // image, which takes no room either.
                image.set_icon_name((own == key).then_some(icon));
                image.set_visible(own == key);
            }
        }
    }

    /// Opens a row: a folder is entered, and so is a link that leads to one.
    fn open(&self, position: u32) {
        let (Some(entry), Some(current)) = (
            self.entry_at(position),
            self.0.state.borrow().current.clone(),
        ) else {
            return;
        };
        if is_parent(&entry) {
            return self.go_up();
        }
        let path = remote::join(&current, &entry.name);
        match entry.attributes.kind {
            Kind::Directory => self.go(Target::Path(path)),
            // In the sidebar a link to a file opens that file.
            Kind::Link if self.0.sidebar.get() => self.open_link(current, entry, path),
            Kind::Link => self.go(Target::Link(path)),
            Kind::File if self.0.sidebar.get() => self.open_locally(current, entry, Kind::File),
            Kind::File => {
                let hook = self.0.on_file.borrow();
                let Some(f) = &*hook else { return };
                // A row outside the selection goes alone; Enter on a
                // selection takes all of it.
                if !self.0.selection.is_selected(position) {
                    self.0.selection.select_item(position, true);
                }
                f(self);
            }
            Kind::Other => {}
        }
    }

    /// Asks a question about a change of the server; `true` for `yes`.
    /// Nothing changes without that answer: no window, closed, or any other
    /// answer is no.
    async fn confirm(&self, heading: &str, body: &str, yes: (&str, &str), danger: bool) -> bool {
        if self.0.root.root().is_none() {
            return false;
        }
        // Plain text: names come from the server.
        let dialog = adw::AlertDialog::new(Some(heading), Some(body));
        dialog.add_responses(&[("cancel", &gettext("Cancel")), yes]);
        let appearance = if danger {
            adw::ResponseAppearance::Destructive
        } else {
            adw::ResponseAppearance::Suggested
        };
        dialog.set_response_appearance(yes.0, appearance);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        self.0.question.replace(Some(dialog.clone()));
        let answer = dialog.choose_future(Some(&self.0.root)).await;
        self.0.question.replace(None);
        answer == yes.0 && !self.0.state.borrow().closed
    }

    /// Deletes what is selected, after asking, and for folders with content
    /// after asking again.
    fn delete_selected(&self) {
        let Some((folder, entries)) = self.selected() else {
            return;
        };
        let client = self.0.state.borrow().client.clone();
        let (Some(client), false, false) = (client, entries.is_empty(), self.0.local) else {
            return;
        };
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            let Some(this) = weak.upgrade().map(Self) else {
                return;
            };
            let names: Vec<String> = entries.iter().map(|e| remote::display(&e.name)).collect();
            let (heading, body) = delete_question(&names);
            let yes = ("delete", gettext("Delete"));
            if !this.confirm(&heading, &body, (yes.0, &yes.1), true).await {
                return;
            }
            // Folders with content ask again, with the number of entries.
            let chosen: Vec<(Vec<u8>, Kind)> = entries
                .iter()
                .map(|e| (e.name.clone(), e.attributes.kind))
                .collect();
            // Which of them go with what they hold: only those counted with
            // content, after the second yes.
            let mut deep = vec![false; chosen.len()];
            if chosen.iter().any(|(_, kind)| *kind == Kind::Directory) {
                let (counter, at, chosen) = (client.clone(), folder.clone(), chosen.clone());
                let counted = io::run(async move {
                    let base = crate::remote_ops::base(&counter, &at).await?;
                    crate::remote_ops::count_below(&counter, &base, &chosen).await
                })
                .await;
                let counts = match counted {
                    Some(Ok(counts)) => counts,
                    Some(Err(Error::TooMuch)) => {
                        return this.show_message(&too_many());
                    }
                    Some(Err(error)) => return this.show_message(&error.message()),
                    None => return this.show_message(&Error::Closed.message()),
                };
                let count: u64 = counts.iter().sum();
                if count > 0 {
                    let heading = gettext("Delete Everything in Them?");
                    let body = if count == 1 {
                        gettext(
                            "What you chose holds one entry. It is deleted from the server, and there is no trash there.",
                        )
                    } else {
                        gettext("What you chose holds {count} entries. All of them are deleted from the server, and there is no trash there.")
                            .replace("{count}", &count.to_string())
                    };
                    let yes = ("delete-all", gettext("Delete All"));
                    if !this.confirm(&heading, &body, (yes.0, &yes.1), true).await {
                        return;
                    }
                    deep = counts.iter().map(|&count| count > 0).collect();
                }
            }
            // A folder that was empty when counted is only removed if it
            // still is, also next to one with content.
            this.0.spinner.start();
            let done = io::run(async move {
                let base = crate::remote_ops::base(&client, &folder).await?;
                for ((name, kind), deep) in chosen.into_iter().zip(deep) {
                    let path = remote::join(&base, &name);
                    crate::remote_ops::delete(&client, &path, kind, deep).await?;
                }
                Ok::<(), Error>(())
            })
            .await;
            this.0.spinner.stop();
            match done {
                Some(Ok(())) => {}
                Some(Err(Error::TooMuch)) => this.show_message(
                    &gettext("The delete stopped after {count} entries; the rest stays.")
                        .replace("{count}", &crate::remote_ops::MAX_ENTRIES.to_string()),
                ),
                Some(Err(error)) => this.show_message(&error.message()),
                None => this.show_message(&Error::Closed.message()),
            }
            this.go(Target::Reload);
        });
    }

    /// Makes the file named in the popover of "New file"; an existing one is
    /// never overwritten.
    #[rustfmt::skip]
    fn make_file(&self) {
        let typed = self.0.file_name.text();
        let Some(name) = remote::new_folder_name(&typed) else {
            self.show_message(&gettext("A file name cannot be empty, \".\" or \"..\", longer than 255 bytes, or contain \"/\", \"\\\" or control characters."));
            return;
        };
        let (client, current) = {
            let state = self.0.state.borrow();
            (state.client.clone(), state.current.clone())
        };
        let (Some(client), Some(current)) = (client, current) else {
            return;
        };
        if self.0.making.replace(true) {
            return;
        }
        let path = remote::join(&current, &name);
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            let made = io::run(async move { crate::remote_ops::new_file(&client, &path).await }).await;
            let Some(this) = weak.upgrade().map(Self) else { return };
            this.0.making.set(false);
            match made {
                Some(Ok(())) => {
                    this.0.new_file.popdown();
                    this.0.file_name.set_text("");
                    this.0.state.borrow_mut().made = Some((current, name));
                    this.go(Target::Reload);
                }
                Some(Err(error)) => this.show_message(&error.message()),
                None => this.show_message(&Error::Closed.message()),
            }
        });
    }

    /// Renames the one selected entry to a name that is free.
    fn rename_selected(&self) {
        let Some((folder, entries)) = self.selected() else {
            return;
        };
        let client = self.0.state.borrow().client.clone();
        let (Some(client), [entry], false) = (client, entries.as_slice(), self.0.local) else {
            return;
        };
        let old = entry.name.clone();
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            let Some(this) = weak.upgrade().map(Self) else {
                return;
            };
            let shown = remote::display(&old);
            let field = gtk::Entry::builder()
                .text(&shown)
                .activates_default(true)
                .build();
            let heading = gettext("Rename “{name}”").replace("{name}", &shown);
            let dialog =
                adw::AlertDialog::new(Some(&heading), Some(&gettext("New name on the server:")));
            dialog.set_extra_child(Some(&field));
            dialog.add_responses(&[
                ("cancel", &gettext("Cancel")),
                ("rename", &gettext("Rename")),
            ]);
            dialog.set_response_appearance("rename", adw::ResponseAppearance::Suggested);
            dialog.set_default_response(Some("rename"));
            dialog.set_close_response("cancel");
            this.0.question.replace(Some(dialog.clone()));
            let answer = dialog.choose_future(Some(&this.0.root)).await;
            this.0.question.replace(None);
            if answer != "rename" || this.0.state.borrow().closed {
                return;
            }
            // Unchanged: the field may show the name only as far as it can
            // be shown, which must not become the new one.
            if field.text() == shown {
                return;
            }
            let Some(name) = remote::new_folder_name(&field.text()) else {
                return this.show_message(&gettext("That is not a name for the server."));
            };
            if name == old {
                return;
            }
            let (from, to) = (remote::join(&folder, &old), remote::join(&folder, &name));
            let done =
                io::run(async move { crate::remote_ops::rename(&client, &from, &to).await }).await;
            match done {
                Some(Ok(())) => {
                    this.0.state.borrow_mut().made = Some((folder, name));
                    this.go(Target::Reload);
                }
                Some(Err(error)) => this.show_message(&error.message()),
                None => this.show_message(&Error::Closed.message()),
            }
        });
    }

    /// Sets reading, writing and running of the one selected file or folder.
    fn permissions_selected(&self) {
        let Some((folder, entries)) = self.selected() else {
            return;
        };
        let client = self.0.state.borrow().client.clone();
        let (Some(client), [entry], false) = (client, entries.as_slice(), self.0.local) else {
            return;
        };
        if !matches!(entry.attributes.kind, Kind::File | Kind::Directory) {
            return;
        }
        let path = remote::join(&folder, &entry.name);
        let shown = remote::display(&entry.name);
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            let Some(this) = weak.upgrade().map(Self) else {
                return;
            };
            // As it is now.
            let (asker, at) = (client.clone(), path.clone());
            let found = io::run(async move { asker.lstat(&at).await }).await;
            let mode = match found {
                Some(Ok(found)) if found.kind == Kind::Link => {
                    return this.show_message(&gettext("A link has no permissions of its own."));
                }
                Some(Ok(found)) => match found.mode {
                    Some(mode) => mode,
                    // Empty boxes would take rights away and lose the
                    // special bits.
                    None => {
                        return this.show_message(&crate::remote_ops::unknown_permissions());
                    }
                },
                Some(Err(error)) => return this.show_message(&error.message()),
                None => return this.show_message(&Error::Closed.message()),
            };
            let (grid, boxes) = permission_grid(mode);
            let heading = gettext("Permissions of “{name}”").replace("{name}", &shown);
            let dialog = adw::AlertDialog::new(Some(&heading), None);
            dialog.set_extra_child(Some(&grid));
            dialog.add_responses(&[("cancel", &gettext("Cancel")), ("apply", &gettext("Apply"))]);
            dialog.set_response_appearance("apply", adw::ResponseAppearance::Suggested);
            dialog.set_default_response(Some("cancel"));
            dialog.set_close_response("cancel");
            this.0.question.replace(Some(dialog.clone()));
            let answer = dialog.choose_future(Some(&this.0.root)).await;
            this.0.question.replace(None);
            if answer != "apply" || this.0.state.borrow().closed {
                return;
            }
            let bits = boxes
                .iter()
                .enumerate()
                .filter(|(_, b)| b.is_active())
                .fold(0, |bits, (i, _)| bits | (0o400 >> i));
            let done =
                io::run(
                    async move { crate::remote_ops::set_permissions(&client, &path, bits).await },
                )
                .await;
            match done {
                Some(Ok(_)) => this.go(Target::Reload),
                Some(Err(error)) => this.show_message(&error.message()),
                None => this.show_message(&Error::Closed.message()),
            }
        });
    }

    /// A link: entered if it leads to a folder, opened if to a file.
    fn open_link(&self, current: Vec<u8>, entry: Entry, path: Vec<u8>) {
        let Some(client) = self.0.state.borrow().client.clone() else {
            return;
        };
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            let target = io::run(async move { client.stat(&path).await.map(|a| (a, path)) }).await;
            let Some(inner) = weak.upgrade() else { return };
            let this = Self(inner);
            match target {
                Some(Ok((found, path))) if found.kind == Kind::Directory => {
                    this.go(Target::Link(path));
                }
                Some(Ok((found, _))) if found.kind == Kind::File => {
                    // What it points to now, under the name of the link,
                    // which the download follows once.
                    let entry = Entry {
                        attributes: found,
                        ..entry
                    };
                    this.open_locally(current, entry, Kind::Link);
                }
                Some(Err(error)) => this.show_message(&error.message()),
                _ => {}
            }
        });
    }

    /// Downloads a file into the cache folder of this browser and opens it
    /// with the program of the desktop (`crate::opened`).
    fn open_locally(&self, folder: Vec<u8>, entry: Entry, kind: Kind) {
        let Some(client) = self.0.state.borrow().client.clone() else {
            return;
        };
        let Some(local_name) = remote::local_name(&entry.name) else {
            self.show_message(&gettext("This name cannot be a name of a file here."));
            return;
        };
        let weak = Rc::downgrade(&self.0);
        let opened = self.0.opened.clone();
        glib::spawn_future_local(async move {
            let Some(into) = opened.new_folder().await else {
                if let Some(inner) = weak.upgrade() {
                    Self(inner).show_message(&gettext("The cache folder cannot be made."));
                }
                return;
            };
            let request = Request::Download {
                items: vec![Item {
                    folder: folder.clone(),
                    name: entry.name.clone(),
                    kind,
                }],
                into: into.clone(),
            };
            let Some(added) = weak
                .upgrade()
                .map(|inner| inner.transfers.add(client, request))
            else {
                return;
            };
            // Cancelled, failed or left out: the panel says why.
            let Ok(Some(summary)) = added.await else {
                return;
            };
            if summary.files != 1 {
                return;
            }
            let owner: std::rc::Weak<dyn crate::opened::Owner> = weak.clone();
            let remote = (entry.attributes.size, entry.attributes.modified);
            let local = into.join(local_name);
            if let Err(text) = opened.open(owner, local, folder, entry.name, remote).await {
                if let Some(inner) = weak.upgrade() {
                    Self(inner).show_message(&text);
                }
            }
        });
    }

    fn go(&self, target: Target) {
        let (client, current) = {
            let mut state = self.0.state.borrow_mut();
            if state.closed {
                return;
            }
            if state.running {
                state.next = Some(target);
                return;
            }
            state.running = true;
            state.started = true;
            #[cfg(test)]
            {
                state.asked += 1;
            }
            (state.client.clone(), state.current.clone())
        };
        let (path, link) = match target {
            Target::Start => (b".".to_vec(), false),
            Target::Path(path) => (path, false),
            Target::Link(path) => (path, true),
            Target::Reload => (current.clone().unwrap_or_else(|| b".".to_vec()), false),
        };
        let command = (self.0.command)();
        let spare = self.0.spare.borrow().clone();
        self.0.spinner.start();
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            let work = async move {
                let client = match client {
                    Some(client) => client,
                    None => match (spare, command) {
                        (Some(spare), _) => spare,
                        (None, Some(command)) => match Client::start(&command).await {
                            Ok(client) => client,
                            Err(error) => return (None, Err(Some(error))),
                        },
                        (None, None) => return (None, Err(None)),
                    },
                };
                let listing = async {
                    if link && client.stat(&path).await?.kind != Kind::Directory {
                        return Ok(None);
                    }
                    let real = client.real_path(&path).await?;
                    let entries = client.list(&real).await?;
                    Ok(Some((real, entries)))
                };
                let listing: Result<_, Error> = listing.await;
                (Some(client), listing.map_err(Some))
            };
            let (client, result) = io::run(work)
                .await
                .unwrap_or((None, Err(Some(Error::Closed))));
            let Some(inner) = weak.upgrade() else { return };
            let this = Self(inner);
            let mut state = this.0.state.borrow_mut();
            state.running = false;
            if state.closed {
                return;
            }
            // A connection that is gone is opened again at the next try.
            state.client = match &result {
                Err(Some(Error::Closed | Error::Timeout | Error::Protocol)) => None,
                _ => client,
            };
            // Something newer was asked for meanwhile; this answer is not shown.
            if let Some(next) = state.next.take() {
                drop(state);
                return this.go(next);
            }
            this.0.spinner.stop();
            match result {
                Ok(Some((real, entries))) => {
                    let same = state.current.as_ref() == Some(&real);
                    // A folder just made is selected, if it is in this one.
                    let made = state.made.take().filter(|(folder, _)| *folder == real);
                    state.current = Some(real);
                    state.entries = entries;
                    drop(state);
                    this.0.message.set_visible(false);
                    // A folder that is only read again keeps its place and
                    // selection.
                    let selected = match made {
                        Some((_, name)) => vec![name],
                        None if same => this.selected_names(),
                        None => Vec::new(),
                    };
                    this.show();
                    this.select_names(&selected);
                    if !same && this.0.store.n_items() > 0 {
                        this.0.list.scroll_to(0, gtk::ListScrollFlags::NONE, None);
                    }
                }
                Ok(None) => drop(state),
                Err(error) => {
                    drop(state);
                    let text = match error {
                        Some(error) => error.message(),
                        None => gettext("SFTP needs the shared connection of this tab."),
                    };
                    this.0.message.set_label(&text);
                    this.0.message.set_visible(true);
                    this.show_path();
                }
            }
            this.changed();
        });
    }

    /// Makes the folder typed into the popover of "New folder" in the folder
    /// that is shown, and shows it selected.
    #[rustfmt::skip]
    fn make_folder(&self) {
        let typed = self.0.folder_name.text();
        let Some(name) = remote::new_folder_name(&typed) else {
            self.show_message(&gettext("A folder name cannot be empty, \".\" or \"..\", longer than 255 bytes, or contain \"/\", \"\\\" or control characters."));
            return;
        };
        let (client, current) = {
            let state = self.0.state.borrow();
            (state.client.clone(), state.current.clone())
        };
        let (Some(client), Some(current)) = (client, current) else {
            return;
        };
        // One at a time: a second click would only be refused as "exists".
        if self.0.making.replace(true) {
            return;
        }
        let path = remote::join(&current, &name);
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            let made = io::run(async move { client.make_dir(&path).await }).await;
            let Some(inner) = weak.upgrade() else { return };
            let this = Self(inner);
            this.0.making.set(false);
            match made {
                Some(Ok(())) => {
                    // The name stays in the field until the folder is there.
                    this.0.new_folder.popdown();
                    this.0.folder_name.set_text("");
                    this.0.state.borrow_mut().made = Some((current, name));
                    this.go(Target::Reload);
                }
                Some(Err(error)) => this.show_message(&error.message()),
                None => this.show_message(&Error::Closed.message()),
            }
        });
    }

    fn show_message(&self, text: &str) {
        self.0.message.set_label(text);
        self.0.message.set_visible(true);
    }

    fn selected_names(&self) -> Vec<Vec<u8>> {
        let count = self.0.store.n_items();
        let selected = (0..count).filter(|&i| self.0.selection.is_selected(i));
        selected
            .filter_map(|i| self.entry_at(i))
            .filter(|entry| !is_parent(entry))
            .map(|entry| entry.name)
            .collect()
    }

    fn select_names(&self, names: &[Vec<u8>]) {
        if names.is_empty() {
            return;
        }
        let names: std::collections::HashSet<&Vec<u8>> = names.iter().collect();
        for position in 0..self.0.store.n_items() {
            if self
                .entry_at(position)
                .is_some_and(|e| names.contains(&e.name))
            {
                self.0.selection.select_item(position, false);
            }
        }
    }

    fn show_path(&self) {
        let state = self.0.state.borrow();
        let text = state
            .current
            .as_deref()
            .map(remote::display)
            .unwrap_or_default();
        self.0.path.set_text(&text);
        self.0
            .up
            .set_sensitive(state.current.as_deref().is_some_and(|path| path != b"/"));
        self.0.home.set_sensitive(state.current.is_some());
        drop(state);
        self.show_buttons();
    }

    /// What can be transferred now. Does not touch the path field, which the
    /// user may be typing in.
    fn show_buttons(&self) {
        let state = self.0.state.borrow();
        let shown = state.current.is_some() && state.client.is_some();
        self.0.upload.set_sensitive(shown);
        self.0.new_folder.set_sensitive(shown);
        let server = shown && !self.0.local;
        self.0.new_file.set_sensitive(server);
        drop(state);
        let chosen = self
            .selected()
            .map(|(_, entries)| entries)
            .unwrap_or_default();
        self.0.download.set_sensitive(shown && !chosen.is_empty());
        self.0.delete.set_sensitive(server && !chosen.is_empty());
        let one = (chosen.len() == 1).then(|| chosen[0].attributes.kind);
        let enable = |name: &str, on: bool| {
            if let Some(action) = self.0.actions.lookup_action(name) {
                if let Ok(action) = action.downcast::<gio::SimpleAction>() {
                    action.set_enabled(on);
                }
            }
        };
        enable("download", shown && !chosen.is_empty() && !self.0.local);
        enable("delete", server && !chosen.is_empty());
        enable("rename", server && one.is_some());
        enable(
            "permissions",
            server && matches!(one, Some(Kind::File | Kind::Directory)),
        );
        enable("new-file", server);
        enable("new-folder", shown);
    }

    /// Fills the list from the entries, in the chosen order.
    fn show(&self) {
        self.show_path();
        let (key, descending) = self.0.sort.get();
        let all = self.0.hidden.is_active();
        let (mut entries, listed, any): (Vec<Entry>, bool, bool) = {
            let state = self.0.state.borrow();
            let shown = state
                .entries
                .iter()
                .filter(|e| all || !remote::is_hidden(&e.name));
            let listed = state.current.is_some() && state.client.is_some();
            (shown.cloned().collect(), listed, !state.entries.is_empty())
        };
        // A folder without entries says so; one that only has hidden ones
        // says that.
        let empty = listed && entries.is_empty();
        if let Some(label) = self.0.empty.last_child().and_downcast::<gtk::Label>() {
            label.set_label(&if any {
                gettext("Only hidden files are here.")
            } else {
                gettext("This folder is empty.")
            });
        }
        self.0
            .shown
            .set_visible_child_name(if empty { "empty" } else { "list" });
        remote::sort(&mut entries, key, descending);
        let up = self
            .0
            .state
            .borrow()
            .current
            .as_deref()
            .is_some_and(|c| c != b"/");
        if self.0.sidebar.get() && up && !empty {
            entries.insert(
                0,
                Entry {
                    name: PARENT.to_vec(),
                    attributes: remote::Attributes {
                        kind: Kind::Directory,
                        size: None,
                        modified: None,
                        mode: None,
                    },
                },
            );
        }
        let rows: Vec<glib::BoxedAnyObject> =
            entries.into_iter().map(glib::BoxedAnyObject::new).collect();
        self.0.store.splice(0, self.0.store.n_items(), &rows);
        // The selection of the old rows is gone.
        self.show_buttons();
    }
}

impl crate::opened::Owner for Inner {
    fn remote_stamp(
        &self,
        folder: &[u8],
        name: &[u8],
    ) -> crate::opened::Later<Option<crate::opened::RemoteStamp>> {
        let client = self.state.borrow().client.clone();
        let path = remote::join(folder, name);
        Box::pin(async move {
            let client = client?;
            // Followed, as the file was when it was opened through a link.
            let found = io::run(async move { client.stat(&path).await }).await?;
            let found = found.ok()?;
            Some((found.size, found.modified))
        })
    }

    fn write_back(&self, file: &crate::opened::File) -> crate::opened::Later<bool> {
        let client = self.state.borrow().client.clone();
        let request = Request::WriteBack {
            file: file.local.clone(),
            into: file.folder.clone(),
            name: file.name.clone(),
        };
        let added = client.map(|client| self.transfers.add(client, request));
        Box::pin(async move {
            let Some(added) = added else { return false };
            matches!(added.await, Ok(Some(summary)) if summary.files == 1)
        })
    }

    fn anchor(&self) -> Option<gtk::Widget> {
        Some(self.root.clone().upcast())
    }

    fn server(&self) -> String {
        let name = self.server_name.borrow();
        if name.is_empty() {
            gettext("the server")
        } else {
            name.clone()
        }
    }

    fn note(&self, text: &str) {
        self.message.set_label(text);
        self.message.set_visible(true);
    }
}

type Fetching = Pin<Box<dyn Future<Output = Option<Vec<PathBuf>>>>>;

/// What a drag has fetched so far.
#[derive(Default)]
enum Fetch {
    #[default]
    Idle,
    /// With those who asked while the download runs.
    Running(Vec<tokio::sync::oneshot::Sender<Option<Vec<PathBuf>>>>),
    Done(Option<Vec<PathBuf>>),
}

/// Forgets a download that was given up, so that the next question starts one.
struct FetchGuard(Rc<RefCell<Fetch>>, bool);

impl Drop for FetchGuard {
    fn drop(&mut self) {
        if !self.1 {
            *self.0.borrow_mut() = Fetch::Idle;
        }
    }
}

/// Folders of drags stay this long, for a target that copies late.
const DRAG_KEPT: std::time::Duration = std::time::Duration::from_secs(24 * 3600);

fn drag_base() -> PathBuf {
    glib::user_cache_dir().join("lotse").join("drag")
}

/// Where files go that are dragged out of the list, until the target has taken
/// them: a new folder in the cache of the user, which `clear_drag_cache` removes
/// later. On the runtime.
async fn drag_folder() -> Option<PathBuf> {
    let folder = drag_base().join(glib::uuid_string_random().as_str());
    let made = folder.clone();
    tokio::task::spawn_blocking(move || lotse_core::files::create_private_dirs(&made))
        .await
        .ok()?
        .ok()?;
    Some(folder)
}

/// Removes what drags of earlier days left in the cache. The target of a drag
/// copies the files at a time that this program does not learn, and another
/// running Lotse may be in the middle of one, so only old folders go. Links are
/// not followed. Not on the main thread.
#[cfg_attr(test, expect(dead_code, reason = "tests share one cache folder"))]
pub fn clear_drag_cache() {
    let base = drag_base();
    let _ = std::thread::Builder::new().spawn(move || {
        let Ok(entries) = std::fs::read_dir(base) else {
            return;
        };
        for entry in entries.flatten() {
            let age = entry.metadata().and_then(|found| found.modified());
            let old = age.is_ok_and(|time| time.elapsed().is_ok_and(|age| age > DRAG_KEPT));
            if old {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    });
}

mod imp {
    use super::*;

    /// Offers files of the server as a list of local files, and fetches them
    /// when the list is asked for.
    #[derive(Default)]
    pub struct RemoteFiles {
        pub fetch: RefCell<Option<Box<dyn Fn() -> Fetching>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RemoteFiles {
        const NAME: &'static str = "LotseRemoteFiles";
        type Type = super::RemoteFiles;
        type ParentType = gdk::ContentProvider;
    }

    impl ObjectImpl for RemoteFiles {}

    impl ContentProviderImpl for RemoteFiles {
        fn formats(&self) -> gdk::ContentFormats {
            gdk::ContentFormats::new(&["text/uri-list"])
        }

        fn write_mime_type_future(
            &self,
            _mime_type: &str,
            stream: &gio::OutputStream,
            priority: glib::Priority,
        ) -> Pin<Box<dyn Future<Output = Result<(), glib::Error>> + 'static>> {
            let fetching = self.fetch.borrow().as_ref().map(|fetch| fetch());
            let stream = stream.clone();
            Box::pin(async move {
                let paths = match fetching {
                    Some(fetching) => fetching.await,
                    None => None,
                };
                let failed = || glib::Error::new(gio::IOErrorEnum::Failed, "download failed");
                let paths = paths.filter(|paths| !paths.is_empty()).ok_or_else(failed)?;
                let mut text = String::new();
                for path in paths {
                    text.push_str(&gio::File::for_path(path).uri());
                    text.push_str("\r\n");
                }
                let written = stream.write_all_future(text.into_bytes(), priority).await;
                written.map(|_| ()).map_err(|(_, error)| error)
            })
        }
    }
}

glib::wrapper! {
    pub struct RemoteFiles(ObjectSubclass<imp::RemoteFiles>) @extends gdk::ContentProvider;
}

impl Default for RemoteFiles {
    fn default() -> Self {
        glib::Object::new()
    }
}

/// Children of a row, in order: icon (with the mark of a link over it),
/// name, size, date.
fn setup_row(item: &gtk::ListItem) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let icon = gtk::Overlay::builder()
        .child(&gtk::Image::builder().pixel_size(16).build())
        .build();
    let link = gtk::Image::builder()
        .icon_name(crate::icons::LINK)
        .pixel_size(9)
        .halign(gtk::Align::Start)
        .valign(gtk::Align::End)
        .css_classes(["link-mark"])
        .visible(false)
        .build();
    link.update_property(&[gtk::accessible::Property::Label(&gettext("Link"))]);
    icon.add_overlay(&link);
    row.append(&icon);
    row.append(
        &gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build(),
    );
    row.append(
        &gtk::Label::builder()
            .xalign(1.0)
            .css_classes(["size"])
            .build(),
    );
    row.append(
        &gtk::Label::builder()
            .xalign(1.0)
            .css_classes(["date"])
            .build(),
    );
    item.set_child(Some(&row));
}

fn bind_row(item: &gtk::ListItem) {
    let (Some(object), Some(row)) = (
        item.item().and_downcast::<glib::BoxedAnyObject>(),
        item.child(),
    ) else {
        return;
    };
    let entry = object.borrow::<Entry>();
    let texts = row_texts(&entry, now());
    let mut child = row.first_child();
    if let Some(icon) = child
        .as_ref()
        .and_then(|c| c.downcast_ref::<gtk::Overlay>())
    {
        if let Some(image) = icon.child().and_downcast::<gtk::Image>() {
            image.set_from_gicon(&entry_icon(&entry));
        }
        if let Some(link) = icon.last_child().and_downcast::<gtk::Image>() {
            link.set_visible(matches!(entry.attributes.kind, Kind::Link) && !is_parent(&entry));
        }
    }
    for text in texts {
        child = child.and_then(|c| c.next_sibling());
        if let Some(label) = child.as_ref().and_then(|c| c.downcast_ref::<gtk::Label>()) {
            label.set_label(&text);
        }
    }
    row.set_tooltip_text(Some(&row_texts(&entry, None)[0]));
}

/// What an action of the browser does.
type Run = fn(&SftpBrowser);

fn too_many() -> String {
    gettext("More than {count} entries: too many to delete here. Nothing was deleted.")
        .replace("{count}", &crate::remote_ops::MAX_ENTRIES.to_string())
}

/// The first question of a delete: how many, the first five names, and that
/// there is no trash on the server.
fn delete_question(names: &[String]) -> (String, String) {
    let heading = match names {
        [one] => gettext("Delete “{name}”?").replace("{name}", one),
        _ => gettext("Delete {count} entries?").replace("{count}", &names.len().to_string()),
    };
    let mut lines: Vec<String> = names.iter().take(5).cloned().collect();
    if names.len() > 5 {
        lines.push(gettext("and {count} more").replace("{count}", &(names.len() - 5).to_string()));
    }
    let body = format!(
        "{}\n\n{}",
        lines.join("\n"),
        gettext("There is no trash on the server: what is deleted cannot be brought back.")
    );
    (heading, body)
}

/// Check boxes for reading, writing and running by owner, group and others,
/// set from `mode`, in the order of the bits from 0o400 down.
fn permission_grid(mode: u32) -> (gtk::Grid, Vec<gtk::CheckButton>) {
    let grid = gtk::Grid::builder()
        .row_spacing(4)
        .column_spacing(12)
        .halign(gtk::Align::Center)
        .build();
    let columns = [gettext("Read"), gettext("Write"), gettext("Run")];
    for (column, text) in columns.iter().enumerate() {
        grid.attach(&gtk::Label::new(Some(text)), column as i32 + 1, 0, 1, 1);
    }
    let rows = [gettext("Owner"), gettext("Group"), gettext("Others")];
    let mut boxes = Vec::new();
    for (row, text) in rows.iter().enumerate() {
        let label = gtk::Label::builder().label(text).xalign(1.0).build();
        grid.attach(&label, 0, row as i32 + 1, 1, 1);
        for (column, kind) in columns.iter().enumerate() {
            let bit = 0o400 >> (row * 3 + column);
            let check = gtk::CheckButton::builder()
                .active(mode & bit != 0)
                .halign(gtk::Align::Center)
                .tooltip_text(format!("{text}: {kind}"))
                .build();
            grid.attach(&check, column as i32 + 1, row as i32 + 1, 1, 1);
            boxes.push(check);
        }
    }
    (grid, boxes)
}

/// The symbol of an entry, in colors: the folder of the icon theme, and for
/// a file the one of its type, which Gio guesses from the name alone: nothing
/// of the file is read. Where the theme has none, Lotse's own (`icons`). A
/// link looks like a file of its name and gets the mark of a link on top.
fn entry_icon(entry: &Entry) -> gio::Icon {
    if is_parent(entry) {
        return gio::ThemedIcon::new(crate::icons::FILES_UP).upcast();
    }
    match entry.attributes.kind {
        Kind::Directory => crate::icons::folder(),
        // Names from a server are checked where they arrive; a name with a
        // NUL byte would make Gio's path conversion panic, so not even that
        // is left to chance here.
        Kind::File | Kind::Link | Kind::Other if !remote::is_plain_name(&entry.name) => {
            crate::icons::plain_file()
        }
        Kind::File | Kind::Link | Kind::Other => {
            let name = crate::sftp::local::path_of(&entry.name);
            let (kind, _) = gio::content_type_guess(Some(&name), None);
            crate::icons::file_type(&kind)
        }
    }
}

fn now() -> Option<glib::DateTime> {
    glib::DateTime::now_local().ok()
}

/// Name, size and date as they are shown. Without the present time, the date is
/// left out. Folders show no size: theirs says nothing about their content.
fn row_texts(entry: &Entry, now: Option<glib::DateTime>) -> [String; 3] {
    let name = remote::display(&entry.name);
    let size = match (entry.attributes.kind, entry.attributes.size) {
        (Kind::File, Some(size)) => remote::size_text(size),
        _ => String::new(),
    };
    let date = entry
        .attributes
        .modified
        .zip(now)
        .and_then(|(seconds, now)| {
            let time = glib::DateTime::from_unix_local(i64::from(seconds)).ok()?;
            // Translators: a date of this year, such as "Nov 28". Each {x} stands for
            // the strftime code %x: {b} month name, {e} day, {d} day with two digits,
            // {m} month number, {Y} year.
            let near = gettext("{b} {e}");
            // Translators: a date of another year, such as "2024-11-28"; codes as above.
            let far = gettext("{Y}-{m}-{d}");
            let format = if time.year() == now.year() { near } else { far };
            // The catalog would take a percent sign for a C format.
            let format = format.replace('{', "%").replace('}', "");
            Some(time.format(&format).ok()?.trim().to_owned())
        });
    [name, size, date.unwrap_or_default()]
}

// Their servers, files and signals are those of Unix; on Windows they run
// once the parts they test are there (docs/PORTING.md).
#[cfg(all(test, unix))]
pub mod tests {
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    use super::*;
    use adw::prelude::AlertDialogExt;

    pub const SERVER: &str = if cfg!(target_os = "macos") {
        "/usr/libexec/sftp-server"
    } else {
        "/usr/lib/openssh/sftp-server"
    };

    /// sftp-server in a folder, on a pipe.
    pub fn pipe_start(dir: &Path) -> crate::sftp::Start {
        let script = format!("cd \"$1\" && exec {SERVER} -e");
        let dir = dir.to_str().expect("path").to_owned();
        ["sh", "-c", &script, "sh", &dir]
            .map(str::to_owned)
            .to_vec()
            .into()
    }

    impl SftpBrowser {
        /// A browser on sftp-server, started in `dir` as its home.
        pub fn on_pipe(dir: &Path) -> Self {
            let start = dir.to_owned();
            Self::new(Box::new(move || Some(pipe_start(&start))))
        }

        /// "Open in Two Columns", where it is shown.
        pub fn press_two_columns(&self) {
            assert!(self.0.columns.is_visible());
            self.0.columns.emit_clicked();
        }

        /// Goes to a folder as if it was typed into the path field.
        pub fn type_path(&self, path: &str) {
            self.0.path.set_text(path);
            self.0.path.emit_activate();
        }

        /// Double-clicks the row with this name.
        pub fn activate_row(&self, name: &str) {
            let position = self.rows().iter().position(|n| n == name).expect("row");
            self.open(position as u32);
        }

        pub fn upload_shown(&self) -> bool {
            self.0.upload.is_visible() || self.0.download.is_visible()
        }

        /// The symbols of the rows that are shown, by the names of their
        /// icons, in the order of the list.
        pub fn shown_icons(&self) -> Vec<Vec<String>> {
            fn walk(widget: &gtk::Widget, out: &mut Vec<Vec<String>>) {
                if let Some(image) = widget.downcast_ref::<gtk::Image>() {
                    let icon = image.gicon().and_downcast::<gio::ThemedIcon>();
                    if let Some(icon) = icon {
                        out.push(icon.names().iter().map(|n| n.to_string()).collect());
                    }
                }
                let mut child = widget.first_child();
                while let Some(inner) = child {
                    walk(&inner, out);
                    child = inner.next_sibling();
                }
            }
            let mut out = Vec::new();
            walk(self.0.list.upcast_ref(), &mut out);
            out
        }

        /// The question whether to write a changed copy back, while shown.
        pub fn write_back_question(&self) -> Option<adw::AlertDialog> {
            self.0.opened.question.borrow().clone()
        }

        /// The names of the entries, without the row "..".
        pub fn names(&self) -> Vec<String> {
            let rows = self.rows();
            rows.into_iter().filter(|name| name != "..").collect()
        }

        /// The names of all rows, with "..".
        pub fn rows(&self) -> Vec<String> {
            let count = self.0.store.n_items();
            let entries = (0..count).filter_map(|i| self.entry_at(i));
            entries.map(|e| row_texts(&e, None)[0].clone()).collect()
        }

        pub fn path_text(&self) -> String {
            self.0.path.text().to_string()
        }

        /// The note of an empty folder, if it is shown.
        pub fn empty_note(&self) -> Option<String> {
            (self.0.shown.visible_child_name().as_deref() == Some("empty")).then(|| {
                let label = self.0.empty.last_child().and_downcast::<gtk::Label>();
                label.map(|l| l.label().to_string()).unwrap_or_default()
            })
        }

        /// The question about a change of the server that is open.
        pub fn open_question(&self) -> Option<adw::AlertDialog> {
            self.0.question.borrow().clone()
        }

        /// Waits for a question and gives it the answer.
        pub fn answer(&self, response: &str) -> adw::AlertDialog {
            wait("question", || self.open_question().is_some());
            let dialog = self.open_question().expect("question");
            dialog.emit_by_name::<()>("response", &[&response]);
            wait("answered", || self.open_question().is_none());
            dialog
        }

        pub fn action_enabled(&self, name: &str) -> bool {
            self.0
                .actions
                .lookup_action(name)
                .is_some_and(|action| action.is_enabled())
        }

        pub fn run_action(&self, name: &str) {
            self.0.actions.activate_action(name, None);
        }

        /// A right click on the row of this name, as the user does it.
        pub fn right_click(&self, name: &str) {
            fn find(widget: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
                let label = widget
                    .first_child()
                    .and_then(|image| image.next_sibling())
                    .and_downcast::<gtk::Label>();
                if label.is_some_and(|label| label.label() == name) {
                    return Some(widget.clone());
                }
                let mut child = widget.first_child();
                while let Some(inner) = child {
                    if let Some(found) = find(&inner, name) {
                        return Some(found);
                    }
                    child = inner.next_sibling();
                }
                None
            }
            let row = find(self.0.list.upcast_ref(), name).expect("row");
            let controllers = row.observe_controllers();
            let click = (0..controllers.n_items())
                .filter_map(|i| controllers.item(i).and_downcast::<gtk::GestureClick>())
                .find(|click| click.button() == gdk::BUTTON_SECONDARY)
                .expect("right click");
            click.emit_by_name::<()>("pressed", &[&1i32, &4.0f64, &4.0f64]);
        }

        pub fn menu_is_open(&self) -> bool {
            self.0.menu.is_visible()
        }

        pub fn type_new_file(&self, name: &str) {
            self.0.file_name.set_text(name);
            self.make_file();
        }

        /// The check box of a permission bit in the open question; `bit` as
        /// 0o400 to 0o001.
        pub fn permission_box(&self, bit: u32) -> gtk::CheckButton {
            let dialog = self.open_question().expect("question");
            let grid = dialog
                .extra_child()
                .and_downcast::<gtk::Grid>()
                .expect("grid");
            let i = (0..9i32).find(|i| 0o400 >> i == bit).expect("bit");
            grid.child_at(i % 3 + 1, i / 3 + 1)
                .and_downcast::<gtk::CheckButton>()
                .expect("box")
        }

        pub fn message(&self) -> Option<String> {
            self.0
                .message
                .is_visible()
                .then(|| self.0.message.label().to_string())
        }

        pub fn hint_is_shown(&self) -> bool {
            self.0.hint.is_visible()
        }

        pub fn set_follow(&self, follow: bool) {
            self.set_following(follow);
        }

        /// The files opened with a program of this computer.
        pub fn opened_files(&self) -> Vec<PathBuf> {
            self.0.opened.launched.borrow().clone()
        }

        pub fn open_folder(&self) -> Option<PathBuf> {
            self.0.opened.folder()
        }

        /// Turns following on or off as a click of the user does.
        pub fn click_follow(&self) {
            self.0.follow.set_active(!self.0.follow.is_active());
        }

        pub fn is_following(&self) -> bool {
            self.0.follow.is_active()
        }

        pub fn press_sync(&self) {
            self.sync();
        }

        /// The buttons of the toolbar that open a popover.
        pub fn menu_buttons(&self) -> [gtk::MenuButton; 3] {
            [
                self.0.upload.clone(),
                self.0.new_folder.clone(),
                self.0.new_file.clone(),
            ]
        }

        /// Selects exactly the rows with these names.
        pub fn select(&self, names: &[&str]) {
            self.0.selection.unselect_all();
            for (position, name) in self.rows().iter().enumerate() {
                if names.contains(&name.as_str()) {
                    self.0.selection.select_item(position as u32, false);
                }
            }
        }

        pub fn can_transfer(&self) -> (bool, bool) {
            (self.0.upload.is_sensitive(), self.0.download.is_sensitive())
        }

        pub fn is_idle(&self) -> bool {
            !self.0.spinner.is_spinning()
        }
    }

    pub fn scratch(name: &str) -> lotse_core::testdir::TestDir {
        lotse_core::testdir::TestDir::new(&format!("st-browser-{name}"))
    }

    /// Turns the main loop until `done`, and returns the longest time that one
    /// turn took: for that long the window did not react.
    pub fn wait(what: &str, done: impl Fn() -> bool) -> Duration {
        let context = glib::MainContext::default();
        let end = Instant::now() + Duration::from_secs(30);
        let mut longest = Duration::ZERO;
        while !done() {
            assert!(Instant::now() < end, "timeout: {what}");
            let start = Instant::now();
            let worked = context.iteration(false);
            longest = longest.max(start.elapsed());
            if !worked {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        longest
    }

    pub fn settle(millis: u64) -> Duration {
        let end = Instant::now() + Duration::from_millis(millis);
        wait("settle", || Instant::now() >= end)
    }

    /// A browser in a window, on a server that speaks on its input and output.
    fn browser_in(dir: &Path) -> (SftpBrowser, gtk::Window) {
        gtk::init().expect("display");
        let start = dir.to_owned();
        let browser = SftpBrowser::new(Box::new(move || {
            // The server starts in the folder of the test, as a home directory.
            let script = format!("cd \"$1\" && exec {SERVER} -e");
            let dir = start.to_str().expect("path").to_owned();
            Some(
                ["sh", "-c", &script, "sh", &dir]
                    .map(str::to_owned)
                    .to_vec()
                    .into(),
            )
        }));
        let window = gtk::Window::builder()
            .child(browser.widget())
            .default_width(280)
            .default_height(600)
            .build();
        window.present();
        (browser, window)
    }

    /// Run with: scripts/ui-test.sh. Every change on the server asks first;
    /// delete names what goes and asks again for folders with content, and
    /// never goes through a link.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn the_sidebar_changes_the_server_only_when_asked() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("change");
        let names: Vec<String> = (1..=7).map(|i| format!("f{i}.txt")).collect();
        for name in &names {
            std::fs::write(dir.join(name), b"x").expect("write");
        }
        // What links point to, which must stay.
        let keep = dir.join("keep");
        std::fs::create_dir(&keep).expect("mkdir");
        std::fs::write(keep.join("secret.txt"), b"stays\n").expect("write");
        std::os::unix::fs::symlink("keep", dir.join("link-to-keep")).expect("link");
        let tree = dir.join("tree");
        std::fs::create_dir_all(tree.join("inner")).expect("mkdir");
        std::fs::write(tree.join("x.txt"), b"x").expect("write");
        std::fs::write(tree.join("inner/y.txt"), b"y").expect("write");
        std::os::unix::fs::symlink("../keep", tree.join("to-keep")).expect("link");
        std::fs::create_dir(dir.join("empty")).expect("mkdir");
        let (browser, window) = browser_in(&dir);
        browser.set_sidebar();
        browser.start();
        wait("listing", || browser.names().len() == 11);

        // ".." is never deleted: nothing to delete, nothing asked.
        browser.select(&[".."]);
        assert!(!browser.0.delete.is_sensitive());
        assert!(!browser.action_enabled("delete"));
        browser.delete_selected();
        settle(300);
        assert!(browser.open_question().is_none());

        // Seven files: count, five names, how many more, no trash.
        let chosen: Vec<&str> = names.iter().map(String::as_str).collect();
        browser.select(&chosen);
        assert!(browser.0.delete.is_sensitive());
        browser.0.delete.emit_clicked();
        let asked = browser.answer("cancel");
        assert_eq!(asked.heading().as_deref(), Some("Delete 7 entries?"));
        let body = asked.body();
        for name in &names[..5] {
            assert!(body.contains(name.as_str()), "{body}");
        }
        assert!(!body.contains("f6.txt"), "{body}");
        assert!(body.contains("and 2 more"), "{body}");
        assert!(body.contains("no trash"), "{body}");
        settle(300);
        assert!(names.iter().all(|name| dir.join(name).exists()));
        browser.select(&chosen);
        browser.delete_selected();
        browser.answer("delete");
        wait("deleted", || {
            names.iter().all(|name| !dir.join(name).exists())
        });
        wait("shown", || browser.names().len() == 4);

        // A link to a folder goes as a link; one question, the folder stays.
        browser.select(&["link-to-keep"]);
        browser.delete_selected();
        let asked = browser.answer("delete");
        assert_eq!(asked.heading().as_deref(), Some("Delete “link-to-keep”?"));
        wait("done", || {
            std::fs::symlink_metadata(dir.join("link-to-keep")).is_err()
                || browser.message().is_some()
        });
        settle(300);
        assert!(browser.open_question().is_none());
        // Not through the link: what it points to stays, the link goes.
        assert!(keep.join("secret.txt").exists(), "deleted through the link");
        assert!(std::fs::symlink_metadata(dir.join("link-to-keep")).is_err());
        assert_eq!(
            std::fs::read(keep.join("secret.txt")).expect("read"),
            b"stays\n"
        );

        // A folder with content asks again with the number of entries:
        // x.txt, inner, inner/y.txt and the link to-keep.
        browser.select(&["tree"]);
        browser.delete_selected();
        browser.answer("delete");
        let again = browser.answer("cancel");
        assert_eq!(
            again.heading().as_deref(),
            Some("Delete Everything in Them?")
        );
        assert!(again.body().contains("4 entries"), "{}", again.body());
        settle(300);
        assert!(tree.join("inner/y.txt").exists());
        browser.select(&["tree"]);
        browser.delete_selected();
        browser.answer("delete");
        browser.answer("delete-all");
        wait("tree done", || {
            !tree.exists() || browser.message().is_some()
        });
        // The link inside went as a link; what it pointed to stays.
        assert!(
            keep.join("secret.txt").exists(),
            "deleted through the link inside"
        );
        assert!(!tree.exists());
        assert_eq!(
            std::fs::read(keep.join("secret.txt")).expect("read"),
            b"stays\n"
        );

        // An empty folder: one question.
        wait("shown again", || browser.names() == ["empty", "keep"]);
        browser.select(&["empty"]);
        browser.delete_selected();
        browser.answer("delete");
        wait("empty gone", || !dir.join("empty").exists());
        settle(300);
        assert!(browser.open_question().is_none());

        // New file: empty, and never over one that exists.
        wait("keep only", || browser.names() == ["keep"]);
        browser.type_new_file("new.txt");
        wait("made", || browser.names() == ["keep", "new.txt"]);
        assert_eq!(std::fs::read(dir.join("new.txt")).expect("read"), b"");
        std::fs::write(dir.join("new.txt"), b"content\n").expect("write");
        browser.type_new_file("new.txt");
        wait("refused", || browser.message().is_some());
        assert_eq!(
            std::fs::read(dir.join("new.txt")).expect("read"),
            b"content\n"
        );

        // Right click: selects the row and opens the menu.
        wait("listed", || browser.names() == ["keep", "new.txt"]);
        browser.0.selection.unselect_all();
        browser.right_click("new.txt");
        assert!(browser.menu_is_open());
        assert_eq!(browser.selected_names(), [b"new.txt".to_vec()]);
        assert!(browser.action_enabled("rename"));
        assert!(browser.action_enabled("permissions"));
        assert!(browser.action_enabled("delete"));
        browser.0.menu.popdown();

        // Rename: a name that is taken is refused, nothing changes.
        browser.run_action("rename");
        wait("rename asked", || browser.open_question().is_some());
        let field = browser
            .open_question()
            .and_then(|dialog| dialog.extra_child())
            .and_downcast::<gtk::Entry>()
            .expect("field");
        assert_eq!(field.text(), "new.txt");
        field.set_text("keep");
        browser.answer("rename");
        wait("taken", || {
            browser.message().is_some_and(|text| text.contains("taken"))
        });
        assert!(dir.join("new.txt").exists());
        assert!(keep.join("secret.txt").exists());
        browser.select(&["new.txt"]);
        browser.rename_selected();
        wait("rename asked again", || browser.open_question().is_some());
        let field = browser
            .open_question()
            .and_then(|dialog| dialog.extra_child())
            .and_downcast::<gtk::Entry>()
            .expect("field");
        field.set_text("renamed.txt");
        browser.answer("rename");
        wait("renamed", || dir.join("renamed.txt").exists());
        assert!(!dir.join("new.txt").exists());

        // Permissions: the nine bits change, set-user-ID stays.
        std::fs::set_permissions(
            dir.join("renamed.txt"),
            std::fs::Permissions::from_mode(0o4640),
        )
        .expect("mode");
        wait("renamed shown", || {
            browser.names() == ["keep", "renamed.txt"]
        });
        browser.select(&["renamed.txt"]);
        browser.permissions_selected();
        wait("permissions asked", || browser.open_question().is_some());
        assert!(browser.permission_box(0o400).is_active());
        assert!(browser.permission_box(0o040).is_active());
        assert!(!browser.permission_box(0o004).is_active());
        browser.permission_box(0o004).set_active(true);
        browser.permission_box(0o200).set_active(false);
        browser.answer("apply");
        // 0o4640 with others' read on and owner's write off.
        wait("mode set", || mode_of(&dir.join("renamed.txt")) == 0o4444);
        // Cancel changes nothing.
        browser.select(&["renamed.txt"]);
        browser.permissions_selected();
        wait("asked", || browser.open_question().is_some());
        browser.permission_box(0o001).set_active(true);
        browser.answer("cancel");
        settle(300);
        assert_eq!(mode_of(&dir.join("renamed.txt")), 0o4444);
        // A link has none of its own.
        std::os::unix::fs::symlink("renamed.txt", dir.join("to-file")).expect("link");
        browser.go(Target::Reload);
        wait("link shown", || browser.names().len() == 3);
        browser.select(&["to-file"]);
        assert!(!browser.action_enabled("permissions"));
        assert!(browser.action_enabled("rename"));

        // Closed: an open question goes, and nothing is deleted.
        browser.select(&["renamed.txt"]);
        browser.delete_selected();
        wait("last question", || browser.open_question().is_some());
        let last = browser.open_question().expect("question");
        browser.close();
        wait("question closed", || last.parent().is_none());
        wait("question gone", || browser.open_question().is_none());
        settle(300);
        assert!(dir.join("renamed.txt").exists());
        window.close();
    }

    /// Run with: scripts/ui-test.sh. Folders have the colored folder of the
    /// icon theme, files the symbol of their type, guessed from the name:
    /// the first name of the type that the theme (Adwaita here) draws in
    /// colors, so its generic one where it has no symbol of the type itself.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn rows_show_folders_and_types() {
        let dir = scratch("icons");
        std::fs::create_dir(dir.join("sub")).expect("mkdir");
        for name in ["note.txt", "picture.png", "plain"] {
            std::fs::write(dir.join(name), b"x").expect("write");
        }
        let (browser, _window) = browser_in(&dir);
        browser.start();
        wait("listing", || {
            browser.names() == ["sub", "note.txt", "picture.png", "plain"]
        });
        wait("rows", || browser.shown_icons().len() == 4);
        let first: Vec<String> = browser
            .shown_icons()
            .iter()
            .map(|names| names.first().cloned().unwrap_or_default())
            .collect();
        assert_eq!(
            first,
            [
                "folder",
                "text-x-generic",
                "image-x-generic",
                "application-x-generic"
            ]
        );
        // Not the symbolic ones: those are for the toolbar.
        assert!(first.iter().all(|name| !name.ends_with("-symbolic")));
    }

    /// Run with: scripts/ui-test.sh. An empty folder says so with a symbol
    /// and one sentence; one with hidden files only says that.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn empty_folders_say_so() {
        let dir = scratch("empty");
        std::fs::create_dir(dir.join("sub")).expect("mkdir");
        std::fs::create_dir(dir.join("only-hidden")).expect("mkdir");
        std::fs::write(dir.join("only-hidden/.dot"), b"x").expect("write");
        let (browser, _window) = browser_in(&dir);
        browser.start();
        wait("listing", || browser.names() == ["only-hidden", "sub"]);
        assert_eq!(browser.empty_note(), None);
        browser.activate_row("sub");
        wait("empty", || browser.empty_note().is_some());
        assert_eq!(
            browser.empty_note().as_deref(),
            Some("This folder is empty.")
        );
        browser.type_path(&format!("{}/only-hidden", dir.display()));
        wait("hidden", || {
            browser.empty_note().as_deref() == Some("Only hidden files are here.")
        });
        browser.0.hidden.set_active(true);
        wait("shown", || browser.names() == [".dot"]);
        assert_eq!(browser.empty_note(), None);
        let image = browser.0.empty.first_child().and_downcast::<gtk::Image>();
        assert!(
            image.is_some_and(|i| i.icon_name().as_deref() == Some(crate::icons::FOLDER_SYMBOLIC))
        );
    }

    /// Run with: scripts/ui-test.sh. Every button of the toolbar says what it
    /// does; "home" and "new folder" against the server on its pipe.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn toolbar_goes_home_and_makes_folders() {
        let dir = scratch("toolbar");
        std::fs::create_dir(dir.join("sub")).expect("mkdir");
        let (browser, window) = browser_in(&dir);
        assert!(!browser.0.new_folder.is_sensitive());
        browser.start();
        wait("listing", || browser.names() == ["sub"]);
        let tools = browser.0.root.first_child().expect("tools");
        let mut tips = Vec::new();
        let mut child = tools.first_child();
        while let Some(widget) = child {
            if widget.is::<gtk::Button>() || widget.is::<gtk::MenuButton>() {
                tips.push(
                    widget
                        .tooltip_text()
                        .map(|t| t.to_string())
                        .unwrap_or_default(),
                );
            }
            child = widget.next_sibling();
        }
        // In the order of the request (decision 279).
        assert_eq!(
            tips,
            [
                "Parent folder",
                "Download the selection",
                "Upload files or a folder into this folder",
                "Read the folder again",
                "New folder",
                "New file",
                "Delete the selection",
                "Home folder",
                "Show hidden files",
            ]
        );
        // Each in a color of its own.
        let mut child = tools.first_child();
        let mut colors = Vec::new();
        while let Some(widget) = child {
            if let Some(class) = widget.css_classes().iter().find(|c| c.starts_with("sftp-")) {
                colors.push(class.to_string());
            }
            child = widget.next_sibling();
        }
        assert_eq!(colors.len(), 9, "{colors:?}");
        // Follow is a check box that shows its state, below the list.
        assert!(browser.0.follow.is::<gtk::CheckButton>());
        assert!(!browser.0.follow.is_active());
        let below = browser.0.follow.parent().expect("row");
        assert_eq!(
            below.prev_sibling().as_ref(),
            Some(browser.0.shown.upcast_ref())
        );
        // The path field has a button that goes there.
        assert_eq!(
            browser.0.go.tooltip_text().as_deref(),
            Some("Go to this folder")
        );
        // Home: back to where the session started.
        browser.open(0);
        wait("sub", || browser.path_text().ends_with("/sub"));
        browser.0.home.emit_clicked();
        wait("home", || {
            browser.path_text() == dir.to_str().expect("path")
        });
        // A new folder appears selected; a name with a slash is refused.
        assert!(browser.0.new_folder.is_sensitive());
        browser.0.folder_name.set_text("a/b");
        browser.0.folder_name.emit_activate();
        let refused = browser.message().expect("message");
        assert!(refused.contains("\"/\""), "{refused}");
        assert!(!dir.join("a").exists());
        browser.0.folder_name.set_text("Neu ä");
        browser.0.folder_name.emit_activate();
        wait("made", || browser.names() == ["Neu ä", "sub"]);
        assert!(dir.join("Neu ä").is_dir());
        assert_eq!(browser.selected_names(), [b"Neu \xc3\xa4".to_vec()]);
        assert_eq!(browser.message(), None);
        assert_eq!(browser.0.folder_name.text(), "");
        // One that is there already: the server's answer, and the name stays.
        browser.0.folder_name.set_text("sub");
        browser.0.folder_name.emit_activate();
        wait("refused", || browser.message().is_some());
        assert_eq!(browser.0.folder_name.text(), "sub");
        window.close();
    }

    fn mode_of(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).expect("stat").permissions().mode() & 0o7777
    }

    /// Run with: scripts/ui-test.sh. The browser of the sidebar: ".." first,
    /// never part of a selection; a double click opens a file privately and
    /// not executable, a change asks before anything is written back, and
    /// the files go with the tab.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn the_sidebar_opens_files_and_writes_back_only_when_asked() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("open");
        let sub = dir.join("sub");
        std::fs::create_dir(&sub).expect("mkdir");
        std::fs::write(sub.join("notes.txt"), b"old\n").expect("write");
        std::fs::write(sub.join("run.sh"), b"#!/bin/sh\necho hi\n").expect("write");
        std::fs::set_permissions(sub.join("run.sh"), std::fs::Permissions::from_mode(0o755))
            .expect("mode");
        std::os::unix::fs::symlink("sub/notes.txt", dir.join("to-notes")).expect("link");
        let (browser, window) = browser_in(&dir);
        browser.set_sidebar();
        browser.set_server_name("server01");
        browser.start();
        wait("listing", || browser.names() == ["sub", "to-notes"]);
        assert_eq!(browser.rows(), ["..", "sub", "to-notes"]);
        assert_eq!(browser.shown_icons()[0][0], crate::icons::FILES_UP);
        browser.activate_row("sub");
        wait("sub", || browser.names() == ["notes.txt", "run.sh"]);
        assert_eq!(browser.rows()[0], "..");
        // ".." is never part of what is transferred.
        browser.select(&["..", "notes.txt"]);
        assert_eq!(browser.selected_names(), [b"notes.txt".to_vec()]);
        browser.select(&[".."]);
        assert!(!browser.can_transfer().1);
        // It goes up.
        browser.activate_row("..");
        wait("up", || browser.names() == ["sub", "to-notes"]);
        browser.activate_row("sub");
        wait("sub again", || browser.names() == ["notes.txt", "run.sh"]);

        // Executable on the server: here private and not executable.
        let opened = browser.0.opened.clone();
        browser.activate_row("run.sh");
        wait("launched", || opened.launched.borrow().len() == 1);
        let script = opened.launched.borrow()[0].clone();
        assert_eq!(
            std::fs::read(&script).expect("read"),
            b"#!/bin/sh\necho hi\n"
        );
        assert_eq!(mode_of(&script), 0o600);
        let folder = opened.folder().expect("folder");
        let base = glib::user_cache_dir().join("lotse/open");
        assert!(folder.starts_with(&base), "{folder:?}");
        for made in [&base, &folder, &script.parent().expect("parent").to_owned()] {
            assert_eq!(mode_of(made), 0o700, "{made:?}");
        }

        // A change asks; "Not Now" uploads nothing.
        browser.activate_row("notes.txt");
        wait("second", || opened.launched.borrow().len() == 2);
        let notes = opened.launched.borrow()[1].clone();
        assert_ne!(notes.parent(), script.parent());
        settle(200);
        assert!(opened.question.borrow().is_none());
        std::fs::write(&notes, b"mine\n").expect("write");
        wait("question", || opened.question.borrow().is_some());
        let question = opened.question.borrow().clone().expect("question");
        assert_eq!(
            question.heading().as_deref(),
            Some("Upload the changed file?")
        );
        let body = question.body();
        assert!(
            body.contains("“notes.txt”") && body.contains("/sub on server01"),
            "{body}"
        );
        assert!(!body.contains("changed since"), "{body}");
        assert_eq!(question.default_response().as_deref(), Some("keep"));
        question.emit_by_name::<()>("response", &[&"keep"]);
        wait("answered", || opened.question.borrow().is_none());
        settle(1500);
        assert!(opened.question.borrow().is_none());
        assert_eq!(
            std::fs::read(sub.join("notes.txt")).expect("read"),
            b"old\n"
        );

        // The next change asks again, and says that the server's file
        // changed meanwhile; "Upload" replaces it, keeping its permissions.
        std::fs::write(sub.join("notes.txt"), b"theirs\n").expect("write");
        std::fs::set_permissions(
            sub.join("notes.txt"),
            std::fs::Permissions::from_mode(0o640),
        )
        .expect("mode");
        std::fs::write(&notes, b"mine again\n").expect("write");
        wait("question again", || opened.question.borrow().is_some());
        let question = opened.question.borrow().clone().expect("question");
        assert!(
            question.body().contains("changed since"),
            "{}",
            question.body()
        );
        question.emit_by_name::<()>("response", &[&"upload"]);
        wait("written back", || {
            std::fs::read(sub.join("notes.txt")).is_ok_and(|text| text == b"mine again\n")
        });
        wait("done", || !browser.transfers().is_running());
        assert_eq!(mode_of(&sub.join("notes.txt")), 0o640);
        let left: Vec<String> = files_in(&sub)
            .into_iter()
            .filter(|name| name.contains(".lotse-"))
            .collect();
        assert_eq!(left, Vec::<String>::new());
        // Its own upload does not ask again.
        settle(1500);
        assert!(opened.question.borrow().is_none());

        // Saved again while the question is open: asked again after it.
        std::fs::write(&notes, b"one\n").expect("write");
        wait("third", || opened.question.borrow().is_some());
        settle(100);
        std::fs::write(&notes, b"one and two\n").expect("write");
        settle(1500);
        let question = opened.question.borrow().clone().expect("question");
        question.emit_by_name::<()>("response", &[&"keep"]);
        wait("asked again", || {
            opened
                .question
                .borrow()
                .as_ref()
                .is_some_and(|again| *again != question)
        });
        let question = opened.question.borrow().clone().expect("question");
        question.emit_by_name::<()>("response", &[&"keep"]);
        wait("answered", || opened.question.borrow().is_none());

        // A link to a file opens that file, under the name of the link.
        browser.activate_row("..");
        wait("home", || browser.names() == ["sub", "to-notes"]);
        browser.activate_row("to-notes");
        wait("link opened", || opened.launched.borrow().len() == 3);
        let linked = opened.launched.borrow()[2].clone();
        assert!(linked.ends_with("to-notes"), "{linked:?}");
        assert_eq!(std::fs::read(&linked).expect("read"), b"mine again\n");
        // Written back through the link: no false warning; the link stays,
        // after the question whether to write through it.
        std::fs::write(&linked, b"via link\n").expect("write");
        wait("link question", || opened.question.borrow().is_some());
        let question = opened.question.borrow().clone().expect("question");
        assert!(
            !question.body().contains("changed since"),
            "{}",
            question.body()
        );
        question.emit_by_name::<()>("response", &[&"upload"]);
        let panel = browser.transfers().clone();
        wait("in place", || panel.open_dialog().is_some());
        let direct = panel.open_dialog().expect("dialog");
        assert!(direct.body().contains("symbolic link"), "{}", direct.body());
        direct.emit_by_name::<()>("response", &[&"direct"]);
        wait("through the link", || {
            std::fs::read(sub.join("notes.txt")).is_ok_and(|text| text == b"via link\n")
        });
        assert!(
            std::fs::symlink_metadata(dir.join("to-notes"))
                .expect("link")
                .is_symlink()
        );
        wait("idle", || !panel.is_running());
        settle(1500);
        assert!(opened.question.borrow().is_none());

        // Closing the tab while a question is open closes it: no upload.
        std::fs::write(&linked, b"never\n").expect("write");
        wait("last question", || opened.question.borrow().is_some());
        let question = opened.question.borrow().clone().expect("question");

        // The files go with the tab.
        browser.close();
        wait("closed", || question.parent().is_none());
        wait("removed", || !folder.exists());
        settle(500);
        assert_eq!(
            std::fs::read(sub.join("notes.txt")).expect("read"),
            b"via link\n"
        );
        // And those of all tabs when Lotse ends.
        let other = Rc::new(crate::opened::Opened::default());
        let made = glib::MainContext::default()
            .block_on(other.new_folder())
            .expect("folder");
        let whole = other.folder().expect("folder");
        assert!(made.starts_with(&whole) && whole.is_dir());
        crate::opened::remove_all();
        assert!(!whole.exists());
        // What a crashed Lotse left goes at the next start; that of a
        // running one stays.
        let mut child = std::process::Command::new("true").spawn().expect("true");
        let gone = child.id();
        child.wait().expect("wait");
        let left = base.join(format!("{gone}-left"));
        let running = base.join(format!("{}-running", std::process::id()));
        for folder in [&left, &running] {
            std::fs::create_dir_all(folder.join("1")).expect("mkdir");
            std::fs::write(folder.join("1/file"), b"x").expect("write");
        }
        // A folder that a server made unwritable is removed all the same.
        std::fs::set_permissions(left.join("1"), std::fs::Permissions::from_mode(0o500))
            .expect("mode");
        crate::opened::clear_left();
        wait("left removed", || !left.exists());
        assert!(running.join("1/file").exists());
        std::fs::remove_dir_all(&running).expect("cleanup");
        window.close();
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn browsing_sorting_and_hidden_files() {
        let dir = scratch("browse");
        std::fs::create_dir(dir.join("sub")).expect("mkdir");
        std::fs::create_dir(dir.join("sub/inner")).expect("mkdir");
        std::fs::create_dir(dir.join(".git")).expect("mkdir");
        std::fs::write(dir.join("b.txt"), vec![0; 2300]).expect("write");
        std::fs::write(dir.join("a.txt"), b"1").expect("write");
        std::fs::write(dir.join(".hidden"), b"1").expect("write");
        std::os::unix::fs::symlink("sub", dir.join("to-sub")).expect("link");
        std::os::unix::fs::symlink("a.txt", dir.join("to-file")).expect("link");
        // A name that tries to write on the terminal and to break the row.
        let evil = std::ffi::OsStr::from_bytes(b"evil\x1b[2J\n\xffname");
        std::fs::write(dir.join(evil), b"").expect("write");
        let (browser, window) = browser_in(&dir);
        assert!(browser.names().is_empty());
        browser.start();
        wait("listing", || !browser.names().is_empty());
        let shown = "evil\u{fffd}[2J\u{fffd}\u{fffd}name";
        assert_eq!(
            browser.names(),
            ["sub", "a.txt", "b.txt", shown, "to-file", "to-sub"]
        );
        assert_eq!(browser.path_text(), dir.to_str().expect("path"));
        assert_eq!(browser.message(), None);
        // What a row shows: plain text without control characters.
        settle(200);
        let texts = label_texts(browser.widget());
        assert!(texts.iter().any(|text| text == shown), "{texts:?}");
        assert!(
            texts.iter().all(|t| !t.contains(char::is_control)),
            "{texts:?}"
        );
        assert!(texts.iter().any(|t| t == "2.2 K"), "{texts:?}");

        browser.0.hidden.set_active(true);
        assert_eq!(browser.names()[..3], [".git", "sub", ".hidden"]);
        browser.0.hidden.set_active(false);
        // Size, twice: ascending, then descending.
        browser.0.headers[1].emit_clicked();
        assert_eq!(browser.names()[..3], ["sub", shown, "a.txt"]);
        browser.0.headers[1].emit_clicked();
        assert_eq!(browser.names()[..2], ["sub", "b.txt"]);
        browser.0.headers[0].emit_clicked();
        assert_eq!(browser.names()[..2], ["sub", "a.txt"]);

        // Into a folder, up again, through a link, and by typing.
        browser.open(0);
        wait("sub", || browser.names() == ["inner"]);
        assert!(browser.path_text().ends_with("/sub"));
        browser.0.up.emit_clicked();
        wait("up", || browser.names().len() == 6);
        browser.open(5);
        wait("link", || browser.names() == ["inner"]);
        // The server names the folder behind the link.
        assert!(
            browser.path_text().ends_with("/sub"),
            "{}",
            browser.path_text()
        );
        browser.0.path.set_text("inner/../..");
        browser.0.path.emit_activate();
        wait("typed", || browser.names().len() == 6);
        assert_eq!(browser.path_text(), dir.to_str().expect("path"));
        // A link to a file and a file do nothing.
        browser.open(4);
        browser.open(1);
        settle(300);
        assert_eq!(browser.names().len(), 6);

        // A folder that does not exist: a message, and the old listing stays.
        browser.0.path.set_text("/lotse-no-such-folder");
        browser.0.path.emit_activate();
        wait("message", || browser.message().is_some());
        assert_eq!(browser.names().len(), 6);
        assert_eq!(browser.path_text(), dir.to_str().expect("path"));
        // Refresh sees new files and clears the message.
        std::fs::write(dir.join("new.txt"), b"").expect("write");
        browser.0.selection.select_item(2, true);
        let chosen = browser.selected().expect("selection").1;
        browser.go(Target::Reload);
        wait("refresh", || browser.names().len() == 7);
        assert_eq!(browser.message(), None);
        // The selection survives, although the rows have moved.
        assert_eq!(browser.selected().expect("selection").1, chosen);
        // Enter in the unchanged path field reads the folder again.
        std::fs::remove_file(dir.join("new.txt")).expect("remove");
        browser.0.path.emit_activate();
        wait("again", || browser.names().len() == 6);
        // Also in a folder whose name is no text, which the field cannot show.
        let odd = dir.join(std::ffi::OsStr::from_bytes(b"zz\xffdir"));
        std::fs::create_dir(&odd).expect("mkdir");
        std::fs::write(odd.join("inside"), b"").expect("write");
        browser.go(Target::Reload);
        wait("odd", || browser.names().len() == 7);
        let position = browser.names().iter().position(|n| n.starts_with("zz"));
        browser.open(position.expect("row") as u32);
        wait("inside", || browser.names() == ["inside"]);
        browser.0.path.emit_activate();
        wait("idle", || browser.is_idle());
        settle(200);
        assert_eq!(
            (browser.names(), browser.message()),
            (vec!["inside".to_owned()], None)
        );
        // After the end of the tab nothing is asked any more.
        browser.close();
        browser.go(Target::Reload);
        assert!(browser.is_idle());
        window.destroy();
    }

    fn label_texts(widget: &impl IsA<gtk::Widget>) -> Vec<String> {
        let mut texts = Vec::new();
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                texts.push(label.label().to_string());
            }
            texts.extend(label_texts(&widget));
            child = widget.next_sibling();
        }
        texts
    }

    fn press(dialog: &impl IsA<gtk::Widget>, label: &str) -> bool {
        let mut child = dialog.first_child();
        while let Some(widget) = child {
            if let Some(button) = widget.downcast_ref::<gtk::Button>() {
                if crate::widgets::text(button).is_some_and(|text| text == label) {
                    button.emit_clicked();
                    return true;
                }
            }
            if press(&widget, label) {
                return true;
            }
            child = widget.next_sibling();
        }
        false
    }

    fn files_in(dir: &Path) -> Vec<String> {
        let entries = std::fs::read_dir(dir).expect("read").flatten();
        let mut names: Vec<String> = entries
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn transfers_from_the_browser() {
        use adw::prelude::*;
        let root = scratch("transfer");
        let (server, local) = (root.join("server"), root.join("local"));
        std::fs::create_dir_all(server.join("tree/inner")).expect("mkdir");
        std::fs::create_dir(&local).expect("mkdir");
        std::fs::write(server.join("a.txt"), b"from the server").expect("write");
        std::fs::write(server.join("tree/inner/x"), b"x").expect("write");
        let evil = std::ffi::OsStr::from_bytes(b"evil\x1b[2J\nname");
        std::fs::write(server.join(evil), b"evil").expect("write");
        let big = std::fs::File::create(server.join("big")).expect("create");
        big.set_len(8 << 30).expect("size");
        let (browser, window) = browser_in(&server);
        let panel = browser.transfers().clone();
        // Nothing can be transferred before a folder is shown.
        assert_eq!(browser.can_transfer(), (false, false));
        assert!(!browser.upload(vec![local.clone()]));
        assert!(browser.download(local.clone()).is_none());
        browser.start();
        wait("listing", || browser.names().len() == 4);
        assert_eq!(browser.can_transfer(), (true, false));
        assert!(!panel.widget().is_visible());

        // A file and a folder, downloaded.
        browser.select(&["a.txt", "tree"]);
        assert_eq!(browser.can_transfer(), (true, true));
        let _answer = browser.download(local.clone()).expect("download");
        assert!(panel.widget().is_visible() && panel.is_running());
        wait("download", || !panel.is_running());
        assert_eq!(files_in(&local), ["a.txt", "tree"]);
        assert_eq!(
            std::fs::read(local.join("tree/inner/x")).expect("read"),
            b"x"
        );
        assert_eq!(panel.result().as_deref(), Some("Downloaded files: 2."));

        // The same again: the file is there, and the user is asked.
        std::fs::write(local.join("a.txt"), b"mine").expect("write");
        browser.select(&["a.txt"]);
        let _answer = browser.download(local.clone()).expect("download");
        wait("question", || panel.has_question());
        let (dialog, _all) = panel.question().expect("question");
        assert!(dialog.body().contains("a.txt"), "{}", dialog.body());
        assert!(!dialog.is_body_use_markup());
        settle(300);
        // Nothing was written while the question is open.
        assert_eq!(std::fs::read(local.join("a.txt")).expect("read"), b"mine");
        assert!(panel.is_running());
        assert!(press(&dialog, "Keep"));
        wait("kept", || !panel.is_running());
        assert_eq!(std::fs::read(local.join("a.txt")).expect("read"), b"mine");
        let result = panel.result().expect("result");
        assert!(
            result.contains("Downloaded files: 0.") && result.contains(": 1."),
            "{result}"
        );
        // And replaced when the user says so.
        let _answer = browser.download(local.clone()).expect("download");
        wait("question", || panel.has_question());
        let (dialog, _all) = panel.question().expect("question");
        assert!(press(&dialog, "Replace"));
        wait("replaced", || !panel.is_running());
        assert_eq!(
            std::fs::read(local.join("a.txt")).expect("read"),
            b"from the server"
        );
        // A name of the server reaches the question as plain text.
        std::fs::write(local.join(evil), b"mine").expect("write");
        browser.select(&["evil\u{fffd}[2J\u{fffd}name"]);
        let _answer = browser.download(local.clone()).expect("download");
        wait("question", || panel.has_question());
        let (dialog, _all) = panel.question().expect("question");
        assert!(
            !dialog.body().contains(char::is_control),
            "{:?}",
            dialog.body()
        );
        dialog.close();
        wait("closed", || !panel.is_running());
        assert_eq!(std::fs::read(local.join(evil)).expect("read"), b"mine");
        assert_eq!(panel.result().as_deref(), Some("Transfer cancelled."));
        // The cancel button takes an open question away with the transfer.
        let _answer = browser.download(local.clone()).expect("download");
        wait("question", || panel.has_question());
        let (dialog, _all) = panel.question().expect("question");
        panel.press_cancel();
        wait("cancelled", || !panel.is_running());
        assert!(!panel.has_question());
        settle(300);
        assert!(dialog.parent().is_none());
        assert_eq!(std::fs::read(local.join(evil)).expect("read"), b"mine");
        // Typing a path is not disturbed by selecting rows.
        browser.0.path.set_text("/typed");
        browser.select(&["a.txt"]);
        assert_eq!(browser.path_text(), "/typed");
        browser.show_path();

        // Uploads land in the folder that is shown, which is read again.
        let up = root.join("up");
        std::fs::create_dir_all(up.join("folder")).expect("mkdir");
        std::fs::write(up.join("note"), b"note").expect("write");
        std::fs::write(up.join("folder/in"), b"in").expect("write");
        assert!(browser.upload(vec![up.join("note"), up.join("folder")]));
        wait("uploaded", || browser.names().len() == 6);
        assert_eq!(
            std::fs::read(server.join("folder/in")).expect("read"),
            b"in"
        );
        assert_eq!(panel.result().as_deref(), Some("Uploaded files: 2."));
        // A link on the server is not written through unasked: after
        // "Replace", a second question names the risk, and "Keep" keeps it.
        std::fs::write(server.join("target.txt"), b"target").expect("write");
        std::os::unix::fs::symlink("target.txt", server.join("linked")).expect("link");
        std::fs::write(up.join("linked"), b"new").expect("write");
        assert!(browser.upload(vec![up.join("linked")]));
        wait("question", || panel.has_question());
        let (dialog, _all) = panel.question().expect("question");
        dialog.emit_by_name::<()>("response", &[&"overwrite"]);
        wait("in place", || {
            panel.question().is_none() && panel.has_question()
        });
        let dialog = panel.open_dialog().expect("dialog");
        assert_eq!(dialog.heading().as_deref(), Some("Overwrite in place?"));
        let body = dialog.body();
        assert!(
            body.contains("“linked”") && body.contains("symbolic link") && body.contains("lost"),
            "{body}"
        );
        assert_eq!(dialog.default_response().as_deref(), Some("keep"));
        dialog.emit_by_name::<()>("response", &[&"keep"]);
        wait("kept", || !panel.is_running());
        assert_eq!(
            panel.result().as_deref(),
            Some("Uploaded files: 0. Kept as they were: 1.")
        );
        assert_eq!(
            std::fs::read(server.join("target.txt")).expect("read"),
            b"target"
        );
        std::fs::remove_file(server.join("linked")).expect("remove");
        std::fs::remove_file(server.join("target.txt")).expect("remove");
        std::fs::remove_file(up.join("linked")).expect("remove");
        // Not while rows are dragged: that would be a drop onto itself.
        browser.0.dragging.set(true);
        assert!(!browser.upload(vec![up.join("note")]));
        browser.0.dragging.set(false);

        // A long transfer shows progress and speed, a second one waits, and the
        // button ends both.
        browser.select(&["big"]);
        let first = browser.download(local.clone()).expect("download");
        browser.select(&["a.txt"]);
        let _second = browser.download(root.join("up")).expect("download");
        assert_eq!(panel.waiting(), 1);
        wait("progress", || {
            panel.progress().1 > 0.0 && panel.progress().2.contains("/s")
        });
        let (title, fraction, detail) = panel.progress();
        assert!(
            title.contains("big") && fraction < 1.0,
            "{title} {fraction}"
        );
        assert!(
            detail.contains("8.6") && detail.contains("Waiting: 1"),
            "{detail}"
        );
        let status = browser.transfer_status().expect("status");
        assert!(
            status.starts_with("Transfers: 2") && status.contains("/s"),
            "{status}"
        );
        assert_eq!(files_in(&local).len(), 4);
        panel.press_cancel();
        wait("cancelled", || !panel.is_running());
        settle(300);
        assert_eq!(panel.waiting(), 0);
        assert_eq!(panel.result().as_deref(), Some("Transfer cancelled."));
        assert_eq!(browser.transfer_status(), None);
        // The half file is gone, and the waiting transfer never ran.
        let evil_name = evil.to_string_lossy().into_owned();
        assert_eq!(files_in(&local), ["a.txt", evil_name.as_str(), "tree"]);
        assert_eq!(files_in(&up), ["folder", "note"]);
        let mut first = first;
        assert!(matches!(first.try_recv(), Ok(None)));

        // Dragged out: the target gets files of this computer, fetched when it
        // asks, and a second question does not fetch again.
        browser.select(&["a.txt", "tree"]);
        let provider = browser.drag_content().expect("content");
        assert!(provider.formats().contain_mime_type("text/uri-list"));
        assert!(!panel.is_running());
        // Two questions at once, and one after the answer.
        let lists: Rc<RefCell<Vec<String>>> = Rc::default();
        let ask = || {
            let stream = gio::MemoryOutputStream::new_resizable();
            let (lists, content) = (lists.clone(), provider.clone());
            glib::spawn_future_local(async move {
                let priority = glib::Priority::DEFAULT;
                let written = content.write_mime_type_future("text/uri-list", &stream, priority);
                written.await.expect("written");
                stream.close(gio::Cancellable::NONE).expect("close");
                let bytes = stream.steal_as_bytes();
                lists
                    .borrow_mut()
                    .push(String::from_utf8(bytes.to_vec()).expect("text"));
            });
        };
        ask();
        ask();
        wait("dragged", || lists.borrow().len() == 2);
        ask();
        wait("dragged", || lists.borrow().len() == 3);
        let lists = lists.take();
        assert_eq!(lists[0], lists[2]);
        assert_eq!(lists[0], lists[1]);
        let uris: Vec<&str> = lists[0]
            .split("\r\n")
            .filter(|line| !line.is_empty())
            .collect();
        assert_eq!(uris.len(), 2);
        let cache = glib::user_cache_dir().join("lotse/drag");
        let paths: Vec<PathBuf> = uris
            .iter()
            .filter_map(|uri| gio::File::for_uri(uri).path())
            .collect();
        assert!(
            paths.iter().all(|path| path.starts_with(&cache)),
            "{paths:?}"
        );
        assert_eq!(std::fs::read(&paths[1]).expect("read"), b"from the server");
        assert!(paths[0].join("inner/x").exists());
        assert_eq!(std::fs::read_dir(&cache).expect("read").count(), 1);
        // Nothing selected, nothing to drag.
        browser.select(&[]);
        assert!(browser.drag_content().is_none());

        // The end of the tab ends its transfers.
        browser.select(&["big"]);
        let _answer = browser.download(local.clone()).expect("download");
        wait("progress", || panel.progress().1 > 0.0);
        browser.close();
        wait("closed", || !panel.is_running());
        assert_eq!(panel.result().as_deref(), Some("Transfer cancelled."));
        settle(300);
        assert_eq!(files_in(&local).len(), 3);
        window.destroy();
        settle(100);
        std::fs::remove_dir_all(&cache).expect("cleanup");
    }

    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn following_the_folder_of_the_terminal() {
        let dir = scratch("follow");
        std::fs::create_dir(dir.join("one")).expect("mkdir");
        std::fs::create_dir(dir.join("one/deep")).expect("mkdir");
        std::fs::create_dir(dir.join("two")).expect("mkdir");
        let (browser, window) = browser_in(&dir);
        let changes = Rc::new(Cell::new(0));
        let count = changes.clone();
        browser.connect_changed(move || count.set(count.get() + 1));
        browser.start();
        wait("listing", || browser.names() == ["one", "two"]);
        assert_eq!(browser.following(), None);
        // The shell never said where it is: the button explains what to do.
        assert!(!browser.hint_is_shown());
        browser.press_sync();
        assert!(browser.hint_is_shown());
        let texts = label_texts(browser.widget());
        assert!(texts.iter().any(|text| text == SHELL_LINE));
        settle(200);
        assert_eq!(browser.names(), ["one", "two"]);

        // Without following, a report changes nothing but hides the hint.
        let one = dir.join("one");
        browser.directory_claimed(one.to_str());
        settle(300);
        assert!(!browser.hint_is_shown());
        assert_eq!(browser.names(), ["one", "two"]);
        // The button goes there once.
        browser.press_sync();
        wait("sync", || browser.names() == ["deep"]);
        // Following goes along with every report.
        let before = changes.get();
        browser.set_follow(true);
        assert!(changes.get() > before);
        browser.directory_claimed(dir.join("two").to_str());
        wait("follow", || {
            browser.names().is_empty() && browser.path_text().ends_with("/two")
        });
        assert_eq!(browser.following().as_deref(), dir.join("two").to_str());
        // Reports that come quickly: the last one wins.
        browser.directory_claimed(dir.to_str());
        browser.directory_claimed(one.to_str());
        browser.directory_claimed(dir.join("one/deep").to_str());
        wait("last", || {
            browser.path_text().ends_with("/deep") && browser.is_idle()
        });
        settle(500);
        assert!(browser.path_text().ends_with("/one/deep"));
        // An answer that comes late does not replace a newer one.
        std::fs::create_dir(dir.join("big")).expect("mkdir");
        for i in 0..20_000 {
            std::fs::File::create(dir.join(format!("big/{i}"))).expect("create");
        }
        browser.directory_claimed(dir.join("big").to_str());
        browser.directory_claimed(one.to_str());
        wait("newer", || browser.names() == ["deep"] && browser.is_idle());
        settle(1500);
        assert_eq!(browser.names(), ["deep"]);
        assert!(browser.path_text().ends_with("/one"));
        browser.directory_claimed(dir.join("one/deep").to_str());
        wait("back", || browser.path_text().ends_with("/deep"));
        // A program in the terminal that reports folders without end causes one
        // request at a time, and the same report again causes none.
        let asked = || browser.0.state.borrow().asked;
        let before = asked();
        for i in 0..2000 {
            let path = if i % 2 == 0 {
                dir.join("big")
            } else {
                dir.join("two")
            };
            browser.directory_claimed(path.to_str());
        }
        assert_eq!(asked(), before + 1);
        wait("flood", || browser.is_idle());
        assert_eq!(asked(), before + 2);
        assert!(browser.path_text().ends_with("/two"));
        browser.directory_claimed(dir.join("two").to_str());
        settle(200);
        assert_eq!(asked(), before + 2);
        browser.directory_claimed(dir.join("one/deep").to_str());
        wait("back", || browser.path_text().ends_with("/deep"));
        // A folder that is not there leaves a message and the old listing.
        browser.directory_claimed(Some("/lotse-no-such-folder"));
        wait("message", || browser.message().is_some());
        assert!(browser.path_text().ends_with("/one/deep"));
        // No report any more: following stays where it is.
        browser.directory_claimed(None);
        settle(300);
        assert!(browser.path_text().ends_with("/one/deep"));
        assert_eq!(browser.following(), None);
        browser.set_follow(false);
        assert_eq!(browser.following(), None);
        window.destroy();
    }

    /// The required test: 50 000 entries.
    #[test]
    #[ignore = "needs a display and openssh-sftp-server"]
    fn a_folder_with_fifty_thousand_entries() {
        let dir = scratch("many");
        for i in 0..50_000 {
            std::fs::File::create(dir.join(format!("file-{i:05}.dat"))).expect("create");
        }
        let (browser, window) = browser_in(&dir);
        let start = Instant::now();
        browser.start();
        let mut stall = wait("listing", || browser.0.store.n_items() == 50_000);
        let loaded = start.elapsed();
        stall = stall.max(settle(500));
        let names = browser.names();
        assert_eq!(
            (names[0].as_str(), names[49_999].as_str()),
            ("file-00000.dat", "file-49999.dat")
        );
        // Sorting again, scrolling to the end and selecting everything.
        let start = Instant::now();
        browser.0.headers[0].emit_clicked();
        let sorted = start.elapsed();
        assert_eq!(browser.names()[0], "file-49999.dat");
        browser
            .0
            .list
            .scroll_to(49_999, gtk::ListScrollFlags::NONE, None);
        stall = stall.max(settle(500));
        browser.0.selection.select_all();
        assert_eq!(browser.selected().expect("selection").1.len(), 50_000);
        // Only the rows on screen exist as widgets.
        let labels = label_texts(&browser.0.list).len();
        assert!(labels < 3 * 400, "{labels}");
        println!(
            "50000 entries: loaded in {loaded:?}, sorted in {sorted:?}, longest stall {stall:?}"
        );
        assert!(loaded < Duration::from_secs(10), "{loaded:?}");
        assert!(sorted < Duration::from_secs(2), "{sorted:?}");
        assert!(stall < Duration::from_secs(2), "{stall:?}");
        window.destroy();
    }

    #[test]
    #[ignore = "needs a display"]
    fn without_a_shared_connection_it_says_so() {
        gtk::init().expect("display");
        let browser = SftpBrowser::new(Box::new(|| None));
        browser.start();
        wait("message", || browser.message().is_some());
        assert!(
            browser
                .message()
                .expect("message")
                .contains("shared connection")
        );
        assert!(browser.names().is_empty() && browser.is_idle());
        // A process that is no server.
        let browser = SftpBrowser::new(Box::new(|| Some(vec!["true".to_owned()].into())));
        browser.start();
        wait("message", || browser.message().is_some());
        assert!(browser.names().is_empty());
    }

    #[test]
    fn rows_show_sizes_of_files_and_dates_by_their_age() {
        let entry = |kind, size, modified| Entry {
            name: b"x".to_vec(),
            attributes: remote::Attributes {
                kind,
                size,
                modified,
                mode: None,
            },
        };
        let now = glib::DateTime::from_local(2026, 12, 1, 12, 0, 0.0).expect("time");
        let at = |y, m, d| {
            glib::DateTime::from_local(y, m, d, 8, 0, 0.0)
                .expect("time")
                .to_unix()
        };
        let seconds = |y, m, d| Some(u32::try_from(at(y, m, d)).expect("seconds"));
        let texts = row_texts(
            &entry(Kind::File, Some(0), seconds(2026, 11, 28)),
            Some(now.clone()),
        );
        assert_eq!(texts[1], "0 B", "{texts:?}");
        assert!(
            texts[2].contains("28") && !texts[2].contains("2026"),
            "{texts:?}"
        );
        let texts = row_texts(
            &entry(Kind::File, None, seconds(2024, 2, 9)),
            Some(now.clone()),
        );
        assert_eq!(texts[1], "");
        assert!(texts[2].contains("2024"), "{texts:?}");
        let texts = row_texts(&entry(Kind::Directory, Some(4096), None), Some(now));
        assert_eq!((texts[1].as_str(), texts[2].as_str()), ("", ""));
    }
}

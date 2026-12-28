// SPDX-License-Identifier: GPL-3.0-or-later
//! Session tree in the sidebar: favorites, folders and optionally all hosts
//! from the SSH configuration.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::extras::{Extras, Icon};
use crate::folds::{self, Folder};
use crate::i18n::gettext;
use crate::plain::{Link, Plain};
use crate::platform::paths;
use crate::sessions::{self, Host, Node, Tree};
use crate::ssh_config::SshHost;
use crate::tabstrip::{Kind as TabKind, kind_icon, kind_name};
use lotse_core::helpers::place_of;

/// The symbol of the top node "User sessions".
const USER_SESSIONS_ICON: &str = crate::icons::AVATAR;

/// One row of the list. Section headings only exist at the top level.
#[derive(Clone)]
// Few and short-lived: boxing the session would only add allocations.
#[allow(clippy::large_enum_variant)]
enum Row {
    /// A section; the one of the sessions is drawn as the top node of
    /// the tree, the others as small headings.
    Heading {
        text: String,
        icon: Option<&'static str>,
        node: bool,
    },
    Node(Node),
}

/// What lies in folders that are to be deleted (GitHub issue 17): Lotse's
/// own sessions, which the question offers to delete with them, and how many
/// hosts of ~/.ssh/config, which move one folder up in any case
/// (decision 291).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inside {
    pub own: Vec<Host>,
    pub others: usize,
}

/// What the user asks for in the menu of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Edit(Host),
    /// F2 on a session of Lotse: its dialog, on the name (GitHub issue 39).
    Rename(Host),
    Duplicate(Host),
    /// With the folder that the row is in, as "A/B".
    Move(Host, String),
    Delete(Host),
    /// A host of ~/.ssh/config, by its alias (decision 291).
    EditConfig(String),
    DeleteConfig(String),
    /// With the folder to put it into.
    NewSession(String),
    /// With the folder that it is made in.
    NewFolder(Vec<String>),
    RenameFolder(Vec<String>),
    DeleteFolder {
        path: Vec<String>,
        inside: Inside,
    },
    /// Opens every session in the folder and its folders.
    OpenAll(Vec<String>),
    Ping(Host),
    CheckPort(Host),
    /// Opens an SSH session, by its alias, once as another user.
    LogInAs(String),
    /// Several sessions selected together (GitHub issue 7): each opens in a
    /// tab of its own; all go into one folder; all are deleted.
    OpenHosts(Vec<Host>),
    /// The sessions and the folder they share, empty when they are in
    /// different folders.
    MoveHosts(Vec<Host>, String),
    /// Sessions dragged onto a folder (GitHub issue 51), "A/B" or empty
    /// for the top of the tree: moved there without a question.
    DropHosts(Vec<Host>, String),
    DeleteHosts(Vec<Host>),
    /// The key Delete or the menu on several folders, or on folders and
    /// sessions (GitHub issues 18 and 62): the folders without those inside another of them,
    /// and the sessions, all of them Lotse's own.
    DeleteFolders {
        folders: Vec<Vec<String>>,
        hosts: Vec<Host>,
        /// Without the selected sessions.
        inside: Inside,
    },
    /// Jump hosts and SSH gateways of a folder, a selection or all sessions,
    /// removed or replaced together: the sessions that Lotse may change,
    /// with the names of those it may not (hosts of ~/.ssh/config).
    ChangeWays {
        hosts: Vec<Host>,
        others: Vec<String>,
    },
}

/// What is selected in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
// Few and short-lived: boxing the session would only add allocations.
#[allow(clippy::large_enum_variant)]
pub enum Selected {
    Host(Host),
    /// Its path from the top.
    Folder(Vec<String>),
    Nothing,
}

/// What the menu was opened on.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Clicked {
    /// Boxed: a session is much larger than the rest.
    Host(Box<Host>, Vec<String>),
    Folder(Vec<String>),
    /// A row of a selection of more than one session: those sessions.
    Hosts(Vec<Host>),
    /// A row of a selection of several folders, or of folders and sessions
    /// (GitHub issue 62): the folders without those inside another of them,
    /// and the sessions.
    Several(Vec<Vec<String>>, Vec<Host>),
    Nothing,
}

/// Names of the actions and their texts, for a session and for a folder.
/// The helpers come last, so that the first entries of the free area are
/// the first ones of a folder.
fn host_menu() -> [(&'static str, String); 7] {
    [
        ("log-in-as", gettext("Log In as Another User…")),
        ("edit", gettext("Edit…")),
        ("duplicate", gettext("Duplicate")),
        ("move", gettext("Move to Folder…")),
        ("delete", gettext("Delete…")),
        ("ping", gettext("Ping")),
        ("check-port", gettext("Check Ports…")),
    ]
}

fn folder_menu() -> [(&'static str, String); 6] {
    [
        ("new-session", gettext("New Session Here…")),
        ("new-folder", gettext("New Folder…")),
        ("rename-folder", gettext("Rename Folder…")),
        ("delete-folder", gettext("Delete Folder…")),
        ("open-all", gettext("Open All Sessions")),
        change_ways(),
    ]
}

/// Jump hosts of a folder, a selection or, on the free area, of all.
fn change_ways() -> (&'static str, String) {
    ("change-ways", gettext("Change Jump Hosts…"))
}

/// The menu of several sessions selected together.
fn hosts_menu(count: usize) -> [(&'static str, String); 4] {
    [
        (
            "open-selected",
            gettext("Open {count} Sessions").replace("{count}", &count.to_string()),
        ),
        ("move-selected", gettext("Move to Folder…")),
        ("delete-selected", gettext("Delete…")),
        change_ways(),
    ]
}

/// Widgets of the session list. Cheap to clone.
#[derive(Clone)]
pub struct SessionList(Rc<Inner>);

/// The name of the clicks that bring the keyboard into the tree.
const KEYBOARD_TO_TREE: &str = "keyboard-to-tree";
/// The first frames after a new model, in whose layout the list gets its
/// place back; too few for scrolling by the user to come in between.
const LAYOUT_FRAMES: u32 = 3;

/// The arrows of the list move the focus and select the row.
const FOCUS_AND_SELECT: gtk::ListScrollFlags =
    gtk::ListScrollFlags::FOCUS.union(gtk::ListScrollFlags::SELECT);

struct Inner {
    root: gtk::Box,
    stack: gtk::Stack,
    list: gtk::ListView,
    problems: gtk::Label,
    empty_text: gtk::Label,
    empty_button: gtk::Button,
    /// "New session" and the import, in the empty state of an empty tree.
    first_steps: gtk::Box,
    tree: RefCell<Tree>,
    /// The field of the filter above the tree.
    filter_entry: gtk::SearchEntry,
    filter: RefCell<String>,
    /// While a click brings the keyboard into the list.
    pointer_focus: Cell<bool>,
    show_ssh_hosts: Cell<bool>,
    /// Aliases with a running process in some tab.
    running: RefCell<HashSet<String>>,
    /// Row widgets, for updating the dots in place.
    rows: RefCell<Vec<glib::WeakRef<gtk::ListItem>>>,
    /// Number of the latest reload; older results are dropped.
    generation: Cell<u64>,
    loaded: Cell<bool>,
    /// The folders that the user collapsed, by the names that lead to them;
    /// kept in the state folder (`folds`).
    collapsed: RefCell<BTreeSet<Folder>>,
    /// While the folds are written; `save_again` says that they changed
    /// meanwhile.
    saving: Cell<bool>,
    save_again: Cell<bool>,
    /// While folders are closed again that a folder opened with it.
    restoring: Cell<bool>,
    /// The filter of the rows shown last: with the same one, a new model
    /// keeps the place the list was scrolled to (GitHub issue 31).
    shown_filter: RefCell<Option<String>>,
    expand_all: gtk::Button,
    collapse_all: gtk::Button,
    on_loaded: RefCell<Option<LoadedHandler>>,
    menu: gtk::PopoverMenu,
    actions: gio::SimpleActionGroup,
    clicked: RefCell<Clicked>,
    /// While F2 hands "edit" on: the dialog starts on the name.
    renaming: Cell<bool>,
    /// The sessions of the last Ctrl+C, by their keys (GitHub issue 44).
    copied: RefCell<Vec<String>>,
    on_request: RefCell<Option<RequestHandler>>,
}

type LoadedHandler = Box<dyn Fn(&Tree)>;
type RequestHandler = Box<dyn Fn(Request)>;

impl SessionList {
    /// `on_open` runs when a host is activated by double click or Enter,
    /// `on_show_hosts` when the button of the empty state is pressed.
    pub fn new(on_open: impl Fn(&Host) + 'static, on_show_hosts: impl Fn() + 'static) -> Self {
        let list = gtk::ListView::builder()
            .css_classes(["session-list"])
            .build();
        let filter = gtk::SearchEntry::builder()
            .placeholder_text(gettext("Filter …"))
            .css_classes(["filter"])
            .build();
        let empty_text = gtk::Label::builder()
            .wrap(true)
            .justify(gtk::Justification::Center)
            .build();
        // The buttons of the empty state: symbol and a text that wraps, so
        // that they ask for no more width than the narrowest sidebar.
        let empty_button_with = |icon: &str, text: &str| {
            let label = gtk::Label::builder()
                .label(text)
                .wrap(true)
                .justify(gtk::Justification::Center)
                .build();
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            content.append(&gtk::Image::from_icon_name(icon));
            content.append(&label);
            gtk::Button::builder().child(&content).build()
        };
        let empty_button = empty_button_with(
            crate::icons::SERVER,
            &gettext("Show hosts from ~/.ssh/config"),
        );
        empty_button.connect_clicked(move |_| on_show_hosts());
        // The first steps, while there is nothing at all.
        let first_steps = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let new = empty_button_with(crate::icons::ADD, &gettext("New session"));
        new.set_action_name(Some("win.new-session"));
        let import = empty_button_with(
            crate::icons::FOLDER_OPEN,
            &gettext("Import from MobaXterm…"),
        );
        import.set_action_name(Some("win.import-mobaxterm"));
        first_steps.append(&new);
        first_steps.append(&import);
        let empty = gtk::Box::new(gtk::Orientation::Vertical, 8);
        empty.add_css_class("empty-state");
        empty.append(
            &gtk::Image::builder()
                .icon_name(crate::icons::BOOKMARK)
                .pixel_size(32)
                .build(),
        );
        empty.append(&empty_text);
        empty.append(&first_steps);
        empty.append(&empty_button);
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&list)
            .build();
        let stack = gtk::Stack::new();
        stack.set_vexpand(true);
        stack.set_hhomogeneous(false);
        stack.add_named(&scroller, Some("list"));
        stack.add_named(&empty, Some("empty"));

        let problems = gtk::Label::builder()
            .label(gettext("Configuration problems (see tooltip)"))
            .wrap(true)
            .visible(false)
            .css_classes(["warning", "caption"])
            .build();
        // Beside the filter: open and close all folders (GitHub issue 11).
        filter.set_hexpand(true);
        // Typed in the tree, letters go into the filter (GitHub issue 16);
        // the keys of the tree (arrows, Enter, Delete, menu) stay its own.
        filter.set_key_capture_widget(Some(&list));
        let fold_button = |icon: &str, tip: String| {
            gtk::Button::builder()
                .icon_name(icon)
                .tooltip_text(tip)
                .valign(gtk::Align::Center)
                .build()
        };
        let expand_all = fold_button(crate::icons::PAN_DOWN, gettext("Expand All Folders"));
        let collapse_all = fold_button(crate::icons::PAN_UP, gettext("Collapse All Folders"));
        let filter_bar = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        filter_bar.add_css_class("filter-bar");
        filter_bar.append(&filter);
        filter_bar.append(&expand_all);
        filter_bar.append(&collapse_all);
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        // The room above the first row is the pane's, so that it stays when
        // the quick-connect field above the filter is hidden.
        root.add_css_class("session-pane");
        root.append(&filter_bar);
        root.append(&stack);
        root.append(&problems);

        let this = Self(Rc::new(Inner {
            root,
            stack,
            list,
            problems,
            empty_text,
            empty_button,
            first_steps,
            tree: RefCell::default(),
            filter_entry: filter.clone(),
            filter: RefCell::default(),
            pointer_focus: Cell::default(),
            show_ssh_hosts: Cell::new(false),
            running: RefCell::default(),
            rows: RefCell::default(),
            generation: Cell::new(0),
            loaded: Cell::new(false),
            collapsed: RefCell::default(),
            saving: Cell::new(false),
            save_again: Cell::new(false),
            restoring: Cell::new(false),
            shown_filter: RefCell::default(),
            expand_all,
            collapse_all,
            on_loaded: RefCell::default(),
            menu: gtk::PopoverMenu::builder().has_arrow(false).build(),
            actions: gio::SimpleActionGroup::new(),
            clicked: RefCell::new(Clicked::Nothing),
            renaming: Cell::new(false),
            copied: RefCell::default(),
            on_request: RefCell::default(),
        }));
        this.0.setup_menu();
        for (button, expanded) in [(&this.0.expand_all, true), (&this.0.collapse_all, false)] {
            let weak = Rc::downgrade(&this.0);
            button.connect_clicked(move |_| {
                if let Some(inner) = weak.upgrade() {
                    inner.set_all_expanded(expanded);
                }
            });
        }

        let weak = Rc::downgrade(&this.0);
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(glib::clone!(
            #[strong]
            weak,
            move |_, item| {
                let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                    return;
                };
                setup_row(item);
                // The menu of the row, with the right button.
                let click = gtk::GestureClick::builder().button(3).build();
                click.connect_pressed(glib::clone!(
                    #[strong]
                    weak,
                    #[weak]
                    item,
                    move |click, _, x, y| {
                        let row = item.item().and_downcast::<gtk::TreeListRow>();
                        let (Some(inner), Some(widget)) = (weak.upgrade(), click.widget()) else {
                            return;
                        };
                        click.set_state(gtk::EventSequenceState::Claimed);
                        let clicked = row.map_or(Clicked::Nothing, |row| inner.clicked_for(&row));
                        inner.popup(clicked, &widget, x, y);
                    }
                ));
                if let Some(child) = item.child() {
                    child.add_controller(click);
                    child.add_controller(drag_source(&weak, item));
                    child.add_controller(drop_target(&weak, item));
                }
                if let Some(inner) = weak.upgrade() {
                    let mut rows = inner.rows.borrow_mut();
                    rows.retain(|row| row.upgrade().is_some());
                    rows.push(item.downgrade());
                }
            }
        ));
        factory.connect_bind(glib::clone!(
            #[strong]
            weak,
            move |_, item| {
                if let (Some(inner), Some(item)) =
                    (weak.upgrade(), item.downcast_ref::<gtk::ListItem>())
                {
                    bind_row(item, &inner.running.borrow(), &inner.tree.borrow());
                }
            }
        ));
        this.0.list.set_factory(Some(&factory));
        let on_open: Rc<dyn Fn(&Host)> = Rc::new(on_open);
        let activated = weak.clone();
        let open = on_open.clone();
        this.0.list.connect_activate(move |list, position| {
            let Some(model) = list.model() else { return };
            let Some(row) = model.item(position).and_downcast::<gtk::TreeListRow>() else {
                return;
            };
            // Enter on a selection of several sessions opens each of them,
            // as its menu does: many only after a question.
            if let Some(inner) = activated.upgrade().filter(|_| model.is_selected(position)) {
                let hosts = inner.selected_hosts();
                if hosts.len() > 1 {
                    if let Some(handler) = &*inner.on_request.borrow() {
                        handler(Request::OpenHosts(hosts));
                    }
                    return;
                }
            }
            match row_of(&row) {
                Some(Row::Node(Node::Host(host))) => open(&host),
                Some(Row::Node(Node::Folder { .. })) => row.set_expanded(!row.is_expanded()),
                _ => {}
            }
        });
        // Enter in the filter opens the one session it found, shown once
        // or more (GitHub issue 41).
        filter.connect_activate(glib::clone!(
            #[strong]
            weak,
            move |entry| {
                let Some(inner) = weak.upgrade() else { return };
                // What was typed last may not have been taken yet.
                if *inner.filter.borrow() != entry.text().as_str() {
                    inner.remember_collapsed();
                    *inner.filter.borrow_mut() = entry.text().to_string();
                    inner.refresh();
                }
                if let Some(host) = inner.only_host() {
                    on_open(&host);
                }
            }
        ));
        filter.connect_search_changed(glib::clone!(
            #[strong]
            weak,
            move |entry| {
                if let Some(inner) = weak.upgrade() {
                    inner.remember_collapsed();
                    *inner.filter.borrow_mut() = entry.text().to_string();
                    inner.refresh();
                }
            }
        ));
        this
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.0.root
    }

    #[cfg(test)]
    pub fn filter_entry(&self) -> &gtk::SearchEntry {
        &self.0.filter_entry
    }

    /// Ctrl+F outside the tabs: the filter takes the keyboard, with what it
    /// holds selected (GitHub issue 16).
    pub fn focus_filter(&self) {
        let entry = &self.0.filter_entry;
        entry.grab_focus();
        entry.select_region(0, -1);
    }

    /// Runs when the user picks something from the menu of a row.
    pub fn connect_request(&self, handler: impl Fn(Request) + 'static) {
        *self.0.on_request.borrow_mut() = Some(Box::new(handler));
    }

    /// Runs after every reload, e.g. to update the suggestions.
    pub fn connect_loaded(&self, handler: impl Fn(&Tree) + 'static) {
        *self.0.on_loaded.borrow_mut() = Some(Box::new(handler));
    }

    /// Reads the configuration on a worker thread and updates the tree.
    pub fn reload(&self) {
        let inner = self.0.clone();
        let generation = inner.generation.get() + 1;
        inner.generation.set(generation);
        // The folds only once: later the tree in the window knows them better.
        let first = !inner.loaded.get();
        glib::spawn_future_local(async move {
            let home = paths().home();
            let config_dir = paths().config();
            let state_dir = paths().state().join("lotse");
            let loaded = gio::spawn_blocking(move || {
                let folds = first.then(|| folds::read(&state_dir));
                (sessions::load(&home, &config_dir), folds)
            })
            .await;
            match loaded {
                Ok((tree, folds)) if inner.generation.get() == generation => {
                    if let Some(folds) = folds.filter(|_| !inner.loaded.get()) {
                        *inner.collapsed.borrow_mut() = folds;
                    }
                    inner.show(tree);
                }
                Ok(_) => {}
                Err(_) => glib::g_warning!("lotse", "Loading the session tree failed"),
            }
        });
    }

    /// What is selected in the tree: a session or a folder; of several the
    /// first.
    pub fn selected(&self) -> Selected {
        match self.0.first_selected().map(|row| clicked_of(&row)) {
            Some(Clicked::Host(host, _)) => Selected::Host(*host),
            Some(Clicked::Folder(path)) => Selected::Folder(path),
            Some(Clicked::Hosts(_) | Clicked::Several(..) | Clicked::Nothing) | None => {
                Selected::Nothing
            }
        }
    }

    /// The tree as it was read last.
    pub fn tree(&self) -> Tree {
        self.0.tree.borrow().clone()
    }

    /// Every folder of the tree as it is typed ("A/B"), sorted, each above
    /// the folders in it (GitHub issue 52).
    pub fn folder_names(&self) -> Vec<String> {
        let mut all = BTreeSet::new();
        folder_paths(&self.0.tree.borrow().folders, &mut Vec::new(), &mut all);
        all.into_iter().map(|path| path.join("/")).collect()
    }

    /// The sessions in a folder and its folders, see `Tree::hosts_in`.
    pub fn hosts_in(&self, path: &[String]) -> Vec<Host> {
        self.0.tree.borrow().hosts_in(path)
    }

    /// Symbol, terminal look and the like of the session with this key.
    /// Whether Lotse made this SSH session and may change its file, as the
    /// tree was last read.
    pub fn is_own_ssh(&self, alias: &str) -> bool {
        self.0.tree.borrow().own_ssh.contains(alias)
    }

    pub fn extras_of(&self, key: &str) -> Option<crate::extras::Extras> {
        self.0.tree.borrow().extras.get(key).cloned()
    }

    /// The symbol of a folder, by the names that lead to it.
    pub fn folder_icon(&self, path: &[String]) -> Option<Icon> {
        self.0.tree.borrow().folder_icons.get(path).copied()
    }

    /// The key of the SSH session that `name` means: its first name, also
    /// for a further name of its Host line. Any other name stays as it is.
    pub fn ssh_key(&self, name: &str) -> String {
        let tree = self.0.tree.borrow();
        let host = tree
            .ssh_hosts
            .iter()
            .find(|h| h.also.iter().any(|a| a == name));
        host.map_or_else(|| name.to_owned(), |h| h.alias.clone())
    }

    /// The name shown for the SSH session `alias`, where it is another one
    /// (GitHub issue 59).
    pub fn title_of(&self, alias: &str) -> Option<String> {
        let tree = self.0.tree.borrow();
        let host = tree.ssh_hosts.iter().find(|h| h.alias == alias)?;
        Some(host.title.clone()).filter(|title| !title.is_empty())
    }

    /// Every name of the SSH session `alias`, it first; `alias` alone for
    /// any other.
    pub fn ssh_names(&self, alias: &str) -> Vec<String> {
        let tree = self.0.tree.borrow();
        let host = tree.ssh_hosts.iter().find(|h| h.alias == alias);
        host.map_or_else(|| vec![alias.to_owned()], |h| h.names().cloned().collect())
    }

    /// The user that the configuration sets for `alias`.
    pub fn user_of(&self, alias: &str) -> Option<String> {
        let tree = self.0.tree.borrow();
        let host = tree.ssh_hosts.iter().find(|h| h.alias == alias)?;
        host.user.clone()
    }

    pub fn set_show_ssh_hosts(&self, show: bool) {
        self.0.remember_collapsed();
        if self.0.show_ssh_hosts.replace(show) != show {
            self.0.refresh();
        }
    }

    /// Updates the green dots.
    pub fn set_running(&self, aliases: HashSet<String>) {
        *self.0.running.borrow_mut() = aliases;
        let running = self.0.running.borrow();
        let tree = self.0.tree.borrow();
        for item in self.0.rows.borrow().iter().filter_map(|r| r.upgrade()) {
            bind_row(&item, &running, &tree);
        }
    }
}

impl Inner {
    /// The menu and its actions, and the ways to open it without a row: the
    /// right button on the free area, and the keyboard.
    fn setup_menu(self: &Rc<Self>) {
        self.menu.set_parent(&self.root);
        self.menu.set_halign(gtk::Align::Start);
        let menu = self.menu.downgrade();
        self.root.connect_destroy(move |_| {
            if let Some(menu) = menu.upgrade() {
                menu.unparent();
            }
        });
        self.root.insert_action_group("tree", Some(&self.actions));
        for (name, _) in host_menu()
            .iter()
            .chain(&folder_menu())
            .chain(&hosts_menu(0))
        {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(self);
            action.connect_activate(move |action, _| {
                if let Some(inner) = weak.upgrade() {
                    inner.request(&action.name());
                }
            });
            self.actions.add_action(&action);
        }
        let click = gtk::GestureClick::builder().button(3).build();
        let weak = Rc::downgrade(self);
        click.connect_pressed(move |click, _, x, y| {
            if let (Some(inner), Some(widget)) = (weak.upgrade(), click.widget()) {
                inner.popup(Clicked::Nothing, &widget, x, y);
            }
        });
        self.stack.add_controller(click);
        // A click anywhere in the tree brings the keyboard into it: GTK
        // leaves it where it was, in a terminal say, for a heading, below the
        // rows and for the menu of a row (GitHub issue 28). Before the rows,
        // which claim the click; nothing is claimed here.
        for button in [gtk::gdk::BUTTON_PRIMARY, gtk::gdk::BUTTON_SECONDARY] {
            let click = gtk::GestureClick::builder()
                .button(button)
                .propagation_phase(gtk::PropagationPhase::Capture)
                .name(KEYBOARD_TO_TREE)
                .build();
            let weak = Rc::downgrade(self);
            click.connect_pressed(move |click, _, x, y| {
                let (Some(inner), Some(widget)) = (weak.upgrade(), click.widget()) else {
                    return;
                };
                let picked = widget.pick(x, y, gtk::PickFlags::DEFAULT);
                // Now, before the row answers: its menu gives the keyboard
                // back to where it was when it closes.
                inner.keyboard_to_tree(picked.as_ref());
            });
            self.stack.add_controller(click);
        }
        // Before the list itself, which moves the focus with the arrows.
        let keys = gtk::EventControllerKey::builder()
            .propagation_phase(gtk::PropagationPhase::Capture)
            .build();
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, state| {
            let Some(inner) = weak.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let plain = (state & gtk::accelerator_get_default_mod_mask()).is_empty();
            // The arrows pass over the headings (GitHub issue 21).
            let step = match key {
                gtk::gdk::Key::Down | gtk::gdk::Key::KP_Down => Some(true),
                gtk::gdk::Key::Up | gtk::gdk::Key::KP_Up => Some(false),
                _ => None,
            };
            if let Some(down) = step.filter(|_| plain) {
                return if inner.step_over_headings(down) {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                };
            }
            // F2: rename a folder, or edit a session in the dialog with
            // the keyboard on its name (GitHub issue 36).
            if plain && key == gtk::gdk::Key::F2 {
                return if inner.rename_selected() {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                };
            }
            if plain && matches!(key, gtk::gdk::Key::Delete | gtk::gdk::Key::KP_Delete) {
                return if inner.delete_selected() {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                };
            }
            // Ctrl+C and Ctrl+V: copies, as "Duplicate" makes them (GitHub
            // issue 44).
            let ctrl = (state & gtk::accelerator_get_default_mod_mask())
                == gtk::gdk::ModifierType::CONTROL_MASK;
            let done = match key.to_lower() {
                gtk::gdk::Key::c if ctrl => Some(inner.copy_selected()),
                gtk::gdk::Key::v if ctrl => Some(inner.paste_copied()),
                _ => None,
            };
            if let Some(done) = done {
                return if done {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                };
            }
            let menu_key = key == gtk::gdk::Key::Menu
                || (key == gtk::gdk::Key::F10
                    && state.contains(gtk::gdk::ModifierType::SHIFT_MASK));
            if !menu_key {
                return glib::Propagation::Proceed;
            }
            let row = inner.first_selected();
            let clicked = row.map_or(Clicked::Nothing, |row| inner.clicked_for(&row));
            inner.popup(clicked, &inner.list, 8.0, 8.0);
            glib::Propagation::Stop
        });
        self.list.add_controller(keys);
        // The focus that comes into the list, from the filter with an arrow
        // or Tab, starts on the first row, a heading: it goes on to a session
        // or folder (GitHub issue 21). Once the list has placed it.
        let focus = gtk::EventControllerFocus::new();
        let weak = Rc::downgrade(self);
        focus.connect_enter(move |_| {
            let select = weak
                .upgrade()
                .is_some_and(|inner| !inner.pointer_focus.get());
            let weak = weak.clone();
            glib::idle_add_local_once(move || {
                if let Some(inner) = weak.upgrade() {
                    inner.leave_heading(select);
                }
            });
        });
        self.list.add_controller(focus);
    }

    /// The row that has the keyboard focus, if it is one of this list.
    fn focused_row(&self) -> Option<gtk::TreeListRow> {
        let list: &gtk::Widget = self.list.upcast_ref();
        let mut widget = self.list.root()?.focus()?;
        while widget != *list {
            // The row of the list holds the expander that bind_row fills.
            let expander = widget
                .downcast_ref::<gtk::TreeExpander>()
                .cloned()
                .or_else(|| widget.first_child().and_downcast::<gtk::TreeExpander>());
            if let Some(row) = expander.and_then(|e| e.list_row()) {
                return Some(row);
            }
            widget = widget.parent()?;
        }
        None
    }

    /// The first row from `start` on in this direction that is no heading.
    fn row_after(&self, start: u32, down: bool) -> Option<u32> {
        let model = self.list.model()?;
        let mut position = start;
        loop {
            if position >= model.n_items() {
                return None;
            }
            if !is_heading(&model, position) {
                return Some(position);
            }
            position = if down {
                position.checked_add(1)?
            } else {
                position.checked_sub(1)?
            };
        }
    }

    /// An arrow key: where the next row in its direction is a heading, the
    /// focus goes past it to the next session or folder. Returns whether it
    /// did; otherwise the list moves the focus itself.
    fn step_over_headings(&self, down: bool) -> bool {
        let Some(row) = self.focused_row() else {
            return false;
        };
        let next = if down {
            row.position().checked_add(1)
        } else {
            row.position().checked_sub(1)
        };
        let Some(next) = next else {
            return false;
        };
        let Some(model) = self.list.model() else {
            return false;
        };
        if next >= model.n_items() || !is_heading(&model, next) {
            return false;
        }
        // Nothing beyond the heading: the focus stays where it is. The
        // selection goes with it, as with the arrows of the list itself.
        if let Some(target) = self.row_after(next, down) {
            self.list.scroll_to(target, FOCUS_AND_SELECT, None);
        }
        true
    }

    /// The focus on a heading goes on to the next session or folder below
    /// it, or above it at the end of the list.
    /// The keyboard to the row of a click in the list, or to the last row
    /// for one below the rows, unless it is in the list already. A heading
    /// passes it on, as for the arrows.
    fn keyboard_to_tree(&self, picked: Option<&gtk::Widget>) {
        let list: &gtk::Widget = self.list.upcast_ref();
        let Some(picked) = picked.filter(|w| *w == list || w.is_ancestor(list)) else {
            return;
        };
        let focus = self.list.root().and_then(|root| root.focus());
        if focus.is_some_and(|focus| focus == *list || focus.is_ancestor(list)) {
            return;
        }
        // The rows are the children of the list.
        let row = std::iter::successors(Some(picked.clone()), gtk::Widget::parent)
            .find(|widget| widget.parent().as_ref() == Some(list))
            .or_else(|| {
                std::iter::successors(self.list.last_child(), gtk::Widget::prev_sibling)
                    .find(|row| row.is_mapped())
            });
        if let Some(row) = row {
            // A click selects what it means itself.
            self.pointer_focus.set(true);
            row.grab_focus();
            self.pointer_focus.set(false);
        }
    }

    /// `select`: as the keyboard came, the row it goes on to is selected,
    /// as an arrow in the list does (GitHub issue 34).
    fn leave_heading(&self, select: bool) {
        let Some(row) = self.focused_row() else {
            return;
        };
        let position = row.position();
        let Some(model) = self.list.model() else {
            return;
        };
        if !is_heading(&model, position) {
            return;
        }
        let target = self
            .row_after(position, true)
            .or_else(|| self.row_after(position, false));
        let flags = if select {
            FOCUS_AND_SELECT
        } else {
            gtk::ListScrollFlags::FOCUS
        };
        if let Some(target) = target {
            self.list.scroll_to(target, flags, None);
        }
    }

    /// The first selected row that is no heading: Ctrl+A and a range with
    /// Shift select headings too, which a click cannot.
    fn first_selected(&self) -> Option<gtk::TreeListRow> {
        let model = self.list.model()?;
        (0..model.n_items())
            .filter(|p| model.is_selected(*p))
            .filter_map(|p| model.item(p).and_downcast::<gtk::TreeListRow>())
            .find(|row| !matches!(row_of(row), Some(Row::Heading { .. }) | None))
    }

    /// The sessions of the selected rows, each once, in the order of the
    /// tree; folders do not count.
    fn selected_hosts(&self) -> Vec<Host> {
        let Some(model) = self.list.model() else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        let mut hosts = Vec::new();
        for position in (0..model.n_items()).filter(|p| model.is_selected(*p)) {
            let row = model.item(position).and_downcast::<gtk::TreeListRow>();
            if let Some(Row::Node(Node::Host(host))) = row.as_ref().and_then(row_of) {
                if seen.insert(host.key()) {
                    hosts.push(host);
                }
            }
        }
        hosts
    }

    /// What a menu on this row acts on: all that is selected, where the row
    /// is one of more than one selected (GitHub issues 7 and 62), else the
    /// row.
    fn clicked_for(&self, row: &gtk::TreeListRow) -> Clicked {
        let selected = self
            .list
            .model()
            .is_some_and(|model| model.is_selected(row.position()));
        if !selected {
            return clicked_of(row);
        }
        let (folders, hosts) = (self.selected_folders(), self.selected_hosts());
        match (folders.len(), hosts.len()) {
            (0, 2..) => Clicked::Hosts(hosts),
            (1.., 1..) | (2.., 0) => Clicked::Several(folders, hosts),
            // Also on a row of a folder inside the selected one.
            (1, 0) => Clicked::Folder(folders[0].clone()),
            _ => clicked_of(row),
        }
    }

    /// What a drag that starts on this row takes along (GitHub issue 51):
    /// the sessions of the selection, where the row is one of them, else
    /// the session of the row. Folders and headings take nothing.
    fn dragged(&self, row: &gtk::TreeListRow) -> Vec<Host> {
        let Some(Row::Node(Node::Host(host))) = row_of(row) else {
            return Vec::new();
        };
        let selected = self
            .list
            .model()
            .is_some_and(|model| model.is_selected(row.position()));
        let hosts = if selected {
            self.selected_hosts()
        } else {
            Vec::new()
        };
        if hosts.iter().any(|other| other.key() == host.key()) {
            hosts
        } else {
            vec![host]
        }
    }

    /// The folder that a drop on this row puts the sessions into: the
    /// folder of the row, or the folder that the session of the row is in;
    /// the top of the tree on its top node. Nothing outside the sessions of
    /// the user (Favorites, the hosts of the SSH configuration).
    fn drop_folder(&self, row: &gtk::TreeListRow) -> Option<Vec<String>> {
        match row_of(row)? {
            Row::Heading { node, .. } => node.then(Vec::new),
            Row::Node(_) => self.in_user_sessions(row).then(|| names_to(row)),
        }
    }

    /// Whether the row lies below the top node of the user's sessions.
    fn in_user_sessions(&self, row: &gtk::TreeListRow) -> bool {
        let mut top = row.clone();
        while let Some(parent) = top.parent() {
            top = parent;
        }
        let Some(model) = self.list.model() else {
            return false;
        };
        let mut position = top.position();
        loop {
            let above = model.item(position).and_downcast::<gtk::TreeListRow>();
            if let Some(Row::Heading { node, .. }) = above.as_ref().and_then(row_of) {
                return node;
            }
            let Some(next) = position.checked_sub(1) else {
                return false;
            };
            position = next;
        }
    }

    /// Moves the sessions of a drag (by their keys) into `folder`; those
    /// that are there already stay. Returns whether one is moved.
    fn drop_hosts(&self, keys: &[String], folder: &[String]) -> bool {
        let hosts: Vec<Host> = {
            let tree = self.tree.borrow();
            keys.iter()
                .filter_map(|key| tree.host_by_key(key))
                .filter(|host| {
                    sessions::folder_of(&tree.folders, host).unwrap_or_default() != folder
                })
                .collect()
        };
        if hosts.is_empty() {
            return false;
        }
        if let Some(handler) = &*self.on_request.borrow() {
            handler(Request::DropHosts(hosts, folder.join("/")));
        }
        true
    }

    /// The selected folders in the order of the tree, without those that lie
    /// in another selected folder: deleting that one deletes them too.
    fn selected_folders(&self) -> Vec<Vec<String>> {
        let Some(model) = self.list.model() else {
            return Vec::new();
        };
        let all: Vec<Vec<String>> = (0..model.n_items())
            .filter(|p| model.is_selected(*p))
            .filter_map(|p| model.item(p).and_downcast::<gtk::TreeListRow>())
            .filter_map(|row| match clicked_of(&row) {
                Clicked::Folder(path) => Some(path),
                _ => None,
            })
            .collect();
        let inside = |path: &Vec<String>| {
            all.iter()
                .any(|other| other.len() < path.len() && path.starts_with(other))
        };
        all.iter().filter(|path| !inside(path)).cloned().collect()
    }

    /// The sessions in these folders and the folders in them, but those in
    /// `skip`: Lotse's own, and how many others.
    fn inside(&self, folders: &[Vec<String>], skip: &[Host]) -> Inside {
        let tree = self.tree.borrow();
        let mut inside = Inside::default();
        let mut seen: HashSet<String> = skip.iter().map(Host::key).collect();
        for host in folders.iter().flat_map(|path| tree.hosts_in(path)) {
            if !seen.insert(host.key()) {
                continue;
            }
            if self.is_own(&host) {
                inside.own.push(host);
            } else {
                inside.others += 1;
            }
        }
        inside
    }

    /// The sessions in these folders and the folders in them, and `hosts`,
    /// each once.
    fn all_in(&self, folders: &[Vec<String>], hosts: &[Host]) -> Vec<Host> {
        let tree = self.tree.borrow();
        let mut seen = HashSet::new();
        let inside = folders.iter().flat_map(|path| tree.hosts_in(path));
        inside
            .chain(hosts.iter().cloned())
            .filter(|host| seen.insert(host.key()))
            .collect()
    }

    /// The one session that the filter shows, if it shows exactly one,
    /// maybe in several places (Favorites and a folder).
    fn only_host(&self) -> Option<Host> {
        let shown = self.stack.visible_child_name().as_deref() == Some("list");
        if !shown || self.filter.borrow().trim().is_empty() {
            return None;
        }
        let model = self.list.model()?;
        let mut found: Option<Host> = None;
        for position in 0..model.n_items() {
            let Some(row) = model.item(position).and_downcast::<gtk::TreeListRow>() else {
                continue;
            };
            if let Some(Row::Node(Node::Host(host))) = row_of(&row) {
                match &found {
                    Some(one) if one.key() != host.key() => return None,
                    Some(_) => {}
                    None => found = Some(host),
                }
            }
        }
        found
    }

    /// F2. One folder: "Rename Folder…"; one session: "Edit…", whose
    /// dialog starts on the name. Nothing for more than one.
    fn rename_selected(&self) -> bool {
        let hosts = self.selected_hosts();
        let folders = self.selected_folders();
        let (clicked, action) = match (folders.as_slice(), hosts.as_slice()) {
            ([], [host]) => (Clicked::Host(Box::new(host.clone()), Vec::new()), "edit"),
            ([folder], []) => (Clicked::Folder(folder.clone()), "rename-folder"),
            _ => return false,
        };
        self.prepare(clicked);
        if !self.actions.is_action_enabled(action) {
            return false;
        }
        self.renaming.set(true);
        self.request(action);
        self.renaming.set(false);
        true
    }

    /// Ctrl+C: notes the selected sessions that "Duplicate" can copy.
    /// Returns whether there was one; folders are left out.
    fn copy_selected(&self) -> bool {
        let keys: Vec<String> = self
            .selected_hosts()
            .iter()
            .filter(|host| self.is_own(host))
            .map(Host::key)
            .collect();
        if keys.is_empty() {
            return false;
        }
        *self.copied.borrow_mut() = keys;
        true
    }

    /// Ctrl+V: "Duplicate" for each session of the last Ctrl+C that is
    /// still there. Returns whether there was one.
    fn paste_copied(&self) -> bool {
        let hosts: Vec<Host> = {
            let tree = self.tree.borrow();
            self.copied
                .borrow()
                .iter()
                .filter_map(|key| tree.host_by_key(key))
                .collect()
        };
        let mut done = false;
        for host in hosts {
            self.prepare(Clicked::Host(Box::new(host), Vec::new()));
            if self.actions.is_action_enabled("duplicate") {
                self.request("duplicate");
                done = true;
            }
        }
        done
    }

    /// The key Delete: asks to delete what is selected, as its menu would.
    /// Returns whether there was something to delete.
    fn delete_selected(&self) -> bool {
        let hosts = self.selected_hosts();
        let folders = self.selected_folders();
        let (clicked, action) = match (folders.as_slice(), hosts.as_slice()) {
            ([], []) => return false,
            ([], [host]) => (Clicked::Host(Box::new(host.clone()), Vec::new()), "delete"),
            ([], _) => (Clicked::Hosts(hosts), "delete-selected"),
            ([folder], []) => (Clicked::Folder(folder.clone()), "delete-folder"),
            _ => (Clicked::Several(folders, hosts), "delete-selected"),
        };
        self.prepare(clicked);
        if !self.actions.is_action_enabled(action) {
            return false;
        }
        self.request(action);
        true
    }

    /// Whether a session is one that Lotse can change: its own SSH sessions and
    /// the RDP profiles, but no host of ~/.ssh/config.
    fn is_own(&self, host: &Host) -> bool {
        match host {
            Host::Ssh(host) => self.tree.borrow().own_ssh.contains(&host.alias),
            Host::Rdp(_) | Host::Plain(_) => true,
        }
    }

    /// The entries for what was clicked, and which of them can be used.
    fn entries(&self, clicked: &Clicked) -> Vec<(&'static str, String, bool)> {
        let entry = |(name, text): (&'static str, String), enabled| (name, text, enabled);
        let all =
            |entries: [(&'static str, String); 6]| entries.into_iter().map(|e| entry(e, true));
        match clicked {
            Clicked::Host(host, _) => {
                let own = self.is_own(host);
                // A serial line has no host to ping or to check.
                let checkable = place_of(host).is_some();
                let entries = host_menu().into_iter();
                entries
                    .map(|e| {
                        let enabled = match e.0 {
                            "move" => true,
                            "ping" | "check-port" => checkable,
                            "log-in-as" => matches!(host.as_ref(), Host::Ssh(_)),
                            // A host of ~/.ssh/config as well (decision 291).
                            "edit" | "delete" => own || matches!(host.as_ref(), Host::Ssh(_)),
                            _ => own,
                        };
                        entry(e, enabled)
                    })
                    .collect()
            }
            Clicked::Folder(_) => all(folder_menu()).collect(),
            Clicked::Hosts(hosts) => {
                // Only sessions that Lotse may delete: no host of
                // ~/.ssh/config, whose deletion shows its own lines.
                let deletable = hosts.iter().all(|host| self.is_own(host));
                let entries = hosts_menu(hosts.len()).into_iter();
                entries
                    .map(|e| {
                        let enabled = e.0 != "delete-selected" || deletable;
                        entry(e, enabled)
                    })
                    .collect()
            }
            Clicked::Several(folders, hosts) => {
                let inside = self.all_in(folders, hosts);
                // Hosts of ~/.ssh/config are deleted one by one, with their
                // lines (decision 291).
                let deletable = hosts.iter().all(|host| self.is_own(host));
                let entries = hosts_menu(inside.len()).into_iter();
                entries
                    // Only sessions are moved into another folder.
                    .filter(|e| e.0 != "move-selected" || !hosts.is_empty())
                    .map(|mut e| {
                        if e.0 == "open-selected" && inside.len() < 2 {
                            e.1 = gettext("Open All Sessions");
                        }
                        let enabled = match e.0 {
                            "delete-selected" => deletable,
                            _ => !inside.is_empty(),
                        };
                        entry(e, enabled)
                    })
                    .collect()
            }
            Clicked::Nothing => all(folder_menu())
                .take(2)
                .chain([entry(change_ways(), true)])
                .collect(),
        }
    }

    /// The request to change the jump hosts of these sessions: those that
    /// have them or could have them, the ones that Lotse may not change by
    /// name.
    fn change_ways_of(&self, hosts: Vec<Host>) -> Request {
        let mut own = Vec::new();
        let mut others = Vec::new();
        for host in hosts {
            let way = match &host {
                Host::Ssh(_) | Host::Rdp(_) => true,
                Host::Plain(plain) => matches!(plain.link, lotse_core::plain::Link::Vnc { .. }),
            };
            if !way {
                continue;
            }
            if self.is_own(&host) {
                own.push(host);
            } else {
                others.push(host.name().to_owned());
            }
        }
        Request::ChangeWays { hosts: own, others }
    }

    fn prepare(&self, clicked: Clicked) {
        let entries = self.entries(&clicked);
        let model = gio::Menu::new();
        for (name, text, enabled) in &entries {
            model.append(Some(text), Some(&format!("tree.{name}")));
            let action = self.actions.lookup_action(name);
            if let Some(action) = action.and_downcast::<gio::SimpleAction>() {
                action.set_enabled(*enabled);
            }
        }
        self.menu.set_menu_model(Some(&model));
        *self.clicked.borrow_mut() = clicked;
    }

    fn popup(&self, clicked: Clicked, widget: &impl IsA<gtk::Widget>, x: f64, y: f64) {
        self.prepare(clicked);
        let point = gtk::graphene::Point::new(x as f32, y as f32);
        let at = widget.compute_point(&self.root, &point).unwrap_or(point);
        let place = gtk::gdk::Rectangle::new(at.x() as i32, at.y() as i32, 1, 1);
        self.menu.set_pointing_to(Some(&place));
        self.menu.popup();
    }

    /// Hands what was picked to the window.
    fn request(&self, action: &str) {
        let clicked = self.clicked.borrow().clone();
        let request = match (action, clicked) {
            ("edit" | "delete", Clicked::Host(host, _)) if !self.is_own(&host) => {
                let Host::Ssh(ssh) = *host else { return };
                if action == "edit" {
                    Request::EditConfig(ssh.alias)
                } else {
                    Request::DeleteConfig(ssh.alias)
                }
            }
            ("edit", Clicked::Host(host, _)) if self.renaming.get() => Request::Rename(*host),
            ("edit", Clicked::Host(host, _)) => Request::Edit(*host),
            ("duplicate", Clicked::Host(host, _)) => Request::Duplicate(*host),
            ("move", Clicked::Host(host, folder)) => {
                // A row under "Favorites" is in no folder itself: the first
                // folder that holds the session is the one to start from.
                let folder = if folder.is_empty() {
                    sessions::folder_of(&self.tree.borrow().folders, &host).unwrap_or_default()
                } else {
                    folder
                };
                Request::Move(*host, folder.join("/"))
            }
            ("delete", Clicked::Host(host, _)) => Request::Delete(*host),
            ("new-session", Clicked::Folder(path)) => Request::NewSession(path.join("/")),
            ("new-session", Clicked::Nothing) => Request::NewSession(String::new()),
            ("new-folder", Clicked::Folder(path)) => Request::NewFolder(path),
            ("new-folder", Clicked::Nothing) => Request::NewFolder(Vec::new()),
            ("rename-folder", Clicked::Folder(path)) => Request::RenameFolder(path),
            ("delete-folder", Clicked::Folder(path)) => {
                let inside = self.inside(std::slice::from_ref(&path), &[]);
                Request::DeleteFolder { path, inside }
            }
            ("ping", Clicked::Host(host, _)) => Request::Ping(*host),
            ("check-port", Clicked::Host(host, _)) => Request::CheckPort(*host),
            ("log-in-as", Clicked::Host(host, _)) => {
                let Host::Ssh(ssh) = *host else { return };
                Request::LogInAs(ssh.alias)
            }
            ("open-all", Clicked::Folder(path)) => Request::OpenAll(path),
            ("open-selected", Clicked::Hosts(hosts)) => Request::OpenHosts(hosts),
            ("move-selected", Clicked::Hosts(hosts) | Clicked::Several(_, hosts)) => {
                // The folder all of them are in is the one to start from.
                let folders: Vec<Vec<String>> = {
                    let tree = self.tree.borrow();
                    hosts
                        .iter()
                        .map(|host| sessions::folder_of(&tree.folders, host).unwrap_or_default())
                        .collect()
                };
                let shared = match folders.split_first() {
                    Some((first, rest)) if rest.iter().all(|other| other == first) => {
                        first.join("/")
                    }
                    _ => String::new(),
                };
                Request::MoveHosts(hosts, shared)
            }
            ("delete-selected", Clicked::Hosts(hosts)) => Request::DeleteHosts(hosts),
            // One question for all of them.
            ("delete-selected", Clicked::Several(folders, hosts)) => {
                let inside = self.inside(&folders, &hosts);
                Request::DeleteFolders {
                    folders,
                    hosts,
                    inside,
                }
            }
            ("open-selected", Clicked::Several(folders, hosts)) => {
                Request::OpenHosts(self.all_in(&folders, &hosts))
            }
            ("change-ways", Clicked::Several(folders, hosts)) => {
                self.change_ways_of(self.all_in(&folders, &hosts))
            }
            ("change-ways", Clicked::Hosts(hosts)) => self.change_ways_of(hosts),
            ("change-ways", Clicked::Folder(path)) => {
                let hosts = self.tree.borrow().hosts_in(&path);
                self.change_ways_of(hosts)
            }
            ("change-ways", Clicked::Nothing) => {
                let hosts = self.tree.borrow().hosts_in(&[]);
                self.change_ways_of(hosts)
            }
            _ => return,
        };
        if let Some(handler) = &*self.on_request.borrow() {
            handler(request);
        }
    }

    /// Takes over which of the visible folders are open and which are closed,
    /// before the model is rebuilt and whenever the user opens or closes one.
    /// Folders that are not visible keep what they had. Under a filter,
    /// which opens all, nothing. Returns whether anything changed.
    fn remember_collapsed(&self) -> bool {
        if !self.filter.borrow().trim().is_empty() {
            return false;
        }
        let Some(model) = self.list.model() else {
            return false;
        };
        let mut collapsed = self.collapsed.borrow_mut();
        let mut changed = false;
        for position in 0..model.n_items() {
            let row = model.item(position).and_downcast::<gtk::TreeListRow>();
            let Some(row) = row else { continue };
            let Some(names) = folder_names(&row) else {
                continue;
            };
            changed |= if row.is_expanded() {
                collapsed.remove(&names)
            } else {
                collapsed.insert(names)
            };
        }
        changed
    }

    /// Opens or closes every folder, at every depth (GitHub issue 11). Under
    /// a filter only those shown, and nothing is remembered.
    fn set_all_expanded(self: &Rc<Self>, expanded: bool) {
        // Before the first load the tree is empty: saving now would empty
        // folds.toml before it is read.
        if !self.loaded.get() {
            return;
        }
        if self.filter.borrow().trim().is_empty() {
            let mut all = BTreeSet::new();
            if !expanded {
                folder_paths(&self.tree.borrow().folders, &mut Vec::new(), &mut all);
            }
            *self.collapsed.borrow_mut() = all;
            self.refresh();
            self.save_folds();
            return;
        }
        let Some(model) = self.list.model() else {
            return;
        };
        // From the end, so that closing a folder moves none still to come.
        for position in (0..model.n_items()).rev() {
            let row = model.item(position).and_downcast::<gtk::TreeListRow>();
            if let Some(row) = row.filter(|row| row.is_expandable()) {
                row.set_expanded(expanded);
            }
        }
    }

    /// Writes the folds of the folders that the tree has, one write at a
    /// time, in the background.
    fn save_folds(self: &Rc<Self>) {
        if self.saving.replace(true) {
            self.save_again.set(true);
            return;
        }
        let inner = self.clone();
        glib::spawn_future_local(async move {
            loop {
                inner.save_again.set(false);
                let mut known = BTreeSet::new();
                folder_paths(&inner.tree.borrow().folders, &mut Vec::new(), &mut known);
                let folds: BTreeSet<Folder> = inner
                    .collapsed
                    .borrow()
                    .intersection(&known)
                    .cloned()
                    .collect();
                let state_dir = paths().state().join("lotse");
                let written = gio::spawn_blocking(move || folds::write(&state_dir, &folds)).await;
                if !matches!(written, Ok(Ok(()))) {
                    glib::g_warning!("lotse", "The folds of the session tree were not saved");
                }
                if !inner.save_again.get() {
                    break;
                }
            }
            inner.saving.set(false);
        });
    }

    fn show(self: &Rc<Self>, tree: Tree) {
        self.problems.set_visible(!tree.problems.is_empty());
        self.problems
            .set_tooltip_text(Some(&tree.problems.join("\n")));
        if let Some(handler) = &*self.on_loaded.borrow() {
            handler(&tree);
        }
        self.remember_collapsed();
        *self.tree.borrow_mut() = tree;
        self.loaded.set(true);
        self.refresh();
    }

    fn refresh(self: &Rc<Self>) {
        // Nothing to say before the first load has finished.
        if !self.loaded.get() {
            return;
        }
        let tree = self.tree.borrow();
        let show_hosts = self.show_ssh_hosts.get();
        let filter = self.filter.borrow();
        let nothing = tree.is_empty() && (!show_hosts || tree.ssh_hosts.is_empty());
        if nothing {
            self.empty_text.set_label(&if show_hosts {
                gettext("No sessions yet, and no hosts in ~/.ssh/config. Create a session, or take yours over from MobaXterm.")
            } else {
                gettext("No sessions yet. Create one, take yours over from MobaXterm, or show the hosts of ~/.ssh/config.")
            });
            self.first_steps.set_visible(true);
            self.empty_button.set_visible(!show_hosts);
            self.stack.set_visible_child_name("empty");
            return;
        }
        let tree = tree.filtered(&filter);
        if tree.is_empty() && (!show_hosts || tree.ssh_hosts.is_empty()) {
            self.empty_text.set_label(&gettext("No matches."));
            self.first_steps.set_visible(false);
            self.empty_button.set_visible(false);
            self.stack.set_visible_child_name("empty");
            return;
        }
        let rows = gio::ListStore::new::<glib::BoxedAnyObject>();
        let section = |text: String, icon: Option<&'static str>, node: bool, nodes: Vec<Node>| {
            if nodes.is_empty() {
                return;
            }
            rows.append(&glib::BoxedAnyObject::new(Row::Heading {
                text,
                icon,
                node,
            }));
            for node in nodes {
                rows.append(&glib::BoxedAnyObject::new(Row::Node(node)));
            }
        };
        let hosts = |list: &[SshHost]| {
            let hosts = list.iter().cloned().map(Host::Ssh);
            hosts.map(Node::Host).collect()
        };
        let favorites = tree.favorites.iter().cloned().map(Node::Host);
        section(
            gettext("Favorites"),
            Some(crate::icons::NON_STARRED),
            false,
            favorites.collect(),
        );
        // The top node of the sessions and their folders.
        section(
            gettext("User sessions"),
            Some(USER_SESSIONS_ICON),
            true,
            tree.folders.clone(),
        );
        // Only those that the sessions above do not hold (GitHub issue 14).
        if show_hosts {
            section(
                gettext("SSH configuration"),
                None,
                false,
                hosts(&tree.unplaced_ssh_hosts()),
            );
        }
        let model = gtk::TreeListModel::new(rows, false, true, |item| {
            let row = item.downcast_ref::<glib::BoxedAnyObject>()?;
            match &*row.borrow::<Row>() {
                Row::Node(Node::Folder { children, .. }) => Some(store(children).upcast()),
                _ => None,
            }
        });
        // A filter shows all its matches.
        if filter.trim().is_empty() {
            let collapsed = self.collapsed.borrow();
            let mut position = 0;
            while let Some(row) = model.item(position).and_downcast::<gtk::TreeListRow>() {
                if folder_names(&row).is_some_and(|names| collapsed.contains(&names)) {
                    row.set_expanded(false);
                }
                position += 1;
            }
        }
        // Several rows with Ctrl and Shift (GitHub issue 7).
        let selection = gtk::MultiSelection::new(Some(model.clone()));
        // A click cannot select a heading (bind_row), Ctrl+A and a range
        // with Shift can: they are unselected again (GitHub issue 22).
        selection.connect_selection_changed(|selection, position, count| {
            let headings: Vec<u32> = (position..position.saturating_add(count))
                .filter(|p| selection.is_selected(*p) && is_heading(selection, *p))
                .collect();
            for position in headings {
                selection.unselect_item(position);
            }
        });
        // A new model starts at the top: after saving a session the list
        // stays where it was (GitHub issue 31), with another filter not.
        let same = self.shown_filter.replace(Some(filter.clone())).as_ref() == Some(&*filter);
        let scrolled = self.list.vadjustment().map(|a| a.value());
        self.list.set_model(Some(&selection));
        self.stack.set_visible_child_name("list");
        if let Some(value) = scrolled.filter(|value| same && *value > 0.0) {
            self.keep_scrolled(value);
        }
        // From now on each folder that the user opens or closes is kept.
        let weak = Rc::downgrade(self);
        model.connect_items_changed(move |model, position, _, added| {
            let Some(inner) = weak.upgrade() else { return };
            if inner.restoring.get() {
                return;
            }
            inner.restore_folds(model, position, added);
            if inner.remember_collapsed() {
                inner.save_folds();
            }
        });
    }

    /// Scrolls the list back to `value`. GTK puts a list with a new model
    /// back to the top as it lays it out, and learns the height of the rows
    /// only as they are shown: for a moment each change goes back there.
    /// The user's own scrolling changes the value, not the size, and stays.
    fn keep_scrolled(&self, value: f64) {
        let Some(adjustment) = self.list.vadjustment() else {
            return;
        };
        let reach = move |adjustment: &gtk::Adjustment| {
            let most = (adjustment.upper() - adjustment.page_size()).max(0.0);
            adjustment.set_value(value.min(most));
        };
        reach(&adjustment);
        let changed = adjustment.connect_changed(reach);
        // GTK lays the new model out from the top and would draw one frame
        // there before an idle callback could correct it (GitHub issue 31):
        // set the place again in the layout of the first frames, before they
        // are drawn. GTK lays out again within the same frame.
        if let Some(clock) = self.list.frame_clock() {
            let weak = adjustment.downgrade();
            let frames = Cell::new(0);
            let handler: Rc<RefCell<Option<glib::SignalHandlerId>>> = Rc::default();
            let own = handler.clone();
            let id = clock.connect_layout(move |clock| {
                if let Some(adjustment) = weak.upgrade() {
                    reach(&adjustment);
                }
                frames.set(frames.get() + 1);
                if frames.get() >= LAYOUT_FRAMES {
                    if let Some(id) = own.take() {
                        clock.disconnect(id);
                    }
                }
            });
            handler.replace(Some(id));
        }
        let weak = adjustment.downgrade();
        glib::timeout_add_local_once(std::time::Duration::from_millis(500), move || {
            if let Some(adjustment) = weak.upgrade() {
                adjustment.disconnect(changed);
            }
        });
    }

    /// A folder that was opened shows its folders opened (the model opens
    /// them itself): those that were closed are closed again.
    fn restore_folds(&self, model: &gtk::TreeListModel, position: u32, added: u32) {
        if added == 0 || !self.filter.borrow().trim().is_empty() {
            return;
        }
        let rows: Vec<gtk::TreeListRow> = {
            let collapsed = self.collapsed.borrow();
            // From the end: a folder before the folders in it would hide them.
            (position..position.saturating_add(added))
                .rev()
                .filter_map(|p| model.item(p).and_downcast::<gtk::TreeListRow>())
                .filter(|row| {
                    row.is_expanded()
                        && folder_names(row).is_some_and(|names| collapsed.contains(&names))
                })
                .collect()
        };
        self.restoring.set(true);
        for row in rows {
            row.set_expanded(false);
        }
        self.restoring.set(false);
    }
}

#[cfg(test)]
impl SessionList {
    /// Waits for the tree and activates the row of `alias`, as GTK does on a
    /// double click.
    pub fn activate_host(&self, alias: &str) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let context = glib::MainContext::default();
        loop {
            while context.iteration(false) {}
            let position = self.texts().iter().position(|text| text == alias);
            if let Some(position) = position {
                let position = u32::try_from(position).expect("row number");
                self.0.list.emit_by_name::<()>("activate", &[&position]);
                return;
            }
            assert!(std::time::Instant::now() < end, "host row not found");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Texts of all rows in the model, headings in brackets.
    pub fn texts(&self) -> Vec<String> {
        let Some(model) = self.0.list.model() else {
            return Vec::new();
        };
        (0..model.n_items())
            .filter_map(|i| model.item(i).and_downcast::<gtk::TreeListRow>())
            .filter_map(|row| row_of(&row))
            .map(|row| match row {
                Row::Heading { text, .. } => format!("[{text}]"),
                Row::Node(Node::Folder { name, count, .. }) => format!("{name} {count}"),
                Row::Node(Node::Host(host)) => host.name().to_owned(),
            })
            .collect()
    }

    /// The menu of the row with this text (see `texts`), or of the free area:
    /// its entries, and whether they can be used.
    pub fn menu_of(&self, text: Option<&str>) -> Vec<(String, bool)> {
        let position = text.map(|text| {
            let found = self.texts().iter().position(|row| row == text);
            u32::try_from(found.expect("row")).expect("row number")
        });
        let model = self.0.list.model();
        let row = position.and_then(|p| model.and_then(|m| m.item(p)));
        let row = row.and_downcast::<gtk::TreeListRow>();
        let clicked = row.map_or(Clicked::Nothing, |row| self.0.clicked_for(&row));
        self.0.prepare(clicked);
        let entries = self.0.entries(&self.0.clicked.borrow());
        let enabled = |name: &str| self.0.actions.is_action_enabled(name);
        let shown = |(name, text, _): &(&str, String, bool)| (text.clone(), enabled(name));
        entries.iter().map(shown).collect()
    }

    /// Drags the row `from` onto the row `onto` through their controllers,
    /// as the pointer does: what the target says while it is above it, and
    /// whether the drop was taken.
    pub fn drag_onto(&self, from: &str, onto: &str) -> (gtk::gdk::DragAction, bool) {
        let item = |text: &str| {
            let found = self.texts().iter().position(|row| row == text);
            let position = u32::try_from(found.expect("row")).expect("row number");
            let rows = self.0.rows.borrow();
            let item = rows.iter().filter_map(glib::WeakRef::upgrade);
            let mut item = item.filter(|item| item.position() == position);
            item.next()
                .and_then(|item| item.child())
                .expect("row shown")
        };
        fn controller<T: IsA<gtk::EventController> + IsA<glib::Object>>(widget: &gtk::Widget) -> T {
            let all = widget.observe_controllers();
            (0..all.n_items())
                .find_map(|i| all.item(i).and_downcast::<T>())
                .expect("controller")
        }
        let source = controller::<gtk::DragSource>(&item(from));
        let content = source
            .emit_by_name::<Option<gtk::gdk::ContentProvider>>("prepare", &[&0.0_f64, &0.0_f64]);
        let target = controller::<gtk::DropTarget>(&item(onto));
        let action = target.emit_by_name::<gtk::gdk::DragAction>("motion", &[&0.0_f64, &0.0_f64]);
        let Some(content) = content else {
            return (action, false);
        };
        let value = content
            .value(glib::BoxedAnyObject::static_type())
            .expect("value");
        let boxed = glib::BoxedValue(value);
        let dropped = target.emit_by_name::<bool>("drop", &[&boxed, &0.0_f64, &0.0_f64]);
        (action, dropped)
    }

    /// Opens the menu as the keyboard does, for the selected row. Returns
    /// whether it is shown, and closes it again.
    pub fn menu_by_key(&self, text: &str) -> bool {
        self.select(text);
        self.press_key(gtk::gdk::Key::Menu);
        let shown = self.0.menu.is_visible() && *self.0.clicked.borrow() != Clicked::Nothing;
        self.0.menu.popdown();
        shown
    }

    /// Presses a key in the tree, without modifiers. Returns whether the tree
    /// took it.
    pub fn press_key(&self, key: gtk::gdk::Key) -> bool {
        let keys = self.0.list.observe_controllers();
        let keys = (0..keys.n_items())
            .filter_map(|i| keys.item(i).and_downcast::<gtk::EventControllerKey>())
            .next()
            .expect("controller");
        let none = gtk::gdk::ModifierType::empty();
        keys.emit_by_name::<bool>("key-pressed", &[&key, &0_u32, &none])
    }

    /// The key with Ctrl, as `press_key`.
    pub fn press_ctrl(&self, key: gtk::gdk::Key) -> bool {
        let keys = self.0.list.observe_controllers();
        let keys = (0..keys.n_items())
            .filter_map(|i| keys.item(i).and_downcast::<gtk::EventControllerKey>())
            .next()
            .expect("controller");
        let ctrl = gtk::gdk::ModifierType::CONTROL_MASK;
        keys.emit_by_name::<bool>("key-pressed", &[&key, &0_u32, &ctrl])
    }

    /// Selects the row with this text (see `texts`), and only it.
    pub fn select(&self, text: &str) {
        self.select_row(text, true);
    }

    /// Adds the row with this text to the selection, as Ctrl and a click do.
    pub fn select_also(&self, text: &str) {
        self.select_row(text, false);
    }

    fn select_row(&self, text: &str, only: bool) {
        let found = self.texts().iter().position(|row| row == text);
        let position = u32::try_from(found.expect("row")).expect("row number");
        let model = self.0.list.model().expect("selection");
        assert!(model.select_item(position, only), "{text} not selected");
    }

    /// Activates the row with this text, as a double click or Enter does.
    pub fn activate(&self, text: &str) {
        let found = self.texts().iter().position(|row| row == text);
        let position = u32::try_from(found.expect("row")).expect("row number");
        self.0.list.emit_by_name::<()>("activate", &[&position]);
    }

    /// The symbols of the row with this text (see `texts`): the one in front
    /// (star or folder) and the one of the session or folder, where shown.
    pub fn icons_of(&self, text: &str) -> (Option<String>, Option<String>) {
        for item in self.0.rows.borrow().iter().filter_map(|r| r.upgrade()) {
            let row = item.item().and_downcast::<gtk::TreeListRow>();
            let shown = row.as_ref().and_then(row_of).map(|row| match row {
                Row::Heading { text, .. } => format!("[{text}]"),
                Row::Node(Node::Folder { name, count, .. }) => format!("{name} {count}"),
                Row::Node(Node::Host(host)) => host.name().to_owned(),
            });
            if shown.as_deref() != Some(text) {
                continue;
            }
            let Some(expander) = item.child().and_downcast::<gtk::TreeExpander>() else {
                continue;
            };
            let Some(parts) = parts(&expander) else {
                continue;
            };
            let name = |image: &gtk::Image| {
                image
                    .is_visible()
                    .then(|| {
                        let themed = image.gicon().and_downcast::<gtk::gio::ThemedIcon>();
                        let first = themed.and_then(|t| t.names().first().map(|n| n.to_string()));
                        image.icon_name().map(String::from).or(first)
                    })
                    .flatten()
            };
            return (name(&parts.icon), name(&parts.symbol));
        }
        (None, None)
    }

    /// Picks an entry of the menu that `menu_of` prepared.
    pub fn pick(&self, action: &str) {
        ActionGroupExt::activate_action(&self.0.actions, action, None);
    }

    pub fn running_aliases(&self) -> Vec<String> {
        self.0.running.borrow().iter().cloned().collect()
    }

    pub fn is_empty_state(&self) -> bool {
        self.0.stack.visible_child_name().as_deref() == Some("empty")
    }

    /// Shows an empty tree, as without sessions and folders.
    pub fn show_nothing(&self) {
        self.0.show(Tree::default());
    }

    /// Presses "New session" (0) or the import (1) of the empty tree.
    pub fn press_first_step(&self, index: usize) {
        let mut child = self.0.first_steps.first_child();
        for _ in 0..index {
            child = child.and_then(|c| c.next_sibling());
        }
        child
            .and_downcast::<gtk::Button>()
            .expect("button")
            .emit_clicked();
    }

    pub fn press_empty_button(&self) {
        self.0.empty_button.emit_clicked();
    }

    pub fn set_filter(&self, text: &str) {
        self.0.remember_collapsed();
        *self.0.filter.borrow_mut() = text.to_owned();
        self.0.refresh();
    }
}

fn store(nodes: &[Node]) -> gio::ListStore {
    let store = gio::ListStore::new::<glib::BoxedAnyObject>();
    for node in nodes {
        store.append(&glib::BoxedAnyObject::new(Row::Node(node.clone())));
    }
    store
}

fn row_of(row: &gtk::TreeListRow) -> Option<Row> {
    let item = row.item().and_downcast::<glib::BoxedAnyObject>()?;
    let value = item.borrow::<Row>().clone();
    Some(value)
}

/// The names that lead to a folder, it last; nothing for other rows.
fn folder_names(row: &gtk::TreeListRow) -> Option<Folder> {
    matches!(row_of(row), Some(Row::Node(Node::Folder { .. }))).then(|| names_to(row))
}

/// Every folder of `nodes` and below, by the names that lead to it.
fn folder_paths(nodes: &[Node], names: &mut Vec<String>, out: &mut BTreeSet<Folder>) {
    for node in nodes {
        if let Node::Folder { name, children, .. } = node {
            names.push(name.clone());
            out.insert(names.clone());
            folder_paths(children, names, out);
            names.pop();
        }
    }
}

/// The names of the folders that lead to a row, the outermost first.
fn names_to(row: &gtk::TreeListRow) -> Vec<String> {
    let mut names = row
        .parent()
        .map(|parent| names_to(&parent))
        .unwrap_or_default();
    if let Some(Row::Node(Node::Folder { name, .. })) = row_of(row) {
        names.push(name);
    }
    names
}

/// Whether the row at this position of the list is a heading.
fn is_heading(model: &impl IsA<gio::ListModel>, position: u32) -> bool {
    model
        .item(position)
        .and_downcast::<gtk::TreeListRow>()
        .is_some_and(|row| matches!(row_of(&row), Some(Row::Heading { .. })))
}

fn clicked_of(row: &gtk::TreeListRow) -> Clicked {
    match row_of(row) {
        Some(Row::Node(Node::Host(host))) => Clicked::Host(Box::new(host), names_to(row)),
        Some(Row::Node(Node::Folder { .. })) => Clicked::Folder(names_to(row)),
        _ => Clicked::Nothing,
    }
}

/// The sessions of a drag in the tree, by their keys. Only the tree takes
/// this type: no terminal or file browser accepts it.
struct Dragged(Vec<String>);

/// Lets a row of a session be dragged onto a folder (GitHub issue 51).
fn drag_source(weak: &std::rc::Weak<Inner>, item: &gtk::ListItem) -> gtk::DragSource {
    let drag = gtk::DragSource::builder()
        .actions(gtk::gdk::DragAction::MOVE)
        .build();
    let weak_item = item.downgrade();
    let weak = weak.clone();
    drag.connect_prepare(move |_, _, _| {
        let inner = weak.upgrade()?;
        let row = weak_item
            .upgrade()?
            .item()
            .and_downcast::<gtk::TreeListRow>()?;
        let keys: Vec<String> = inner.dragged(&row).iter().map(Host::key).collect();
        if keys.is_empty() {
            return None;
        }
        let value = glib::BoxedAnyObject::new(Dragged(keys)).to_value();
        Some(gtk::gdk::ContentProvider::for_value(&value))
    });
    // The row itself under the pointer while it is dragged.
    drag.connect_drag_begin(|drag, _| {
        if let Some(widget) = drag.widget() {
            let icon = gtk::WidgetPaintable::new(Some(&widget));
            drag.set_icon(Some(&icon), 0, 0);
        }
    });
    drag
}

/// Takes sessions dragged onto a row: into its folder (GitHub issue 51).
fn drop_target(weak: &std::rc::Weak<Inner>, item: &gtk::ListItem) -> gtk::DropTarget {
    let target = gtk::DropTarget::new(
        glib::BoxedAnyObject::static_type(),
        gtk::gdk::DragAction::MOVE,
    );
    let place = {
        let weak = weak.clone();
        let weak_item = item.downgrade();
        move || -> Option<(Rc<Inner>, Vec<String>)> {
            let inner = weak.upgrade()?;
            let row = weak_item
                .upgrade()?
                .item()
                .and_downcast::<gtk::TreeListRow>()?;
            let folder = inner.drop_folder(&row)?;
            Some((inner, folder))
        }
    };
    let here = place.clone();
    target.connect_motion(move |_, _, _| {
        if here().is_some() {
            gtk::gdk::DragAction::MOVE
        } else {
            gtk::gdk::DragAction::empty()
        }
    });
    target.connect_drop(move |_, value, _, _| {
        let Some((inner, folder)) = place() else {
            return false;
        };
        let Ok(object) = value.get::<glib::BoxedAnyObject>() else {
            return false;
        };
        let Ok(dragged) = object.try_borrow::<Dragged>() else {
            return false;
        };
        inner.drop_hosts(&dragged.0, &folder)
    });
    target
}

/// Lotse's own symbol that a session or folder can have.
pub const fn symbol_icon(icon: Icon) -> &'static str {
    match icon {
        Icon::Linux => "io.github.der_felix.lotse.symbol-linux",
        Icon::Windows => "io.github.der_felix.lotse.symbol-windows",
        Icon::Database => "io.github.der_felix.lotse.symbol-database",
        Icon::Web => "io.github.der_felix.lotse.symbol-web",
        Icon::Network => "io.github.der_felix.lotse.symbol-network",
        Icon::Container => "io.github.der_felix.lotse.symbol-container",
        Icon::Star => "io.github.der_felix.lotse.symbol-star",
    }
}

/// Symbols of a choice of a symbol: none, then those of `Icon::ALL`.
pub const SYMBOL_ICONS: [&str; 8] = [
    "",
    symbol_icon(Icon::ALL[0]),
    symbol_icon(Icon::ALL[1]),
    symbol_icon(Icon::ALL[2]),
    symbol_icon(Icon::ALL[3]),
    symbol_icon(Icon::ALL[4]),
    symbol_icon(Icon::ALL[5]),
    symbol_icon(Icon::ALL[6]),
];

/// A drop-down of the symbols, with "No symbol" first, showing `current`.
pub fn symbol_choice(current: Option<Icon>) -> gtk::DropDown {
    let mut names = vec![gettext("No symbol")];
    names.extend(Icon::ALL.iter().map(|icon| symbol_label(*icon)));
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let choice = gtk::DropDown::from_strings(&names);
    choice.set_factory(Some(&crate::widgets::with_icons(&SYMBOL_ICONS)));
    let index = current.and_then(|c| Icon::ALL.iter().position(|i| *i == c));
    let index = index.map_or(0, |i| i + 1);
    choice.set_selected(u32::try_from(index).unwrap_or(0));
    choice
}

/// The symbol chosen in `symbol_choice`.
pub fn chosen_symbol(choice: &gtk::DropDown) -> Option<Icon> {
    let index = (choice.selected() as usize).checked_sub(1)?;
    Icon::ALL.get(index).copied()
}

/// The name of a symbol as it is shown.
pub fn symbol_label(icon: Icon) -> String {
    match icon {
        Icon::Linux => gettext("Linux"),
        Icon::Windows => gettext("Windows"),
        Icon::Database => gettext("Database"),
        Icon::Web => gettext("Web"),
        Icon::Network => gettext("Network"),
        Icon::Container => gettext("Container"),
        Icon::Star => gettext("Star"),
    }
}

/// Children of a row, in order: star/folder icon, symbol, label, count, dot.
fn setup_row(item: &gtk::ListItem) {
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    content.append(&gtk::Image::builder().pixel_size(16).build());
    content.append(
        &gtk::Image::builder()
            .pixel_size(16)
            .css_classes(["kind-icon"])
            .build(),
    );
    content.append(
        &gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build(),
    );
    // The number of a folder, or the further names of an SSH host.
    content.append(
        &gtk::Label::builder()
            .css_classes(["count"])
            .max_width_chars(16)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build(),
    );
    content.append(
        &gtk::Label::builder()
            .label("●")
            .tooltip_text(gettext("Running"))
            .css_classes(["dot"])
            .build(),
    );
    let expander = gtk::TreeExpander::new();
    expander.set_child(Some(&content));
    item.set_child(Some(&expander));
}

struct Parts {
    icon: gtk::Image,
    symbol: gtk::Image,
    label: gtk::Label,
    count: gtk::Label,
    dot: gtk::Label,
}

fn parts(expander: &gtk::TreeExpander) -> Option<Parts> {
    let icon = expander.child()?.first_child()?;
    let symbol = icon.next_sibling()?;
    let label = symbol.next_sibling()?;
    let count = label.next_sibling()?;
    let dot = count.next_sibling()?;
    Some(Parts {
        icon: icon.downcast().ok()?,
        symbol: symbol.downcast().ok()?,
        label: label.downcast().ok()?,
        count: count.downcast().ok()?,
        dot: dot.downcast().ok()?,
    })
}

fn bind_row(item: &gtk::ListItem, running: &HashSet<String>, tree: &Tree) {
    let (Some(row), Some(expander)) = (
        item.item().and_downcast::<gtk::TreeListRow>(),
        item.child().and_downcast::<gtk::TreeExpander>(),
    ) else {
        return;
    };
    let (Some(value), Some(parts)) = (row_of(&row), parts(&expander)) else {
        return;
    };
    expander.set_list_row(Some(&row));
    let heading = matches!(value, Row::Heading { .. });
    item.set_selectable(!heading);
    item.set_activatable(!heading);
    expander.set_hide_expander(heading);
    expander.set_indent_for_icon(!heading);
    expander.remove_css_class("tree-root");
    if heading {
        expander.add_css_class("heading");
    } else {
        expander.remove_css_class("heading");
    }
    parts.symbol.set_visible(false);
    parts.symbol.set_tooltip_text(None);
    parts.count.set_visible(false);
    parts.dot.set_visible(false);
    parts.icon.set_visible(true);
    expander.set_tooltip_text(None);
    match value {
        Row::Heading { text, icon, node } => {
            if node {
                expander.add_css_class("tree-root");
                parts.label.set_label(&text);
            } else {
                // Written as the other headings: not in capitals.
                parts.label.set_label(&text);
            }
            parts.icon.set_icon_name(icon);
            parts.icon.set_visible(icon.is_some());
        }
        Row::Node(Node::Folder { name, count, .. }) => {
            parts.label.set_label(&name);
            parts.icon.set_from_gicon(&crate::icons::folder());
            // Its own symbol, behind the folder.
            if let Some(icon) = tree.folder_icons.get(&names_to(&row)) {
                parts.symbol.set_icon_name(Some(symbol_icon(*icon)));
                parts.symbol.set_visible(true);
            }
            parts.count.set_label(&count.to_string());
            parts.count.set_visible(true);
        }
        Row::Node(Node::Host(host)) => {
            parts.icon.set_visible(false);
            let kind = host_kind(&host);
            let icon = host_icon(&host, tree);
            parts.symbol.set_icon_name(Some(icon));
            parts.symbol.set_tooltip_text(Some(&kind_name(kind)));
            parts.symbol.set_visible(true);
            parts.label.set_label(host.name());
            parts.dot.set_visible(running.contains(&host.key()));
            // Configured values only: ssh may override them, e.g. by Match.
            let mut tip = gettext("Configured: {target}").replace("{target}", &host.describe());
            // The word by which ssh knows it.
            if let Host::Ssh(ssh) = &host {
                if !ssh.title.is_empty() {
                    let known = gettext("Its name for ssh: {alias}").replace("{alias}", &ssh.alias);
                    tip = format!("{tip}\n{known}");
                }
            }
            // The further names of its Host line, dim behind the first.
            if let Some(names) = also_named(&host) {
                parts.count.set_label(&names);
                parts.count.set_visible(true);
                let also = gettext("Also named: {names}").replace("{names}", &names);
                tip = format!("{tip}\n{also}");
            }
            // The comment of the user, below.
            if let Some(extras) = tree.extras.get(&host.key()) {
                if !extras.comment.is_empty() {
                    tip = format!("{tip}\n{}", extras.comment);
                }
            }
            expander.set_tooltip_text(Some(&tip));
        }
    }
}

/// The further names of an SSH session's Host line, for its row.
fn also_named(host: &Host) -> Option<String> {
    match host {
        Host::Ssh(ssh) if !ssh.also.is_empty() => Some(ssh.also.join(", ")),
        _ => None,
    }
}

/// The kind of tab that a session opens.
pub fn host_kind(host: &Host) -> TabKind {
    match host {
        Host::Ssh(_) => TabKind::Ssh,
        Host::Rdp(_) => TabKind::Rdp,
        Host::Plain(session) => tab_kind(session),
    }
}

/// What stands for a session: its own symbol, else that of its kind. The
/// kind is said in the tooltip, and its tabs show it.
pub fn host_icon(host: &Host, tree: &Tree) -> &'static str {
    let own = tree.extras.get(&host.key()).and_then(|e: &Extras| e.icon);
    own.map_or_else(|| kind_icon(host_kind(host)), symbol_icon)
}

/// The kind of tab that a telnet, serial or SFTP session opens.
pub fn tab_kind(session: &Plain) -> TabKind {
    match session.link {
        Link::Telnet { .. } => TabKind::Telnet,
        Link::Serial(_) => TabKind::Serial,
        Link::Sftp(_) => TabKind::Sftp,
        Link::Ftp(ref ftp) if ftp.secure => TabKind::Ftps,
        Link::Ftp(_) => TabKind::Ftp,
        Link::Vnc { .. } => TabKind::Vnc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Every symbol that is named is drawn, in both sizes where there is a
    /// small one, and in the bundle that build.rs compiles.
    #[test]
    fn every_symbol_is_drawn_and_bundled() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/icons/lotse");
        let bundle = std::fs::read_to_string(root.join("lotse.gresource.xml")).expect("xml");
        let kinds = [
            TabKind::Ssh,
            TabKind::Rdp,
            TabKind::Telnet,
            TabKind::Serial,
            TabKind::Sftp,
            TabKind::Ftp,
            TabKind::Ftps,
            TabKind::Vnc,
        ];
        let names = kinds
            .into_iter()
            .map(kind_icon)
            .chain(Icon::ALL.into_iter().map(symbol_icon));
        for name in names {
            let file = format!("scalable/apps/{name}.svg");
            assert!(root.join(&file).is_file(), "{file}");
            assert!(bundle.contains(&format!("<file>{file}</file>")), "{file}");
            let small = format!("16x16/apps/{name}.svg");
            assert_eq!(
                root.join(&small).is_file(),
                bundle.contains(&format!("<file>{small}</file>")),
                "{small}"
            );
            let text = std::fs::read_to_string(root.join(&file)).expect("svg");
            assert!(text.contains("GPL-3.0-or-later"), "{file}");
        }
    }

    /// Run with: scripts/ui-test.sh. The keyboard passes over the headings
    /// (GitHub issue 21): the focus that comes into the list and the arrows.
    #[test]
    #[ignore = "needs a display"]
    fn the_keyboard_passes_over_the_headings() {
        gtk::init().expect("display");
        let list = SessionList::new(|_| (), || ());
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/basic");
        list.0.show(sessions::load(&home, &home.join(".config")));
        let entry = gtk::Entry::new();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&entry);
        content.append(list.widget());
        let window = gtk::Window::builder()
            .child(&content)
            .default_width(300)
            .default_height(600)
            .build();
        window.present();
        let settle = || {
            let end = std::time::Instant::now() + std::time::Duration::from_millis(300);
            while std::time::Instant::now() < end {
                while glib::MainContext::default().iteration(false) {}
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        let focused = || {
            let texts = list.texts();
            let row = list.0.focused_row().expect("a row has the focus");
            texts[usize::try_from(row.position()).expect("position")].clone()
        };
        settle();
        entry.grab_focus();
        settle();
        // Down into the filter of the tree, and on into the list, as the
        // arrow goes, onto its first row, the heading "Favorites": the focus
        // goes on to the session.
        assert!(window.child_focus(gtk::DirectionType::Down));
        settle();
        assert!(window.child_focus(gtk::DirectionType::Down));
        settle();
        assert_eq!(focused(), "web1");
        // Selected with it, at the first press (GitHub issue 34).
        let selected = || match list.selected() {
            Selected::Host(host) => host.name().to_owned(),
            Selected::Folder(path) => path.join("/"),
            Selected::Nothing => String::new(),
        };
        assert_eq!(selected(), "web1");
        // Up: only a heading above, the focus stays.
        assert!(list.press_key(gtk::gdk::Key::Up));
        settle();
        assert_eq!(focused(), "web1");
        // Down from the last favorite: over "User sessions" to the folder.
        list.0.list.scroll_to(3, gtk::ListScrollFlags::FOCUS, None);
        settle();
        assert_eq!(focused(), "Desk PC");
        assert!(list.press_key(gtk::gdk::Key::Down));
        settle();
        assert_eq!(focused(), "Databases 1");
        assert_eq!(selected(), "Databases");
        // And back up over it.
        assert!(list.press_key(gtk::gdk::Key::Up));
        settle();
        assert_eq!(focused(), "Desk PC");
        // Between two sessions the list moves the focus itself.
        list.0.list.scroll_to(1, gtk::ListScrollFlags::FOCUS, None);
        settle();
        assert!(!list.press_key(gtk::gdk::Key::Down));

        // A click in the list brings the keyboard from the field (GitHub
        // issue 28): on a heading to the session after it, for the menu of a
        // row to that row, below the rows to the last one.
        let stack: gtk::Widget = list.0.stack.clone().upcast();
        let click = |button: u32, x: f64, y: f64| {
            let controllers = stack.observe_controllers();
            let click = (0..controllers.n_items())
                .filter_map(|i| controllers.item(i).and_downcast::<gtk::GestureClick>())
                .find(|c| c.name().as_deref() == Some(KEYBOARD_TO_TREE) && c.button() == button)
                .expect("gesture");
            click.emit_by_name::<()>("pressed", &[&1i32, &x, &y]);
            settle();
        };
        let row_at = |text: &str| -> (f64, f64) {
            let texts = list.texts();
            let index = texts.iter().position(|t| t == text).expect("row");
            let position = u32::try_from(index).expect("position");
            let row = std::iter::successors(list.0.list.first_child(), |w| w.next_sibling())
                .filter(gtk::Widget::is_mapped)
                .find(|row| {
                    let expander = row.first_child().and_downcast::<gtk::TreeExpander>();
                    expander
                        .and_then(|e| e.list_row())
                        .is_some_and(|r| r.position() == position)
                })
                .expect("row widget");
            let point = row
                .compute_point(&stack, &gtk::graphene::Point::new(4.0, 4.0))
                .expect("point");
            (f64::from(point.x()), f64::from(point.y()))
        };
        let from_field = || {
            entry.grab_focus();
            settle();
            assert!(list.0.focused_row().is_none());
        };
        from_field();
        list.0.list.model().expect("selection").unselect_all();
        let (x, y) = row_at("[Favorites]");
        click(gtk::gdk::BUTTON_PRIMARY, x, y);
        assert_eq!(focused(), "web1");
        // The click on the heading selects nothing.
        assert_eq!(selected(), "");
        from_field();
        let (x, y) = row_at("Desk PC");
        click(gtk::gdk::BUTTON_SECONDARY, x, y);
        assert_eq!(focused(), "Desk PC");
        from_field();
        let below = f64::from(stack.height() - 4);
        click(gtk::gdk::BUTTON_PRIMARY, 20.0, below);
        let last = list.texts().last().cloned().expect("rows");
        assert_eq!(focused(), last);
        // Where the list has the keyboard, a click leaves it to the row.
        list.0.list.scroll_to(1, gtk::ListScrollFlags::FOCUS, None);
        settle();
        let (x, y) = row_at("[Favorites]");
        click(gtk::gdk::BUTTON_PRIMARY, x, y);
        assert_eq!(focused(), "web1");

        // Shown again, as after saving a session, the list stays where it
        // was scrolled to (GitHub issue 31); a new filter starts at the top.
        window.set_default_size(300, 160);
        settle();
        let adjustment = list.0.list.vadjustment().expect("adjustment");
        assert!(adjustment.upper() > adjustment.page_size() + 40.0);
        let end = adjustment.upper() - adjustment.page_size();
        adjustment.set_value(end);
        settle();
        // Not one frame elsewhere on the way (GitHub issue 31): GTK lays a
        // new model out from the top.
        let painted = Rc::new(RefCell::new(Vec::new()));
        let clock = list.0.list.frame_clock().expect("clock");
        let id = clock.connect_after_paint(glib::clone!(
            #[strong]
            painted,
            #[strong]
            adjustment,
            move |_| painted.borrow_mut().push(adjustment.value())
        ));
        list.0.show(sessions::load(&home, &home.join(".config")));
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_millis(600) {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        clock.disconnect(id);
        let painted = painted.take();
        assert!(!painted.is_empty());
        assert!(
            painted.iter().all(|value| (value - end).abs() < 1.0),
            "{painted:?} of {end}"
        );
        settle();
        assert!(
            (adjustment.value() - end).abs() < 1.0,
            "{} of {end}",
            adjustment.value()
        );
        list.0.filter.replace("d".to_owned());
        list.0.refresh();
        settle();
        assert!(adjustment.value() < 1.0);
        window.close();
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn tree_shows_sections_and_opens_hosts() {
        gtk::init().expect("display");
        let opened = Rc::new(RefCell::new(Vec::new()));
        let sink = opened.clone();
        let asked = Rc::new(Cell::new(false));
        let list = SessionList::new(
            move |host| sink.borrow_mut().push(host.key()),
            glib::clone!(
                #[strong]
                asked,
                move || asked.set(true)
            ),
        );

        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/basic");
        list.0.show(sessions::load(&home, &home.join(".config")));
        assert!(!list.is_empty_state());
        assert_eq!(
            list.texts(),
            [
                "[Favorites]",
                "web1",
                "rds1",
                "Desk PC",
                "[User sessions]",
                // db1 and db2 are one Host line: one session (GitHub issue 4).
                "Databases 1",
                "db1",
                "Office 1",
                "Floor 1 1",
                "Desk PC",
                "loose"
            ]
        );
        let tree = sessions::load(&home, &home.join(".config"));
        let beside = |name: &str| tree.host_named(name).and_then(|h| also_named(&h));
        assert_eq!(beside("db1").as_deref(), Some("db2"));
        assert_eq!(beside("web1"), None);

        // Folders open and close; headings and folders never open a session.
        for expected in [10, 11] {
            list.0.list.emit_by_name::<()>("activate", &[&5u32]);
            assert_eq!(list.texts().len(), expected);
        }
        list.0.list.emit_by_name::<()>("activate", &[&0u32]);
        assert!(opened.borrow().is_empty());
        list.0.list.emit_by_name::<()>("activate", &[&6u32]);
        list.0.list.emit_by_name::<()>("activate", &[&9u32]);
        assert_eq!(*opened.borrow(), ["db1", "rdp:desk"]);

        // Several sessions at once (GitHub issue 7): the menu of a row among
        // them acts on all.
        list.select("db1");
        list.select_also("loose");
        let menu = list.menu_of(Some("loose"));
        let labels: Vec<&str> = menu.iter().map(|e| e.0.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Open 2 Sessions",
                "Move to Folder\u{2026}",
                "Delete\u{2026}",
                "Change Jump Hosts\u{2026}"
            ]
        );
        // db1 is a host of ~/.ssh/config: not deleted together with others.
        let enabled: Vec<bool> = menu.iter().map(|e| e.1).collect();
        assert_eq!(enabled, [true, true, false, true]);
        // Its jump hosts are not changed with the others, but named.
        let requests: Rc<RefCell<Vec<Request>>> = Rc::default();
        let seen = requests.clone();
        list.connect_request(move |request| seen.borrow_mut().push(request));
        list.pick("change-ways");
        match requests.borrow().as_slice() {
            [Request::ChangeWays { hosts, others }] => {
                let names: Vec<&str> = hosts.iter().map(Host::name).collect();
                assert_eq!(
                    (names, others.as_slice()),
                    (vec!["loose"], &["db1".to_owned()][..])
                );
            }
            other => panic!("{other:?}"),
        }
        // Letters typed in the tree go into its filter (GitHub issue 16).
        let capture = list.0.filter_entry.key_capture_widget();
        assert!(capture.as_ref() == Some(list.0.list.upcast_ref()));
        // Ctrl+A and a range with Shift leave the headings out (GitHub
        // issue 22); they never count.
        let model = list.0.list.model().expect("selection");
        model.select_all();
        let texts = list.texts();
        let selected: Vec<&str> = (0..texts.len())
            .filter(|p| model.is_selected(u32::try_from(*p).expect("position")))
            .map(|p| texts[p].as_str())
            .collect();
        assert!(selected.contains(&"db1"), "{selected:?}");
        assert!(!selected.iter().any(|t| t.starts_with('[')), "{selected:?}");
        list.select("[User sessions]");
        list.select_also("Office 1");
        assert_eq!(list.selected(), Selected::Folder(vec!["Office".to_owned()]));
        list.select("db1");
        list.select_also("loose");
        // A row that is not selected has its own menu.
        assert_eq!(list.menu_of(Some("web1")).len(), 7);
        // Enter opens each, as the menu does: the window asks first where
        // they are many (Ctrl+A).
        opened.borrow_mut().clear();
        requests.borrow_mut().clear();
        list.activate("loose");
        assert!(opened.borrow().is_empty());
        match requests.borrow().as_slice() {
            [Request::OpenHosts(hosts)] => {
                let keys: Vec<String> = hosts.iter().map(Host::key).collect();
                assert_eq!(keys, ["db1", "rdp:loose"]);
            }
            other => panic!("{other:?}"),
        }
        // The key Delete asks for what the menu would.
        let requests = Rc::new(RefCell::new(Vec::new()));
        let sink = requests.clone();
        list.connect_request(move |request| sink.borrow_mut().push(request));
        assert!(!list.press_key(gtk::gdk::Key::Delete));
        list.select("loose");
        list.select_also("Desk PC");
        assert!(list.press_key(gtk::gdk::Key::Delete));
        list.select("loose");
        assert!(list.press_key(gtk::gdk::Key::Delete));
        list.select("Office 1");
        assert!(list.press_key(gtk::gdk::Key::Delete));
        let keys = |hosts: &[Host]| -> Vec<String> { hosts.iter().map(Host::key).collect() };
        match &requests.borrow()[..] {
            [
                Request::DeleteHosts(two),
                Request::Delete(one),
                Request::DeleteFolder { path, inside },
            ] => {
                assert_eq!(keys(two), ["rdp:desk", "rdp:loose"]);
                assert_eq!(one.key(), "rdp:loose");
                assert_eq!(path, &["Office".to_owned()]);
                // What the question offers to delete with it (issue 17).
                assert_eq!(keys(&inside.own), ["rdp:desk"]);
                assert_eq!(inside.others, 0);
            }
            other => panic!("{other:?}"),
        }
        // The menu on one of several folders acts on all of them (GitHub
        // issue 62), on a folder that is not selected only on that one.
        requests.borrow_mut().clear();
        list.select("Databases 1");
        list.select_also("Office 1");
        let menu = list.menu_of(Some("Databases 1"));
        let texts: Vec<&str> = menu.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(texts, ["Open 2 Sessions", "Delete…", "Change Jump Hosts…"]);
        assert!(menu.iter().all(|(_, on)| *on));
        list.pick("delete-selected");
        list.pick("open-selected");
        list.select_also("loose");
        // With a session among them, that one can be moved.
        let texts: Vec<String> = list
            .menu_of(Some("loose"))
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        assert_eq!(texts[..2], ["Open 3 Sessions", "Move to Folder\u{2026}"]);
        list.pick("delete-selected");
        list.select("Databases 1");
        list.menu_of(Some("Office 1"));
        list.pick("delete-folder");
        // On a folder inside another selected one: as the key, the outer.
        list.select("Office 1");
        list.select_also("Floor 1 1");
        list.menu_of(Some("Floor 1 1"));
        list.pick("delete-folder");
        match &requests.borrow()[..] {
            [
                Request::DeleteFolders { folders, hosts, .. },
                Request::OpenHosts(open),
                Request::DeleteFolders {
                    folders: both,
                    hosts: too,
                    ..
                },
                Request::DeleteFolder { path, .. },
                Request::DeleteFolder { path: outer, .. },
            ] => {
                assert_eq!(outer, path);
                let two = [vec!["Databases".to_owned()], vec!["Office".to_owned()]];
                assert_eq!((folders, both), (&two.to_vec(), &two.to_vec()));
                assert!(hosts.is_empty());
                assert_eq!(keys(open), ["db1", "rdp:desk"]);
                assert_eq!(keys(too), ["rdp:loose"]);
                assert_eq!(path, &["Office".to_owned()]);
            }
            other => panic!("{other:?}"),
        }
        // Several folders, also with sessions: one question for all, without
        // a folder inside another selected one (GitHub issue 18).
        requests.borrow_mut().clear();
        list.select("Databases 1");
        list.select_also("Office 1");
        list.select_also("Floor 1 1");
        assert!(list.press_key(gtk::gdk::Key::Delete));
        list.select("Office 1");
        list.select_also("loose");
        assert!(list.press_key(gtk::gdk::Key::Delete));
        // db1 is a host of ~/.ssh/config, deleted only on its own.
        list.select("Databases 1");
        list.select_also("db1");
        assert!(!list.press_key(gtk::gdk::Key::Delete));
        let path = |name: &str| vec![name.to_owned()];
        match &requests.borrow()[..] {
            [
                Request::DeleteFolders {
                    folders: first,
                    hosts: none,
                    inside: in_first,
                },
                Request::DeleteFolders {
                    folders: second,
                    hosts: some,
                    inside: in_second,
                },
            ] => {
                assert_eq!(first, &[path("Databases"), path("Office")]);
                assert!(none.is_empty());
                // db1 is a host of ~/.ssh/config: it only moves up.
                assert_eq!(keys(&in_first.own), ["rdp:desk"]);
                assert_eq!(in_first.others, 1);
                assert_eq!(second, &[path("Office")]);
                assert_eq!(keys(some), ["rdp:loose"]);
                assert_eq!(keys(&in_second.own), ["rdp:desk"]);
            }
            other => panic!("{other:?}"),
        }
        // F2: one folder is renamed, one session edited; not several
        // (GitHub issue 36). db1 is a host of ~/.ssh/config: its own dialog.
        requests.borrow_mut().clear();
        list.select("Office 1");
        assert!(list.press_key(gtk::gdk::Key::F2));
        list.select("loose");
        assert!(list.press_key(gtk::gdk::Key::F2));
        list.select("db1");
        assert!(list.press_key(gtk::gdk::Key::F2));
        list.select_also("loose");
        assert!(!list.press_key(gtk::gdk::Key::F2));
        match &requests.borrow()[..] {
            [
                Request::RenameFolder(folder),
                Request::Rename(one),
                Request::EditConfig(alias),
            ] => {
                assert_eq!(folder, &path("Office"));
                assert_eq!(one.key(), "rdp:loose");
                assert_eq!(alias, "db1");
            }
            other => panic!("{other:?}"),
        }
        // Ctrl+C and Ctrl+V: a copy of each of Lotse's own sessions, as
        // "Duplicate" makes it (GitHub issue 44); not of a folder or of a
        // host of ~/.ssh/config.
        requests.borrow_mut().clear();
        list.select("Office 1");
        assert!(!list.press_ctrl(gtk::gdk::Key::c));
        list.select("db1");
        assert!(!list.press_ctrl(gtk::gdk::Key::c));
        assert!(!list.press_ctrl(gtk::gdk::Key::v));
        list.select("loose");
        list.select_also("Desk PC");
        list.select_also("db1");
        assert!(list.press_ctrl(gtk::gdk::Key::c));
        list.select("Office 1");
        assert!(list.press_ctrl(gtk::gdk::Key::V));
        match &requests.borrow()[..] {
            [Request::Duplicate(one), Request::Duplicate(two)] => {
                let mut keys = [one.key(), two.key()];
                keys.sort();
                assert_eq!(keys, ["rdp:desk", "rdp:loose"]);
            }
            other => panic!("{other:?}"),
        }
        list.0.list.model().expect("selection").unselect_all();

        // Found by each of its names.
        for name in ["db1", "db2"] {
            list.set_filter(name);
            assert_eq!(list.texts(), ["[User sessions]", "Databases 1", "db1"]);
        }
        list.set_filter("zzz");
        assert!(list.is_empty_state());
        assert!(!list.0.first_steps.get_visible());
        list.set_filter("");

        // A collapsed folder stays collapsed across a reload and a filter.
        list.0.list.emit_by_name::<()>("activate", &[&5u32]);
        assert_eq!(list.texts().len(), 10);
        list.set_filter("db1");
        list.set_filter("");
        list.0.show(sessions::load(&home, &home.join(".config")));
        assert_eq!(list.texts().len(), 10);
        list.0.list.emit_by_name::<()>("activate", &[&5u32]);

        // All folders close at once, at every depth (GitHub issue 11).
        list.0.collapse_all.emit_clicked();
        let top = ["[Favorites]", "web1", "rds1", "Desk PC", "[User sessions]"];
        assert_eq!(list.texts()[..5], top);
        assert_eq!(list.texts()[5..], ["Databases 1", "Office 1", "loose"]);
        // A folder that is opened shows its folders as they were: closed.
        list.0.list.emit_by_name::<()>("activate", &[&6u32]);
        assert_eq!(
            list.texts()[5..],
            ["Databases 1", "Office 1", "Floor 1 1", "loose"]
        );
        // Kept in the state folder, and read at the next start.
        let state = paths().state().join("lotse");
        let names = |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).into()).collect() };
        let closed: BTreeSet<Folder> =
            [names(&["Databases"]), names(&["Office", "Floor 1"])].into();
        let wait = |what: &str, done: &dyn Fn() -> bool| {
            let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
            let context = glib::MainContext::default();
            while !done() {
                assert!(std::time::Instant::now() < end, "{what}");
                while context.iteration(false) {}
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        };
        wait("folds written", &|| folds::read(&state) == closed);
        let again = SessionList::new(|_| {}, || {});
        again.reload();
        wait("tree read again", &|| !again.texts().is_empty());
        assert_eq!(
            again.texts()[5..],
            ["Databases 1", "Office 1", "Floor 1 1", "loose"]
        );
        // And all open at once.
        list.0.expand_all.emit_clicked();
        assert_eq!(list.texts().len(), 11);
        wait("folds cleared", &|| folds::read(&state).is_empty());

        // Without db1, which is in a folder (GitHub issue 14).
        list.set_show_ssh_hosts(true);
        assert_eq!(
            list.texts()[11..],
            ["[SSH configuration]", "web1", "quoted", "eq"]
        );

        // Enter in the filter opens the one session found, also where it is
        // shown twice; with several or none nothing (GitHub issue 41).
        let filter = list.0.filter_entry.clone();
        for (text, expected) in [
            ("desk pc", vec!["rdp:desk"]),
            ("db", vec!["db1"]),
            ("1", vec![]),
            ("nothing like it", vec![]),
            ("", vec![]),
        ] {
            opened.borrow_mut().clear();
            filter.set_text(text);
            filter.emit_by_name::<()>("activate", &[]);
            assert_eq!(*opened.borrow(), expected, "{text}");
        }

        // Empty state, with its button only while the switch is off; the
        // first steps always.
        list.0.show(Tree::default());
        assert!(list.is_empty_state());
        assert!(list.0.first_steps.get_visible());
        assert!(!list.0.empty_button.get_visible());
        list.set_show_ssh_hosts(false);
        assert!(list.0.empty_button.get_visible());
        list.press_empty_button();
        assert!(asked.get());
    }
}

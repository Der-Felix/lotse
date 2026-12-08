// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog behind "Tunneling": all saved tunnels with their state, to
//! start, stop, edit and delete, and the way to a new one. The same list,
//! for one session, is in the tab "Network" of the session dialog.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;
use lotse_core::tunnels::Saved;

use crate::forwards::{self, Run};
use crate::i18n::gettext;
use crate::ssh_config::printable;
use crate::tunnel_editor::TunnelEditor;

thread_local! {
    /// Tunnels that were changed while they ran and wait for the old one to
    /// end before they start as they are now, numbered in the order of the
    /// changes.
    static RESTARTING: RefCell<Vec<(u64, Saved)>> = const { RefCell::new(Vec::new()) };
    static CHANGES: Cell<u64> = const { Cell::new(0) };
}

/// A tunnel in the list.
#[derive(Clone)]
#[cfg_attr(not(test), expect(dead_code, reason = "asked by tests"))]
struct Row {
    saved: Saved,
    row: adw::ActionRow,
    dot: gtk::Label,
    state: gtk::Label,
    toggle: gtk::Button,
    delete: gtk::Button,
    start_with: gtk::CheckButton,
}

/// The list of saved tunnels, of all sessions or of one.
pub struct TunnelList {
    root: gtk::Box,
    list: gtk::ListBox,
    rows: RefCell<Vec<Row>>,
    /// Shown while there are none.
    empty: gtk::Box,
    message: gtk::Label,
    add: gtk::Button,
    /// The SSH sessions that a new tunnel may use.
    sessions: RefCell<Vec<String>>,
    /// Only the tunnels of this session; its check is "with every
    /// connection" instead of "with Lotse".
    only: Option<String>,
    /// The state of `forwards` that is shown.
    seen: Cell<u64>,
}

impl TunnelList {
    pub fn new(sessions: Vec<String>, only: Option<&str>) -> Rc<Self> {
        forwards::forget_jumps();
        let add = crate::widgets::button(crate::icons::ADD, &gettext("New Tunnel…"));
        add.set_halign(gtk::Align::Start);
        let text = match only {
            Some(_) => gettext(
                "No tunnels for this session yet. A tunnel leads a port through the session to a host behind it, or the other way. Create one with “New Tunnel…”.",
            ),
            None => gettext(
                "No tunnels yet. A tunnel leads a port of this computer through an SSH session to a host behind it, or the other way. Create one with “New Tunnel…”.",
            ),
        };
        let empty = crate::widgets::empty_state(crate::icons::TRANSMIT_RECEIVE, &text);
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        let message = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .css_classes(["error"])
            .visible(false)
            .build();
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        // Rows change what they do at once, and come as tunnels run.
        root.add_css_class(crate::widgets::SAVED_AT_ONCE);
        root.append(&add);
        root.append(&empty);
        root.append(&list);
        root.append(&message);
        let this = Rc::new(Self {
            root,
            list,
            rows: RefCell::default(),
            empty,
            message,
            add,
            sessions: RefCell::new(sessions),
            only: only.map(str::to_owned),
            seen: Cell::new(u64::MAX),
        });
        let weak = Rc::downgrade(&this);
        this.add.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.edit(None);
            }
        });
        // What runs changes by itself: shown as it changes.
        let weak = Rc::downgrade(&this);
        glib::timeout_add_local(Duration::from_millis(250), move || {
            let Some(this) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            if this.seen.get() != forwards::version() {
                this.refresh();
            }
            glib::ControlFlow::Continue
        });
        this.refresh();
        let weak = Rc::downgrade(&this);
        glib::spawn_future_local(async move {
            forwards::load(false).await;
            if let Some(this) = weak.upgrade() {
                this.refresh();
                // What the file holds and Lotse does not use is said once,
                // with the line, so that it can be put right there.
                if let Some(note) = forwards::notes().first() {
                    let text = gettext("Not used: {problem}");
                    this.show_message(Some(&text.replace("{problem}", &printable(note))));
                }
            }
        });
        this
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// No new tunnels: the session has no name yet.
    pub fn set_addable(&self, addable: bool) {
        self.add.set_sensitive(addable);
    }

    pub fn can_add(&self) -> bool {
        self.add.is_sensitive()
    }

    fn show_message(&self, text: Option<&str>) {
        self.message.set_label(text.unwrap_or_default());
        self.message.set_visible(text.is_some());
    }

    fn shown(&self) -> Vec<Saved> {
        let all = forwards::all_saved();
        match &self.only {
            Some(session) => all.into_iter().filter(|s| s.session == *session).collect(),
            None => all,
        }
    }

    fn refresh(self: &Rc<Self>) {
        self.seen.set(forwards::version());
        for row in self.rows.take() {
            self.list.remove(&row.row);
        }
        let shown = self.shown();
        self.empty.set_visible(shown.is_empty());
        self.list.set_visible(!shown.is_empty());
        for saved in shown {
            if forwards::jumps(&saved.session).is_none() {
                let session = saved.session.clone();
                glib::spawn_future_local(async move {
                    forwards::learn_jumps(&session).await;
                });
            }
            let row = self.row(saved);
            self.list.append(&row.row);
            self.rows.borrow_mut().push(row);
        }
    }

    fn row(self: &Rc<Self>, saved: Saved) -> Row {
        let run = forwards::run(&saved.session, &saved.tunnel);
        let jumps = forwards::jumps(&saved.session).unwrap_or_default();
        let way = saved.tunnel.way(&saved.session, &jumps);
        let mut subtitle = format!("{} \u{b7} {way}", saved.tunnel.kind.label());
        if let Run::Failed(reason) = &run {
            subtitle = format!("{subtitle}\n{}", printable(reason));
        }
        let row = adw::ActionRow::builder()
            .title(forwards::title(&saved))
            .subtitle(subtitle)
            .subtitle_lines(4)
            .use_markup(false)
            .build();
        let (state, class) = match &run {
            Run::Running => (gettext("Running"), "tunnel-running"),
            Run::Starting => (gettext("Starting…"), "tunnel-starting"),
            Run::Stopped => (gettext("Stopped"), "tunnel-stopped"),
            Run::Failed(_) => (gettext("Failed"), "tunnel-failed"),
        };
        let dot = gtk::Label::builder()
            .label("\u{25cf}")
            .css_classes(["tunnel-dot", class])
            .tooltip_text(&state)
            .build();
        dot.update_property(&[gtk::accessible::Property::Label(&state)]);
        row.add_prefix(&dot);
        let state_label = gtk::Label::builder()
            .label(&state)
            .css_classes(["dim-label"])
            .build();
        row.add_suffix(&state_label);
        let start_with = match &self.only {
            Some(_) => gtk::CheckButton::builder()
                .label(gettext("Start when connecting"))
                .active(saved.auto)
                .build(),
            None => gtk::CheckButton::builder()
                .label(gettext("Start with Lotse"))
                .active(saved.on_start)
                .build(),
        };
        start_with.set_valign(gtk::Align::Center);
        row.add_suffix(&start_with);
        let running = matches!(run, Run::Running | Run::Starting);
        let toggle = if running {
            crate::widgets::button(crate::icons::STOP, &gettext("Stop"))
        } else {
            crate::widgets::button(crate::icons::START, &gettext("Start"))
        };
        let edit = crate::widgets::button(crate::icons::TEXT, &gettext("Edit"));
        let delete = crate::widgets::button(crate::icons::REMOVE, &gettext("Delete"));
        for button in [&toggle, &edit, &delete] {
            button.set_valign(gtk::Align::Center);
            button.add_css_class("flat");
            row.add_suffix(button);
        }
        let (weak, own) = (Rc::downgrade(self), saved.clone());
        toggle.connect_clicked(move |button| {
            if let Some(this) = weak.upgrade() {
                button.set_sensitive(false);
                this.toggle(own.clone(), running);
            }
        });
        let (weak, own) = (Rc::downgrade(self), saved.clone());
        edit.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.edit(Some(own.clone()));
            }
        });
        let (weak, own) = (Rc::downgrade(self), saved.clone());
        delete.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.ask_delete(own.clone());
            }
        });
        let (weak, own) = (Rc::downgrade(self), saved.clone());
        let session_only = self.only.is_some();
        start_with.connect_toggled(move |check| {
            let Some(this) = weak.upgrade() else { return };
            let mut now = own.clone();
            if session_only {
                now.auto = check.is_active();
            } else {
                now.on_start = check.is_active();
            }
            this.put(&own, now);
        });
        Row {
            saved,
            row,
            dot,
            state: state_label,
            toggle,
            delete,
            start_with,
        }
    }

    fn put(self: &Rc<Self>, was: &Saved, now: Saved) {
        if !forwards::put(Some((&was.session, &was.tunnel)), now) {
            let reason = forwards::problem().unwrap_or_default();
            let text = gettext("tunnels.toml cannot be used, nothing was saved: {reason}");
            self.show_message(Some(&text.replace("{reason}", &printable(&reason))));
            return;
        }
        // The file may refuse the change.
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            forwards::settled().await;
            let Some(this) = weak.upgrade() else { return };
            if let Some(reason) = forwards::problem() {
                let text = gettext("tunnels.toml cannot be used, nothing was saved: {reason}");
                this.show_message(Some(&text.replace("{reason}", &printable(&reason))));
            }
            this.refresh();
        });
    }

    fn toggle(self: &Rc<Self>, saved: Saved, running: bool) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let done = if running {
                forwards::stop_saved(&saved.session, &saved.tunnel).await
            } else {
                forwards::start_saved(&saved.session, &saved.tunnel).await
            };
            let Some(this) = weak.upgrade() else { return };
            match done {
                Ok(()) => this.show_message(None),
                // A failed start is shown in its row.
                Err(_) if !running => this.show_message(None),
                Err(reason) => {
                    let text = format!("{}: {reason}", forwards::title(&saved));
                    this.show_message(Some(&printable(&text)));
                }
            }
            this.refresh();
        });
    }

    /// The dialog for a new tunnel or for this one.
    pub fn edit(self: &Rc<Self>, saved: Option<Saved>) -> Rc<TunnelEditor> {
        let sessions = self.sessions.borrow().clone();
        let editor = TunnelEditor::new(&sessions, saved, self.only.as_deref());
        editor.connect_saved(|was, now| {
            // A tunnel that ran runs on as it is now; one that waits to be
            // started again counts as running.
            let Some(was) = was.cloned() else { return };
            let ran = matches!(
                forwards::run(&was.session, &was.tunnel),
                Run::Running | Run::Starting
            ) || RESTARTING
                .with_borrow(|all| all.iter().any(|(_, s)| s.is(&was.session, &was.tunnel)));
            let same = was.is(&now.session, &now.tunnel);
            if !ran || same {
                return;
            }
            let now = now.clone();
            let number = CHANGES.replace(CHANGES.get() + 1);
            RESTARTING.with_borrow_mut(|all| all.push((number, now.clone())));
            glib::spawn_future_local(async move {
                // Changed again while it waited: after the change before has
                // let go of what ran before. Only earlier changes are waited
                // for, so that none waits for another in a circle.
                let earlier = || {
                    RESTARTING.with_borrow(|all| {
                        all.iter()
                            .any(|(n, s)| *n < number && s.is(&was.session, &was.tunnel))
                    })
                };
                while earlier() {
                    glib::timeout_future(Duration::from_millis(50)).await;
                }
                let stopped = forwards::stop_saved(&was.session, &was.tunnel).await;
                // A start that was going on is told to stop; it lets go of its
                // port and its login first.
                while stopped.is_ok() && forwards::run(&was.session, &was.tunnel) == Run::Starting {
                    glib::timeout_future(Duration::from_millis(50)).await;
                }
                RESTARTING.with_borrow_mut(|all| {
                    if let Some(at) = all.iter().position(|(n, _)| *n == number) {
                        all.remove(at);
                    }
                });
                // Deleted or changed again meanwhile: not this one.
                let kept = forwards::saved(&now.session)
                    .iter()
                    .any(|s| s.is(&now.session, &now.tunnel));
                if stopped.is_ok() && kept {
                    let _ = forwards::start_saved(&now.session, &now.tunnel).await;
                }
            });
        });
        editor.present(&self.root);
        editor
    }

    fn ask_delete(self: &Rc<Self>, saved: Saved) {
        let title = forwards::title(&saved);
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("Delete Tunnel?"))
            .body(
                gettext("“{name}” is stopped and removed from tunnels.toml.")
                    .replace("{name}", &printable(&title)),
            )
            .body_use_markup(false)
            .build();
        dialog.add_responses(&[
            ("cancel", &gettext("_Cancel")),
            ("delete", &gettext("_Delete")),
        ]);
        dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        let weak = Rc::downgrade(self);
        dialog.connect_response(None, move |_, response| {
            if response != "delete" {
                return;
            }
            let Some(this) = weak.upgrade() else { return };
            this.delete(saved.clone());
        });
        dialog.present(Some(&self.root));
    }

    fn delete(self: &Rc<Self>, saved: Saved) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let stopped = forwards::stop_saved(&saved.session, &saved.tunnel).await;
            let Some(this) = weak.upgrade() else { return };
            if let Err(reason) = stopped {
                let text = format!("{}: {reason}", forwards::title(&saved));
                this.show_message(Some(&printable(&text)));
                return;
            }
            if !forwards::forget_saved(&saved.session, &saved.tunnel) {
                let reason = forwards::problem().unwrap_or_default();
                let text = gettext("tunnels.toml cannot be used, nothing was saved: {reason}");
                this.show_message(Some(&text.replace("{reason}", &printable(&reason))));
            }
            this.refresh();
        });
    }
}

/// The overview of all tunnels, as a dialog.
pub struct TunnelDialog {
    dialog: adw::Dialog,
    #[cfg_attr(not(test), expect(dead_code, reason = "asked by tests"))]
    list: Rc<TunnelList>,
}

impl TunnelDialog {
    pub fn new(sessions: Vec<String>) -> Rc<Self> {
        let list = TunnelList::new(sessions, None);
        // Windows shares no connections: there every tunnel logs in by
        // itself (DECISIONS 317).
        let text = if cfg!(windows) {
            gettext(
                "Tunnels lead ports through SSH sessions. They run without a terminal tab, each with a login of its own, and end with Lotse.",
            )
        } else {
            gettext(
                "Tunnels lead ports through SSH sessions. They run without a terminal tab, over the shared connection of their session, and end with Lotse.",
            )
        };
        let intro = crate::help::intro(&text);
        let column = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(16)
            .margin_end(16)
            .build();
        column.append(&intro);
        column.append(list.widget());
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&column)
            .build();
        let header = adw::HeaderBar::new();
        header.pack_end(&crate::help::button(crate::help::TUNNELS));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&scroller));
        let dialog = adw::Dialog::builder()
            .title(gettext("Tunnels"))
            .content_width(820)
            .content_height(480)
            .child(&view)
            .build();
        crate::widgets::close_beside(&dialog);
        let this = Rc::new(Self { dialog, list });
        // The dialog lives as long as it is shown.
        let keep = RefCell::new(Some(this.clone()));
        this.dialog.connect_closed(move |_| {
            keep.take();
        });
        this
    }

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
    }

    #[cfg(test)]
    pub fn list(&self) -> &Rc<TunnelList> {
        &self.list
    }

    #[cfg(test)]
    pub fn close(&self) {
        self.dialog.force_close();
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    impl TunnelList {
        /// Title, subtitle and state of every row.
        pub fn shown_rows(&self) -> Vec<(String, String, String)> {
            let rows = self.rows.borrow();
            rows.iter()
                .map(|row| {
                    (
                        row.row.title().into(),
                        row.row.subtitle().unwrap_or_default().into(),
                        row.state.label().into(),
                    )
                })
                .collect()
        }

        fn row_of(&self, title: &str) -> Row {
            let rows = self.rows.borrow();
            rows.iter()
                .find(|row| row.row.title() == title)
                .unwrap_or_else(|| panic!("no row {title}"))
                .clone()
        }

        /// The class of the dot of a row: running, starting, stopped, failed;
        /// empty while there is no such row.
        pub fn dot_of(&self, title: &str) -> String {
            let rows = self.rows.borrow();
            let Some(dot) = rows
                .iter()
                .find(|r| r.row.title() == title)
                .map(|r| r.dot.clone())
            else {
                return String::new();
            };
            [
                "tunnel-running",
                "tunnel-starting",
                "tunnel-stopped",
                "tunnel-failed",
            ]
            .into_iter()
            .find(|class| dot.has_css_class(class))
            .unwrap_or_default()
            .to_owned()
        }

        pub fn press_toggle(&self, title: &str) {
            self.row_of(title).toggle.emit_clicked();
        }

        pub fn press_edit(self: &Rc<Self>, title: &str) -> Rc<TunnelEditor> {
            let saved = self.row_of(title).saved;
            self.edit(Some(saved))
        }

        /// Deletes without the question, which the tests cannot answer.
        pub fn delete_now(self: &Rc<Self>, title: &str) {
            let row = self.row_of(title);
            assert!(row.delete.is_sensitive());
            self.delete(row.saved);
        }

        pub fn set_start_with(&self, title: &str, on: bool) {
            self.row_of(title).start_with.set_active(on);
        }

        pub fn start_with(&self, title: &str) -> (String, bool) {
            let check = self.row_of(title).start_with;
            (check.label().unwrap_or_default().into(), check.is_active())
        }

        pub fn empty_shown(&self) -> bool {
            self.empty.is_visible()
        }

        pub fn message_text(&self) -> Option<String> {
            self.message
                .is_visible()
                .then(|| self.message.label().into())
        }
    }
}

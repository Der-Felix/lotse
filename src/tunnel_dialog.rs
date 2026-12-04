//! The dialog behind "Tunnel": the forwardings of one shared ssh connection and
//! the ones saved for its session.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;
use lotse_core::tunnels::{Kind, Problem, Tunnel};

use crate::forwards;
use crate::i18n::gettext;
use crate::ssh_config::printable;

/// A tunnel in the list, with its button and its two switches.
#[derive(Clone)]
struct Row {
    row: adw::ExpanderRow,
    #[cfg_attr(not(test), expect(dead_code, reason = "pressed by tests"))]
    toggle: gtk::Button,
    #[cfg_attr(not(test), expect(dead_code, reason = "set by tests"))]
    keep: adw::SwitchRow,
    #[cfg_attr(not(test), expect(dead_code, reason = "set by tests"))]
    auto: adw::SwitchRow,
}

pub struct TunnelDialog {
    dialog: adw::Dialog,
    /// The control path of the connection.
    path: PathBuf,
    /// The alias that tunnels are saved for.
    session: String,
    list: adw::PreferencesGroup,
    rows: RefCell<Vec<Row>>,
    /// Shown while there are no tunnels.
    empty: gtk::Box,
    kind: adw::ComboRow,
    listen: adw::EntryRow,
    target: adw::EntryRow,
    add: gtk::Button,
    message: gtk::Label,
}

impl TunnelDialog {
    #[rustfmt::skip]
    pub fn new(label: &str, path: PathBuf, session: &str) -> Rc<Self> {
        let kinds = [gettext("Local port to a host behind the server"), gettext("Port of the server to a host on this side"), gettext("SOCKS proxy through the server")];
        let kinds: Vec<&str> = kinds.iter().map(String::as_str).collect();
        let kind = adw::ComboRow::builder()
            .title(gettext("Type"))
            .model(&gtk::StringList::new(&kinds))
            .build();
        let listen = adw::EntryRow::builder().title(gettext("Port to listen on")).build();
        let target = adw::EntryRow::builder().title(gettext("Leads to (host:port)")).build();
        let add = crate::widgets::button(crate::icons::ADD, &gettext("Start tunnel"));
        add.set_halign(gtk::Align::End);
        add.add_css_class("suggested-action");
        let form = adw::PreferencesGroup::builder().title(gettext("New tunnel")).build();
        form.add(&kind);
        form.add(&listen);
        form.add(&target);
        let list = adw::PreferencesGroup::builder()
            .title(gettext("Tunnels of this connection"))
            .description(gettext("Local ports listen on the loopback address only. Who can reach a port on the server is decided there (GatewayPorts)."))
            .build();
        let empty = crate::widgets::empty_state(
            crate::icons::TRANSMIT_RECEIVE,
            &gettext("No tunnels yet; add one below."),
        );
        list.add(&empty);
        let message = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .lines(4)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["error"])
            .visible(false)
            .build();
        let column = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        column.append(&list);
        column.append(&form);
        column.append(&message);
        column.append(&add);
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&column)
            .build();
        let view = adw::ToolbarView::new();
        view.add_top_bar(&adw::HeaderBar::new());
        view.set_content(Some(&scroller));
        let title = gettext("Tunnels: {name}").replace("{name}", label);
        let dialog = adw::Dialog::builder().title(title).content_width(460).child(&view).build();
        let this = Rc::new(Self {
            dialog,
            path,
            session: session.to_owned(),
            list,
            rows: RefCell::default(),
            empty,
            kind,
            listen,
            target,
            add,
            message,
        });
        let weak = Rc::downgrade(&this);
        this.kind.connect_selected_notify(move |_| {
            if let Some(this) = weak.upgrade() {
                this.check();
            }
        });
        for entry in [&this.listen, &this.target] {
            let weak = Rc::downgrade(&this);
            entry.connect_changed(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.check();
                }
            });
            let weak = Rc::downgrade(&this);
            entry.connect_entry_activated(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.add_typed();
                }
            });
        }
        let weak = Rc::downgrade(&this);
        this.add.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.add_typed();
            }
        });
        // The dialog lives as long as it is shown.
        let keep = RefCell::new(Some(this.clone()));
        this.dialog.connect_closed(move |_| {
            keep.take();
        });
        this.check();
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

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
    }

    fn kind(&self) -> Kind {
        Kind::ALL
            .get(self.kind.selected() as usize)
            .copied()
            .unwrap_or(Kind::Local)
    }

    fn typed(&self) -> Result<Tunnel, Problem> {
        Tunnel::parse(self.kind(), &self.listen.text(), &self.target.text())
    }

    /// Marks the field that is wrong, once something is in it.
    fn check(&self) {
        let typed = self.typed();
        self.target.set_visible(self.kind() != Kind::Dynamic);
        let wrong = |problem| typed == Err(problem);
        for (entry, problem) in [
            (&self.listen, Problem::ListenPort),
            (&self.target, Problem::Target),
        ] {
            if wrong(problem) && !entry.text().is_empty() {
                entry.add_css_class("error");
            } else {
                entry.remove_css_class("error");
            }
        }
        self.add.set_sensitive(typed.is_ok());
    }

    fn show_message(&self, text: Option<&str>) {
        self.message.set_label(text.unwrap_or_default());
        self.message.set_visible(text.is_some());
    }

    fn add_typed(self: &Rc<Self>) {
        // Enter in a field counts like the button, and only when that may be used.
        if !self.add.is_sensitive() {
            return;
        }
        let Ok(tunnel) = self.typed() else { return };
        self.start(tunnel, true);
    }

    fn start(self: &Rc<Self>, tunnel: Tunnel, typed: bool) {
        let this = self.clone();
        self.add.set_sensitive(false);
        glib::spawn_future_local(async move {
            let started = forwards::start(&this.path, &tunnel).await;
            match &started {
                Ok(()) if typed => {
                    // Unless something new was typed meanwhile.
                    if this.typed().as_ref() == Ok(&tunnel) {
                        this.listen.set_text("");
                        this.target.set_text("");
                    }
                    this.show_message(None);
                }
                Ok(()) => this.show_message(None),
                Err(reason) => this.show_failure(&tunnel, reason),
            }
            this.check();
            this.refresh();
        });
    }

    fn stop(self: &Rc<Self>, tunnel: Tunnel) {
        let this = self.clone();
        glib::spawn_future_local(async move {
            match forwards::stop(&this.path, &tunnel).await {
                Ok(()) => this.show_message(None),
                Err(reason) => this.show_failure(&tunnel, &reason),
            }
            this.refresh();
        });
    }

    fn show_failure(&self, tunnel: &Tunnel, reason: &str) {
        let text = format!("{}: {reason}", forwards::describe(tunnel));
        self.show_message(Some(&text));
    }

    /// Whether to keep a tunnel for the session, and whether it starts by itself.
    fn save(self: &Rc<Self>, tunnel: &Tunnel, keep: Option<bool>) {
        if !forwards::set_saved(&self.session, tunnel, keep) {
            let reason = forwards::problem().unwrap_or_default();
            let text = gettext("tunnels.toml cannot be used, nothing was saved: {reason}");
            self.show_message(Some(&text.replace("{reason}", &reason)));
        }
        // Later: the switch that says this is in one of the rows to replace, and
        // the file may refuse the change.
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            glib::timeout_future(std::time::Duration::ZERO).await;
            forwards::settled().await;
            let Some(this) = weak.upgrade() else { return };
            this.refresh();
            if let Some(reason) = forwards::problem() {
                let text = gettext("tunnels.toml cannot be used, nothing was saved: {reason}");
                this.show_message(Some(&text.replace("{reason}", &printable(&reason))));
            }
        });
    }

    /// Shows the tunnels that run and the ones that are saved.
    fn refresh(self: &Rc<Self>) {
        for row in self.rows.take() {
            self.list.remove(&row.row);
        }
        let active = forwards::active(&self.path);
        let saved = forwards::saved(&self.session);
        let mut all = active.clone();
        all.extend(
            saved
                .iter()
                .map(|(tunnel, _)| tunnel.clone())
                .filter(|t| !active.contains(t)),
        );
        self.empty.set_visible(all.is_empty());
        // The status bar counts the tunnels that run.
        let _ = self.dialog.activate_action("win.refresh-status", None);
        for tunnel in all {
            let running = active.contains(&tunnel);
            let kept = saved
                .iter()
                .find(|(other, _)| *other == tunnel)
                .map(|(_, auto)| *auto);
            let row = self.row(&tunnel, running, kept);
            self.list.add(&row.row);
            self.rows.borrow_mut().push(row);
        }
    }

    fn row(self: &Rc<Self>, tunnel: &Tunnel, running: bool, kept: Option<bool>) -> Row {
        let state = if running {
            gettext("Running")
        } else {
            gettext("Not running")
        };
        let row = adw::ExpanderRow::builder()
            .title(forwards::describe(tunnel))
            .subtitle(state)
            .use_markup(false)
            .build();
        let toggle = if running {
            crate::widgets::button(crate::icons::STOP, &gettext("Stop"))
        } else {
            crate::widgets::button(crate::icons::START, &gettext("Start"))
        };
        toggle.set_valign(gtk::Align::Center);
        let (weak, own) = (Rc::downgrade(self), tunnel.clone());
        toggle.connect_clicked(move |button| {
            if let Some(this) = weak.upgrade() {
                button.set_sensitive(false);
                if running {
                    this.stop(own.clone());
                } else {
                    this.start(own.clone(), false);
                }
            }
        });
        row.add_suffix(&toggle);
        let keep = adw::SwitchRow::builder()
            .title(gettext("Keep for this session"))
            .active(kept.is_some())
            .build();
        let auto = adw::SwitchRow::builder()
            .title(gettext("Start with every connection of this session"))
            .active(kept == Some(true))
            .sensitive(kept.is_some())
            .build();
        let (weak, own) = (Rc::downgrade(self), tunnel.clone());
        keep.connect_active_notify(move |keep| {
            if let Some(this) = weak.upgrade() {
                // Starting by itself is always turned on separately.
                this.save(&own, keep.is_active().then_some(false));
            }
        });
        let (weak, own) = (Rc::downgrade(self), tunnel.clone());
        auto.connect_active_notify(move |auto| {
            if let Some(this) = weak.upgrade() {
                this.save(&own, Some(auto.is_active()));
            }
        });
        row.add_row(&keep);
        row.add_row(&auto);
        // Open where there is something to see.
        row.set_expanded(kept.is_some());
        Row {
            row,
            toggle,
            keep,
            auto,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    impl TunnelDialog {
        pub fn type_in(&self, kind: Kind, listen: &str, target: &str) {
            let place = Kind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
            self.kind.set_selected(place as u32);
            self.listen.set_text(listen);
            self.target.set_text(target);
        }

        pub fn can_add(&self) -> bool {
            self.add.is_sensitive()
        }

        pub fn press_add(&self) {
            self.add.emit_clicked();
        }

        pub fn message(&self) -> Option<String> {
            self.message
                .is_visible()
                .then(|| self.message.label().to_string())
        }

        /// Whether the note that there are no tunnels is shown.
        pub fn empty_shown(&self) -> bool {
            self.empty.is_visible()
        }

        /// Title and state of every row.
        pub fn shown(&self) -> Vec<(String, String)> {
            let rows = self.rows.borrow();
            let texts = |row: &Row| (row.row.title().into(), row.row.subtitle().into());
            rows.iter().map(texts).collect()
        }

        fn row_of(&self, title: &str) -> Row {
            let rows = self.rows.borrow();
            rows.iter()
                .find(|row| row.row.title() == title)
                .expect("row")
                .clone()
        }

        /// Presses "Start" or "Stop" of a tunnel.
        pub fn toggle(&self, title: &str) {
            self.row_of(title).toggle.emit_clicked();
        }

        pub fn set_keep(&self, title: &str, on: bool) {
            self.row_of(title).keep.set_active(on);
        }

        pub fn set_auto(&self, title: &str, on: bool) {
            self.row_of(title).auto.set_active(on);
        }

        /// Whether a tunnel is kept, and whether its switch for starting by
        /// itself can be used and is on.
        pub fn switches(&self, title: &str) -> (bool, bool, bool) {
            let row = self.row_of(title);
            (
                row.keep.is_active(),
                row.auto.is_sensitive(),
                row.auto.is_active(),
            )
        }

        pub fn marked_wrong(&self) -> (bool, bool) {
            (
                self.listen.has_css_class("error"),
                self.target.has_css_class("error"),
            )
        }

        pub fn target_is_asked(&self) -> bool {
            self.target.is_visible()
        }

        pub fn close(&self) {
            self.dialog.force_close();
        }
    }
}

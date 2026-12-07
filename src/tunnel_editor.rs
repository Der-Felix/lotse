// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog "New Tunnel" and "Edit Tunnel": the kind as three tiles, a
//! drawing of the way that takes over what is typed at once, the fields in
//! the order of the drawing, and the option of ssh to copy.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;
use lotse_core::tunnels::{self, Kind, PortNote, Problem, Saved, Tunnel};

use crate::forwards;
use crate::i18n::gettext;

/// A station of the drawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Station {
    pub icon: &'static str,
    pub title: String,
    pub detail: String,
    /// The jump hosts on the way to it, if any.
    pub via: String,
}

/// What is typed, as the drawing shows it.
pub struct Typed<'a> {
    pub kind: Kind,
    pub listen: &'a str,
    pub session: &'a str,
    pub jumps: &'a [String],
    pub host: &'a str,
    pub port: &'a str,
    pub bind_all: bool,
}

fn or_dots(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        "\u{2026}".to_owned()
    } else {
        lotse_core::askpass::clean(text).replace('\n', " ")
    }
}

/// The stations of the drawing and the captions of the arrows between
/// them, in the direction of the data. A SOCKS proxy has two stations; its
/// last arrow leads to any host.
pub fn drawing(typed: &Typed) -> (Vec<Station>, Vec<String>) {
    let address = if typed.bind_all { "*" } else { "localhost" };
    let listen = format!("{address}:{}", or_dots(typed.listen));
    let via = if typed.jumps.is_empty() {
        String::new()
    } else {
        gettext("via {way}").replace("{way}", &lotse_core::chain::arrows(typed.jumps))
    };
    let here = |detail: String| Station {
        icon: crate::icons::COMPUTER,
        title: gettext("This computer"),
        detail,
        via: String::new(),
    };
    let server = |detail: String| Station {
        icon: crate::icons::SERVER,
        title: or_dots(typed.session),
        detail,
        via: via.clone(),
    };
    let target = Station {
        icon: crate::icons::WORKGROUP,
        title: gettext("Target"),
        detail: format!("{}:{}", or_dots(typed.host), or_dots(typed.port)),
        via: String::new(),
    };
    let ssh = gettext("SSH");
    match typed.kind {
        Kind::Local => (
            vec![here(listen), server(gettext("SSH server")), target],
            vec![ssh, gettext("from the server")],
        ),
        Kind::Remote => (
            vec![server(listen), here(String::new()), target],
            vec![ssh, gettext("from this computer")],
        ),
        Kind::Dynamic => (
            vec![
                here(gettext("SOCKS proxy {address}").replace("{address}", &listen)),
                server(gettext("SSH server")),
            ],
            vec![ssh, gettext("to any host")],
        ),
    }
}

/// What a kind is for, with an example.
pub fn purpose(kind: Kind) -> String {
    match kind {
        Kind::Local => gettext(
            "Reach a service behind the server as if it ran on this computer. Example: the database db-01:5432 that only the server reaches becomes localhost:8080 here.",
        ),
        Kind::Remote => gettext(
            "Let the server reach a service on this side. Example: a web server of this computer on port 3000 becomes port 8080 on the server.",
        ),
        Kind::Dynamic => gettext(
            "Use the server as a SOCKS proxy: the browser reaches every host that the server reaches. Example: the pages of an internal network.",
        ),
    }
}

/// A tile with a symbol above its text.
fn tile(icon: &str, text: &str) -> gtk::ToggleButton {
    let image = gtk::Image::from_icon_name(icon);
    image.set_pixel_size(32);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
    content.append(&image);
    content.append(&gtk::Label::new(Some(text)));
    gtk::ToggleButton::builder()
        .child(&content)
        .css_classes(["kind-tile"])
        .hexpand(true)
        .build()
}

fn label(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(1.0)
        .css_classes(["form-label"])
        .build()
}

fn note() -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .css_classes(["field-note"])
        .visible(false)
        .build()
}

fn entry(placeholder: &str, chars: i32) -> gtk::Entry {
    gtk::Entry::builder()
        .placeholder_text(placeholder)
        .width_chars(chars)
        .activates_default(true)
        .build()
}

/// An arrow of the drawing, in the color of the text that its style gives.
fn arrow(caption: &str) -> gtk::Box {
    let area = gtk::DrawingArea::builder()
        .content_width(56)
        .content_height(14)
        .css_classes(["tunnel-arrow"])
        .build();
    area.set_draw_func(|area, cairo, width, height| {
        let color = area.color();
        cairo.set_source_rgba(
            f64::from(color.red()),
            f64::from(color.green()),
            f64::from(color.blue()),
            f64::from(color.alpha()),
        );
        let (w, h) = (f64::from(width), f64::from(height));
        let middle = h / 2.0;
        cairo.set_line_width(2.0);
        cairo.move_to(2.0, middle);
        cairo.line_to(w - 8.0, middle);
        let _ = cairo.stroke();
        cairo.move_to(w - 1.0, middle);
        cairo.line_to(w - 10.0, middle - 5.0);
        cairo.line_to(w - 10.0, middle + 5.0);
        cairo.close_path();
        let _ = cairo.fill();
    });
    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .valign(gtk::Align::Center)
        .build();
    column.append(
        &gtk::Label::builder()
            .label(caption)
            .css_classes(["tunnel-caption"])
            .build(),
    );
    column.append(&area);
    column
}

fn station_card(station: &Station) -> gtk::Box {
    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .css_classes(["tunnel-station"])
        .hexpand(true)
        .build();
    let image = gtk::Image::from_icon_name(station.icon);
    image.set_pixel_size(24);
    card.append(&image);
    let text = |text: &str, class: &str| {
        gtk::Label::builder()
            .label(text)
            .use_markup(false)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .justify(gtk::Justification::Center)
            .max_width_chars(18)
            .css_classes([class])
            .build()
    };
    card.append(&text(&station.title, "tunnel-station-title"));
    if !station.detail.is_empty() {
        card.append(&text(&station.detail, "tunnel-station-detail"));
    }
    if !station.via.is_empty() {
        card.append(&text(&station.via, "tunnel-station-via"));
    }
    card
}

/// Told what was saved, and what it was before.
type OnSaved = Box<dyn Fn(Option<&Saved>, &Saved)>;

pub struct TunnelEditor {
    dialog: adw::Dialog,
    tiles: Vec<gtk::ToggleButton>,
    picture: gtk::Box,
    shown: RefCell<(Vec<Station>, Vec<String>)>,
    purpose: gtk::Label,
    listen_label: gtk::Label,
    listen: gtk::Entry,
    listen_note: gtk::Label,
    sessions: Vec<String>,
    session: gtk::DropDown,
    session_note: gtk::Label,
    host_label: gtk::Label,
    host: gtk::Entry,
    port_label: gtk::Label,
    port: gtk::Entry,
    target_note: gtk::Label,
    name: gtk::Entry,
    bind_all: gtk::CheckButton,
    bind_note: gtk::Label,
    on_start: gtk::CheckButton,
    auto: gtk::CheckButton,
    option: gtk::Label,
    copy: gtk::Button,
    usage: gtk::Label,
    message: gtk::Label,
    save: gtk::Button,
    /// The tunnel as it was before, when one is edited.
    was: Option<Saved>,
    jumps: RefCell<Vec<String>>,
    /// Counts the checks of the port, so that a late answer is dropped.
    checks: Cell<u64>,
    /// What the last check of the port found, for the port it checked.
    taken: RefCell<Option<(String, Option<String>)>>,
    on_saved: RefCell<Option<OnSaved>>,
}

impl TunnelEditor {
    /// `sessions` are the SSH sessions to choose from; `fixed` keeps the
    /// one of `was` or the first, as the dialog of a session does.
    pub fn new(sessions: &[String], was: Option<Saved>, fixed: Option<&str>) -> Rc<Self> {
        let mut sessions: Vec<String> = sessions.to_vec();
        let wanted = fixed
            .map(str::to_owned)
            .or_else(|| was.as_ref().map(|w| w.session.clone()));
        if let Some(wanted) = &wanted {
            if !sessions.contains(wanted) {
                sessions.insert(0, wanted.clone());
            }
        }
        let tiles: Vec<gtk::ToggleButton> = [
            (crate::icons::COMPUTER, Kind::Local),
            (crate::icons::SERVER, Kind::Remote),
            (crate::icons::WORKGROUP, Kind::Dynamic),
        ]
        .iter()
        .map(|(icon, kind)| tile(icon, &kind.label()))
        .collect();
        for tile in &tiles[1..] {
            tile.set_group(Some(&tiles[0]));
        }
        let names: Vec<&str> = sessions.iter().map(String::as_str).collect();
        let session = gtk::DropDown::from_strings(&names);
        session.set_hexpand(true);
        let save = crate::widgets::button(crate::icons::CHECK, &gettext("_Save"));
        save.add_css_class("suggested-action");
        let cancel = crate::widgets::button(crate::icons::CLOSE, &gettext("_Cancel"));
        let copy = crate::widgets::button(crate::icons::COPY, &gettext("Copy"));
        let this = Rc::new(Self {
            dialog: adw::Dialog::builder()
                .title(if was.is_some() {
                    gettext("Edit Tunnel")
                } else {
                    gettext("New Tunnel")
                })
                .content_width(720)
                .build(),
            tiles,
            picture: gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .spacing(6)
                .css_classes(["tunnel-drawing"])
                .build(),
            shown: RefCell::default(),
            purpose: gtk::Label::builder()
                .xalign(0.0)
                .wrap(true)
                .css_classes(["dialog-intro"])
                .build(),
            listen_label: label(""),
            listen: entry(&gettext("e.g. 8080"), 7),
            listen_note: note(),
            sessions,
            session,
            session_note: note(),
            host_label: label(&gettext("Target host")),
            host: entry(&gettext("e.g. db-01"), 20),
            port_label: label(&gettext("Target port")),
            port: entry(&gettext("e.g. 5432"), 7),
            target_note: note(),
            name: entry(&gettext("Optional; else the way is its name"), 30),
            bind_all: gtk::CheckButton::with_label(&gettext("Listen on all addresses")),
            bind_note: note(),
            on_start: gtk::CheckButton::with_label(&gettext("Start with Lotse")),
            auto: gtk::CheckButton::with_label(&gettext(
                "Start with every connection of the session",
            )),
            option: gtk::Label::builder()
                .selectable(true)
                .xalign(0.0)
                .css_classes(["monospace", "tunnel-option"])
                .build(),
            copy,
            usage: gtk::Label::builder()
                .xalign(0.0)
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::WordChar)
                .build(),
            message: gtk::Label::builder()
                .xalign(0.0)
                .wrap(true)
                .css_classes(["error"])
                .visible(false)
                .build(),
            save,
            was,
            jumps: RefCell::default(),
            checks: Cell::new(0),
            taken: RefCell::default(),
            on_saved: RefCell::default(),
        });
        this.build(cancel);
        this.connect();
        this.fill(wanted.as_deref(), fixed.is_some());
        this
    }

    fn build(self: &Rc<Self>, cancel: gtk::Button) {
        let tiles = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .homogeneous(true)
            .css_classes(["kind-tiles"])
            .build();
        for tile in &self.tiles {
            tiles.append(tile);
        }
        let form = gtk::Grid::builder()
            .row_spacing(6)
            .column_spacing(12)
            .build();
        let mut row = 0;
        let mut put =
            |label: Option<&gtk::Label>, field: &gtk::Widget, note: Option<&gtk::Label>| {
                if let Some(label) = label {
                    form.attach(label, 0, row, 1, 1);
                }
                form.attach(field, 1, row, 1, 1);
                row += 1;
                if let Some(note) = note {
                    form.attach(note, 1, row, 1, 1);
                    row += 1;
                }
            };
        let line = |widgets: &[&gtk::Widget]| {
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            for widget in widgets {
                line.append(*widget);
            }
            line
        };
        put(
            Some(&self.listen_label),
            line(&[self.listen.upcast_ref()]).upcast_ref(),
            Some(&self.listen_note),
        );
        let session_label = label(&gettext("SSH session"));
        put(
            Some(&session_label),
            self.session.upcast_ref(),
            Some(&self.session_note),
        );
        put(Some(&self.host_label), self.host.upcast_ref(), None);
        put(
            Some(&self.port_label),
            line(&[self.port.upcast_ref()]).upcast_ref(),
            Some(&self.target_note),
        );
        let name_label = label(&gettext("Name"));
        put(Some(&name_label), self.name.upcast_ref(), None);
        let bind_info = crate::help::info(
            &self.bind_all.label().unwrap_or_default(),
            &gettext(
                "Off: only programs on the computer where the port is open reach it. On: other computers of the network reach it as well; for a port on the server, its sshd has to allow that (GatewayPorts).",
            ),
        );
        put(
            None,
            line(&[self.bind_all.upcast_ref(), bind_info.upcast_ref()]).upcast_ref(),
            Some(&self.bind_note),
        );
        put(None, self.on_start.upcast_ref(), None);
        put(None, self.auto.upcast_ref(), None);
        let option_label = label(&gettext("ssh option"));
        put(
            Some(&option_label),
            line(&[self.option.upcast_ref(), self.copy.upcast_ref()]).upcast_ref(),
            None,
        );
        let use_label = label(&gettext("Then"));
        use_label.set_valign(gtk::Align::Start);
        put(Some(&use_label), self.usage.upcast_ref(), None);
        for (field, label) in [
            (self.listen.upcast_ref::<gtk::Widget>(), &self.listen_label),
            (self.session.upcast_ref(), &session_label),
            (self.host.upcast_ref(), &self.host_label),
            (self.port.upcast_ref(), &self.port_label),
            (self.name.upcast_ref(), &name_label),
        ] {
            field.update_relation(&[gtk::accessible::Relation::LabelledBy(&[label.upcast_ref()])]);
        }
        let column = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(16)
            .margin_end(16)
            .build();
        column.append(&tiles);
        column.append(&self.picture);
        column.append(&self.purpose);
        column.append(&form);
        column.append(&self.message);
        let buttons = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(12)
            .halign(gtk::Align::Center)
            .css_classes(["dialog-buttons"])
            .build();
        buttons.append(&self.save);
        buttons.append(&cancel);
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&column)
            .build();
        let header = adw::HeaderBar::new();
        header.pack_end(&crate::help::button(crate::help::TUNNELS));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.add_bottom_bar(&buttons);
        view.set_content(Some(&scroller));
        self.dialog.set_child(Some(&view));
        crate::widgets::close_beside_unchanged(&self.dialog, String::new);
        self.dialog.set_default_widget(Some(&self.save));
        let dialog = self.dialog.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(dialog) = dialog.upgrade() {
                dialog.close();
            }
        });
    }

    fn connect(self: &Rc<Self>) {
        let update = {
            let weak = Rc::downgrade(self);
            move || {
                if let Some(this) = weak.upgrade() {
                    this.update();
                }
            }
        };
        for tile in &self.tiles {
            let update = update.clone();
            tile.connect_toggled(move |tile| {
                if tile.is_active() {
                    update();
                }
            });
        }
        for field in [&self.listen, &self.host, &self.port, &self.name] {
            let update = update.clone();
            field.connect_changed(move |_| update());
        }
        for check in [&self.bind_all, &self.on_start, &self.auto] {
            let update = update.clone();
            check.connect_toggled(move |_| update());
        }
        let weak = Rc::downgrade(self);
        self.session.connect_selected_notify(move |_| {
            if let Some(this) = weak.upgrade() {
                this.learn_jumps();
            }
        });
        let weak = Rc::downgrade(self);
        self.copy.connect_clicked(move |button| {
            if let Some(this) = weak.upgrade() {
                button.clipboard().set_text(&this.option.label());
            }
        });
        let weak = Rc::downgrade(self);
        self.save.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.save_typed();
            }
        });
        // The dialog lives as long as it is shown.
        let keep = RefCell::new(Some(self.clone()));
        self.dialog.connect_closed(move |_| {
            keep.take();
        });
    }

    fn fill(self: &Rc<Self>, session: Option<&str>, fixed: bool) {
        let place = session
            .and_then(|s| self.sessions.iter().position(|x| x == s))
            .unwrap_or(0);
        self.session.set_selected(u32::try_from(place).unwrap_or(0));
        self.session
            .set_sensitive(!fixed && !self.sessions.is_empty());
        match &self.was {
            Some(was) => {
                let tunnel = &was.tunnel;
                let at = Kind::ALL
                    .iter()
                    .position(|k| *k == tunnel.kind)
                    .unwrap_or(0);
                self.tiles[at].set_active(true);
                self.listen.set_text(&tunnel.listen.to_string());
                self.host.set_text(&tunnel.target_host_field());
                let port = tunnel.target.as_ref().map(|(_, p)| p.to_string());
                self.port.set_text(&port.unwrap_or_default());
                self.name.set_text(&was.name);
                self.bind_all.set_active(tunnel.bind_all);
                self.on_start.set_active(was.on_start);
                self.auto.set_active(was.auto);
            }
            None => self.tiles[0].set_active(true),
        }
        self.learn_jumps();
        self.update();
    }

    pub fn connect_saved(&self, done: impl Fn(Option<&Saved>, &Saved) + 'static) {
        self.on_saved.replace(Some(Box::new(done)));
    }

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
        self.listen.grab_focus();
    }

    fn kind(&self) -> Kind {
        let at = self.tiles.iter().position(gtk::ToggleButton::is_active);
        Kind::ALL[at.unwrap_or(0)]
    }

    fn session_name(&self) -> String {
        let at = self.session.selected() as usize;
        self.sessions.get(at).cloned().unwrap_or_default()
    }

    fn learn_jumps(self: &Rc<Self>) {
        let session = self.session_name();
        self.jumps
            .replace(forwards::jumps(&session).unwrap_or_default());
        self.update();
        if session.is_empty() || forwards::jumps(&session).is_some() {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let jumps = forwards::learn_jumps(&session).await;
            if let Some(this) = weak.upgrade() {
                if this.session_name() == session {
                    this.jumps.replace(jumps);
                    this.update();
                }
            }
        });
    }

    fn typed(&self) -> Result<Tunnel, Problem> {
        let tunnel = Tunnel::from_fields(
            self.kind(),
            &self.listen.text(),
            &self.host.text(),
            &self.port.text(),
        )?;
        Ok(tunnel.with_bind_all(self.bind_all.is_active()))
    }

    /// The tunnel as it would be saved, if it can be.
    fn wanted(&self) -> Result<Saved, String> {
        let session = self.session_name();
        if session.is_empty() {
            return Err(gettext("Choose an SSH session."));
        }
        let tunnel = self.typed().map_err(|problem| match problem {
            Problem::ListenPort => gettext("The port must be a number from 1 to 65535."),
            Problem::Host | Problem::Target => {
                gettext("The target host is not a host name or an address.")
            }
            Problem::Port => gettext("The target port must be a number from 1 to 65535."),
        })?;
        let name = self.name.text().trim().to_owned();
        if !tunnels::name_ok(&name) {
            return Err(gettext(
                "The name must be one line of at most 100 characters.",
            ));
        }
        let saved = Saved {
            name,
            auto: self.auto.is_active(),
            on_start: self.on_start.is_active(),
            ..Saved::new(&session, tunnel)
        };
        let same_as_before = self
            .was
            .as_ref()
            .is_some_and(|w| w.is(&saved.session, &saved.tunnel));
        let twice = forwards::saved(&saved.session)
            .iter()
            .any(|s| s.is(&saved.session, &saved.tunnel));
        if twice && !same_as_before {
            return Err(gettext("This tunnel is kept already."));
        }
        Ok(saved)
    }

    /// Shows what is typed: the drawing, the fields of the kind, the notes,
    /// the option of ssh and how it is used.
    fn update(self: &Rc<Self>) {
        let kind = self.kind();
        let jumps = self.jumps.borrow().clone();
        let session = self.session_name();
        let (listen, host, port) = (self.listen.text(), self.host.text(), self.port.text());
        let typed = Typed {
            kind,
            listen: &listen,
            session: &session,
            jumps: &jumps,
            host: &host,
            port: &port,
            bind_all: self.bind_all.is_active(),
        };
        let (stations, captions) = drawing(&typed);
        if *self.shown.borrow() != (stations.clone(), captions.clone()) {
            while let Some(child) = self.picture.first_child() {
                self.picture.remove(&child);
            }
            for (at, station) in stations.iter().enumerate() {
                if at > 0 {
                    self.picture.append(&arrow(&captions[at - 1]));
                }
                self.picture.append(&station_card(station));
            }
            // The SOCKS proxy leads on to any host.
            if captions.len() == stations.len() {
                self.picture.append(&arrow(&captions[captions.len() - 1]));
                self.picture.append(&station_card(&Station {
                    icon: crate::icons::WORKGROUP,
                    title: gettext("Any host"),
                    detail: String::new(),
                    via: String::new(),
                }));
            }
            self.shown.replace((stations, captions));
        }
        self.purpose.set_label(&purpose(kind));
        let remote = kind == Kind::Remote;
        self.listen_label.set_label(&if remote {
            gettext("Port on the server")
        } else {
            gettext("Local port")
        });
        let target = kind != Kind::Dynamic;
        for widget in [
            self.host_label.upcast_ref::<gtk::Widget>(),
            self.host.upcast_ref(),
            self.port_label.upcast_ref(),
            self.port.upcast_ref(),
        ] {
            widget.set_visible(target);
        }
        let side = if remote {
            gettext("Host and port as this computer reaches them.")
        } else {
            gettext("Host and port as the server reaches them.")
        };
        self.target_note.set_label(&side);
        self.target_note.set_visible(target);
        self.session_note.set_label(&if jumps.is_empty() {
            String::new()
        } else {
            gettext("Through the jump hosts {way}")
                .replace("{way}", &lotse_core::chain::arrows(&jumps))
        });
        self.session_note.set_visible(!jumps.is_empty());
        self.bind_note.set_label(&if remote {
            gettext("Then computers of the network can reach the port on the server too; the server must allow it (GatewayPorts).")
        } else {
            gettext("Then other computers of the network can reach the tunnel too.")
        });
        self.bind_note.set_visible(self.bind_all.is_active());
        if self.bind_all.is_active() {
            self.bind_note.add_css_class("warning");
        }
        let typed = self.typed();
        let wrong = |problems: &[Problem], text: &str| {
            !text.trim().is_empty() && typed.as_ref().is_err_and(|p| problems.contains(p))
        };
        for (field, problems) in [
            (&self.listen, &[Problem::ListenPort][..]),
            (&self.host, &[Problem::Host, Problem::Target][..]),
            (&self.port, &[Problem::Port][..]),
        ] {
            if wrong(problems, &field.text()) {
                field.add_css_class("error");
            } else {
                field.remove_css_class("error");
            }
        }
        match &typed {
            Ok(tunnel) => {
                self.option.set_label(&tunnel.option());
                self.usage.set_label(&tunnel.usage(&session));
            }
            Err(_) => {
                self.option.set_label("");
                self.usage.set_label("");
            }
        }
        self.copy.set_sensitive(typed.is_ok());
        self.check_port();
        let wanted = self.wanted();
        self.save.set_sensitive(wanted.is_ok());
        // Only what is wrong beyond a field that is marked.
        let beyond = wanted.is_err() && typed.is_ok();
        self.message
            .set_label(&wanted.err().filter(|_| beyond).unwrap_or_default());
        self.message.set_visible(beyond);
    }

    /// The note under the port: out of range, below 1024, or taken; the
    /// last is asked off the main thread.
    fn check_port(self: &Rc<Self>) {
        let text = self.listen.text().trim().to_owned();
        let remote = self.kind() == Kind::Remote;
        let note = tunnels::port_note(&text);
        let mut lines = Vec::new();
        match note {
            Some(PortNote::Wrong) if !text.is_empty() => {
                lines.push(gettext("A port is a number from 1 to 65535."));
            }
            Some(PortNote::Privileged) if remote => {
                lines.push(gettext("Below 1024 the server lets only root listen."));
            }
            Some(PortNote::Privileged) => {
                lines.push(gettext(
                    "Below 1024 only a program with the rights of the administrator may listen.",
                ));
            }
            _ => {}
        }
        let tunnel = self.typed().ok();
        // A port of this computer that the tunnel itself holds is no news.
        let own = tunnel.as_ref().is_some_and(|tunnel| {
            self.was.as_ref().is_some_and(|was| {
                was.tunnel.listen == tunnel.listen
                    && was.tunnel.kind != Kind::Remote
                    && forwards::run(&was.session, &was.tunnel) == forwards::Run::Running
            })
        });
        let checkable = !remote && note != Some(PortNote::Wrong) && !own;
        let key = format!("{text}/{}", self.bind_all.is_active());
        if checkable {
            let found = self
                .taken
                .borrow()
                .as_ref()
                .filter(|(k, _)| *k == key)
                .map(|(_, f)| f.clone());
            match found {
                Some(Some(taken)) => lines.push(taken),
                Some(None) => {}
                None => self.ask_port(key, tunnel),
            }
        }
        self.listen_note.set_label(&lines.join("\n"));
        self.listen_note.set_visible(!lines.is_empty());
        if note == Some(PortNote::Wrong) && !text.is_empty() {
            self.listen_note.add_css_class("error");
            self.listen_note.remove_css_class("warning");
        } else {
            self.listen_note.remove_css_class("error");
            self.listen_note.add_css_class("warning");
        }
    }

    fn ask_port(self: &Rc<Self>, key: String, tunnel: Option<Tunnel>) {
        let Some(tunnel) = tunnel else { return };
        let number = self.checks.get() + 1;
        self.checks.set(number);
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let taken = forwards::port_in_use(&tunnel).await;
            let Some(this) = weak.upgrade() else { return };
            if this.checks.get() != number {
                return;
            }
            this.taken.replace(Some((key, taken)));
            this.check_port();
        });
    }

    fn save_typed(self: &Rc<Self>) {
        let saved = match self.wanted() {
            Ok(saved) => saved,
            Err(text) => {
                self.message.set_label(&text);
                self.message.set_visible(true);
                return;
            }
        };
        let was = self.was.as_ref().map(|w| (w.session.as_str(), &w.tunnel));
        let itself = was.is_some_and(|(session, tunnel)| saved.is(session, tunnel));
        if !itself && forwards::is_saved(&saved.session, &saved.tunnel) {
            self.message
                .set_label(&gettext("This tunnel is kept already."));
            self.message.set_visible(true);
            return;
        }
        if !forwards::put(was, saved.clone()) {
            let reason = forwards::problem().unwrap_or_default();
            let text = gettext("tunnels.toml cannot be used, nothing was saved: {reason}");
            self.message.set_label(&text.replace("{reason}", &reason));
            self.message.set_visible(true);
            return;
        }
        if let Some(done) = self.on_saved.borrow().as_ref() {
            done(self.was.as_ref(), &saved);
        }
        if self.dialog.root().is_some() {
            self.dialog.close();
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn texts(drawn: &(Vec<Station>, Vec<String>)) -> Vec<String> {
        let mut texts = Vec::new();
        for station in &drawn.0 {
            texts.extend([
                station.title.clone(),
                station.detail.clone(),
                station.via.clone(),
            ]);
        }
        texts.extend(drawn.1.iter().cloned());
        texts.retain(|t| !t.is_empty());
        texts
    }

    #[test]
    fn the_drawing_takes_over_what_is_typed() {
        let jumps = ["j1".to_owned(), "j2".to_owned()];
        let mut typed = Typed {
            kind: Kind::Local,
            listen: "8080",
            session: "web-01",
            jumps: &jumps,
            host: "db-01",
            port: "5432",
            bind_all: false,
        };
        assert_eq!(
            texts(&drawing(&typed)),
            [
                "This computer",
                "localhost:8080",
                "web-01",
                "SSH server",
                "via j1 \u{2192} j2",
                "Target",
                "db-01:5432",
                "SSH",
                "from the server"
            ]
        );
        // The listening side goes over to the server, the target stays.
        typed.kind = Kind::Remote;
        typed.listen = "9000";
        typed.bind_all = true;
        assert_eq!(
            texts(&drawing(&typed)),
            [
                "web-01",
                "*:9000",
                "via j1 \u{2192} j2",
                "This computer",
                "Target",
                "db-01:5432",
                "SSH",
                "from this computer"
            ]
        );
        // Two stations; what is not typed yet is dots.
        typed.kind = Kind::Dynamic;
        typed.listen = " ";
        typed.bind_all = false;
        let drawn = drawing(&typed);
        assert_eq!(drawn.0.len(), 2);
        assert_eq!(drawn.0[0].detail, "SOCKS proxy localhost:\u{2026}");
        assert_eq!(drawn.1, ["SSH", "to any host"]);
        // A name cannot draw control characters.
        typed.session = "a\u{1b}[2Jb";
        assert_eq!(drawing(&typed).0[1].title, "a[2Jb");
        for kind in Kind::ALL {
            assert!(!purpose(kind).is_empty());
        }
        assert!(purpose(Kind::Local).contains("db-01:5432"));
    }

    impl TunnelEditor {
        pub fn set_kind(&self, kind: Kind) {
            let at = Kind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
            self.tiles[at].set_active(true);
        }

        pub fn type_in(&self, listen: &str, host: &str, port: &str) {
            self.listen.set_text(listen);
            self.host.set_text(host);
            self.port.set_text(port);
        }

        pub fn set_name(&self, name: &str) {
            self.name.set_text(name);
        }

        pub fn set_session(&self, session: &str) {
            let at = self
                .sessions
                .iter()
                .position(|s| s == session)
                .expect("session");
            self.session.set_selected(u32::try_from(at).unwrap_or(0));
        }

        pub fn set_bind_all(&self, on: bool) {
            self.bind_all.set_active(on);
        }

        /// Titles, details and ways of the stations, and the captions.
        pub fn drawn(&self) -> (Vec<Station>, Vec<String>) {
            self.shown.borrow().clone()
        }

        /// The texts that the drawing shows, as labels in their order.
        pub fn drawn_labels(&self) -> Vec<String> {
            let mut labels = Vec::new();
            let mut stack = vec![self.picture.clone().upcast::<gtk::Widget>()];
            while let Some(widget) = stack.pop() {
                if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                    labels.push(label.label().to_string());
                }
                let mut child = widget.last_child();
                while let Some(widget) = child {
                    child = widget.prev_sibling();
                    stack.push(widget);
                }
            }
            labels
        }

        pub fn option_text(&self) -> String {
            self.option.label().into()
        }

        pub fn usage_text(&self) -> String {
            self.usage.label().into()
        }

        /// The drawing of the way, for the pictures of the documentation.
        pub fn drawing(&self) -> gtk::Widget {
            self.picture.clone().upcast()
        }

        pub fn purpose_text(&self) -> String {
            self.purpose.label().into()
        }

        /// The note under the port, if one is shown, and whether it is an error.
        pub fn port_note(&self) -> Option<(String, bool)> {
            self.listen_note.is_visible().then(|| {
                (
                    self.listen_note.label().into(),
                    self.listen_note.has_css_class("error"),
                )
            })
        }

        pub fn bind_note(&self) -> Option<String> {
            self.bind_note
                .is_visible()
                .then(|| self.bind_note.label().into())
        }

        pub fn listen_title(&self) -> String {
            self.listen_label.label().into()
        }

        pub fn target_asked(&self) -> bool {
            self.host.get_visible() && self.port.get_visible()
        }

        pub fn can_save(&self) -> bool {
            self.save.is_sensitive()
        }

        pub fn press_save(&self) {
            self.save.emit_clicked();
        }

        /// Which of port and target host are marked as wrong.
        pub fn marked_wrong(&self) -> (bool, bool) {
            (
                self.listen.has_css_class("error"),
                self.host.has_css_class("error"),
            )
        }

        /// What the dialog says under its fields, if anything.
        pub fn message_text(&self) -> Option<String> {
            self.message
                .get_visible()
                .then(|| self.message.label().into())
        }

        pub fn close(&self) {
            self.dialog.force_close();
        }
    }
}

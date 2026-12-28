// SPDX-License-Identifier: GPL-3.0-or-later
//! "Check Ports…" (GitHub issues 57 and 58): which ports of a computer
//! answer. Each gets a connection that is closed again; nothing is sent.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;
use lotse_core::helpers::{Place, is_host_name};
use lotse_core::ports;
use tokio::sync::mpsc;

use crate::form::Form;
use crate::helpers::{PORT_TIME, Port, addresses_of, check_addresses, port_text, resolve};
use crate::i18n::gettext;
use crate::io;

/// Up to so many ports each gets its row, also a closed one; of more only
/// the open ones are listed.
const FEW: usize = 16;

/// How long a port has to answer when there are more than `FEW`. Windows
/// takes two seconds to say that a port is closed.
const SCAN_TIME: Duration = Duration::from_secs(3);

/// Connections at a time: enough to be quick, and far below what a program
/// may have open.
const AT_ONCE: usize = 64;

/// What a running check says.
enum Said {
    /// The session's host and port, for the fields.
    Place(String, u16),
    Port(u16, Port),
    Failed(String),
}

/// Checks the ports, `AT_ONCE` together, until the receiver is gone.
async fn scan(host: String, list: Vec<u16>, said: mpsc::UnboundedSender<Said>) {
    let first = list.first().copied().unwrap_or(0);
    let addresses = match addresses_of(&host, first).await {
        Ok(addresses) => addresses,
        Err(text) => {
            let _ = said.send(Said::Failed(text));
            return;
        }
    };
    let time = if list.len() > FEW {
        SCAN_TIME
    } else {
        PORT_TIME
    };
    let mut running = tokio::task::JoinSet::new();
    let mut left = list.into_iter();
    loop {
        while running.len() < AT_ONCE {
            let Some(port) = left.next() else { break };
            let mut addresses = addresses.clone();
            for address in &mut addresses {
                address.set_port(port);
            }
            running.spawn(async move { (port, check_addresses(&addresses, time).await) });
        }
        // Dropped when this ends: what still runs is stopped with it.
        match running.join_next().await {
            None => return,
            Some(Ok((port, result))) => {
                if said.send(Said::Port(port, result)).is_err() {
                    return;
                }
            }
            Some(Err(_)) => return,
        }
    }
}

pub struct PortsDialog {
    pub dialog: adw::Dialog,
    host: gtk::Entry,
    ports: gtk::Entry,
    check: gtk::Button,
    /// How far it is, and then what came out.
    summary: gtk::Label,
    list: gtk::ListBox,
    /// The ports with a row, in their order.
    rows: RefCell<Vec<u16>>,
    /// All of the check that runs or ran, and those that answered so far.
    total: Cell<usize>,
    open: Cell<usize>,
    refused: Cell<usize>,
    silent: Cell<usize>,
    running: RefCell<Option<tokio::task::JoinHandle<()>>>,
    /// Counts the checks: what an earlier one still says is dropped.
    run: Cell<u64>,
}

impl PortsDialog {
    /// For the host and port of a session, which are checked at once, or
    /// with empty fields.
    pub fn new(name: Option<&str>, place: Option<Place>) -> Rc<Self> {
        let host = gtk::Entry::builder()
            .placeholder_text(gettext("Name or address"))
            .activates_default(true)
            .hexpand(true)
            .build();
        let ports = gtk::Entry::builder()
            .placeholder_text("22, 80, 8000-8100")
            .activates_default(true)
            .hexpand(true)
            .build();
        let usual = gtk::Button::builder()
            .label(gettext("_Usual Ports"))
            .use_underline(true)
            .tooltip_text(gettext(
                "Fills in the ports of the services that computers usually offer",
            ))
            .build();
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        line.append(&ports);
        line.append(&usual);
        let labels = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        let fields = gtk::SizeGroup::new(gtk::SizeGroupMode::None);
        let form = Form::new(&labels, &fields);
        form.add(&gettext("Host"), &host);
        form.add(&gettext("Ports"), &line);
        let summary = gtk::Label::builder()
            .wrap(true)
            .xalign(0.0)
            .selectable(true)
            .visible(false)
            .build();
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .visible(false)
            .valign(gtk::Align::Start)
            .build();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        content.set_margin_top(12);
        content.set_margin_bottom(18);
        content.set_margin_start(18);
        content.set_margin_end(18);
        content.append(&crate::help::intro(&gettext(
            "Opens a connection to each port and closes it again; nothing is sent. It goes straight from this computer, not through jump hosts or a gateway. Check only computers that you may.",
        )));
        content.append(form.widget());
        content.append(&summary);
        content.append(&list);
        let check = gtk::Button::builder()
            .use_underline(true)
            .css_classes(["suggested-action"])
            .build();
        let header = adw::HeaderBar::new();
        header.pack_start(&check);
        header.pack_end(&crate::help::button(crate::help::PORTS));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(
            &gtk::ScrolledWindow::builder()
                .hscrollbar_policy(gtk::PolicyType::Never)
                .propagate_natural_height(true)
                .child(&content)
                .build(),
        ));
        let title = match name {
            Some(name) => gettext("Ports of {name}")
                .replace("{name}", &lotse_core::remote::display(name.as_bytes())),
            None => gettext("Check Ports"),
        };
        let dialog = adw::Dialog::builder()
            .title(title)
            .content_width(520)
            .default_widget(&check)
            .child(&view)
            .build();
        crate::widgets::close_beside(&dialog);
        let this = Rc::new(Self {
            dialog,
            host,
            ports,
            check,
            summary,
            list,
            rows: RefCell::default(),
            total: Cell::default(),
            open: Cell::default(),
            refused: Cell::default(),
            silent: Cell::default(),
            running: RefCell::default(),
            run: Cell::default(),
        });
        for entry in [&this.host, &this.ports] {
            let weak = Rc::downgrade(&this);
            entry.connect_changed(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.update();
                }
            });
        }
        let weak = Rc::downgrade(&this);
        usual.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.ports.set_text(&ports::text_of(&ports::usual()));
            }
        });
        let weak = Rc::downgrade(&this);
        this.check.connect_clicked(move |_| {
            let Some(this) = weak.upgrade() else { return };
            if this.running.borrow().is_some() {
                this.stop();
                this.finish();
            } else {
                this.start(None);
            }
        });
        this.update();
        // The dialog keeps its state alive until it is closed, and the
        // check goes with it.
        let keep = RefCell::new(Some(this.clone()));
        this.dialog.connect_closed(move |_| {
            if let Some(this) = keep.take() {
                this.stop();
            }
        });
        if let Some(place) = place {
            this.start(Some(place));
        }
        this
    }

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
    }

    /// The host and the ports of the fields, if both can be checked.
    fn input(&self) -> Option<(String, Vec<u16>)> {
        let host = self.host.text().trim().to_owned();
        let list = ports::parse(&self.ports.text())?;
        (is_host_name(&host) && !list.is_empty()).then_some((host, list))
    }

    fn update(&self) {
        let running = self.running.borrow().is_some();
        self.check.set_label(&if running {
            gettext("_Stop")
        } else {
            gettext("_Check")
        });
        self.check.set_sensitive(running || self.input().is_some());
        self.host.set_sensitive(!running);
        self.ports.set_sensitive(!running);
        let text = self.ports.text();
        if text.trim().is_empty() || ports::parse(&text).is_some() {
            self.ports.remove_css_class("error");
        } else {
            self.ports.add_css_class("error");
        }
    }

    fn stop(&self) {
        // What still comes of it counts no more.
        self.run.set(self.run.get() + 1);
        if let Some(task) = self.running.take() {
            task.abort();
        }
    }

    /// Checks the port of a session, or what the fields say.
    fn start(self: &Rc<Self>, place: Option<Place>) {
        let input = self.input();
        if place.is_none() && input.is_none() {
            return;
        }
        self.stop();
        self.list.remove_all();
        self.list.set_visible(false);
        self.rows.borrow_mut().clear();
        for count in [&self.open, &self.refused, &self.silent] {
            count.set(0);
        }
        self.total
            .set(input.as_ref().map_or(1, |(_, list)| list.len()));
        self.summary.set_label(&gettext("Checking…"));
        self.summary.set_visible(true);
        let (sender, mut receiver) = mpsc::unbounded_channel();
        let work = async move {
            let (host, list) = match (place, input) {
                (Some(place), _) => match resolve(place).await {
                    Ok((host, port)) => {
                        let _ = sender.send(Said::Place(host.clone(), port));
                        (host, vec![port])
                    }
                    Err(text) => {
                        let _ = sender.send(Said::Failed(text));
                        return;
                    }
                },
                (None, Some(input)) => input,
                (None, None) => return,
            };
            scan(host, list, sender).await;
        };
        self.running.replace(io::start(work));
        self.update();
        let run = self.run.get();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            while let Some(said) = receiver.recv().await {
                match weak.upgrade() {
                    Some(this) if this.run.get() == run => this.take(said),
                    _ => return,
                }
            }
            // All of it was said.
            if let Some(this) = weak.upgrade().filter(|this| this.run.get() == run) {
                this.running.take();
                this.finish();
            }
        });
    }

    fn take(&self, said: Said) {
        match said {
            Said::Place(host, port) => {
                self.host.set_text(&host);
                self.ports.set_text(&port.to_string());
            }
            Said::Failed(text) => {
                self.total.set(0);
                self.summary.set_label(&if text.is_empty() {
                    gettext("The check failed.")
                } else {
                    text
                });
            }
            Said::Port(port, result) => {
                let count = match result {
                    Port::Open(_) => &self.open,
                    Port::Refused => &self.refused,
                    Port::Silent | Port::Failed(_) => &self.silent,
                };
                count.set(count.get() + 1);
                // One port: a sentence says it better than a list.
                if self.total.get() == 1 {
                    self.summary
                        .set_label(&port_text(&self.host.text(), port, &result));
                    return;
                }
                if self.total.get() <= FEW || matches!(result, Port::Open(_)) {
                    self.add_row(port, &result);
                }
                let done = self.open.get() + self.refused.get() + self.silent.get();
                self.summary.set_label(
                    &gettext("{done} of {total} ports checked, {open} open…")
                        .replace("{done}", &done.to_string())
                        .replace("{total}", &self.total.get().to_string())
                        .replace("{open}", &self.open.get().to_string()),
                );
            }
        }
    }

    fn add_row(&self, port: u16, result: &Port) {
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        line.set_margin_start(12);
        line.set_margin_end(12);
        line.set_margin_top(6);
        line.set_margin_bottom(6);
        let number = gtk::Label::builder()
            .label(port.to_string())
            .xalign(0.0)
            .width_chars(6)
            .css_classes(["numeric"])
            .build();
        let name = gtk::Label::builder()
            .label(ports::name_of(port).unwrap_or_default())
            .xalign(0.0)
            .hexpand(true)
            .build();
        let text = match result {
            Port::Open(ms) => gettext("open, {ms} ms").replace("{ms}", &ms.to_string()),
            Port::Refused => gettext("closed"),
            Port::Silent => gettext("no answer"),
            Port::Failed(text) => lotse_core::remote::display(text.as_bytes()).to_string(),
        };
        let state = gtk::Label::builder()
            .label(text)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(match result {
                Port::Open(_) => ["success"],
                _ => ["dim-label"],
            })
            .build();
        line.append(&number);
        line.append(&name);
        line.append(&state);
        let row = gtk::ListBoxRow::builder()
            .activatable(false)
            .child(&line)
            .build();
        let mut rows = self.rows.borrow_mut();
        let index = rows.partition_point(|other| *other < port);
        rows.insert(index, port);
        self.list.insert(&row, i32::try_from(index).unwrap_or(-1));
        self.list.set_visible(true);
    }

    /// The check ended, or was stopped: what came out.
    fn finish(&self) {
        self.update();
        let done = self.open.get() + self.refused.get() + self.silent.get();
        // One port and a failure have said it already.
        if self.total.get() == 0 || (self.total.get() == 1 && done == 1) {
            return;
        }
        let mut text = gettext("{open} open, {closed} closed, {silent} without an answer.")
            .replace("{open}", &self.open.get().to_string())
            .replace("{closed}", &self.refused.get().to_string())
            .replace("{silent}", &self.silent.get().to_string());
        if done < self.total.get() {
            text = format!(
                "{} {text}",
                gettext("Stopped after {done} of {total} ports:")
                    .replace("{done}", &done.to_string())
                    .replace("{total}", &self.total.get().to_string())
            );
        } else if self.silent.get() == done {
            text += "\n";
            text += &gettext("The host may be down, or a firewall drops the connections.");
        }
        self.summary.set_label(&text);
    }
}

/// Used by the tests and by nothing else.
#[cfg(test)]
impl PortsDialog {
    pub fn fields(&self) -> (String, String) {
        (self.host.text().into(), self.ports.text().into())
    }

    pub fn fill(&self, host: &str, ports: &str) {
        self.host.set_text(host);
        self.ports.set_text(ports);
    }

    pub fn can_check(&self) -> bool {
        self.check.is_sensitive()
    }

    pub fn press(&self) {
        self.check.emit_clicked();
    }

    pub fn is_running(&self) -> bool {
        self.running.borrow().is_some()
    }

    pub fn said(&self) -> String {
        self.summary.label().into()
    }

    pub fn listed(&self) -> Vec<u16> {
        self.rows.borrow().clone()
    }
}

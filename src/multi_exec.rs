// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiExec: what is typed or pasted in one of the chosen terminals goes to
//! all of them. This is the band that says so while it is on, and the dialog
//! that turns it on. Nothing of it is stored.

use std::rc::Rc;

use adw::prelude::*;

use crate::i18n::gettext;
use crate::widgets;

/// The band above the tabs. It is there for as long as MultiExec is on.
pub struct Band {
    root: gtk::Revealer,
    text: gtk::Label,
    stop: gtk::Button,
}

impl Band {
    pub fn new() -> Self {
        let text = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .wrap(true)
            .build();
        let stop = widgets::button(crate::icons::CANCEL, &gettext("Stop MultiExec"));
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.add_css_class("multiexec-band");
        row.append(&gtk::Image::from_icon_name(crate::icons::WARNING));
        row.append(&text);
        row.append(&stop);
        let root = gtk::Revealer::builder().child(&row).build();
        Self { root, text, stop }
    }

    pub fn widget(&self) -> &gtk::Revealer {
        &self.root
    }

    pub fn connect_stop(&self, f: impl Fn() + 'static) {
        self.stop.connect_clicked(move |_| f());
    }

    /// Shows to which terminals the input goes, or hides the band for none.
    pub fn show(&self, names: &[String]) {
        if names.is_empty() {
            self.root.set_reveal_child(false);
            return;
        }
        let text = gettext(
            "MultiExec is on: what you type or paste in one of these {count} terminals goes to all of them: {names}",
        );
        let text = text.replace("{count}", &names.len().to_string());
        self.text
            .set_label(&text.replace("{names}", &names.join(", ")));
        self.root.set_reveal_child(true);
    }

    #[cfg(test)]
    pub fn shown(&self) -> Option<String> {
        self.root
            .reveals_child()
            .then(|| self.text.label().to_string())
    }

    #[cfg(test)]
    pub fn press_stop(&self) {
        self.stop.emit_clicked();
    }
}

/// The dialog that asks which terminals take part.
pub struct Chooser {
    dialog: adw::AlertDialog,
    checks: Vec<gtk::CheckButton>,
}

impl Chooser {
    /// `names` are the terminal tabs, `chosen` says which of them are ticked
    /// at first. `on_start` gets the indices of the ticked ones.
    pub fn new(
        names: &[String],
        chosen: &[bool],
        on_start: impl Fn(Vec<usize>) + 'static,
    ) -> Rc<Self> {
        let body = gettext(
            "What you type or paste in one of the chosen terminals goes to all of them, at once and without another question. It stays on until you stop it or close one of them.",
        );
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("MultiExec"))
            .body(body)
            .build();
        let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let mut checks = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let check = gtk::CheckButton::builder()
                .label(name)
                .active(chosen.get(index).copied().unwrap_or(false))
                .build();
            list.append(&check);
            checks.push(check);
        }
        list.append(&crate::help::link(crate::help::MULTIEXEC));
        dialog.set_extra_child(Some(&list));
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response("start", &gettext("_Start MultiExec"));
        dialog.set_response_appearance("start", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        let this = Rc::new(Self { dialog, checks });
        let weak = Rc::downgrade(&this);
        let update = move || {
            if let Some(this) = weak.upgrade() {
                // One terminal alone is no MultiExec.
                let enough = this.ticked().len() >= 2;
                this.dialog.set_response_enabled("start", enough);
            }
        };
        for check in &this.checks {
            let update = update.clone();
            check.connect_toggled(move |_| update());
        }
        update();
        // The dialog keeps its state alive until it is answered or closed.
        let keep = Rc::new(std::cell::RefCell::new(Some(this.clone())));
        let kept = keep.clone();
        this.dialog.connect_response(None, move |_, response| {
            if let Some(this) = kept.take().filter(|_| response == "start") {
                on_start(this.ticked());
            }
        });
        // Not before the answer: libadwaita 1.10 closes the dialog first.
        this.dialog.connect_closed(move |_| {
            let keep = keep.clone();
            gtk::glib::idle_add_local_once(move || {
                keep.take();
            });
        });
        this
    }

    fn ticked(&self) -> Vec<usize> {
        let checks = self.checks.iter().enumerate();
        checks
            .filter(|(_, check)| check.is_active())
            .map(|(index, _)| index)
            .collect()
    }

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
    }

    #[cfg(test)]
    pub fn names(&self) -> Vec<String> {
        let label = |check: &gtk::CheckButton| check.label().unwrap_or_default().to_string();
        self.checks.iter().map(label).collect()
    }

    #[cfg(test)]
    pub fn tick(&self, index: usize, on: bool) {
        self.checks[index].set_active(on);
    }

    #[cfg(test)]
    pub fn can_start(&self) -> bool {
        self.dialog.is_response_enabled("start")
    }

    #[cfg(test)]
    pub fn respond(&self, response: &str) {
        self.dialog.emit_by_name::<()>("response", &[&response]);
        self.dialog.force_close();
    }

    #[cfg(test)]
    pub fn default_response(&self) -> Option<String> {
        self.dialog.default_response().map(Into::into)
    }
}

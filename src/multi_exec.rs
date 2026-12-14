// SPDX-License-Identifier: GPL-3.0-or-later
//! MultiExec: what is typed or pasted in one of the chosen terminals goes to
//! all of them. This is the band that says so while it is on, and the dialog
//! that turns it on. Nothing of it is stored.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;

use crate::i18n::gettext;
use crate::widgets;

/// The band above the tabs. It is there for as long as MultiExec is on.
pub struct Band {
    root: gtk::Revealer,
    text: gtk::Label,
    stop: gtk::Button,
    /// For a while only to the terminal typed in, with MultiExec still on
    /// (GitHub issue 47).
    alone: gtk::ToggleButton,
    names: Rc<RefCell<Vec<String>>>,
}

impl Band {
    pub fn new() -> Self {
        let text = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .wrap(true)
            .build();
        let stop = widgets::button(crate::icons::CANCEL, &gettext("Stop MultiExec"));
        let alone = gtk::ToggleButton::builder()
            .label(gettext("_Only Here"))
            .use_underline(true)
            .tooltip_text(gettext(
                "Send what you type only to the terminal you type in, for a while; MultiExec stays on",
            ))
            .build();
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.add_css_class("multiexec-band");
        row.append(&gtk::Image::from_icon_name(crate::icons::WARNING));
        row.append(&text);
        row.append(&alone);
        row.append(&stop);
        let root = gtk::Revealer::builder().child(&row).build();
        let names: Rc<RefCell<Vec<String>>> = Rc::default();
        let label = text.clone();
        let shown = names.clone();
        alone.connect_toggled(move |button| {
            label.set_label(&describe(&shown.borrow(), button.is_active()));
        });
        Self {
            root,
            text,
            stop,
            alone,
            names,
        }
    }

    /// `f` gets whether what is typed goes only to the terminal typed in.
    pub fn connect_alone(&self, f: impl Fn(bool) + 'static) {
        self.alone
            .connect_toggled(move |button| f(button.is_active()));
    }

    /// Back to all of them, as at each start.
    pub fn set_alone(&self, on: bool) {
        if self.alone.is_active() != on {
            self.alone.set_active(on);
        }
    }

    #[cfg(test)]
    pub fn press_alone(&self) {
        self.alone.set_active(!self.alone.is_active());
    }

    pub fn widget(&self) -> &gtk::Revealer {
        &self.root
    }

    pub fn connect_stop(&self, f: impl Fn() + 'static) {
        self.stop.connect_clicked(move |_| f());
    }

    /// Shows to which terminals the input goes, or hides the band for none.
    pub fn show(&self, names: &[String]) {
        *self.names.borrow_mut() = names.to_vec();
        if names.is_empty() {
            self.root.set_reveal_child(false);
            return;
        }
        self.text
            .set_label(&describe(names, self.alone.is_active()));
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

/// The text of the band: where what is typed goes.
fn describe(names: &[String], alone: bool) -> String {
    let text = if alone {
        gettext(
            "MultiExec is paused: what you type or paste goes only to the terminal you type in. Its {count} terminals: {names}",
        )
    } else {
        gettext(
            "MultiExec is on: what you type or paste in one of these {count} terminals goes to all of them: {names}",
        )
    };
    let text = text.replace("{count}", &names.len().to_string());
    text.replace("{names}", &names.join(", "))
}

/// The dialog that asks which terminals take part. A dialog with a header,
/// as the tunnels have, for the "?" at the top right (GitHub issue 23).
pub struct Chooser {
    dialog: adw::Dialog,
    /// Ticks or clears all of them at once (GitHub issue 47).
    all: gtk::CheckButton,
    checks: Vec<gtk::CheckButton>,
    start: gtk::Button,
    cancel: gtk::Button,
}

impl Chooser {
    /// `names` are the terminal tabs, `chosen` says which of them are ticked
    /// at first. `on_start` gets the indices of the ticked ones.
    pub fn new(
        names: &[String],
        chosen: &[bool],
        on_start: impl Fn(Vec<usize>) + 'static,
    ) -> Rc<Self> {
        let intro = crate::help::intro(&gettext(
            "What you type or paste in one of the chosen terminals goes to all of them, at once and without another question. It stays on until you stop it or close one of them.",
        ));
        let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        list.append(&intro);
        let all = gtk::CheckButton::builder()
            .label(gettext("_All open terminals"))
            .use_underline(true)
            .build();
        list.append(&all);
        list.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let mut checks = Vec::new();
        for (index, name) in names.iter().enumerate() {
            let check = gtk::CheckButton::builder()
                .label(name)
                .active(chosen.get(index).copied().unwrap_or(false))
                .build();
            list.append(&check);
            checks.push(check);
        }
        intro.set_margin_bottom(8);
        list.set_margin_top(12);
        list.set_margin_bottom(18);
        list.set_margin_start(18);
        list.set_margin_end(18);
        let scroller = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&list)
            .build();
        let cancel = gtk::Button::with_mnemonic(&gettext("_Cancel"));
        let start = gtk::Button::with_mnemonic(&gettext("_Start MultiExec"));
        // What is typed goes everywhere: never by Enter alone.
        start.add_css_class("destructive-action");
        let header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .build();
        header.pack_start(&cancel);
        header.pack_end(&start);
        header.pack_end(&crate::help::button(crate::help::MULTIEXEC));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&scroller));
        let dialog = adw::Dialog::builder()
            .title(gettext("MultiExec"))
            .content_width(460)
            .child(&view)
            .build();
        widgets::close_beside(&dialog);
        let this = Rc::new(Self {
            dialog,
            all,
            checks,
            start,
            cancel,
        });
        // While "All" sets the others, they do not set it back.
        let setting = Rc::new(Cell::new(false));
        let weak = Rc::downgrade(&this);
        let busy = setting.clone();
        let update = move || {
            if let Some(this) = weak.upgrade() {
                // One terminal alone is no MultiExec.
                let ticked = this.ticked().len();
                this.start.set_sensitive(ticked >= 2);
                if !busy.get() {
                    busy.set(true);
                    this.all.set_active(ticked == this.checks.len());
                    this.all
                        .set_inconsistent(ticked > 0 && ticked < this.checks.len());
                    busy.set(false);
                }
            }
        };
        for check in &this.checks {
            let update = update.clone();
            check.connect_toggled(move |_| update());
        }
        let weak = Rc::downgrade(&this);
        let busy = setting;
        let after = update.clone();
        this.all.connect_toggled(move |all| {
            let Some(this) = weak.upgrade() else { return };
            if busy.get() {
                return;
            }
            busy.set(true);
            all.set_inconsistent(false);
            for check in &this.checks {
                check.set_active(all.is_active());
            }
            busy.set(false);
            after();
        });
        update();
        // The dialog keeps its state alive until it is answered or closed.
        let keep = Rc::new(std::cell::RefCell::new(Some(this.clone())));
        let kept = keep.clone();
        this.start.connect_clicked(move |_| {
            if let Some(this) = kept.take() {
                on_start(this.ticked());
                this.dialog.close();
            }
        });
        let weak = Rc::downgrade(&this);
        this.cancel.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.dialog.close();
            }
        });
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
    pub fn tick_all(&self, on: bool) {
        self.all.set_active(on);
    }

    /// The box "All open terminals": ticked, and only partly.
    #[cfg(test)]
    pub fn all_shown(&self) -> (bool, bool) {
        (self.all.is_active(), self.all.is_inconsistent())
    }

    #[cfg(test)]
    pub fn can_start(&self) -> bool {
        self.start.is_sensitive()
    }

    /// "start" or "cancel", as the buttons of the header.
    #[cfg(test)]
    pub fn respond(&self, response: &str) {
        let button = if response == "start" {
            &self.start
        } else {
            &self.cancel
        };
        button.emit_clicked();
        self.dialog.force_close();
    }

    /// What Enter does: nothing, the dialog has no default button.
    #[cfg(test)]
    pub fn default_response(&self) -> Option<String> {
        let start: &gtk::Widget = self.start.upcast_ref();
        let default = self.dialog.default_widget();
        Some(
            if default.as_ref() == Some(start) {
                "start"
            } else {
                "cancel"
            }
            .to_owned(),
        )
    }

    /// The "?" at the top right (GitHub issue 23).
    #[cfg(test)]
    pub fn has_help_button(&self) -> bool {
        crate::help::tests::button_in(&self.dialog).is_some_and(|b| b.icon_name().is_some())
    }
}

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
    /// All its terminals at once, or one tab at a time (GitHub issue 25).
    tiles: gtk::ToggleButton,
}

impl Band {
    pub fn new() -> Self {
        let text = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .wrap(true)
            .build();
        let stop = widgets::button(crate::icons::CANCEL, &gettext("Stop MultiExec"));
        let tiles = gtk::ToggleButton::builder()
            .label(gettext("_All at Once"))
            .use_underline(true)
            .active(true)
            .tooltip_text(gettext(
                "Show the terminals of MultiExec side by side, or one tab at a time",
            ))
            .build();
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.add_css_class("multiexec-band");
        row.append(&gtk::Image::from_icon_name(crate::icons::WARNING));
        row.append(&text);
        row.append(&tiles);
        row.append(&stop);
        let root = gtk::Revealer::builder().child(&row).build();
        Self {
            root,
            text,
            stop,
            tiles,
        }
    }

    /// `f` gets whether the terminals are to be shown all at once.
    pub fn connect_tiles(&self, f: impl Fn(bool) + 'static) {
        self.tiles
            .connect_toggled(move |button| f(button.is_active()));
    }

    /// Whether the band asks for all terminals at once.
    #[cfg(test)]
    pub fn tiles_wanted(&self) -> bool {
        self.tiles.is_active()
    }

    /// Follows a change made elsewhere (a split, the end of the tiles).
    pub fn set_tiles(&self, on: bool) {
        if self.tiles.is_active() != on {
            self.tiles.set_active(on);
        }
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

/// The dialog that asks which terminals take part. A dialog with a header,
/// as the tunnels have, for the "?" at the top right (GitHub issue 23).
pub struct Chooser {
    dialog: adw::Dialog,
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
            checks,
            start,
            cancel,
        });
        let weak = Rc::downgrade(&this);
        let update = move || {
            if let Some(this) = weak.upgrade() {
                // One terminal alone is no MultiExec.
                let enough = this.ticked().len() >= 2;
                this.start.set_sensitive(enough);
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

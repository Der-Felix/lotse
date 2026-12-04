// SPDX-License-Identifier: GPL-3.0-or-later
//! What a terminal tab shows around its terminal: the offer to connect again,
//! the search bar and the note that the output is recorded.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;

use crate::i18n::gettext;
use crate::ssh_config::printable;
use crate::terminal::Terminal;
use crate::terminal_log::Log;
use crate::widgets;

/// How long output is collected before it is written.
const FLUSH: Duration = Duration::from_millis(300);

pub struct TerminalView {
    root: gtk::Box,
    term: Rc<dyn Terminal>,
    banner: adw::Banner,
    search: gtk::Revealer,
    entry: gtk::SearchEntry,
    missing: gtk::Label,
    recording: gtk::Revealer,
    recording_text: gtk::Label,
    multi: gtk::Revealer,
    log: RefCell<Option<Log>>,
    /// A write of the collected output is on its way.
    flush_planned: Cell<bool>,
    on_reconnect: RefCell<Option<Box<dyn Fn()>>>,
}

/// Whether pasting this text needs a question first: with a line break in it,
/// a program may take a part of it as a command at once.
pub fn has_line_break(text: &str) -> bool {
    text.contains(['\n', '\r'])
}

/// The lines of a text as a terminal takes them: a carriage return ends a
/// line as a line feed does.
pub fn paste_lines(text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

impl TerminalView {
    pub fn new(widget: &gtk::Widget, term: Rc<dyn Terminal>) -> Rc<Self> {
        let entry = gtk::SearchEntry::builder()
            .placeholder_text(gettext("Find in the output"))
            .hexpand(true)
            .build();
        let previous = widgets::button(crate::icons::GO_UP, &gettext("Earlier"));
        let next = widgets::button(crate::icons::GO_DOWN, &gettext("Later"));
        let close = widgets::button(crate::icons::CLOSE, &gettext("Close"));
        let missing = gtk::Label::builder()
            .label(gettext("Not found"))
            .visible(false)
            .css_classes(["warning"])
            .build();
        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        bar.add_css_class("terminal-bar");
        for child in [
            entry.upcast_ref::<gtk::Widget>(),
            missing.upcast_ref(),
            previous.upcast_ref(),
            next.upcast_ref(),
            close.upcast_ref(),
        ] {
            bar.append(child);
        }
        let search = gtk::Revealer::builder().child(&bar).build();

        let recording_text = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .build();
        let stop = widgets::button(crate::icons::STOP, &gettext("Stop recording"));
        let note = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        note.add_css_class("terminal-bar");
        note.add_css_class("recording");
        note.append(&gtk::Image::from_icon_name(crate::icons::RECORD));
        note.append(&recording_text);
        note.append(&stop);
        let recording = gtk::Revealer::builder().child(&note).build();

        let multi_note = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        multi_note.add_css_class("terminal-bar");
        multi_note.add_css_class("multi");
        multi_note.append(&gtk::Image::from_icon_name(crate::icons::WARNING));
        let text = gettext("MultiExec: this terminal gets what is typed or pasted in the others");
        multi_note.append(&gtk::Label::builder().label(text).xalign(0.0).build());
        let multi = gtk::Revealer::builder().child(&multi_note).build();

        let banner = adw::Banner::builder()
            .title(gettext("The session has ended."))
            .button_label(gettext("Connect again"))
            .build();
        // The keyboard goes to the terminal when it is given to what the tab
        // shows; a box alone would not take it.
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.set_focusable(true);
        let weak = Rc::downgrade(&term);
        root.connect_has_focus_notify(move |root| {
            if let Some(term) = weak.upgrade().filter(|_| root.has_focus()) {
                term.grab_focus();
            }
        });
        root.append(&multi);
        root.append(&banner);
        root.append(&recording);
        root.append(widget);
        root.append(&search);

        let this = Rc::new(Self {
            root,
            term,
            banner,
            search,
            entry,
            missing,
            recording,
            recording_text,
            multi,
            log: RefCell::default(),
            flush_planned: Cell::new(false),
            on_reconnect: RefCell::default(),
        });
        let weak = Rc::downgrade(&this);
        let find = move |backward: bool| {
            if let Some(this) = weak.upgrade() {
                this.find(backward);
            }
        };
        // While typing, the newest place is shown, as it is the nearest.
        this.entry.connect_search_changed({
            let find = find.clone();
            move |_| find(true)
        });
        this.entry.connect_activate({
            let find = find.clone();
            move |_| find(true)
        });
        previous.connect_clicked({
            let find = find.clone();
            move |_| find(true)
        });
        next.connect_clicked(move |_| find(false));
        let weak = Rc::downgrade(&this);
        let hide = move || {
            if let Some(this) = weak.upgrade() {
                this.hide_search();
            }
        };
        this.entry.connect_stop_search({
            let hide = hide.clone();
            move |_| hide()
        });
        close.connect_clicked(move |_| hide());
        let weak = Rc::downgrade(&this);
        stop.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.stop_recording();
            }
        });
        let weak = Rc::downgrade(&this);
        this.banner.connect_button_clicked(move |_| {
            let Some(this) = weak.upgrade() else { return };
            if let Some(reconnect) = &*this.on_reconnect.borrow() {
                reconnect();
            }
        });
        let weak = Rc::downgrade(&this);
        this.term.connect_activity(Box::new(move || {
            if let Some(this) = weak.upgrade() {
                this.plan_flush();
            }
        }));
        this
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Marks the terminal as one that gets the input of MultiExec.
    pub fn set_multi(&self, multi: bool) {
        self.multi.set_reveal_child(multi);
        if multi {
            self.root.add_css_class("multiexec");
        } else {
            self.root.remove_css_class("multiexec");
        }
    }

    #[cfg(test)]
    pub fn is_multi(&self) -> bool {
        self.multi.reveals_child() && self.root.has_css_class("multiexec")
    }

    /// Offers to start the session again, or takes the offer back.
    pub fn offer_reconnect(&self, offer: bool) {
        self.banner.set_revealed(offer);
    }

    /// `f` runs when the user takes the offer.
    pub fn connect_reconnect(&self, f: impl Fn() + 'static) {
        *self.on_reconnect.borrow_mut() = Some(Box::new(f));
    }

    pub fn show_search(&self) {
        self.search.set_reveal_child(true);
        self.entry.grab_focus();
        self.entry.select_region(0, -1);
    }

    pub fn hide_search(&self) {
        self.search.set_reveal_child(false);
        self.missing.set_visible(false);
        self.term.find("", true);
        self.term.grab_focus();
    }

    fn find(&self, backward: bool) {
        let text = self.entry.text();
        let found = self.term.find(&text, backward);
        self.missing.set_visible(!found && !text.is_empty());
    }

    pub fn is_recording(&self) -> bool {
        self.log.borrow().is_some()
    }

    /// Records from now on. A recording that runs is ended first.
    pub fn start_recording(&self, log: Log) {
        self.stop_recording();
        let text = gettext("Recording the output to {file}");
        let file = printable(&log.path().display().to_string());
        self.recording_text
            .set_label(&text.replace("{file}", &file));
        self.recording.set_reveal_child(true);
        self.term.start_output();
        *self.log.borrow_mut() = Some(log);
    }

    /// Writes what is left and ends the recording.
    pub fn stop_recording(&self) {
        self.end_recording(false);
    }

    /// The same at the end of the program: waits a moment until it is written.
    pub fn finish_recording(&self) {
        self.end_recording(true);
    }

    fn end_recording(&self, wait: bool) {
        // Also after a recording that ended by itself and left its reason.
        self.recording.set_reveal_child(false);
        let Some(log) = self.log.take() else { return };
        if let Some(text) = self.term.take_output(true) {
            let _ = log.write(text);
        }
        if wait {
            log.finish();
        }
    }

    /// The file of the recording that runs.
    #[cfg(test)]
    pub fn recording_file(&self) -> Option<std::path::PathBuf> {
        self.log.borrow().as_ref().map(|log| log.path().to_owned())
    }

    /// Output arrives in bursts: it is written a moment later, all at once.
    fn plan_flush(self: &Rc<Self>) {
        if !self.is_recording() || self.flush_planned.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(FLUSH, move || {
            if let Some(this) = weak.upgrade() {
                this.flush_planned.set(false);
                this.flush();
            }
        });
    }

    fn flush(&self) {
        let written = match (&*self.log.borrow(), self.term.take_output(false)) {
            (Some(log), Some(text)) => log.write(text),
            _ => return,
        };
        if let Err(reason) = written {
            self.log.take();
            self.term.take_output(true);
            let text = gettext("The recording has ended: {reason}");
            self.recording_text
                .set_label(&text.replace("{reason}", &printable(&reason)));
        }
    }

    #[cfg(test)]
    pub fn type_search(&self, text: &str) -> bool {
        self.entry.set_text(text);
        self.find(true);
        !self.missing.is_visible()
    }

    #[cfg(test)]
    pub fn search_shown(&self) -> bool {
        self.search.reveals_child()
    }

    #[cfg(test)]
    pub fn reconnect_offered(&self) -> bool {
        self.banner.is_revealed()
    }

    #[cfg(test)]
    pub fn press_reconnect(&self) {
        self.banner.emit_by_name::<()>("button-clicked", &[]);
    }

    #[cfg(test)]
    pub fn recording_note(&self) -> Option<String> {
        self.recording
            .reveals_child()
            .then(|| self.recording_text.label().to_string())
    }
}

impl Drop for TerminalView {
    fn drop(&mut self) {
        self.stop_recording();
    }
}

/// The name that is proposed for a recording: the tab and the time.
pub fn proposed_name(title: &str, time: &str) -> String {
    numbered_name(title, time, 1)
}

/// The same, with a number behind the time from the second one on, for
/// recordings that start in the same second.
pub fn numbered_name(title: &str, time: &str, number: u32) -> String {
    let plain: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '-'
            }
        })
        .take(60)
        .collect();
    let plain = plain.trim_matches(['-', '.']);
    let plain = if plain.is_empty() { "terminal" } else { plain };
    if number > 1 {
        format!("lotse-{plain}-{time}-{number}.log")
    } else {
        format!("lotse-{plain}-{time}.log")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recordings_of_the_same_second_are_numbered() {
        let time = "20261202-101500";
        assert_eq!(
            numbered_name("Lab switch", time, 1),
            "lotse-Lab-switch-20261202-101500.log"
        );
        assert_eq!(
            numbered_name("Lab switch", time, 2),
            "lotse-Lab-switch-20261202-101500-2.log"
        );
    }

    #[test]
    fn line_breaks_and_names() {
        assert!(!has_line_break("ls -l"));
        for text in ["ls\n", "a\nb", "a\rb", "\n"] {
            assert!(has_line_break(text), "{text:?}");
        }
        assert_eq!(paste_lines("a\rb\r\nc\nd"), ["a", "b", "c", "d"]);
        assert_eq!(paste_lines("ls\n"), ["ls"]);
        assert_eq!(paste_lines("a\n\nb\r"), ["a", "", "b"]);
        assert_eq!(paste_lines("\n"), [""]);
        assert_eq!(
            proposed_name("web1 (2)", "20260102-030405"),
            "lotse-web1--2-20260102-030405.log"
        );
        assert_eq!(proposed_name("../..", "t"), "lotse-terminal-t.log");
        assert_eq!(proposed_name("a/b", "t"), "lotse-a-b-t.log");
    }
}

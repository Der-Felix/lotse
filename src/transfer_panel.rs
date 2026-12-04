// SPDX-License-Identifier: GPL-3.0-or-later
//! The transfers of one SFTP browser: a queue that runs one at a time, with
//! progress, speed and a way to cancel, shown at the bottom of the browser.
//! In a files tab it is a list instead: one row per transfer, with its file,
//! direction, progress, speed and a button that cancels that one.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Instant;

use adw::prelude::*;
use gtk::glib;
use lotse_core::remote::Speed;
use tokio::sync::{mpsc, oneshot};

use crate::i18n::gettext;
use crate::io;
use crate::sftp::{Client, Error};
use crate::transfers::{self, Answer, Event, Request, Summary};

struct Waiting {
    id: u64,
    client: Client,
    request: Request,
    /// Told how it ended; `None` if it was cancelled.
    done: oneshot::Sender<Option<Summary>>,
}

struct Active {
    id: u64,
    /// What the row says while no file has been named yet.
    name: String,
    /// Ends the transfer when asked to.
    stop: tokio::task::AbortHandle,
    upload: bool,
    started: Instant,
    speed: Speed,
}

#[derive(Default)]
struct State {
    /// The number of the next transfer.
    next_id: u64,
    waiting: VecDeque<Waiting>,
    active: Option<Active>,
    /// Bytes per second of the running transfer.
    rate: Option<u64>,
    /// The question that is open, and how to take it back.
    question: Option<(adw::AlertDialog, oneshot::Sender<()>)>,
}

/// Called with whether the transfer was an upload.
type Finished = Box<dyn Fn(bool)>;

struct Inner {
    root: gtk::Box,
    title: gtk::Label,
    percent: gtk::Label,
    bar: gtk::ProgressBar,
    detail: gtk::Label,
    cancel: gtk::Button,
    /// How the last transfer ended.
    result: gtk::Label,
    state: RefCell<State>,
    on_change: RefCell<Vec<Box<dyn Fn()>>>,
    on_finished: RefCell<Vec<Finished>>,
    /// The rows of the list, when it is shown as one.
    list: gtk::ListBox,
    list_mode: std::cell::Cell<bool>,
    /// The widgets of the row of the running transfer.
    active_row: RefCell<Option<ActiveRow>>,
}

/// What changes in the row of the running transfer.
struct ActiveRow {
    name: gtk::Label,
    bar: gtk::ProgressBar,
    speed: gtk::Label,
}

#[derive(Clone)]
pub struct TransferPanel(Rc<Inner>);

impl TransferPanel {
    pub fn new() -> Self {
        let title = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .build();
        let percent = gtk::Label::new(None);
        let cancel = crate::widgets::button(crate::icons::CANCEL, &gettext("Cancel"));
        cancel.set_tooltip_text(Some(&gettext("Cancel the transfers")));
        cancel.add_css_class("flat");
        let head = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        head.append(&title);
        head.append(&percent);
        head.append(&cancel);
        let bar = gtk::ProgressBar::new();
        let detail = gtk::Label::builder()
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["detail"])
            .build();
        // The reason of a failure may be a long text of the server.
        let result = gtk::Label::builder()
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .lines(4)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .css_classes(["detail"])
            .build();
        let root = gtk::Box::new(gtk::Orientation::Vertical, 4);
        root.add_css_class("sftp-transfers");
        root.set_visible(false);
        for child in [
            head.upcast_ref::<gtk::Widget>(),
            bar.upcast_ref(),
            detail.upcast_ref(),
        ] {
            root.append(child);
        }
        root.append(&result);
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["transfer-list"])
            .visible(false)
            .build();
        list.set_placeholder(Some(&crate::widgets::empty_line(
            crate::icons::FOLDER_DOWNLOAD,
            &gettext("No transfers. Use the arrows, drag files or double-click a file."),
        )));
        root.append(&list);
        let this = Self(Rc::new(Inner {
            root,
            title,
            percent,
            bar,
            detail,
            cancel,
            result,
            state: RefCell::default(),
            on_change: RefCell::default(),
            on_finished: RefCell::default(),
            list,
            list_mode: std::cell::Cell::new(false),
            active_row: RefCell::default(),
        }));
        let weak = Rc::downgrade(&this.0);
        this.0.cancel.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                Self(inner).cancel_all();
            }
        });
        this
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.0.root
    }

    /// Called when a transfer starts, moves on or ends.
    pub fn connect_changed(&self, f: impl Fn() + 'static) {
        self.0.on_change.borrow_mut().push(Box::new(f));
    }

    /// Called when a transfer has ended, with whether it was an upload.
    pub fn connect_finished(&self, f: impl Fn(bool) + 'static) {
        self.0.on_finished.borrow_mut().push(Box::new(f));
    }

    /// Adds a transfer to the queue. The answer tells how it ended, and is
    /// `None` if it was cancelled before its end.
    pub fn add(&self, client: Client, request: Request) -> oneshot::Receiver<Option<Summary>> {
        let (done, answer) = oneshot::channel();
        let id = {
            let mut state = self.0.state.borrow_mut();
            state.next_id += 1;
            state.next_id
        };
        let waiting = Waiting {
            id,
            client,
            request,
            done,
        };
        self.0.state.borrow_mut().waiting.push_back(waiting);
        self.next();
        self.show_queue();
        answer
    }

    /// Shows the transfers as a list with a row each, for a files tab. The
    /// panel stays visible then; whoever holds it decides when it is shown.
    pub fn set_list(&self, list: bool) {
        self.0.list_mode.set(list);
        let running = self.0.state.borrow().active.is_some();
        if let Some(head) = self.0.title.parent() {
            head.set_visible(!list);
        }
        self.0.bar.set_visible(!list && running);
        self.0.detail.set_visible(!list);
        self.0.list.set_visible(list);
        self.0.root.set_visible(list || running);
        self.show_list();
    }

    /// How many transfers run or wait.
    pub fn count(&self) -> usize {
        let state = self.0.state.borrow();
        state.waiting.len() + usize::from(state.active.is_some())
    }

    /// Ends one transfer: the running one, or one that waits.
    fn cancel(&self, id: u64) {
        let mut state = self.0.state.borrow_mut();
        match &state.active {
            Some(active) if active.id == id => active.stop.abort(),
            _ => {
                // Dropping it tells whoever waits.
                state.waiting.retain(|w| w.id != id);
                drop(state);
                self.show_list();
                self.changed();
            }
        }
    }

    /// Builds the rows again: the running transfer first, then those that
    /// wait in their order.
    fn show_list(&self) {
        if !self.0.list_mode.get() {
            return;
        }
        while let Some(row) = self.0.list.row_at_index(0) {
            self.0.list.remove(&row);
        }
        let state = self.0.state.borrow();
        let mut rows = Vec::new();
        if let Some(active) = &state.active {
            rows.push((active.id, active.upload, active.name.clone(), true));
        }
        for waiting in &state.waiting {
            let upload = matches!(
                waiting.request,
                Request::Upload { .. } | Request::WriteBack { .. }
            );
            rows.push((waiting.id, upload, request_name(&waiting.request), false));
        }
        drop(state);
        *self.0.active_row.borrow_mut() = None;
        for (id, upload, name, running) in rows {
            let (row, parts) = self.transfer_row(id, upload, &name, running);
            self.0.list.append(&row);
            if running {
                *self.0.active_row.borrow_mut() = Some(parts);
            }
        }
    }

    /// File, direction, progress, speed and a cancel button.
    fn transfer_row(
        &self,
        id: u64,
        upload: bool,
        name: &str,
        running: bool,
    ) -> (gtk::Box, ActiveRow) {
        let (icon, way) = if upload {
            (crate::icons::SEND, gettext("Upload"))
        } else {
            (crate::icons::FOLDER_DOWNLOAD, gettext("Download"))
        };
        let direction = crate::widgets::icon_label(icon, &way);
        direction.add_css_class("direction");
        let file = gtk::Label::builder()
            .label(name)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .build();
        let bar = gtk::ProgressBar::builder()
            .valign(gtk::Align::Center)
            .width_request(90)
            .build();
        let speed = gtk::Label::builder()
            .label(if running {
                String::new()
            } else {
                gettext("Waiting")
            })
            .width_chars(10)
            .xalign(1.0)
            .css_classes(["detail"])
            .build();
        bar.set_visible(running);
        let cancel = gtk::Button::builder()
            .icon_name(crate::icons::CANCEL)
            .tooltip_text(gettext("Cancel this transfer"))
            .css_classes(["flat"])
            .build();
        let weak = Rc::downgrade(&self.0);
        cancel.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                Self(inner).cancel(id);
            }
        });
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.add_css_class("transfer-row");
        row.append(&direction);
        row.append(&file);
        row.append(&bar);
        row.append(&speed);
        row.append(&cancel);
        (
            row,
            ActiveRow {
                name: file,
                bar,
                speed,
            },
        )
    }

    /// Ends the running transfer and forgets those that wait.
    pub fn cancel_all(&self) {
        let mut state = self.0.state.borrow_mut();
        // Dropping them tells whoever waits.
        state.waiting.clear();
        if let Some(active) = &state.active {
            active.stop.abort();
        }
        drop(state);
        self.show_list();
        let mut state = self.0.state.borrow_mut();
        // Nobody is left to hear the answer.
        let question = state.question.take();
        drop(state);
        if let Some((dialog, dismiss)) = question {
            // The dialog alone would leave the one who asked waiting.
            let _ = dismiss.send(());
            dialog.force_close();
        }
    }

    /// For the status bar: how many transfers there are, and how fast.
    pub fn status(&self) -> Option<String> {
        let state = self.0.state.borrow();
        state.active.as_ref()?;
        let count = 1 + state.waiting.len();
        let mut text = gettext("Transfers: {count}").replace("{count}", &count.to_string());
        if let Some(rate) = state.rate {
            text.push_str(" · ");
            text.push_str(&speed_text(rate));
        }
        Some(text)
    }

    fn changed(&self) {
        for f in &*self.0.on_change.borrow() {
            f();
        }
    }

    fn show_queue(&self) {
        let state = self.0.state.borrow();
        let waiting = state.waiting.len();
        let text = if waiting > 0 {
            gettext("Waiting: {count}").replace("{count}", &waiting.to_string())
        } else {
            String::new()
        };
        if state.active.is_some() && self.0.detail.label().is_empty() {
            self.0.detail.set_label(&text);
        }
        drop(state);
        self.show_list();
        self.changed();
    }

    /// Starts the next transfer if none is running.
    fn next(&self) {
        let mut state = self.0.state.borrow_mut();
        if state.active.is_some() {
            return;
        }
        let Some(Waiting {
            id,
            client,
            request,
            done,
        }) = state.waiting.pop_front()
        else {
            return;
        };
        let upload = matches!(request, Request::Upload { .. } | Request::WriteBack { .. });
        let name = request_name(&request);
        let (events, mut inbox) = mpsc::unbounded_channel();
        let Some(work) = io::start(transfers::run(client, request, events)) else {
            return;
        };
        state.active = Some(Active {
            id,
            name,
            stop: work.abort_handle(),
            upload,
            started: Instant::now(),
            speed: Speed::default(),
        });
        state.rate = None;
        drop(state);
        self.0.root.set_visible(true);
        self.0.result.set_visible(false);
        self.0.cancel.set_visible(true);
        self.0.bar.set_visible(!self.0.list_mode.get());
        self.show_list();
        self.0.bar.set_fraction(0.0);
        self.0.percent.set_label("");
        self.0.detail.set_label("");
        self.0.title.set_label(&if upload {
            gettext("Uploading")
        } else {
            gettext("Downloading")
        });
        let weak = Rc::downgrade(&self.0);
        glib::spawn_future_local(async move {
            // Hidden files that stay on the server, also after a cancel.
            let mut left = Vec::new();
            // Ends when the transfer has ended or was cancelled, and what it
            // left to do after a cancel is done.
            while let Some(event) = inbox.recv().await {
                let Some(inner) = weak.upgrade() else {
                    // Nobody is left to ask or to show anything: stop it.
                    work.abort();
                    return;
                };
                let this = Self(inner);
                match event {
                    Event::Progress { name, bytes, total } => {
                        this.show_progress(&name, bytes, total)
                    }
                    Event::Ask { name, reply } => {
                        let answer = this.ask(&name).await;
                        let _ = reply.send(answer);
                    }
                    Event::AskDirect { name, why, reply } => {
                        let answer = this.ask_direct(&name, why).await;
                        let _ = reply.send(answer);
                    }
                    Event::LeftBehind { name } => left.push(name),
                }
            }
            let summary = match work.await {
                Ok(summary) => Some(summary),
                // Not a cancel: something went wrong in this program.
                Err(error) if error.is_panic() => Some(Summary {
                    failed: 1,
                    first_error: Some(Error::Local(gettext("The transfer ended unexpectedly."))),
                    ..Summary::default()
                }),
                Err(_) => None,
            };
            let Some(inner) = weak.upgrade() else { return };
            let this = Self(inner);
            this.0.state.borrow_mut().active = None;
            this.show_result(summary.as_ref(), upload);
            if !left.is_empty() {
                let text = gettext("Not removed from the server: {names}")
                    .replace("{names}", &left.join(", "));
                let shown = format!("{} {text}", this.0.result.label());
                this.0.result.set_label(&shown);
            }
            this.show_list();
            let _ = done.send(summary);
            for f in &*this.0.on_finished.borrow() {
                f(upload);
            }
            this.next();
            this.changed();
        });
    }

    fn show_progress(&self, name: &str, bytes: u64, total: u64) {
        let mut state = self.0.state.borrow_mut();
        let waiting = state.waiting.len();
        let Some(active) = &mut state.active else {
            return;
        };
        active.speed.note(active.started.elapsed(), bytes);
        let rate = active.speed.per_second();
        let pattern = if active.upload {
            gettext("Uploading: {name}")
        } else {
            gettext("Downloading: {name}")
        };
        state.rate = rate;
        drop(state);
        self.0.title.set_label(&pattern.replace("{name}", name));
        let fraction = if total > 0 {
            bytes as f64 / total as f64
        } else {
            0.0
        };
        self.0.bar.set_fraction(fraction.clamp(0.0, 1.0));
        self.0
            .percent
            .set_label(&format!("{} %", (fraction * 100.0) as u32));
        let mut parts = vec![
            gettext("{done} of {total}")
                .replace("{done}", &glib::format_size(bytes))
                .replace("{total}", &glib::format_size(total)),
        ];
        if let Some(rate) = rate {
            parts.push(speed_text(rate));
        }
        if waiting > 0 {
            parts.push(gettext("Waiting: {count}").replace("{count}", &waiting.to_string()));
        }
        self.0.detail.set_label(&parts.join(" · "));
        if let Some(row) = &*self.0.active_row.borrow() {
            row.name.set_label(name);
            row.bar.set_fraction(fraction.clamp(0.0, 1.0));
            row.speed
                .set_label(&rate.map(speed_text).unwrap_or_default());
        }
        self.changed();
    }

    fn show_result(&self, summary: Option<&Summary>, upload: bool) {
        let text = match summary {
            None => gettext("Transfer cancelled."),
            Some(summary) => result_text(summary, upload),
        };
        self.0.result.set_label(&text);
        self.0.result.set_visible(true);
        let running = self.0.state.borrow().active.is_some();
        self.0.bar.set_visible(running && !self.0.list_mode.get());
        self.0.cancel.set_visible(running);
        self.0.percent.set_label("");
        self.0.detail.set_label("");
        self.0.title.set_label(&if upload {
            gettext("Upload")
        } else {
            gettext("Download")
        });
    }

    /// Asks whether a file that exists may be replaced. Without a window nothing
    /// is replaced.
    async fn ask(&self, name: &str) -> Answer {
        if self.0.root.root().is_none() {
            return Answer::Cancel;
        }
        let heading = gettext("Replace the file?");
        let body = gettext("“{name}” exists already.").replace("{name}", name);
        // Plain text: the name comes from the server.
        let dialog = adw::AlertDialog::new(Some(&heading), Some(&body));
        dialog.add_responses(&[
            ("cancel", &gettext("Cancel transfer")),
            ("skip", &gettext("Keep")),
            ("overwrite", &gettext("Replace")),
        ]);
        dialog.set_response_appearance("overwrite", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("skip"));
        dialog.set_close_response("cancel");
        let all = gtk::CheckButton::with_label(&gettext("Do the same for all other files"));
        dialog.set_extra_child(Some(&all));
        let (dismiss, dismissed) = oneshot::channel();
        self.0.state.borrow_mut().question = Some((dialog.clone(), dismiss));
        // Not `choose`: it cannot be given up while the dialog is open.
        let (respond, responded) = oneshot::channel();
        let respond = RefCell::new(Some(respond));
        dialog.connect_response(None, move |_, response| {
            if let Some(respond) = respond.take() {
                let _ = respond.send(response.to_owned());
            }
        });
        dialog.present(Some(&self.0.root));
        let response = tokio::select! {
            response = responded => response.unwrap_or_default(),
            _ = dismissed => return Answer::Cancel,
        };
        self.0.state.borrow_mut().question = None;
        match (response.as_str(), all.is_active()) {
            ("overwrite", false) => Answer::Overwrite,
            ("overwrite", true) => Answer::OverwriteAll,
            ("skip", false) => Answer::Skip,
            ("skip", true) => Answer::SkipAll,
            _ => Answer::Cancel,
        }
    }
}

impl TransferPanel {
    /// Asks whether a file of the server may be overwritten in place, since
    /// it cannot be replaced through a temporary file. Without a window it
    /// is not.
    async fn ask_direct(&self, name: &str, why: transfers::Why) -> bool {
        if self.0.root.root().is_none() {
            return false;
        }
        let heading = gettext("Overwrite in place?");
        let why = match why {
            transfers::Why::Link => gettext("“{name}” on the server is a symbolic link."),
            transfers::Why::NoNewFile => {
                gettext("The folder of “{name}” on the server takes no new file.")
            }
            transfers::Why::NoReplace => gettext(
                "The folder of “{name}” on the server does not let another file take its place.",
            ),
        };
        let body = format!(
            "{} {}",
            why.replace("{name}", name),
            gettext(
                "Lotse can only write into the file itself. If the transfer breaks off, the file on the server stays incomplete and its old content is lost."
            )
        );
        let dialog = adw::AlertDialog::new(Some(&heading), Some(&body));
        dialog.add_responses(&[
            ("keep", &gettext("Keep")),
            ("direct", &gettext("Overwrite")),
        ]);
        dialog.set_response_appearance("direct", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("keep"));
        dialog.set_close_response("keep");
        let (dismiss, dismissed) = oneshot::channel();
        self.0.state.borrow_mut().question = Some((dialog.clone(), dismiss));
        let (respond, responded) = oneshot::channel();
        let respond = RefCell::new(Some(respond));
        dialog.connect_response(None, move |_, response| {
            if let Some(respond) = respond.take() {
                let _ = respond.send(response.to_owned());
            }
        });
        dialog.present(Some(&self.0.root));
        let response = tokio::select! {
            response = responded => response.unwrap_or_default(),
            _ = dismissed => return false,
        };
        self.0.state.borrow_mut().question = None;
        response == "direct"
    }
}

/// The file of a transfer for its row: the first name, and how many more.
fn request_name(request: &Request) -> String {
    let names: Vec<String> = match request {
        Request::WriteBack { name, .. } => vec![lotse_core::remote::display(name)],
        Request::Upload { files, .. } => files
            .iter()
            .map(|path| {
                let name = path.file_name().unwrap_or(path.as_os_str());
                lotse_core::remote::display(name.as_encoded_bytes())
            })
            .collect(),
        Request::Download { items, .. } => items
            .iter()
            .map(|item| lotse_core::remote::display(&item.name))
            .collect(),
    };
    match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        n => gettext("{name} and {count} more")
            .replace("{name}", &names[0])
            .replace("{count}", &(n - 1).to_string()),
    }
}

fn speed_text(rate: u64) -> String {
    gettext("{size}/s").replace("{size}", &glib::format_size(rate))
}

/// What the user reads when a transfer has ended.
fn result_text(summary: &Summary, upload: bool) -> String {
    let count = |pattern: String, count: u64| pattern.replace("{count}", &count.to_string());
    let mut parts = vec![if summary.cancelled {
        gettext("Transfer cancelled.")
    } else if upload {
        count(gettext("Uploaded files: {count}."), summary.files)
    } else {
        count(gettext("Downloaded files: {count}."), summary.files)
    }];
    if summary.kept > 0 {
        parts.push(count(gettext("Kept as they were: {count}."), summary.kept));
    }
    if summary.skipped_links > 0 {
        let text = gettext("Links and special files left out: {count}.");
        parts.push(count(text, summary.skipped_links));
    }
    if summary.skipped_names > 0 {
        let text = gettext("Left out because of their names: {count}.");
        parts.push(count(text, summary.skipped_names));
    }
    if summary.failed > 0 {
        parts.push(count(gettext("Failed: {count}."), summary.failed));
    }
    if let Some(error) = &summary.first_error {
        parts.push(error.message());
    }
    parts.extend(summary.notes.iter().cloned());
    parts.join(" ")
}

#[cfg(test)]
pub mod tests {
    use super::*;

    impl TransferPanel {
        pub fn is_running(&self) -> bool {
            self.0.state.borrow().active.is_some()
        }

        pub fn waiting(&self) -> usize {
            self.0.state.borrow().waiting.len()
        }

        pub fn result(&self) -> Option<String> {
            self.0
                .result
                .is_visible()
                .then(|| self.0.result.label().to_string())
        }

        pub fn progress(&self) -> (String, f64, String) {
            (
                self.0.title.label().into(),
                self.0.bar.fraction(),
                self.0.detail.label().into(),
            )
        }

        pub fn has_question(&self) -> bool {
            self.0.state.borrow().question.is_some()
        }

        /// The question that is open, with its "for all" box.
        pub fn question(&self) -> Option<(adw::AlertDialog, gtk::CheckButton)> {
            let dialog = self.0.state.borrow().question.as_ref()?.0.clone();
            let all = dialog.extra_child().and_downcast::<gtk::CheckButton>()?;
            Some((dialog, all))
        }

        /// The question that is open, whichever it is.
        pub fn open_dialog(&self) -> Option<adw::AlertDialog> {
            Some(self.0.state.borrow().question.as_ref()?.0.clone())
        }

        pub fn press_cancel(&self) {
            self.0.cancel.emit_clicked();
        }

        /// The texts of each row of the list.
        pub fn rows(&self) -> Vec<String> {
            let mut rows = Vec::new();
            let mut index = 0;
            while let Some(row) = self.0.list.row_at_index(index) {
                let mut texts = Vec::new();
                collect_texts(row.upcast_ref(), &mut texts);
                rows.push(texts.join(" | "));
                index += 1;
            }
            rows
        }

        /// Presses the cancel button of a row.
        pub fn press_cancel_row(&self, index: i32) {
            let row = self.0.list.row_at_index(index).expect("row");
            let mut child = row.child().and_then(|c| c.last_child());
            while let Some(widget) = child {
                if let Some(button) = widget.downcast_ref::<gtk::Button>() {
                    button.emit_clicked();
                    return;
                }
                child = widget.prev_sibling();
            }
            panic!("no cancel button");
        }
    }

    fn collect_texts(widget: &gtk::Widget, texts: &mut Vec<String>) {
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            texts.push(label.label().to_string());
        }
        let mut child = widget.first_child();
        while let Some(c) = child {
            collect_texts(&c, texts);
            child = c.next_sibling();
        }
    }

    #[test]
    fn results_name_what_was_left_out_and_why() {
        let summary = Summary {
            files: 3,
            bytes: 10,
            skipped_links: 2,
            skipped_names: 1,
            kept: 4,
            failed: 5,
            first_error: Some(Error::Denied),
            cancelled: false,
            notes: vec!["The permissions of “a” could not be kept.".to_owned()],
        };
        let text = result_text(&summary, false);
        assert!(text.ends_with("could not be kept."), "{text}");
        for part in [
            "Downloaded files: 3.",
            ": 2.",
            ": 1.",
            ": 4.",
            "Failed: 5.",
            "Permission denied.",
        ] {
            assert!(text.contains(part), "{text}");
        }
        assert_eq!(result_text(&Summary::default(), true), "Uploaded files: 0.");
        let cancelled = Summary {
            cancelled: true,
            ..Summary::default()
        };
        assert_eq!(result_text(&cancelled, true), "Transfer cancelled.");
    }
}

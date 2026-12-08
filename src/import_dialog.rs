// SPDX-License-Identifier: GPL-3.0-or-later
//! The preview of an import: one row for each session of the file, with a
//! check box, its name, type, host, folder and notes; a name that is taken
//! gets a choice to skip (the default), rename or replace it. Lines that
//! were left out are named below the list. Importing writes in the
//! background and ends with a report.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::i18n::gettext;
use crate::new_session::include_question;
use crate::platform::paths;
use crate::store::{Include, Kind};
use crate::tabstrip::{Kind as TabKind, kind_name};
use lotse_core::import::{self, Candidate, Choice, Parsed, Report};

/// One session of the file in the list.
struct Row {
    candidate: Candidate,
    check: gtk::CheckButton,
    /// Only where the name is taken.
    choice: Option<gtk::DropDown>,
}

pub struct ImportDialog {
    dialog: adw::Dialog,
    parsed: Parsed,
    rows: Vec<Row>,
    import: gtk::Button,
    cancel: gtk::Button,
    /// Everything but the header bar.
    content: gtk::Widget,
    /// The report, once it is shown.
    report: RefCell<Option<adw::AlertDialog>>,
    /// The question about the Include line, while it is asked.
    question: RefCell<Option<adw::AlertDialog>>,
    on_done: Box<dyn Fn(&Report)>,
}

pub fn tab_kind(kind: Kind) -> TabKind {
    match kind {
        Kind::Ssh => TabKind::Ssh,
        Kind::Rdp => TabKind::Rdp,
        Kind::Telnet => TabKind::Telnet,
        Kind::Serial => TabKind::Serial,
        Kind::Sftp => TabKind::Sftp,
        Kind::Ftp => TabKind::Ftp,
        Kind::Ftps => TabKind::Ftps,
        Kind::Vnc => TabKind::Vnc,
    }
}

const CHOICES: [Choice; 3] = [Choice::Skip, Choice::Rename, Choice::Replace];

/// Where the sessions come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    MobaXterm,
    /// A file that Lotse exported.
    Lotse,
}

impl Source {
    pub fn title(self) -> String {
        match self {
            Self::MobaXterm => gettext("Import from MobaXterm"),
            Self::Lotse => gettext("Import Sessions"),
        }
    }
}

/// Larger files are not read.
const MAX_FILE: u64 = 16 * 1024 * 1024;

/// Reads and parses the file. Blocking.
pub fn read(path: &std::path::Path, source: Source) -> Result<Parsed, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(gettext("The file is too large."));
    }
    // A page of HTML is told by what it holds, whichever import was chosen
    // (decision 294).
    if lotse_core::mobaxterm::is_html(&bytes) {
        return lotse_core::exchange::parse_page(&bytes);
    }
    match source {
        Source::MobaXterm => Ok(lotse_core::mobaxterm::parse(&bytes)),
        Source::Lotse => {
            let text = String::from_utf8(bytes).map_err(|_| gettext("The file is not UTF-8."))?;
            lotse_core::exchange::parse(&text)
        }
    }
}

impl ImportDialog {
    /// `conflicts` says for each session whether its name is taken.
    pub fn new(
        title: &str,
        parsed: Parsed,
        conflicts: &[bool],
        on_done: impl Fn(&Report) + 'static,
    ) -> Rc<Self> {
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        // The rows stay in the order of the file, as `chosen` and the folders
        // of the import count them; the list shows those whose name is
        // taken first, as they ask for a choice (GitHub issue 8).
        let mut rows = Vec::new();
        let mut later = Vec::new();
        for (candidate, conflict) in parsed.sessions.iter().zip(conflicts) {
            let (row, check, choice) = row_of(candidate, *conflict);
            if *conflict {
                list.append(&row);
            } else {
                later.push(row);
            }
            rows.push(Row {
                candidate: candidate.clone(),
                check,
                choice,
            });
        }
        for row in &later {
            list.append(row);
        }
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        content.add_css_class("import");
        content.append(&crate::help::intro(&gettext(
            "Choose the sessions to take over into the session tree. The file is only read, never changed.",
        )));
        let summary = gtk::Label::builder()
            .label(summary(&parsed))
            .xalign(0.0)
            .wrap(true)
            .build();
        content.append(&summary);
        if parsed.sessions.is_empty() {
            content.append(&crate::widgets::empty_state(
                crate::icons::FOLDER_OPEN,
                &gettext("The file holds no session that can be imported."),
            ));
        } else {
            content.append(&list);
        }
        if !parsed.skipped.is_empty() || !parsed.notes.is_empty() {
            let lines = gtk::Label::builder()
                .label(remarks(&parsed))
                .xalign(0.0)
                .wrap(true)
                .selectable(true)
                .css_classes(["dim-label"])
                .build();
            let expander = gtk::Expander::builder()
                .label(gettext("Lines that were left out or changed"))
                .child(&lines)
                .expanded(true)
                .build();
            content.append(&expander);
        }
        let scrolled = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(
                &adw::Clamp::builder()
                    .maximum_size(720)
                    .child(&content)
                    .build(),
            )
            .build();
        let cancel = gtk::Button::with_mnemonic(&gettext("_Cancel"));
        let import = gtk::Button::with_mnemonic(&gettext("_Import"));
        import.add_css_class("suggested-action");
        let header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .build();
        header.pack_start(&cancel);
        header.pack_end(&import);
        header.pack_end(&crate::help::button(crate::help::IMPORT));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&scrolled));
        let dialog = adw::Dialog::builder()
            .title(title)
            .content_width(720)
            .content_height(560)
            .child(&view)
            .build();
        crate::widgets::close_beside_unchanged(&dialog, String::new);
        let this = Rc::new(Self {
            dialog,
            parsed,
            rows,
            import,
            cancel: cancel.clone(),
            content: scrolled.clone().upcast(),
            report: RefCell::default(),
            question: RefCell::default(),
            on_done: Box::new(on_done),
        });
        let weak = Rc::downgrade(&this);
        cancel.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.dialog.close();
            }
        });
        let weak = Rc::downgrade(&this);
        this.import.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.start();
            }
        });
        for row in &this.rows {
            let weak = Rc::downgrade(&this);
            row.check.connect_toggled(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.check();
                }
            });
        }
        this.check();
        // Kept while it is shown; the window holds it only weakly.
        let kept = RefCell::new(Some(this.clone()));
        this.dialog.connect_closed(move |_| {
            kept.take();
        });
        this
    }

    pub fn present(&self, parent: &impl IsA<gtk::Widget>) {
        self.dialog.present(Some(parent));
    }

    /// Something must be chosen.
    fn check(&self) {
        let any = self.rows.iter().any(|row| row.check.is_active());
        self.import.set_sensitive(any);
    }

    fn picks(&self) -> Vec<(Candidate, Choice)> {
        self.rows
            .iter()
            .filter(|row| row.check.is_active())
            .map(|row| {
                let index = row.choice.as_ref().map_or(0, |c| c.selected() as usize);
                let choice = CHOICES.get(index).copied().unwrap_or_default();
                (row.candidate.clone(), choice)
            })
            .collect()
    }

    /// Nothing can be changed or closed while the import runs.
    fn set_busy(&self, busy: bool) {
        self.content.set_sensitive(!busy);
        self.cancel.set_sensitive(!busy);
        self.dialog.set_can_close(!busy);
        if busy {
            self.import.set_sensitive(false);
        } else {
            self.check();
        }
    }

    /// Asks for the Include line where SSH sessions need it, then writes.
    fn start(self: &Rc<Self>) {
        self.set_busy(true);
        let picks = self.picks();
        let chosen: Vec<bool> = self.rows.iter().map(|row| row.check.is_active()).collect();
        let this = self.clone();
        glib::spawn_future_local(async move {
            let sessions: Vec<_> = picks.iter().map(|(c, _)| c.session.clone()).collect();
            let home = paths().home();
            let needed = gio::spawn_blocking(move || import::include_needed(&home, &sessions))
                .await
                .unwrap_or_else(|_| Err(gettext("internal error")));
            match needed {
                Ok(None) => this.write(picks, &chosen, None),
                Ok(Some(include)) => {
                    let question = include_question(&include);
                    let ask = this.clone();
                    let held = RefCell::new(Some((picks, chosen, include)));
                    question.connect_response(None, move |_, response| {
                        ask.question.take();
                        let Some((picks, chosen, include)) = held.take() else {
                            return;
                        };
                        if response == "add" {
                            ask.write(picks, &chosen, Some(include));
                        } else {
                            ask.set_busy(false);
                        }
                    });
                    this.question.replace(Some(question.clone()));
                    question.present(Some(&this.dialog));
                }
                Err(reason) => {
                    this.set_busy(false);
                    this.show_report(&Report::default(), Some(&reason));
                }
            }
        });
    }

    fn write(
        self: &Rc<Self>,
        picks: Vec<(Candidate, Choice)>,
        chosen: &[bool],
        include: Option<Include>,
    ) {
        let this = self.clone();
        let folders = import::folders_for(&self.parsed, chosen);
        glib::spawn_future_local(async move {
            let (home, config_dir) = (paths().home(), paths().config());
            let report = gio::spawn_blocking(move || {
                import::apply(&home, &config_dir, &picks, &folders, include.as_ref())
            })
            .await
            .unwrap_or_default();
            (this.on_done)(&report);
            this.dialog.set_can_close(true);
            this.show_report(&report, None);
        });
    }

    fn show_report(self: &Rc<Self>, report: &Report, failed: Option<&str>) {
        let body = match failed {
            Some(reason) => reason.to_owned(),
            None => report_text(report, &self.parsed),
        };
        let alert = crate::widgets::report_dialog(&gettext("Import Finished"), &body);
        let this = self.clone();
        alert.connect_response(None, move |_, _| {
            if this.report.take().is_none() {
                return;
            }
            // After the report itself has gone.
            let this = this.clone();
            glib::idle_add_local_once(move || {
                // Unless its window went in the meantime.
                if this.dialog.root().is_some() {
                    this.dialog.close();
                }
            });
        });
        self.report.replace(Some(alert.clone()));
        alert.present(Some(&self.dialog));
    }
}

/// The row of a session: check box, texts and, where the name is taken,
/// the choice.
fn row_of(
    candidate: &Candidate,
    conflict: bool,
) -> (gtk::ListBoxRow, gtk::CheckButton, Option<gtk::DropDown>) {
    let session = &candidate.session;
    let check = gtk::CheckButton::builder()
        .active(true)
        .valign(gtk::Align::Center)
        .build();
    let name = gtk::Label::builder()
        .label(&session.name)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["entry-name"])
        .build();
    let place = match session.kind {
        Kind::Serial => session.serial.device.clone(),
        _ if session.port.is_empty() => session.host.clone(),
        _ => format!("{}:{}", session.host, session.port),
    };
    let folder = if session.folder.is_empty() {
        gettext("top level")
    } else {
        session.folder.clone()
    };
    let detail = format!("{} · {place} · {folder}", kind_name(tab_kind(session.kind)));
    let detail = gtk::Label::builder()
        .label(&detail)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["dim-label"])
        .build();
    let texts = gtk::Box::new(gtk::Orientation::Vertical, 2);
    texts.set_hexpand(true);
    texts.append(&name);
    texts.append(&detail);
    if !candidate.notes.is_empty() {
        let notes = gtk::Label::builder()
            .label(candidate.notes.join("\n"))
            .xalign(0.0)
            .wrap(true)
            .css_classes(["caption"])
            .build();
        texts.append(&notes);
    }
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    line.set_margin_top(6);
    line.set_margin_bottom(6);
    line.set_margin_start(12);
    line.set_margin_end(12);
    line.append(&check);
    line.append(&texts);
    let choice = conflict.then(|| {
        let names = [gettext("Skip"), gettext("Rename"), gettext("Replace")];
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let choice = gtk::DropDown::from_strings(&names);
        choice.set_valign(gtk::Align::Center);
        choice.set_tooltip_text(Some(&gettext("A session of this name exists already.")));
        let taken = gtk::Label::builder()
            .label(gettext("Name taken"))
            .css_classes(["warning", "caption"])
            .valign(gtk::Align::Center)
            .build();
        line.append(&taken);
        line.append(&choice);
        choice
    });
    let row = gtk::ListBoxRow::builder()
        .activatable(false)
        .child(&line)
        .build();
    (row, check, choice)
}

fn summary(parsed: &Parsed) -> String {
    let text =
        gettext("Sessions in the file: {count}. Passwords, keys and host keys are never imported.");
    text.replace("{count}", &parsed.sessions.len().to_string())
}

/// Left out and changed lines, with their numbers.
fn remarks(parsed: &Parsed) -> String {
    let line = gettext("Line {line}: {text}");
    let mut all: Vec<_> = parsed.skipped.iter().chain(&parsed.notes).collect();
    all.sort_by_key(|remark| remark.line);
    all.iter()
        .map(|remark| {
            line.replace("{line}", &remark.line.to_string())
                .replace("{text}", &remark.text)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn report_text(report: &Report, parsed: &Parsed) -> String {
    let mut parts = Vec::new();
    let count = |text: &str, n: usize| text.replace("{count}", &n.to_string());
    parts.push(count(&gettext("Imported: {count}"), report.written.len()));
    for (old, new) in &report.renamed {
        let text = gettext("Renamed: {old} to {new}");
        parts.push(text.replace("{old}", old).replace("{new}", new));
    }
    for name in &report.replaced {
        parts.push(gettext("Replaced: {name}").replace("{name}", name));
    }
    for (name, reason) in &report.skipped {
        let text = gettext("Not imported: {name}: {reason}");
        parts.push(text.replace("{name}", name).replace("{reason}", reason));
    }
    for (name, note) in &report.notes {
        parts.push(format!("{name}: {note}"));
    }
    for folder in &report.folders {
        parts.push(gettext("Folder created: {folder}").replace("{folder}", folder));
    }
    if let Some(backup) = &report.backup {
        let text = gettext("~/.ssh/config was extended. Backup: {file}");
        parts.push(text.replace("{file}", &backup.display().to_string()));
    }
    if !parsed.skipped.is_empty() || !parsed.notes.is_empty() {
        parts.push(remarks(parsed));
    }
    parts.join("\n")
}

#[cfg(test)]
impl ImportDialog {
    /// Name, detail line and notes of each row, whether it is checked and
    /// whether its name is taken.
    pub fn shown(&self) -> Vec<(String, bool, bool)> {
        self.rows
            .iter()
            .map(|row| {
                (
                    row.candidate.session.name.clone(),
                    row.check.is_active(),
                    row.choice.is_some(),
                )
            })
            .collect()
    }

    /// The names of the rows in the order the list shows them.
    pub fn listed(&self) -> Vec<String> {
        let mut rows: Vec<(i32, String)> = self
            .rows
            .iter()
            .map(|row| {
                let shown = row.check.ancestor(gtk::ListBoxRow::static_type());
                let index = shown
                    .and_downcast::<gtk::ListBoxRow>()
                    .map_or(-1, |r| r.index());
                (index, row.candidate.session.name.clone())
            })
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, name)| name).collect()
    }

    pub fn set_checked(&self, name: &str, on: bool) {
        let row = self
            .rows
            .iter()
            .find(|r| r.candidate.session.name == name)
            .expect("row");
        row.check.set_active(on);
    }

    pub fn choose(&self, name: &str, choice: Choice) {
        let row = self
            .rows
            .iter()
            .find(|r| r.candidate.session.name == name)
            .expect("row");
        let index = CHOICES.iter().position(|c| *c == choice).expect("choice");
        row.choice
            .as_ref()
            .expect("conflict")
            .set_selected(index as u32);
    }

    pub fn can_import(&self) -> bool {
        self.import.is_sensitive()
    }

    pub fn press_import(&self) {
        self.import.emit_clicked();
    }

    pub fn report(&self) -> Option<String> {
        self.report
            .borrow()
            .as_ref()
            .and_then(crate::widgets::report_of)
    }

    pub fn close_report(&self) {
        let report = self.report.borrow().clone();
        if let Some(report) = report {
            report.emit_by_name::<()>("response", &[&"close"]);
            report.force_close();
        }
    }

    pub fn close(&self) {
        self.dialog.force_close();
    }

    /// Answers the question about the Include line: "add" or "cancel".
    pub fn answer(&self, response: &str) -> bool {
        let Some(question) = self.question.borrow().clone() else {
            return false;
        };
        question.emit_by_name::<()>("response", &[&response]);
        question.force_close();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::NewSession;

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn taken_names_come_first_and_the_report_can_be_copied() {
        adw::init().expect("display");
        let candidate = |name: &str| Candidate {
            session: NewSession {
                name: name.into(),
                host: "192.0.2.1".into(),
                ..NewSession::default()
            },
            ..Candidate::default()
        };
        let parsed = Parsed {
            sessions: ["a", "b", "c", "d", "e"].map(candidate).to_vec(),
            ..Parsed::default()
        };
        let conflicts = [false, true, false, true, false];
        let dialog = ImportDialog::new("Import", parsed, &conflicts, |_| {});
        // The list: the taken names first (GitHub issue 8), each part in the
        // order of the file, which the rows themselves keep.
        assert_eq!(dialog.listed(), ["b", "d", "a", "c", "e"]);
        let names: Vec<String> = dialog.shown().into_iter().map(|row| row.0).collect();
        assert_eq!(names, ["a", "b", "c", "d", "e"]);
        dialog.set_checked("c", false);
        let picked: Vec<String> = dialog
            .picks()
            .into_iter()
            .map(|(c, _)| c.session.name)
            .collect();
        assert_eq!(picked, ["a", "b", "d", "e"]);

        // The report can be selected and copied (GitHub issue 10).
        let window = gtk::Window::new();
        window.present();
        dialog.present(&window);
        dialog.show_report(&Report::default(), Some("a reason"));
        assert_eq!(dialog.report().as_deref(), Some("a reason"));
        dialog.close_report();
        window.destroy();
    }
}

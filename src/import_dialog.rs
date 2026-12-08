// SPDX-License-Identifier: GPL-3.0-or-later
//! The preview of an import: one row for each session of the file, with a
//! check box, its name, type, host, folder and notes; a name that is taken
//! gets a choice to skip (the default), rename or replace it. Lines that
//! were left out are named below the list. Importing writes in the
//! background and ends with a report.

use std::cell::{Cell, RefCell};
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
    /// A check box for each kind of session in the file, where there are
    /// several (GitHub issue 9).
    kinds: Vec<(Kind, gtk::CheckButton)>,
    /// While the check boxes are set to each other.
    updating: Cell<bool>,
    on_done: Box<dyn Fn(&Report)>,
}

/// The kinds in the order of the dialog of a new session.
const KINDS: [Kind; 8] = [
    Kind::Ssh,
    Kind::Rdp,
    Kind::Telnet,
    Kind::Serial,
    Kind::Sftp,
    Kind::Ftp,
    Kind::Ftps,
    Kind::Vnc,
];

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
        // One check box for each kind, to take or leave all of its sessions.
        let mut kinds = Vec::new();
        let present: Vec<(Kind, usize)> = KINDS
            .iter()
            .map(|kind| {
                let count = parsed.sessions.iter();
                (*kind, count.filter(|c| c.session.kind == *kind).count())
            })
            .filter(|(_, count)| *count > 0)
            .collect();
        if present.len() > 1 {
            let line = gtk::FlowBox::builder()
                .selection_mode(gtk::SelectionMode::None)
                .max_children_per_line(8)
                .column_spacing(12)
                .build();
            for (kind, count) in present {
                let label = format!("{} ({count})", kind_name(tab_kind(kind)));
                let check = gtk::CheckButton::builder()
                    .label(label)
                    .active(true)
                    .build();
                line.append(&check);
                kinds.push((kind, check));
            }
            let types = gtk::Box::new(gtk::Orientation::Vertical, 4);
            types.append(
                &gtk::Label::builder()
                    .label(gettext("Kinds of sessions to import:"))
                    .xalign(0.0)
                    .build(),
            );
            types.append(&line);
            content.append(&types);
        }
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
            kinds,
            updating: Cell::new(false),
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
                    this.follow_rows();
                    this.check();
                }
            });
        }
        for (kind, check) in &this.kinds {
            let weak = Rc::downgrade(&this);
            let kind = *kind;
            check.connect_toggled(move |check| {
                if let Some(this) = weak.upgrade() {
                    this.set_kind(kind, check.is_active());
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

    /// Takes or leaves every session of a kind.
    fn set_kind(&self, kind: Kind, on: bool) {
        if self.updating.replace(true) {
            return;
        }
        for row in self
            .rows
            .iter()
            .filter(|r| r.candidate.session.kind == kind)
        {
            row.check.set_active(on);
        }
        self.updating.set(false);
        self.follow_rows();
        self.check();
    }

    /// The check box of a kind says whether all, none or some of its
    /// sessions are chosen.
    fn follow_rows(&self) {
        if self.updating.replace(true) {
            return;
        }
        for (kind, check) in &self.kinds {
            let rows = self
                .rows
                .iter()
                .filter(|r| r.candidate.session.kind == *kind);
            let (on, all) = rows.fold((0, 0), |(on, all), row| {
                (on + usize::from(row.check.is_active()), all + 1)
            });
            check.set_active(on > 0);
            check.set_inconsistent(on > 0 && on < all);
        }
        self.updating.set(false);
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

    /// The check boxes of the kinds: text, whether checked, whether some.
    pub fn kind_boxes(&self) -> Vec<(String, bool, bool)> {
        let shown = |(_, check): &(Kind, gtk::CheckButton)| {
            let text = check.label().map(String::from).unwrap_or_default();
            (text, check.is_active(), check.is_inconsistent())
        };
        self.kinds.iter().map(shown).collect()
    }

    /// Clicks the check box of a kind.
    pub fn toggle_kind(&self, index: usize) {
        let check = &self.kinds[index].1;
        check.set_active(!check.is_active());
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
    fn kinds_taken_names_and_a_report_that_can_be_copied() {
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
        // Sessions of one kind: no check boxes of kinds.
        assert!(dialog.kind_boxes().is_empty());

        // One check box for each kind in the file (GitHub issue 9).
        let of = |name: &str, kind: Kind| {
            let mut candidate = candidate(name);
            candidate.session.kind = kind;
            candidate
        };
        let parsed = Parsed {
            sessions: vec![
                of("r1", Kind::Rdp),
                of("s1", Kind::Ssh),
                of("r2", Kind::Rdp),
                of("v1", Kind::Vnc),
            ],
            ..Parsed::default()
        };
        let mixed = ImportDialog::new("Import", parsed, &[false; 4], |_| {});
        let boxes = |dialog: &ImportDialog| -> Vec<(bool, bool)> {
            dialog
                .kind_boxes()
                .into_iter()
                .map(|b| (b.1, b.2))
                .collect()
        };
        let texts: Vec<String> = mixed.kind_boxes().into_iter().map(|b| b.0).collect();
        assert_eq!(texts, ["SSH (1)", "RDP (2)", "VNC (1)"]);
        let checked = |dialog: &ImportDialog| -> Vec<String> {
            let picks = dialog.picks().into_iter();
            picks.map(|(c, _)| c.session.name).collect()
        };
        // Leaving out RDP leaves out its sessions, and back.
        mixed.toggle_kind(1);
        assert_eq!(checked(&mixed), ["s1", "v1"]);
        assert_eq!(
            boxes(&mixed),
            [(true, false), (false, false), (true, false)]
        );
        mixed.set_checked("r2", true);
        assert_eq!(boxes(&mixed), [(true, false), (true, true), (true, false)]);
        mixed.toggle_kind(0);
        mixed.toggle_kind(2);
        assert_eq!(checked(&mixed), ["r2"]);
        assert!(mixed.can_import());
        mixed.set_checked("r2", false);
        assert!(!mixed.can_import());
        assert_eq!(boxes(&mixed), [(false, false); 3]);
        mixed.toggle_kind(1);
        assert_eq!(checked(&mixed), ["r1", "r2"]);
        mixed.close();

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

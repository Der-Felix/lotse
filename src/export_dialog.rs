// SPDX-License-Identifier: GPL-3.0-or-later
//! Choosing what to export: every folder and session of the tree with a
//! check box, all of them checked at first. A folder checks or unchecks what
//! lies below it. Simple hosts of ~/.ssh/config go along while their check
//! box is on (decision 293); others are shown but cannot be chosen. The
//! format and then the file are chosen; a report follows where something
//! was left out or changed.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::i18n::gettext;
use crate::import_dialog::tab_kind;
use crate::manage::Target;
use crate::platform::paths;
use crate::tabstrip::kind_name;
use lotse_core::exchange::{self, Entry};

/// What was written (the number of sessions), the sessions that were left
/// out and those that lack something, each with the reason.
type Done = Box<dyn Fn(Result<usize, String>, Vec<(String, String)>, Vec<(String, String)>)>;

/// The formats of an export, in the order they are offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Lotse,
    Html,
    MobaXterm,
}

impl Format {
    pub const ALL: [Self; 3] = [Self::Lotse, Self::Html, Self::MobaXterm];

    fn label(self) -> String {
        match self {
            // Names of formats, not translated.
            Self::Lotse => "Lotse (TOML)".to_owned(),
            Self::Html => "HTML".to_owned(),
            Self::MobaXterm => "MobaXterm (.mxtsessions)".to_owned(),
        }
    }

    /// The name the file gets unless the user says otherwise.
    pub fn file_name(self) -> &'static str {
        match self {
            Self::Lotse => "lotse-sessions.toml",
            Self::Html => "lotse-sessions.html",
            Self::MobaXterm => "lotse-sessions.mxtsessions",
        }
    }
}

/// What an export wrote and what it could not.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub left_out: Vec<(String, String)>,
    pub changed: Vec<(String, String)>,
    /// MobaXterm: a session without comment was written in a form that is
    /// assumed, not tested.
    pub assumed_comment: bool,
    /// HTML: the number of links for MobaXterm on the page.
    pub links: usize,
}

/// The report after an export: the number of sessions left out first.
pub fn report_text(written: usize, outcome: &Outcome) -> String {
    let mut text =
        gettext("Left out: {count}").replace("{count}", &outcome.left_out.len().to_string());
    for (name, reason) in &outcome.left_out {
        text += &format!("\n- {name}: {reason}");
    }
    text += "\n\n";
    text += &gettext("Sessions exported: {count}").replace("{count}", &written.to_string());
    if !outcome.changed.is_empty() {
        text += "\n\n";
        text += &gettext("Exported without some of their settings:");
        for (name, what) in &outcome.changed {
            text += &format!("\n- {name}: {what}");
        }
    }
    if outcome.links > 0 {
        text += "\n\n";
        text += &gettext("Links for MobaXterm: {count}. A click on one starts the session in MobaXterm, with its command at the start; share the page only with people who may start them.")
            .replace("{count}", &outcome.links.to_string());
    }
    if outcome.assumed_comment {
        text += "\n\n";
        text += &gettext(
            "Not tested: a session without a comment is written as \"#0# #-1\"; that MobaXterm reads it so is assumed.",
        );
    }
    text
}

pub struct ExportDialog {
    dialog: adw::Dialog,
    sessions: Vec<(Entry, gtk::CheckButton)>,
    folders: Vec<(Vec<String>, gtk::CheckButton)>,
    format: gtk::DropDown,
    /// Hosts of ~/.ssh/config go along.
    include_config: gtk::CheckButton,
    /// HTML: links for MobaXterm on the page.
    links: gtk::CheckButton,
    report: RefCell<Option<adw::AlertDialog>>,
    export: gtk::Button,
    /// Everything but the header bar.
    content: gtk::Widget,
    /// Gets the number of sessions written and those left out.
    on_done: Done,
}

impl ExportDialog {
    pub fn new(
        entries: Vec<Entry>,
        folders: Vec<Vec<String>>,
        on_done: impl Fn(Result<usize, String>, Vec<(String, String)>, Vec<(String, String)>) + 'static,
    ) -> Rc<Self> {
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        let mut folder_checks = Vec::new();
        let mut session_checks = Vec::new();
        // Folders first, each followed by its sessions; then the rest.
        let mut shown = vec![false; entries.len()];
        let mut add_sessions =
            |path: &str, list: &gtk::ListBox, checks: &mut Vec<(Entry, gtk::CheckButton)>| {
                for (index, entry) in entries.iter().enumerate() {
                    if !shown[index] && entry.folder == path {
                        shown[index] = true;
                        let (row, check) = session_row(entry);
                        list.append(&row);
                        checks.push((entry.clone(), check));
                    }
                }
            };
        for path in &folders {
            let check = gtk::CheckButton::builder()
                .label(path.join(" / "))
                .active(true)
                .build();
            check.add_css_class("entry-name");
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            line.set_margin_start(12 + 18 * (path.len().saturating_sub(1)) as i32);
            line.set_margin_top(6);
            line.set_margin_bottom(6);
            line.append(&gtk::Image::from_icon_name(crate::icons::FOLDER_SYMBOLIC));
            line.append(&check);
            list.append(
                &gtk::ListBoxRow::builder()
                    .activatable(false)
                    .child(&line)
                    .build(),
            );
            folder_checks.push((path.clone(), check));
            add_sessions(&path.join("/"), &list, &mut session_checks);
        }
        for (index, entry) in entries.iter().enumerate() {
            if !shown[index] {
                let (row, check) = session_row(entry);
                list.append(&row);
                session_checks.push((entry.clone(), check));
            }
        }
        let note = crate::help::intro(&gettext(
            "One file with the chosen sessions and folders, their tunnels and settings. No passwords and no keys.",
        ));
        let labels: Vec<String> = Format::ALL.iter().map(|f| f.label()).collect();
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        let format = gtk::DropDown::from_strings(&labels);
        format.set_valign(gtk::Align::Center);
        let format_row = adw::ActionRow::builder().title(gettext("Format")).build();
        format_row.add_suffix(&format);
        format_row.set_activatable_widget(Some(&format));
        let include_config = gtk::CheckButton::builder()
            .active(true)
            .valign(gtk::Align::Center)
            .build();
        let config_row = adw::ActionRow::builder()
            .title(gettext("Include hosts of ~/.ssh/config"))
            .build();
        config_row.add_prefix(&include_config);
        config_row.set_activatable_widget(Some(&include_config));
        let links = gtk::CheckButton::builder()
            .active(true)
            .valign(gtk::Align::Center)
            .build();
        let links_row = adw::ActionRow::builder()
            .title(gettext("Insert links for MobaXterm"))
            .build();
        links_row.add_prefix(&links);
        links_row.set_activatable_widget(Some(&links));
        let options = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        options.append(&format_row);
        options.append(&config_row);
        options.append(&links_row);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        content.add_css_class("export");
        // Room below the header bar and at the end of the list, as the
        // other dialogs have (GitHub issue 27).
        content.set_margin_top(12);
        content.set_margin_bottom(12);
        content.append(&note);
        content.append(&options);
        if session_checks.is_empty() && folder_checks.is_empty() {
            content.append(&crate::widgets::empty_state(
                crate::icons::SAVE,
                &gettext("There are no sessions to export. Create one with “New session” first."),
            ));
        } else {
            content.append(&list);
        }
        let scrolled = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .child(
                &adw::Clamp::builder()
                    .maximum_size(640)
                    .child(&content)
                    .build(),
            )
            .build();
        let cancel = gtk::Button::with_mnemonic(&gettext("_Cancel"));
        let export = gtk::Button::with_mnemonic(&gettext("_Export…"));
        export.add_css_class("suggested-action");
        let header = adw::HeaderBar::builder()
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .build();
        header.pack_start(&cancel);
        header.pack_end(&export);
        header.pack_end(&crate::help::button(crate::help::EXPORT));
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&scrolled));
        let dialog = adw::Dialog::builder()
            .title(gettext("Export Sessions"))
            .content_width(640)
            .content_height(560)
            .child(&view)
            .build();
        crate::widgets::close_beside_unchanged(&dialog, String::new);
        let this = Rc::new(Self {
            dialog,
            sessions: session_checks,
            folders: folder_checks,
            format,
            include_config,
            links,
            report: RefCell::default(),
            export,
            content: scrolled.clone().upcast(),
            on_done: Box::new(on_done),
        });
        let weak = Rc::downgrade(&this);
        cancel.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.dialog.close();
            }
        });
        let weak = Rc::downgrade(&this);
        this.export.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.choose_file();
            }
        });
        for (path, check) in &this.folders {
            let weak = Rc::downgrade(&this);
            let path = path.clone();
            check.connect_toggled(move |check| {
                if let Some(this) = weak.upgrade() {
                    this.set_below(&path, check.is_active());
                }
            });
        }
        // The links belong to the page only.
        let shown = links_row.clone();
        let set_links = move |format: &gtk::DropDown| {
            shown.set_sensitive(Format::ALL.get(format.selected() as usize) == Some(&Format::Html));
        };
        set_links(&this.format);
        this.format.connect_selected_notify(set_links);
        let weak = Rc::downgrade(&this);
        this.include_config.connect_toggled(move |_| {
            if let Some(this) = weak.upgrade() {
                this.apply_config();
            }
        });
        for (_, check) in &this.sessions {
            let weak = Rc::downgrade(&this);
            check.connect_toggled(move |_| {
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

    fn chosen_format(&self) -> Format {
        let index = self.format.selected() as usize;
        Format::ALL.get(index).copied().unwrap_or(Format::Lotse)
    }

    /// Hosts of ~/.ssh/config can be chosen while they go along.
    fn apply_config(&self) {
        let on = self.include_config.is_active();
        for (entry, check) in &self.sessions {
            if entry.config && entry.problem.is_none() {
                check.set_sensitive(on);
            }
        }
        self.check();
    }

    /// A folder checks or unchecks its sessions and folders.
    fn set_below(&self, path: &[String], on: bool) {
        let below = |folder: &str| {
            let names: Vec<&str> = folder.split('/').filter(|n| !n.is_empty()).collect();
            names.len() >= path.len() && names.iter().zip(path).all(|(a, b)| *a == b)
        };
        for (entry, check) in &self.sessions {
            if below(&entry.folder) && check.is_sensitive() {
                check.set_active(on);
            }
        }
        for (folder, check) in &self.folders {
            if folder.len() > path.len() && folder.starts_with(path) {
                check.set_active(on);
            }
        }
        self.check();
    }

    fn check(&self) {
        let any = self
            .sessions
            .iter()
            .any(|(_, c)| c.is_active() && c.is_sensitive())
            || self.folders.iter().any(|(_, c)| c.is_active());
        self.export.set_sensitive(any);
    }

    fn chosen(&self) -> (Vec<Target>, Vec<Vec<String>>) {
        let targets = self
            .sessions
            .iter()
            .filter(|(_, c)| c.is_active() && c.is_sensitive())
            .map(|(e, _)| e.target.clone())
            .collect();
        let folders = self
            .folders
            .iter()
            .filter(|(_, c)| c.is_active())
            .map(|(p, _)| p.clone())
            .collect();
        (targets, folders)
    }

    fn choose_file(self: &Rc<Self>) {
        // One choice of a file at a time, and the sessions stay as chosen.
        self.export.set_sensitive(false);
        self.content.set_sensitive(false);
        let dialog = gtk::FileDialog::builder()
            .title(gettext("Export Sessions"))
            .initial_name(self.chosen_format().file_name())
            .initial_folder(&gio::File::for_path(paths().home()))
            .modal(true)
            .build();
        let weak = Rc::downgrade(self);
        let parent = self.dialog.root().and_downcast::<gtk::Window>();
        dialog.save(parent.as_ref(), gio::Cancellable::NONE, move |chosen| {
            let path = chosen.ok().and_then(|file| file.path());
            match (weak.upgrade(), path) {
                (Some(this), Some(path)) => this.write_to(path),
                // No file chosen: the choice can be changed again.
                (Some(this), None) => {
                    this.content.set_sensitive(true);
                    this.check();
                }
                _ => {}
            }
        });
    }

    /// Writes the chosen sessions into this file, in the background.
    pub fn write_to(self: &Rc<Self>, path: PathBuf) {
        let (targets, folders) = self.chosen();
        let format = self.chosen_format();
        let links = self.links.is_active();
        // Nothing changes while it is written.
        self.dialog.set_can_close(false);
        self.content.set_sensitive(false);
        let this = self.clone();
        glib::spawn_future_local(async move {
            let (home, config_dir) = (paths().home(), paths().config());
            let count = targets.len();
            let written = gio::spawn_blocking(move || {
                let (bytes, outcome) = match format {
                    Format::Lotse => {
                        let exported = exchange::export(&home, &config_dir, &targets, &folders);
                        let outcome = Outcome {
                            left_out: exported.left_out,
                            changed: exported.changed,
                            ..Outcome::default()
                        };
                        (exported.text.into_bytes(), outcome)
                    }
                    Format::Html => {
                        let exported =
                            exchange::export_page(&home, &config_dir, &targets, &folders, links);
                        let outcome = Outcome {
                            left_out: exported.left_out,
                            changed: exported.changed,
                            links: exported.links,
                            ..Outcome::default()
                        };
                        (exported.text.into_bytes(), outcome)
                    }
                    Format::MobaXterm => {
                        let exported =
                            exchange::export_mobaxterm(&home, &config_dir, &targets, &folders);
                        let outcome = Outcome {
                            left_out: exported.left_out,
                            changed: exported.changed,
                            assumed_comment: exported.empty_comment,
                            ..Outcome::default()
                        };
                        if let Some(reason) = exported.error {
                            return (Err(reason), outcome);
                        }
                        (exported.bytes, outcome)
                    }
                };
                let written = exchange::write(&path, &bytes).map_err(|e| e.to_string());
                (written, outcome)
            })
            .await;
            let (written, outcome) =
                written.unwrap_or_else(|_| (Err(gettext("internal error")), Outcome::default()));
            let written = written.map(|()| count.saturating_sub(outcome.left_out.len()));
            (this.on_done)(
                written.clone(),
                outcome.left_out.clone(),
                outcome.changed.clone(),
            );
            this.dialog.set_can_close(true);
            let worth = !outcome.left_out.is_empty()
                || !outcome.changed.is_empty()
                || outcome.assumed_comment
                || outcome.links > 0;
            match written {
                Ok(count) if worth => this.show_report(&report_text(count, &outcome)),
                _ => {
                    this.dialog.close();
                }
            }
        });
    }

    /// The report of what was left out or changed, as a dialog of its own;
    /// the export closes with it.
    fn show_report(self: &Rc<Self>, body: &str) {
        let alert = crate::widgets::report_dialog(&gettext("Export Finished"), body);
        let this = self.clone();
        alert.connect_response(None, move |_, _| {
            if this.report.take().is_none() {
                return;
            }
            let this = this.clone();
            glib::idle_add_local_once(move || {
                if this.dialog.root().is_some() {
                    this.dialog.close();
                }
            });
        });
        self.report.replace(Some(alert.clone()));
        alert.present(Some(&self.dialog));
    }
}

fn session_row(entry: &Entry) -> (gtk::ListBoxRow, gtk::CheckButton) {
    let check = gtk::CheckButton::builder()
        .active(entry.problem.is_none())
        .sensitive(entry.problem.is_none())
        .valign(gtk::Align::Center)
        .build();
    let depth = entry.folder.split('/').filter(|n| !n.is_empty()).count();
    let name = gtk::Label::builder()
        .label(&entry.name)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    let kind = gtk::Label::builder()
        .label(kind_name(tab_kind(entry.kind)))
        .css_classes(["dim-label", "caption"])
        .build();
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    line.set_margin_start(12 + 18 * depth as i32);
    line.set_margin_end(12);
    line.set_margin_top(4);
    line.set_margin_bottom(4);
    line.append(&check);
    line.append(&name);
    line.append(&kind);
    if let Some(problem) = &entry.problem {
        line.set_tooltip_text(Some(problem));
        name.add_css_class("dim-label");
    }
    let row = gtk::ListBoxRow::builder()
        .activatable(false)
        .child(&line)
        .build();
    (row, check)
}

#[cfg(test)]
impl ExportDialog {
    /// Names of the sessions with whether each is checked and can be.
    pub fn shown(&self) -> Vec<(String, bool, bool)> {
        self.sessions
            .iter()
            .map(|(e, c)| (e.name.clone(), c.is_active(), c.is_sensitive()))
            .collect()
    }

    pub fn set_folder(&self, path: &[&str], on: bool) {
        let found = self
            .folders
            .iter()
            .find(|(p, _)| p.iter().map(String::as_str).eq(path.iter().copied()));
        found.expect("folder").1.set_active(on);
    }

    pub fn set_session(&self, name: &str, on: bool) {
        let found = self.sessions.iter().find(|(e, _)| e.name == name);
        found.expect("session").1.set_active(on);
    }

    pub fn can_export(&self) -> bool {
        self.export.is_sensitive()
    }

    pub fn set_format(&self, format: Format) {
        let index = Format::ALL.iter().position(|f| *f == format).unwrap_or(0);
        self.format.set_selected(index as u32);
    }

    pub fn set_links(&self, on: bool) {
        self.links.set_active(on);
    }

    /// Whether the check box for links can be used: for a page only.
    pub fn links_offered(&self) -> bool {
        let row = self.links.ancestor(adw::ActionRow::static_type());
        row.is_some_and(|row| row.is_sensitive())
    }

    pub fn set_include_config(&self, on: bool) {
        self.include_config.set_active(on);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_names_the_number_left_out_first() {
        let outcome = Outcome {
            left_out: vec![
                (
                    "switch".into(),
                    "MobaXterm sessions are written for SSH and RDP only.".into(),
                ),
                (
                    "a=b".into(),
                    "The name cannot be written for MobaXterm.".into(),
                ),
            ],
            changed: vec![("keyed".into(), "without its key file".into())],
            assumed_comment: true,
            links: 2,
        };
        let text = report_text(3, &outcome);
        assert!(text.starts_with("Left out: 2\n- switch: "), "{text}");
        assert!(text.contains("Sessions exported: 3"), "{text}");
        assert!(text.contains("- keyed: without its key file"), "{text}");
        assert!(text.contains("Not tested"), "{text}");
        assert!(text.contains("Links for MobaXterm: 2."), "{text}");
        let none = report_text(1, &Outcome::default());
        assert!(none.starts_with("Left out: 0\n"), "{none}");
        assert!(!none.contains("Not tested"));
    }
}

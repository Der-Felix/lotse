//! Choosing what to export: every folder and session of the tree with a
//! check box, all of them checked at first. A folder checks or unchecks what
//! lies below it. Sessions of ~/.ssh/config are shown, but only those of
//! Lotse can be exported. The file is chosen afterwards.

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

/// The name the file gets unless the user says otherwise.
pub const FILE_NAME: &str = "lotse-sessions.toml";

pub struct ExportDialog {
    dialog: adw::Dialog,
    sessions: Vec<(Entry, gtk::CheckButton)>,
    folders: Vec<(Vec<String>, gtk::CheckButton)>,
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
        let note = gtk::Label::builder()
            .label(gettext("One file with the chosen sessions and folders, their tunnels and settings. No passwords and no keys."))
            .xalign(0.0)
            .wrap(true)
            .build();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        content.add_css_class("export");
        content.append(&note);
        if session_checks.is_empty() && folder_checks.is_empty() {
            content.append(&crate::widgets::empty_state(
                crate::icons::SAVE,
                &gettext("There are no sessions to export."),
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
        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&scrolled));
        let dialog = adw::Dialog::builder()
            .title(gettext("Export Sessions"))
            .content_width(640)
            .content_height(560)
            .child(&view)
            .build();
        let this = Rc::new(Self {
            dialog,
            sessions: session_checks,
            folders: folder_checks,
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
            .initial_name(FILE_NAME)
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
        // Nothing changes while it is written.
        self.dialog.set_can_close(false);
        self.content.set_sensitive(false);
        let this = self.clone();
        glib::spawn_future_local(async move {
            let (home, config_dir) = (paths().home(), paths().config());
            let count = targets.len();
            let written = gio::spawn_blocking(move || {
                let exported = exchange::export(&home, &config_dir, &targets, &folders);
                let written = exchange::write(&path, &exported.text).map_err(|e| e.to_string());
                (written, exported.left_out, exported.changed)
            })
            .await;
            let (written, left_out, changed) = written
                .unwrap_or_else(|_| (Err(gettext("internal error")), Vec::new(), Vec::new()));
            let written = written.map(|()| count - left_out.len());
            (this.on_done)(written, left_out, changed);
            this.dialog.set_can_close(true);
            this.dialog.close();
        });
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
}

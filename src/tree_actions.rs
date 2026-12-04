//! What the menu of the session tree does: the questions it asks and the
//! changes of the files, which run outside the main thread.

use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::i18n::gettext;
use crate::manage::{self, Target};
use crate::platform::paths;
use crate::sessions::Host;
use crate::sidebar::Request;
use crate::ssh_config::printable;
use crate::store::NewSession;

/// What the window does for the menu.
pub struct Hooks {
    /// Opens the dialog for a session that exists.
    pub edit: Box<dyn Fn(Target, NewSession)>,
    /// Opens the dialog for a new session in a folder.
    pub new_session: Box<dyn Fn(String)>,
    /// Something was changed, with what to tell the user, or it failed.
    pub done: Box<dyn Fn(Result<Option<String>, String>)>,
}

pub fn target_of(host: &Host) -> Target {
    match host {
        Host::Ssh(host) => Target::Ssh(host.alias.clone()),
        Host::Rdp(profile) => Target::Rdp(profile.id.clone()),
        Host::Plain(session) => Target::Plain(session.id.clone()),
    }
}

/// Runs a change of the files on a worker thread and reports how it ended.
fn change<T: Send + 'static>(
    hooks: &Rc<Hooks>,
    work: impl FnOnce(&std::path::Path, &std::path::Path) -> Result<T, String> + Send + 'static,
    say: impl FnOnce(T) -> Option<String> + 'static,
) {
    let hooks = hooks.clone();
    glib::spawn_future_local(async move {
        let (home, config) = (paths().home(), paths().config());
        let result = gio::spawn_blocking(move || work(&home, &config)).await;
        let result = result.unwrap_or_else(|_| Err(gettext("The change could not be made.")));
        (hooks.done)(result.map(say));
    });
}

/// A question with "Cancel" and one other answer, and optionally a text to
/// type. `answer` gets that text when the user agrees.
fn ask(
    parent: &impl IsA<gtk::Widget>,
    heading: &str,
    body: &str,
    yes: &str,
    destructive: bool,
    typed: Option<&str>,
    answer: impl Fn(String) + 'static,
) -> adw::AlertDialog {
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .build();
    dialog.add_response("cancel", &gettext("_Cancel"));
    dialog.add_response("yes", yes);
    let look = if destructive {
        adw::ResponseAppearance::Destructive
    } else {
        adw::ResponseAppearance::Suggested
    };
    dialog.set_response_appearance("yes", look);
    dialog.set_close_response("cancel");
    // Never the destructive answer by pressing Enter.
    dialog.set_default_response(Some(if destructive { "cancel" } else { "yes" }));
    let entry = typed.map(|text| {
        let entry = gtk::Entry::builder()
            .text(text)
            .activates_default(true)
            .build();
        dialog.set_extra_child(Some(&entry));
        entry
    });
    dialog.connect_response(None, move |_, response| {
        if response == "yes" {
            let text = entry.as_ref().map(|entry| entry.text().trim().to_owned());
            answer(text.unwrap_or_default());
        }
    });
    dialog.present(Some(parent));
    dialog
}

/// Does what was picked. Returns the question, if one is asked first.
pub fn run(
    parent: &impl IsA<gtk::Widget>,
    request: Request,
    hooks: &Rc<Hooks>,
) -> Option<adw::AlertDialog> {
    let hooks = hooks.clone();
    match request {
        // The window does these itself.
        Request::OpenAll(_) | Request::Ping(_) | Request::CheckPort(_) => None,
        Request::Edit(host) => {
            let target = target_of(&host);
            glib::spawn_future_local(async move {
                let (home, config) = (paths().home(), paths().config());
                let wanted = target.clone();
                let read = gio::spawn_blocking(move || manage::read(&home, &config, &wanted));
                match read.await {
                    Ok(Ok(session)) => (hooks.edit)(target, session),
                    Ok(Err(text)) => (hooks.done)(Err(text)),
                    Err(_) => (hooks.done)(Err(gettext("The session could not be read."))),
                }
            });
            None
        }
        Request::NewSession(folder) => {
            (hooks.new_session)(folder);
            None
        }
        Request::Duplicate(host) => {
            let target = target_of(&host);
            change(
                &hooks,
                move |home, config| manage::duplicate(home, config, &target),
                |name| Some(gettext("Copied as {name}.").replace("{name}", &printable(&name))),
            );
            None
        }
        Request::Move(host, folder) => {
            let target = target_of(&host);
            let heading = gettext("Move {name}").replace("{name}", &printable(host.name()));
            let body = gettext("Folder, e.g. Office/Floor 1. Leave it empty for no folder.");
            let answer = move |folder: String| {
                let target = target.clone();
                change(
                    &hooks,
                    move |home, config| manage::move_to(home, config, &target, &folder),
                    |()| None,
                );
            };
            let yes = gettext("_Move");
            Some(ask(
                parent,
                &heading,
                &body,
                &yes,
                false,
                Some(&folder),
                answer,
            ))
        }
        Request::Delete(host) => {
            let target = target_of(&host);
            let heading = gettext("Delete {name}?").replace("{name}", &printable(host.name()));
            let body = match host {
                Host::Ssh(_) => gettext(
                    "The file of the session and its saved tunnels are deleted. Open tabs stay open.",
                ),
                Host::Rdp(_) => gettext(
                    "The profile is deleted. Open tabs stay open, and a stored password stays in the password store.",
                ),
                Host::Plain(_) => {
                    gettext("The file of the session is deleted. Open tabs stay open.")
                }
            };
            let answer = move |_| {
                let target = target.clone();
                change(
                    &hooks,
                    move |home, config| manage::delete(home, config, &target),
                    |()| None,
                );
            };
            let yes = gettext("_Delete");
            Some(ask(parent, &heading, &body, &yes, true, None, answer))
        }
        Request::NewFolder(path) => {
            let heading = gettext("New Folder");
            let body = if path.is_empty() {
                gettext("Name of the folder")
            } else {
                gettext("Name of the folder in {folder}").replace("{folder}", &path.join("/"))
            };
            let answer = move |name: String| {
                let mut path = path.clone();
                path.push(name);
                change(
                    &hooks,
                    move |home, config| manage::create_folder(home, config, &path),
                    |()| None,
                );
            };
            let yes = gettext("_Create");
            Some(ask(parent, &heading, &body, &yes, false, Some(""), answer))
        }
        Request::RenameFolder(path) => {
            let old = path.last().cloned().unwrap_or_default();
            let heading = gettext("Rename {name}").replace("{name}", &old);
            let body = gettext("New name of the folder");
            let answer = move |name: String| {
                let path = path.clone();
                change(
                    &hooks,
                    move |home, config| manage::rename_folder(home, config, &path, &name),
                    |()| None,
                );
            };
            let yes = gettext("_Rename");
            Some(ask(
                parent,
                &heading,
                &body,
                &yes,
                false,
                Some(&old),
                answer,
            ))
        }
        Request::DeleteFolder(path) => {
            let name = path.last().cloned().unwrap_or_default();
            let heading = gettext("Delete the Folder {name}?").replace("{name}", &name);
            let body = gettext(
                "The folder and the folders in it are deleted. No session is deleted: they move one folder up.",
            );
            let answer = move |_| {
                let path = path.clone();
                change(
                    &hooks,
                    move |home, config| manage::delete_folder(home, config, &path),
                    |()| None,
                );
            };
            let yes = gettext("_Delete");
            Some(ask(parent, &heading, &body, &yes, true, None, answer))
        }
    }
}

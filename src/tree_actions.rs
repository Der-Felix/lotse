// SPDX-License-Identifier: GPL-3.0-or-later
//! What the menu of the session tree does: the questions it asks and the
//! changes of the files, which run outside the main thread.

use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};

use crate::i18n::gettext;
use crate::manage::{self, Target};
use crate::new_session::{lines_view, numbered, shown_path, stamp};
use crate::platform::paths;
use crate::sessions::Host;
use crate::sidebar::Request;
use crate::ssh_config::printable;
use crate::ssh_config_edit::{self, Found, Written};
use crate::store::NewSession;

/// What the window does for the menu.
pub struct Hooks {
    /// Opens the dialog for a session that exists; on its name for F2.
    pub edit: Box<dyn Fn(Target, NewSession, bool)>,
    /// Opens the dialog for a host of ~/.ssh/config.
    pub edit_config: Box<dyn Fn(Found)>,
    /// The setting edit_ssh_config.
    pub editing: bool,
    /// A question was asked later, after reading.
    pub asked: Box<dyn Fn(&adw::AlertDialog)>,
    /// Opens the dialog for a new session in a folder.
    pub new_session: Box<dyn Fn(String)>,
    /// Something was changed, with what to tell the user, or it failed.
    pub done: Box<dyn Fn(Result<Option<String>, String>)>,
    /// The folders of the tree ("A/B"), offered where a folder is typed.
    pub folders: Vec<String>,
}

pub fn target_of(host: &Host) -> Target {
    match host {
        Host::Ssh(host) => Target::Ssh(host.alias.clone()),
        Host::Rdp(profile) => Target::Rdp(profile.id.clone()),
        Host::Plain(session) => Target::Plain(session.id.clone()),
    }
}

/// The names of sessions for a question: the first ones, and how many more.
fn names_of(hosts: &[Host]) -> String {
    listed(hosts.iter().map(|host| host.name().to_owned()).collect())
}

/// The check box of a question about deleting folders (GitHub issue 17):
/// whether Lotse's own sessions in them go as well. Off at first; none
/// where there are no such sessions.
fn sessions_too(own: &[Host], several: bool) -> Option<gtk::CheckButton> {
    if own.is_empty() {
        return None;
    }
    let text = if several {
        gettext(
            "Delete the sessions in these folders as well: {names}. Saved tunnels of SSH sessions go with them; stored passwords stay in the password store.",
        )
    } else {
        gettext(
            "Delete the sessions in this folder as well: {names}. Saved tunnels of SSH sessions go with them; stored passwords stay in the password store.",
        )
    };
    let label = gtk::Label::builder()
        .label(text.replace("{names}", &names_of(own)))
        .wrap(true)
        .xalign(0.0)
        .build();
    let check = gtk::CheckButton::builder().active(false).build();
    check.set_child(Some(&label));
    Some(check)
}

/// The sessions to delete with the folders: all of `own` if the box is
/// ticked, else none.
fn chosen(check: Option<&gtk::CheckButton>, own: &[Host]) -> Vec<Target> {
    if check.is_some_and(gtk::CheckButton::is_active) {
        own.iter().map(target_of).collect()
    } else {
        Vec::new()
    }
}

/// Hosts of ~/.ssh/config are deleted only one by one (decision 291).
fn config_hosts_stay(count: usize) -> String {
    gettext(
        "Hosts of ~/.ssh/config are never deleted with a folder; those in it move one folder up: {count}.",
    )
    .replace("{count}", &count.to_string())
}

/// Folders by their paths, as "Office/Floor 1".
fn folder_names(folders: &[Vec<String>]) -> String {
    listed(folders.iter().map(|path| path.join("/")).collect())
}

/// Names for a question: the first twelve, and how many more.
fn listed(names: Vec<String>) -> String {
    const SHOWN: usize = 12;
    let count = names.len();
    let mut shown: Vec<String> = names.iter().take(SHOWN).map(|n| printable(n)).collect();
    if count > SHOWN {
        let more = count - SHOWN;
        shown.push(gettext("and {count} more").replace("{count}", &more.to_string()));
    }
    shown.join(", ")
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
        // What is typed goes into the field at once (GitHub issue 61).
        dialog.set_focus(Some(&entry));
        // Not for a question without a field: that one wants an answer
        // (GitHub issue 54).
        crate::widgets::close_beside_unchanged(&dialog, String::new);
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

/// Offers `folders` below the text field of a question (GitHub issue 52).
fn with_folders(dialog: adw::AlertDialog, folders: Vec<String>) -> adw::AlertDialog {
    if let Some(entry) = dialog.extra_child().and_downcast::<gtk::Entry>() {
        // Its signals keep it as long as the field is there.
        crate::suggest::Suggestions::folders(&entry, folders);
    }
    dialog
}

/// Asks for the user to log in to `alias` as, for one tab (GitHub issue 6).
/// `configured` is the user that the session logs in as otherwise; `open`
/// gets a user that `crate::ssh::Target::valid_user` takes.
pub fn ask_user(
    parent: &impl IsA<gtk::Widget>,
    alias: &str,
    configured: Option<&str>,
    open: impl Fn(String) + 'static,
) -> adw::AlertDialog {
    let heading = gettext("Log In to {name} as Another User").replace("{name}", &printable(alias));
    let body = match configured {
        Some(user) => gettext("For this tab only. The session itself still logs in as {user}.")
            .replace("{user}", &printable(user)),
        None => gettext("For this tab only. The session itself stays as it is."),
    };
    let answer = move |user: String| {
        if crate::ssh::Target::valid_user(&user) {
            open(user);
        }
    };
    let dialog = ask(
        parent,
        &heading,
        &body,
        &gettext("_Connect"),
        false,
        Some(""),
        answer,
    );
    let entry = dialog.extra_child().and_downcast::<gtk::Entry>();
    if let Some(entry) = entry {
        entry.set_placeholder_text(Some(&gettext("User")));
        dialog.set_response_enabled("yes", false);
        let weak = dialog.downgrade();
        entry.connect_changed(move |entry| {
            let valid = crate::ssh::Target::valid_user(entry.text().trim());
            if let Some(dialog) = weak.upgrade() {
                dialog.set_response_enabled("yes", valid);
            }
            if valid || entry.text().is_empty() {
                entry.remove_css_class("error");
            } else {
                entry.add_css_class("error");
            }
        });
    }
    dialog
}

/// Asks how to change the jump hosts and SSH gateways of these sessions:
/// remove them, or replace them with stations typed here. Then changes
/// one session after the other; one that cannot be changed is named and the
/// rest goes on.
fn ask_ways(
    parent: &impl IsA<gtk::Widget>,
    hosts: Vec<Host>,
    others: &[String],
    hooks: Rc<Hooks>,
) -> adw::AlertDialog {
    let heading = gettext("Change Jump Hosts of {count} Sessions")
        .replace("{count}", &hosts.len().to_string());
    let mut body = gettext(
        "The jump hosts of SSH sessions and the SSH gateways of RDP and VNC sessions: {names}.",
    )
    .replace("{names}", &names_of(&hosts));
    if !others.is_empty() {
        body += "\n\n";
        body += &gettext("Left as they are, as hosts of ~/.ssh/config: {names}")
            .replace("{names}", &printable(&others.join(", ")));
    }
    let names = [
        gettext("Replace with these stations"),
        gettext("Remove from all of them"),
    ];
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let choice = gtk::DropDown::from_strings(&names);
    choice.set_halign(gtk::Align::Start);
    let stations = crate::stations::StationList::new();
    let extra = gtk::Box::new(gtk::Orientation::Vertical, 6);
    extra.append(&choice);
    extra.append(&stations.root);
    let targets: Vec<(Target, String)> = hosts
        .iter()
        .map(|host| (target_of(host), host.name().to_owned()))
        .collect();
    let wanted = {
        let (choice, stations) = (choice.clone(), stations.clone());
        move || -> Option<Vec<String>> {
            if choice.selected() == 1 {
                return Some(Vec::new());
            }
            stations.stations().ok().filter(|s| !s.is_empty())
        }
    };
    let wanted = Rc::new(wanted);
    let answer = {
        let wanted = wanted.clone();
        move |_| {
            let Some(stations) = wanted() else { return };
            let targets = targets.clone();
            change(
                &hooks,
                move |home, config| {
                    let mut changed = 0;
                    let mut failed = Vec::new();
                    for (target, name) in &targets {
                        match manage::set_way(home, config, target, &stations) {
                            Ok(true) => changed += 1,
                            Ok(false) => {}
                            Err(reason) => failed.push(format!("{}: {reason}", printable(name))),
                        }
                    }
                    Ok((changed, failed))
                },
                |(changed, failed): (usize, Vec<String>)| {
                    let mut text = gettext("Jump hosts changed in {count} sessions.")
                        .replace("{count}", &changed.to_string());
                    if !failed.is_empty() {
                        text += "\n";
                        text +=
                            &gettext("Not changed: {list}").replace("{list}", &failed.join("; "));
                    }
                    Some(text)
                },
            );
        }
    };
    let dialog = ask(
        parent,
        &heading,
        &body,
        &gettext("C_hange"),
        false,
        None,
        answer,
    );
    dialog.set_extra_child(Some(&extra));
    let follow = {
        let (dialog, choice, stations) = (dialog.downgrade(), choice.clone(), stations.clone());
        let wanted = wanted.clone();
        move || {
            stations.root.set_visible(choice.selected() == 0);
            if let Some(dialog) = dialog.upgrade() {
                dialog.set_response_enabled("yes", wanted().is_some());
            }
        }
    };
    let follow = Rc::new(follow);
    let again = follow.clone();
    choice.connect_selected_notify(move |_| again());
    let again = follow.clone();
    stations.connect_changed(move || again());
    follow();
    // The list keeps itself through its handler while the question is
    // shown; afterwards that ends.
    dialog.connect_closed(move |_| stations.connect_changed(|| {}));
    dialog
}

/// Fills the question of `ask_ways`: remove, or replace with one station
/// typed as a host.
#[cfg(test)]
pub fn fill_ways(dialog: &adw::AlertDialog, remove: bool, host: &str) {
    fn first<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Option<T> {
        if let Some(found) = widget.downcast_ref::<T>() {
            return Some(found.clone());
        }
        let mut child = widget.first_child();
        while let Some(widget) = child {
            if let Some(found) = first::<T>(&widget) {
                return Some(found);
            }
            child = widget.next_sibling();
        }
        None
    }
    let extra = dialog.extra_child().expect("extra");
    let choice = extra.first_child().and_downcast::<gtk::DropDown>();
    choice.expect("choice").set_selected(u32::from(remove));
    let list = extra.last_child().expect("stations");
    first::<gtk::Entry>(&list).expect("host").set_text(host);
}

/// Does what was picked. Returns the question, if one is asked first.
pub fn run(
    parent: &impl IsA<gtk::Widget>,
    request: Request,
    hooks: &Rc<Hooks>,
) -> Option<adw::AlertDialog> {
    let hooks = hooks.clone();
    let on_name = matches!(request, Request::Rename(_));
    match request {
        // The window does these itself.
        Request::OpenAll(_)
        | Request::OpenHosts(_)
        | Request::Ping(_)
        | Request::CheckPort(_)
        | Request::LogInAs(_) => None,
        Request::MoveHosts(hosts, shared) => {
            let folders = hooks.folders.clone();
            let targets: Vec<Target> = hosts.iter().map(target_of).collect();
            let heading =
                gettext("Move {count} Sessions").replace("{count}", &hosts.len().to_string());
            let body = gettext("Folder, e.g. Office/Floor 1. Leave it empty for no folder.");
            let answer = move |folder: String| {
                let targets = targets.clone();
                change(
                    &hooks,
                    move |home, config| {
                        // One after the other; a failure stops the rest.
                        for target in &targets {
                            manage::move_to(home, config, target, &folder)?;
                        }
                        Ok(())
                    },
                    |()| None,
                );
            };
            let yes = gettext("_Move");
            let dialog = ask(parent, &heading, &body, &yes, false, Some(&shared), answer);
            Some(with_folders(dialog, folders))
        }
        Request::DropHosts(hosts, folder) => {
            // A drag is its own answer; the tree shows where they went.
            let targets: Vec<Target> = hosts.iter().map(target_of).collect();
            change(
                &hooks,
                move |home, config| {
                    // One after the other; a failure stops the rest.
                    for target in &targets {
                        manage::move_to(home, config, target, &folder)?;
                    }
                    Ok(())
                },
                |()| None,
            );
            None
        }
        Request::DeleteHosts(hosts) => {
            let targets: Vec<Target> = hosts.iter().map(target_of).collect();
            let heading =
                gettext("Delete {count} Sessions?").replace("{count}", &hosts.len().to_string());
            let body = gettext(
                "These sessions are deleted: {names}. Saved tunnels of SSH sessions go with them; stored passwords stay in the password store. Open tabs stay open.",
            )
            .replace("{names}", &names_of(&hosts));
            let answer = move |_| {
                let targets = targets.clone();
                change(
                    &hooks,
                    move |home, config| {
                        for target in &targets {
                            manage::delete(home, config, target)?;
                        }
                        Ok(())
                    },
                    |()| None,
                );
            };
            let yes = gettext("_Delete");
            Some(ask(parent, &heading, &body, &yes, true, None, answer))
        }
        Request::ChangeWays { hosts, others } => {
            if hosts.is_empty() {
                let text = if others.is_empty() {
                    gettext("There is no session here whose jump hosts can be changed.")
                } else {
                    gettext("Hosts of ~/.ssh/config are changed in their own dialog: {names}")
                        .replace("{names}", &printable(&others.join(", ")))
                };
                (hooks.done)(Ok(Some(text)));
                return None;
            }
            Some(ask_ways(parent, hosts, &others, hooks))
        }
        Request::Edit(host) | Request::Rename(host) => {
            let target = target_of(&host);
            glib::spawn_future_local(async move {
                let (home, config) = (paths().home(), paths().config());
                let wanted = target.clone();
                let read = gio::spawn_blocking(move || manage::read(&home, &config, &wanted));
                match read.await {
                    Ok(Ok(session)) => (hooks.edit)(target, session, on_name),
                    Ok(Err(text)) => (hooks.done)(Err(text)),
                    Err(_) => (hooks.done)(Err(gettext("The session could not be read."))),
                }
            });
            None
        }
        Request::EditConfig(alias) => {
            let editing = hooks.editing;
            glib::spawn_future_local(async move {
                let (home, config) = (paths().home(), paths().config());
                let read = gio::spawn_blocking(move || {
                    manage::read_config_host(&home, &config, &alias, editing)
                });
                match read.await {
                    Ok(Ok(found)) => (hooks.edit_config)(found),
                    Ok(Err(text)) => (hooks.done)(Err(text)),
                    Err(_) => (hooks.done)(Err(gettext("The session could not be read."))),
                }
            });
            None
        }
        Request::DeleteConfig(alias) => {
            delete_config(parent.as_ref().clone(), alias, hooks, None);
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
            let folders = hooks.folders.clone();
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
            let dialog = ask(parent, &heading, &body, &yes, false, Some(&folder), answer);
            Some(with_folders(dialog, folders))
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
        Request::DeleteFolders {
            folders,
            hosts,
            inside,
        } => {
            let heading = if hosts.is_empty() {
                gettext("Delete {count} Folders?").replace("{count}", &folders.len().to_string())
            } else {
                gettext("Delete the Selected Folders and Sessions?")
            };
            let folders_go = if inside.own.is_empty() {
                gettext(
                    "These folders and the folders in them are deleted: {names}. No session in them is deleted: they move one folder up.",
                )
            } else {
                gettext(
                    "These folders and the folders in them are deleted: {names}. The sessions in them move one folder up, unless they are deleted as well.",
                )
            };
            let mut body = vec![folders_go.replace("{names}", &folder_names(&folders))];
            if !hosts.is_empty() {
                body.push(
                    gettext(
                        "These sessions are deleted: {names}. Saved tunnels of SSH sessions go with them; stored passwords stay in the password store. Open tabs stay open.",
                    )
                    .replace("{names}", &names_of(&hosts)),
                );
            }
            if inside.others > 0 {
                body.push(config_hosts_stay(inside.others));
            }
            let check = sessions_too(&inside.own, true);
            let targets: Vec<Target> = hosts.iter().map(target_of).collect();
            let answer = glib::clone!(
                #[strong]
                check,
                move |_| {
                    let mut targets = targets.clone();
                    targets.extend(chosen(check.as_ref(), &inside.own));
                    let folders = folders.clone();
                    change(
                        &hooks,
                        move |home, config| {
                            // First the folders, while their sessions still
                            // hold them; none lies in another
                            // (sidebar::selected_folders). A session is found
                            // by its name wherever it moved.
                            for path in &folders {
                                manage::delete_folder(home, config, path)?;
                            }
                            for target in &targets {
                                manage::delete(home, config, target)?;
                            }
                            Ok(())
                        },
                        |()| None,
                    );
                }
            );
            let yes = gettext("_Delete");
            let dialog = ask(
                parent,
                &heading,
                &body.join("\n\n"),
                &yes,
                true,
                None,
                answer,
            );
            dialog.set_extra_child(check.as_ref());
            Some(dialog)
        }
        Request::DeleteFolder { path, inside } => {
            let name = path.last().cloned().unwrap_or_default();
            let heading = gettext("Delete the Folder {name}?").replace("{name}", &name);
            let mut body = vec![if inside.own.is_empty() {
                gettext(
                    "The folder and the folders in it are deleted. No session is deleted: they move one folder up.",
                )
            } else {
                gettext(
                    "The folder and the folders in it are deleted. The sessions in them move one folder up, unless they are deleted as well.",
                )
            }];
            if inside.others > 0 && !inside.own.is_empty() {
                body.push(config_hosts_stay(inside.others));
            }
            let check = sessions_too(&inside.own, false);
            let answer = glib::clone!(
                #[strong]
                check,
                move |_| {
                    let path = path.clone();
                    let targets = chosen(check.as_ref(), &inside.own);
                    change(
                        &hooks,
                        move |home, config| {
                            // First the folder, while its sessions still
                            // hold it; then the sessions, by their names.
                            manage::delete_folder(home, config, &path)?;
                            for target in &targets {
                                manage::delete(home, config, target)?;
                            }
                            Ok(())
                        },
                        |()| None,
                    );
                }
            );
            let yes = gettext("_Delete");
            let dialog = ask(
                parent,
                &heading,
                &body.join("\n\n"),
                &yes,
                true,
                None,
                answer,
            );
            dialog.set_extra_child(check.as_ref());
            Some(dialog)
        }
    }
}

/// Asks before the block of a host is deleted from ~/.ssh/config, with its
/// lines and the sessions that go through it, and deletes it. Where the file
/// was changed since it was read, it is read again and the question comes
/// again.
fn delete_config(parent: gtk::Widget, alias: String, hooks: Rc<Hooks>, note: Option<String>) {
    let editing = hooks.editing;
    glib::spawn_future_local(async move {
        let (home, config) = (paths().home(), paths().config());
        let name = alias.clone();
        let read = gio::spawn_blocking(move || {
            let found = manage::read_config_host(&home, &config, &name, editing)?;
            let plan = ssh_config_edit::plan_delete(&found)?;
            let through = manage::jump_references(&home, &config, &name);
            let tunnels = manage::tunnel_count(&config, &name);
            Ok::<_, String>((found, plan, through, tunnels))
        });
        let read = read.await;
        let (found, plan, through, tunnels) =
            match read.unwrap_or_else(|_| Err(gettext("The session could not be read."))) {
                Ok(read) => read,
                Err(reason) => {
                    let text = gettext("{name} cannot be deleted: {reason}")
                        .replace("{name}", &printable(&alias))
                        .replace("{reason}", &reason);
                    return (hooks.done)(Err(text));
                }
            };
        let mut body: Vec<String> = note.into_iter().collect();
        body.push(
            gettext("These lines are removed from {file}. Comments above and below them stay.")
                .replace("{file}", &shown_path(&found.path)),
        );
        if !ssh_config_edit::copied_already(&found) {
            let file = found.path.file_name().unwrap_or_default().to_string_lossy();
            body.push(
                gettext("A copy of the file is made first, beside it, as .{name}.lotse-backup-DATE. The last five copies are kept.")
                    .replace("{name}", &file),
            );
        }
        body.push(gettext(
            "Its folder, favorite mark, symbol and comment in sessions.toml are removed as well.",
        ));
        body.extend(plan.warnings.iter().cloned());
        if !through.is_empty() {
            let names: Vec<String> = through.iter().map(|n| printable(n)).collect();
            body.push(
                gettext(
                    "These sessions go through {name} as a jump host or SSH gateway: {sessions}",
                )
                .replace("{name}", &printable(&alias))
                .replace("{sessions}", &names.join(", ")),
            );
        }
        let dialog = adw::AlertDialog::builder()
            .heading(
                // Short: the heading is not wrapped.
                gettext("Delete {name}?").replace("{name}", &printable(&alias)),
            )
            .body(printable(&body.join("\n\n")))
            .build();
        let extra = gtk::Box::new(gtk::Orientation::Vertical, 12);
        extra.append(&lines_view(&numbered(&plan.before, '-')));
        // Its saved tunnels only with consent: unchecked at first.
        let with_tunnels = (tunnels > 0).then(|| {
            let text = gettext("Also remove its saved tunnels from tunnels.toml ({count})")
                .replace("{count}", &tunnels.to_string());
            let check = gtk::CheckButton::with_label(&text);
            extra.append(&check);
            check
        });
        dialog.set_extra_child(Some(&extra));
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response("delete", &gettext("_Delete"));
        dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        let question = std::cell::Cell::new(Some((found, plan)));
        let (again, hooks_answer) = (parent.clone(), hooks.clone());
        dialog.connect_response(None, move |_, response| {
            let Some((found, plan)) = question.take() else {
                return;
            };
            if response != "delete" {
                return;
            }
            let tunnels = with_tunnels.as_ref().is_some_and(|c| c.is_active());
            let (parent, hooks, alias) = (again.clone(), hooks_answer.clone(), alias.clone());
            glib::spawn_future_local(async move {
                let config = paths().config();
                let file = found.path.clone();
                let stamp = stamp();
                let work = gio::spawn_blocking(move || {
                    manage::delete_config_host(&config, &found, &plan, &stamp, tunnels)
                });
                let done = work.await;
                match done.unwrap_or_else(|_| Err(gettext("The change could not be made."))) {
                    Ok(Written::Done(backup)) => {
                        let mut text = gettext("{name} was deleted from {file}.")
                            .replace("{name}", &printable(&alias))
                            .replace("{file}", &shown_path(&file));
                        if let Some(backup) = backup {
                            text.push(' ');
                            text.push_str(
                                &gettext("A copy is at {file}.")
                                    .replace("{file}", &shown_path(&backup)),
                            );
                        }
                        (hooks.done)(Ok(Some(text)));
                    }
                    Ok(Written::Changed) => {
                        let note = gettext(
                            "The file was changed meanwhile. It was read again; nothing was deleted yet.",
                        );
                        delete_config(parent, alias, hooks, Some(note));
                    }
                    Err(reason) => (hooks.done)(Err(reason)),
                }
            });
        });
        dialog.present(Some(&parent));
        (hooks.asked)(&dialog);
    });
}

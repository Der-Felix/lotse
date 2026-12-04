// SPDX-License-Identifier: GPL-3.0-or-later
//! Questions of an RDP connection to the user.

use adw::prelude::*;

use super::known::Known;
use super::proto::MAX_SHORT;
use super::secret::Secret;
use super::session::Certificate;
use crate::i18n::gettext;

/// SHA-256 as pairs of digits, eight to a line.
fn grouped(fingerprint: &str) -> String {
    let digits: Vec<char> = fingerprint
        .chars()
        .filter(char::is_ascii_hexdigit)
        .collect();
    let pairs: Vec<String> = digits.chunks(2).map(|c| c.iter().collect()).collect();
    let lines: Vec<String> = pairs.chunks(8).map(|line| line.join(":")).collect();
    lines.join("\n")
}

/// The server chooses these texts: no lines of its own, no endless ones.
fn limited(text: &str) -> String {
    let clean = text.chars().filter(|c| !c.is_control() || *c == '\n');
    clean.take(200).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trust {
    No,
    Once,
    Always,
}

/// Asks about a certificate that is not known yet, or not the known one.
pub fn certificate(
    question: &Certificate,
    known: &Known,
    help: crate::help::Topic,
    answer: impl FnOnce(Trust) + 'static,
) -> adw::AlertDialog {
    let host = question.host.replace(char::is_control, " ");
    let place = format!("{}:{}", limited(&host), question.port);
    let changed = matches!(known, Known::Changed(_));
    let heading = if changed {
        gettext("The Certificate Has Changed")
    } else {
        gettext("Unknown Certificate")
    };
    let intro = if changed {
        gettext(
            "The server {place} shows another certificate than before. Somebody may be intercepting the connection. Continue only if you know why it changed.",
        )
    } else {
        gettext(
            "You connect to {place} for the first time. Compare the fingerprint with the one on the server.",
        )
    };
    let mut body = intro.replace("{place}", &place);
    let mut field = |name: String, text: &str| {
        if !text.is_empty() {
            let text = limited(text);
            body += &format!("\n\n{name}\n{text}");
        }
    };
    field(
        gettext("Fingerprint (SHA-256):"),
        &grouped(&question.fingerprint),
    );
    if let Known::Changed(old) = known {
        field(gettext("Previous fingerprint:"), &grouped(old));
    }
    let line = |text: &str| text.replace(char::is_control, " ");
    field(gettext("Issued to:"), &line(&question.subject));
    field(gettext("Issued by:"), &line(&question.issuer));
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .extra_child(&crate::help::link(help))
        .build();
    dialog.add_response("no", &gettext("_Cancel"));
    dialog.add_response("once", &gettext("Connect _Once"));
    dialog.add_response("always", &gettext("_Trust and Connect"));
    if changed {
        for response in ["once", "always"] {
            dialog.set_response_appearance(response, adw::ResponseAppearance::Destructive);
        }
    }
    dialog.set_default_response(Some("no"));
    dialog.set_close_response("no");
    let answer = std::cell::Cell::new(Some(answer));
    dialog.connect_response(None, move |_, response| {
        if let Some(answer) = answer.take() {
            answer(match response {
                "once" => Trust::Once,
                "always" => Trust::Always,
                _ => Trust::No,
            });
        }
    });
    dialog
}

pub struct Login {
    pub user: String,
    pub domain: String,
    pub password: Secret,
    pub save: bool,
}

/// Splits `DOMAIN\user`, the usual Windows notation.
fn split_user(user: &str, domain: &str) -> (String, String) {
    match user.split_once('\\') {
        Some((prefix, user)) => (user.to_owned(), prefix.to_owned()),
        None => (user.to_owned(), domain.to_owned()),
    }
}

/// Asks for user and password. `None` means that the user cancelled.
/// `domain` is `None` for servers that know none; the user is then taken as
/// it is typed. `user` is `None` for servers that ask for a password only,
/// such as VNC.
pub fn login(
    place: &str,
    user: Option<&str>,
    domain: Option<&str>,
    failed: bool,
    can_save: bool,
    help: crate::help::Topic,
    answer: impl FnOnce(Option<Login>) + 'static,
) -> adw::AlertDialog {
    let needs_user = user.is_some();
    let user_row = adw::EntryRow::builder()
        .title(gettext("User"))
        .text(user.unwrap_or_default())
        .visible(needs_user)
        .build();
    let domain_row = adw::EntryRow::builder()
        .title(gettext("Domain (optional)"))
        .text(domain.unwrap_or_default())
        .visible(domain.is_some())
        .build();
    let windows = domain.is_some();
    let password_row = adw::PasswordEntryRow::builder()
        .title(gettext("Password"))
        .activates_default(true)
        .build();
    let save_row = adw::SwitchRow::builder()
        .title(gettext("Save in the keyring"))
        .visible(can_save)
        .build();
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    list.append(&user_row);
    list.append(&domain_row);
    list.append(&password_row);
    list.append(&save_row);
    let extra = gtk::Box::new(gtk::Orientation::Vertical, 6);
    extra.append(&list);
    extra.append(&crate::help::link(help));
    let body = if failed {
        gettext("The server refused the last login. Password for {place}:")
    } else {
        gettext("Password for {place}:")
    };
    let dialog = adw::AlertDialog::builder()
        .heading(gettext("Log In"))
        .body(body.replace("{place}", place))
        .extra_child(&extra)
        .build();
    dialog.add_response("cancel", &gettext("_Cancel"));
    dialog.add_response("login", &gettext("_Log In"));
    dialog.set_response_appearance("login", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("login"));
    dialog.set_close_response("cancel");

    let check = {
        let dialog = dialog.downgrade();
        let rows = (
            user_row.downgrade(),
            domain_row.downgrade(),
            password_row.downgrade(),
        );
        move || {
            let (Some(dialog), Some(user), Some(domain), Some(password)) = (
                dialog.upgrade(),
                rows.0.upgrade(),
                rows.1.upgrade(),
                rows.2.upgrade(),
            ) else {
                return;
            };
            let fits = |len: usize| len <= MAX_SHORT;
            let typed = if windows {
                split_user(&user.text(), "").0
            } else {
                user.text().to_string()
            };
            let ok = (!typed.is_empty() || !needs_user)
                && fits(user.text().len())
                && fits(domain.text().len())
                && !password.text().is_empty()
                && fits(password.text().len());
            dialog.set_response_enabled("login", ok);
        }
    };
    check();
    for row in [
        user_row.upcast_ref::<gtk::Editable>(),
        domain_row.upcast_ref(),
        password_row.upcast_ref(),
    ] {
        let check = check.clone();
        row.connect_changed(move |_| check());
    }
    dialog.set_focus(Some(if user == Some("") {
        user_row.upcast_ref::<gtk::Widget>()
    } else {
        password_row.upcast_ref()
    }));
    let answer = std::cell::Cell::new(Some(answer));
    dialog.connect_response(None, move |_, response| {
        let login = (response == "login").then(|| {
            let (user, domain) = if windows {
                split_user(&user_row.text(), &domain_row.text())
            } else {
                (user_row.text().to_string(), String::new())
            };
            Login {
                user,
                domain,
                password: Secret::new(password_row.text().to_string()),
                save: save_row.is_active(),
            }
        });
        password_row.set_text("");
        if let Some(answer) = answer.take() {
            answer(login);
        }
    });
    dialog
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_user_notation() {
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!(split_user("DOM\\me", "x"), pair("me", "DOM"));
        assert_eq!(split_user("me@dom.example", ""), pair("me@dom.example", ""));
        assert_eq!(split_user("me", "DOM"), pair("me", "DOM"));
    }

    #[test]
    fn fingerprints_are_grouped() {
        let text = grouped(&"ab:".repeat(32));
        assert_eq!(text.lines().count(), 4);
        assert_eq!(text.lines().next(), Some("ab:ab:ab:ab:ab:ab:ab:ab"));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab with the files of an FTP or FTPS server, in the browser of SFTP.
//!
//! Before it connects: a warning for FTP without encryption, the password
//! from the password store or from the user, and for FTPS the question about
//! a certificate that the system does not trust. Nothing of this blocks the
//! main thread; the password goes only to the password store and the server.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gio, glib};
use lotse_core::plain::Ftp;
use lotse_core::platform::Account;
use lotse_core::rdp::known::{self, Known, Service};
use lotse_core::rdp::secret::Secret;

use crate::files_view::FilesView;
use crate::ftp::{Client, ConnectError, Params};
use crate::i18n::gettext;
use crate::io;
use crate::platform::{self, paths};
use crate::question::{Look, Question};
use crate::rdp::dialogs::{self, Trust};
use crate::rdp::session::Certificate;
use crate::sftp;
use crate::sftp_browser::SftpBrowser;

/// What the tab shows above the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Waiting for the user or the server.
    Connecting,
    Connected,
    /// Not connected; the button connects again.
    Stopped,
}

pub struct FtpTab {
    root: gtk::Stack,
    status: adw::StatusPage,
    connect: gtk::Button,
    browser: SftpBrowser,
    /// The two columns around the browser.
    files: Rc<FilesView>,
    ftp: RefCell<Ftp>,
    state: Cell<State>,
    /// The question that is open, for the tests and to close it with the tab.
    question: glib::WeakRef<Question>,
    on_change: RefCell<Option<Box<dyn Fn()>>>,
    closed: Cell<bool>,
    /// The login under way, ended with the tab.
    login: RefCell<Option<tokio::task::AbortHandle>>,
}

/// The tab, unless it is gone or closed: then nothing more is asked or done.
fn live(weak: &std::rc::Weak<FtpTab>) -> Option<Rc<FtpTab>> {
    weak.upgrade().filter(|this| !this.closed.get())
}

fn account(ftp: &Ftp) -> Account {
    Account {
        service: Service::Ftp,
        host: ftp.host.clone(),
        port: ftp.port,
        user: ftp.login_name().to_owned(),
        domain: String::new(),
    }
}

impl FtpTab {
    pub fn new(ftp: &Ftp) -> Rc<Self> {
        let browser = SftpBrowser::new(Box::new(|| None));
        browser.without_terminal();
        let connect = crate::widgets::button(crate::icons::REFRESH, &gettext("_Connect"));
        connect.set_halign(gtk::Align::Center);
        connect.add_css_class("pill");
        let status = adw::StatusPage::builder()
            .icon_name(crate::icons::FOLDER_REMOTE)
            .child(&connect)
            .build();
        let root = gtk::Stack::new();
        root.add_named(&status, Some("status"));
        let files = FilesView::new(&browser);
        root.add_named(files.widget(), Some("files"));
        root.set_visible_child_name("status");
        let this = Rc::new(Self {
            root,
            status,
            connect,
            browser,
            files,
            ftp: RefCell::new(ftp.clone()),
            state: Cell::new(State::Stopped),
            question: glib::WeakRef::new(),
            on_change: RefCell::default(),
            closed: Cell::new(false),
            login: RefCell::default(),
        });
        let weak = Rc::downgrade(&this);
        this.connect.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.start();
            }
        });
        let weak = Rc::downgrade(&this);
        this.browser.connect_changed(move || {
            if let Some(this) = weak.upgrade() {
                this.changed();
            }
        });
        this
    }

    pub fn widget(&self) -> &gtk::Stack {
        &self.root
    }

    pub fn browser(&self) -> &SftpBrowser {
        &self.browser
    }

    pub fn files(&self) -> &Rc<FilesView> {
        &self.files
    }

    pub fn state(&self) -> State {
        self.state.get()
    }

    pub fn is_secure(&self) -> bool {
        self.ftp.borrow().secure
    }

    /// Called when the state or the transfers change.
    pub fn connect_changed(&self, f: impl Fn() + 'static) {
        *self.on_change.borrow_mut() = Some(Box::new(f));
    }

    fn changed(&self) {
        if let Some(f) = &*self.on_change.borrow() {
            f();
        }
    }

    /// The tab is gone: transfers end, and no question stays open.
    pub fn close(&self) {
        self.closed.set(true);
        if let Some(login) = self.login.take() {
            login.abort();
        }
        if let Some(question) = self.question.upgrade() {
            question.force_close();
        }
        self.browser.close();
    }

    fn set_state(&self, state: State, text: &str) {
        self.state.set(state);
        let (title, files) = match state {
            State::Connecting => (gettext("Connecting…"), false),
            State::Connected => (String::new(), true),
            State::Stopped => (gettext("Not Connected"), false),
        };
        self.status.set_title(&title);
        self.status.set_description(Some(text));
        self.connect.set_visible(state == State::Stopped);
        self.root
            .set_visible_child_name(if files { "files" } else { "status" });
        self.changed();
    }

    fn ask(&self, dialog: &Question) {
        self.question.set(Some(dialog));
        dialog.present(Some(&self.root));
    }

    /// Connects, after the questions that are needed.
    pub fn start(self: &Rc<Self>) {
        if self.closed.get() || self.state.get() != State::Stopped {
            return;
        }
        self.set_state(State::Connecting, "");
        if self.is_secure() {
            self.find_password();
            return;
        }
        let place = place(&self.ftp.borrow());
        // A question of the tab as the others, with its "?" (GitHub issue 35).
        let dialog = Question::new(&gettext("Connect Without Encryption?"), crate::help::FTP);
        dialog.set_body(
            &gettext(
                "FTP sends the password and all files readable over the network to {place}. Anybody on the way can read and change them. Use FTPS or SFTP where the server offers it.",
            )
            .replace("{place}", &place),
        );
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response("connect", &gettext("Connect _Unencrypted"));
        dialog.set_response_look("connect", Look::Destructive);
        dialog.set_default_response("cancel");
        dialog.set_close_response("cancel");
        let weak = Rc::downgrade(self);
        dialog.connect_response(move |_, response| {
            let Some(this) = live(&weak) else { return };
            if response == "connect" {
                this.find_password();
            } else {
                this.set_state(
                    State::Stopped,
                    &gettext("Not connected: the connection would not be encrypted."),
                );
            }
        });
        self.ask(&dialog);
    }

    /// From the password store; an anonymous login needs none.
    fn find_password(self: &Rc<Self>) {
        let ftp = self.ftp.borrow().clone();
        if ftp.user.is_empty() {
            self.connect_with(Secret::new(String::new()), false, true);
            return;
        }
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let account = account(&ftp);
            let found = gio::spawn_blocking(move || platform::passwords().lookup(&account))
                .await
                .ok()
                .flatten();
            let Some(this) = live(&weak) else { return };
            match found {
                Some(password) => this.connect_with(password, false, true),
                None => this.ask_password(false),
            }
        });
    }

    fn ask_password(self: &Rc<Self>, failed: bool) {
        let ftp = self.ftp.borrow().clone();
        let weak = Rc::downgrade(self);
        let dialog = dialogs::login(
            &place(&ftp),
            Some(&ftp.user),
            None,
            failed,
            true,
            crate::help::FTP,
            move |login| {
                let Some(this) = live(&weak) else { return };
                match login {
                    Some(login) => {
                        this.ftp.borrow_mut().user = login.user;
                        this.connect_with(login.password, login.save, false);
                    }
                    None => this.set_state(State::Stopped, ""),
                }
            },
        );
        self.ask(&dialog);
    }

    /// `stored`: the password came from the password store, so a refusal asks
    /// the user instead of failing.
    fn connect_with(self: &Rc<Self>, password: Secret, save: bool, stored: bool) {
        let ftp = self.ftp.borrow().clone();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let trusted = if ftp.secure {
                let (dir, host, port) = (paths().config(), ftp.host.clone(), ftp.port);
                let found =
                    gio::spawn_blocking(move || known::accepted(Service::Ftp, &dir, &host, port))
                        .await;
                match found {
                    Ok(Ok(found)) => found,
                    Ok(Err(problem)) => {
                        if let Some(this) = live(&weak) {
                            this.set_state(State::Stopped, &problem);
                        }
                        return;
                    }
                    Err(_) => None,
                }
            } else {
                None
            };
            let Some(this) = live(&weak) else { return };
            this.try_connect(password, save, stored, trusted);
        });
    }

    fn try_connect(
        self: &Rc<Self>,
        password: Secret,
        save: bool,
        stored: bool,
        trusted: Option<String>,
    ) {
        let ftp = self.ftp.borrow().clone();
        let params = Params {
            host: ftp.host.clone(),
            port: ftp.port,
            user: ftp.login_name().to_owned(),
            password: password.clone(),
            secure: ftp.secure,
            trusted,
            features: true,
        };
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let started = io::start(Client::connect(params));
            let result = match started {
                Some(handle) => {
                    if let Some(this) = live(&weak) {
                        *this.login.borrow_mut() = Some(handle.abort_handle());
                    }
                    handle.await.ok()
                }
                None => None,
            };
            let Some(this) = live(&weak) else { return };
            this.login.take();
            match result {
                Some(Ok(client)) => {
                    if save {
                        this.save_password(password);
                    }
                    this.browser.set_client(sftp::Client::Ftp(client));
                    this.set_state(State::Connected, "");
                    this.browser.start_or_reload();
                }
                Some(Err(ConnectError::Certificate {
                    fingerprint,
                    reason,
                })) => this.ask_certificate(fingerprint, &reason, password, save, stored),
                Some(Err(ConnectError::Login(text))) => {
                    // Still connecting while the user is asked; for a
                    // refused anonymous login, the server says why.
                    if ftp.user.is_empty() {
                        this.status.set_description(Some(&text));
                    }
                    this.ask_password(true);
                }
                Some(Err(ConnectError::Other(error))) => {
                    this.set_state(State::Stopped, &error.message());
                }
                None => this.set_state(State::Stopped, &sftp::Error::Closed.message()),
            }
        });
    }

    fn save_password(&self, password: Secret) {
        let account = account(&self.ftp.borrow());
        glib::spawn_future_local(async move {
            let stored =
                gio::spawn_blocking(move || platform::passwords().store(&account, &password)).await;
            if !matches!(stored, Ok(true)) {
                glib::g_message!("lotse", "the password could not be stored");
            }
        });
    }

    fn ask_certificate(
        self: &Rc<Self>,
        fingerprint: String,
        reason: &str,
        password: Secret,
        save: bool,
        stored: bool,
    ) {
        let ftp = self.ftp.borrow().clone();
        let weak = Rc::downgrade(self);
        let reason = reason.to_owned();
        glib::spawn_future_local(async move {
            let (dir, host, print) = (paths().config(), ftp.host.clone(), fingerprint.clone());
            let port = ftp.port;
            let known = gio::spawn_blocking(move || {
                known::check_for(Service::Ftp, &dir, &host, port, &print)
            })
            .await;
            let Some(this) = live(&weak) else { return };
            let known = match known {
                Ok(Ok(Known::Same)) | Ok(Ok(Known::New)) => Known::New,
                Ok(Ok(changed)) => changed,
                Ok(Err(problem)) => {
                    this.set_state(State::Stopped, &problem);
                    return;
                }
                Err(_) => {
                    this.set_state(State::Stopped, &sftp::Error::Closed.message());
                    return;
                }
            };
            let question = Certificate {
                host: ftp.host.clone(),
                port: ftp.port,
                fingerprint: fingerprint.clone(),
                subject: String::new(),
                issuer: String::new(),
            };
            let weak = Rc::downgrade(&this);
            let dialog = dialogs::certificate(&question, &known, crate::help::FTP, move |trust| {
                let Some(this) = live(&weak) else { return };
                match trust {
                    Trust::No => this.set_state(
                        State::Stopped,
                        &gettext("The certificate was not accepted."),
                    ),
                    Trust::Once => {
                        this.try_connect(password, save, stored, Some(fingerprint));
                    }
                    Trust::Always => this.trust(fingerprint, password, save, stored),
                }
            });
            // What the system found wrong, in its own words.
            let body = dialog.body();
            let line = reason.replace(char::is_control, " ");
            let line: String = line.chars().take(200).collect();
            dialog.set_body(&format!(
                "{body}\n\n{}\n{line}",
                gettext("The system says:")
            ));
            this.ask(&dialog);
        });
    }

    fn trust(self: &Rc<Self>, fingerprint: String, password: Secret, save: bool, stored: bool) {
        let ftp = self.ftp.borrow().clone();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let (dir, print) = (paths().config(), fingerprint.clone());
            let done = gio::spawn_blocking(move || {
                known::trust_for(Service::Ftp, &dir, &ftp.host, ftp.port, &print)
            })
            .await;
            let Some(this) = live(&weak) else { return };
            match done {
                Ok(Ok(())) => this.try_connect(password, save, stored, Some(fingerprint)),
                Ok(Err(problem)) => this.set_state(State::Stopped, &problem),
                Err(_) => this.set_state(State::Stopped, &sftp::Error::Closed.message()),
            }
        });
    }
}

/// "user@host:port" for the questions, printable.
fn place(ftp: &Ftp) -> String {
    let host = ftp.host.replace(char::is_control, " ");
    let user = ftp.login_name().replace(char::is_control, " ");
    format!("{user}@{host}:{}", ftp.port)
}

#[cfg(test)]
impl FtpTab {
    pub fn question(&self) -> Option<Question> {
        self.question.upgrade()
    }

    pub fn status_text(&self) -> String {
        format!(
            "{} {}",
            self.status.title(),
            self.status.description().unwrap_or_default()
        )
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Main window: toolbar, quick-connect row, sidebar, tabs and status bar.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::{gio, glib};

use crate::export_dialog::ExportDialog;
use crate::extras::Extras;
use crate::files_view::{FilesView, Server};
use crate::forwards;
use crate::ftp_tab::{FtpTab, State as FtpState};
use crate::gateway_link;
use crate::helpers::{KeyDialog, ping_dialog, show_public_key};
use crate::home::Home;
use crate::i18n::gettext;
use crate::import_dialog::{self, ImportDialog, Source as ImportSource};
use crate::io;
use crate::multi_exec::{Band, Chooser};
use crate::new_session::NewSessionDialog;
use crate::plain::{Ftp, Link, Plain};
use crate::platform::{self, paths};
use crate::ports::PortsDialog;
use crate::preferences::{self, Preferences};
use crate::rail::{self, Rail};
use crate::rdp::profile::{self, Profile};
use crate::rdp::tab::RdpTab;
use crate::sessions::Host;
use crate::settings::{
    self, Scheme, Settings, TerminalColors, Toolbar as ToolbarSize, WindowButtons,
};
use crate::sftp_browser::SftpBrowser;
use crate::sidebar::{self, SessionList};
use crate::sidebar::{Request, Selected};
use crate::split::{self, Split};
use crate::ssh::{self, Endpoint, Target};
use crate::ssh_config::printable;
use crate::ssh_config_edit;
use crate::ssh_masters::{self, Found};
use crate::store::{NewSession, Saved};
use crate::suggest::Suggestions;
use crate::tabstrip::{Kind, TabStrip};
use crate::terminal::{Command, Terminal};
use crate::terminal::{Look, Source};
use crate::terminal_log::{self, Log};
use crate::terminal_view::{self, TerminalView};
use crate::theme;
use crate::toolbar::{self, Toolbar};
use crate::tree_actions;
use crate::tunnel_dialog::TunnelDialog;
use lotse_core::gateway::Gateway;
use lotse_core::helpers;

thread_local! {
    /// Not an action of the window: these can be activated from outside.
    static WINDOWS: RefCell<Vec<Weak<MainWindow>>> = RefCell::default();
    /// A signal asked for the end.
    static ENDING: Cell<bool> = const { Cell::new(false) };
    /// What is new was looked for, once a run (decision 389).
    static NEWS_CHECKED: Cell<bool> = const { Cell::new(false) };
}

/// Shows the window, or opens one unless the program is about to end.
pub fn activate(app: &adw::Application) {
    match app.active_window() {
        Some(window) => window.present(),
        None if ENDING.get() => {}
        None => MainWindow::new(app).present(),
    }
}

/// The option that opens a session by its name.
pub const CONNECT_OPTION: &str = "connect";

/// In the process that was started, before it hands over to the running
/// program: whether `--connect` names a session. Nothing is shown yet, so
/// reading the files here blocks no window.
pub fn local_options(options: &glib::VariantDict) -> std::ops::ControlFlow<glib::ExitCode> {
    use std::ops::ControlFlow;
    let Ok(Some(name)) = options.lookup::<String>(CONNECT_OPTION) else {
        return ControlFlow::Continue(());
    };
    let tree = crate::sessions::load(&paths().home(), &paths().config());
    if tree.host_named(&name).is_some() {
        return ControlFlow::Continue(());
    }
    let text =
        gettext("lotse: there is no session named “{name}”.").replace("{name}", &printable(&name));
    eprintln!("{text}");
    ControlFlow::Break(glib::ExitCode::FAILURE)
}

/// In the running program: opens the window, and the session that
/// `--connect` names.
pub fn command_line(app: &adw::Application, line: &gio::ApplicationCommandLine) -> glib::ExitCode {
    activate(app);
    let name = line.options_dict().lookup::<String>(CONNECT_OPTION);
    if let Ok(Some(name)) = name {
        let window = app.active_window();
        let this = WINDOWS.with_borrow(|all| {
            all.iter()
                .filter_map(Weak::upgrade)
                .find(|w| window.as_ref() == Some(w.window.upcast_ref()))
        });
        if let Some(this) = this {
            this.connect_by_name(name);
        }
    }
    glib::ExitCode::SUCCESS
}

/// Application-wide setup: stylesheet and keyboard shortcuts.
pub fn startup(app: &adw::Application) {
    // Not in tests, which share one folder.
    #[cfg(not(test))]
    crate::sftp_browser::clear_drag_cache();
    crate::opened::clear_left();
    theme::install();
    // X11 has the icon of a window from the window itself (GitHub issue 60).
    gtk::Window::set_default_icon_name(crate::APP_ID);
    theme::apply_scheme(Scheme::default());
    platform::watch_end_signals(move || {
        ENDING.set(true);
        for this in WINDOWS.take().iter().filter_map(Weak::upgrade) {
            // Not a close request: that only closes a dialog, if there is one.
            this.tear_down();
            this.window.destroy();
        }
    });
    // The defaults; settings.toml may change them (apply_settings).
    toolbar::apply_shortcuts(app, &BTreeMap::new());
}

/// The tools for what is selected in the tree.
#[derive(Debug, Clone, Copy)]
enum Tool {
    Ping,
    Port,
    Folder,
    FolderSymbol,
}

/// From this many sessions on, opening a folder asks first.
const MANY_SESSIONS: usize = 10;
/// Recordings of one session that may start in the same second.
const MAX_NUMBERED: u32 = 100;

/// Where the output of a terminal is recorded.
enum Place {
    /// A file the user chose.
    File(PathBuf),
    /// The folder of a session, with its name and the time of the start.
    Folder(PathBuf, String, String),
}

/// The first of `base`, `base (2)`, `base (3)`, ... that is not `taken`.
fn unique_title(base: &str, taken: &[String]) -> String {
    let mut title = base.to_owned();
    let mut number = 2;
    while taken.contains(&title) {
        title = format!("{base} ({number})");
        number += 1;
    }
    title
}

/// What the window knows about one tab.
struct Session {
    page: adw::TabPage,
    /// Alias or address for SSH tabs, key of the profile for RDP tabs, used for
    /// the dots in the tree.
    alias: Option<String>,
    /// Text for the status bar.
    label: String,
    running: Cell<bool>,
    /// Whether the shared connection of an SSH tab answered when it was last
    /// asked. `None` where that cannot be asked: the process then stands for it.
    connected: Cell<Option<bool>>,
    rdp: Option<Rc<RdpTab>>,
    terminal: Option<Rc<dyn Terminal>>,
    /// What a terminal tab shows around its terminal.
    view: Option<Rc<TerminalView>>,
    /// What runs in the terminal, to start it again.
    /// Replaced before ssh starts where ssh -G named jump hosts.
    command: RefCell<Option<Command>>,
    /// Of an SSH tab, in `masters`.
    master: Option<u64>,
    /// The SFTP browser of an SSH tab, once it was shown, or the content of
    /// an SFTP tab.
    browser: RefCell<Option<SftpBrowser>>,
    kind: Kind,
    /// Of an SFTP tab: its login terminal and its files.
    files: Option<gtk::Stack>,
    /// Of an SFTP tab: the two columns of its files. Held so that they live
    /// as long as the tab; their widgets hold them weakly only.
    #[cfg_attr(not(test), allow(dead_code))]
    files_view: Option<Rc<FilesView>>,
    /// Of an FTP or FTPS tab.
    ftp: Option<Rc<FtpTab>>,
    /// The user chose "Sessions" in the sidebar for this tab; it stays so.
    sessions_chosen: Cell<bool>,
    /// The sidebar has turned to the files of this connection once; again
    /// only after the connection was lost.
    files_offered: Cell<bool>,
    /// What the stored session says about its terminal and its files.
    extras: Extras,
    /// SSH and SFTP: where ssh connects to, as its configuration says.
    endpoint: RefCell<Option<Endpoint>>,
    /// SSH: the jump hosts in their order, as ssh -G says them.
    jumps: RefCell<Vec<String>>,
    /// SSH: the LogLevel of the target, as ssh -G says it.
    log_level: RefCell<Option<String>>,
    /// Since when the connection stands, for the status bar.
    since: Cell<Option<Instant>>,
    /// The shared connection answered once.
    was_up: Cell<bool>,
    /// SSH: the notice shown before ssh starts, shown again when it starts
    /// again in the same tab.
    notice: RefCell<Option<String>>,
    /// SSH: the load of the server, as far as it was asked.
    load: RefCell<LoadState>,
    /// RDP and VNC: the way through an SSH gateway.
    gateway: Option<Rc<gateway_link::Link>>,
    /// How the session of the tab is opened once more, beside it (GitHub
    /// issue 42). `None` for kinds that are not opened twice.
    again: RefCell<Option<Again>>,
    /// What the dialog shows to save the connection of the tab as a
    /// session, "Bookmark This Session…" (GitHub issue 46). `None` for a
    /// local terminal.
    bookmark: RefCell<Option<NewSession>>,
    /// Where an RDP tab shows the files of its computer over SSH (GitHub
    /// issue 48); `None` for any other tab.
    files_target: RefCell<Option<Target>>,
    /// The login for them, once the user asked for it.
    files_login: RefCell<Option<crate::sftp::Start>>,
    /// What the sidebar shows before: "Connect over SSH".
    files_offer: RefCell<Option<gtk::Widget>>,
}

/// What "Split With Same Session" opens: the session of a tab once more.
#[derive(Clone, Debug)]
enum Again {
    /// SSH, as it was opened: over the shared connection where there is one.
    Ssh(Target),
    /// Telnet.
    Plain(Plain),
    /// A local terminal: its command again.
    Local(Command),
}

impl Session {
    /// Whether the connection stands: the shared connection answers, or
    /// where that cannot be asked, ssh runs.
    fn is_up(&self) -> bool {
        self.running.get() && self.connected.get() != Some(false)
    }

    /// Notes when the connection came up or went away.
    fn note_up(&self) {
        let up = self.is_up();
        match (up, self.since.get()) {
            (true, None) => self.since.set(Some(Instant::now())),
            (false, Some(_)) => self.since.set(None),
            _ => {}
        }
        if self.connected.get() == Some(true) {
            self.was_up.set(true);
        }
    }

    /// Whether this is an SSH tab, the only kind that has files to browse in
    /// the sidebar.
    fn is_ssh(&self) -> bool {
        self.kind == Kind::Ssh
    }

    /// An RDP tab whose computer may have its files shown over SSH.
    fn offers_ssh_files(&self) -> bool {
        self.files_target.borrow().is_some()
    }

    /// What the sidebar shows of the files of this tab, once it showed them.
    fn files_widget(&self) -> Option<gtk::Widget> {
        if let Some(browser) = &*self.browser.borrow() {
            return Some(browser.widget().clone().upcast());
        }
        self.files_offer.borrow().clone()
    }

    /// What the dots show. The ssh of an SFTP tab leaves once the shared
    /// connection stands; that connection is what counts there.
    fn shows_connected(&self) -> bool {
        if self.kind == Kind::Sftp {
            return self.connected.get() == Some(true);
        }
        self.running.get() && self.connected.get().unwrap_or(true)
    }

    /// An SFTP tab where connections cannot be shared (Windows): its files
    /// log in by themselves (`files_start`), without the login terminal.
    fn files_log_in(&self) -> bool {
        self.kind == Kind::Sftp && platform::ssh().sharing().is_err()
    }

    /// The command as its process is started; `command` keeps the plain one,
    /// which the files read (`files_start`). The ssh of an SFTP tab (-N)
    /// leaves once the connection stands. The connection it forks leaves
    /// the terminal's session only a moment later, and the hangup that the
    /// leaving ssh sends to its group used to end it now and then: it is
    /// ignored (`keep_on_hangup`). Closing the tab ends the group with
    /// SIGTERM all the same.
    fn to_start(&self, command: Command) -> Command {
        if self.kind == Kind::Sftp {
            platform::ssh().keep_on_hangup(command)
        } else {
            command
        }
    }
}

/// How the files of an SSH or SFTP tab connect: through its shared
/// connection, or where none can be shared, with a login of their own that
/// asks what ssh asks in a dialog (askpass).
fn files_start(
    master: Option<u64>,
    session: &std::rc::Weak<Session>,
) -> Option<crate::sftp::Start> {
    if let Some(path) = master.and_then(ssh_masters::path) {
        return platform::ssh().sftp_command(&path).map(Into::into);
    }
    let session = session.upgrade()?;
    let tab = session.command.borrow().as_ref()?.argv.clone();
    let argv = platform::ssh().sftp_login_command(&tab)?;
    let mut stations = session.jumps.borrow().clone();
    stations.push(tab.last()?.clone());
    let env = crate::askpass::serving()
        .map(|socket| crate::askpass::environment(&socket, &crate::carriers::askpass_program()))
        .unwrap_or_default();
    Some(crate::sftp::Start {
        argv,
        env,
        login: Some((session.label.clone(), stations)),
    })
}

/// The socket at which the files of an RDP tab ask what ssh asks: on
/// Windows the pipe of Lotse, elsewhere one beside the shared connections.
async fn files_askpass(control_dir: Option<PathBuf>) -> Option<PathBuf> {
    if cfg!(windows) {
        return crate::askpass::serving();
    }
    let dir = control_dir?;
    let bound = gio::spawn_blocking(move || crate::askpass::bind(&dir)).await;
    let (socket, listener) = bound.ok()?.ok()?;
    crate::askpass::serve_on(listener);
    Some(socket)
}

/// How often shared connections are asked whether they are alive.
const CHECK_INTERVAL: Duration = Duration::from_secs(2);
/// A connection that takes longer to answer counts as gone.
const CHECK_TIME: Duration = Duration::from_secs(3);
/// How often the load of the server of the selected SSH tab is asked.
const LOAD_INTERVAL: Duration = Duration::from_secs(5);
/// How long that may take.
const LOAD_TIME: Duration = Duration::from_secs(4);
/// How long the notice of a way through SSH may take to be shown, at most.
const NOTICE_TIME: Duration = Duration::from_secs(2);

type SettingsChange = Box<dyn Fn(&mut Settings)>;

/// How the files of a tab are reached, for another browser of them.
type FilesSource = Rc<dyn Fn() -> Option<crate::sftp::Start>>;

pub struct MainWindow {
    window: adw::ApplicationWindow,
    tabs: adw::TabView,
    strip: TabStrip,
    split: Split,
    /// The start page, shown instead of the tabs when its tab is chosen.
    home: Rc<Home>,
    /// The tabs or the start page.
    views: gtk::Stack,
    /// Keys of the sessions opened last, newest first.
    recent: RefCell<Vec<String>>,
    sidebar: gtk::Box,
    side: Sidebar,
    toolbar: Toolbar,
    /// Tunneling, of the toolbar.
    #[cfg_attr(not(test), expect(dead_code, reason = "asked by tests"))]
    tunnel_button: gtk::Button,
    /// The orientation that the Split button turns on.
    split_orientation: Cell<gtk::Orientation>,
    /// "Split With Same Session": the next tab of this kind goes into the
    /// second pane, beside this tab (GitHub issue 42).
    split_next: RefCell<Option<(gtk::Orientation, adw::TabPage, Kind)>>,
    quick_entry: gtk::Entry,
    /// The row of the quick-connect field, which can be hidden.
    quick_bar: gtk::Box,
    suggestions: Suggestions,
    sessions: SessionList,
    toasts: adw::ToastOverlay,
    status_dot: gtk::Label,
    status_target: gtk::Label,
    status_details: gtk::Label,
    /// How long the connection of an SSH tab stands.
    status_time: gtk::Label,
    /// SSH and SFTP: the user, and the tunnels that run.
    status_user: gtk::Label,
    status_tunnels: gtk::Label,
    /// SSH, when switched on: CPU, memory, network and disk of the server.
    status_load: [gtk::Label; 4],
    status_count: gtk::Label,
    /// Parts around the tab that are hidden in fullscreen.
    chrome: Vec<gtk::Widget>,
    sidebar_before: Cell<bool>,
    /// Fullscreen was asked for by an RDP tab.
    rdp_fullscreen: Cell<bool>,
    open: RefCell<Vec<Rc<Session>>>,
    /// Keeps this alive until the window closes.
    keep_alive: RefCell<Option<Rc<Self>>>,
    /// The shared connections are being asked whether they are alive.
    checking: Cell<bool>,
    settings: RefCell<Settings>,
    /// Only to look at it; it belongs to the window that shows it.
    paste_question: glib::WeakRef<adw::AlertDialog>,
    /// The tabs whose terminals share their input, while MultiExec is on.
    /// Never stored.
    multi: RefCell<Vec<adw::TabPage>>,
    /// MultiExec paused: what is typed goes only to its own terminal
    /// (GitHub issue 47).
    multi_alone: Cell<bool>,
    multi_band: Band,
    /// Only to look at it; the dialog keeps itself.
    multi_chooser: RefCell<Weak<Chooser>>,
    /// A paste is handed to the terminals; none of it is passed on as typed.
    pasting: Cell<bool>,
    /// Changes made before the settings file was read.
    early_changes: RefCell<Option<Vec<SettingsChange>>>,
    /// Set if the settings file is unusable; it is not overwritten then.
    settings_locked: Cell<bool>,
    /// The settings window while it is open; it keeps itself.
    preferences: RefCell<Weak<Preferences>>,
    /// The window buttons at both ends of the toolbar.
    controls: [gtk::WindowControls; 2],
    /// Only to look at them; they belong to the window that shows them.
    tree_question: glib::WeakRef<adw::AlertDialog>,
    session_dialog: RefCell<std::rc::Weak<NewSessionDialog>>,
    ports_dialog: RefCell<std::rc::Weak<PortsDialog>>,
    /// The tab whose menu is open, and the actions of that menu (GitHub
    /// issue 46).
    menu_page: RefCell<Option<adw::TabPage>>,
    tab_actions: gio::SimpleActionGroup,
    key_dialog: RefCell<std::rc::Weak<KeyDialog>>,
    /// The preview of an import and the choice of an export, while shown.
    import_dialog: RefCell<std::rc::Weak<ImportDialog>>,
    export_dialog: RefCell<std::rc::Weak<ExportDialog>>,
    /// The answer of the key dialog, for the tests.
    key_result: glib::WeakRef<adw::AlertDialog>,
    #[cfg(test)]
    messages: RefCell<Vec<String>>,
    /// A save is running, and whether another one must follow.
    saving: Cell<bool>,
    unsaved: Cell<bool>,
}

impl MainWindow {
    pub fn new(app: &adw::Application) -> Rc<Self> {
        // Filled in below; widgets only need the window once it is running.
        let weak: Rc<RefCell<Weak<Self>>> = Rc::default();
        let call = {
            let weak = weak.clone();
            move |run: &dyn Fn(&Rc<Self>)| {
                let this = weak.borrow().upgrade();
                if let Some(this) = this {
                    run(&this);
                }
            }
        };

        let tabs = adw::TabView::new();
        // Leave Ctrl+Tab, Ctrl+Page Up and similar keys to terminal programs.
        tabs.set_shortcuts(adw::TabViewShortcuts::empty());
        tabs.set_vexpand(true);
        let strip = TabStrip::new(&tabs, {
            let call = call.clone();
            move || call(&|this| this.open_local_terminal())
        });
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.add_css_class("content");
        content.append(strip.widget());
        let split = Split::new(&tabs);
        let home = Home::new(
            {
                let call = call.clone();
                move |entry| {
                    let entry = entry.clone();
                    call(&|this| this.connect_typed(&entry));
                }
            },
            {
                let call = call.clone();
                move |host| {
                    let host = host.clone();
                    call(&|this| this.open_host(&host));
                }
            },
        );
        let views = gtk::Stack::new();
        views.set_vexpand(true);
        views.add_named(split.root(), Some("tabs"));
        views.add_named(home.widget(), Some("home"));
        content.append(&views);

        let sessions = SessionList::new(
            {
                let call = call.clone();
                move |host| {
                    call(&|this| this.open_host(host));
                }
            },
            {
                let call = call.clone();
                move || call(&|this| this.set_show_ssh_hosts(true))
            },
        );
        let quick_entry = gtk::Entry::builder()
            .placeholder_text(gettext("Quick connect…"))
            .tooltip_text(gettext("user@host:port or rdp://host, then Enter"))
            .hexpand(true)
            .build();
        let quick = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        quick.add_css_class("quick-connect");
        quick.append(&quick_entry);
        let side = build_sidebar(&sessions, &quick);
        let sidebar = side.root.clone();
        let paned = gtk::Paned::builder()
            .orientation(gtk::Orientation::Horizontal)
            .start_child(&sidebar)
            .end_child(&content)
            .resize_start_child(false)
            .shrink_start_child(false)
            .shrink_end_child(false)
            .position(250)
            .vexpand(true)
            .build();

        let suggestions = Suggestions::new(&quick_entry, {
            let call = call.clone();
            move |host| {
                call(&|this| {
                    this.clear_entry();
                    match Profile::from_url(host) {
                        Some(Ok(profile)) => this.open_rdp_url(profile),
                        Some(Err(_)) => {}
                        None => this.open_ssh(&Target::alias(host)),
                    }
                });
            }
        });

        let status_dot = gtk::Label::builder()
            .label("●")
            .css_classes(["dot"])
            .build();
        let status_target = gtk::Label::builder()
            .css_classes(["target"])
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .xalign(0.0)
            .build();
        let status_details = gtk::Label::builder()
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .margin_start(16)
            .xalign(0.0)
            .hexpand(true)
            .build();
        let status_time = gtk::Label::builder().visible(false).build();
        let status_user = gtk::Label::builder().visible(false).build();
        let status_tunnels = gtk::Label::builder().visible(false).build();
        let status_load: [gtk::Label; 4] =
            std::array::from_fn(|_| gtk::Label::builder().visible(false).build());
        let status_count = gtk::Label::new(None);
        let status = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        status.add_css_class("status-bar");
        // Fields, each set off with a ground of its own; a field is shown
        // while its first part is.
        let field = |parts: &[&gtk::Label], name: &str| {
            let field = gtk::Box::new(gtk::Orientation::Horizontal, 5);
            field.add_css_class("status-field");
            field.add_css_class(name);
            field.set_valign(gtk::Align::Center);
            for part in parts {
                field.append(*part);
            }
            if let Some(first) = parts.first() {
                first
                    .bind_property("visible", &field, "visible")
                    .sync_create()
                    .build();
            }
            field
        };
        status.append(&field(&[&status_dot, &status_target], "status-host"));
        status.append(&field(&[&status_user], "status-user"));
        status.append(&field(&[&status_time], "status-time"));
        status.append(&field(&[&status_tunnels], "status-tunnels"));
        for (label, name) in status_load.iter().zip([
            "status-cpu",
            "status-memory",
            "status-network",
            "status-disk",
        ]) {
            status.append(&field(&[label], name));
        }
        status.append(&status_details);
        status.append(&status_count);

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let (title, controls) = toolbar::title_bar();
        let toolbar = Toolbar::new();
        root.append(&title);
        root.append(toolbar.widget());
        let multi_band = Band::new();
        root.append(multi_band.widget());
        let body = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        body.set_vexpand(true);
        body.append(&side.rail.root);
        body.append(&paned);
        root.append(&body);
        root.append(&status);
        let chrome = vec![
            title.upcast(),
            toolbar.widget().clone().upcast(),
            side.rail.root.clone().upcast(),
            strip.widget().clone().upcast(),
            status.clone().upcast(),
        ];
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&root));

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Lotse")
            .default_width(1100)
            .default_height(700)
            .css_classes(["lotse"])
            .content(&toasts)
            .build();

        let this = Rc::new(Self {
            window,
            tabs,
            strip,
            home,
            views,
            recent: RefCell::default(),
            sidebar,
            side,
            tunnel_button: toolbar.tunnel.clone(),
            toolbar,
            split_orientation: Cell::new(gtk::Orientation::Horizontal),
            split_next: RefCell::default(),
            quick_entry,
            quick_bar: quick.clone(),
            suggestions,
            sessions,
            toasts,
            split,
            status_dot,
            status_target,
            status_details,
            status_time,
            status_user,
            status_tunnels,
            status_load,
            status_count,
            chrome,
            sidebar_before: Cell::new(true),
            rdp_fullscreen: Cell::new(false),
            open: RefCell::default(),
            keep_alive: RefCell::default(),
            checking: Cell::new(false),
            settings: RefCell::default(),
            paste_question: glib::WeakRef::new(),
            multi: RefCell::default(),
            multi_alone: Cell::new(false),
            multi_band,
            multi_chooser: RefCell::default(),
            pasting: Cell::new(false),
            early_changes: RefCell::new(Some(Vec::new())),
            settings_locked: Cell::new(false),
            preferences: RefCell::default(),
            controls,
            tree_question: glib::WeakRef::new(),
            session_dialog: RefCell::default(),
            ports_dialog: RefCell::default(),
            menu_page: RefCell::default(),
            tab_actions: gio::SimpleActionGroup::new(),
            key_dialog: RefCell::default(),
            import_dialog: RefCell::default(),
            export_dialog: RefCell::default(),
            key_result: glib::WeakRef::new(),
            #[cfg(test)]
            messages: RefCell::default(),
            saving: Cell::new(false),
            unsaved: Cell::new(false),
        });
        *weak.borrow_mut() = Rc::downgrade(&this);

        this.quick_entry.connect_activate({
            let call = call.clone();
            move |_| call(&|this| this.quick_connect())
        });
        this.quick_entry
            .connect_changed(|entry| entry.remove_css_class("error"));
        this.sessions.connect_request({
            let weak = Rc::downgrade(&this);
            move |request| {
                if let Some(this) = weak.upgrade() {
                    this.tree_request(request);
                }
            }
        });
        this.sessions.connect_loaded({
            let call = call.clone();
            move |tree| {
                // Every name of a Host line can be typed.
                let ssh = tree.ssh_hosts.iter().flat_map(|h| h.names().cloned());
                // Only names that can be typed as well.
                let typable = |p: &&Profile| {
                    let parsed = Profile::from_url(&format!("rdp://{}", p.id));
                    matches!(parsed, Some(Ok(parsed)) if parsed.host == p.id)
                };
                let rdp = tree.rdp_profiles.iter().filter(typable);
                let rdp = rdp.map(|p| format!("rdp://{}", p.id));
                let hosts: Vec<String> = ssh.chain(rdp).collect();
                call(&|this| {
                    this.suggestions.set_hosts(hosts.clone());
                    this.home.show_recent(&this.recent.borrow(), tree);
                });
            }
        });
        this.tabs.connect_selected_page_notify({
            let call = call.clone();
            move |_| {
                call(&|this| {
                    this.set_fullscreen(false);
                    this.follow_split();
                    this.follow_tiles();
                    this.follow_tab();
                    this.update_status();
                    if let Some(page) = this.tabs.selected_page() {
                        this.strip.set_activity(&page, false);
                    }
                });
            }
        });
        this.strip.connect_menu({
            let call = call.clone();
            move |page, widget, x, y| call(&|this| this.tab_menu(page, widget, x, y))
        });
        // A split tab closes with all its panes (GitHub issue 42).
        this.strip.connect_close({
            let call = call.clone();
            move |page| call(&|this| this.close_split_tab(page))
        });
        this.split.connect_pane({
            let call = call.clone();
            move |action, page| call(&|this| this.pane_action(action, page))
        });
        // Before the tab view selects another tab in place of a closing one.
        this.tabs.connect_close_page({
            let call = call.clone();
            move |_, page| {
                call(&|this| this.split_lost(page));
                glib::Propagation::Proceed
            }
        });
        this.strip.connect_home({
            let call = call.clone();
            move |shown| call(&|this| this.home_changed(shown))
        });
        this.tabs.connect_page_detached(move |_, page, _| {
            call(&|this| {
                let mut closed = Vec::new();
                this.open.borrow_mut().retain(|s| {
                    if s.page == *page {
                        closed.push(s.clone());
                    }
                    s.page != *page
                });
                this.split_lost(page);
                this.multi_lost(page);
                for session in closed {
                    if let Some(rdp) = &session.rdp {
                        rdp.close();
                    }
                    if let Some(view) = &session.view {
                        // While the terminal is still there to be read.
                        view.stop_recording();
                    }
                    // The forwarding goes with its tab; the connection to the
                    // gateway only when no tab needs it any more.
                    if let Some(link) = &session.gateway {
                        link.close();
                    }
                    if let Some(id) = session.master {
                        ssh_masters::closed(id);
                    }
                    if let Some(ftp) = &session.ftp {
                        ftp.close();
                    }
                    let side = this.side.browsers.upcast_ref::<gtk::Widget>();
                    if let Some(browser) = session.browser.take() {
                        browser.close();
                        // That of an SFTP tab or of two columns went with
                        // the tab.
                        if browser.widget().parent().as_ref() == Some(side) {
                            this.side.browsers.remove(browser.widget());
                        }
                    }
                    // "Connect over SSH" of an RDP tab.
                    if let Some(offer) = session.files_offer.take() {
                        this.side.browsers.remove(&offer);
                    }
                }
                // Instead of an empty area.
                if this.tabs.n_pages() == 0 {
                    this.strip.show_home(true);
                }
                this.update_status();
            });
        });

        this.setup_actions();
        let weak_this = Rc::downgrade(&this);
        this.window.connect_fullscreened_notify(move |_| {
            if let Some(this) = weak_this.upgrade() {
                this.on_fullscreened();
            }
        });
        this.setup_scheme_class();
        this.load_settings();
        this.sessions.reload();
        this.load_recent();
        // Not in the tests, which look for it themselves.
        #[cfg(not(test))]
        this.check_news();
        ssh_masters::start_up();
        this.start_tunnels_on_launch();
        // Tunnels start and end without a tab as well: the status bar counts
        // them as they change.
        // The window buttons follow the desktop as it changes.
        if let Some(gtk_settings) = gtk::Settings::default() {
            let weak = Rc::downgrade(&this);
            gtk_settings.connect_gtk_decoration_layout_notify(move |_| {
                if let Some(this) = weak.upgrade() {
                    let buttons = this.settings.borrow().window_buttons;
                    this.apply_window_buttons(buttons);
                }
            });
        }
        let weak = Rc::downgrade(&this);
        let seen = Cell::new(forwards::version());
        glib::timeout_add_local(Duration::from_millis(250), move || {
            let Some(this) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let now = forwards::version();
            if seen.replace(now) != now {
                this.update_status();
            }
            glib::ControlFlow::Continue
        });
        let weak = Rc::downgrade(&this);
        glib::timeout_add_local(CHECK_INTERVAL, move || match weak.upgrade() {
            Some(this) => {
                this.check_connections();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        let weak = Rc::downgrade(&this);
        glib::timeout_add_seconds_local(1, move || match weak.upgrade() {
            Some(this) => {
                this.tick();
                this.ask_load();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        this.open_local_terminal();
        this
    }

    pub fn present(&self) {
        self.window.present();
    }

    /// Once, when the window goes away.
    fn tear_down(&self) {
        if self.keep_alive.take().is_none() {
            return;
        }
        self.stop_multi();
        // page-detached no longer reaches the sessions after this.
        for session in self.open.borrow().iter() {
            if let Some(rdp) = &session.rdp {
                rdp.close();
            }
            if let Some(link) = &session.gateway {
                link.close();
            }
            if let Some(view) = &session.view {
                // The last lines, before the process ends.
                view.finish_recording();
            }
            // Ends its transfers, which remove what they were writing.
            if let Some(browser) = &*session.browser.borrow() {
                browser.close();
            }
            if let Some(ftp) = &session.ftp {
                ftp.close();
            }
        }
        self.suggestions.detach();
        ssh_masters::shut_down();
    }

    fn setup_actions(self: &Rc<Self>) {
        self.setup_tab_menu();
        self.add_action("files-over-ssh", |this| this.connect_files_over_ssh());
        self.add_action("files-two-columns", |this| this.open_two_columns());
        *self.keep_alive.borrow_mut() = Some(self.clone());
        let weak = Rc::downgrade(self);
        let this = weak.clone();
        self.window.connect_close_request(move |_| {
            if let Some(this) = this.upgrade() {
                this.tear_down();
            }
            glib::Propagation::Proceed
        });
        // Whatever destroys the window without asking it to close. The window is
        // never hidden. The destroy signal would come too late: it is sent when the
        // last reference goes, and this object holds one.
        let this = weak.clone();
        self.window.connect_unrealize(move |_| {
            if let Some(this) = this.upgrade() {
                this.tear_down();
            }
        });
        WINDOWS.with_borrow_mut(|all| all.push(weak));
        self.add_action("new-tab", |this| this.open_local_terminal());
        self.add_action("close-tab", |this| {
            if let Some(page) = this.active_page() {
                this.tabs.close_page(&page);
            }
        });
        // Everything that was changed outside is taken over: the session tree
        // with its files, the settings and the saved tunnels.
        self.add_action("reload-sessions", |this| {
            this.sessions.reload();
            // Not while they are being written: the file would be older than
            // what the window shows.
            if !this.saving.get() {
                this.load_settings();
            }
            glib::spawn_future_local(forwards::load(true));
        });
        self.add_action("next-tab", |this| {
            this.strip.show_home(false);
            this.select_shown_tab(1);
        });
        self.add_action("previous-tab", |this| {
            this.strip.show_home(false);
            this.select_shown_tab(-1);
        });
        self.add_action("rdp-test", |this| {
            this.open_rdp_test();
        });
        self.add_action("refresh-status", |this| this.update_status());
        self.add_action("sftp", |this| this.choose_sftp(!this.shows_sftp()));
        self.add_action("tunnel", |this| {
            this.show_tunnels();
        });
        let weak = Rc::downgrade(self);
        self.side.sftp.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.choose_sftp(true);
            }
        });
        for (button, name) in [
            (&self.side.sessions, "sessions"),
            (&self.side.tools, "tools"),
        ] {
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                if let Some(this) = weak.upgrade() {
                    this.side.other.set(name);
                    this.choose_sftp(false);
                }
            });
        }
        self.add_action("copy", |this| {
            if let Some(term) = this.selected_terminal() {
                term.copy();
            }
        });
        self.add_action("paste", |this| {
            if let Some(term) = this.selected_terminal() {
                this.paste(&term, Source::Clipboard);
            }
        });
        self.add_action("find", |this| {
            if let Some(view) = this.selected_view() {
                view.show_search();
            }
        });
        self.add_action("record", |this| this.toggle_recording());
        self.add_action("multi-exec", |this| {
            this.choose_multi();
        });
        let weak = Rc::downgrade(self);
        self.multi_band.connect_alone(move |on| {
            if let Some(this) = weak.upgrade() {
                this.multi_alone.set(on);
                this.mark_multi(true);
            }
        });
        let weak = Rc::downgrade(self);
        self.multi_band.connect_stop(move || {
            if let Some(this) = weak.upgrade() {
                this.stop_multi();
            }
        });
        self.add_action("preferences", |this| {
            this.show_preferences(None);
        });
        self.add_action("appearance-settings", |this| {
            this.show_preferences(Some(preferences::APPEARANCE));
        });
        // The colors and font of the terminals, as before the window.
        self.add_action("terminal-settings", |this| {
            this.show_preferences(Some(preferences::TERMINAL));
        });
        self.add_action("new-session", |this| {
            this.new_session();
        });
        // The field is in the view Sessions, which may be hidden. Without
        // it, the field of the start page.
        self.add_action("quick-connect", |this| {
            if !this.settings.borrow().show_quick_connect {
                this.strip.show_home(true);
                this.home.focus();
                return;
            }
            this.side.other.set("sessions");
            this.choose_sftp(false);
            this.quick_entry.grab_focus();
        });
        self.add_action("toggle-sidebar", |this| {
            this.set_sidebar_shown(!this.sidebar.is_visible());
        });

        let scheme = gio::SimpleAction::new_stateful(
            "color-scheme",
            Some(glib::VariantTy::STRING),
            &Scheme::default().name().to_variant(),
        );
        let this = Rc::downgrade(self);
        scheme.connect_activate(move |_, value| {
            let scheme = value.and_then(|v| v.str()).and_then(Scheme::from_name);
            if let (Some(this), Some(scheme)) = (this.upgrade(), scheme) {
                this.change_settings(move |settings| settings.scheme = scheme);
            }
        });
        self.window.add_action(&scheme);
        let buttons = gio::SimpleAction::new_stateful(
            "window-buttons",
            Some(glib::VariantTy::STRING),
            &WindowButtons::default().name().to_variant(),
        );
        let this = Rc::downgrade(self);
        buttons.connect_activate(move |_, value| {
            let buttons = value
                .and_then(|v| v.str())
                .and_then(WindowButtons::from_name);
            if let (Some(this), Some(buttons)) = (this.upgrade(), buttons) {
                this.change_settings(move |settings| settings.window_buttons = buttons);
            }
        });
        self.window.add_action(&buttons);
        let split = gio::SimpleAction::new_stateful(
            "split",
            Some(glib::VariantTy::STRING),
            &"none".to_variant(),
        );
        // The state follows what is shown, not what was asked for.
        split.connect_change_state(|action, state| {
            if let Some(state) = state {
                action.set_state(state);
            }
        });
        let this = Rc::downgrade(self);
        split.connect_activate(move |_, value| {
            let orientation = match value.and_then(|v| v.str()) {
                Some("horizontal") => Some(gtk::Orientation::Horizontal),
                Some("vertical") => Some(gtk::Orientation::Vertical),
                _ => None,
            };
            if let Some(this) = this.upgrade() {
                this.set_split(orientation);
            }
        });
        self.window.add_action(&split);
        let same = gio::SimpleAction::new("split-same", Some(glib::VariantTy::STRING));
        let this = Rc::downgrade(self);
        same.connect_activate(move |_, value| {
            let orientation = match value.and_then(|v| v.str()) {
                Some("vertical") => gtk::Orientation::Vertical,
                _ => gtk::Orientation::Horizontal,
            };
            if let Some(this) = this.upgrade() {
                this.split_same(orientation);
            }
        });
        self.window.add_action(&same);
        self.add_action("other-pane", |this| this.focus_other_pane());
        // Each on only where there is a pane that way, so that the keys
        // reach the program in the tab otherwise.
        for direction in split::Direction::ALL {
            self.add_action(direction.name(), move |this| {
                let next = this
                    .pane_of_keys()
                    .and_then(|pane| this.split.beside(pane, direction));
                if let Some(content) = next.and_then(|page| this.split.content(&page)) {
                    this.focus_content(&content);
                }
            });
        }
        let weak = Rc::downgrade(self);
        self.window.connect_focus_widget_notify(move |_| {
            if let Some(this) = weak.upgrade() {
                this.update_pane_keys();
            }
        });
        self.update_pane_keys();
        self.watch_toolbar_menus();
        // The toggle buttons of the toolbar show what is, not what was
        // clicked: their state is set where the split view and MultiExec
        // change.
        let shown = gio::SimpleAction::new_stateful("split-shown", None, &false.to_variant());
        let this = Rc::downgrade(self);
        shown.connect_activate(move |_, _| {
            if let Some(this) = this.upgrade() {
                this.press_split();
            }
        });
        self.window.add_action(&shown);
        let multi = gio::SimpleAction::new_stateful("multi-exec-on", None, &false.to_variant());
        let this = Rc::downgrade(self);
        multi.connect_activate(move |_, _| {
            if let Some(this) = this.upgrade() {
                if this.multi.borrow().is_empty() {
                    this.choose_multi();
                } else {
                    this.stop_multi();
                }
            }
        });
        self.window.add_action(&multi);
        let sidebar = gio::SimpleAction::new_stateful("sidebar-shown", None, &true.to_variant());
        let this = Rc::downgrade(self);
        sidebar.connect_activate(move |_, _| {
            if let Some(this) = this.upgrade() {
                this.set_sidebar_shown(!this.sidebar.is_visible());
            }
        });
        self.window.add_action(&sidebar);
        // Whatever hides or shows it, the menu entry follows.
        let this = Rc::downgrade(self);
        self.sidebar.connect_visible_notify(move |sidebar| {
            if let Some(this) = this.upgrade() {
                let shown = sidebar.is_visible();
                this.window
                    .change_action_state("sidebar-shown", &shown.to_variant());
                this.side.rail.set_collapsed(!shown);
            }
        });
        let size = gio::SimpleAction::new_stateful(
            "toolbar",
            Some(glib::VariantTy::STRING),
            &ToolbarSize::default().name().to_variant(),
        );
        let this = Rc::downgrade(self);
        size.connect_activate(move |_, value| {
            let size = value.and_then(|v| v.str()).and_then(ToolbarSize::from_name);
            if let (Some(this), Some(size)) = (this.upgrade(), size) {
                this.change_settings(move |settings| settings.toolbar = size);
            }
        });
        self.window.add_action(&size);
        let text = gio::SimpleAction::new_stateful(
            "text-size",
            Some(glib::VariantTy::STRING),
            &crate::settings::TEXT_SIZE.to_string().to_variant(),
        );
        let this = Rc::downgrade(self);
        text.connect_activate(move |_, value| {
            let size = value.and_then(|v| v.str()).and_then(|v| v.parse().ok());
            if let (Some(this), Some(size)) = (this.upgrade(), size) {
                this.change_settings(move |settings| settings.text_size = size);
            }
        });
        self.window.add_action(&text);
        self.add_action("documentation", |this| {
            crate::help::open(Some(this.window.clone().upcast()), crate::help::START);
        });
        // F1 only where nothing else wants it: in the bubble phase, after a
        // terminal or the image of RDP and VNC, which keep every key for
        // their programs (decision 12), not as a shortcut of the application,
        // which GTK would take before them.
        let help = gtk::ShortcutController::new();
        help.set_propagation_phase(gtk::PropagationPhase::Bubble);
        help.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string(toolbar::HELP_KEY),
            Some(gtk::NamedAction::new("win.documentation")),
        ));
        self.window.add_controller(help);
        // Ctrl+F filters the session tree while the keyboard is not in a
        // tab: there it belongs to the server, to bash, less, vim or the
        // search of Windows (GitHub issue 16). After the tab has had the
        // key, as F1.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Bubble);
        keys.set_name(Some("filter-sessions"));
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, state| {
            let mods = state & gtk::accelerator_get_default_mod_mask();
            let find = mods == gtk::gdk::ModifierType::CONTROL_MASK
                && matches!(key, gtk::gdk::Key::f | gtk::gdk::Key::F);
            match weak.upgrade() {
                Some(this) if find && !this.keyboard_in_tab() => {
                    this.filter_sessions();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        self.window.add_controller(keys);
        self.add_action("shortcuts", |this| {
            this.show_preferences(Some(preferences::SHORTCUTS));
        });
        self.add_action("about", |this| {
            toolbar::about_dialog().present(Some(&this.window));
        });
        self.add_action("whats-new", |this| {
            crate::news::dialog(&crate::news::VERSIONS[..1]).present(Some(&this.window));
        });
        self.add_action("ssh-keygen", |this| this.generate_key());
        self.add_action("import-mobaxterm", |this| {
            this.choose_import(ImportSource::MobaXterm)
        });
        self.add_action("import-sessions", |this| {
            this.choose_import(ImportSource::Lotse)
        });
        self.add_action("export-sessions", |this| this.export_sessions());
        self.add_action("ping-selected", |this| this.for_selected(Tool::Ping));
        self.add_action("check-port-selected", |this| this.for_selected(Tool::Port));
        self.add_action("open-folder-selected", |this| {
            this.for_selected(Tool::Folder)
        });
        self.add_action("folder-symbol-selected", |this| {
            this.for_selected(Tool::FolderSymbol)
        });
        self.add_action("focus-tabs", |this| this.strip.focus_active());
        // The pane that the keyboard enters is the one that the status bar and
        // the actions are about, until it enters another one.
        for (index, widget) in self.split.holders().into_iter().enumerate() {
            let focus = gtk::EventControllerFocus::new();
            let this = Rc::downgrade(self);
            focus.connect_enter(move |_| {
                if let Some(this) = this.upgrade() {
                    this.split.set_active(index);
                    this.mark_splits();
                    this.follow_tab();
                    this.update_status();
                }
            });
            widget.add_controller(focus);
        }
        let hosts = gio::SimpleAction::new_stateful("show-ssh-hosts", None, &false.to_variant());
        let this = Rc::downgrade(self);
        hosts.connect_activate(move |action, _| {
            let on = action
                .state()
                .and_then(|s| s.get::<bool>())
                .unwrap_or(false);
            if let Some(this) = this.upgrade() {
                this.set_show_ssh_hosts(!on);
            }
        });
        self.window.add_action(&hosts);
        let auto = gio::SimpleAction::new_stateful("sftp-sidebar-auto", None, &true.to_variant());
        let this = Rc::downgrade(self);
        auto.connect_activate(move |action, _| {
            let on = action.state().and_then(|s| s.get::<bool>()).unwrap_or(true);
            if let Some(this) = this.upgrade() {
                this.change_settings(move |settings| settings.sftp_sidebar_auto = !on);
                this.follow_tab();
            }
        });
        self.window.add_action(&auto);
        // The rail and the quick-connect field can be hidden (GitHub issues
        // 19 and 21).
        for name in ["show-rail", "show-quick-connect"] {
            let action = gio::SimpleAction::new_stateful(name, None, &true.to_variant());
            let this = Rc::downgrade(self);
            action.connect_activate(move |action, _| {
                let on = action.state().and_then(|s| s.get::<bool>()).unwrap_or(true);
                if let Some(this) = this.upgrade() {
                    this.change_settings(move |settings| {
                        if name == "show-rail" {
                            settings.show_rail = !on;
                        } else {
                            settings.show_quick_connect = !on;
                        }
                    });
                }
            });
            self.window.add_action(&action);
        }
        let close = gio::SimpleAction::new_stateful("close-ended-tabs", None, &false.to_variant());
        let this = Rc::downgrade(self);
        close.connect_activate(move |action, _| {
            let on = action
                .state()
                .and_then(|s| s.get::<bool>())
                .unwrap_or(false);
            if let Some(this) = this.upgrade() {
                this.change_settings(move |settings| settings.close_ended_tabs = !on);
            }
        });
        self.window.add_action(&close);
        let notice = gio::SimpleAction::new_stateful("connection-notice", None, &true.to_variant());
        let this = Rc::downgrade(self);
        notice.connect_activate(move |action, _| {
            let on = action.state().and_then(|s| s.get::<bool>()).unwrap_or(true);
            if let Some(this) = this.upgrade() {
                this.change_settings(move |settings| settings.connection_notice = !on);
            }
        });
        self.window.add_action(&notice);
        let editing = gio::SimpleAction::new_stateful("edit-ssh-config", None, &true.to_variant());
        let this = Rc::downgrade(self);
        editing.connect_activate(move |action, _| {
            let on = action.state().and_then(|s| s.get::<bool>()).unwrap_or(true);
            if let Some(this) = this.upgrade() {
                this.change_settings(move |settings| settings.edit_ssh_config = !on);
            }
        });
        self.window.add_action(&editing);
        let load = gio::SimpleAction::new_stateful("server-load", None, &false.to_variant());
        let this = Rc::downgrade(self);
        load.connect_activate(move |action, _| {
            let on = action
                .state()
                .and_then(|s| s.get::<bool>())
                .unwrap_or(false);
            if let Some(this) = this.upgrade() {
                this.change_settings(move |settings| settings.server_load = !on);
                this.update_status();
                this.ask_load();
            }
        });
        self.window.add_action(&load);
    }

    fn add_action(self: &Rc<Self>, name: &str, run: impl Fn(&Rc<Self>) + 'static) {
        let action = gio::SimpleAction::new(name, None);
        let this = Rc::downgrade(self);
        action.connect_activate(move |_, _| {
            if let Some(this) = this.upgrade() {
                run(&this);
            }
        });
        self.window.add_action(&action);
    }

    /// The light variables in the stylesheet apply to `window.light`.
    fn setup_scheme_class(&self) {
        let style = adw::StyleManager::default();
        let update = |window: &adw::ApplicationWindow, dark: bool| {
            if dark {
                window.remove_css_class("light");
            } else {
                window.add_css_class("light");
            }
        };
        update(&self.window, style.is_dark());
        let handler = style.connect_dark_notify(glib::clone!(
            #[weak(rename_to = window)]
            self.window,
            move |style| update(&window, style.is_dark())
        ));
        let handler = Cell::new(Some(handler));
        self.window.connect_destroy(move |_| {
            if let Some(id) = handler.take() {
                adw::StyleManager::default().disconnect(id);
            }
        });
    }

    fn load_settings(self: &Rc<Self>) {
        let this = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let dir = paths().config();
            let loaded = gio::spawn_blocking(move || {
                let loaded = settings::load(&dir);
                // Which configuration ssh reads (ssh_config_include).
                let own = lotse_core::store::apply_own_config(&dir, platform::ssh_config_path);
                // The own colors of the terminals; what is wrong with a
                // file of them comes before what settings.toml says of it.
                let (schemes, mut problems) = lotse_core::themes::load(&dir);
                problems.extend(settings::problems(&dir));
                (loaded, problems, own, schemes)
            });
            let (loaded, problems, own, schemes) = match loaded.await {
                Ok((loaded, problems, own, schemes)) => (Ok(loaded), problems, own, schemes),
                Err(_) => (Err(()), Vec::new(), Ok(None), Vec::new()),
            };
            let Some(this) = this.upgrade() else { return };
            theme::set_own_schemes(schemes);
            if let Some(problem) = problems.first() {
                let text = gettext("Not used: {problem}");
                this.show_message(&text.replace("{problem}", &printable(problem)));
            }
            // A failure, or a note such as a path that ssh cannot use for
            // jump hosts.
            if let Err(text) | Ok(Some(text)) = own {
                this.show_message(&printable(&text));
            }
            let mut settings = match loaded {
                Ok(Ok(settings)) => {
                    // It may have been repaired since the last time.
                    this.settings_locked.set(false);
                    settings
                }
                Ok(Err(err)) => {
                    this.settings_locked.set(true);
                    let text =
                        gettext("settings.toml is unusable and will not be changed: {reason}");
                    this.show_message(&text.replace("{reason}", &printable(&err)));
                    Settings::default()
                }
                // The file may be fine, but it is unknown: do not overwrite it.
                Err(_) => {
                    this.settings_locked.set(true);
                    Settings::default()
                }
            };
            if let Some(problem) = toolbar::shortcut_problems(&settings.shortcuts).first() {
                let text = gettext("Not used: {problem}");
                this.show_message(&text.replace("{problem}", &printable(problem)));
            }
            // What the user changed meanwhile takes precedence over the file.
            let early = this.early_changes.take().unwrap_or_default();
            for change in &early {
                change(&mut settings);
            }
            this.apply_settings(&settings);
            this.settings.replace(settings);
            if !early.is_empty() {
                this.save_settings();
            }
        });
    }

    /// The buttons at both ends of the title bar: those of the desktop, or
    /// all three. Never the window icon, which Windows ("menu") and KDE
    /// ("icon") put at the left: the title bar shows Lotse's own already
    /// (GitHub issue 26).
    fn apply_window_buttons(&self, buttons: WindowButtons) {
        let layout = buttons.layout().map(str::to_owned).or_else(|| {
            gtk::Settings::default()
                .and_then(|s| s.gtk_decoration_layout())
                .map(|layout| toolbar::without_window_icon(&layout))
        });
        for controls in &self.controls {
            if controls.decoration_layout().as_deref() != layout.as_deref() {
                controls.set_decoration_layout(layout.as_deref());
            }
        }
    }

    fn apply_settings(&self, settings: &Settings) {
        theme::apply_scheme(settings.scheme);
        theme::set_accent(settings.accent);
        self.toolbar.set_size(settings.toolbar);
        self.window
            .change_action_state("toolbar", &settings.toolbar.name().to_variant());
        theme::set_text_size(settings.text_size);
        let text = settings.text_size.to_string().to_variant();
        self.window.change_action_state("text-size", &text);
        self.sessions.set_show_ssh_hosts(settings.show_ssh_hosts);
        self.apply_window_buttons(settings.window_buttons);
        let buttons = settings.window_buttons.name().to_variant();
        self.window.change_action_state("window-buttons", &buttons);
        for session in self.open.borrow().iter() {
            if let Some(term) = &session.terminal {
                term.set_look(&Self::look_of(settings, &session.extras));
            }
        }
        self.window
            .change_action_state("color-scheme", &settings.scheme.name().to_variant());
        self.window
            .change_action_state("show-ssh-hosts", &settings.show_ssh_hosts.to_variant());
        let auto = settings.sftp_sidebar_auto.to_variant();
        self.window.change_action_state("sftp-sidebar-auto", &auto);
        let notice = settings.connection_notice.to_variant();
        self.window
            .change_action_state("connection-notice", &notice);
        let load = settings.server_load.to_variant();
        self.window.change_action_state("server-load", &load);
        let close = settings.close_ended_tabs.to_variant();
        self.window.change_action_state("close-ended-tabs", &close);
        let editing = settings.edit_ssh_config.to_variant();
        self.window.change_action_state("edit-ssh-config", &editing);
        // Not while an RDP tab has the whole screen: it comes back after.
        self.side
            .rail
            .root
            .set_visible(settings.show_rail && !self.rdp_fullscreen.get());
        self.quick_bar.set_visible(settings.show_quick_connect);
        if let Some(app) = self.window.application() {
            toolbar::apply_shortcuts(&app, &settings.shortcuts);
        }
        self.window
            .change_action_state("show-rail", &settings.show_rail.to_variant());
        let quick = settings.show_quick_connect.to_variant();
        self.window
            .change_action_state("show-quick-connect", &quick);
        if let Some(open) = self.preferences.borrow().upgrade() {
            open.show(settings);
        }
    }

    /// Applies a change at once and stores it on a worker thread.
    fn change_settings(self: &Rc<Self>, change: impl Fn(&mut Settings) + 'static) {
        let mut settings = self.settings.borrow().clone();
        change(&mut settings);
        self.apply_settings(&settings);
        self.settings.replace(settings);
        if let Some(early) = &mut *self.early_changes.borrow_mut() {
            early.push(Box::new(change));
            return;
        }
        self.save_settings();
    }

    /// Saves run one after the other, so an older state cannot win.
    fn save_settings(self: &Rc<Self>) {
        if self.settings_locked.get() {
            return;
        }
        self.unsaved.set(true);
        if self.saving.replace(true) {
            return;
        }
        let this = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            while let Some(current) = this.upgrade() {
                if !current.unsaved.replace(false) {
                    current.saving.set(false);
                    return;
                }
                let mut settings = current.settings.borrow().clone();
                drop(current);
                // "Only in Lotse" in the question about the Include line
                // stores that by itself: an older state here must not undo it.
                if lotse_core::ssh::own_config().is_some() {
                    settings.ssh_config_include = false;
                }
                let dir = paths().config();
                let saved = gio::spawn_blocking(move || settings::save(&dir, &settings)).await;
                if let (Some(this), Ok(Err(err))) = (this.upgrade(), saved) {
                    let text = gettext("The settings could not be saved: {reason}");
                    this.show_message(&text.replace("{reason}", &err.to_string()));
                }
            }
        });
    }

    fn set_show_ssh_hosts(self: &Rc<Self>, show: bool) {
        self.change_settings(move |settings| settings.show_ssh_hosts = show);
    }

    /// Collapses or expands the sidebar.
    /// Whether the keyboard is in what a tab shows (terminal, RDP, VNC,
    /// the file browser of a tab), not on the start page or around the tabs.
    fn keyboard_in_tab(&self) -> bool {
        if self.strip.home_shown() {
            return false;
        }
        let Some(focus) = gtk::prelude::GtkWindowExt::focus(&self.window) else {
            return false;
        };
        focus.is_ancestor(&self.views) || focus == *self.views.upcast_ref::<gtk::Widget>()
    }

    /// The session tree is shown and its filter takes the keyboard.
    fn filter_sessions(&self) {
        self.sidebar.set_visible(true);
        self.side.other.set("sessions");
        self.choose_sftp(false);
        self.sessions.focus_filter();
    }

    fn set_sidebar_shown(&self, shown: bool) {
        self.sidebar.set_visible(shown);
    }

    /// The tab that the user works in: the one in the pane of a split tab
    /// that the keyboard was in last, else the selected one.
    fn active_page(&self) -> Option<adw::TabPage> {
        // On the start page no tab is worked in.
        if self.strip.home_shown() {
            return None;
        }
        self.follow_focus();
        if let Some(page) = self.split.active_member() {
            return Some(page);
        }
        // In the tiles of MultiExec: the tile with the keyboard.
        let focus = gtk::prelude::GtkWindowExt::focus(&self.window);
        if let Some(page) = focus.and_then(|focus| self.split.tiled_page_of(&focus)) {
            return Some(page);
        }
        self.tabs.selected_page()
    }

    /// Tabs that can go into a pane of the selected one: all but the selected
    /// one, those in a split already and RDP tabs, whose picture belongs to
    /// one place.
    fn split_candidates(&self) -> Vec<adw::TabPage> {
        let selected = self.tabs.selected_page();
        let split = self.split.groups().concat();
        let open = self.open.borrow();
        let pages = (0..self.tabs.n_pages()).map(|i| self.tabs.nth_page(i));
        pages
            .filter(|page| Some(page) != selected.as_ref() && !split.contains(page))
            .filter(|page| open.iter().any(|s| s.page == *page && s.rdp.is_none()))
            .collect()
    }

    /// Selects the next or the previous tab of the strip, past the tabs in
    /// the panes of a split tab.
    fn select_shown_tab(&self, step: i32) {
        let Some(selected) = self.tabs.selected_page() else {
            return;
        };
        let mut position = self.tabs.page_position(&selected) + step;
        while (0..self.tabs.n_pages()).contains(&position) {
            let page = self.tabs.nth_page(position);
            if !self.split.is_hidden(&page) {
                self.tabs.set_selected_page(&page);
                return;
            }
            position += step;
        }
    }

    /// The Split button: one more pane for the selected tab, up to four; with
    /// four, a single view again (GitHub issue 42).
    fn press_split(self: &Rc<Self>) {
        let count = self
            .tabs
            .selected_page()
            .and_then(|page| self.split.group_of(&page))
            .map_or(1, |members| members.len());
        if count >= split::MOST {
            self.set_split(None);
        } else if count > 1 {
            self.add_pane(self.split_orientation.get());
        } else {
            self.set_split(Some(self.split_orientation.get()));
        }
    }

    /// Splits the view, changes how it is split, or ends the split.
    fn set_split(self: &Rc<Self>, orientation: Option<gtk::Orientation>) {
        // A split ends the tiles of MultiExec, which goes on in tabs.
        if orientation.is_some() && self.split.is_tiled() {
            self.set_tiles(false);
        }
        let Some(orientation) = orientation else {
            if let Some(main) = self.tabs.selected_page() {
                self.split.dissolve(&main);
            }
            self.split_changed();
            // MultiExec shows its terminals at once again (GitHub issue 47).
            if !self.multi.borrow().is_empty() {
                self.set_tiles(true);
            }
            return;
        };
        if self.tabs.selected_page().is_none() {
            self.open_local_terminal();
        }
        let Some(main) = self.tabs.selected_page() else {
            return;
        };
        if self.split.group_of(&main).is_some() {
            // Only another way.
            self.split.set_orientation(&main, orientation);
            self.split_changed();
            return;
        }
        self.add_pane(orientation);
    }

    /// One more pane for the selected tab: the tab after it, or a new local
    /// terminal when there is none.
    fn add_pane(self: &Rc<Self>, orientation: gtk::Orientation) {
        let Some(main) = self.tabs.selected_page() else {
            return;
        };
        if self
            .split
            .group_of(&main)
            .is_some_and(|members| members.len() >= split::MOST)
        {
            self.show_message(&gettext("A tab is split into four panes at most."));
            return;
        }
        if self.split_candidates().is_empty() {
            // A new terminal beside the tab that is there, which stays selected.
            self.open_local_terminal();
            self.tabs.set_selected_page(&main);
        }
        let candidates = self.split_candidates();
        let position = self.tabs.page_position(&main);
        let after = candidates
            .iter()
            .find(|page| self.tabs.page_position(page) > position);
        match after.or(candidates.first()).cloned() {
            Some(page) => {
                self.join(&main, &page, orientation);
            }
            None => self.show_message(&gettext("There is no tab to show beside this one.")),
        }
        self.split_changed();
    }

    /// Puts a tab into a pane of `main`; among the tabs it goes after the
    /// others of the split, where it comes back when the split ends.
    fn join(
        &self,
        main: &adw::TabPage,
        page: &adw::TabPage,
        orientation: gtk::Orientation,
    ) -> bool {
        if !self.split.add(main, page, orientation) {
            self.show_message(&gettext("A tab is split into four panes at most."));
            return false;
        }
        let others = self.split.group_of(main).map_or(0, |m| m.len() - 2);
        let before = self.tabs.page_position(page) < self.tabs.page_position(main);
        let main_at = self.tabs.page_position(main) - i32::from(before);
        let count = i32::try_from(others).unwrap_or(0);
        let to = (main_at + count + 1).min(self.tabs.n_pages() - 1);
        self.tabs.reorder_page(page, to);
        true
    }

    /// The buttons above a pane.
    fn pane_action(&self, action: split::PaneAction, page: &adw::TabPage) {
        match action {
            split::PaneAction::Close => {
                self.tabs.close_page(page);
            }
            split::PaneAction::TakeOut => {
                let Some(members) = self.split.group_of(page) else {
                    return;
                };
                let worked = self.worked_member();
                let rest = self.split.remove(page);
                // The rest of the split stays in view.
                if members.first() == Some(page) {
                    let next = rest.or_else(|| members.iter().find(|m| *m != page).cloned());
                    if let Some(next) = next {
                        self.tabs.set_selected_page(&next);
                    }
                }
                self.split.show_for(self.tabs.selected_page().as_ref());
                self.keep_worked(worked.filter(|w| w != page), 0);
                self.split_changed();
            }
        }
    }

    /// The tab of the pane worked in, if the selected tab is split.
    fn worked_member(&self) -> Option<adw::TabPage> {
        self.split.members().get(self.split.active()).cloned()
    }

    /// After panes moved, the one worked in is that of the same tab, else
    /// the one at `fallback` or the last. Returns its tab.
    fn keep_worked(&self, worked: Option<adw::TabPage>, fallback: usize) -> Option<adw::TabPage> {
        let members = self.split.members();
        if members.is_empty() {
            return None;
        }
        let index = worked
            .and_then(|w| members.iter().position(|m| *m == w))
            .unwrap_or_else(|| fallback.min(members.len() - 1));
        self.split.set_active(index);
        members.get(index).cloned()
    }

    /// The close button of a tab of the strip: with a split, every tab in
    /// its panes closes too.
    fn close_split_tab(&self, page: &adw::TabPage) {
        let members = self
            .split
            .group_of(page)
            .unwrap_or_else(|| vec![page.clone()]);
        for member in members.iter().rev() {
            self.tabs.close_page(member);
        }
    }

    /// The tabs of the strip show which are split: the name of the pane that
    /// is worked in and the count of the others; those in panes are hidden.
    fn mark_splits(&self) {
        let groups = self.split.groups();
        let shown = self.split.members();
        for position in 0..self.tabs.n_pages() {
            let page = self.tabs.nth_page(position);
            let hidden = self.split.is_hidden(&page);
            self.strip.set_hidden(&page, hidden);
            if hidden {
                continue;
            }
            let Some(members) = groups.iter().find(|m| m.first() == Some(&page)) else {
                self.strip.set_group(&page, None);
                continue;
            };
            let worked = if shown.first() == Some(&page) {
                shown.get(self.split.active()).cloned()
            } else {
                None
            };
            let title = worked.unwrap_or_else(|| page.clone()).title();
            let names: Vec<String> = members.iter().map(|m| m.title().to_string()).collect();
            let names = names.join("\n");
            self.strip
                .set_group(&page, Some((&title, members.len() - 1, &names)));
        }
        self.split.retitle();
    }

    /// Opens the session of the tab that the user works in once more, in the
    /// second pane beside it (GitHub issue 42). SSH goes over the shared
    /// connection where there is one, so without a new login.
    fn split_same(self: &Rc<Self>, orientation: gtk::Orientation) {
        let Some(page) = self.active_page() else {
            self.show_message(&gettext("There is no tab to open a second time."));
            return;
        };
        let session = self.open.borrow().iter().find(|s| s.page == page).cloned();
        let again = session.and_then(|s| s.again.borrow().clone().map(|a| (a, s.kind)));
        let Some((again, kind)) = again else {
            self.show_message(&gettext(
                "Only SSH, telnet and local terminals can be opened a second time beside themselves.",
            ));
            return;
        };
        let main = self.split.main_of(&page);
        if self
            .split
            .group_of(&main)
            .is_some_and(|members| members.len() >= split::MOST)
        {
            self.show_message(&gettext("A tab is split into four panes at most."));
            return;
        }
        // A split ends the tiles of MultiExec, which goes on in tabs.
        if self.split.is_tiled() {
            self.set_tiles(false);
        }
        self.split_next.replace(Some((orientation, page, kind)));
        match again {
            Again::Ssh(target) => self.open_ssh(&target),
            Again::Plain(session) => self.open_plain(&session),
            Again::Local(command) => self.open_terminal(&command, None),
        }
    }

    /// A new tab that "Split With Same Session" waits for: into a new pane
    /// of the tab it came from, which stays selected, with the keyboard.
    /// Returns whether it went there.
    fn place_beside(&self, page: &adw::TabPage, kind: Kind) -> bool {
        let next = self.split_next.borrow_mut().take();
        let Some((orientation, from, wanted)) = next else {
            return false;
        };
        let there = (0..self.tabs.n_pages()).any(|i| self.tabs.nth_page(i) == from);
        if wanted != kind || !there {
            return false;
        }
        let main = self.split.main_of(&from);
        if !self.join(&main, page, orientation) {
            return false;
        }
        self.split.set_orientation(&main, orientation);
        self.tabs.set_selected_page(&main);
        self.split.show_for(Some(&main));
        let members = self.split.members();
        let index = members.iter().position(|m| m == page).unwrap_or(0);
        self.split.set_active(index);
        self.split_changed();
        true
    }

    /// The selected tab changed. A tab in a pane of another one is shown
    /// there: its split tab is selected, with the keyboard in its pane.
    fn follow_split(self: &Rc<Self>) {
        let selected = self.tabs.selected_page();
        if let Some(selected) = &selected {
            let main = self.split.main_of(selected);
            if main != *selected {
                let members = self.split.group_of(&main).unwrap_or_default();
                let index = members.iter().position(|m| m == selected).unwrap_or(0);
                // Which shows the split, by this function once more.
                self.tabs.set_selected_page(&main);
                self.split.set_active(index);
                self.split_changed();
                // The tab view gives the keyboard to the tab it shows, after
                // this: the pane gets it back then.
                let weak = Rc::downgrade(self);
                glib::idle_add_local_once(move || {
                    let Some(this) = weak.upgrade() else { return };
                    if this.tabs.selected_page().as_ref() == Some(&main) {
                        this.split.set_active(index);
                        this.split_changed();
                    }
                });
                return;
            }
        }
        self.split_changed();
    }

    /// The selected tab changed: the tiles of MultiExec show for one of their
    /// tabs, with the keyboard in its tile, and the panes for any other.
    fn follow_tiles(&self) {
        if !self.split.is_tiled() {
            return;
        }
        let selected = self.tabs.selected_page();
        if self.split.follow_selection(selected.as_ref()) {
            if let Some(content) = selected.and_then(|page| self.split.content(&page)) {
                self.focus_content(&content);
            }
        }
    }

    /// A tab closes or is gone: it leaves its split, whose rest stays in
    /// view, with the keyboard in the pane it was in or the one before.
    fn split_lost(self: &Rc<Self>, page: &adw::TabPage) {
        let members = self.split.group_of(page);
        let active = self.split.active();
        let shown = self.split.members().first() == members.as_ref().and_then(|m| m.first());
        let before = self.worked_member().filter(|w| w != page);
        let rest = self.split.forget(page);
        let Some(members) = members else {
            return;
        };
        if members.first() == Some(page) && self.tabs.selected_page().as_ref() == Some(page) {
            let next = rest
                .clone()
                .or_else(|| members.iter().find(|m| *m != page).cloned());
            if let Some(next) = next {
                self.tabs.set_selected_page(&next);
            }
        }
        self.split.show_for(self.tabs.selected_page().as_ref());
        let mut worked = None;
        if shown && rest.is_some() {
            // The same tab as before, if it was not the one that went.
            worked = self.keep_worked(before, active);
        }
        self.split_changed();
        // The tab goes after this, and GTK moves the keyboard as it goes: the
        // pane gets it back then.
        let weak = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            let Some(this) = weak.upgrade() else { return };
            let members = this.split.members();
            if let Some(index) = worked.and_then(|page| members.iter().position(|m| *m == page)) {
                this.split.set_active(index);
                this.mark_splits();
            }
            this.focus_worked_pane();
        });
    }

    /// The keyboard to the pane that is worked in, unless the user is typing
    /// somewhere else in the window.
    fn focus_worked_pane(&self) {
        let focus = gtk::prelude::RootExt::focus(&self.window);
        if focus.is_some_and(|widget| !widget.is_ancestor(self.split.area())) {
            return;
        }
        self.focus_worked_content();
    }

    /// The keyboard to the pane that is worked in, or to the only one.
    fn focus_worked_content(&self) {
        let page = self
            .split
            .active_member()
            .or_else(|| self.tabs.selected_page());
        let content = page
            .filter(|_| !self.strip.home_shown())
            .and_then(|page| self.split.content(&page));
        if let Some(content) = content {
            self.focus_content(&content);
        }
    }

    /// The panes of the selected tab are put in place, and everything that
    /// shows them follows.
    fn split_changed(&self) {
        self.split.show_for(self.tabs.selected_page().as_ref());
        let name = match self.split.orientation() {
            Some(gtk::Orientation::Horizontal) => "horizontal",
            Some(_) => "vertical",
            None => "none",
        };
        if let Some(action) = self.window.lookup_action("split") {
            action.change_state(&name.to_variant());
        }
        if let Some(orientation) = self.split.orientation() {
            self.split_orientation.set(orientation);
        }
        let shown = self.split.orientation().is_some().to_variant();
        self.window.change_action_state("split-shown", &shown);
        self.mark_splits();
        // The content of tabs may have moved, and the keyboard with it or to
        // nowhere. It goes to the pane that is worked in, unless the user is
        // typing somewhere else in the window.
        self.focus_worked_pane();
        self.update_pane_keys();
        self.update_status();
    }

    /// The pane of a split tab that has the keyboard.
    fn focused_pane(&self) -> Option<usize> {
        let count = self.split.members().len();
        let focus = gtk::prelude::RootExt::focus(&self.window)?;
        let holders = self.split.holders();
        let index = holders.iter().position(|h| focus.is_ancestor(h))?;
        (index < count).then_some(index)
    }

    /// The pane that the keys to the pane beside start from: the one with the
    /// keyboard, or the one worked in while the toolbar has it.
    fn pane_of_keys(&self) -> Option<usize> {
        self.focused_pane().or_else(|| {
            let split = self.split.members().len() > 1 && !self.strip.home_shown();
            (split && self.toolbar_has_keyboard()).then(|| self.split.active())
        })
    }

    /// Whether the keyboard is on the toolbar, in one of its menus, or
    /// nowhere.
    fn toolbar_has_keyboard(&self) -> bool {
        let focus = gtk::prelude::RootExt::focus(&self.window);
        focus.is_none_or(|widget| widget.is_ancestor(self.toolbar.widget()))
    }

    /// A menu of the toolbar gives the keyboard back to the pane that it
    /// took it from. GTK leaves it on the button of the menu, where typing
    /// goes nowhere (GitHub issue 42). A button that was reached with the
    /// keyboard keeps it.
    fn watch_toolbar_menus(self: &Rc<Self>) {
        // Whether the keyboard was in a pane before a menu had it.
        let in_pane = Rc::new(Cell::new(false));
        let (weak, seen) = (Rc::downgrade(self), in_pane.clone());
        self.window.connect_focus_widget_notify(move |window| {
            let focus = gtk::prelude::RootExt::focus(window);
            if let (Some(this), Some(focus)) = (weak.upgrade(), focus) {
                if focus.ancestor(gtk::Popover::static_type()).is_none() {
                    seen.set(focus.is_ancestor(this.split.area()));
                }
            }
        });
        for menu in &self.toolbar.menus {
            let (weak, in_pane) = (Rc::downgrade(self), in_pane.clone());
            let taken = Cell::new(false);
            menu.connect_active_notify(move |menu| {
                if menu.is_active() {
                    taken.set(in_pane.get());
                } else if taken.take() {
                    // After GTK moved the keyboard, and after the choice: it
                    // may have opened a dialog, which keeps the keyboard.
                    let weak = weak.clone();
                    glib::idle_add_local_once(move || {
                        if let Some(this) = weak.upgrade() {
                            if this.toolbar_has_keyboard() {
                                this.focus_worked_content();
                            }
                        }
                    });
                }
            });
        }
    }

    /// The keys to the pane beside (GitHub issue 42) work in a split tab
    /// where there is a pane that way. Not in an RDP or VNC pane, nor in a
    /// field: there they mark words, and Ctrl+Shift+O leaves the pane.
    fn update_pane_keys(&self) {
        let pane = self.pane_of_keys().filter(|index| {
            let page = self.split.members().get(*index).cloned();
            let open = self.open.borrow();
            let desktop = open
                .iter()
                .any(|s| Some(&s.page) == page.as_ref() && s.rdp.is_some());
            let focus = gtk::prelude::RootExt::focus(&self.window);
            !desktop && !focus.is_some_and(|f| f.is::<gtk::Text>() || f.is::<gtk::TextView>())
        });
        for direction in split::Direction::ALL {
            let there = pane.is_some_and(|pane| self.split.beside(pane, direction).is_some());
            if let Some(action) = self.window.lookup_action(direction.name()) {
                if let Some(action) = action.downcast_ref::<gio::SimpleAction>() {
                    action.set_enabled(there);
                }
            }
        }
    }

    /// The pane that has the keyboard is the one worked in. GTK gives the
    /// keyboard back by itself after panes moved, without saying so to the
    /// pane; the keyboard elsewhere in the window changes nothing.
    fn follow_focus(&self) {
        let Some(focus) = gtk::prelude::RootExt::focus(&self.window) else {
            return;
        };
        let holders = self.split.holders();
        if let Some(index) = holders.iter().position(|h| focus.is_ancestor(h)) {
            if index != self.split.active() {
                self.split.set_active(index);
                self.mark_splits();
            }
        }
    }

    /// Moves the keyboard to the next pane of a split tab, round.
    fn focus_other_pane(&self) {
        self.follow_focus();
        let members = self.split.members();
        if members.len() < 2 {
            return;
        }
        let next = &members[(self.split.active() + 1) % members.len()];
        if let Some(content) = self.split.content(next) {
            self.focus_content(&content);
        }
    }

    /// Gives the keyboard to what a tab shows: to the terminal itself, not to
    /// a bar above or below it.
    fn focus_content(&self, content: &gtk::Widget) {
        let open = self.open.borrow();
        let view = open.iter().find_map(|session| {
            let view = session.view.as_ref()?;
            (view.widget().upcast_ref::<gtk::Widget>() == content).then_some(session)
        });
        match view.and_then(|session| session.terminal.as_ref()) {
            Some(term) => term.grab_focus(),
            None => {
                content.grab_focus();
            }
        }
    }

    /// What surrounds the terminal of the tab that the user works in.
    fn selected_view(&self) -> Option<Rc<TerminalView>> {
        let page = self.active_page()?;
        let open = self.open.borrow();
        open.iter().find(|s| s.page == page)?.view.clone()
    }

    /// How the terminals of a session look: as it says, otherwise as the
    /// settings say.
    fn look_of(settings: &Settings, extras: &Extras) -> Look {
        let colors = extras
            .terminal_colors
            .as_ref()
            .unwrap_or(&settings.terminal_colors);
        let font = if extras.terminal_font.is_empty() {
            &settings.terminal_font
        } else {
            &extras.terminal_font
        };
        theme::terminal_look(colors, font)
    }

    /// Pastes into a terminal. Text with a line break could run as commands at
    /// once, so the user is asked first.
    fn paste(self: &Rc<Self>, term: &Rc<dyn Terminal>, source: Source) {
        let display = WidgetExt::display(&self.window);
        let clipboard = match source {
            Source::Clipboard => display.clipboard(),
            Source::Primary => display.primary_clipboard(),
        };
        let (weak, term) = (Rc::downgrade(self), Rc::downgrade(term));
        clipboard.read_text_async(gio::Cancellable::NONE, move |text| {
            let text: Option<glib::GString> = text.ok().flatten();
            let text = text.filter(|text| !text.is_empty());
            let (Some(this), Some(term), Some(text)) = (weak.upgrade(), term.upgrade(), text)
            else {
                return;
            };
            if terminal_view::has_line_break(&text) {
                this.ask_before_paste(&term, text.into());
            } else {
                this.paste_text(&term, &text);
            }
        });
    }

    /// The terminals that get what is typed or pasted in this one: itself,
    /// and with MultiExec on and this one taking part, all that take part.
    fn receivers(&self, term: &Rc<dyn Terminal>) -> Vec<Rc<dyn Terminal>> {
        let open = self.open.borrow();
        let multi = self.multi.borrow();
        let of = |session: &Rc<Session>| session.terminal.clone();
        let is_this =
            |session: &&Rc<Session>| of(session).is_some_and(|other| Rc::ptr_eq(&other, term));
        let takes_part = open
            .iter()
            .find(is_this)
            .is_some_and(|session| multi.contains(&session.page));
        if !takes_part || self.multi_alone.get() {
            return vec![term.clone()];
        }
        let members = open.iter().filter(|session| multi.contains(&session.page));
        members.filter_map(of).collect()
    }

    fn paste_text(&self, term: &Rc<dyn Terminal>, text: &str) {
        self.pasting.set(true);
        for term in self.receivers(term) {
            term.paste_text(text);
        }
        self.pasting.set(false);
    }

    /// What was typed in the terminal of `page` goes to the others that take
    /// part in MultiExec.
    fn relay(&self, page: &adw::TabPage, bytes: &[u8]) {
        if self.pasting.get() || self.multi_alone.get() || !self.multi.borrow().contains(page) {
            return;
        }
        let others: Vec<Rc<dyn Terminal>> = {
            let open = self.open.borrow();
            let multi = self.multi.borrow();
            let others = open
                .iter()
                .filter(|session| session.page != *page && multi.contains(&session.page));
            others
                .filter_map(|session| session.terminal.clone())
                .collect()
        };
        for term in others {
            term.send(bytes);
        }
    }

    /// The tabs with a terminal in which something runs, in the order of the
    /// tabs. A terminal whose session has ended is none to type into.
    fn terminal_pages(&self) -> Vec<adw::TabPage> {
        let open = self.open.borrow();
        let pages = (0..self.tabs.n_pages()).map(|i| self.tabs.nth_page(i));
        // The login terminal of an SFTP tab is no place for commands.
        let runs =
            |s: &Rc<Session>| s.terminal.is_some() && s.running.get() && s.kind != Kind::Sftp;
        pages
            .filter(|page| open.iter().any(|s| s.page == *page && runs(s)))
            .collect()
    }

    /// Asks which terminals take part in MultiExec.
    fn choose_multi(self: &Rc<Self>) -> Option<Rc<Chooser>> {
        let pages = self.terminal_pages();
        if pages.len() < 2 {
            self.show_message(&gettext("MultiExec needs at least two terminal tabs."));
            return None;
        }
        let names: Vec<String> = pages.iter().map(|page| page.title().to_string()).collect();
        let chosen: Vec<bool> = {
            let multi = self.multi.borrow();
            pages.iter().map(|page| multi.contains(page)).collect()
        };
        let weak = Rc::downgrade(self);
        let chooser = Chooser::new(&names, &chosen, move |ticked| {
            if let Some(this) = weak.upgrade() {
                let pages = ticked.iter().filter_map(|i| pages.get(*i).cloned());
                this.start_multi(pages.collect());
            }
        });
        chooser.present(&self.window);
        self.multi_chooser.replace(Rc::downgrade(&chooser));
        Some(chooser)
    }

    /// Turns MultiExec on for these tabs. Tabs that are gone meanwhile or
    /// have no terminal do not count, and fewer than two are none.
    fn start_multi(&self, pages: Vec<adw::TabPage>) {
        self.stop_multi();
        let with_terminal = self.terminal_pages();
        let pages: Vec<adw::TabPage> = with_terminal
            .into_iter()
            .filter(|page| pages.contains(page))
            .collect();
        if pages.len() < 2 {
            return;
        }
        self.multi.replace(pages);
        self.multi_alone.set(false);
        self.multi_band.set_alone(false);
        self.mark_multi(true);
        let names: Vec<String> = {
            let multi = self.multi.borrow();
            multi.iter().map(|page| page.title().to_string()).collect()
        };
        self.multi_band.show(&names);
        // All at once (GitHub issues 25 and 47).
        self.set_tiles(true);
    }

    /// The terminals of MultiExec in tiles, or back in their tabs.
    fn set_tiles(&self, on: bool) {
        let pages = self.multi.borrow().clone();
        if on && pages.len() >= 2 {
            if !self.split.groups().is_empty() {
                self.split.dissolve_all();
                self.split_changed();
            }
            self.strip.show_home(false);
            // The selected tab is one of them, so that the tiles show.
            let selected = self.tabs.selected_page();
            if !selected.is_some_and(|page| pages.contains(&page)) {
                self.tabs.set_selected_page(&pages[0]);
            }
            self.split.tile(&pages);
            self.split
                .follow_selection(self.tabs.selected_page().as_ref());
        } else {
            self.split.untile();
        }
        // The keyboard to the selected tab, in its tile or alone.
        if let Some(content) = self
            .tabs
            .selected_page()
            .and_then(|page| self.split.content(&page))
        {
            self.focus_content(&content);
        }
    }

    /// A terminal was closed or its session has ended. If it took part, the
    /// set that the user agreed to is no more: MultiExec ends for all.
    fn multi_lost(&self, page: &adw::TabPage) {
        if self.multi.borrow().contains(page) {
            self.stop_multi();
            let text = gettext("MultiExec was stopped: one of its terminals has ended.");
            self.show_message(&text);
        }
    }

    fn stop_multi(&self) {
        let tiled = self.split.is_tiled();
        self.mark_multi(false);
        self.multi.borrow_mut().clear();
        self.multi_alone.set(false);
        self.multi_band.set_alone(false);
        self.multi_band.show(&[]);
        if tiled {
            self.set_tiles(false);
        }
    }

    /// The pressed button and the orange edges; paused, the edges go.
    fn mark_multi(&self, on: bool) {
        self.window
            .change_action_state("multi-exec-on", &on.to_variant());
        let edges = on && !self.multi_alone.get();
        let multi = self.multi.borrow();
        for session in self.open.borrow().iter() {
            if multi.contains(&session.page) {
                self.strip.set_multi(&session.page, edges);
                if let Some(view) = &session.view {
                    view.set_multi(edges);
                }
            }
        }
    }

    fn ask_before_paste(self: &Rc<Self>, term: &Rc<dyn Terminal>, text: String) {
        let lines = terminal_view::paste_lines(&text);
        // The start of it, readable: what the terminal would get.
        let shown: Vec<String> = lines
            .iter()
            .take(8)
            .map(|line| {
                let line = printable(line);
                match line.char_indices().nth(100) {
                    Some((end, _)) => format!("{}…", &line[..end]),
                    None => line,
                }
            })
            .collect();
        let more = if lines.len() > shown.len() {
            "\n…"
        } else {
            ""
        };
        let heading = gettext("Paste text with line breaks?");
        let body = gettext(
            "Lines: {count}. A program in the terminal may run each of them as a command at once.",
        );
        let mut body = body.replace("{count}", &lines.len().to_string());
        let receivers = self.receivers(term).len();
        if receivers > 1 {
            let text = gettext("MultiExec is on: the text goes to {count} terminals.");
            body = format!("{} {body}", text.replace("{count}", &receivers.to_string()));
        }
        let dialog = adw::AlertDialog::builder()
            .heading(heading)
            .body(format!("{body}\n\n{}{more}", shown.join("\n")))
            .build();
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response("paste", &gettext("_Paste"));
        dialog.set_response_appearance("paste", adw::ResponseAppearance::Suggested);
        // Enter pastes, Escape does not (GitHub issue 43): the question
        // itself is the care taken.
        dialog.set_default_response(Some("paste"));
        dialog.set_close_response("cancel");
        let (weak, term) = (Rc::downgrade(self), Rc::downgrade(term));
        dialog.connect_response(None, move |_, response| {
            let (Some(this), Some(term)) = (weak.upgrade(), term.upgrade()) else {
                return;
            };
            if response == "paste" {
                this.paste_text(&term, &text);
                term.grab_focus();
            }
        });
        self.paste_question.set(Some(&dialog));
        dialog.present(Some(&self.window));
    }

    /// Starts recording the output of the tab into a file that the user picks,
    /// or ends the recording that runs.
    fn toggle_recording(self: &Rc<Self>) {
        let Some(view) = self.selected_view() else {
            return;
        };
        if view.is_recording() {
            view.stop_recording();
            return;
        }
        let title = self.active_page().map(|page| page.title().to_string());
        let time = glib::DateTime::now_local().and_then(|now| now.format("%Y%m%d-%H%M%S"));
        let time = time.map(|time| time.to_string()).unwrap_or_default();
        let name = terminal_view::proposed_name(&title.unwrap_or_default(), &time);
        let dialog = gtk::FileDialog::builder()
            .title(gettext("Record the Output"))
            .initial_name(name)
            .modal(true)
            .build();
        let weak = Rc::downgrade(self);
        dialog.save(Some(&self.window), gio::Cancellable::NONE, move |chosen| {
            let path = chosen.ok().and_then(|file| file.path());
            if let (Some(this), Some(path)) = (weak.upgrade(), path) {
                this.record_to(&view, path);
            }
        });
    }

    /// Records a tab of a session that wants it so into a new file in its
    /// folder, which is created if needed.
    fn record_into(self: &Rc<Self>, view: &Rc<TerminalView>, folder: &str, title: &str) {
        let folder = match folder.strip_prefix("~/") {
            Some(rest) => paths().home().join(rest),
            None => PathBuf::from(folder),
        };
        let time = glib::DateTime::now_local().and_then(|now| now.format("%Y%m%d-%H%M%S"));
        let time = time.map(|time| time.to_string()).unwrap_or_default();
        let place = Place::Folder(folder, title.to_owned(), time);
        self.record_file(view, place);
    }

    fn record_to(self: &Rc<Self>, view: &Rc<TerminalView>, path: PathBuf) {
        self.record_file(view, Place::File(path));
    }

    /// A chosen file is replaced. In the folder of a session the file is a
    /// new one, numbered if another one started in the same second, and the
    /// folder is created for the user alone where it is missing.
    fn record_file(self: &Rc<Self>, view: &Rc<TerminalView>, place: Place) {
        let (weak, view) = (Rc::downgrade(self), Rc::downgrade(view));
        glib::spawn_future_local(async move {
            let opened = gio::spawn_blocking(move || match place {
                Place::File(path) => terminal_log::open(&path).map(|file| (path, file)),
                Place::Folder(folder, title, time) => {
                    lotse_core::files::create_private_dirs(&folder)?;
                    let mut number = 1;
                    loop {
                        let name = terminal_view::numbered_name(&title, &time, number);
                        let path = folder.join(name);
                        match terminal_log::open_new(&path) {
                            Err(err)
                                if err.kind() == std::io::ErrorKind::AlreadyExists
                                    && number < MAX_NUMBERED =>
                            {
                                number += 1;
                            }
                            opened => return opened.map(|file| (path, file)),
                        }
                    }
                }
            })
            .await;
            let (Some(this), Some(view)) = (weak.upgrade(), view.upgrade()) else {
                return;
            };
            match opened {
                Ok(Ok((path, file))) => view.start_recording(Log::start(path, file)),
                Ok(Err(err)) => {
                    let text = gettext("The output cannot be recorded: {reason}");
                    this.show_message(&text.replace("{reason}", &err.to_string()));
                }
                Err(_) => this.show_message(&gettext("internal error")),
            }
        });
    }

    /// The settings window, at the page of this name if any; one at a time.
    fn show_preferences(self: &Rc<Self>, page: Option<&str>) -> Rc<Preferences> {
        if let Some(open) = self.preferences.borrow().upgrade() {
            open.present(&self.window, page);
            return open;
        }
        let weak = Rc::downgrade(self);
        let (weak_include, weak_copy) = (weak.clone(), weak.clone());
        let actions = preferences::Actions {
            change: Box::new(move |change| {
                if let Some(this) = weak.upgrade() {
                    this.change_settings(change);
                }
            }),
            include: Box::new(move |on| {
                if let Some(this) = weak_include.upgrade() {
                    this.set_include(on);
                }
            }),
            copy_colors: Box::new(move |colors| {
                if let Some(this) = weak_copy.upgrade() {
                    this.copy_colors(&colors);
                }
            }),
        };
        let settings = self.settings.borrow().clone();
        let dialog = Preferences::new(&settings, actions);
        self.preferences.replace(Rc::downgrade(&dialog));
        dialog.present(&self.window, page);
        dialog
    }

    /// The Include line of ~/.ssh/config wanted (on) or not, from the
    /// settings window. Off is "Only in Lotse" of the question about it;
    /// on, ssh reads its own files again, and the question comes when a
    /// session is saved (decision 359).
    fn set_include(self: &Rc<Self>, on: bool) {
        if on {
            lotse_core::ssh::set_own_config(None);
            self.change_settings(|settings| settings.ssh_config_include = true);
            return;
        }
        let this = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let kept = crate::new_session::keep_ssh_config().await;
            let Some(this) = this.upgrade() else { return };
            match kept {
                Ok(()) => this.change_settings(|settings| settings.ssh_config_include = false),
                Err(reason) => {
                    this.show_message(&printable(&reason));
                    // The row shows the setting as it is.
                    let settings = this.settings.borrow().clone();
                    this.apply_settings(&settings);
                }
            }
        });
    }

    /// A copy of these colors as a new own scheme, opened in the program for
    /// text; it is chosen once Refresh has read it.
    fn copy_colors(self: &Rc<Self>, colors: &TerminalColors) {
        let look = theme::terminal_look(colors, settings::TERMINAL_FONT);
        let title = theme::color_choices()
            .into_iter()
            .find(|(c, _)| c == colors)
            .map_or_else(|| colors.name().to_owned(), |(_, title)| title);
        let title = gettext("{name}, own").replace("{name}", &title);
        let base = colors.name().to_owned();
        let own = lotse_core::themes::Colors {
            foreground: look.foreground,
            background: look.background,
            palette: look.palette,
        };
        let this = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let dir = paths().config();
            let written = gio::spawn_blocking(move || {
                lotse_core::themes::write_copy(&dir, &base, &title, &own)
            })
            .await;
            let Some(this) = this.upgrade() else { return };
            match written {
                Ok(Ok(path)) => {
                    toolbar::open_file(Some(this.window.clone().upcast()), path);
                }
                Ok(Err(err)) => {
                    let text = gettext("The colors could not be copied: {reason}");
                    this.show_message(&text.replace("{reason}", &err.to_string()));
                }
                Err(_) => this.show_message(&gettext("internal error")),
            }
        });
    }

    /// Starts the session of an SSH tab again in the same tab, after it ended.
    fn reconnect(self: &Rc<Self>, session: &Rc<Session>) {
        let command = session.command.borrow().clone();
        let (Some(term), Some(view), Some(command)) = (&session.terminal, &session.view, &command)
        else {
            return;
        };
        if session.running.replace(true) {
            return;
        }
        // What is typed at the start of a session is not for other terminals.
        self.multi_lost(&session.page);
        view.offer_reconnect(false);
        if self.settings.borrow().connection_notice {
            if let Some(notice) = &*session.notice.borrow() {
                term.feed(format!("\r\n{notice}").as_bytes());
            }
        }
        // Its connection was let go when the process ended; from here on it
        // is held again.
        if let Some(id) = session.master {
            ssh_masters::resumed(id);
        }
        let (term, command) = (term.clone(), session.to_start(command.clone()));
        let (weak, session) = (Rc::downgrade(self), Rc::downgrade(session));
        glib::spawn_future_local(async move {
            // A connection that is about to end would take this one with it.
            ssh_masters::wait_until_idle().await;
            let end = {
                let (weak, session) = (weak.clone(), session.clone());
                move || {
                    if let Some(session) = session.upgrade() {
                        session.running.set(false);
                        explain_way(&session);
                        if let Some(view) = &session.view {
                            view.offer_reconnect(true);
                        }
                        // Not started: its connection is let go again.
                        if let Some(id) = session.master.filter(|_| session.kind == Kind::Ssh) {
                            ssh_masters::idle(id);
                        }
                    }
                    if let Some(this) = weak.upgrade() {
                        this.update_status();
                    }
                }
            };
            let spawned = term.clone();
            term.spawn(
                &command,
                Box::new(move |result| {
                    if let Err(err) = result {
                        end();
                        let text = gettext("Could not start the process:");
                        spawned.feed(format!("{text} {err}\r\n").as_bytes());
                    }
                }),
            );
            term.grab_focus();
            if let (Some(this), Some(session)) = (weak.upgrade(), session.upgrade()) {
                this.update_status();
                if let Some(master) = session.master {
                    this.set_connected(master, session.connected.get().map(|_| false));
                }
                this.check_connections();
                // Its connection may be a new one, which takes a login:
                // asked again soon, as for a new tab.
                if let Some(master) = session.master.filter(|_| session.connected.get().is_some()) {
                    this.check_until_up(master);
                }
            }
        });
    }

    fn selected_terminal(&self) -> Option<Rc<dyn Terminal>> {
        let page = self.active_page()?;
        let open = self.open.borrow();
        open.iter().find(|s| s.page == page)?.terminal.clone()
    }

    fn clear_entry(&self) {
        self.suggestions.quietly(|| self.quick_entry.set_text(""));
    }

    fn quick_connect(self: &Rc<Self>) {
        let entry = self.quick_entry.clone();
        self.connect_typed(&entry);
    }

    /// Empties a quick connect field after its address was taken.
    fn clear_typed(&self, entry: &gtk::Entry) {
        if *entry == self.quick_entry {
            self.clear_entry();
        } else {
            entry.set_text("");
        }
    }

    /// Connects to the address in the quick connect field of the window or
    /// of the start page.
    fn connect_typed(self: &Rc<Self>, entry: &gtk::Entry) {
        let text = entry.text();
        if let Some(parsed) = Plain::from_url(&text) {
            match parsed {
                Ok(session) => {
                    self.clear_typed(entry);
                    self.open_plain(&session);
                }
                Err(err) => {
                    entry.add_css_class("error");
                    self.show_message(&err.message());
                }
            }
            return;
        }
        if let Some(parsed) = Profile::from_url(&text) {
            match parsed {
                Ok(profile) => {
                    self.clear_typed(entry);
                    self.open_rdp_url(profile);
                }
                Err(err) => {
                    entry.add_css_class("error");
                    self.show_message(&err.message());
                }
            }
            return;
        }
        match Target::parse(&text) {
            Ok(target) => {
                self.clear_typed(entry);
                self.open_ssh(&target);
            }
            Err(err) => {
                entry.add_css_class("error");
                self.show_message(&err.message());
            }
        }
    }

    /// Opens an RDP URL. A host that is the name of a profile means the profile.
    fn open_rdp_url(self: &Rc<Self>, typed: Profile) {
        let this = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let dir = paths().config();
            let loaded = gio::spawn_blocking(move || profile::load(&dir)).await;
            let Some(this) = this.upgrade() else { return };
            let Ok(loaded) = loaded else {
                this.show_message(&gettext("The RDP profiles could not be read."));
                return;
            };
            for error in &loaded.errors {
                glib::g_message!("lotse", "{}", error);
            }
            match loaded.resolve(&typed) {
                Some(profile) => {
                    this.open_rdp(&profile);
                }
                None => this.profile_error(&typed.name),
            }
        });
    }

    /// Opens a profile from the tree, as its file is now: the tree may be older,
    /// and restrictions set since then must count.
    fn open_stored_rdp(self: &Rc<Self>, id: &str) {
        let this = Rc::downgrade(self);
        let id = id.to_owned();
        glib::spawn_future_local(async move {
            let dir = paths().config();
            let loaded = gio::spawn_blocking(move || profile::load(&dir)).await;
            let Some(this) = this.upgrade() else { return };
            let loaded = loaded.unwrap_or_default();
            match loaded.profiles.iter().find(|p| p.id == id) {
                Some(profile) => {
                    this.open_rdp(profile);
                }
                None => this.profile_error(&id),
            }
        });
    }

    fn profile_error(&self, name: &str) {
        let text = gettext("The RDP profile {name} has an error and is not used.");
        self.show_message(&text.replace("{name}", &printable(name)));
    }

    fn open_rdp(self: &Rc<Self>, profile: &Profile) -> Rc<RdpTab> {
        let title = if profile.id.is_empty() {
            profile.label()
        } else {
            profile.name.clone()
        };
        let key = (!profile.id.is_empty()).then(|| profile.key());
        let bookmark = crate::manage::of_profile(profile);
        if let Some(gateway) = profile.gateway.clone() {
            let tab = self.open_through(&title, key, Kind::Rdp, profile, gateway);
            self.note_bookmark(&tab, bookmark);
            self.note_files(&tab, profile.ssh_target());
            return tab;
        }
        let tab = self.add_rdp_tab(&title, key);
        self.note_bookmark(&tab, bookmark);
        self.note_files(&tab, profile.ssh_target());
        let profile = profile.clone();
        let weak = Rc::downgrade(&tab);
        // The view gets its size in the next frame.
        glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
            if let Some(tab) = weak.upgrade() {
                tab.connect(&profile);
            }
        });
        tab
    }

    /// A tab with the desktop of a VNC server.
    fn open_vnc(
        self: &Rc<Self>,
        host: &str,
        port: u16,
        gateway: Option<&Gateway>,
        title: &str,
        key: Option<String>,
    ) -> Rc<RdpTab> {
        let profile = Profile {
            name: title.to_owned(),
            host: host.to_owned(),
            port,
            ..Profile::default()
        };
        let bookmark = crate::manage::of_link(Link::Vnc {
            host: host.to_owned(),
            port,
            gateway: gateway.cloned(),
        });
        if let Some(gateway) = gateway {
            let tab = self.open_through(title, key, Kind::Vnc, &profile, gateway.clone());
            self.note_bookmark(&tab, bookmark);
            return tab;
        }
        let tab = self.add_desktop_tab(title, key, Kind::Vnc);
        self.note_bookmark(&tab, bookmark);
        let weak = Rc::downgrade(&tab);
        // The view gets its size in the next frame.
        glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
            if let Some(tab) = weak.upgrade() {
                tab.connect_vnc(&profile);
            }
        });
        tab
    }

    /// What "Bookmark This Session…" shows for the tab of this desktop.
    fn note_bookmark(&self, tab: &Rc<RdpTab>, bookmark: NewSession) {
        if let Some(session) = self.session_of_desktop(tab) {
            session.bookmark.replace(Some(bookmark));
        }
    }

    /// Where the files of the computer of this desktop are, over SSH.
    fn note_files(&self, tab: &Rc<RdpTab>, target: Target) {
        if let Some(session) = self.session_of_desktop(tab) {
            session.files_target.replace(Some(target));
        }
        self.update_status();
    }

    fn session_of_desktop(&self, tab: &Rc<RdpTab>) -> Option<Rc<Session>> {
        let open = self.open.borrow();
        let ours = |s: &&Rc<Session>| s.rdp.as_ref().is_some_and(|t| Rc::ptr_eq(t, tab));
        open.iter().find(ours).cloned()
    }

    /// "Connect over SSH" in the sidebar of an RDP tab (GitHub issue 48): a
    /// login of its own for the files, which may ask what ssh asks in a
    /// dialog. On Linux it shares the connection of an SSH tab of the same
    /// computer, or is shared by the next one.
    fn connect_files_over_ssh(self: &Rc<Self>) {
        let Some(session) = self.selected_session() else {
            return;
        };
        let Some(target) = session.files_target.borrow().clone() else {
            return;
        };
        if session.files_login.borrow().is_some() {
            return;
        }
        let this = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let prepared = gio::spawn_blocking(|| ssh::prepare(platform::ssh()))
                .await
                .ok()
                .and_then(Result::ok)
                .flatten();
            let command = platform::ssh().command(&target, prepared.as_deref());
            let Some(argv) = lotse_core::ssh::sftp_login_command(&command.argv) else {
                return;
            };
            let mut env = command.env.clone();
            if let Some(socket) = files_askpass(prepared).await {
                env.extend(crate::askpass::environment(
                    &socket,
                    &crate::carriers::askpass_program(),
                ));
            }
            let mut stations = target
                .jump
                .as_deref()
                .map(lotse_core::chain::split)
                .unwrap_or_default();
            stations.push(target.host.clone());
            session.files_login.replace(Some(crate::sftp::Start {
                argv,
                env,
                login: Some((target.label(), stations)),
            }));
            let Some(this) = this.upgrade() else { return };
            let shown = this.selected_session();
            if this.shows_sftp() && shown.is_some_and(|s| Rc::ptr_eq(&s, &session)) {
                this.show_sftp(true);
            }
        });
    }

    /// How the files of this tab are reached, where it has a connection for
    /// them: a connected SSH tab, an SFTP tab, an RDP tab whose files were
    /// asked for. Not a tab that shows the files of another.
    fn files_source(session: &Rc<Session>) -> Option<FilesSource> {
        if session.offers_ssh_files() {
            let login = session.files_login.borrow().clone()?;
            return Some(Rc::new(move || Some(login.clone())));
        }
        let own = match session.kind {
            Kind::Ssh => session.is_up() && session.connected.get() != Some(false),
            Kind::Sftp => session.files.is_some() && session.shows_connected(),
            _ => false,
        };
        if !own {
            return None;
        }
        let (master, of) = (session.master, Rc::downgrade(session));
        Some(Rc::new(move || files_start(master, &of)))
    }

    /// The servers of the other tabs, for the left column of a files view
    /// (GitHub issue 49).
    fn offer_servers(self: &Rc<Self>, view: &Rc<FilesView>) {
        let (this, own) = (Rc::downgrade(self), Rc::downgrade(view));
        view.offer_servers(move || {
            let Some(this) = this.upgrade() else {
                return Vec::new();
            };
            let open = this.open.borrow();
            let others = open.iter().filter(|s| {
                let shown = s.files_view.as_ref().map(Rc::downgrade);
                !shown.is_some_and(|shown| shown.ptr_eq(&own))
            });
            others
                .filter_map(|s| {
                    Some(Server {
                        name: s.page.title().to_string(),
                        start: Self::files_source(s)?,
                    })
                })
                .collect()
        });
    }

    /// "Open in Two Columns" in the sidebar: the files of the selected tab
    /// in a tab of their own, this computer on the left (GitHub issue 49).
    fn open_two_columns(self: &Rc<Self>) {
        let Some(session) = self.selected_session() else {
            return;
        };
        let Some(start) = Self::files_source(&session) else {
            return;
        };
        let remote = SftpBrowser::new(Box::new(move || start()));
        remote.set_server_name(&session.label);
        remote.without_terminal();
        let view = FilesView::new(&remote);
        self.place_divider(&view);
        self.offer_servers(&view);
        let page = self.tabs.append(&split::wrap(view.widget()));
        let taken: Vec<String> = self
            .open
            .borrow()
            .iter()
            .map(|s| s.page.title().to_string())
            .collect();
        page.set_title(&unique_title(&session.page.title(), &taken));
        self.strip.add(&page, Kind::Sftp);
        let opened = Rc::new(Session {
            page: page.clone(),
            alias: None,
            label: session.label.clone(),
            running: Cell::new(true),
            // Its connection is the one of the other tab.
            connected: Cell::new(Some(true)),
            rdp: None,
            terminal: None,
            view: None,
            command: RefCell::default(),
            master: None,
            browser: RefCell::new(Some(remote.clone())),
            kind: Kind::Sftp,
            files: None,
            files_view: Some(view),
            ftp: None,
            sessions_chosen: Cell::new(false),
            files_offered: Cell::new(false),
            extras: Extras::default(),
            endpoint: RefCell::new(session.endpoint.borrow().clone()),
            jumps: RefCell::new(session.jumps.borrow().clone()),
            log_level: RefCell::default(),
            since: Cell::new(Some(Instant::now())),
            was_up: Cell::new(true),
            notice: RefCell::default(),
            load: RefCell::default(),
            gateway: None,
            again: RefCell::default(),
            bookmark: RefCell::default(),
            files_target: RefCell::default(),
            files_login: RefCell::default(),
            files_offer: RefCell::default(),
        });
        self.open.borrow_mut().push(opened);
        let window = self.window.downgrade();
        remote.connect_changed(move || {
            if let Some(window) = window.upgrade() {
                let _ = WidgetExt::activate_action(&window, "win.refresh-status", None);
            }
        });
        self.tabs.set_selected_page(&page);
        remote.start();
        self.update_status();
    }

    /// "Connect over SSH", with what it does, for the sidebar of an RDP tab.
    fn files_offer_of(&self, session: &Session) -> gtk::Widget {
        if let Some(offer) = &*session.files_offer.borrow() {
            return offer.clone();
        }
        let target = session.files_target.borrow().clone().unwrap_or_default();
        let text = match &target.user {
            Some(user) => gettext(
                "Lotse can log in to {host} as {user} over SSH, on port 22, and show its files here.",
            )
            .replace("{user}", user),
            None => gettext(
                "Lotse can log in to {host} over SSH, on port 22, and show its files here.",
            ),
        }
        .replace("{host}", &target.host);
        let note = gettext(
            "The computer needs an SSH server. On Windows that is the optional feature \"OpenSSH Server\".",
        );
        let button = gtk::Button::with_mnemonic(&gettext("_Connect over SSH"));
        button.add_css_class("pill");
        button.add_css_class("suggested-action");
        button.set_halign(gtk::Align::Center);
        button.set_action_name(Some("win.files-over-ssh"));
        let page = adw::StatusPage::builder()
            .icon_name("folder-remote-symbolic")
            .title(gettext("Files over SSH"))
            .description(format!("{text}\n\n{note}"))
            .child(&button)
            .build();
        page.add_css_class("compact");
        let page: gtk::Widget = page.upcast();
        self.side.browsers.add_child(&page);
        session.files_offer.replace(Some(page.clone()));
        page
    }

    /// A desktop tab behind an SSH gateway: it logs in to the gateway in a
    /// terminal of its own, which keeps the shared connection, starts the
    /// forwarding and then connects through it.
    fn open_through(
        self: &Rc<Self>,
        title: &str,
        key: Option<String>,
        kind: Kind,
        profile: &Profile,
        gateway: Gateway,
    ) -> Rc<RdpTab> {
        // From here on no master is ended that this tab might use.
        let id = ssh_masters::add();
        let link = Rc::new(gateway_link::Link::new(
            gateway,
            &profile.host,
            profile.port,
            id,
        ));
        let tab = self.add_desktop_tab_through(title, key, kind, Some(link.clone()));
        tab.remember(profile, kind == Kind::Vnc);
        let (weak, tab_weak, link_weak) = (
            Rc::downgrade(self),
            Rc::downgrade(&tab),
            Rc::downgrade(&link),
        );
        let again = profile.clone();
        tab.connect_again(move || {
            if let (Some(this), Some(tab), Some(link)) =
                (weak.upgrade(), tab_weak.upgrade(), link_weak.upgrade())
            {
                this.go_through(&tab, &link, again.clone());
            }
        });
        let (weak, tab_weak) = (Rc::downgrade(self), Rc::downgrade(&tab));
        let profile = profile.clone();
        // The view gets its size in the next frame.
        glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
            if let (Some(this), Some(tab)) = (weak.upgrade(), tab_weak.upgrade()) {
                this.go_through(&tab, &link, profile);
            }
        });
        tab
    }

    /// The way to the desktop through its gateway, and then the connection.
    fn go_through(
        self: &Rc<Self>,
        tab: &Rc<RdpTab>,
        link: &Rc<gateway_link::Link>,
        profile: Profile,
    ) {
        // One attempt at a time: "Connect again" twice must not start two
        // forwardings.
        let Some(busy) = link.begin() else { return };
        let (weak, tab_weak, link) = (Rc::downgrade(self), Rc::downgrade(tab), link.clone());
        let look = Self::look_of(&self.settings.borrow(), &Extras::default());
        glib::spawn_future_local(async move {
            let _busy = busy;
            let label = link.gateway.label();
            let fail = |tab: &RdpTab, text: String| tab.fail(&text);
            // A master that is about to end would take the forwarding with it.
            ssh_masters::wait_until_idle().await;
            let prepared = gio::spawn_blocking(|| ssh::prepare(platform::ssh()))
                .await
                .unwrap_or_else(|_| Err(gettext("internal error")));
            let Some(tab) = tab_weak.upgrade().filter(|_| !link.is_closed()) else {
                return;
            };
            let dir = match prepared {
                Ok(Some(dir)) => dir,
                Ok(None) => {
                    // Not shared here (Windows): the login forwards itself.
                    link.give_up();
                    return Self::through_own_login(weak, tab, link, profile, look).await;
                }
                Err(_) => {
                    link.give_up();
                    let text = gettext(
                        "The SSH gateway needs a shared connection, which is not possible here.",
                    );
                    return fail(&tab, text);
                }
            };
            let resolve = |target: Target| {
                let control_dir = dir.clone();
                async move {
                    gio::spawn_blocking(move || {
                        platform::ssh().resolve(&target, Some(&control_dir))
                    })
                    .await
                    .unwrap_or_default()
                }
            };
            let mut target = link.gateway.target();
            let mut resolved = resolve(target.clone()).await;
            // A session as the only station brings its own jump hosts: they
            // go through the proxy that outlives the login (as in open_ssh).
            let jumps = resolved.jumps.clone();
            if target.jump.is_none()
                && !jumps.is_empty()
                && lotse_core::chain::first_wrong(&jumps).is_none()
            {
                target.jump = Some(lotse_core::chain::join(&jumps));
                resolved = resolve(target.clone()).await;
            }
            if link.is_closed() {
                return;
            }
            let Some(path) = resolved.control_path else {
                link.give_up();
                let text = gettext(
                    "The connection to the SSH gateway {gateway} cannot be shared, which it needs.",
                );
                return fail(&tab, text.replace("{gateway}", &label));
            };
            link.resolve(path.clone());
            // A terminal of its own logs in and keeps the shared connection
            // while the tab is there, also when it was there before.
            let login = match link.login() {
                Some(login) => login,
                None => {
                    let (widget, term) = platform::create_terminal(&look);
                    let login = link.set_login(&widget, term.clone());
                    // The way, before ssh asks anything; not part of what
                    // ssh says.
                    let notice = lotse_core::chain::notice(link.gateway.stations(), &link.target());
                    let fed = Instant::now();
                    term.feed(notice.as_bytes());
                    // ssh writes from below the notice, once it is shown.
                    login.shown_since(fed, NOTICE_TIME).await;
                    if link.is_closed() {
                        return;
                    }
                    let ended = login.ended.clone();
                    term.connect_ended(Box::new(move |_| ended.set(true)));
                    let ended = login.ended.clone();
                    let command = gateway_link::login_command(&target, &link.gateway, &dir);
                    term.spawn(
                        &command,
                        Box::new(move |result| {
                            if result.is_err() {
                                ended.set(true);
                            }
                        }),
                    );
                    login
                }
            };
            let check = platform::ssh().check_command(&path);
            let mut asked = 0;
            loop {
                // Read before the check: with ControlPersist, ssh ends once
                // its connection went into the background, which may happen
                // while the check runs. Ended before the check and still no
                // connection: the login failed.
                let ended = login.ended.get();
                let alive = match check.clone() {
                    Some(argv) => io::run(io::succeeds(argv, CHECK_TIME))
                        .await
                        .unwrap_or(false),
                    None => false,
                };
                if alive {
                    break;
                }
                if link.is_closed() {
                    return;
                }
                if ended {
                    // Not a recording of the output: that gives up what it
                    // has when the width changes, and a login that takes
                    // a while is shown, which widens its terminal.
                    let said = login.term.since_start(usize::MAX);
                    link.forget_login();
                    let later = link.gateway.stations()[1..].to_vec();
                    let levels = gateway_link::log_levels(later).await;
                    let text = link.gateway.login_message(&said, &link.target(), &levels);
                    return fail(&tab, text);
                }
                // Asked for a password, a key or a host key: the user answers
                // in the terminal.
                asked += 1;
                if asked == 2 {
                    tab.show_login(&login.widget);
                    login.term.grab_focus();
                }
                glib::timeout_future(Duration::from_millis(250)).await;
            }
            if link.is_closed() {
                return;
            }
            match link.start(&path).await {
                // `start` ends a forwarding at once when the tab was closed.
                _ if link.is_closed() => {}
                Ok(port) => {
                    tab.set_through(Some(port));
                    if tab.is_vnc() {
                        tab.connect_vnc(&profile);
                    } else {
                        tab.connect(&profile);
                    }
                    if let Some(this) = weak.upgrade() {
                        this.check_connections();
                    }
                }
                Err(reason) => {
                    let text =
                        gettext("The SSH gateway {gateway} did not forward to {target}: {reason}")
                            .replace("{gateway}", &label)
                            .replace("{target}", &link.target())
                            .replace("{reason}", &reason);
                    fail(&tab, text);
                }
            }
        });
    }

    /// Where connections cannot be shared: a terminal of its own logs in to
    /// the gateway with a forwarding of its own, which stands as long as its
    /// ssh runs. The way is there once the forwarding takes connections.
    async fn through_own_login(
        weak: Weak<Self>,
        tab: Rc<RdpTab>,
        link: Rc<gateway_link::Link>,
        profile: Profile,
        look: Look,
    ) {
        let mut target = link.gateway.target();
        let resolve = |target: Target| async move {
            gio::spawn_blocking(move || platform::ssh().resolve(&target, None))
                .await
                .unwrap_or_default()
        };
        // A session as the only station brings its own jump hosts.
        let jumps = resolve(target.clone()).await.jumps;
        if target.jump.is_none()
            && !jumps.is_empty()
            && lotse_core::chain::first_wrong(&jumps).is_none()
        {
            target.jump = Some(lotse_core::chain::join(&jumps));
        }
        if link.is_closed() {
            return;
        }
        let (login, port) = match (link.login(), link.local_port()) {
            (Some(login), Some(port)) => (login, port),
            _ => {
                link.forget_login();
                let port = gio::spawn_blocking(lotse_core::gateway::free_port)
                    .await
                    .ok()
                    .and_then(Result::ok);
                let Some(port) = port else {
                    return tab.fail(&gettext("No free port was found on this computer."));
                };
                let command = gateway_link::own_login_command(
                    &target,
                    &link.gateway,
                    port,
                    &link.host,
                    link.port,
                );
                let Some(command) = command else {
                    let text =
                        gettext("The SSH gateway {gateway} did not forward to {target}: {reason}")
                            .replace("{gateway}", &link.gateway.label())
                            .replace("{target}", &link.target())
                            .replace("{reason}", &gettext("ssh could not be started."));
                    return tab.fail(&text);
                };
                let (widget, term) = platform::create_terminal(&look);
                let login = link.set_login(&widget, term.clone());
                let notice = lotse_core::chain::notice(link.gateway.stations(), &link.target());
                let fed = Instant::now();
                term.feed(notice.as_bytes());
                login.shown_since(fed, NOTICE_TIME).await;
                if link.is_closed() {
                    return;
                }
                let ended = login.ended.clone();
                term.connect_ended(Box::new(move |_| ended.set(true)));
                let ended = login.ended.clone();
                term.spawn(
                    &command,
                    Box::new(move |result| {
                        if result.is_err() {
                            ended.set(true);
                        }
                    }),
                );
                link.set_own_forward(port);
                (login, port)
            }
        };
        let mut asked = 0;
        loop {
            if link.is_closed() {
                return;
            }
            if login.ended.get() {
                let said = login.term.since_start(usize::MAX);
                link.forget_login();
                let later = link.gateway.stations()[1..].to_vec();
                let levels = gateway_link::log_levels(later).await;
                let text = link.gateway.login_message(&said, &link.target(), &levels);
                return tab.fail(&text);
            }
            if gateway_link::listens(port).await {
                break;
            }
            // Asked for a password, a key or a host key: the user answers
            // in the terminal.
            asked += 1;
            if asked == 2 {
                tab.show_login(&login.widget);
                login.term.grab_focus();
            }
            glib::timeout_future(Duration::from_millis(250)).await;
        }
        if link.is_closed() {
            return;
        }
        tab.set_through(Some(port));
        if tab.is_vnc() {
            tab.connect_vnc(&profile);
        } else {
            tab.connect(&profile);
        }
        if let Some(this) = weak.upgrade() {
            this.check_connections();
        }
    }

    fn new_session(self: &Rc<Self>) -> Rc<NewSessionDialog> {
        let weak = Rc::downgrade(self);
        let dialog = NewSessionDialog::new(move |saved: Saved| {
            let Some(this) = weak.upgrade() else { return };
            this.sessions.reload();
            if let Some(backup) = saved.backup {
                let text = gettext("~/.ssh/config was extended. Backup: {file}");
                this.show_message(&text.replace("{file}", &backup.display().to_string()));
            }
        });
        dialog.set_sessions(self.session_aliases());
        dialog.set_folders(self.sessions.folder_names());
        dialog.present(&self.window);
        dialog
    }

    /// The actions of the menu of a tab, on the tab it was opened on.
    fn setup_tab_menu(self: &Rc<Self>) {
        let group = &self.tab_actions;
        for name in ["bookmark", "edit", "close"] {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(self);
            action.connect_activate(move |action, _| {
                let Some(this) = weak.upgrade() else { return };
                let Some(page) = this.menu_page.borrow().clone() else {
                    return;
                };
                match action.name().as_str() {
                    "bookmark" => this.bookmark_tab(&page),
                    "edit" => this.edit_tab_session(&page),
                    _ => this.close_split_tab(&page),
                }
            });
            group.add_action(&action);
        }
        self.window.insert_action_group("tab", Some(group));
    }

    /// The entries of the menu of a tab: its name, its action and whether
    /// it can be chosen. A tab of a session of the tree edits it, any other
    /// saves its connection as a session (GitHub issue 46).
    fn tab_menu_entries(&self, page: &adw::TabPage) -> Vec<(String, &'static str, bool)> {
        let open = self.open.borrow();
        let session = open.iter().find(|s| s.page == *page);
        let saved = session.is_some_and(|s| self.saved_host(s).is_some());
        let first = if saved {
            (gettext("Edit Session…"), "edit", true)
        } else {
            let can = session.is_some_and(|s| s.bookmark.borrow().is_some());
            (gettext("Bookmark This Session…"), "bookmark", can)
        };
        vec![first, (gettext("Close Tab"), "close", true)]
    }

    /// The session of the tree that a tab was opened from.
    fn saved_host(&self, session: &Session) -> Option<Host> {
        let key = session.alias.as_deref()?;
        self.sessions.tree().host_by_key(key)
    }

    fn tab_menu(self: &Rc<Self>, page: &adw::TabPage, widget: &gtk::Widget, x: f64, y: f64) {
        let entries = self.tab_menu_entries(page);
        let model = gio::Menu::new();
        for (text, name, enabled) in &entries {
            model.append(Some(text), Some(&format!("tab.{name}")));
            let action = self.tab_actions.lookup_action(name);
            if let Some(action) = action.and_downcast::<gio::SimpleAction>() {
                action.set_enabled(*enabled);
            }
        }
        self.menu_page.replace(Some(page.clone()));
        let menu = gtk::PopoverMenu::builder()
            .menu_model(&model)
            .has_arrow(false)
            .build();
        menu.set_parent(widget);
        let place = gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1);
        menu.set_pointing_to(Some(&place));
        menu.connect_closed(|menu| {
            let menu = menu.clone();
            // After the chosen action has run.
            glib::idle_add_local_once(move || menu.unparent());
        });
        menu.popup();
    }

    /// "Bookmark This Session…": the dialog of a new session with what the
    /// tab connects to, the keyboard on the name.
    fn bookmark_tab(self: &Rc<Self>, page: &adw::TabPage) {
        let bookmark = {
            let open = self.open.borrow();
            let session = open.iter().find(|s| s.page == *page);
            session.and_then(|s| s.bookmark.borrow().clone())
        };
        let Some(bookmark) = bookmark else { return };
        let dialog = self.new_session();
        dialog.prefill(&bookmark);
        dialog.start_on_name();
        *self.session_dialog.borrow_mut() = Rc::downgrade(&dialog);
    }

    /// "Edit Session…": as the menu of its row in the tree.
    fn edit_tab_session(self: &Rc<Self>, page: &adw::TabPage) {
        let host = {
            let open = self.open.borrow();
            let session = open.iter().find(|s| s.page == *page);
            session.and_then(|s| self.saved_host(s))
        };
        let request = match host {
            Some(Host::Ssh(ssh)) if !self.sessions.is_own_ssh(&ssh.alias) => {
                Request::EditConfig(ssh.alias)
            }
            Some(host) => Request::Edit(host),
            None => return,
        };
        self.tree_request(request);
    }

    /// The aliases of the SSH sessions, sorted, for a list of stations.
    /// The SSH sessions that can be a station, for the lists of jump hosts
    /// and gateways: those marked as jump hosts first, in their order
    /// (GitHub issue 30), then the others by name.
    fn session_aliases(&self) -> Vec<String> {
        let tree = self.sessions.tree();
        let mut aliases: Vec<String> = tree
            .ssh_hosts
            .iter()
            .flat_map(|h| h.names().cloned())
            .filter(|alias| lotse_core::chain::station_ok(alias))
            .collect();
        aliases.sort();
        aliases.dedup();
        marked_first(aliases, &tree.jump_hosts)
    }

    /// Everything that names sessions is read again after a change of the tree.
    fn tree_changed(self: &Rc<Self>) {
        self.sessions.reload();
        glib::spawn_future_local(forwards::load(true));
    }

    /// Opens the session of this name, as `lotse --connect` asks.
    pub fn connect_by_name(self: &Rc<Self>, name: String) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let (home, config) = (paths().home(), paths().config());
            let tree = gio::spawn_blocking(move || {
                // At the start the settings may not be read yet: which
                // configuration ssh reads is settled before it runs.
                let _ = lotse_core::store::apply_own_config(&config, platform::ssh_config_path);
                crate::sessions::load(&home, &config)
            })
            .await;
            let Some(this) = weak.upgrade() else { return };
            match tree.ok().and_then(|tree| tree.host_named(&name)) {
                Some(host) => this.open_host(&host),
                None => this.show_message(
                    &gettext("There is no session named “{name}”.")
                        .replace("{name}", &printable(&name)),
                ),
            }
        });
    }

    /// A tool of the menu, for what is selected in the tree.
    fn for_selected(self: &Rc<Self>, tool: Tool) {
        let request = match (tool, self.sessions.selected()) {
            (Tool::Ping, Selected::Host(host)) => Request::Ping(host),
            (Tool::Port, Selected::Host(host)) => Request::CheckPort(host),
            (Tool::Folder, Selected::Folder(path)) => Request::OpenAll(path),
            (Tool::FolderSymbol, Selected::Folder(path)) => {
                let question = self.ask_folder_symbol(path);
                self.tree_question.set(Some(&question));
                return;
            }
            (Tool::Folder | Tool::FolderSymbol, _) => {
                self.show_message(&gettext("Select a folder in the session tree first."));
                return;
            }
            // The fields are empty then (GitHub issue 57).
            (Tool::Port, _) => {
                self.show_ports(None, None);
                return;
            }
            (Tool::Ping, _) => {
                self.show_message(&gettext("Select a session in the session tree first."));
                return;
            }
        };
        self.tree_request(request);
    }

    /// Asks which symbol a folder of the tree gets, and stores it in
    /// sessions.toml on a worker thread.
    fn ask_folder_symbol(self: &Rc<Self>, path: Vec<String>) -> adw::AlertDialog {
        let current = self.sessions.folder_icon(&path);
        let choice = crate::sidebar::symbol_choice(current);
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("Symbol of the Folder"))
            .body(printable(&path.join("/")))
            .extra_child(&choice)
            .build();
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response("set", &gettext("_OK"));
        dialog.set_response_appearance("set", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("set"));
        dialog.set_close_response("cancel");
        let weak = Rc::downgrade(self);
        dialog.connect_response(None, move |_, response| {
            let Some(this) = weak.upgrade() else { return };
            if response != "set" {
                return;
            }
            let icon = crate::sidebar::chosen_symbol(&choice);
            let path = path.clone();
            let weak = Rc::downgrade(&this);
            glib::spawn_future_local(async move {
                let (home, config) = (paths().home(), paths().config());
                let done = gio::spawn_blocking(move || {
                    crate::manage::set_folder_icon(&home, &config, &path, icon)
                })
                .await;
                let Some(this) = weak.upgrade() else { return };
                match done {
                    Ok(Ok(())) => {}
                    Ok(Err(text)) => this.show_message(&printable(&text)),
                    Err(_) => this.show_message(&gettext("internal error")),
                }
                this.tree_changed();
            });
        });
        dialog.present(Some(&self.window));
        dialog
    }

    /// Asks for a new SSH key and makes it with ssh-keygen.
    fn generate_key(self: &Rc<Self>) {
        let comment = format!(
            "{}@{}",
            glib::user_name().to_string_lossy(),
            glib::host_name()
        );
        let weak = Rc::downgrade(self);
        let dialog = KeyDialog::present(
            &self.window,
            paths().home(),
            &comment,
            own_program(),
            move |result| {
                if let Some(this) = weak.upgrade() {
                    let shown = show_public_key(&this.window, result);
                    this.key_result.set(Some(&shown));
                }
            },
        );
        *self.key_dialog.borrow_mut() = Rc::downgrade(&dialog);
    }

    /// Asks for the file to import.
    fn choose_import(self: &Rc<Self>, source: ImportSource) {
        let filter = gtk::FileFilter::new();
        match source {
            ImportSource::MobaXterm => {
                filter.set_name(Some(&gettext("MobaXterm sessions")));
                filter.add_suffix("mxtsessions");
                filter.add_suffix("ini");
                filter.add_suffix("html");
                filter.add_suffix("htm");
            }
            ImportSource::Lotse => {
                filter.set_name(Some(&gettext("Sessions exported by Lotse")));
                filter.add_suffix("toml");
                filter.add_suffix("html");
                filter.add_suffix("htm");
            }
        }
        let filters = gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        let dialog = gtk::FileDialog::builder()
            .title(source.title())
            .initial_folder(&gio::File::for_path(paths().home()))
            .filters(&filters)
            .modal(true)
            .build();
        let weak = Rc::downgrade(self);
        dialog.open(Some(&self.window), gio::Cancellable::NONE, move |chosen| {
            let path = chosen.ok().and_then(|file| file.path());
            if let (Some(this), Some(path)) = (weak.upgrade(), path) {
                this.import_file(path, source);
            }
        });
    }

    /// Reads the file in the background and shows what it holds.
    fn import_file(self: &Rc<Self>, path: std::path::PathBuf, source: ImportSource) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let (home, config_dir) = (paths().home(), paths().config());
            let read = gio::spawn_blocking(move || {
                let parsed = import_dialog::read(&path, source)?;
                let sessions: Vec<_> = parsed.sessions.iter().map(|c| c.session.clone()).collect();
                let conflicts = lotse_core::import::conflicts(&home, &config_dir, &sessions);
                Ok::<_, String>((parsed, conflicts))
            })
            .await
            .unwrap_or_else(|_| Err(gettext("internal error")));
            let Some(this) = weak.upgrade() else { return };
            let (parsed, conflicts) = match read {
                Ok(read) => read,
                Err(reason) => {
                    let text = gettext("The file cannot be imported: {reason}");
                    return this.show_message(&text.replace("{reason}", &reason));
                }
            };
            let done = Rc::downgrade(&this);
            let dialog = ImportDialog::new(&source.title(), parsed, &conflicts, move |report| {
                if let Some(this) = done.upgrade() {
                    this.sessions.reload();
                    if !report.written.is_empty() {
                        this.update_status();
                    }
                }
            });
            dialog.present(&this.window);
            *this.import_dialog.borrow_mut() = Rc::downgrade(&dialog);
        });
    }

    /// Shows the folders and sessions to export.
    fn export_sessions(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let (home, config_dir) = (paths().home(), paths().config());
            let found =
                gio::spawn_blocking(move || lotse_core::exchange::entries(&home, &config_dir))
                    .await
                    .unwrap_or_default();
            let Some(this) = weak.upgrade() else { return };
            let (entries, folders) = found;
            let done = Rc::downgrade(&this);
            let dialog = ExportDialog::new(entries, folders, move |written, left_out, changed| {
                let Some(this) = done.upgrade() else { return };
                let text = match written {
                    Ok(count) if left_out.is_empty() => {
                        gettext("Sessions exported: {count}").replace("{count}", &count.to_string())
                    }
                    Ok(count) => gettext("Sessions exported: {count}; left out: {names}")
                        .replace("{count}", &count.to_string())
                        .replace(
                            "{names}",
                            &left_out
                                .iter()
                                .map(|(n, _)| n.as_str())
                                .collect::<Vec<_>>()
                                .join(", "),
                        ),
                    Err(reason) => gettext("The sessions were not exported: {reason}")
                        .replace("{reason}", &reason),
                };
                this.show_message(&text);
                if !changed.is_empty() {
                    let names: Vec<String> = changed
                        .iter()
                        .map(|(name, what)| format!("{name} ({what})"))
                        .collect();
                    let text = gettext("Exported without what belongs to this computer: {names}");
                    this.show_message(&text.replace("{names}", &names.join(", ")));
                }
            });
            dialog.present(&this.window);
            *this.export_dialog.borrow_mut() = Rc::downgrade(&dialog);
        });
    }

    /// Opens a session of the tree.
    fn open_host(self: &Rc<Self>, host: &Host) {
        self.note_recent(host.key());
        match host {
            Host::Ssh(host) => self.open_ssh(&Target::alias(&host.alias)),
            Host::Rdp(profile) => self.open_stored_rdp(&profile.id),
            Host::Plain(session) => self.open_plain(session),
        }
    }

    /// The start page was chosen, or gave way to the tabs.
    fn home_changed(self: &Rc<Self>, shown: bool) {
        self.views
            .set_visible_child_name(if shown { "home" } else { "tabs" });
        if shown {
            self.home.focus();
        } else {
            // The field of the start page had the keyboard; now the tab has it.
            let content = self
                .active_page()
                .and_then(|page| self.split.content(&page));
            if let Some(content) = content {
                self.focus_content(&content);
            }
        }
        self.follow_tab();
        self.update_status();
    }

    /// Once a run, in its first window: what is new since the version that
    /// ran last, after an update (decision 389).
    #[cfg_attr(test, allow(dead_code))]
    fn check_news(self: &Rc<Self>) {
        if !NEWS_CHECKED.replace(true) {
            self.show_news(env!("CARGO_PKG_VERSION"));
        }
    }

    /// Notes `current` as the version that ran last and shows the news since
    /// the one before, if there are any.
    fn show_news(self: &Rc<Self>, current: &'static str) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let (state, config) = (Self::state_dir(), paths().config());
            let due = gio::spawn_blocking(move || {
                let last = lotse_core::news::read(&state);
                let used = lotse_core::news::used_before(&config, &state);
                // Switched off in the settings: noted, but not shown.
                let wanted = settings::load(&config).map_or(true, |s| s.whats_new);
                let due =
                    lotse_core::news::due(crate::news::VERSIONS, last.as_deref(), used, current);
                let due = if wanted { due } else { Vec::new() };
                if last.as_deref() != Some(current) {
                    // Not written: the note comes again at the next start.
                    let _ = lotse_core::news::write(&state, current);
                }
                due
            });
            let due = due.await.unwrap_or_default();
            let Some(this) = weak.upgrade() else { return };
            if due.is_empty() {
                return;
            }
            let dialog = crate::news::dialog(&due);
            if this.window.is_mapped() {
                dialog.present(Some(&this.window));
                return;
            }
            let pending = RefCell::new(Some(dialog));
            this.window.connect_map(move |window| {
                if let Some(dialog) = pending.take() {
                    dialog.present(Some(window));
                }
            });
        });
    }

    /// Where the sessions opened last are kept.
    fn state_dir() -> PathBuf {
        paths().state().join("lotse")
    }

    /// Reads the sessions opened last, for the start page.
    fn load_recent(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let keys = gio::spawn_blocking(|| crate::recent::read(&Self::state_dir()))
                .await
                .unwrap_or_default();
            if let Some(this) = weak.upgrade() {
                this.recent.replace(keys);
                this.show_recent();
            }
        });
    }

    /// A session was opened: it comes first on the start page.
    fn note_recent(self: &Rc<Self>, key: String) {
        let keys = crate::recent::with(&self.recent.borrow(), &key);
        self.recent.replace(keys);
        self.show_recent();
        glib::spawn_future_local(async move {
            let added =
                gio::spawn_blocking(move || crate::recent::add(&Self::state_dir(), &key)).await;
            if let Ok(Err(err)) = added {
                glib::g_message!(
                    "lotse",
                    "The list of recent sessions was not saved: {}",
                    err
                );
            }
        });
    }

    fn show_recent(&self) {
        self.home
            .show_recent(&self.recent.borrow(), &self.sessions.tree());
    }

    /// Opens all sessions of a folder; asks first if there are many.
    fn open_folder(self: &Rc<Self>, path: &[String]) -> Option<adw::AlertDialog> {
        let hosts = self.sessions.hosts_in(path);
        if hosts.is_empty() {
            self.show_message(&gettext("The folder has no sessions."));
            return None;
        }
        let folder = printable(&path.join("/"));
        let body =
            gettext("The folder {folder} holds {count} sessions. Each opens in a tab of its own.")
                .replace("{folder}", &folder)
                .replace("{count}", &hosts.len().to_string());
        self.open_many(hosts, &body)
    }

    /// Opens the sessions, each in a tab; more than a few only after a
    /// question that says `body`.
    fn open_many(self: &Rc<Self>, hosts: Vec<Host>, body: &str) -> Option<adw::AlertDialog> {
        if hosts.len() <= MANY_SESSIONS {
            for host in &hosts {
                self.open_host(host);
            }
            return None;
        }
        let dialog = adw::AlertDialog::builder()
            .heading(gettext("Open All Sessions?"))
            .body(body)
            .build();
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.add_response("open", &gettext("_Open All"));
        dialog.set_response_appearance("open", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        let weak = Rc::downgrade(self);
        dialog.connect_response(None, move |_, response| {
            if let (Some(this), "open") = (weak.upgrade(), response) {
                for host in &hosts {
                    this.open_host(host);
                }
            }
        });
        dialog.present(Some(&self.window));
        Some(dialog)
    }

    /// "Check Ports…": for a session, whose port is checked at once, or with
    /// empty fields.
    fn show_ports(&self, name: Option<&str>, place: Option<helpers::Place>) {
        let dialog = PortsDialog::new(name, place);
        dialog.present(&self.window);
        self.ports_dialog.replace(Rc::downgrade(&dialog));
    }

    /// Does what was picked in the menu of the session tree or the tools.
    fn tree_request(self: &Rc<Self>, request: Request) {
        let request = match request {
            Request::OpenAll(path) => {
                let question = self.open_folder(&path);
                self.tree_question.set(question.as_ref());
                return;
            }
            // Ctrl+A or a range with Shift can choose very many: the same
            // question as for a folder.
            Request::OpenHosts(hosts) => {
                let body =
                    gettext("{count} sessions are selected. Each opens in a tab of its own.")
                        .replace("{count}", &hosts.len().to_string());
                let question = self.open_many(hosts, &body);
                self.tree_question.set(question.as_ref());
                return;
            }
            Request::Ping(ref host) | Request::CheckPort(ref host) => {
                let Some(place) = helpers::place_of(host) else {
                    self.show_message(&gettext("A serial line has no host to check."));
                    return;
                };
                if matches!(request, Request::Ping(_)) {
                    let question = ping_dialog(&self.window, host.name(), place);
                    self.tree_question.set(Some(&question));
                } else {
                    self.show_ports(Some(host.name()), Some(place));
                }
                return;
            }
            Request::LogInAs(alias) => {
                let configured = self.sessions.user_of(&alias);
                let weak = Rc::downgrade(self);
                let host = alias.clone();
                let open = move |user: String| {
                    let Some(this) = weak.upgrade() else { return };
                    // As a typed user@alias: the row and its tunnels are the
                    // session's, the connection is one of its own (%C).
                    let target = Target {
                        user: Some(user),
                        host: host.clone(),
                        ..Target::default()
                    };
                    // The key of an SSH session is its alias.
                    this.note_recent(host.clone());
                    this.open_ssh(&target);
                };
                let question =
                    tree_actions::ask_user(&self.window, &alias, configured.as_deref(), open);
                self.tree_question.set(Some(&question));
                return;
            }
            other => other,
        };
        let weak = Rc::downgrade(self);
        let edit = move |target, session: NewSession, on_name: bool| {
            let Some(this) = weak.upgrade() else { return };
            let weak = Rc::downgrade(&this);
            let dialog = NewSessionDialog::edit(target, &session, move |saved| {
                let Some(this) = weak.upgrade() else { return };
                this.tree_changed();
                // An RDP session that became the first SSH session of Lotse.
                if let Some(backup) = saved.backup {
                    let text = gettext("~/.ssh/config was extended. Backup: {file}");
                    this.show_message(&text.replace("{file}", &backup.display().to_string()));
                }
                if let Some(warning) = saved.warning {
                    this.show_message(&printable(&warning));
                }
            });
            if on_name {
                dialog.start_on_name();
            }
            // Not itself: a way through itself goes nowhere.
            let mut aliases = this.session_aliases();
            aliases.retain(|alias| *alias != session.name);
            dialog.set_sessions(aliases);
            dialog.set_folders(this.sessions.folder_names());
            dialog.present(&this.window);
            *this.session_dialog.borrow_mut() = Rc::downgrade(&dialog);
        };
        let weak = Rc::downgrade(self);
        let new_session = move |folder: String| {
            let Some(this) = weak.upgrade() else { return };
            let dialog = this.new_session();
            dialog.set_folder(&folder);
            *this.session_dialog.borrow_mut() = Rc::downgrade(&dialog);
        };
        let weak = Rc::downgrade(self);
        let done = move |result: Result<Option<String>, String>| {
            let Some(this) = weak.upgrade() else { return };
            match result {
                Ok(text) => {
                    if let Some(text) = text {
                        this.show_message(&text);
                    }
                }
                Err(text) => this.show_message(&printable(&text)),
            }
            // Also after a failure: a part of it may have been done.
            this.tree_changed();
        };
        let weak = Rc::downgrade(self);
        let edit_config = move |found: ssh_config_edit::Found| {
            let Some(this) = weak.upgrade() else { return };
            let alias = found.alias.clone();
            let weak = Rc::downgrade(&this);
            let dialog = NewSessionDialog::edit_config_host(found, move |saved| {
                let Some(this) = weak.upgrade() else { return };
                if let Some(backup) = saved.backup {
                    let text = gettext("A copy of the file was made first: {file}")
                        .replace("{file}", &crate::new_session::shown_path(&backup));
                    this.show_path_message(&text);
                }
                this.tree_changed();
            });
            let mut aliases = this.session_aliases();
            aliases.retain(|other| *other != alias);
            dialog.set_sessions(aliases);
            dialog.set_folders(this.sessions.folder_names());
            dialog.present(&this.window);
            *this.session_dialog.borrow_mut() = Rc::downgrade(&dialog);
        };
        let weak = Rc::downgrade(self);
        let asked = move |dialog: &adw::AlertDialog| {
            if let Some(this) = weak.upgrade() {
                this.tree_question.set(Some(dialog));
            }
        };
        let hooks = Rc::new(tree_actions::Hooks {
            edit: Box::new(edit),
            edit_config: Box::new(edit_config),
            editing: self.settings.borrow().edit_ssh_config,
            asked: Box::new(asked),
            new_session: Box::new(new_session),
            done: Box::new(done),
            folders: self.sessions.folder_names(),
        });
        let question = tree_actions::run(&self.window, request, &hooks);
        self.tree_question.set(question.as_ref());
    }

    fn show_message(&self, text: &str) {
        #[cfg(test)]
        self.messages.borrow_mut().push(text.to_owned());
        self.toasts.add_toast(
            adw::Toast::builder()
                .title(text)
                .use_markup(false)
                .timeout(4)
                .build(),
        );
    }

    /// A message with a path in it, which is one long word: it is wrapped
    /// anywhere rather than made wider than the window.
    fn show_path_message(&self, text: &str) {
        #[cfg(test)]
        self.messages.borrow_mut().push(text.to_owned());
        let label = gtk::Label::builder()
            .label(text)
            .wrap(true)
            .wrap_mode(gtk::pango::WrapMode::WordChar)
            .use_markup(false)
            .build();
        let toast = adw::Toast::builder().timeout(6).build();
        toast.set_custom_title(Some(&label));
        self.toasts.add_toast(toast);
    }

    /// Opens a tab with ssh. The control socket directory is created on a
    /// worker thread first; without it the connection is simply not shared.
    fn open_ssh(self: &Rc<Self>, target: &Target) {
        self.open_shared(target, Kind::Ssh, None, None);
    }

    /// Opens a telnet, serial or SFTP session. A stored one marks its row in
    /// the tree while it runs.
    fn open_plain(self: &Rc<Self>, session: &Plain) {
        let title = if session.id.is_empty() {
            session.label()
        } else {
            session.name.clone()
        };
        let key = (!session.id.is_empty()).then(|| session.key());
        if let Link::Sftp(target) = &session.link {
            self.open_shared(target, Kind::Sftp, Some(title), key);
            return;
        }
        if let Link::Ftp(ftp) = &session.link {
            self.open_ftp(ftp, &title, key);
            return;
        }
        if let Link::Vnc {
            host,
            port,
            gateway,
        } = &session.link
        {
            self.open_vnc(host, *port, gateway.as_ref(), &title, key);
            return;
        }
        let Some(arguments) = session.helper_arguments() else {
            return;
        };
        let mut argv = vec![platform::line_program(own_program())];
        argv.extend(arguments);
        let command = Command {
            env: Vec::new(),
            argv,
            title,
        };
        let (opened, start) = self.open_tab_later(&command, key, None, sidebar::tab_kind(session));
        opened
            .bookmark
            .replace(Some(crate::manage::of_link(session.link.clone())));
        // A serial line has one user at a time.
        if matches!(session.link, Link::Telnet { .. }) {
            opened.again.replace(Some(Again::Plain(session.clone())));
        }
        start();
    }

    /// A tab with the files of an FTP or FTPS server. It asks what it needs
    /// once it is shown.
    fn open_ftp(self: &Rc<Self>, ftp: &Ftp, title: &str, key: Option<String>) -> Rc<FtpTab> {
        let tab = FtpTab::new(ftp);
        self.place_divider(tab.files());
        let page = self.tabs.append(&split::wrap(tab.widget()));
        let taken: Vec<String> = self
            .open
            .borrow()
            .iter()
            .map(|s| s.page.title().to_string())
            .collect();
        page.set_title(&unique_title(title, &taken));
        let kind = if ftp.secure { Kind::Ftps } else { Kind::Ftp };
        self.strip.add(&page, kind);
        let bookmark = crate::manage::of_link(Link::Ftp(ftp.clone()));
        let session = Rc::new(Session {
            page: page.clone(),
            alias: key,
            label: format!("{}://{}", kind_scheme(ftp.secure), ftp_label(ftp)),
            running: Cell::new(true),
            connected: Cell::new(Some(false)),
            rdp: None,
            terminal: None,
            view: None,
            command: RefCell::default(),
            master: None,
            browser: RefCell::default(),
            kind,
            files: None,
            files_view: None,
            ftp: Some(tab.clone()),
            sessions_chosen: Cell::new(false),
            files_offered: Cell::new(false),
            extras: Extras::default(),
            endpoint: RefCell::default(),
            jumps: RefCell::default(),
            log_level: RefCell::default(),
            since: Cell::default(),
            was_up: Cell::default(),
            notice: RefCell::default(),
            load: RefCell::default(),
            gateway: None,
            again: RefCell::default(),
            bookmark: RefCell::new(Some(bookmark)),
            files_target: RefCell::default(),
            files_login: RefCell::default(),
            files_offer: RefCell::default(),
        });
        self.open.borrow_mut().push(session.clone());
        let (weak, window) = (Rc::downgrade(&session), self.window.downgrade());
        tab.connect_changed(move || {
            if let Some(session) = weak.upgrade() {
                let connected =
                    session.ftp.as_ref().map(|t| t.state()) == Some(FtpState::Connected);
                session.connected.set(Some(connected));
            }
            if let Some(window) = window.upgrade() {
                let _ = WidgetExt::activate_action(&window, "win.refresh-status", None);
            }
        });
        self.tabs.set_selected_page(&page);
        self.update_status();
        // The questions need the tab in the window.
        let starting = Rc::downgrade(&tab);
        glib::idle_add_local_once(move || {
            if let Some(tab) = starting.upgrade() {
                tab.start();
            }
        });
        tab
    }

    /// An SSH tab, or an SFTP tab: that logs in with a terminal of its own,
    /// which gives way to the files once the shared connection answers.
    fn open_shared(
        self: &Rc<Self>,
        target: &Target,
        kind: Kind,
        title: Option<String>,
        key: Option<String>,
    ) {
        let target = target.clone();
        let this = Rc::downgrade(self);
        // From here on no master is ended that this tab might use.
        let id = ssh_masters::add();
        glib::spawn_future_local(async move {
            // A master that is about to end would take the new tab with it.
            ssh_masters::wait_until_idle().await;
            let prepared = gio::spawn_blocking(|| ssh::prepare(platform::ssh()))
                .await
                .unwrap_or_else(|_| Err(gettext("internal error")));
            let Some(this) = this.upgrade() else {
                ssh_masters::resolved(id, Found::NotShared);
                return;
            };
            let shared = match prepared {
                Ok(dir) => dir,
                Err(err) => {
                    this.show_message(
                        &gettext("The connection will not be shared: {reason}")
                            .replace("{reason}", &err),
                    );
                    None
                }
            };
            let weak = Rc::downgrade(&this);
            // A typed SFTP address marks no row and starts no tunnels of
            // an SSH session that has the same name.
            // A further name of a Host line stands for its session.
            let alias = match kind {
                Kind::Sftp => key,
                _ => Some(key.unwrap_or_else(|| this.sessions.ssh_key(&target.host))),
            };
            let mut command = platform::ssh().command(&target, shared.as_deref());
            if kind == Kind::Sftp {
                // The connection only: no shell, which would wait for commands.
                command.argv.insert(1, "-N".to_owned());
            }
            // The name of a session that is not one word, unless another
            // user was typed.
            let named = alias
                .as_deref()
                .filter(|alias| kind == Kind::Ssh && command.title == **alias)
                .and_then(|alias| this.sessions.title_of(alias));
            if let Some(title) = title.or(named) {
                command.title = title;
            }
            // The tab is there at once; ssh starts once its configuration
            // was read, after the notice of where it goes.
            // What was typed, with the user of the session where none was
            // typed: until ssh says more, and where it cannot be asked.
            let mut typed = Endpoint::of_target(&target);
            if typed.user.is_empty() {
                if let Some(user) = alias.as_deref().and_then(|a| this.sessions.user_of(a)) {
                    typed.user = user;
                }
            }
            let (session, start) = this.open_tab_later(&command, alias, Some(id), kind);
            if kind == Kind::Ssh {
                session.again.replace(Some(Again::Ssh(target.clone())));
            }
            session.bookmark.replace(Some(if kind == Kind::Sftp {
                crate::manage::of_link(Link::Sftp(target.clone()))
            } else {
                crate::manage::of_ssh(&target)
            }));
            // No dot before the connection has answered.
            this.set_connected(id, shared.as_ref().map(|_| false));
            drop(this);
            if let Some(this) = weak.upgrade() {
                this.set_endpoint(id, typed.clone());
            }
            let (asked, dir) = (target.clone(), shared.clone());
            let mut resolved =
                gio::spawn_blocking(move || platform::ssh().resolve(&asked, dir.as_deref()))
                    .await
                    .unwrap_or_default();
            // Jump hosts of the configuration go through the same proxy as
            // those of a gateway, which outlives the first tab
            // (ssh::proxy_command); the socket is then the one of that way.
            let jumps = resolved.jumps.clone();
            let way_ok = lotse_core::chain::first_wrong(&jumps).is_none();
            if target.jump.is_none() && !jumps.is_empty() && way_ok {
                let mut through = target.clone();
                through.jump = Some(lotse_core::chain::join(&jumps));
                let mut again = platform::ssh().command(&through, shared.as_deref());
                if kind == Kind::Sftp {
                    again.argv.insert(1, "-N".to_owned());
                }
                again.title = command.title.clone();
                let dir = shared.clone();
                let answer =
                    gio::spawn_blocking(move || platform::ssh().resolve(&through, dir.as_deref()))
                        .await
                        .unwrap_or_default();
                if answer.endpoint.is_some() {
                    session.command.replace(Some(again));
                    resolved.control_path = answer.control_path;
                }
            }
            // Without an answer the jump hosts are not known.
            let answered = resolved.endpoint.is_some();
            let endpoint = resolved.endpoint.clone().unwrap_or(typed);
            if let Some(this) = weak.upgrade() {
                session.jumps.replace(resolved.jumps.clone());
                session.log_level.replace(resolved.log_level.clone());
                this.set_endpoint(id, endpoint.clone());
                if kind == Kind::Ssh && this.settings.borrow().connection_notice {
                    let jumps = answered.then_some(resolved.jumps.as_slice());
                    let notice = ssh::connection_notice(&endpoint, shared.is_some(), jumps);
                    if let Some(term) = &session.terminal {
                        term.feed(notice.as_bytes());
                    }
                    session.notice.replace(Some(notice));
                }
            }
            if session.files_log_in() {
                // No terminal: the files log in by themselves.
                drop(start);
                if let Some(this) = weak.upgrade() {
                    this.update_status();
                }
            } else {
                start();
            }
            drop(session);
            let found = match shared {
                Some(_) => resolved.control_path.map_or(Found::Unclear, Found::Path),
                None => Found::NotShared,
            };
            let known = matches!(found, Found::Path(_));
            ssh_masters::resolved(id, found);
            if let Some(this) = weak.upgrade() {
                if known {
                    this.check_connections();
                    // ssh has only just started: asked again soon, so that
                    // the files are offered once it stands.
                    this.check_until_up(id);
                } else {
                    this.set_connected(id, None);
                }
            }
        });
    }

    fn set_endpoint(&self, master: u64, endpoint: Endpoint) {
        let open = self.open.borrow();
        if let Some(session) = open.iter().find(|s| s.master == Some(master)) {
            session.endpoint.replace(Some(endpoint));
        }
        drop(open);
        self.update_status();
    }

    fn set_connected(&self, master: u64, connected: Option<bool>) {
        let open = self.open.borrow();
        if let Some(session) = open.iter().find(|s| s.master == Some(master)) {
            session.connected.set(connected);
        }
        drop(open);
        self.update_status();
    }

    /// A connection stands: starts the tunnels that the user set to start with
    /// every connection of this session.
    fn start_tunnels(self: &Rc<Self>, path: PathBuf, alias: String) {
        // Also those saved under a further name of its Host line, as an
        // older version kept them (GitHub issue 4).
        let names = self.sessions.ssh_names(&alias);
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let mut failed = Vec::new();
            for name in &names {
                failed.extend(forwards::start_automatic(&path, name).await);
            }
            let Some(this) = weak.upgrade() else { return };
            this.update_status();
            for (tunnel, reason) in failed {
                let text = gettext("Tunnel not started: {tunnel}: {reason}");
                let text = text.replace("{tunnel}", &forwards::describe(&tunnel));
                this.show_message(&text.replace("{reason}", &reason));
            }
        });
    }

    /// Opens the overview of all tunnels.
    fn show_tunnels(&self) -> Option<Rc<TunnelDialog>> {
        let dialog = TunnelDialog::new(self.ssh_sessions());
        dialog.present(&self.window);
        Some(dialog)
    }

    /// The SSH sessions by their aliases, as the tree was read last.
    fn ssh_sessions(&self) -> Vec<String> {
        let tree = self.sessions.tree();
        let mut aliases: Vec<String> = tree.ssh_hosts.iter().map(|h| h.alias.clone()).collect();
        aliases.sort_by_key(|alias| alias.to_lowercase());
        aliases.dedup();
        aliases
    }

    /// Starts the tunnels that the user set to start with Lotse, once.
    fn start_tunnels_on_launch(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let failed = forwards::start_on_launch().await;
            let Some(this) = weak.upgrade() else { return };
            this.update_status();
            for (saved, reason) in failed {
                let text = gettext("Tunnel not started: {tunnel}: {reason}");
                let text = text.replace("{tunnel}", &forwards::title(&saved));
                this.show_message(&text.replace("{reason}", &reason));
            }
        });
    }

    /// Asks every shared connection whether it is alive, for the dots in the
    /// tree and in the status bar.
    /// Asks every quarter second whether the connection of this master
    /// stands, until it does, its tab is gone, or ten seconds have passed;
    /// then the usual interval goes on.
    fn check_until_up(self: &Rc<Self>, master: u64) {
        let weak = Rc::downgrade(self);
        let mut left = 40;
        glib::timeout_add_local(Duration::from_millis(250), move || {
            let Some(this) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let up = this
                .open
                .borrow()
                .iter()
                .find(|s| s.master == Some(master))
                .map(|s| s.connected.get() == Some(true));
            left -= 1;
            if up != Some(false) || left == 0 {
                return glib::ControlFlow::Break;
            }
            this.check_connections();
            glib::ControlFlow::Continue
        });
    }

    fn check_connections(self: &Rc<Self>) {
        if self.checking.get() {
            return;
        }
        let paths = |this: &Self| -> Vec<(u64, PathBuf)> {
            let open = this.open.borrow();
            let masters = open.iter().filter_map(|s| s.master);
            masters
                .filter_map(|id| Some((id, ssh_masters::path(id)?)))
                .collect()
        };
        let asked = paths(self);
        if asked.is_empty() {
            return;
        }
        self.checking.set(true);
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let unique: BTreeSet<PathBuf> = asked.iter().map(|(_, path)| path.clone()).collect();
            let answers = io::run(async move {
                let checks: Vec<_> = unique
                    .into_iter()
                    .filter_map(|path| {
                        let argv = platform::ssh().check_command(&path)?;
                        Some((path, tokio::spawn(io::succeeds(argv, CHECK_TIME))))
                    })
                    .collect();
                let mut answers = BTreeMap::new();
                for (path, check) in checks {
                    answers.insert(path, check.await.unwrap_or(false));
                }
                answers
            })
            .await
            .unwrap_or_default();
            let Some(this) = weak.upgrade() else { return };
            this.checking.set(false);
            for (path, alive) in &answers {
                forwards::answered(path, *alive);
            }
            let mut changed = false;
            let mut stand = BTreeSet::new();
            for session in this.open.borrow().iter() {
                let path = asked.iter().find(|(id, _)| session.master == Some(*id));
                if let Some((_, path)) = path {
                    // Where nothing could be asked, the process stands for it.
                    let connected = answers.get(path).copied();
                    changed |= session.connected.replace(connected) != connected;
                    // Once per connection, however many tabs it has.
                    let alias = session.alias.clone().filter(|alias| {
                        connected == Some(true) && forwards::wants_automatic(path, alias)
                    });
                    stand.extend(alias.map(|alias| (path.clone(), alias)));
                }
            }
            if changed {
                this.update_status();
            }
            for (path, alias) in stand {
                this.start_tunnels(path, alias);
            }
        });
    }

    fn open_local_terminal(self: &Rc<Self>) {
        self.open_terminal(&platform::local_shell(gettext("Local")), None);
    }

    /// Opens a tab running `command`. With an `alias` it is an SSH tab, which
    /// stays after the process has ended, so that the last output remains
    /// readable. Tab titles never come from the shell, only tooltips do.
    fn open_terminal(self: &Rc<Self>, command: &Command, alias: Option<String>) {
        let kind = if alias.is_some() {
            Kind::Ssh
        } else {
            Kind::Local
        };
        self.open_tab(command, alias, None, kind);
    }

    /// A terminal tab. All but a local one stay after the process ended.
    fn open_tab(
        self: &Rc<Self>,
        command: &Command,
        alias: Option<String>,
        master: Option<u64>,
        kind: Kind,
    ) {
        let (_, start) = self.open_tab_later(command, alias, master, kind);
        start();
    }

    /// A terminal tab whose process starts when the returned function is
    /// called, so that something can be shown before it. Called after the tab
    /// was closed, it starts nothing.
    fn open_tab_later(
        self: &Rc<Self>,
        command: &Command,
        alias: Option<String>,
        master: Option<u64>,
        kind: Kind,
    ) -> (Rc<Session>, Box<dyn FnOnce()>) {
        // A session of the tree brings its own look and recording.
        let extras = alias
            .as_deref()
            .and_then(|key| self.sessions.extras_of(key))
            .unwrap_or_default();
        let look = Self::look_of(&self.settings.borrow(), &extras);
        let (widget, term) = platform::create_terminal(&look);
        let view = TerminalView::new(&widget, term.clone());
        // The session, once it is made, for the files of an SFTP tab.
        let own: Rc<RefCell<std::rc::Weak<Session>>> = Rc::default();
        let (files, browser) = if kind == Kind::Sftp {
            let stack = gtk::Stack::new();
            stack.add_named(view.widget(), Some("login"));
            let of = own.clone();
            let browser = SftpBrowser::new(Box::new(move || files_start(master, &of.borrow())));
            browser.without_terminal();
            let view = FilesView::new(&browser);
            self.place_divider(&view);
            self.offer_servers(&view);
            stack.add_named(view.widget(), Some("files"));
            stack.set_visible_child_name("login");
            (Some((stack, view)), Some(browser))
        } else {
            (None, None)
        };
        let (files, files_view) = match files {
            Some((stack, view)) => (Some(stack), Some(view)),
            None => (None, None),
        };
        let content: gtk::Widget = match &files {
            Some(stack) => stack.clone().upcast(),
            None => view.widget().clone().upcast(),
        };
        let page = self.tabs.append(&split::wrap(&content));
        let taken: Vec<String> = self
            .open
            .borrow()
            .iter()
            .map(|s| s.page.title().to_string())
            .collect();
        page.set_title(&unique_title(&command.title, &taken));
        self.strip.add(&page, kind);
        let stays = kind != Kind::Local;
        let label = alias
            .as_deref()
            .and_then(|alias| self.configured_user(alias, &command.title))
            .unwrap_or_else(|| command.title.clone());
        let session = Rc::new(Session {
            page: page.clone(),
            alias,
            label,
            running: Cell::new(true),
            connected: Cell::new(None),
            rdp: None,
            terminal: Some(term.clone()),
            view: Some(view.clone()),
            command: RefCell::new(Some(command.clone())),
            master,
            browser: RefCell::new(browser.clone()),
            kind,
            files,
            files_view,
            ftp: None,
            sessions_chosen: Cell::new(false),
            files_offered: Cell::new(false),
            extras: extras.clone(),
            endpoint: RefCell::default(),
            jumps: RefCell::default(),
            log_level: RefCell::default(),
            since: Cell::default(),
            was_up: Cell::default(),
            notice: RefCell::default(),
            load: RefCell::default(),
            gateway: None,
            again: RefCell::new((kind == Kind::Local).then(|| Again::Local(command.clone()))),
            bookmark: RefCell::default(),
            files_target: RefCell::default(),
            files_login: RefCell::default(),
            files_offer: RefCell::default(),
        });
        *own.borrow_mut() = Rc::downgrade(&session);
        if let Some(browser) = browser {
            let window = self.window.downgrade();
            browser.connect_changed(move || {
                if let Some(window) = window.upgrade() {
                    let _ = WidgetExt::activate_action(&window, "win.refresh-status", None);
                }
            });
        }
        self.open.borrow_mut().push(session.clone());
        // The login terminal of an SFTP tab is not what the user works in.
        if !extras.record_to.is_empty() && kind != Kind::Sftp {
            self.record_into(&view, &extras.record_to, &command.title);
        }
        // The mouse and the keys of the terminal paste through the window, which
        // asks before it pastes several lines.
        let (weak, pasting) = (Rc::downgrade(self), Rc::downgrade(&term));
        term.connect_paste_wanted(Box::new(move |source| {
            if let (Some(this), Some(term)) = (weak.upgrade(), pasting.upgrade()) {
                this.paste(&term, source);
            }
        }));
        let weak = Rc::downgrade(self);
        term.connect_typed(Box::new(glib::clone!(
            #[weak]
            page,
            move |bytes| {
                if let Some(this) = weak.upgrade() {
                    this.relay(&page, bytes);
                }
            }
        )));
        // Output in a tab that is not looked at marks the tab.
        let weak = Rc::downgrade(self);
        term.connect_activity(Box::new(glib::clone!(
            #[weak]
            page,
            move || {
                if let Some(this) = weak.upgrade() {
                    let shown = this.tabs.selected_page().as_ref() == Some(&page)
                        || this.split.members().contains(&page);
                    if !shown {
                        this.strip.set_activity(&page, true);
                    }
                }
            }
        )));
        let (weak, again) = (Rc::downgrade(self), Rc::downgrade(&session));
        view.connect_reconnect(move || {
            if let (Some(this), Some(session)) = (weak.upgrade(), again.upgrade()) {
                this.reconnect(&session);
            }
        });

        let show_tooltip = self.strip.tooltip_setter(&page);
        term.connect_title_changed(Box::new(show_tooltip));
        let end = {
            let session = Rc::downgrade(&session);
            let window = self.window.downgrade();
            let this = Rc::downgrade(self);
            move || {
                if let (Some(this), Some(session)) = (this.upgrade(), session.upgrade()) {
                    // Nobody types into a terminal without a process, and what
                    // is typed into a new session there (a password) is not
                    // for the others.
                    this.multi_lost(&session.page);
                }
                if let Some(session) = session.upgrade() {
                    session.running.set(false);
                    explain_way(&session);
                    // The shared connection ends unless a tab still runs on
                    // it: the next login is a whole one, with what the
                    // server says before it (GitHub issue 5). Not for an
                    // SFTP tab, whose ssh leaves once the connection
                    // stands: the connection is all it has.
                    if let Some(id) = session.master.filter(|_| session.kind == Kind::Ssh) {
                        ssh_masters::idle(id);
                    }
                }
                if let Some(window) = window.upgrade() {
                    // Goes through an action to avoid a strong reference here.
                    let _ = WidgetExt::activate_action(&window, "win.refresh-status", None);
                }
            }
        };
        let offer = Rc::downgrade(&view);
        let closing = Rc::downgrade(self);
        term.connect_ended(Box::new(glib::clone!(
            #[weak(rename_to = tabs)]
            self.tabs,
            #[weak]
            page,
            #[strong]
            end,
            #[strong]
            term,
            move |code| {
                end();
                // Closed after a good end, if the user wants that (GitHub
                // issue 29); after an error the tab stays with what it says.
                let close = closing
                    .upgrade()
                    .is_some_and(|this| this.settings.borrow().close_ended_tabs);
                if stays && !(close && ended_well(kind, code)) {
                    let text = gettext("Process ended. Close the tab to dismiss it.");
                    term.feed(format!("\r\n{text}\r\n").as_bytes());
                    if let Some(view) = offer.upgrade() {
                        view.offer_reconnect(true);
                    }
                } else if (0..tabs.n_pages()).any(|i| tabs.nth_page(i) == page) {
                    // Not if the tab was closed and this is its process ending.
                    tabs.close_page(&page);
                }
            }
        )));
        if !self.place_beside(&page, kind) {
            self.tabs.set_selected_page(&page);
        }
        self.update_status();
        term.grab_focus();
        let (tabs, owner) = (self.tabs.downgrade(), Rc::downgrade(&session));
        let start = Box::new(move || {
            let open = tabs
                .upgrade()
                .is_some_and(|tabs| (0..tabs.n_pages()).any(|i| tabs.nth_page(i) == page));
            // The command as it stands now: see `Session::command`.
            let command = owner.upgrade().and_then(|s| {
                let command = s.command.borrow().clone();
                command.map(|c| s.to_start(c))
            });
            let (true, Some(command)) = (open, command) else {
                return;
            };
            term.spawn(
                &command,
                Box::new(glib::clone!(
                    #[strong]
                    term,
                    move |result| {
                        if let Err(err) = result {
                            end();
                            let text = gettext("Could not start the process:");
                            term.feed(format!("{text} {err}\r\n").as_bytes());
                        }
                    }
                )),
            );
        });
        (session, start)
    }

    /// Adds a tab for an RDP session. The caller starts the session.
    fn add_rdp_tab(self: &Rc<Self>, title: &str, key: Option<String>) -> Rc<RdpTab> {
        self.add_desktop_tab(title, key, Kind::Rdp)
    }

    /// A tab with a remote desktop, of RDP or VNC.
    fn add_desktop_tab(
        self: &Rc<Self>,
        title: &str,
        key: Option<String>,
        kind: Kind,
    ) -> Rc<RdpTab> {
        self.add_desktop_tab_through(title, key, kind, None)
    }

    /// The same, for a desktop behind an SSH gateway, whose shared
    /// connection the tab then uses like an SSH tab.
    fn add_desktop_tab_through(
        self: &Rc<Self>,
        title: &str,
        key: Option<String>,
        kind: Kind,
        gateway: Option<Rc<gateway_link::Link>>,
    ) -> Rc<RdpTab> {
        let tab = RdpTab::new();
        let page = self.tabs.append(&split::wrap(tab.widget()));
        let taken: Vec<String> = self
            .open
            .borrow()
            .iter()
            .map(|s| s.page.title().to_string())
            .collect();
        page.set_title(&unique_title(title, &taken));
        self.strip.add(&page, kind);
        let session = Rc::new(Session {
            page: page.clone(),
            alias: key,
            label: title.to_owned(),
            running: Cell::new(true),
            connected: Cell::new(None),
            rdp: Some(tab.clone()),
            terminal: None,
            view: None,
            command: RefCell::default(),
            master: gateway.as_ref().map(|link| link.master),
            browser: RefCell::default(),
            kind,
            files: None,
            files_view: None,
            ftp: None,
            sessions_chosen: Cell::new(false),
            files_offered: Cell::new(false),
            extras: Extras::default(),
            endpoint: RefCell::default(),
            jumps: RefCell::default(),
            log_level: RefCell::default(),
            since: Cell::default(),
            was_up: Cell::default(),
            notice: RefCell::default(),
            load: RefCell::default(),
            gateway: gateway.clone(),
            again: RefCell::default(),
            bookmark: RefCell::default(),
            files_target: RefCell::default(),
            files_login: RefCell::default(),
            files_offer: RefCell::default(),
        });
        self.open.borrow_mut().push(session.clone());
        let this = Rc::downgrade(self);
        let session_rc = session;
        let session = Rc::downgrade(&session_rc);
        let ended = Rc::downgrade(&tab);
        tab.connect_end(move || {
            if let (Some(this), Some(session)) = (this.upgrade(), session.upgrade()) {
                session.running.set(false);
                this.update_status();
                // A good end closes the tab, if the user wants that (GitHub
                // issue 29); after the handler, not inside the tab's call.
                let well = ended.upgrade().is_some_and(|tab| tab.ended_well());
                if well && this.settings.borrow().close_ended_tabs {
                    let page = session.page.clone();
                    let tabs = this.tabs.downgrade();
                    glib::idle_add_local_once(move || {
                        if let Some(tabs) = tabs.upgrade() {
                            if (0..tabs.n_pages()).any(|i| tabs.nth_page(i) == page) {
                                tabs.close_page(&page);
                            }
                        }
                    });
                    return;
                }
                // Through a gateway: whether it was the gateway that could not
                // reach the desktop.
                let link = session.gateway.clone().filter(|link| !link.is_closed());
                let tab = ended.upgrade().filter(|tab| !tab.reached());
                if let (Some(link), Some(tab)) = (link, tab) {
                    glib::spawn_future_local(async move {
                        if link.target_unreachable().await {
                            tab.explain_end(&link.gateway.target_message(&link.target()));
                        }
                    });
                }
            }
        });
        let this = Rc::downgrade(self);
        let session = Rc::downgrade(&session_rc);
        let weak = Rc::downgrade(self);
        tab.connect_status(move || {
            if let Some(this) = weak.upgrade() {
                this.update_status();
            }
        });
        let weak = Rc::downgrade(self);
        tab.set_signs_out(move || {
            weak.upgrade()
                .is_some_and(|this| this.settings.borrow().rdp_sign_out)
        });
        let weak = Rc::downgrade(self);
        let page_weak = page.downgrade();
        tab.connect_fullscreen(move |on| {
            if let (Some(this), Some(page)) = (weak.upgrade(), page_weak.upgrade()) {
                // A tab in the background has no say.
                if this.tabs.selected_page().as_ref() == Some(&page) {
                    this.set_fullscreen(on);
                }
            }
        });
        tab.connect_start(move || {
            if let (Some(this), Some(session)) = (this.upgrade(), session.upgrade()) {
                session.running.set(true);
                this.update_status();
            }
        });
        self.tabs.set_selected_page(&page);
        self.update_status();
        tab.grab_focus();
        tab
    }

    /// Shows only the selected tab, over the whole screen, or ends that.
    fn set_fullscreen(&self, on: bool) {
        if on {
            if self.split.orientation().is_some() {
                // The picture gets the whole screen.
                if let Some(main) = self.tabs.selected_page() {
                    self.split.dissolve(&main);
                }
                self.split_changed();
            }
            self.sidebar_before.set(self.sidebar.is_visible());
            self.rdp_fullscreen.set(true);
            if self.window.is_fullscreen() {
                self.on_fullscreened();
            } else {
                self.window.fullscreen();
            }
        } else if self.rdp_fullscreen.get() {
            self.window.unfullscreen();
            if !self.window.is_fullscreen() {
                // It never got there, so there will be no notification.
                self.on_fullscreened();
            }
        }
    }

    /// The window has entered or left fullscreen, by whatever means.
    fn on_fullscreened(&self) {
        let on = self.window.is_fullscreen();
        // The window manager can do this as well, without an RDP tab.
        if !self.rdp_fullscreen.replace(on && self.rdp_fullscreen.get()) {
            return;
        }
        for widget in &self.chrome {
            widget.set_visible(!on);
        }
        // The rail only if it is not hidden by the user.
        let rail = self.settings.borrow().show_rail;
        self.side.rail.root.set_visible(!on && rail);
        self.sidebar.set_visible(!on && self.sidebar_before.get());
        let selected = self.tabs.selected_page();
        let tabs: Vec<_> = self
            .open
            .borrow()
            .iter()
            .filter_map(|s| Some((Some(&s.page) == selected.as_ref(), s.rdp.clone()?)))
            .collect();
        for (selected, tab) in tabs {
            tab.set_fullscreen(on && selected);
        }
    }

    /// Development aid: a tab with the worker's test pattern.
    fn open_rdp_test(self: &Rc<Self>) -> Rc<RdpTab> {
        let tab = self.add_rdp_tab(&gettext("Test pattern"), None);
        tab.start_test();
        tab
    }

    /// `user@alias` if the title does not name a user but the configuration does.
    fn configured_user(&self, alias: &str, title: &str) -> Option<String> {
        if title != alias && self.sessions.title_of(alias).as_deref() != Some(title) {
            return None;
        }
        Some(format!("{}@{title}", self.sessions.user_of(alias)?))
    }

    fn selected_session(&self) -> Option<Rc<Session>> {
        let page = self.active_page()?;
        self.open.borrow().iter().find(|s| s.page == page).cloned()
    }

    fn shows_sftp(&self) -> bool {
        self.side.stack.visible_child_name().as_deref() == Some("sftp")
    }

    /// Whether the selected tab is an SSH session whose connection stands:
    /// only then is there a tab Sftp.
    fn files_offered(&self) -> Option<Rc<Session>> {
        self.selected_session().filter(|s| {
            (s.is_ssh() && s.running.get() && s.connected.get() == Some(true))
                || s.offers_ssh_files()
        })
    }

    /// Switches the sidebar between the files of the selected SSH tab and
    /// what it shows otherwise (the sessions or the tools). Only a connected
    /// SSH tab has files.
    fn show_sftp(&self, show: bool) {
        let session = self.files_offered();
        self.side.sftp.set_visible(session.is_some());
        let show = show && session.is_some();
        if let (true, Some(session)) = (show, session) {
            if session.offers_ssh_files() && session.files_login.borrow().is_none() {
                // An RDP tab whose files were not asked for yet.
                let offer = self.files_offer_of(&session);
                self.side.browsers.set_visible_child(&offer);
            } else {
                let browser = self.browser_of(&session);
                self.side.browsers.set_visible_child(browser.widget());
                browser.start();
            }
        }
        let other = self.side.other.get();
        self.side
            .stack
            .set_visible_child_name(if show { "sftp" } else { other });
        // The tabs show the view, whichever of them was clicked.
        self.side.sessions.set_active(!show && other == "sessions");
        self.side.tools.set_active(!show && other == "tools");
        self.side.sftp.set_active(show);
        if show {
            self.sidebar.set_visible(true);
        }
        self.update_status();
    }

    /// Puts the divider of a files tab where it was left, and stores it
    /// when the user moves it.
    fn place_divider(self: &Rc<Self>, view: &FilesView) {
        let stored = self.settings.borrow().files_divider;
        view.set_divider(stored.unwrap_or(crate::files_view::DEFAULT_DIVIDER));
        let weak = Rc::downgrade(self);
        view.connect_divider(move |position| {
            if let Some(this) = weak.upgrade() {
                if this.settings.borrow().files_divider != Some(position) {
                    this.change_settings(move |s| s.files_divider = Some(position));
                }
            }
        });
    }

    /// The user switched the sidebar. "Sessions" stays for this tab; the files
    /// let it follow again.
    fn choose_sftp(&self, show: bool) {
        // There are no files to choose: nothing changes.
        if show && self.files_offered().is_none() {
            return;
        }
        if let Some(session) = self.selected_session() {
            session.sessions_chosen.set(!show);
        }
        self.show_sftp(show);
        // A tab chosen on the rail opens a collapsed sidebar.
        self.sidebar.set_visible(true);
    }

    fn follows_tabs(&self) -> bool {
        self.settings.borrow().sftp_sidebar_auto
    }

    /// Another tab was selected: the files of a connected SSH tab, the
    /// sessions for any other. An SSH tab that is not connected yet keeps
    /// what is shown, until its connection stands.
    fn follow_tab(&self) {
        if !self.follows_tabs() {
            return;
        }
        let Some(session) = self.selected_session().filter(|s| s.is_ssh()) else {
            if self.shows_sftp() {
                self.show_sftp(false);
            }
            return;
        };
        if session.sessions_chosen.get() {
            if self.shows_sftp() {
                self.show_sftp(false);
            }
        } else if session.connected.get() == Some(true) {
            session.files_offered.set(true);
            self.show_files_of(&session);
        }
    }

    /// The connection of the selected SSH tab stands: once per connection,
    /// the sidebar turns to its files.
    fn follow_connection(&self) -> bool {
        let Some(session) = self.selected_session().filter(|s| s.is_ssh()) else {
            return false;
        };
        let stands = session.connected.get() == Some(true);
        let first = stands && !session.files_offered.replace(stands);
        if !first {
            return false;
        }
        // A browser that was shown before the connection stood has only said
        // that it needs one; now it can list.
        let existing = session.browser.borrow().clone();
        if let Some(browser) = existing {
            browser.start_or_reload();
        }
        if !self.follows_tabs() || session.sessions_chosen.get() {
            return false;
        }
        self.show_files_of(&session)
    }

    /// Shows the files of this tab without making a hidden sidebar visible.
    /// Whether anything changed.
    fn show_files_of(&self, session: &Rc<Session>) -> bool {
        let browser = self.browser_of(session);
        let shown = self.side.browsers.visible_child();
        if self.shows_sftp() && shown.as_ref() == Some(browser.widget().upcast_ref()) {
            return false;
        }
        let visible = self.sidebar.is_visible();
        self.show_sftp(true);
        self.sidebar.set_visible(visible);
        true
    }

    /// The browser of an SSH tab, which is created when it is first shown.
    fn browser_of(&self, session: &Rc<Session>) -> SftpBrowser {
        if let Some(browser) = &*session.browser.borrow() {
            return browser.clone();
        }
        let (master, of) = (session.master, Rc::downgrade(session));
        let browser = if session.offers_ssh_files() {
            // The login that "Connect over SSH" made.
            SftpBrowser::new(Box::new(move || of.upgrade()?.files_login.borrow().clone()))
        } else {
            SftpBrowser::new(Box::new(move || files_start(master, &of)))
        };
        browser.set_sidebar();
        browser.set_server_name(&session.label);
        if session.extras.follow_folder {
            browser.set_following(true);
        }
        // The check box is stored for a session of Lotse; for others it
        // holds for this tab. Which sessions are Lotse's, the tree knows when
        // the box is clicked.
        if let Some(alias) = session.alias.clone() {
            let (sessions, shown) = (self.sessions.clone(), browser.downgrade());
            // One write at a time; a click meanwhile is written after it, so
            // that the file ends with what the box shows.
            let writing = Rc::new(Cell::new(false));
            let wanted: Rc<Cell<Option<bool>>> = Rc::default();
            browser.connect_follow_toggled(move |on| {
                if !sessions.is_own_ssh(&alias) {
                    return;
                }
                wanted.set(Some(on));
                if writing.replace(true) {
                    return;
                }
                let (sessions, shown, alias) = (sessions.clone(), shown.clone(), alias.clone());
                let (writing, wanted) = (writing.clone(), wanted.clone());
                glib::spawn_future_local(async move {
                    while let Some(on) = wanted.take() {
                        let (home, alias) = (paths().home(), alias.clone());
                        let done = gio::spawn_blocking(move || {
                            crate::manage::set_follow_folder(&home, &alias, on)
                        })
                        .await;
                        let failed = match done {
                            Ok(Ok(())) => None,
                            Ok(Err(text)) => Some(printable(&text)),
                            Err(_) => Some(gettext("internal error")),
                        };
                        if let (Some(text), Some(browser)) = (failed, shown.upgrade()) {
                            browser.show_note(&text);
                        }
                    }
                    writing.set(false);
                    sessions.reload();
                });
            });
        }
        if let Some(terminal) = &session.terminal {
            let claimed = terminal.directory();
            browser.directory_claimed(claimed.as_ref().map(|d| d.path.as_str()));
            let follower = browser.clone();
            terminal.connect_directory_changed(Box::new(move |directory| {
                follower.directory_claimed(directory.as_ref().map(|d| d.path.as_str()));
            }));
        }
        let window = self.window.downgrade();
        browser.connect_changed(move || {
            if let Some(window) = window.upgrade() {
                let _ = WidgetExt::activate_action(&window, "win.refresh-status", None);
            }
        });
        let window = self.window.downgrade();
        browser.connect_two_columns(move || {
            if let Some(window) = window.upgrade() {
                let _ = WidgetExt::activate_action(&window, "win.files-two-columns", None);
            }
        });
        self.side.browsers.add_child(browser.widget());
        *session.browser.borrow_mut() = Some(browser.clone());
        browser
    }

    /// Shows the files of an SFTP tab while its connection answers, and the
    /// login terminal before and after.
    fn show_files(session: &Session) {
        let (Some(stack), Some(browser)) = (&session.files, &*session.browser.borrow()) else {
            return;
        };
        // ssh itself goes once the connection stands in the background.
        let ready = session.shows_connected() || session.files_log_in();
        let name = if ready { "files" } else { "login" };
        if stack.visible_child_name().as_deref() != Some(name) {
            stack.set_visible_child_name(name);
            if ready {
                browser.start_or_reload();
            }
        }
    }

    /// How long the connection of an SSH or SFTP tab stands, while it does.
    fn show_time(&self, current: Option<&Rc<Session>>) {
        let since = current
            .filter(|s| s.is_ssh() || s.kind == Kind::Sftp)
            .and_then(|s| s.since.get());
        self.status_time.set_visible(since.is_some());
        if let Some(since) = since {
            let text =
                gettext("Connected {time}").replace("{time}", &duration_text(since.elapsed()));
            self.status_time.set_label(&text);
        }
    }

    /// Asks the server of the selected SSH tab for its load, where that is
    /// switched on, its connection stands, and the last answer is old enough.
    /// One question at a time; only /proc and df are read.
    fn ask_load(self: &Rc<Self>) {
        let Some(session) = self.selected_session() else {
            return;
        };
        if !load_wanted(session.kind, &session.extras, &self.settings.borrow())
            || session.connected.get() != Some(true)
        {
            return;
        }
        let Some(path) = session.master.and_then(ssh_masters::path) else {
            return;
        };
        {
            let mut state = session.load.borrow_mut();
            // A new connection starts anew, also on a server that had no
            // /proc before.
            if state.since != session.since.get() && !state.asking {
                *state = LoadState {
                    since: session.since.get(),
                    ..LoadState::default()
                };
            }
            let recent = state.asked.is_some_and(|at| at.elapsed() < state.wait());
            if state.asking || state.unavailable || recent {
                return;
            }
        }
        let Some(argv) = platform::ssh().load_command(&path) else {
            return;
        };
        {
            let mut state = session.load.borrow_mut();
            state.asking = true;
            state.asked = Some(Instant::now());
        }
        let (weak, session) = (Rc::downgrade(self), Rc::downgrade(&session));
        glib::spawn_future_local(async move {
            let limit = lotse_core::server_load::MAX_ANSWER;
            let answer = io::run(io::output(argv, LOAD_TIME, limit)).await.flatten();
            let Some(session) = session.upgrade() else {
                return;
            };
            // 255 is ssh's own failure (the connection, not the server's
            // commands), and an empty answer says nothing: asked again later.
            let text = answer
                .filter(|(code, bytes)| *code != Some(255) && !bytes.is_empty())
                .map(|(_, bytes)| String::from_utf8_lossy(&bytes).into_owned());
            session.load.borrow_mut().take(text.as_deref());
            if let Some(this) = weak.upgrade() {
                this.update_status();
            }
        });
    }

    /// The fields of the load: hidden where it is off or not known yet.
    fn show_load(&self, current: Option<&Rc<Session>>) {
        // Only while the connection stands that was asked, and values that
        // are not old.
        let wanted = current.filter(|session| {
            load_wanted(session.kind, &session.extras, &self.settings.borrow())
                && session.connected.get() == Some(true)
                && session.load.borrow().since == session.since.get()
        });
        let state = wanted.map(|session| session.load.borrow().clone());
        let texts: [Option<String>; 4] = match &state {
            Some(state) if state.unavailable => {
                [Some(gettext("Server load not available")), None, None, None]
            }
            Some(state) => state
                .load
                .as_ref()
                .filter(|_| state.fresh())
                .map(lotse_core::server_load::texts)
                .unwrap_or_default(),
            None => Default::default(),
        };
        for (label, text) in self.status_load.iter().zip(texts) {
            label.set_visible(text.is_some());
            label.set_label(text.as_deref().unwrap_or_default());
        }
        let tip = state.filter(|state| state.unavailable).map(|_| {
            gettext("The server sent nothing that Lotse understands: it reads /proc and df.")
        });
        self.status_load[0].set_tooltip_text(tip.as_deref());
    }

    /// Every second: the time of the tab that is worked in.
    fn tick(&self) {
        let open = self.open.borrow();
        let selected = self.active_page();
        let current = open.iter().find(|s| Some(&s.page) == selected.as_ref());
        self.show_time(current);
        // Values that grew old go when they do.
        self.show_load(current);
    }

    /// Updates the status bar, the dots in the tree and what the sidebar offers.
    fn update_status(&self) {
        for session in self.open.borrow().iter() {
            Self::show_files(session);
        }
        // Lost connections may turn to their files again once they stand.
        for session in self.open.borrow().iter() {
            if session.connected.get() != Some(true) {
                session.files_offered.set(false);
            }
        }
        if self.follow_connection() {
            // That has updated the status already.
            return;
        }
        let current = self.selected_session();
        let ssh = current.as_ref().is_some_and(|s| s.is_ssh());
        let files = ssh || current.as_ref().is_some_and(|s| s.offers_ssh_files());
        // The tab Sftp exists only for a connected SSH tab, or an RDP tab,
        // not greyed out.
        let offered = self.files_offered().is_some();
        self.side.sftp.set_visible(offered);
        if !offered && self.shows_sftp() {
            self.show_sftp(false);
            return;
        }
        if self.shows_sftp() {
            // The files are those of the selected tab.
            let shown = current.as_ref().and_then(|s| s.files_widget());
            let visible = self.side.browsers.visible_child();
            if !files || shown != visible {
                match current.as_ref().filter(|_| ssh && self.follows_tabs()) {
                    // Automatic: a hidden sidebar stays hidden.
                    Some(session) => {
                        self.show_files_of(session);
                    }
                    None => self.show_sftp(files),
                }
                return;
            }
        }
        let open = self.open.borrow();
        for session in open.iter() {
            session.note_up();
        }
        let selected = self.active_page();
        let current = open.iter().find(|s| Some(&s.page) == selected.as_ref());
        self.status_dot.set_visible(current.is_some());
        let running = current.is_some_and(|s| s.shows_connected());
        if running {
            self.status_dot.remove_css_class("status-off");
        } else {
            self.status_dot.add_css_class("status-off");
        }
        self.status_target
            .set_label(current.map(|s| s.label.as_str()).unwrap_or_default());
        let rdp = current
            .and_then(|s| s.rdp.as_ref())
            .and_then(|t| t.details());
        let (target, mut details) = rdp.unwrap_or_default();
        if !target.is_empty() {
            self.status_target.set_label(&target);
        }
        // Through a gateway: its stations in their order.
        if let Some(link) = current.and_then(|s| s.gateway.as_ref()) {
            let through = gettext("Through {way}").replace("{way}", &link.gateway.label());
            details = if details.is_empty() {
                through
            } else {
                format!("{through}     {details}")
            };
        }
        if let Some(tab) = current.and_then(|s| s.ftp.as_ref()) {
            let mut parts = vec![if tab.is_secure() {
                "FTPS".to_owned()
            } else {
                gettext("FTP · not encrypted")
            }];
            parts.extend(tab.browser().transfer_status());
            details = parts.join("     ");
        }
        let mut tunnels: Option<(String, String)> = None;
        let mut user = None;
        if let Some(session) = current.filter(|s| s.is_ssh() || s.kind == Kind::Sftp) {
            let mut parts = vec![if session.kind == Kind::Sftp {
                "SFTP".to_owned()
            } else {
                match session.connected.get() {
                    Some(true) => gettext("SSH · shared connection"),
                    Some(false) if session.was_up.get() => gettext("SSH · ControlMaster gone"),
                    Some(false) => gettext("SSH · ControlMaster starting"),
                    None => gettext("SSH · not shared"),
                }
            }];
            if let Some(endpoint) = &*session.endpoint.borrow() {
                let (host, named) = endpoint_parts(endpoint);
                // The way in its order, the target last.
                let mut way = session.jumps.borrow().clone();
                way.push(host);
                self.status_target
                    .set_label(&lotse_core::chain::arrows(&way));
                user = named;
            }
            let path = session.master.and_then(ssh_masters::path);
            let running = path.map(|path| forwards::active(&path)).unwrap_or_default();
            // Always a field, with 0 where none runs.
            let described: Vec<String> = running.iter().map(forwards::describe).collect();
            tunnels = Some((
                gettext("Tunnels: {count}").replace("{count}", &running.len().to_string()),
                described.join("\n"),
            ));
            let following = session
                .browser
                .borrow()
                .as_ref()
                .and_then(|b| b.following());
            if let Some(path) = following {
                parts.push(gettext("SFTP follows: {path}").replace("{path}", &path));
            }
            let transfers = session
                .browser
                .borrow()
                .as_ref()
                .and_then(|b| b.transfer_status());
            parts.extend(transfers);
            details = parts.join("     ");
        }
        self.status_details.set_label(&details);
        self.status_user.set_visible(user.is_some());
        self.status_user
            .set_label(user.as_deref().unwrap_or_default());
        self.status_tunnels.set_visible(tunnels.is_some());
        let (count, tip) = tunnels.unwrap_or_default();
        self.status_tunnels.set_label(&count);
        self.show_load(current);
        self.status_tunnels
            .set_tooltip_text(Some(&tip).filter(|tip| !tip.is_empty()).map(String::as_str));
        self.show_time(current);
        self.status_count.set_label(
            &gettext("Open sessions: {count}").replace("{count}", &open.len().to_string()),
        );
        let aliases: HashSet<String> = open
            .iter()
            .filter(|s| s.shows_connected())
            .filter_map(|s| s.alias.clone())
            .collect();
        self.sessions.set_running(aliases);
    }
}

/// This very program, for the telnet and serial sessions that it runs in a
/// terminal; in the tests the binary that was built.
fn own_program() -> String {
    #[cfg(test)]
    if let Some(path) = std::env::var_os("LOTSE_TEST_WORKER") {
        return path.to_string_lossy().into_owned();
    }
    platform::paths()
        .own_program()
        .to_string_lossy()
        .into_owned()
}

/// Whether the status bar shows the load of the server of a tab: SSH tabs,
/// as their session says, else as the settings say.
fn load_wanted(kind: Kind, extras: &Extras, settings: &Settings) -> bool {
    kind == Kind::Ssh && extras.server_load.unwrap_or(settings.server_load)
}

/// The load of the server of a tab, as far as it was asked.
#[derive(Debug, Clone, Default)]
struct LoadState {
    /// The connection it was asked over (`Session::since`).
    since: Option<Instant>,
    asking: bool,
    asked: Option<Instant>,
    /// Answers in a row that failed or took too long: then asked less often.
    failures: u32,
    /// The last sample and when it came, for the counters.
    last: Option<(lotse_core::server_load::Sample, Instant)>,
    load: Option<lotse_core::server_load::Load>,
    /// The server answered with nothing that could be read: not asked again
    /// for this tab.
    unavailable: bool,
}

impl LoadState {
    /// An answer, or `None` where the command failed or took too long (then
    /// asked again later).
    fn take(&mut self, answer: Option<&str>) {
        self.asking = false;
        let Some(text) = answer else {
            self.failures = self.failures.saturating_add(1);
            return;
        };
        self.failures = 0;
        let sample = lotse_core::server_load::parse(text);
        if sample.is_empty() {
            self.unavailable = true;
            return;
        }
        let now = Instant::now();
        // Counters from long ago would give the average of a long time.
        let before = self
            .last
            .as_ref()
            .filter(|(_, at)| now.duration_since(*at) <= LOAD_INTERVAL * 3);
        let seconds = before.map_or(0.0, |(_, at)| now.duration_since(*at).as_secs_f64());
        self.load = Some(lotse_core::server_load::load(
            before.map(|(sample, _)| sample),
            &sample,
            seconds,
        ));
        self.last = Some((sample, now));
    }

    /// How long to wait before the next question: longer after failures,
    /// up to 16 times the interval.
    fn wait(&self) -> Duration {
        LOAD_INTERVAL * (1 << self.failures.min(4))
    }

    /// Whether the last answer is recent enough to be shown.
    fn fresh(&self) -> bool {
        self.last
            .as_ref()
            .is_some_and(|(_, at)| at.elapsed() <= LOAD_INTERVAL * 3 + LOAD_TIME)
    }
}

/// After an SSH tab with jump hosts ended before its shared connection
/// stood: at which station the way broke, below what this ssh said (not an
/// earlier attempt in the same tab), where that tells it. Not for a
/// connection that is not shared: there it is not known whether it stood,
/// and what a remote program wrote could be taken for ssh.
/// The aliases with those that are marked as jump hosts first, in the order
/// of the marks; a mark of an alias that is not there counts for nothing.
fn marked_first(mut aliases: Vec<String>, marked: &[String]) -> Vec<String> {
    let first: Vec<String> = marked
        .iter()
        .filter(|alias| aliases.contains(alias))
        .cloned()
        .collect();
    aliases.retain(|alias| !first.contains(alias));
    first.into_iter().chain(aliases).collect()
}

/// Whether the session of a terminal tab ended well, by its exit code: ssh
/// itself exits with 255 for its errors and a lost connection, else with
/// the shell's status of the last command. Telnet and serial say so only
/// with 0. Without a code (a signal) it did not. Only these terminals: the
/// ssh of an SFTP tab ends by plan once the connection stands.
fn ended_well(kind: Kind, code: Option<i32>) -> bool {
    match (kind, code) {
        (Kind::Ssh, Some(code)) => code != 255,
        (Kind::Telnet | Kind::Serial, Some(code)) => code == 0,
        _ => false,
    }
}

fn explain_way(session: &Rc<Session>) {
    let jumps = session.jumps.borrow().clone();
    let Some(term) = session.terminal.clone() else {
        return;
    };
    if jumps.is_empty() || session.was_up.get() || session.connected.get().is_none() {
        return;
    }
    let Some(host) = session
        .endpoint
        .borrow()
        .as_ref()
        .map(|e| endpoint_parts(e).0)
    else {
        return;
    };
    let target_level = session.log_level.borrow().clone();
    let said = term.since_start(40);
    let mut stations = jumps;
    stations.push(host);
    glib::spawn_future_local(async move {
        // The stations after the first: the jumps from ssh -G, the target as
        // the tab asked it.
        let middle = stations[1..stations.len() - 1].to_vec();
        let mut levels = gateway_link::log_levels(middle).await;
        levels.push(target_level);
        if let Some(text) = lotse_core::chain::explain(&stations, &said, None, &levels) {
            // ASCII in the terminal, as the notice.
            let text = text.replace(" → ", " -> ");
            term.feed(format!("\r\nLotse: {text}\r\n").as_bytes());
        }
    });
}

/// Host with port, and the user where it is known, for the fields of the
/// status bar; the port only where it is not 22.
fn endpoint_parts(endpoint: &Endpoint) -> (String, Option<String>) {
    let mut host = endpoint.host.clone();
    if endpoint.port != 0 && endpoint.port != 22 {
        host = format!("{host}:{}", endpoint.port);
    }
    let user = (!endpoint.user.is_empty())
        .then(|| gettext("User {user}").replace("{user}", &endpoint.user));
    (host, user)
}

/// Hours, minutes and seconds: 0:05:09.
fn duration_text(time: Duration) -> String {
    let seconds = time.as_secs();
    format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn kind_scheme(secure: bool) -> &'static str {
    if secure { "ftps" } else { "ftp" }
}

fn ftp_label(ftp: &Ftp) -> String {
    Plain {
        id: String::new(),
        name: String::new(),
        link: Link::Ftp(ftp.clone()),
        folder: String::new(),
        favorite: false,
        extras: Extras::default(),
    }
    .label()
}

/// The sidebar: the rail of vertical tabs at the window edge, and the panel
/// beside it with the sessions, the tools or the files of the selected SSH
/// tab.
struct Sidebar {
    /// The panel, which collapses; the rail stays.
    root: gtk::Box,
    rail: Rail,
    sessions: gtk::ToggleButton,
    tools: gtk::ToggleButton,
    sftp: gtk::ToggleButton,
    /// "sessions", "tools" or "sftp".
    stack: gtk::Stack,
    /// One browser per SSH tab that has shown its files.
    browsers: gtk::Stack,
    /// What the panel shows when it does not show files: "sessions" or
    /// "tools".
    other: Cell<&'static str>,
}

fn build_sidebar(sessions: &SessionList, quick: &gtk::Box) -> Sidebar {
    let rail = Rail::new();
    let browsers = gtk::Stack::new();
    let stack = gtk::Stack::new();
    stack.set_vexpand(true);
    stack.add_named(sessions.widget(), Some("sessions"));
    stack.add_named(&rail::tools_list(), Some("tools"));
    stack.add_named(&browsers, Some("sftp"));
    // The quick-connect field sits above the session tree.
    sessions.widget().prepend(quick);
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.add_css_class("sidebar");
    root.set_width_request(250);
    root.append(&stack);
    Sidebar {
        root,
        sessions: rail.sessions.clone(),
        tools: rail.tools.clone(),
        sftp: rail.sftp.clone(),
        rail,
        stack,
        browsers,
        other: Cell::new("sessions"),
    }
}

// Their servers, files and signals are those of Unix; on Windows they run
// once the parts they test are there (docs/PORTING.md).
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::rdp::proto::{ClipMode, Decode, ToWorker};
    use lotse_core::import::Choice;
    use std::time::Instant;

    /// Reads the calls that the stand-in ssh logged: one argument per line,
    /// each call ending with an empty line.
    fn wait_for_calls(log: &str, count: usize) -> Vec<Vec<String>> {
        let context = glib::MainContext::default();
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            while context.iteration(false) {}
            let text = std::fs::read_to_string(log).unwrap_or_default();
            if text.matches("\n\n").count() >= count {
                return text
                    .split_terminator("\n\n")
                    .map(|call| call.lines().map(str::to_owned).collect())
                    .collect();
            }
            assert!(Instant::now() < end, "ssh was not started: {text:?}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Run with: scripts/ui-test.sh, which puts a stand-in ssh into PATH.
    #[test]
    #[ignore = "needs a display and a stand-in ssh"]
    fn hosts_and_quick_connect_start_ssh() {
        let log = std::env::var("LOTSE_TEST_SSH_LOG").expect("run through scripts/ui-test.sh");
        // run() would set the program name; GLib needs it for D-Bus.
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        assert_eq!(window.tabs.n_pages(), 1);

        window.open_ssh(&Target::alias("web1"));
        let calls = wait_for_calls(&log, 1);
        let dir = glib::user_runtime_dir().join("lotse");
        assert_eq!(
            calls[0],
            [
                "-o".to_owned(),
                "ControlMaster=auto".to_owned(),
                "-o".to_owned(),
                format!("ControlPath=\"{}/%C\"", dir.display()),
                "-o".to_owned(),
                "ControlPersist=10".to_owned(),
                "--".to_owned(),
                "web1".to_owned(),
            ]
        );
        assert_eq!(window.tabs.n_pages(), 2);

        // The entry keeps rejected input and starts nothing.
        for text in ["", "rdp://ho st", "-oProxyCommand=id"] {
            window.quick_entry.set_text(text);
            window.quick_entry.emit_activate();
            assert!(window.quick_entry.has_css_class("error"));
            assert_eq!(window.quick_entry.text(), text);
        }
        let end = Instant::now() + Duration::from_millis(700);
        while Instant::now() < end {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(wait_for_calls(&log, 1).len(), 1);
        assert_eq!(window.tabs.n_pages(), 2);

        window.quick_entry.set_text("me@192.0.2.7:2222");
        window.quick_entry.emit_activate();
        assert_eq!(window.quick_entry.text(), "");
        let calls = wait_for_calls(&log, 2);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1][6..], ["-l", "me", "-p", "2222", "--", "192.0.2.7"]);
        assert_eq!(window.tabs.n_pages(), 3);
        assert_eq!(
            window.tabs.selected_page().expect("page").title(),
            "me@192.0.2.7:2222"
        );
    }

    /// The tree's activate signal (double click or Enter) ends up there too.
    #[test]
    #[ignore = "needs a display and a stand-in ssh"]
    fn activating_a_host_row_starts_ssh() {
        let log = std::env::var("LOTSE_TEST_SSH_LOG").expect("run through scripts/ui-test.sh");
        // run() would set the program name; GLib needs it for D-Bus.
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        let window = MainWindow::new(&app);
        window.present();
        window.sessions.activate_host("web1");
        let calls = wait_for_calls(&log, 1);
        let dir = glib::user_runtime_dir().join("lotse");
        let path = format!("ControlPath=\"{}/%C\"", dir.display());
        let master = ["-o", "ControlMaster=auto", "-o", &path];
        assert_eq!(calls[0][..4], master);
        assert_eq!(calls[0][4..], ["-o", "ControlPersist=10", "--", "web1"]);

        // From the menu of the row, once as another user (GitHub issue 6).
        window.sessions.menu_of(Some("web1"));
        window.sessions.pick("log-in-as");
        let question = window.tree_question.upgrade().expect("question");
        assert_eq!(
            question.heading().as_deref(),
            Some("Log In to web1 as Another User")
        );
        let entry = question.extra_child().and_downcast::<gtk::Entry>();
        let entry = entry.expect("entry");
        assert!(!question.is_response_enabled("yes"));
        entry.set_text("-oProxyCommand=id");
        assert!(!question.is_response_enabled("yes"));
        entry.set_text("root");
        assert!(question.is_response_enabled("yes"));
        question.emit_by_name::<()>("response", &[&"yes"]);
        question.force_close();
        let calls = wait_for_calls(&log, 2);
        assert_eq!(calls[1][..4], master);
        assert_eq!(calls[1][6..], ["-l", "root", "--", "web1"]);
        let page = window.tabs.selected_page().expect("page");
        assert_eq!(page.title(), "root@web1");
    }

    #[test]
    fn titles_are_unique() {
        let taken = ["Local".to_owned(), "Local (2)".to_owned()];
        assert_eq!(unique_title("Local", &taken), "Local (3)");
        assert_eq!(unique_title("web1", &taken), "web1");
    }

    /// What a tab shows, while it is not in the second pane of a split view.
    fn shown(page: &adw::TabPage) -> gtk::Widget {
        let frame = page.child().downcast::<adw::Bin>().expect("frame");
        frame.child().expect("content")
    }

    /// "Split With Same Session" (GitHub issue 42): the session of the tab
    /// that is worked in opens once more, in the second pane beside it.
    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the worker binary"]
    fn the_same_session_opens_beside_itself() {
        let window = rdp_window();
        settle(300);
        let activate = |value: &str| {
            let value = value.to_variant();
            WidgetExt::activate_action(&window.window, "win.split-same", Some(&value))
                .expect("action");
        };
        let command = Command {
            env: Vec::new(),
            argv: ["sh", "-c", "printf 'ready %s\\n' \"$$\"; read -r line"]
                .map(str::to_owned)
                .to_vec(),
            title: "probe".into(),
        };
        window.open_terminal(&command, None);
        let one = window.tabs.selected_page().expect("page");
        let text = |page: &adw::TabPage| {
            window
                .split
                .content(page)
                .map(|content| platform::text(&content))
                .unwrap_or_default()
        };
        wait_until("one", || text(&one).contains("ready"));
        let count = window.tabs.n_pages();

        // A local terminal: its command again, below it; the tab stays
        // selected and the keyboard goes to the new one.
        activate("vertical");
        assert_eq!(window.tabs.n_pages(), count + 1);
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&one));
        let two = window.split.members()[1].clone();
        assert_ne!(two, one);
        assert_eq!(two.title(), "probe (2)");
        assert_eq!(window.split.orientation(), Some(gtk::Orientation::Vertical));
        assert_eq!(window.split.active(), 1);
        assert_eq!(window.active_page().as_ref(), Some(&two));
        // One tab in the strip (GitHub issue 42).
        assert!(window.strip.is_hidden(&two) && !window.strip.is_hidden(&one));
        wait_until("two", || text(&two).contains("ready"));
        // Its own process.
        assert_ne!(text(&one).trim(), text(&two).trim());

        // From the second pane: that tab once more, in a third pane of the
        // same tab, with the keyboard.
        activate("horizontal");
        assert_eq!(window.tabs.n_pages(), count + 2);
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&one));
        let members = window.split.members();
        assert_eq!(members.len(), 3);
        let three = members[2].clone();
        assert!(three != one && three != two);
        assert_eq!(three.title(), "probe (3)");
        assert_eq!(window.active_page().as_ref(), Some(&three));
        assert_eq!(
            window.split.orientation(),
            Some(gtk::Orientation::Horizontal)
        );
        // A fourth, and no fifth.
        activate("vertical");
        assert_eq!(window.split.members().len(), 4);
        let pages = window.tabs.n_pages();
        window.messages.borrow_mut().clear();
        activate("vertical");
        settle(100);
        assert_eq!(window.tabs.n_pages(), pages);
        let said = window.messages.borrow().clone();
        assert!(
            said.iter()
                .any(|m| m.starts_with("A tab is split into four")),
            "{said:?}"
        );

        // An RDP tab is not opened twice: a message, no tab.
        let value = "none".to_variant();
        WidgetExt::activate_action(&window.window, "win.split", Some(&value)).expect("action");
        let _rdp = window.open_rdp_test();
        settle(100);
        let pages = window.tabs.n_pages();
        window.messages.borrow_mut().clear();
        activate("horizontal");
        settle(100);
        assert_eq!(window.tabs.n_pages(), pages);
        assert!(window.split.members().is_empty());
        let said = window.messages.borrow().clone();
        assert!(
            said.iter()
                .any(|m| m.starts_with("Only SSH, telnet and local")),
            "{said:?}"
        );
    }

    /// Real keys and clicks, through the X server: an action that works says
    /// nothing about where the keyboard is (GitHub issue 42).
    fn xdotool(arguments: &[&str]) {
        let done = std::process::Command::new("xdotool")
            .args(arguments)
            .status()
            .expect("xdotool");
        assert!(done.success(), "xdotool {arguments:?}");
        settle(400);
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the worker binary"]
    fn pane_keys_work_after_the_menus_of_the_toolbar() {
        let window = rdp_window();
        settle(500);
        // No window manager gives the window the keyboard here.
        xdotool(&[
            "search",
            "--onlyvisible",
            "--name",
            "^Lotse$",
            "windowfocus",
        ]);
        let click = |widget: &gtk::Widget| {
            let middle = gtk::graphene::Point::new(
                widget.width() as f32 / 2.0,
                widget.height() as f32 / 2.0,
            );
            let point = widget
                .compute_point(&window.window, &middle)
                .expect("point");
            let (left, top) = window.window.surface_transform();
            let at = |from: f32, more: f64| (f64::from(from) + more).round().to_string();
            xdotool(&["mousemove", &at(point.x(), left), &at(point.y(), top)]);
            xdotool(&["click", "1"]);
        };
        let worked = || {
            let focus = gtk::prelude::RootExt::focus(&window.window)?;
            let holders = window.split.holders();
            holders.iter().position(|h| focus.is_ancestor(h))
        };
        let state = || {
            let action = window.window.lookup_action("split").expect("action");
            action.state().and_then(|s| s.get::<String>())
        };
        let one = window.tabs.selected_page().expect("page");
        window.focus_content(&window.split.content(&one).unwrap_or(one.child()));
        settle(200);
        assert_eq!(worked(), Some(0));
        xdotool(&["key", "ctrl+shift+e"]);
        assert_eq!(state().as_deref(), Some("horizontal"));
        assert_eq!(worked(), Some(0));
        xdotool(&["key", "ctrl+shift+Right"]);
        assert_eq!(worked(), Some(1));
        xdotool(&["key", "ctrl+shift+Left"]);
        assert_eq!(worked(), Some(0));

        // The arrow at "Split", and "One above the other" in its menu.
        let ways = window.toolbar.menus[2].clone();
        click(ways.upcast_ref());
        assert!(ways.is_active());
        xdotool(&["key", "Down", "Return"]);
        assert_eq!(state().as_deref(), Some("vertical"));
        assert_eq!(worked(), Some(0), "the menu kept the keyboard");
        xdotool(&["key", "ctrl+shift+Down"]);
        assert_eq!(worked(), Some(1));

        // A menu that is closed without a choice, by a click and by Escape.
        for menu in &window.toolbar.menus {
            click(menu.upcast_ref());
            assert!(menu.is_active());
            xdotool(&["key", "Escape"]);
            assert!(!menu.is_active());
            assert_eq!(worked(), Some(1), "the menu kept the keyboard");
        }

        // The same session once more, into a third pane.
        click(ways.upcast_ref());
        xdotool(&["key", "Up", "Return"]);
        settle(500);
        assert_eq!(window.split.members().len(), 3);
        assert_eq!(worked(), Some(2));

        // With the keyboard on the toolbar the keys start from the pane that
        // is worked in; a button there that was reached with keys keeps it.
        window.toolbar.split.grab_focus();
        settle(100);
        assert_eq!(worked(), None);
        xdotool(&["key", "ctrl+shift+Up"]);
        assert_eq!(worked(), Some(0));
        ways.grab_focus();
        settle(100);
        xdotool(&["key", "space"]);
        assert!(ways.is_active());
        xdotool(&["key", "Escape"]);
        assert_eq!(worked(), None);
        let focus = gtk::prelude::RootExt::focus(&window.window).expect("focus");
        assert!(focus.is_ancestor(&ways) || focus == *ways.upcast_ref::<gtk::Widget>());

        // Not from a field: there the keys select text.
        window.quick_entry.grab_focus();
        xdotool(&["key", "ctrl+shift+Right"]);
        assert_eq!(worked(), None);
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the worker binary"]
    fn the_view_splits_both_ways() {
        let window = rdp_window();
        settle(300);
        let activate = |name: &str, value: &str| {
            let value = value.to_variant();
            WidgetExt::activate_action(&window.window, name, Some(&value)).expect("action");
        };
        let state = || {
            let action = window.window.lookup_action("split").expect("action");
            action
                .state()
                .and_then(|s| s.get::<String>())
                .expect("state")
        };
        let command = |title: &str| Command {
            env: Vec::new(),
            argv: ["sh", "-c", "printf 'ready\\n'; read -r line"]
                .map(str::to_owned)
                .to_vec(),
            title: title.into(),
        };
        let holder = window.split.holders()[1].clone();
        let holder = holder.downcast::<adw::Bin>().expect("pane");
        assert!(holder.child().is_none() && state() == "none");
        assert!(window.split.dividers().is_empty());

        // With one tab, the local terminal of the start, splitting opens
        // another one beside it; the tab that was there stays selected.
        assert_eq!(window.tabs.n_pages(), 1);
        let one = window.tabs.selected_page().expect("page");
        let one_content = shown(&one);
        activate("win.split", "horizontal");
        assert_eq!(window.tabs.n_pages(), 2);
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&one));
        let local = window.split.members()[1].clone();
        assert_ne!(local, one);
        assert_eq!(state(), "horizontal");
        let divider = || window.split.dividers()[0].clone();
        assert_eq!(divider().orientation(), gtk::Orientation::Horizontal);
        // The tab is still a tab, hidden from the strip; its content is in
        // the second pane. The strip shows one tab for both (GitHub issue 42).
        let local_content = holder.child().expect("content");
        assert_eq!(window.split.content(&local).as_ref(), Some(&local_content));
        assert!(shown(&local).is::<gtk::Label>());
        assert_eq!(shown(&one), one_content);
        assert_eq!(window.open.borrow().len(), 2);
        assert!(window.strip.is_hidden(&local) && !window.strip.is_hidden(&one));
        let tab_text = |page: &adw::TabPage| window.strip.shown_label(page).expect("tab");
        assert_eq!(tab_text(&one), (one.title().to_string(), Some("+1".into())));
        settle(300);
        let (width, position) = (divider().width(), divider().position());
        assert!((position - width / 2).abs() < 20, "{position} of {width}");
        let label_of = |page: &adw::TabPage| {
            let open = window.open.borrow();
            open.iter()
                .find(|s| s.page == *page)
                .expect("session")
                .label
                .clone()
        };
        let focus_in = |widget: &gtk::Widget| {
            let focus = gtk::prelude::RootExt::focus(&window.window);
            focus.is_some_and(|f| f == *widget || f.is_ancestor(widget))
        };
        // The keyboard is in the selected tab.
        assert!(focus_in(&one_content));
        assert_eq!(window.active_page().as_ref(), Some(&one));

        // The other way, with the same tabs.
        activate("win.split", "vertical");
        assert_eq!(state(), "vertical");
        assert_eq!(divider().orientation(), gtk::Orientation::Vertical);
        assert_eq!(window.split.members(), [one.clone(), local.clone()]);

        // The pane that the keyboard was in last decides what the status bar,
        // the actions and the name on the tab are about.
        let other_pane = || {
            WidgetExt::activate_action(&window.window, "win.other-pane", None).expect("action");
            settle(100);
        };
        // Panes one above the other: only down leads somewhere, and from
        // there only up (GitHub issue 42).
        let ways = || {
            settle(100);
            split::Direction::ALL
                .map(split::Direction::name)
                .into_iter()
                .filter(|name| window.window.is_action_enabled(name))
                .collect::<Vec<_>>()
        };
        let go = |name: &str| {
            WidgetExt::activate_action(&window.window, &format!("win.{name}"), None)
                .expect("action");
            settle(100);
        };
        assert_eq!(ways(), ["pane-down"]);
        go("pane-down");
        assert!(focus_in(&local_content));
        assert_eq!(ways(), ["pane-up"]);
        go("pane-up");
        assert!(focus_in(&one_content));
        window.quick_entry.grab_focus();
        assert!(ways().is_empty(), "keys of a field were taken");
        shown(&one).grab_focus();
        other_pane();
        assert!(focus_in(&local_content));
        assert_eq!(window.active_page().as_ref(), Some(&local));
        assert_eq!(window.selected_session().expect("session").page, local);
        assert!(window.selected_terminal().is_some());
        assert_eq!(window.status_target.label(), label_of(&local));
        assert_eq!(tab_text(&one).0, local.title().to_string());
        // Splitting the other way keeps the pane that is worked in.
        activate("win.split", "horizontal");
        settle(100);
        assert_eq!(window.active_page().as_ref(), Some(&local));
        assert!(focus_in(&local_content));
        activate("win.split", "vertical");
        // A click on something else in the window does not change the pane.
        window.quick_entry.grab_focus();
        settle(100);
        assert_eq!(window.active_page().as_ref(), Some(&local));
        assert_eq!(window.status_target.label(), label_of(&local));
        shown(&one).grab_focus();
        settle(100);
        assert_eq!(window.active_page().as_ref(), Some(&one));
        assert_eq!(window.status_target.label(), label_of(&one));
        assert_eq!(tab_text(&one).0, one.title().to_string());

        // A third tab shows alone; the split stays with its own tab.
        window.open_terminal(&command("three"), Some("three".into()));
        let three = window.tabs.selected_page().expect("page");
        assert!(window.split.members().is_empty() && state() == "none");
        assert!(window.split.dividers().is_empty());
        assert!(window.strip.is_hidden(&local));
        assert_eq!(tab_text(&three), ("three".into(), None));
        // Selecting a tab that is in a pane shows its split, with the
        // keyboard in that pane.
        window.tabs.set_selected_page(&local);
        settle(100);
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&one));
        assert_eq!(window.active_page().as_ref(), Some(&local));
        assert!(focus_in(&local_content));
        assert_eq!(state(), "vertical");
        // Next and previous tab go past the tabs in panes.
        WidgetExt::activate_action(&window.window, "win.next-tab", None).expect("action");
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&three));
        WidgetExt::activate_action(&window.window, "win.previous-tab", None).expect("action");
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&one));

        // Split once more: a third pane with the tab that was free, one big
        // pane and two beside it the other way; then a fourth, a new local
        // terminal, in two rows of two; then a single view again.
        let press = || {
            WidgetExt::activate_action(&window.window, "win.split-shown", None).expect("action");
            settle(100);
        };
        press();
        assert_eq!(
            window.split.members(),
            [one.clone(), local.clone(), three.clone()]
        );
        let ways = || {
            window
                .split
                .dividers()
                .iter()
                .map(|d| d.orientation())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            ways(),
            [gtk::Orientation::Vertical, gtk::Orientation::Horizontal]
        );
        assert_eq!(tab_text(&one).1.as_deref(), Some("+2"));
        press();
        let members = window.split.members();
        assert_eq!((members.len(), window.tabs.n_pages()), (4, 4));
        let four = members[3].clone();
        assert_eq!(
            ways(),
            [
                gtk::Orientation::Vertical,
                gtk::Orientation::Horizontal,
                gtk::Orientation::Horizontal
            ]
        );
        assert!(
            [&local, &three, &four]
                .iter()
                .all(|p| window.strip.is_hidden(p))
        );
        assert_eq!(tab_text(&one).1.as_deref(), Some("+3"));
        // The tabs in the panes stay next to their tab.
        let positions: Vec<i32> = members
            .iter()
            .map(|p| window.tabs.page_position(p))
            .collect();
        assert_eq!(positions, [0, 1, 2, 3]);
        // Ctrl+Shift+O goes round all four.
        shown(&one).grab_focus();
        settle(100);
        let mut seen = Vec::new();
        for _ in 0..4 {
            other_pane();
            seen.push(window.active_page().expect("page"));
        }
        assert_eq!(
            seen,
            [local.clone(), three.clone(), four.clone(), one.clone()]
        );
        press();
        assert!(window.split.members().is_empty() && state() == "none");
        assert!(members.iter().all(|p| !window.strip.is_hidden(p)));
        assert_eq!(tab_text(&one), (one.title().to_string(), None));
        assert!(
            window
                .split
                .content(&three)
                .is_some_and(|c| c.parent() == Some(three.child()))
        );

        // The buttons above a pane: one tab back into the strip, and one closed.
        activate("win.split", "horizontal");
        press();
        press();
        assert_eq!(window.split.members().len(), 4);
        // The keyboard in the last pane stays with its tab when a pane
        // before it goes.
        let content = window.split.content(&four).expect("content");
        window.focus_content(&content);
        settle(100);
        assert_eq!(window.active_page().as_ref(), Some(&four));
        window.pane_action(split::PaneAction::TakeOut, &three);
        settle(100);
        assert_eq!(
            window.split.members(),
            [one.clone(), local.clone(), four.clone()]
        );
        assert_eq!(window.active_page().as_ref(), Some(&four));
        assert!(focus_in(&content));
        assert!(!window.strip.is_hidden(&three));
        assert_eq!(window.split.content(&three), Some(shown(&three)));
        window.pane_action(split::PaneAction::Close, &four);
        settle(200);
        assert_eq!(window.tabs.n_pages(), 3);
        assert_eq!(window.split.members(), [one.clone(), local.clone()]);
        // "Close tab" closes the tab of the pane that is worked in; the rest
        // of the split stays.
        window.pane_action(split::PaneAction::TakeOut, &one);
        settle(100);
        // Without its first tab the split goes on with the next one.
        assert!(window.split.members().is_empty());
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&local));
        window.tabs.set_selected_page(&one);
        activate("win.split", "vertical");
        press();
        assert_eq!(window.split.members().len(), 3);
        let second = window.split.members()[1].clone();
        other_pane();
        assert_eq!(window.active_page().as_ref(), Some(&second));
        WidgetExt::activate_action(&window.window, "win.close-tab", None).expect("action");
        settle(200);
        assert_eq!(window.split.members().len(), 2);
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&one));
        assert_eq!(window.split.active(), 1);
        let rest = window.split.members()[1].clone();
        assert!(focus_in(&window.split.content(&rest).expect("content")));
        // The close button of the tab closes all its panes.
        window.open_terminal(&command("free"), Some("free".into()));
        let free = window.tabs.selected_page().expect("page");
        window.tabs.set_selected_page(&one);
        settle(100);
        window.strip.close(&one);
        settle(300);
        assert_eq!(window.tabs.n_pages(), 1);
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&free));
        assert!(window.split.groups().is_empty());

        // A local terminal whose program ends while it is in a pane.
        let short = Command {
            env: Vec::new(),
            argv: ["sh", "-c", "sleep 1"].map(str::to_owned).to_vec(),
            title: "short".into(),
        };
        window.open_terminal(&short, None);
        let short = window.tabs.selected_page().expect("page");
        window.tabs.set_selected_page(&free);
        activate("win.split", "horizontal");
        assert_eq!(window.split.members(), [free.clone(), short.clone()]);
        // Meanwhile the user types somewhere else, and goes on doing so.
        window.quick_entry.grab_focus();
        wait_until("the end of the program", || window.tabs.n_pages() == 1);
        settle(100);
        assert!(focus_in(window.quick_entry.upcast_ref()));
        assert!(window.split.members().is_empty() && state() == "none");
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&free));
        assert!(holder.child().is_none());
        assert!(!window.strip.is_hidden(&free));

        // An RDP tab never goes into a pane. Alone, it gets a terminal
        // beside it and stays where it is.
        let rdp = window.open_rdp_test();
        let rdp_page = window.tabs.selected_page().expect("page");
        window.tabs.close_page(&free);
        settle(100);
        assert_eq!(window.tabs.n_pages(), 1);
        activate("win.split", "horizontal");
        assert_eq!(window.tabs.n_pages(), 2);
        assert_eq!(window.tabs.selected_page().as_ref(), Some(&rdp_page));
        let beside = window.split.members()[1].clone();
        assert_ne!(beside, rdp_page);
        assert_eq!(shown(&rdp_page), *rdp.widget());
        // Full screen for RDP ends a split.
        window.set_fullscreen(true);
        assert_eq!(state(), "none");
        assert!(!window.strip.is_hidden(&beside));
        window.set_fullscreen(false);
        // The window may go while it is split.
        window.tabs.set_selected_page(&rdp_page);
        activate("win.split", "horizontal");
        assert!(!window.split.members().is_empty());
        window.window.destroy();
        settle(300);
    }

    fn settle(millis: u64) {
        let end = Instant::now() + Duration::from_millis(millis);
        while Instant::now() < end {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Every dialog says what it is for and has its "?" (a question has the
    /// word instead), which opens the page about it; no browser in the
    /// tests. The settings that need it have an "i" with their sentence.
    #[test]
    #[ignore = "needs a display and a stand-in ssh"]
    fn dialogs_explain_themselves() {
        use crate::help::{self, Topic};
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(500);
        let shown = |what: &str| -> adw::Dialog {
            settle(400);
            window
                .window
                .visible_dialog()
                .unwrap_or_else(|| panic!("no dialog: {what}"))
        };
        fn below(widget: &gtk::Widget, found: &mut Vec<gtk::Widget>) {
            let mut child = widget.first_child();
            while let Some(inner) = child {
                found.push(inner.clone());
                below(&inner, found);
                child = inner.next_sibling();
            }
        }
        let with_class = |dialog: &adw::Dialog, class: &str| {
            let mut all = Vec::new();
            below(dialog.upcast_ref(), &mut all);
            all.into_iter()
                .filter(|w| w.has_css_class(class))
                .collect::<Vec<_>>()
        };
        // Its intro, its "?", and the page that the "?" opens.
        let check = |dialog: &adw::Dialog, topic: Topic, intro: Option<&str>| {
            let title = dialog.title();
            assert_eq!(help::tests::topic_in(dialog), Some(topic), "{title}");
            if let Some(intro) = intro {
                let intros: Vec<String> = with_class(dialog, "dialog-intro")
                    .iter()
                    .filter_map(|w| w.downcast_ref::<gtk::Label>().map(|l| l.label().into()))
                    .collect();
                assert!(
                    intros.iter().any(|t: &String| t.starts_with(intro)),
                    "{title}: {intros:?}"
                );
            }
            help::tests::opened();
            help::tests::button_in(dialog).expect("?").emit_clicked();
            settle(300);
            let opened = help::tests::opened();
            let page = format!("{}.html", topic.page);
            let anchor = topic.anchor.map(|a| format!("#{a}")).unwrap_or_default();
            assert_eq!(opened.len(), 1, "{title}: {opened:?}");
            assert!(
                opened[0].ends_with(&format!("{page}{anchor}")),
                "{opened:?}"
            );
        };
        // The "i" buttons: as many as expected, each with its sentence.
        let infos = |dialog: &adw::Dialog| {
            with_class(dialog, "info-button")
                .into_iter()
                .map(|w| {
                    let button = w.downcast::<gtk::MenuButton>().expect("menu button");
                    let popover = button.popover().expect("popover");
                    let label = popover.child().and_downcast::<gtk::Label>().expect("label");
                    label.label().to_string()
                })
                .collect::<Vec<_>>()
        };

        gio::prelude::ActionGroupExt::activate_action(&window.window, "new-session", None);
        let dialog = shown("session");
        check(&dialog, help::SESSION, Some("A session keeps how to reach"));
        let texts = infos(&dialog);
        assert_eq!(texts.len(), 8, "{texts:?}");
        for word in [
            "ssh -X",
            "ssh -A",
            "OSC 7",
            "ControlMaster",
            "logoff",
            "plain text",
            "RDP and VNC",
            "ProxyJump",
        ] {
            assert!(texts.iter().any(|t| t.contains(word)), "{word}: {texts:?}");
        }
        dialog.force_close();

        let tunnels = window.show_tunnels().expect("tunnels");
        let overview = shown("tunnels");
        check(&overview, help::TUNNELS, Some("Tunnels lead ports"));
        tunnels.list().edit(None);
        let editor = shown("editor");
        check(&editor, help::TUNNELS, None);
        let texts = infos(&editor);
        assert!(
            texts.len() == 1 && texts[0].contains("GatewayPorts"),
            "{texts:?}"
        );
        editor.force_close();
        overview.force_close();

        gio::prelude::ActionGroupExt::activate_action(&window.window, "preferences", None);
        let dialog = shown("settings");
        check(&dialog, help::SETTINGS, None);
        dialog.force_close();

        gio::prelude::ActionGroupExt::activate_action(&window.window, "shortcuts", None);
        let dialog = shown("shortcuts");
        let texts = format!("{:?}", texts_below(dialog.upcast_ref()));
        assert!(
            texts.contains("Documentation") && texts.contains("F1"),
            "{texts}"
        );
        // Each shortcut with its name for settings.toml, and a button that
        // opens the file with all of them in it (GitHub issue 33).
        assert!(
            texts.contains("\"new-tab\"") && texts.contains("\"split-vertical\""),
            "{texts}"
        );
        let file = glib::user_config_dir().join("lotse/settings.toml");
        let open = buttons_below(dialog.upcast_ref())
            .into_iter()
            .find(|b| b.label().is_some_and(|l| l.contains("settings.toml")))
            .expect("button");
        open.emit_clicked();
        wait_until("opened", || {
            crate::toolbar::tests::OPENED_FILES.with_borrow(|opened| opened.contains(&file))
        });
        let text = std::fs::read_to_string(&file).expect("settings");
        assert!(
            text.contains("[shortcuts]\n") && text.contains("# new-tab = \"<Ctrl><Shift>t\"\n"),
            "{text}"
        );
        dialog.force_close();

        window.export_sessions();
        let dialog = shown("export");
        check(
            &dialog,
            help::EXPORT,
            Some("One file with the chosen sessions"),
        );
        dialog.force_close();

        let file = glib::home_dir().join("sample.mxtsessions");
        let source = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/mobaxterm/sample.mxtsessions"
        );
        std::fs::copy(source, &file).expect("copy");
        window.import_file(file, ImportSource::MobaXterm);
        let dialog = shown("import");
        check(
            &dialog,
            help::IMPORT,
            Some("Choose the sessions to take over"),
        );
        dialog.force_close();

        // The questions of RDP, VNC and FTP: their section each.
        let question = crate::rdp::session::Certificate {
            host: "desk".into(),
            port: 3389,
            fingerprint: "ab".into(),
            subject: String::new(),
            issuer: String::new(),
        };
        let known = lotse_core::rdp::known::Known::New;
        // A "?" in the header, not the word in the text (GitHub issue 35).
        let in_header = |dialog: &crate::question::Question, topic: help::Topic| {
            dialog.present(Some(&window.window));
            settle(200);
            assert_eq!(help::tests::topic_in(dialog), Some(topic));
            let button = dialog.help_button().expect("?");
            assert!(button.ancestor(adw::HeaderBar::static_type()).is_some());
            // The keyboard starts on the answer for Enter or on the field,
            // never on the "?".
            let focus = dialog.focus().expect("focus");
            assert!(focus != *button.upcast_ref::<gtk::Widget>() && !focus.is_ancestor(&button));
            assert!(button.label().is_none());
            assert!(!format!("{:?}", texts_below(dialog.upcast_ref())).contains("Documentation"));
            dialog.force_close();
        };
        for topic in [help::CERTIFICATES, help::FTP] {
            let answered = Rc::new(Cell::new(None));
            let sink = answered.clone();
            let dialog = crate::rdp::dialogs::certificate(&question, &known, topic, move |trust| {
                sink.set(Some(trust));
            });
            in_header(&dialog, topic);
            // Closed without an answer: no trust, as Cancel.
            assert_eq!(answered.get(), Some(crate::rdp::dialogs::Trust::No));
        }
        for topic in [help::PASSWORDS, help::VNC, help::FTP] {
            let dialog =
                crate::rdp::dialogs::login("desk:3389", None, None, false, true, topic, |_| {});
            in_header(&dialog, topic);
        }
        // The one line in ~/.ssh/config: its own section.
        let include = lotse_core::store::include_needed(&glib::home_dir())
            .expect("include")
            .expect("not there yet");
        let dialog = crate::new_session::include_question(&include);
        dialog.present(Some(&window.window));
        settle(200);
        assert_eq!(help::tests::topic_in(&dialog), Some(help::INCLUDE));
        dialog.force_close();

        // The empty session tree: the first steps work.
        window.sessions.show_nothing();
        assert!(window.sessions.is_empty_state());
        window.sessions.press_first_step(0);
        let dialog = shown("first step");
        assert_eq!(help::tests::topic_in(&dialog), Some(help::SESSION));
        dialog.force_close();

        // Questions: the word instead of a "?".
        gio::prelude::ActionGroupExt::activate_action(&window.window, "ssh-keygen", None);
        let dialog = shown("key");
        check(&dialog, help::TOOLS, None);
        dialog.force_close();
        window.open_local_terminal();
        window.open_local_terminal();
        settle(300);
        gio::prelude::ActionGroupExt::activate_action(&window.window, "multi-exec", None);
        let dialog = shown("multiexec");
        check(&dialog, help::MULTIEXEC, None);
        dialog.force_close();

        window.window.close();
        settle(200);
    }

    /// Tabs, status bar, suggestions, empty state and settings.
    #[test]
    #[ignore = "needs a display and a stand-in ssh"]
    fn design_elements_work_together() {
        let log = std::env::var("LOTSE_TEST_SSH_LOG").expect("run through scripts/ui-test.sh");
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        assert!(adw::StyleManager::default().is_dark());
        let window = MainWindow::new(&app);
        window.present();
        settle(800);

        // Hosts that are in no folder are still suggested.
        window.quick_entry.set_text("quo");
        assert_eq!(window.suggestions.visible_hosts(), ["quoted"]);
        window.quick_entry.set_text("zzz");
        assert!(window.suggestions.visible_hosts().is_empty());
        window.clear_entry();

        window.sessions.activate_host("web1");
        wait_for_calls(&log, 1);
        settle(300);
        assert_eq!(window.strip.len(), 2);
        assert_eq!(window.strip.active_label().as_deref(), Some("web1"));
        // The user comes from the configuration, in a field of its own.
        assert_eq!(window.status_target.label(), "web1");
        assert_eq!(window.status_user.label(), "User admin");
        assert!(window.status_count.label().contains('2'));
        assert_eq!(window.sessions.running_aliases(), ["web1"]);
        let page = window.tabs.selected_page().expect("page");
        // A title set by the remote shell shows up as a tooltip only.
        let term = window.selected_terminal().expect("terminal");
        term.feed(b"\x1b]2;felix@somewhere: ~\x07");
        settle(300);
        assert_eq!(page.title(), "web1");
        let tooltip = window.strip.tooltip(&page).expect("tooltip");
        assert!(tooltip.contains("felix@somewhere"));
        // Two local tabs stay distinguishable as well.
        window.open_local_terminal();
        let second = window.tabs.selected_page().expect("page");
        assert_eq!(second.title(), "Local (2)");
        window.tabs.close_page(&second);
        window.tabs.close_page(&page);
        settle(300);
        assert_eq!(window.strip.len(), 1);
        assert!(window.sessions.running_aliases().is_empty());

        // Settings are applied at once and end up in the file.
        let activate = |name: &str, value: Option<glib::Variant>| {
            let name = format!("win.{name}");
            WidgetExt::activate_action(&window.window, &name, value.as_ref()).expect("action");
        };
        activate("show-ssh-hosts", None);
        activate("color-scheme", Some("light".to_variant()));
        settle(400);
        assert!(
            window
                .sessions
                .texts()
                .contains(&"[SSH configuration]".to_owned())
        );
        assert!(window.window.has_css_class("light"));
        let stored = settings::load(&glib::user_config_dir()).expect("settings");
        assert_eq!(stored.scheme, Scheme::Light);
        assert!(stored.show_ssh_hosts);

        // The window buttons follow the system unless the user wants all three.
        let layouts = || -> Vec<Option<String>> {
            let layout = |c: &gtk::WindowControls| c.decoration_layout().map(Into::into);
            window.controls.iter().map(layout).collect()
        };
        let system = gtk::Settings::default()
            .and_then(|s| s.gtk_decoration_layout())
            .map(|layout| toolbar::without_window_icon(&layout));
        assert_eq!(layouts(), [system.clone(), system.clone()]);
        assert_eq!(stored.window_buttons, WindowButtons::System);
        // The icon of Lotse beside its name, and on the window itself for X11
        // (GitHub issue 60).
        let icon = window.controls[0].next_sibling();
        let icon = icon.and_downcast::<gtk::Image>().expect("icon");
        assert_eq!(icon.icon_name().as_deref(), Some(crate::APP_ID));
        let default = gtk::Window::default_icon_name();
        assert_eq!(default.as_deref(), Some(crate::APP_ID));
        let display = gtk::prelude::WidgetExt::display(&icon);
        assert!(gtk::IconTheme::for_display(&display).has_icon(crate::APP_ID));
        activate("window-buttons", Some("all".to_variant()));
        settle(400);
        let all = Some(":minimize,maximize,close".to_owned());
        assert_eq!(layouts(), [all.clone(), all]);
        // Nothing on the left, three on the right.
        assert!(window.controls[0].is_empty() && !window.controls[1].is_empty());
        let mut names = Vec::new();
        let mut child = window.controls[1].first_child();
        while let Some(button) = child {
            names.extend(button.css_classes().iter().map(ToString::to_string));
            child = button.next_sibling();
        }
        for name in ["minimize", "maximize", "close"] {
            assert!(names.iter().any(|class| class == name), "{name}: {names:?}");
        }
        let stored = settings::load(&glib::user_config_dir()).expect("settings");
        assert_eq!(stored.window_buttons, WindowButtons::All);
        activate("window-buttons", Some("system".to_variant()));
        settle(400);
        assert_eq!(layouts(), [system.clone(), system]);

        // Every button says what it does: with a text, or, where there is no
        // room for one, with a tooltip.
        window.sidebar.set_visible(true);
        let (mut silent, mut symbols) = (Vec::new(), Vec::new());
        buttons_without_text(window.window.upcast_ref(), &mut silent, &mut symbols);
        assert_eq!(silent, Vec::<String>::new());
        // Those with a symbol alone are the ones of the narrow places.
        symbols.sort();
        symbols.dedup();
        assert_eq!(
            symbols,
            [
                "Close tab",
                "Collapse All Folders",
                "Expand All Folders",
                "Hide sidebar",
                "New local terminal",
                "Ways to split, also with the same session"
            ]
        );
        window.window.close();
        settle(200);
    }

    /// The texts of all labels below a widget.
    fn texts_below(widget: &gtk::Widget) -> Vec<String> {
        let mut texts = Vec::new();
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            texts.push(label.label().to_string());
        }
        let mut child = widget.first_child();
        while let Some(inner) = child {
            texts.extend(texts_below(&inner));
            child = inner.next_sibling();
        }
        texts
    }

    /// All buttons below a widget.
    fn buttons_below(widget: &gtk::Widget) -> Vec<gtk::Button> {
        let mut buttons: Vec<gtk::Button> = widget.downcast_ref().cloned().into_iter().collect();
        let mut child = widget.first_child();
        while let Some(inner) = child {
            buttons.extend(buttons_below(&inner));
            child = inner.next_sibling();
        }
        buttons
    }

    /// The classes of the buttons in one end of the title bar.
    fn control_names(controls: &gtk::WindowControls) -> Vec<String> {
        let mut names = Vec::new();
        let mut child = controls.first_child();
        while let Some(button) = child {
            if button.is_visible() {
                names.extend(button.css_classes().iter().map(ToString::to_string));
            }
            child = button.next_sibling();
        }
        names.retain(|n| ["minimize", "maximize", "close"].contains(&n.as_str()));
        names
    }

    /// Run with: scripts/ui-test.sh. Step 38: the title bar on top with the
    /// window buttons where GNOME and KDE Plasma put them, below it the
    /// toolbar in both forms; Session, Split and MultiExec do what they say
    /// and show their state; every menu entry has its action.
    #[test]
    #[ignore = "needs a display"]
    fn toolbar_large_and_compact_and_window_buttons() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(500);

        // The title bar is the top row, the toolbar right below it.
        let root = window.toasts.child().expect("root");
        let title = root.first_child().expect("title bar");
        assert!(title.is::<gtk::WindowHandle>());
        let row = title.first_child().expect("row");
        assert!(row.first_child().as_ref() == Some(window.controls[0].upcast_ref()));
        assert!(row.last_child().as_ref() == Some(window.controls[1].upcast_ref()));
        assert!(title.next_sibling().as_ref() == Some(window.toolbar.widget().upcast_ref()));
        // GNOME puts close alone at the right, KDE Plasma with Breeze
        // minimize, maximize and close at the right, and the window icon at
        // the left, which Lotse leaves out: its title bar has its own.
        let settings = gtk::Settings::default().expect("settings");
        let before = settings.gtk_decoration_layout();
        let none: &[&str] = &[];
        for (layout, left, right) in [
            ("appmenu:close", none, &["close"][..]),
            (
                "icon:minimize,maximize,close",
                none,
                &["minimize", "maximize", "close"][..],
            ),
            // Windows: "menu" is the window icon as well (GitHub issue 26).
            (
                "menu:minimize,maximize,close",
                none,
                &["minimize", "maximize", "close"][..],
            ),
        ] {
            settings.set_gtk_decoration_layout(Some(layout));
            settle(200);
            assert_eq!(control_names(&window.controls[0]), left, "{layout}");
            assert_eq!(control_names(&window.controls[1]), right, "{layout}");
        }
        settings.set_gtk_decoration_layout(before.as_deref());

        let toolbar = &window.toolbar;
        let names = [
            "Session",
            "Tools",
            "View",
            "Split",
            "MultiExec",
            "Tunneling",
            "Settings",
            "Help",
        ];
        assert_eq!(toolbar.texts(), names);
        assert_eq!(toolbar.size(), ToolbarSize::Large);
        assert_eq!(toolbar.symbols(), [(32, true); 8]);
        let activate = |name: &str, value: Option<glib::Variant>| {
            let name = format!("win.{name}");
            WidgetExt::activate_action(&window.window, &name, value.as_ref()).expect("action");
        };
        activate("toolbar", Some("compact".to_variant()));
        settle(300);
        assert_eq!(toolbar.size(), ToolbarSize::Compact);
        assert_eq!(toolbar.symbols(), [(16, false); 8]);
        let file = glib::user_config_dir().join("lotse/settings.toml");
        wait_until("saved", || {
            std::fs::read_to_string(&file).is_ok_and(|t| t.contains("toolbar = \"compact\""))
        });
        activate("toolbar", Some("large".to_variant()));
        settle(300);
        assert_eq!(toolbar.symbols(), [(32, true); 8]);
        // Large buttons are all as wide and as high as each other.
        let sizes = toolbar.button_sizes();
        assert!(
            sizes[0].0 > 0 && sizes.iter().all(|s| *s == sizes[0]),
            "{sizes:?}"
        );
        wait_until("saved", || {
            std::fs::read_to_string(&file).is_ok_and(|t| t.contains("toolbar = \"large\""))
        });

        // The text grows with its size, which is saved (decision 382).
        let normal = toolbar.button_sizes()[0];
        activate("text-size", Some("150".to_variant()));
        settle(300);
        let larger = toolbar.button_sizes()[0];
        assert!(
            larger.0 > normal.0 && larger.1 > normal.1,
            "{normal:?} {larger:?}"
        );
        wait_until("saved", || {
            std::fs::read_to_string(&file).is_ok_and(|t| t.contains("text-size = 150\n"))
        });
        activate("text-size", Some("100".to_variant()));
        settle(300);
        assert_eq!(toolbar.button_sizes()[0], normal);

        // Every entry of the menus does something.
        for menu in toolbar::menus() {
            let mut stack = vec![menu.upcast::<gio::MenuModel>()];
            while let Some(model) = stack.pop() {
                for index in 0..model.n_items() {
                    let action = model.item_attribute_value(index, "action", None);
                    if let Some(action) = action.and_then(|v| v.str().map(ToOwned::to_owned)) {
                        let name = action.trim_start_matches("win.");
                        assert!(window.window.lookup_action(name).is_some(), "{action}");
                    }
                    for link in ["section", "submenu"] {
                        stack.extend(model.item_link(index, link));
                    }
                }
            }
        }

        // Session opens the dialog for a new session.
        let session = toolbar.widget().first_child().and_downcast::<gtk::Button>();
        session.expect("Session").emit_clicked();
        settle(200);
        let dialog = window.window.visible_dialog().expect("dialog");
        assert_eq!(dialog.title(), "New Session");
        dialog.close();
        settle(200);

        // Split shows two tabs and says so; pressed again, a pane more, up
        // to four; then one (GitHub issue 42).
        assert!(!toolbar.split.is_active());
        toolbar.split.emit_clicked();
        settle(200);
        assert!(window.split.orientation().is_some() && toolbar.split.is_active());
        assert_eq!(window.tabs.n_pages(), 2);
        toolbar.split.emit_clicked();
        toolbar.split.emit_clicked();
        settle(200);
        assert_eq!(window.split.members().len(), 4);
        assert!(toolbar.split.is_active());
        toolbar.split.emit_clicked();
        settle(200);
        assert!(window.split.orientation().is_none() && !toolbar.split.is_active());
        // The way chosen in the menu is the one the button turns on.
        activate("split", Some("vertical".to_variant()));
        settle(200);
        assert!(toolbar.split.is_active());
        activate("split", Some("none".to_variant()));
        settle(200);
        toolbar.split.emit_clicked();
        settle(200);
        assert_eq!(window.split.orientation(), Some(gtk::Orientation::Vertical));
        // A split that ends because its second tab is closed is no longer
        // shown as pressed.
        activate("split", Some("none".to_variant()));
        settle(200);
        toolbar.split.emit_clicked();
        settle(200);
        assert!(toolbar.split.is_active());
        let second = window.split.members()[1].clone();
        window.tabs.close_page(&second);
        settle(300);
        assert!(window.split.orientation().is_none() && !toolbar.split.is_active());
        window.open_local_terminal();
        settle(200);

        // MultiExec asks which terminals, is pressed while it runs, and stops.
        assert!(!toolbar.multi.is_active());
        toolbar.multi.emit_clicked();
        settle(200);
        let chooser = window.multi_chooser.borrow().upgrade().expect("chooser");
        assert!(!toolbar.multi.is_active());
        chooser.tick(0, true);
        chooser.tick(1, true);
        chooser.respond("start");
        settle(200);
        assert!(toolbar.multi.is_active());
        assert!(window.multi_band.shown().is_some());
        toolbar.multi.emit_clicked();
        settle(200);
        assert!(!toolbar.multi.is_active() && window.multi_band.shown().is_none());
        // MultiExec that ends because one of its terminals is gone as well.
        toolbar.multi.emit_clicked();
        settle(200);
        let chooser = window.multi_chooser.borrow().upgrade().expect("chooser");
        chooser.tick(0, true);
        chooser.tick(1, true);
        chooser.respond("start");
        settle(200);
        assert!(toolbar.multi.is_active());
        let last = window.tabs.selected_page().expect("page");
        window.tabs.close_page(&last);
        settle(300);
        assert!(!toolbar.multi.is_active() && window.multi_band.shown().is_none());

        // The sidebar entry of "View" follows the sidebar.
        let state = || {
            window
                .window
                .action_state("sidebar-shown")
                .and_then(|v| v.get::<bool>())
        };
        assert_eq!(state(), Some(true));
        activate("toggle-sidebar", None);
        assert!(!window.sidebar.is_visible());
        assert_eq!(state(), Some(false));
        activate("sidebar-shown", None);
        assert!(window.sidebar.is_visible());
        assert_eq!(state(), Some(true));
        // Whatever else hides it (fullscreen does it this way).
        window.sidebar.set_visible(false);
        assert_eq!(state(), Some(false));
        window.sidebar.set_visible(true);
        assert_eq!(state(), Some(true));

        // The rail and the quick-connect field can be hidden, and are stored
        // so (GitHub issues 19 and 21); Ctrl+Shift+L then goes to the field
        // of the start page.
        let shown = |name: &str| {
            window
                .window
                .action_state(name)
                .and_then(|v| v.get::<bool>())
        };
        assert!(window.side.rail.root.is_visible() && window.quick_bar.is_visible());
        assert_eq!(shown("show-rail"), Some(true));
        // 6 pixels above the first field and between the two, with or
        // without the quick-connect field (GitHub issue 32).
        let pane = window.sessions.widget();
        // From the top of the pane's border box; GTK counts from its
        // content box.
        let edge = pane.compute_bounds(pane).expect("bounds").y();
        let top = |widget: &gtk::Widget| {
            let bounds = widget.compute_bounds(pane).expect("bounds");
            (
                (bounds.y() - edge).round() as i32,
                bounds.height().round() as i32,
            )
        };
        let filter: gtk::Widget = window.sessions.filter_entry().clone().upcast();
        let quick: gtk::Widget = window.quick_entry.clone().upcast();
        let (quick_y, quick_height) = top(&quick);
        assert_eq!(quick_y, 6);
        assert_eq!(top(&filter).0, quick_y + quick_height + 6);
        activate("show-rail", None);
        activate("show-quick-connect", None);
        settle(400);
        assert!(!window.side.rail.root.is_visible() && !window.quick_bar.is_visible());
        assert_eq!(top(&filter).0, 6);
        assert_eq!(shown("show-rail"), Some(false));
        assert_eq!(shown("show-quick-connect"), Some(false));
        let stored = settings::load(&glib::user_config_dir()).expect("settings");
        assert!(!stored.show_rail && !stored.show_quick_connect);
        activate("quick-connect", None);
        settle(100);
        assert!(window.strip.home_shown());
        let field: gtk::Widget = window.home.entry().upcast();
        let focus = gtk::prelude::GtkWindowExt::focus(&window.window).expect("focus");
        assert!(focus == field || focus.is_ancestor(&field));
        activate("show-rail", None);
        activate("show-quick-connect", None);
        settle(400);
        assert!(window.side.rail.root.is_visible() && window.quick_bar.is_visible());
        let stored = settings::load(&glib::user_config_dir()).expect("settings");
        assert!(stored.show_rail && stored.show_quick_connect);

        // Help: the documentation first, with F1; no browser in the tests.
        let help = toolbar::menus().pop().expect("help menu");
        let first = help.item_attribute_value(0, "action", Some(glib::VariantTy::STRING));
        assert_eq!(
            first.and_then(|v| v.get::<String>()).as_deref(),
            Some("win.documentation")
        );
        // F1 is no shortcut of the application, which GTK would take
        // before a terminal or the image of RDP sees it, but one of the
        // window after them.
        let app = window.window.application().expect("app");
        assert!(app.accels_for_action("win.documentation").is_empty());
        let controllers = window.window.observe_controllers();
        let help: Vec<String> = (0..controllers.n_items())
            .filter_map(|i| {
                controllers
                    .item(i)
                    .and_downcast::<gtk::ShortcutController>()
            })
            .filter(|c| c.propagation_phase() == gtk::PropagationPhase::Bubble)
            .flat_map(|c| {
                (0..c.n_items())
                    .filter_map(|i| c.item(i).and_downcast::<gtk::Shortcut>())
                    .filter_map(|s| Some(format!("{} {}", s.trigger()?, s.action()?)))
                    .collect::<Vec<_>>()
            })
            .collect();
        let f1: Vec<&String> = help.iter().filter(|s| s.starts_with("F1 ")).collect();
        assert_eq!(f1, ["F1 action(win.documentation)"]);
        crate::help::tests::opened();
        activate("documentation", None);
        settle(300);
        let opened = crate::help::tests::opened();
        assert_eq!(opened.len(), 1, "{opened:?}");
        assert!(opened[0].ends_with("/index.html"), "{opened:?}");
        for (action, title) in [("shortcuts", "Settings"), ("about", "About")] {
            activate(action, None);
            settle(300);
            let shown = window.window.visible_dialog().expect(action);
            assert_eq!(shown.title(), title);
            if action == "shortcuts" {
                let text = format!("{:?}", texts_below(shown.upcast_ref()));
                assert!(text.contains("Hide or show the sidebar"), "{text}");
            } else {
                let about = shown.downcast::<adw::AboutDialog>().expect("about");
                assert_eq!(about.version(), env!("CARGO_PKG_VERSION"));
                assert_eq!(about.application_name(), "Lotse");
                about.close();
                continue;
            }
            shown.close();
            settle(200);
        }
        settle(200);
        window.window.close();
        settle(200);
    }

    /// After an update the window says once what is new, also coming from a
    /// version that noted none; not at a first start, not twice. Help has
    /// it as well (decision 389).
    #[test]
    #[ignore = "needs a display"]
    fn news_are_shown_once_after_an_update() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(500);
        let state = MainWindow::state_dir();
        let version = lotse_core::news::file(&state);
        // The test home has sessions: an update from a version that noted
        // none (a first start is a test of the core).
        let _ = std::fs::remove_file(&version);
        let title = || {
            window
                .window
                .visible_dialog()
                .map(|d| d.title().to_string())
        };
        assert!(lotse_core::news::used_before(&paths().config(), &state));
        window.show_news("1.7.0");
        wait_until("news", || title().is_some());
        assert_eq!(title().as_deref(), Some("What's New in Lotse 1.7.0"));
        let dialog = window.window.visible_dialog().expect("dialog");
        let texts = format!("{:?}", texts_below(dialog.upcast_ref()));
        assert!(texts.contains("F2 in the session tree"), "{texts}");
        dialog.force_close();
        settle(200);
        let noted = std::fs::read_to_string(&version).expect("version");
        assert!(noted.contains("last-version = \"1.7.0\""), "{noted}");
        // The same version again: nothing.
        window.show_news("1.7.0");
        settle(500);
        assert_eq!(title(), None);
        // The next version: its news only.
        window.show_news("1.8.0");
        wait_until("news", || title().is_some());
        assert_eq!(title().as_deref(), Some("What's New in Lotse 1.8.0"));
        let dialog = window.window.visible_dialog().expect("dialog");
        let texts = format!("{:?}", texts_below(dialog.upcast_ref()));
        assert!(texts.contains("Bookmark This Session"), "{texts}");
        assert!(texts.contains("Same session side by side"), "{texts}");
        assert!(!texts.contains("F2 in the session tree"), "{texts}");
        dialog.force_close();
        settle(200);
        // Switched off in the settings: the version is noted, nothing shown.
        window.change_settings(|s| s.whats_new = false);
        let file = paths().config().join("lotse/settings.toml");
        let saved = |text: &str| std::fs::read_to_string(&file).is_ok_and(|t| t.contains(text));
        wait_until("saved", || saved("whats-new = false"));
        window.show_news("1.8.1");
        wait_until("noted", || {
            std::fs::read_to_string(&version).is_ok_and(|t| t.contains("\"1.8.1\""))
        });
        settle(300);
        assert_eq!(title(), None);
        window.change_settings(|s| s.whats_new = true);
        wait_until("saved", || saved("whats-new = true"));
        // Under Help, at any time: the newest.
        WidgetExt::activate_action(&window.window, "win.whats-new", None).expect("action");
        settle(300);
        assert_eq!(title().as_deref(), Some("What's New in Lotse 1.11.0"));
        let dialog = window.window.visible_dialog().expect("dialog");
        let texts = format!("{:?}", texts_below(dialog.upcast_ref()));
        assert!(texts.contains("change between SSH and RDP"), "{texts}");
        dialog.force_close();
        settle(200);
        window.window.close();
        settle(200);
    }

    /// The settings window: a look sets three values at once, a row its own
    /// value, and the rows follow what changes elsewhere. Own colors are
    /// copied into a file of their own (decision 405).
    #[test]
    #[ignore = "needs a display"]
    fn the_settings_window_sets_and_shows_the_settings() {
        use crate::settings::{Accent, TEXT_SIZES};
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(500);
        // Ctrl+Comma, as the Settings button.
        let keys = app.accels_for_action("win.preferences");
        assert_eq!(
            keys.iter().map(|k| k.as_str()).collect::<Vec<_>>(),
            ["<Control>comma"]
        );
        WidgetExt::activate_action(&window.window, "win.preferences", None).expect("action");
        settle(300);
        let prefs = window.preferences.borrow().upgrade().expect("settings");
        assert!(window.window.visible_dialog().is_some());
        let rows = prefs.rows();
        assert_eq!(rows.pressed_presets(), ["lotse-dark"]);
        rows.preset("nord").set_active(true);
        settle(200);
        let current = || window.settings.borrow().clone();
        assert_eq!(
            (
                current().scheme,
                current().accent,
                current().terminal_colors
            ),
            (Scheme::Dark, Accent::Teal, TerminalColors::Nord)
        );
        assert_eq!(rows.pressed_presets(), ["nord"]);
        let at = |accent: Accent| {
            Accent::ALL
                .iter()
                .position(|a| *a == accent)
                .expect("accent")
        };
        assert_eq!(rows.accent().selected() as usize, at(Accent::Teal));
        let nord = rows
            .color_choices()
            .iter()
            .position(|c| *c == TerminalColors::Nord);
        assert_eq!(Some(rows.colors().selected() as usize), nord);
        // One value on its own: no look counts as chosen any more.
        rows.accent().set_selected(at(Accent::Red) as u32);
        settle(200);
        assert_eq!(current().accent, Accent::Red);
        assert!(rows.pressed_presets().is_empty());
        // What changes elsewhere shows in the rows.
        WidgetExt::activate_action(&window.window, "win.text-size", Some(&"125".to_variant()))
            .expect("action");
        settle(200);
        let large = TEXT_SIZES.iter().position(|s| *s == 125).expect("size");
        assert_eq!(rows.text_size().selected() as usize, large);
        window.change_settings(|s| s.whats_new = false);
        assert!(!rows.whats_new().is_active());
        rows.whats_new().set_active(true);
        assert!(current().whats_new);
        rows.close_ended_tabs().set_active(true);
        assert!(current().close_ended_tabs);
        rows.rdp_sign_out().set_active(true);
        assert!(current().rdp_sign_out);
        let file = paths().config().join("lotse/settings.toml");
        let saved = |text: &str| std::fs::read_to_string(&file).is_ok_and(|t| t.contains(text));
        wait_until("saved", || {
            saved("accent-color = \"red\"")
                && saved("terminal-colors = \"nord\"")
                && saved("close-ended-tabs = true")
                && saved("rdp-sign-out = true")
        });
        // A copy of the colors: a new file, opened; Refresh offers it.
        crate::toolbar::tests::OPENED_FILES.with_borrow_mut(Vec::clear);
        let themes = lotse_core::themes::folder(&paths().config());
        let copy = themes.join("nord-own.toml");
        let _ = std::fs::remove_file(&copy);
        let button = {
            let mut all = Vec::new();
            fn below(widget: &gtk::Widget, found: &mut Vec<gtk::Button>) {
                let mut child = widget.first_child();
                while let Some(inner) = child {
                    if let Some(button) = inner.downcast_ref::<gtk::Button>() {
                        found.push(button.clone());
                    }
                    below(&inner, found);
                    child = inner.next_sibling();
                }
            }
            below(prefs.dialog.upcast_ref(), &mut all);
            all.into_iter()
                .find(|b| b.label().is_some_and(|l| l.contains("Own File")))
                .expect("copy button")
        };
        button.emit_clicked();
        wait_until("opened", || {
            crate::toolbar::tests::OPENED_FILES.with_borrow(|opened| opened.contains(&copy))
        });
        WidgetExt::activate_action(&window.window, "win.reload-sessions", None).expect("action");
        let own = TerminalColors::Own("nord-own".into());
        wait_until("offered", || rows.color_choices().contains(&own));
        // Closed, it is gone; the window does not keep it.
        prefs.dialog.force_close();
        drop(prefs);
        settle(200);
        assert!(window.preferences.borrow().upgrade().is_none());
        std::fs::remove_file(&copy).expect("remove");
        window.change_settings(|s| *s = Settings::default());
        wait_until("saved", || saved("accent-color = \"lotse\""));
        window.window.close();
        settle(200);
    }

    /// Collects the buttons below `widget` that show no text: those without a
    /// tooltip as well, and the tooltips of the others. Window buttons are the
    /// desktop's own.
    fn buttons_without_text(
        widget: &gtk::Widget,
        silent: &mut Vec<String>,
        symbols: &mut Vec<String>,
    ) {
        fn has_text(widget: &gtk::Widget) -> bool {
            let own = widget.downcast_ref::<gtk::Label>();
            if own.is_some_and(|label| label.is_visible() && !label.label().trim().is_empty()) {
                return true;
            }
            let mut child = widget.first_child();
            while let Some(inner) = child {
                if has_text(&inner) {
                    return true;
                }
                child = inner.next_sibling();
            }
            false
        }
        if widget.is::<gtk::WindowControls>() {
            return;
        }
        let button = widget.is::<gtk::Button>() || widget.is::<gtk::ToggleButton>();
        if button && widget.is_visible() && !has_text(widget) {
            // The button inside a menu button shows the tooltip of that one.
            let menu = widget.parent().and_downcast::<gtk::MenuButton>();
            let tooltip = widget
                .tooltip_text()
                .or_else(|| menu.and_then(|menu| menu.tooltip_text()));
            match tooltip.filter(|text| !text.is_empty()) {
                Some(tooltip) => symbols.push(tooltip.into()),
                None => silent.push(format!("{:?}", widget.css_classes())),
            }
        }
        let mut child = widget.first_child();
        while let Some(inner) = child {
            buttons_without_text(&inner, silent, symbols);
            child = inner.next_sibling();
        }
    }

    fn wait_until(what: &str, done: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !done() {
            assert!(Instant::now() < end, "timed out: {what}");
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn alive(pid: i32) -> bool {
        // SAFETY: signal 0 only checks for existence.
        unsafe { libc::kill(pid, 0) == 0 }
    }

    /// The required crash test: a worker that dies from SIGSEGV ends its own
    /// tab with a message, and nothing else.
    #[test]
    #[ignore = "needs a display and the worker binary"]
    fn rdp_worker_crash_ends_one_tab_only() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        let first = window.open_rdp_test();
        let second = window.open_rdp_test();
        wait_until("frames", || second.frames() > 10);
        // The first tab's image arrives as well once it is shown.
        let pages = window.tabs.n_pages();
        assert_eq!(pages, 3);
        let (dying, staying) = (
            first.worker_pid().expect("pid"),
            second.worker_pid().expect("pid"),
        );

        // SAFETY: our own child, not reaped yet.
        unsafe { libc::kill(dying, libc::SIGSEGV) };
        wait_until("message", || first.message_text().is_some());
        let text = first.message_text().expect("text");
        assert!(text.contains("11"), "{text}");
        assert!(first.worker_pid().is_none());

        let frames = second.frames();
        wait_until("frames after the crash", || second.frames() > frames + 10);
        assert!(alive(staying));
        assert!(second.message_text().is_none());
        assert_eq!(window.tabs.n_pages(), 3);
        let running: Vec<bool> = window
            .open
            .borrow()
            .iter()
            .map(|s| s.running.get())
            .collect();
        assert_eq!(running, [true, false, true]);

        // Closing the tab ends the worker.
        let page = window.tabs.selected_page().expect("page");
        window.tabs.close_page(&page);
        wait_until("worker exit", || !alive(staying));
    }

    /// Animation, partial updates and new buffers after a size change.
    #[test]
    #[ignore = "needs a display and the worker binary"]
    fn rdp_test_pattern_runs_and_resizes() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        let tab = window.open_rdp_test();
        wait_until("frames", || tab.frames() > 20);
        let pid = tab.worker_pid().expect("pid");
        for (width, height) in [(900, 600), (1200, 800), (1000, 650)] {
            let before = tab.texture_size();
            window.window.set_default_size(width, height);
            wait_until("new size", || tab.texture_size() != before);
            let frames = tab.frames();
            wait_until("frames after resize", || tab.frames() > frames + 10);
        }
        // Dragging the window edge: many sizes in quick succession.
        for step in 0..120 {
            window.window.set_default_size(900 + step, 600 + step);
            settle(8);
        }
        let frames = tab.frames();
        wait_until("frames after dragging", || tab.frames() > frames + 10);
        assert_eq!(tab.message_text(), None);
        // Ending the session ends the worker.
        assert!(alive(pid));
        tab.close();
        wait_until("worker exit", || !alive(pid));
        window.window.close();
        settle(200);
    }

    fn find_row(widget: &gtk::Widget) -> Option<adw::PasswordEntryRow> {
        if let Some(row) = widget.downcast_ref::<adw::PasswordEntryRow>() {
            return Some(row.clone());
        }
        let mut child = widget.first_child();
        while let Some(c) = child {
            if let Some(found) = find_row(&c) {
                return Some(found);
            }
            child = c.next_sibling();
        }
        None
    }

    fn heading(tab: &RdpTab) -> String {
        let heading = tab.dialog().and_then(|d| d.heading());
        heading.unwrap_or_default()
    }

    fn respond(tab: &RdpTab, response: &str) {
        let dialog = tab.dialog().expect("dialog");
        assert!(dialog.is_response_enabled(response), "{response}");
        dialog.respond(response);
        settle(50);
    }

    fn type_password(tab: &RdpTab, password: &str) {
        wait_until("login dialog", || heading(tab) == "Log In");
        let dialog = tab.dialog().expect("dialog");
        let row = find_row(&dialog.extra_child().expect("rows")).expect("password row");
        row.set_text(password);
        assert!(dialog.is_response_enabled("login"));
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn terminal_tabs_copy_paste_and_end() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(300);
        let activate = |name: &str| {
            WidgetExt::activate_action(&window.window, name, None).expect("action");
        };
        let script = "printf 'ready\\n'; read -r line; printf 'got <%s>\\n' \"$line\"";
        let command = Command {
            env: Vec::new(),
            argv: ["sh", "-c", script].map(str::to_owned).to_vec(),
            title: "one".into(),
        };
        // A second tab, so that the first one is not just any.
        window.open_terminal(&command, Some("other".into()));
        let other = shown(&window.tabs.selected_page().expect("page"));
        window.open_terminal(&command, Some("one".into()));
        let page = window.tabs.selected_page().expect("page");
        settle(500);
        assert!(platform::select_text(&shown(&page)).contains("ready"));
        let clipboard = shown(&page).clipboard();
        clipboard.set_text("before");
        activate("win.copy");
        settle(200);
        let content = clipboard.content().expect("content");
        let value = content.value(glib::Type::STRING).expect("value");
        assert!(value.get::<String>().expect("text").contains("ready"));
        clipboard.set_text("pasted\n");
        activate("win.paste");
        settle(300);
        // A line break would run the line at once: the user is asked first.
        answer_paste(&window, "paste");
        settle(500);
        // An SSH tab stays after the end and says so; the other one lives on.
        let text = platform::select_text(&shown(&page));
        assert!(text.contains("got <pasted>"), "{text}");
        assert!(text.contains("Process ended. Close the tab"), "{text}");
        assert!(!platform::select_text(&other).contains("got"));
        assert_eq!(window.sessions.running_aliases(), ["other"]);
        let missing = Command {
            env: Vec::new(),
            argv: vec!["lotse-no-such-program".into()],
            title: "two".into(),
        };
        window.open_terminal(&missing, Some("two".into()));
        settle(500);
        let page = window.tabs.selected_page().expect("page");
        let text = platform::select_text(&shown(&page));
        assert!(text.contains("Could not start the process:"), "{text}");
        // A local tab closes with its process.
        let count = window.tabs.n_pages();
        let command = Command {
            env: Vec::new(),
            argv: ["sh", "-c", "sleep 0.3"].map(str::to_owned).to_vec(),
            title: "three".into(),
        };
        window.open_terminal(&command, None);
        assert_eq!(window.tabs.n_pages(), count + 1);
        settle(1000);
        assert_eq!(window.tabs.n_pages(), count);

        // With "close-ended-tabs" (GitHub issue 29) an SSH tab that ends
        // well closes; one that ends as ssh does after an error stays.
        activate("win.close-ended-tabs");
        assert!(window.settings.borrow().close_ended_tabs);
        let exits = |code: i32, alias: &str| {
            let command = Command {
                env: Vec::new(),
                argv: ["sh", "-c", &format!("sleep 0.3; exit {code}")]
                    .map(str::to_owned)
                    .to_vec(),
                title: alias.into(),
            };
            window.open_terminal(&command, Some(alias.into()));
            let count = window.tabs.n_pages();
            settle(1000);
            count - window.tabs.n_pages()
        };
        assert_eq!(exits(0, "good"), 1);
        assert_eq!(exits(1, "last-command"), 1);
        assert_eq!(exits(255, "failed"), 0);
        activate("win.close-ended-tabs");
        assert!(!window.settings.borrow().close_ended_tabs);
        assert_eq!(exits(0, "kept"), 0);
    }

    /// Answers the question before a paste of several lines.
    fn answer_paste(window: &MainWindow, response: &str) {
        let dialog = window.paste_question.upgrade().expect("question");
        dialog.emit_by_name::<()>("response", &[&response]);
        dialog.force_close();
        window.paste_question.set(None);
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn terminal_tabs_search_record_ask_and_come_back() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(300);
        let activate = |name: &str| {
            WidgetExt::activate_action(&window.window, name, None).expect("action");
        };
        let script = "printf 'ready\\n'; read -r line; printf 'got <%s>\\n' \"$line\"";
        let command = Command {
            env: Vec::new(),
            argv: ["sh", "-c", script].map(str::to_owned).to_vec(),
            title: "one".into(),
        };
        window.open_terminal(&command, Some("one".into()));
        let page = window.tabs.selected_page().expect("page");
        let text = || platform::text(&shown(&page));
        wait_until("start", || text().contains("ready"));
        let view = window.selected_view().expect("view");
        let term = window.selected_terminal().expect("terminal");
        assert!(!view.reconnect_offered() && !view.search_shown());
        assert_eq!(view.recording_note(), None);

        // One line is pasted as it is, without a question.
        let clipboard = shown(&page).clipboard();
        clipboard.set_text("abc");
        activate("win.paste");
        wait_until("paste", || text().contains("abc"));
        assert!(window.paste_question.upgrade().is_none());
        // Several lines only after the user agreed.
        clipboard.set_text("x\ny\nz");
        activate("win.paste");
        wait_until("question", || window.paste_question.upgrade().is_some());
        let question = window.paste_question.upgrade().expect("question");
        let heading = "Paste text with line breaks?";
        assert_eq!(question.heading().as_deref(), Some(heading));
        assert!(question.body().starts_with("Lines: 3. "));
        assert!(question.body().ends_with("x\ny\nz"), "{}", question.body());
        assert_eq!(question.default_response().as_deref(), Some("paste"));
        assert_eq!(question.close_response(), "cancel");
        // The keyboard starts on it.
        let on_paste = || {
            let focus = gtk::prelude::RootExt::focus(&window.window);
            let button = focus.and_downcast::<gtk::Button>();
            button.and_then(|button| button.label()).as_deref() == Some("_Paste")
        };
        wait_until("on paste", on_paste);
        answer_paste(&window, "cancel");
        settle(300);
        assert!(!text().contains("got"), "{}", text());
        // The keys of the terminal itself go the same way, with what is selected.
        shown(&page).primary_clipboard().set_text("p\nq");
        let shift = gtk::gdk::ModifierType::SHIFT_MASK;
        assert!(platform::press_key(
            &shown(&page),
            gtk::gdk::Key::Insert,
            shift
        ));
        wait_until("question", || window.paste_question.upgrade().is_some());
        let question = window.paste_question.upgrade().expect("question");
        assert!(question.body().starts_with("Lines: 2. "));
        answer_paste(&window, "cancel");
        settle(300);
        assert!(!text().contains("got"), "{}", text());
        // A long text is shown shortened, and what cannot be read as marks.
        let long: Vec<String> = (0..30).map(|i| format!("line {i}\x1b[2J\n")).collect();
        let long = long.concat();
        clipboard.set_text(&long);
        activate("win.paste");
        wait_until("question", || window.paste_question.upgrade().is_some());
        let question = window.paste_question.upgrade().expect("question");
        let body = question.body();
        assert!(body.starts_with("Lines: 30. "), "{body}");
        assert!(
            body.contains("line 7") && !body.contains("line 8"),
            "{body}"
        );
        assert!(body.ends_with('…') && !body.contains('\x1b'), "{body}");
        answer_paste(&window, "cancel");
        // A carriage return ends a line as well, and long lines are cut.
        clipboard.set_text(&format!("a\rb\r{}", "w".repeat(150)));
        activate("win.paste");
        wait_until("question", || window.paste_question.upgrade().is_some());
        let body = window.paste_question.upgrade().expect("question").body();
        assert!(body.starts_with("Lines: 3. "), "{body}");
        let cut = format!("\na\nb\n{}…", "w".repeat(100));
        assert!(body.ends_with(&cut), "{body}");
        answer_paste(&window, "cancel");

        // Recording: what is written from now on, not what was there.
        let home = std::path::PathBuf::from(std::env::var_os("HOME").expect("HOME"));
        let file = home.join("one.log");
        window.record_to(&view, file.clone());
        wait_until("recording", || view.is_recording());
        let note = view.recording_note().expect("note");
        assert!(note.starts_with("Recording the output to ") && note.ends_with("one.log"));
        assert_eq!(view.recording_file(), Some(file.clone()));
        let written = || std::fs::read_to_string(&file).unwrap_or_default();
        term.feed(b"\r\nfirst line\r\nsecond \x1b[1mline\x1b[0m\r\nopen");
        wait_until("lines", || written().contains("second line\n"));
        assert!(written().contains("first line\n") && !written().contains("open"));
        assert!(!written().contains("ready"), "{}", written());

        // Search: found or said that not, and Escape gives the terminal back.
        activate("win.find");
        assert!(view.search_shown());
        assert!(view.type_search("READY"));
        assert!(!view.type_search("nowhere"));
        assert!(view.type_search(""));
        view.hide_search();
        assert!(!view.search_shown());
        wait_until("focus", || platform::terminal_has_focus(&shown(&page)));

        // The answer ends the process: the tab offers to start it again.
        clipboard.set_text("x\n");
        activate("win.paste");
        wait_until("question", || window.paste_question.upgrade().is_some());
        answer_paste(&window, "paste");
        wait_until("end", || view.reconnect_offered());
        assert!(text().contains("got <abcx>"), "{}", text());
        assert!(window.sessions.running_aliases().is_empty());
        // The recording goes on to the end of the tab or until it is stopped.
        wait_until("shown", || text().contains("Process ended."));
        activate("win.record");
        assert!(!view.is_recording() && view.recording_note().is_none());
        wait_until("rest", || written().contains("Process ended."));
        assert!(written().contains("open") && written().contains("got <abcx>"));
        let mode = std::os::unix::fs::PermissionsExt::mode(
            &std::fs::metadata(&file).expect("meta").permissions(),
        );
        assert_eq!(mode & 0o777, 0o600);
        // A file that cannot be written is said.
        window.record_to(&view, home.clone());
        wait_until("message", || {
            let messages = window.messages.borrow();
            messages.iter().any(|m| m.contains("cannot be recorded"))
        });
        assert!(!view.is_recording());

        view.press_reconnect();
        wait_until("again", || text().matches("ready").count() == 2);
        assert!(!view.reconnect_offered());
        assert_eq!(window.sessions.running_aliases(), ["one"]);
        // And once more after the next end; a second press does nothing.
        clipboard.set_text("again");
        activate("win.paste");
        wait_until("paste", || text().contains("again"));
        term.paste_text("\n");
        wait_until("end", || view.reconnect_offered());
        assert!(text().contains("got <again>"), "{}", text());
        view.press_reconnect();
        view.press_reconnect();
        wait_until("again", || text().matches("ready").count() == 3);
        settle(300);
        assert_eq!(text().matches("ready").count(), 3);

        // Output in a tab that is not looked at marks its tab, until it is.
        assert!(!window.strip.has_activity(&page));
        window.open_terminal(&command, Some("two".into()));
        let second = window.tabs.selected_page().expect("page");
        settle(500);
        assert!(!window.strip.has_activity(&page) && !window.strip.has_activity(&second));
        term.feed(b"news\r\n");
        wait_until("mark", || window.strip.has_activity(&page));
        assert!(!window.strip.has_activity(&second));
        window.tabs.set_selected_page(&page);
        wait_until("seen", || !window.strip.has_activity(&page));

        // Colors and font apply to open terminals at once and are stored.
        let color = |text: &str| gtk::gdk::RGBA::parse(text).ok();
        let background = || Some(platform::background(&shown(&page)));
        assert_eq!(background(), color("#0f1115"));
        gio::prelude::ActionGroupExt::activate_action(&window.window, "terminal-settings", None);
        let dialog = window.preferences.borrow().upgrade().expect("settings");
        assert_eq!(
            dialog.dialog.visible_page_name().as_deref(),
            Some(preferences::TERMINAL)
        );
        let rows = dialog.rows();
        let solarized = rows
            .color_choices()
            .iter()
            .position(|c| *c == settings::TerminalColors::SolarizedLight)
            .expect("solarized");
        rows.colors().set_selected(solarized as u32);
        assert_eq!(background(), color("#fdf6e3"));
        rows.font()
            .set_font_desc(&gtk::pango::FontDescription::from_string("Monospace 15"));
        let font = platform::font(&shown(&page));
        assert_eq!(font.as_deref(), Some("Monospace 15"));
        let stored = || std::fs::read_to_string(home.join(".config/lotse/settings.toml"));
        wait_until("stored", || {
            stored().is_ok_and(|text| {
                text.contains("terminal-colors = \"solarized-light\"")
                    && text.contains("terminal-font = \"Monospace 15\"")
            })
        });
        // A new terminal looks the same.
        window.open_terminal(&command, Some("three".into()));
        let third = window.tabs.selected_page().expect("page");
        assert_eq!(Some(platform::background(&shown(&third))), color("#fdf6e3"));
        assert_eq!(
            platform::font(&shown(&third)).as_deref(),
            Some("Monospace 15")
        );
        dialog.dialog.force_close();
        // Closing a tab ends its recording.
        let view = window.selected_view().expect("view");
        let file = home.join("three.log");
        window.record_to(&view, file.clone());
        wait_until("recording", || view.is_recording());
        window
            .selected_terminal()
            .expect("terminal")
            .feed(b" last words");
        wait_until("shown", || {
            platform::text(&shown(&third)).contains("last words")
        });
        drop(view);
        window.tabs.close_page(&third);
        wait_until("written", || {
            std::fs::read_to_string(&file).is_ok_and(|text| text.contains("last words"))
        });
        // The end of the window waits for the last lines of a recording.
        let view = window.selected_view().expect("view");
        let file = home.join("end.log");
        window.record_to(&view, file.clone());
        wait_until("recording", || view.is_recording());
        let term = window.selected_terminal().expect("terminal");
        term.feed(b"\r\nfarewell");
        let page = window.tabs.selected_page().expect("page");
        wait_until("shown", || {
            platform::text(&shown(&page)).contains("farewell")
        });
        window.tear_down();
        assert!(!view.is_recording());
        wait_until("written", || {
            std::fs::read_to_string(&file).is_ok_and(|text| text.ends_with("farewell\n"))
        });
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn multi_exec_sends_to_the_chosen_terminals_only() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(300);
        let activate = |name: &str| {
            WidgetExt::activate_action(&window.window, name, None).expect("action");
        };
        // With the local terminal of the start alone there is nothing to choose.
        assert!(window.choose_multi().is_none());
        assert!(
            window
                .messages
                .borrow()
                .iter()
                .any(|m| m.contains("two terminal tabs"))
        );
        let script =
            "printf 'ready\\n'; while read -r line; do printf 'got <%s>\\n' \"$line\"; done";
        let open = |title: &str| {
            let command = Command {
                env: Vec::new(),
                argv: ["sh", "-c", script].map(str::to_owned).to_vec(),
                title: title.into(),
            };
            window.open_terminal(&command, Some(title.into()));
            let page = window.tabs.selected_page().expect("page");
            wait_until("start", || platform::text(&shown(&page)).contains("ready"));
            page
        };
        let (a, b, c) = (open("a"), open("b"), open("c"));
        // The content of a tab, in its tab or in the tiles of MultiExec.
        let shown = |page: &adw::TabPage| window.split.content(page).expect("content");
        let text = |page: &adw::TabPage| platform::text(&shown(page));
        let view = |page: &adw::TabPage| {
            let open = window.open.borrow();
            let session = open.iter().find(|s| s.page == *page).expect("session");
            session.view.clone().expect("view")
        };
        let term = |page: &adw::TabPage| {
            let open = window.open.borrow();
            let session = open.iter().find(|s| s.page == *page).expect("session");
            session.terminal.clone().expect("terminal")
        };
        let marked = |page: &adw::TabPage| {
            let (tab, bar) = (window.strip.is_multi(page), view(page).is_multi());
            assert_eq!(tab, bar);
            tab
        };
        assert_eq!(window.multi_band.shown(), None);

        // Typing goes to one terminal as long as nothing was turned on.
        platform::type_text(&shown(&a), "alone\n");
        wait_until("alone", || text(&a).contains("got <alone>"));
        settle(200);
        assert!(!text(&b).contains("alone") && !text(&c).contains("alone"));

        // The dialog lists the terminals, none ticked, and wants two.
        activate("win.multi-exec");
        let chooser = window.multi_chooser.borrow().upgrade().expect("chooser");
        assert_eq!(chooser.names(), ["Local", "a", "b", "c"]);
        // The "?" at the top right, as in the tunnels (GitHub issue 23).
        assert!(chooser.has_help_button());
        assert!(!chooser.can_start());
        assert_eq!(chooser.default_response().as_deref(), Some("cancel"));
        assert_eq!(chooser.all_shown(), (false, false));
        chooser.tick(1, true);
        assert!(!chooser.can_start());
        assert_eq!(chooser.all_shown(), (false, true));
        chooser.tick(2, true);
        assert!(chooser.can_start());
        // All open terminals at once, and none again (GitHub issue 47).
        chooser.tick_all(true);
        assert!(chooser.can_start() && chooser.all_shown() == (true, false));
        chooser.tick(0, false);
        assert_eq!(chooser.all_shown(), (false, true));
        chooser.tick(0, true);
        assert_eq!(chooser.all_shown(), (true, false));
        chooser.tick_all(false);
        assert!(!chooser.can_start() && chooser.all_shown() == (false, false));
        chooser.respond("cancel");
        assert_eq!(window.multi_band.shown(), None);
        assert!(!marked(&a) && !marked(&b));
        let chooser = window.choose_multi().expect("chooser");
        chooser.tick(1, true);
        chooser.tick(2, true);
        chooser.respond("start");
        let band = window.multi_band.shown().expect("band");
        assert!(
            band.contains("these 2 terminals") && band.ends_with(": a, b"),
            "{band}"
        );
        assert!(marked(&a) && marked(&b) && !marked(&c));
        // Both at once in tiles (GitHub issue 25); another tab shows alone,
        // and one of the two brings the tiles back.
        settle(200);
        assert!(window.split.is_tiled());
        let showing = || window.split.root().visible_child_name().map(String::from);
        assert_eq!(showing().as_deref(), Some("tiles"));
        let tiles = window.split.root().child_by_name("tiles").expect("tiles");
        for page in [&a, &b] {
            let content = window.split.content(page).expect("content");
            assert!(content.is_ancestor(&tiles));
        }
        window.tabs.set_selected_page(&c);
        settle(100);
        assert_eq!(showing().as_deref(), Some("panes"));
        window.tabs.set_selected_page(&b);
        settle(100);
        assert_eq!(showing().as_deref(), Some("tiles"));
        // No button for one tab at a time any more (GitHub issue 47): a
        // split ends the tiles, and its end brings them back.
        let value = "vertical".to_variant();
        WidgetExt::activate_action(&window.window, "win.split", Some(&value)).expect("action");
        settle(200);
        assert!(!window.split.is_tiled());
        assert_eq!(showing().as_deref(), Some("panes"));
        // Each content is back in its own tab.
        assert!(platform::text(&self::shown(&a)).contains("ready"));
        assert!(marked(&a) && marked(&b));
        let value = "none".to_variant();
        WidgetExt::activate_action(&window.window, "win.split", Some(&value)).expect("action");
        settle(200);
        assert!(window.split.is_tiled());
        // The dialog shows what is on.
        let chooser = window.choose_multi().expect("chooser");
        assert!(chooser.can_start());
        chooser.respond("cancel");
        assert!(marked(&a) && marked(&b));

        // What is typed in one of the two reaches both, and only them.
        platform::type_text(&shown(&a), "both\n");
        wait_until("both", || {
            text(&a).contains("got <both>") && text(&b).contains("got <both>")
        });
        platform::type_text(&shown(&b), "back\n");
        wait_until("back", || {
            text(&a).contains("got <back>") && text(&b).contains("got <back>")
        });
        // Once each: what is passed on is not passed on again.
        settle(300);
        assert_eq!(text(&a).matches("got <both>").count(), 1);
        assert_eq!(text(&b).matches("got <back>").count(), 1);
        assert!(!text(&c).contains("got"), "{}", text(&c));
        // "Only Here" in the band: for a while only to the terminal typed
        // in, without the orange edges; MultiExec stays on (GitHub issue 47).
        window.multi_band.press_alone();
        settle(100);
        let band = window.multi_band.shown().expect("band");
        assert!(band.starts_with("MultiExec is paused"), "{band}");
        assert!(!marked(&a) && !marked(&b));
        platform::type_text(&shown(&a), "solo\n");
        wait_until("solo", || text(&a).contains("got <solo>"));
        settle(300);
        assert!(!text(&b).contains("solo"), "{}", text(&b));
        assert!(window.split.is_tiled());
        window.multi_band.press_alone();
        settle(100);
        assert!(
            window
                .multi_band
                .shown()
                .expect("band")
                .starts_with("MultiExec is on")
        );
        assert!(marked(&a) && marked(&b));
        platform::type_text(&shown(&b), "again\n");
        wait_until("again", || {
            text(&a).contains("got <again>") && text(&b).contains("got <again>")
        });
        // Typing in a terminal that does not take part stays there.
        platform::type_text(&shown(&c), "apart\n");
        wait_until("apart", || text(&c).contains("got <apart>"));
        settle(200);
        assert!(!text(&a).contains("apart") && !text(&b).contains("apart"));
        // Text that an input method hands over after the key press (a dead
        // key and its letter) is typed as well, in the terminal that has the
        // keyboard only.
        window.tabs.set_selected_page(&a);
        term(&a).grab_focus();
        wait_until("focus", || platform::terminal_has_focus(&shown(&a)));
        platform::compose_text(&shown(&a), "^é");
        platform::type_text(&shown(&a), "\n");
        wait_until("composed", || text(&b).contains("got <^é>"));
        platform::compose_text(&shown(&b), "unfocused");
        settle(200);
        assert!(!text(&a).contains("unfocused"), "{}", text(&a));
        platform::type_text(&shown(&b), "\n");
        wait_until("line", || text(&b).contains("got <unfocused>"));
        // What is passed on to the terminal with the keyboard does not come
        // back as if it were typed there.
        platform::type_text(&shown(&b), "ping");
        settle(200);
        platform::type_text(&shown(&b), "\n");
        wait_until("ping", || text(&a).contains("ping>"));
        assert!(text(&a).contains("got <ping>") && text(&b).contains("got <ping>"));
        // What a terminal answers a program by itself is not typed.
        term(&a).feed(b"\x1b[6n");
        term(&a).send(b"sent\n");
        wait_until("sent", || text(&a).contains("got <"));
        wait_until("sent", || text(&a).contains("sent>"));
        settle(200);
        assert!(
            !text(&b).contains("sent") && !text(&b).contains(";1R"),
            "{}",
            text(&b)
        );

        // A paste goes to both as well, each as a paste of its own.
        window.tabs.set_selected_page(&a);
        let clipboard = shown(&a).clipboard();
        clipboard.set_text("pasted");
        activate("win.paste");
        wait_until("pasted", || {
            text(&a).contains("pasted") && text(&b).contains("pasted")
        });
        platform::type_text(&shown(&a), "\n");
        wait_until("line", || text(&b).contains("got <pasted>"));
        assert_eq!(text(&a).matches("got <pasted>").count(), 1);
        // Also a paste that comes with a key press is one paste for each.
        platform::press_key(
            &shown(&a),
            gtk::gdk::Key::v,
            gtk::gdk::ModifierType::empty(),
        );
        window.paste_text(&term(&a), "guard");
        settle(200);
        platform::type_text(&shown(&a), "\n");
        wait_until("guard", || text(&b).contains("guard>"));
        assert!(text(&b).contains("got <guard>"), "{}", text(&b));
        // Several lines: the question says to how many.
        clipboard.set_text("one\ntwo\n");
        activate("win.paste");
        wait_until("question", || window.paste_question.upgrade().is_some());
        let body = window.paste_question.upgrade().expect("question").body();
        assert!(
            body.starts_with("MultiExec is on: the text goes to 2 terminals. Lines: 2."),
            "{body}"
        );
        answer_paste(&window, "paste");
        wait_until("lines", || {
            text(&a).contains("got <two>") && text(&b).contains("got <two>")
        });
        assert!(!text(&c).contains("two"));
        // In a terminal that does not take part, a paste is its own.
        window.tabs.set_selected_page(&c);
        clipboard.set_text("single");
        activate("win.paste");
        wait_until("single", || text(&c).contains("single"));
        settle(200);
        assert!(!text(&a).contains("single") && !text(&b).contains("single"));

        // "Stop" ends it: band and marks go, typing is alone again.
        window.multi_band.press_stop();
        assert_eq!(window.multi_band.shown(), None);
        assert!(!marked(&a) && !marked(&b) && window.multi.borrow().is_empty());
        platform::type_text(&shown(&a), "after\n");
        wait_until("after", || text(&a).contains("got <after>"));
        settle(200);
        assert!(!text(&b).contains("after"));

        // On again with all three; closing one of them turns it off for all.
        window.start_multi(vec![a.clone(), b.clone(), c.clone()]);
        let band = window.multi_band.shown().expect("band");
        assert!(
            band.contains("these 3 terminals") && band.ends_with(": a, b, c"),
            "{band}"
        );
        // A tab that opens later does not take part.
        let d = open("d");
        assert!(!marked(&d));
        platform::type_text(&shown(&d), "late\n");
        wait_until("late", || text(&d).contains("got <late>"));
        settle(200);
        assert!(!text(&a).contains("late"));
        window.tabs.close_page(&d);
        settle(200);
        assert!(window.multi_band.shown().is_some() && marked(&a));
        window.tabs.close_page(&b);
        wait_until("off", || window.multi_band.shown().is_none());
        assert!(!marked(&a) && !marked(&c) && window.multi.borrow().is_empty());
        platform::type_text(&shown(&a), "end\n");
        wait_until("end", || text(&a).contains("got <end>"));
        settle(200);
        assert!(!text(&c).contains("end"));
        // A session that ends in a tab that stays turns it off as well:
        // nobody types blind, and a password for a new session is not for
        // the others.
        window.start_multi(vec![a.clone(), c.clone()]);
        assert!(marked(&a) && marked(&c));
        // Twice: the first one only hands over the line that was begun.
        term(&c).send(b"\x04\x04");
        wait_until("ended", || view(&c).reconnect_offered());
        assert!(window.multi_band.shown().is_none() && !marked(&a) && !marked(&c));
        assert!(
            window
                .messages
                .borrow()
                .iter()
                .any(|m| m.contains("MultiExec was stopped"))
        );
        // A terminal whose session has ended is not offered and cannot take
        // part.
        let chooser = window.choose_multi().expect("chooser");
        assert_eq!(chooser.names(), ["Local", "a"]);
        chooser.respond("cancel");
        window.start_multi(vec![a.clone(), c.clone()]);
        assert!(window.multi_band.shown().is_none() && !marked(&a));
        view(&c).press_reconnect();
        wait_until("again", || text(&c).matches("ready").count() == 2);
        assert!(window.multi_band.shown().is_none());
        platform::type_text(&shown(&c), "secret\n");
        wait_until("secret", || text(&c).contains("got <secret>"));
        settle(200);
        assert!(!text(&a).contains("secret"));
        // One terminal, or tabs that are gone, are no MultiExec; and nothing
        // of it is in the settings.
        window.start_multi(vec![a.clone(), b]);
        assert_eq!(window.multi_band.shown(), None);
        window.start_multi(vec![a.clone(), c.clone()]);
        assert!(window.multi_band.shown().is_some());
        let home = std::path::PathBuf::from(std::env::var_os("HOME").expect("HOME"));
        let stored = std::fs::read_to_string(home.join(".config/lotse/settings.toml"));
        assert!(!stored.unwrap_or_default().to_lowercase().contains("multi"));
        // The end of the window ends it.
        window.tear_down();
        assert!(window.multi.borrow().is_empty() && window.multi_band.shown().is_none());
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn processes_end_with_their_tab_or_window() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(300);
        let dir = std::path::PathBuf::from(std::env::var_os("HOME").expect("HOME"));
        let open = |name: &str, alias: Option<&str>| {
            let file = dir.join(name);
            let script = format!("echo $$ > {name}.new; mv {name}.new {name}; exec sleep 60");
            let command = Command {
                env: Vec::new(),
                argv: vec!["sh".into(), "-c".into(), script],
                title: name.into(),
            };
            window.open_terminal(&command, alias.map(str::to_owned));
            wait_for("start", || file.exists());
            let pid = std::fs::read_to_string(&file).expect("pid");
            pid.trim().parse::<libc::pid_t>().expect("number")
        };
        // A zombie has ended, only nobody has asked for its status.
        let alive = |pid: libc::pid_t| {
            let status = std::fs::read_to_string(format!("/proc/{pid}/status"));
            status.is_ok_and(|s| !s.contains("State:\tZ"))
        };
        let (ssh, local, kept) = (
            open("ssh-pid", Some("one")),
            open("local-pid", None),
            open("kept-pid", Some("two")),
        );
        let pages: Vec<_> = (0..window.tabs.n_pages())
            .map(|i| window.tabs.nth_page(i))
            .collect();
        let titled = |title: &str| pages.iter().find(|p| p.title() == title).expect("page");
        assert!(alive(ssh) && alive(local) && alive(kept));
        window.tabs.close_page(titled("ssh-pid"));
        window.tabs.close_page(titled("local-pid"));
        drop(pages);
        wait_for("tabs", || !alive(ssh) && !alive(local));
        assert!(alive(kept));
        window.window.close();
        drop(window);
        wait_for("window", || !alive(kept));
    }

    /// Children of this process with their state, such as 'Z' for a zombie.
    fn children() -> Vec<(u32, char)> {
        let me = std::process::id();
        let entries = std::fs::read_dir("/proc").expect("proc").flatten();
        let child = |entry: std::fs::DirEntry| {
            let stat = std::fs::read_to_string(entry.path().join("stat")).ok()?;
            // The name in parentheses may hold anything.
            let (head, tail) = stat.rsplit_once(')')?;
            let mut fields = tail.split_whitespace();
            let state = fields.next()?.chars().next()?;
            (fields.next()?.parse() == Ok(me)).then_some(())?;
            Some((head.split(' ').next()?.parse().ok()?, state))
        };
        entries.filter_map(child).collect()
    }

    /// Control sockets of masters that answer, or of any kind with `dead`.
    fn control_sockets(dead: bool) -> Vec<std::path::PathBuf> {
        let dir = glib::user_runtime_dir().join("lotse");
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let alive = |path: &std::path::Path| {
            let option = format!("ControlPath={}", path.display());
            std::process::Command::new("/usr/bin/ssh")
                .args(["-F", "none", "-o", &option, "-O", "check", "x"])
                .output()
                .is_ok_and(|out| out.status.success())
        };
        let paths = entries.flatten().map(|e| e.path());
        paths
            .filter(|p| p.file_name().is_some_and(|n| n != "lock" && n != "keep"))
            .filter(|p| dead || alive(p))
            .collect()
    }

    /// The processes of all masters that answer.
    fn master_pids() -> Vec<u32> {
        let pid = |path: std::path::PathBuf| {
            let option = format!("ControlPath={}", path.display());
            let out = std::process::Command::new("/usr/bin/ssh")
                .args(["-F", "none", "-o", &option, "-O", "check", "x"])
                .output()
                .ok()?;
            let text = String::from_utf8_lossy(&out.stderr).into_owned();
            text.split_once("pid=")?.1.split_once(')')?.0.parse().ok()
        };
        control_sockets(false).into_iter().filter_map(pid).collect()
    }

    /// A socket that is gone proves nothing: a master that was only told to take no
    /// new sessions removes it as well.
    fn running(pids: &[u32]) -> bool {
        pids.iter()
            .any(|pid| std::path::Path::new(&format!("/proc/{pid}")).exists())
    }

    /// A gateway of these stations.
    fn way(stations: &[&str]) -> Gateway {
        let stations = stations.iter().map(|s| (*s).to_owned()).collect();
        Gateway::new(stations).expect("stations").expect("some")
    }

    /// Runs the application with the real ssh, against the server that the script
    /// started on 127.0.0.1. `script` gets the window once it is there.
    fn run_with_ssh(script: impl Fn(Rc<MainWindow>) + 'static) {
        assert!(std::env::var_os("LOTSE_TEST_SSHD").is_some());
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.connect_startup(startup);
        app.connect_activate(move |app| {
            let window = MainWindow::new(app);
            window.present();
            script(window);
        });
        app.run_with_args::<&str>(&[]);
    }

    async fn until(what: &str, done: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < end, "timeout: {what}");
            glib::timeout_future(Duration::from_millis(50)).await;
        }
    }

    fn close_tab(window: &MainWindow, page: &adw::TabPage) {
        window.tabs.close_page(page);
    }

    /// Opens a tab and waits until the server has answered and its master is known.
    async fn open_shared(window: &Rc<MainWindow>, alias: &str) -> adw::TabPage {
        let count = window.tabs.n_pages();
        window.open_ssh(&Target::alias(alias));
        until("tab", || window.tabs.n_pages() > count).await;
        let page = window.tabs.selected_page().expect("page");
        until("login", || {
            platform::select_text(&shown(&page)).contains("ready")
        })
        .await;
        until("path", ssh_masters::tests::is_known).await;
        // ssh starts after the notice; its connection is confirmed by the
        // next check, at most a quarter second after the shell is there.
        until("up", || {
            window
                .open
                .borrow()
                .iter()
                .any(|s| s.page == page && s.connected.get() == Some(true))
        })
        .await;
        page
    }

    #[test]
    fn the_server_load_is_shown_as_the_session_and_settings_say() {
        let (off, on) = (
            Settings::default(),
            Settings {
                server_load: true,
                ..Settings::default()
            },
        );
        let own = |load| Extras {
            server_load: load,
            ..Extras::default()
        };
        // Off by default; the settings switch it on for SSH tabs only.
        assert!(!load_wanted(Kind::Ssh, &own(None), &off));
        assert!(load_wanted(Kind::Ssh, &own(None), &on));
        for kind in [Kind::Local, Kind::Sftp, Kind::Rdp, Kind::Ftp, Kind::Telnet] {
            assert!(!load_wanted(kind, &own(Some(true)), &on), "{kind:?}");
        }
        // A session says otherwise.
        assert!(load_wanted(Kind::Ssh, &own(Some(true)), &off));
        assert!(!load_wanted(Kind::Ssh, &own(Some(false)), &on));
        // Answers: a failed one (also an empty one, see `ask_load`) is asked
        // again, later each time; one with nothing understood marks the
        // server.
        let mut state = LoadState {
            asking: true,
            ..LoadState::default()
        };
        state.take(None);
        assert!(!state.asking && !state.unavailable && state.load.is_none());
        assert_eq!(state.wait(), LOAD_INTERVAL * 2);
        for _ in 0..10 {
            state.take(None);
        }
        assert_eq!(state.wait(), LOAD_INTERVAL * 16);
        state.take(Some(
            "cpu  100 0 50 800 50 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 250 kB\n",
        ));
        let load = state.load.expect("load");
        assert_eq!((load.cpu, load.memory), (None, Some(75)));
        state.take(Some(
            "cpu  200 0 100 1600 100 0 0 0\nMemTotal: 1000 kB\nMemAvailable: 500 kB\n",
        ));
        let load = state.load.expect("load");
        assert_eq!((load.cpu, load.memory), (Some(15), Some(50)));
        assert!(state.fresh());
        assert_eq!(state.wait(), LOAD_INTERVAL);
        state.take(Some("sh: head: not found\n"));
        assert!(state.unavailable);
    }

    /// Run with: scripts/ui-test.sh. Step 41: the load of the server, off by
    /// default, read over the shared connection once switched on.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_status_bar_shows_the_server_load_when_switched_on() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let _page = open_shared(&window, "shell").await;
                let shown = || -> Vec<String> {
                    window
                        .status_load
                        .iter()
                        .filter(|label| label.is_visible())
                        .map(|label| label.label().to_string())
                        .collect()
                };
                // Off by default: nothing asked, nothing shown.
                assert!(!window.settings.borrow().server_load);
                for _ in 0..7 {
                    glib::timeout_future(Duration::from_millis(1000)).await;
                    assert!(shown().is_empty(), "{:?}", shown());
                }
                assert!(
                    window
                        .selected_session()
                        .expect("tab")
                        .load
                        .borrow()
                        .asked
                        .is_none()
                );
                WidgetExt::activate_action(&window.window, "win.server-load", None)
                    .expect("action");
                assert!(window.settings.borrow().server_load);
                // The first answer: memory and disk; the second: also CPU
                // and network, which are counted between two.
                until("first", || shown().len() == 2).await;
                let first = shown();
                assert!(
                    first[0].starts_with("Memory ") && first[0].ends_with(" %"),
                    "{first:?}"
                );
                assert!(
                    first[1].starts_with("Disk / ") && first[1].ends_with(" %"),
                    "{first:?}"
                );
                until("second", || shown().len() == 4).await;
                let all = shown();
                assert!(
                    all[0].starts_with("CPU ") && all[0].ends_with(" %"),
                    "{all:?}"
                );
                assert!(
                    all[2].starts_with("Network ") && all[2].ends_with("B/s"),
                    "{all:?}"
                );
                for label in &window.status_load {
                    assert!(label.parent().expect("field").has_css_class("status-field"));
                }
                // Over the shared connection: still one login.
                let dir = std::env::var("LOTSE_TEST_SSHD").expect("server");
                let log = std::fs::read_to_string(dir + "/log").expect("log");
                assert_eq!(log.matches("Accepted ").count(), 1, "{log}");
                // Switched off: gone at once.
                WidgetExt::activate_action(&window.window, "win.server-load", None)
                    .expect("action");
                assert!(shown().is_empty());
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. GitHub issue 42: the same SSH session
    /// beside itself goes over the shared connection, without a new login.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_the_same_session_opens_beside_itself() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let one = open_shared(&window, "shell").await;
                let count = window.tabs.n_pages();
                let value = "horizontal".to_variant();
                WidgetExt::activate_action(&window.window, "win.split-same", Some(&value))
                    .expect("action");
                until("second tab", || window.tabs.n_pages() > count).await;
                let two = window.split.members()[1].clone();
                assert_ne!(two, one);
                assert_eq!(window.tabs.selected_page().as_ref(), Some(&one));
                let content = window.split.content(&two).expect("content");
                until("login", || {
                    platform::select_text(&content).contains("ready")
                })
                .await;
                until("up", || {
                    window
                        .open
                        .borrow()
                        .iter()
                        .any(|s| s.page == two && s.connected.get() == Some(true))
                })
                .await;
                // The same session: SSH, the same alias.
                let of = |page: &adw::TabPage| {
                    let open = window.open.borrow();
                    let session = open.iter().find(|s| s.page == *page).expect("session");
                    (session.kind, session.alias.clone())
                };
                assert_eq!(of(&one), (Kind::Ssh, Some("shell".to_owned())));
                assert_eq!(of(&two), of(&one));
                // Over the shared connection: still one login.
                let dir = std::env::var("LOTSE_TEST_SSHD").expect("server");
                let log = std::fs::read_to_string(dir + "/log").expect("log");
                assert_eq!(log.matches("Accepted ").count(), 1, "{log}");
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. Step 41: before ssh starts, an SSH tab
    /// shows where it goes, framed with "#"; the setting switches it off.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_connection_notice_comes_first() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let page = open_shared(&window, "shell").await;
                let text = platform::select_text(&shown(&page));
                let start = text.trim_start();
                assert!(start.starts_with("####"), "{text}");
                let notice = text.find("# Lotse: SSH connection").expect("notice");
                assert!(notice < text.find("ready").expect("ready"), "{text}");
                for part in [
                    "Target:            127.0.0.1:3391",
                    "File browser:      on, over the shared connection",
                    "Shared connection: used",
                    "Jump hosts:        none set",
                ] {
                    assert!(text.contains(part), "{part}: {text}");
                }
                let user = glib::user_name().to_string_lossy().into_owned();
                assert!(
                    text.contains(&format!("User:              {user}")),
                    "{text}"
                );
                // Switched off: the next tab starts without it.
                WidgetExt::activate_action(&window.window, "win.connection-notice", None)
                    .expect("action");
                assert!(!window.settings.borrow().connection_notice);
                let again = open_shared(&window, "shell").await;
                let text = platform::select_text(&shown(&again));
                assert!(!text.contains("Lotse: SSH connection"), "{text}");
                assert!(!text.contains("####"), "{text}");
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. Step 39: the rail. The tab Sftp is
    /// there only while the selected tab is a connected SSH session (not on
    /// the start page, a local tab or an RDP tab, and never greyed out); it
    /// appears and is chosen when the connection stands; the double arrow
    /// collapses and expands the sidebar; the quick-connect field sits above
    /// the tree; the tab Tools lists tools that exist.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_sftp_tab_only_for_connected_ssh() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let there = || window.side.sftp.is_visible();
                // The quick-connect field is above the tree, in the sidebar.
                assert!(window.quick_entry.is_ancestor(&window.side.stack));
                assert!(!there() && window.side.sessions.is_active());
                let page = open_shared(&window, "reports").await;
                until("files by themselves", || window.shows_sftp()).await;
                assert!(there() && window.side.sftp.is_active());
                assert!(window.side.sftp.is_sensitive());
                assert!(!window.side.sessions.is_active() && !window.side.tools.is_active());
                // The start page has no files.
                window.strip.show_home(true);
                assert!(!there() && !window.shows_sftp());
                assert!(window.side.sessions.is_active());
                window.strip.show_home(false);
                until("back", || window.shows_sftp()).await;
                // A local tab neither.
                window.open_local_terminal();
                until("local", || {
                    window.tabs.selected_page().as_ref() != Some(&page)
                })
                .await;
                let local = window.tabs.selected_page().expect("page");
                assert!(!there() && !window.shows_sftp());
                window.tabs.set_selected_page(&page);
                until("again", || window.shows_sftp()).await;
                assert!(there());
                // An RDP tab neither.
                let count = window.tabs.n_pages();
                WidgetExt::activate_action(&window.window, "win.rdp-test", None).expect("action");
                until("rdp", || window.tabs.n_pages() == count + 1).await;
                let rdp = window.tabs.selected_page().expect("page");
                assert!(rdp != page && rdp != local);
                assert!(!there() && !window.shows_sftp());
                close_tab(&window, &rdp);
                window.tabs.set_selected_page(&page);
                until("files", || window.shows_sftp()).await;

                // The double arrow collapses the sidebar; the rail stays.
                let rail = &window.side.rail;
                assert_eq!(rail.collapse.icon_name().as_deref(), Some(rail::HIDE_ICON));
                rail.collapse.emit_clicked();
                assert!(!window.sidebar.is_visible() && rail.root.is_visible());
                assert_eq!(rail.collapse.icon_name().as_deref(), Some(rail::SHOW_ICON));
                assert_eq!(
                    rail.collapse.tooltip_text().as_deref(),
                    Some("Show sidebar")
                );
                assert!(there());
                rail.collapse.emit_clicked();
                assert!(window.sidebar.is_visible());
                assert_eq!(
                    rail.collapse.tooltip_text().as_deref(),
                    Some("Hide sidebar")
                );
                // A tab chosen while it is collapsed opens it.
                rail.collapse.emit_clicked();
                window.side.tools.emit_clicked();
                assert!(window.sidebar.is_visible() && window.side.tools.is_active());
                assert_eq!(
                    window.side.stack.visible_child_name().as_deref(),
                    Some("tools")
                );
                assert!(!window.side.sessions.is_active() && !window.side.sftp.is_active());
                // Tools by hand stays for this tab, like Sessions.
                window.tabs.set_selected_page(&local);
                window.tabs.set_selected_page(&page);
                glib::timeout_future(CHECK_INTERVAL * 2).await;
                assert!(window.side.tools.is_active() && !window.shows_sftp());
                // Every tool of the list does something.
                for (action, _, _) in rail::tools() {
                    let name = action.trim_start_matches("win.");
                    assert!(window.window.lookup_action(name).is_some(), "{action}");
                }
                // The action does what the tab does.
                WidgetExt::activate_action(&window.window, "win.sftp", None).expect("action");
                assert!(window.shows_sftp() && window.side.sftp.is_active());
                assert!(!window.side.sessions.is_active());
                let browser = window
                    .selected_session()
                    .and_then(|s| s.browser.borrow().clone())
                    .expect("browser");

                // Switched off, the tab appears but is not chosen.
                WidgetExt::activate_action(&window.window, "win.sftp-sidebar-auto", None)
                    .expect("action");
                window.side.sessions.emit_clicked();
                let second = open_shared(&window, "shell").await;
                until("tab there", there).await;
                glib::timeout_future(CHECK_INTERVAL * 2).await;
                assert!(!window.shows_sftp() && window.side.sessions.is_active());
                WidgetExt::activate_action(&window.window, "win.sftp-sidebar-auto", None)
                    .expect("action");
                // A second SSH tab has a browser of its own, which goes with
                // its tab.
                window.side.sftp.emit_clicked();
                assert!(window.shows_sftp());
                let other = window
                    .selected_session()
                    .and_then(|s| s.browser.borrow().clone())
                    .expect("browser");
                assert!(other.widget() != browser.widget());
                assert_eq!(
                    window.side.browsers.visible_child().as_ref(),
                    Some(other.widget().upcast_ref())
                );
                close_tab(&window, &second);
                until("browser gone", || other.widget().parent().is_none()).await;

                // Ctrl+Shift+L reaches the field even from the files of a
                // collapsed sidebar.
                // Sessions was chosen by hand on this tab above.
                window.tabs.set_selected_page(&page);
                window.side.sftp.emit_clicked();
                assert!(window.shows_sftp());
                rail.collapse.emit_clicked();
                WidgetExt::activate_action(&window.window, "win.quick-connect", None)
                    .expect("action");
                assert!(window.sidebar.is_visible() && window.side.sessions.is_active());
                let focus = gtk::prelude::RootExt::focus(&window.window);
                assert!(
                    focus.is_some_and(|f| f.is_ancestor(&window.quick_entry)),
                    "focus"
                );
                // A session that has ended has no files, although its shared
                // connection may stand a while longer.
                window.side.sftp.emit_clicked();
                assert!(window.shows_sftp());
                let view = window.selected_view().expect("view");
                window.selected_terminal().expect("terminal").send(b"\x04");
                until("end", || view.reconnect_offered()).await;
                // At once, not when the shared connection ends (ControlPersist).
                let end = Instant::now() + Duration::from_secs(3);
                while there() && Instant::now() < end {
                    glib::timeout_future(Duration::from_millis(50)).await;
                }
                assert!(!there(), "the tab Sftp outlived its session");
                assert!(!window.shows_sftp() && window.side.sessions.is_active());
                for page in [&local, &page] {
                    close_tab(&window, page);
                }
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. A session that ended starts again in its
    /// tab, over a connection of its own or the shared one.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_tab_connects_again() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let page = open_shared(&window, "reports").await;
                let text = || platform::text(&shown(&page));
                let view = window.selected_view().expect("view");
                let term = window.selected_terminal().expect("terminal");
                assert!(!view.reconnect_offered());
                assert_eq!(window.sessions.running_aliases(), ["reports"]);
                term.send(b"\x04");
                until("end", || view.reconnect_offered()).await;
                assert!(window.sessions.running_aliases().is_empty());
                // No other tab runs on its connection, so that ends too, at
                // once: the next login is a whole one (GitHub issue 5).
                let start = Instant::now();
                until("master ends", || control_sockets(false).is_empty()).await;
                assert!(
                    start.elapsed() < Duration::from_secs(5),
                    "not by ControlPersist"
                );
                let before = text().matches("ready").count();
                view.press_reconnect();
                until("again", || text().matches("ready").count() > before).await;
                assert!(!view.reconnect_offered());
                assert_eq!(control_sockets(false).len(), 1);
                // A new connection: its dot comes with the next check.
                until("row dot", || {
                    window.sessions.running_aliases() == ["reports"]
                })
                .await;
                assert_eq!(window.tabs.n_pages(), 2);
                until("dot", || {
                    window.status_details.label().contains("shared connection")
                })
                .await;
                // It is a session like the first one: it takes input and ends.
                // A second tab runs on the same connection and keeps it.
                let second = open_shared(&window, "reports").await;
                assert_eq!(control_sockets(false).len(), 1);
                term.send(b"\x04");
                until("end", || view.reconnect_offered()).await;
                glib::timeout_future(Duration::from_millis(500)).await;
                assert_eq!(control_sockets(false).len(), 1);
                let text = platform::select_text(&shown(&second));
                assert!(!text.contains("Process ended"), "{text}");
                close_tab(&window, &second);
                until("closed", || control_sockets(false).is_empty()).await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. The status bar of an SSH tab: state of the
    /// shared connection, host, port and user as ssh's configuration says,
    /// how long it stands, and the tunnels that run. Nothing is asked from
    /// the server for it.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_status_bar_shows_the_connection() {
        use lotse_core::tunnels::{Kind, Saved, Tunnel};
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let details = || window.status_details.label().to_string();
                let _page = open_shared(&window, "shell").await;
                until("shared", || {
                    details().starts_with("SSH · shared connection")
                })
                .await;
                let user = glib::user_name().to_string_lossy().into_owned();
                until("endpoint", || {
                    window.status_target.label() == "127.0.0.1:3391"
                })
                .await;
                assert_eq!(window.status_user.label(), format!("User {user}"));
                assert!(window.status_user.is_visible());
                assert_eq!(window.status_tunnels.label(), "Tunnels: 0");
                assert!(window.status_tunnels.is_visible());
                // Each in a field of its own.
                for part in [
                    &window.status_target,
                    &window.status_user,
                    &window.status_time,
                ] {
                    let field = part.parent().expect("field");
                    assert!(field.has_css_class("status-field"));
                    assert!(field.is_visible());
                }
                assert!(window.status_time.is_visible());
                let time = || window.status_time.label().to_string();
                assert!(time().starts_with("Connected 0:00:0"), "{}", time());
                let first = time();
                until("seconds", || time() != first).await;
                // A tunnel that runs is counted, and named in the tooltip; the
                // overview starts it on the connection of the tab.
                let dialog = window.show_tunnels().expect("dialog");
                let list = dialog.list().clone();
                forwards::load(false).await;
                assert!(list.empty_shown());
                let tunnel = Tunnel::parse(Kind::Local, "3397", "127.0.0.1:3391").expect("tunnel");
                assert!(forwards::put(None, Saved::new("shell", tunnel.clone())));
                forwards::start_saved("shell", &tunnel)
                    .await
                    .expect("started");
                until("tunnel", || list.shown_rows().len() == 1).await;
                assert!(!list.empty_shown());
                assert_eq!(control_sockets(false).len(), 1);
                until("counted", || window.status_tunnels.label() == "Tunnels: 1").await;
                assert!(window.status_tunnels.is_visible());
                let tip = window.status_tunnels.tooltip_text().unwrap_or_default();
                assert!(tip.contains("3397"), "{tip}");
                dialog.close();
                // The start page has no connection to show.
                window.strip.show_home(true);
                assert!(!window.status_time.is_visible());
                assert_eq!(details(), "");
                assert!(!window.status_user.is_visible());
                assert!(!window.status_tunnels.is_visible());
                assert!(!window.status_time.parent().expect("field").is_visible());
                window.strip.show_home(false);
                until("back", || window.status_tunnels.label() == "Tunnels: 1").await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Like `respond`, inside a future: without waiting for the dialog to go.
    fn answer(tab: &RdpTab, response: &str) {
        tab.dialog().expect("dialog").respond(response);
    }

    /// Makes these aliases sessions of the tree, as a gateway must be one: the
    /// ssh of the tests reads its own configuration, the tree the one of the
    /// test home.
    async fn into_the_tree(window: &MainWindow, aliases: &[&str]) {
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let file = home.join(".ssh/config");
        let mut text = std::fs::read_to_string(&file).expect("config");
        // A Host line each: the names of one line are one session.
        for alias in aliases {
            text.push_str(&format!("\nHost {alias}\n"));
        }
        std::fs::write(&file, text).expect("write");
        window.sessions.reload();
        until("in the tree", || {
            let tree = window.sessions.tree();
            aliases
                .iter()
                .all(|a| tree.ssh_hosts.iter().any(|h| h.alias == *a))
        })
        .await;
    }

    /// What the pictures show instead of the login name, the throwaway
    /// folders and the address of the local server: example data, so that
    /// no real user or host appears in docs/design.
    fn samples() -> Vec<(String, &'static str)> {
        let home = glib::home_dir();
        let work = home.parent().map(|p| p.to_string_lossy().into_owned());
        // The longest first: the home lies in the folder of the run.
        let mut pairs = vec![(home.to_string_lossy().into_owned(), "/home/admin")];
        if let Some(work) = work {
            pairs.push((format!("{work}/sshd/files"), "/srv/files"));
            pairs.push((work, "/srv"));
        }
        pairs.push(("127.0.0.1".to_owned(), "server01.example.com"));
        pairs.push((glib::user_name().to_string_lossy().into_owned(), "admin"));
        pairs
    }

    fn sampled(text: &str) -> String {
        let mut text = text.to_owned();
        for (real, sample) in samples() {
            if !real.is_empty() {
                text = text.replace(&real, sample);
            }
        }
        text
    }

    /// Puts the example data of `samples` into every label and field below
    /// this widget, for the pictures only.
    fn sample_names(widget: &gtk::Widget) {
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            let text = label.label();
            let sampled = sampled(&text);
            if sampled != text.as_str() {
                label.set_label(&sampled);
            }
        } else if let Some(text) = widget.downcast_ref::<gtk::Text>() {
            let shown = text.text();
            let sampled = sampled(&shown);
            if sampled != shown.as_str() {
                text.set_text(&sampled);
            }
        }
        let mut child = widget.first_child();
        while let Some(widget) = child {
            sample_names(&widget);
            child = widget.next_sibling();
        }
    }

    /// The window as it is drawn, into a PNG file of this name. The content
    /// is drawn, with the dialogs that libadwaita puts over it; the window
    /// itself draws nothing into a paintable. Right after a change there may
    /// be no picture yet, so it is tried again for a while.
    async fn capture(window: &MainWindow, dir: &std::path::Path, name: &str) {
        let widget = window.window.first_child().expect("content");
        // Dialogs are drawn inside the window, so they are reached as well;
        // once more after a frame, for what was laid out meanwhile.
        sample_names(&widget);
        glib::timeout_future(Duration::from_millis(150)).await;
        sample_names(&widget);
        let (width, height) = (widget.width(), widget.height());
        // As sharp as on the screen.
        let scale = widget.scale_factor() as f32;
        let mut node = None;
        for _ in 0..50 {
            // Right before it is drawn, as the status bar changes on its own.
            sample_names(&widget);
            let paintable = gtk::WidgetPaintable::new(Some(&widget)).current_image();
            let snapshot = gtk::Snapshot::new();
            snapshot.scale(scale, scale);
            paintable.snapshot(&snapshot, f64::from(width), f64::from(height));
            node = snapshot.to_node();
            if node.is_some() {
                break;
            }
            glib::timeout_future(Duration::from_millis(100)).await;
        }
        let node = node.unwrap_or_else(|| panic!("{name}: nothing drawn"));
        let renderer = widget
            .native()
            .and_then(|n| n.renderer())
            .expect("renderer");
        let area = gtk::graphene::Rect::new(0.0, 0.0, width as f32 * scale, height as f32 * scale);
        let texture = renderer.render_texture(&node, Some(&area));
        let file = dir.join(format!("{name}.png"));
        texture.save_to_png(&file).expect("png");
        let size = std::fs::metadata(&file).expect("file").len();
        assert!(size > 10_000, "{name}: only {size} bytes");
    }

    /// Run with: scripts/ui-test.sh; for docs/design with
    /// scripts/screenshots.sh. The views that DESIGN.md describes, drawn into
    /// PNG files: the start page, an SSH tab with the SFTP sidebar, an SFTP
    /// tab, the session dialog of each kind (and the tab Advanced of SSH),
    /// the preview of an import, a tab split into three panes and three
    /// pages of the settings.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_screenshots_for_design() {
        screenshots(None);
    }

    /// Run with: scripts/ui-test.sh. The same pictures with the icon theme
    /// Breeze, as on KDE Plasma, each named with "-breeze" at the end.
    #[test]
    #[ignore = "needs a display, the local ssh server and breeze-icon-theme"]
    fn sshd_screenshots_with_breeze() {
        screenshots(Some(IconSet::Breeze));
    }

    fn screenshots(set: Option<IconSet>) {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        let dir = match std::env::var_os("LOTSE_SCREENSHOTS") {
            Some(dir) => std::path::PathBuf::from(dir),
            None => glib::home_dir().join("screenshots"),
        };
        std::fs::create_dir_all(&dir).expect("dir");
        run_with_ssh(move |window| {
            let (flag, dir) = (flag.clone(), dir.clone());
            glib::spawn_future_local(async move {
                let pause = || glib::timeout_future(Duration::from_millis(400));
                let suffix = match set {
                    Some(set) => {
                        use_icon_set(set);
                        format!("-{set:?}").to_lowercase()
                    }
                    None => String::new(),
                };
                let capture = |window: Rc<MainWindow>, name: &str| {
                    let (dir, name) = (dir.clone(), format!("{name}{suffix}"));
                    async move { super::tests::capture(&window, &dir, &name).await }
                };
                pause().await;
                window.strip.show_home(true);
                pause().await;
                capture(window.clone(), "1-start").await;

                let page = open_shared(&window, "reports").await;
                // Waiting for the shell selected its text.
                platform::unselect(&shown(&page));
                // The tab Sftp comes once the connection stands.
                until("files", || window.shows_sftp()).await;
                let browser = window.open.borrow()[1]
                    .browser
                    .borrow()
                    .clone()
                    .expect("browser");
                until("listing", || browser.names() == ["sub", "one.txt"]).await;
                // The notice in the terminal is no label that `capture`
                // reaches: written again with example data, aligned as
                // Lotse aligns it.
                let sample = lotse_core::ssh::Endpoint {
                    host: "server01.example.com".into(),
                    user: "admin".into(),
                    port: 3391,
                };
                let notice = lotse_core::ssh::connection_notice(&sample, true, Some(&[]));
                let term = window.selected_terminal().expect("terminal");
                // Clear the screen and its scrollback, then the notice.
                term.feed(format!("\x1b[H\x1b[2J\x1b[3J{notice}ready\r\n").as_bytes());
                pause().await;
                capture(window.clone(), "2-ssh-sftp").await;

                let count = window.tabs.n_pages();
                window.quick_entry.set_text("sftp://files-only");
                window.quick_connect();
                until("tab", || window.tabs.n_pages() > count).await;
                let session = window.selected_session().expect("session");
                let files = session.browser.borrow().clone().expect("browser");
                until("files", || files.names() == ["sub", "one.txt"]).await;
                pause().await;
                capture(window.clone(), "3-sftp-tab").await;

                let kinds = ["ssh", "sftp", "ftp", "rdp", "vnc", "telnet", "serial"];
                for (index, kind) in kinds.iter().enumerate() {
                    let dialog = window.new_session();
                    dialog.click_tile(index);
                    pause().await;
                    capture(window.clone(), &format!("4-dialog-{kind}")).await;
                    dialog.close();
                    pause().await;
                }
                // The tab Advanced of SSH, with example values.
                let dialog = window.new_session();
                dialog.fill(&crate::store::NewSession {
                    kind: crate::store::Kind::Ssh,
                    name: "web1".into(),
                    host: "web1.example.com".into(),
                    user: "admin".into(),
                    ssh: crate::store::SshOptions {
                        key_file: "~/.ssh/id_example".into(),
                        keepalive: "60".into(),
                        agent: true,
                        ..crate::store::SshOptions::default()
                    },
                    ..crate::store::NewSession::default()
                });
                pause().await;
                capture(window.clone(), "4-dialog-ssh-advanced").await;
                dialog.close();
                pause().await;

                let home = glib::home_dir();
                let source = concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/mobaxterm/sample.mxtsessions"
                );
                let file = home.join("sample.mxtsessions");
                std::fs::copy(source, &file).expect("copy");
                window.import_file(file, ImportSource::MobaXterm);
                until("preview", || {
                    window.import_dialog.borrow().upgrade().is_some()
                })
                .await;
                pause().await;
                capture(window.clone(), "5-import").await;
                if let Some(dialog) = window.import_dialog.borrow().upgrade() {
                    dialog.close();
                }
                pause().await;

                // The SSH tab split into three panes: the SFTP tab beside it
                // and a new local terminal, with example text in the
                // terminals instead of the prompts of this computer.
                window.tabs.set_selected_page(&page);
                pause().await;
                window.add_pane(gtk::Orientation::Horizontal);
                pause().await;
                window.add_pane(gtk::Orientation::Vertical);
                pause().await;
                // The SSH tab is server01, as its status bar says; the local
                // terminals are this computer.
                let terminals: Vec<_> = window
                    .open
                    .borrow()
                    .iter()
                    .filter_map(|open| {
                        let host = if open.page == page {
                            "server01"
                        } else {
                            "workstation"
                        };
                        open.terminal.clone().map(|terminal| (terminal, host))
                    })
                    .collect();
                for (terminal, host) in terminals {
                    let text = format!(
                        "\x1b[H\x1b[2J\x1b[3Jadmin@{host}:~$ uptime\r\n \
                         10:15:02 up 12 days,  3:41,  1 user,  load average: 0.08, 0.05, 0.01\r\n\
                         admin@{host}:~$ "
                    );
                    terminal.feed(text.as_bytes());
                }
                pause().await;
                capture(window.clone(), "6-split").await;

                // The settings: the looks, the colors of the terminal and the
                // keyboard shortcuts.
                let prefs = window.show_preferences(Some(preferences::APPEARANCE));
                pause().await;
                capture(window.clone(), "7-settings-appearance").await;
                prefs.dialog.set_visible_page_name(preferences::TERMINAL);
                pause().await;
                capture(window.clone(), "7-settings-terminal").await;
                prefs.dialog.set_visible_page_name(preferences::SHORTCUTS);
                pause().await;
                capture(window.clone(), "7-settings-shortcuts").await;
                prefs.dialog.force_close();
                pause().await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// One widget as it is drawn, with its own ground, into a PNG file: the
    /// drawings of the tunnel editor.
    async fn capture_widget(widget: &gtk::Widget, dir: &std::path::Path, name: &str) {
        sample_names(widget);
        glib::timeout_future(Duration::from_millis(150)).await;
        let (width, height) = (widget.width(), widget.height());
        let scale = widget.scale_factor() as f32;
        let mut node = None;
        for _ in 0..50 {
            let paintable = gtk::WidgetPaintable::new(Some(widget)).current_image();
            let snapshot = gtk::Snapshot::new();
            snapshot.scale(scale, scale);
            paintable.snapshot(&snapshot, f64::from(width), f64::from(height));
            node = snapshot.to_node();
            if node.is_some() {
                break;
            }
            glib::timeout_future(Duration::from_millis(100)).await;
        }
        let node = node.unwrap_or_else(|| panic!("{name}: nothing drawn"));
        let renderer = widget
            .native()
            .and_then(|n| n.renderer())
            .expect("renderer");
        let area = gtk::graphene::Rect::new(0.0, 0.0, width as f32 * scale, height as f32 * scale);
        let texture = renderer.render_texture(&node, Some(&area));
        let file = dir.join(format!("{name}.png"));
        texture.save_to_png(&file).expect("png");
        let size = std::fs::metadata(&file).expect("file").len();
        assert!(size > 2_000, "{name}: only {size} bytes");
    }

    /// Run with: scripts/screenshots.sh guides. The pictures of the guides
    /// (docs/site/guides.md) and the drawings of the three kinds of tunnel
    /// in the dark and the light color scheme (docs/site/tunnels.md), with
    /// example names; HOME is the throwaway one of the run.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_screenshots_for_guides() {
        use crate::store::{Kind, NewSession, SshOptions};
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        let dir = match std::env::var_os("LOTSE_SCREENSHOTS") {
            Some(dir) => std::path::PathBuf::from(dir),
            None => glib::home_dir().join("screenshots"),
        };
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        std::fs::create_dir_all(&dir).expect("dir");
        // A host of ~/.ssh/config in a folder, and two saved tunnels.
        let config = home.join(".ssh/config");
        let old = std::fs::read_to_string(&config).unwrap_or_default();
        let host = "\nHost app1\n    HostName 192.0.2.10\n    User admin\n    Port 2222\n";
        std::fs::write(&config, format!("{old}{host}")).expect("config");
        let sessions = home.join(".config/lotse/sessions.toml");
        let listed = std::fs::read_to_string(&sessions).unwrap_or_default();
        let folder = "\n[[folder]]\nname = \"Servers\"\nhosts = [\"app1\"]\n";
        std::fs::create_dir_all(sessions.parent().expect("dir")).expect("dir");
        std::fs::write(&sessions, format!("{listed}{folder}")).expect("sessions");
        let tunnels = home.join(".config/lotse/tunnels.toml");
        let saved = "[[tunnel]]\nsession = \"reports\"\nname = \"Database\"\nkind = \"local\"\nlisten = 5432\nhost = \"db-01\"\nport = 5432\n\n[[tunnel]]\nsession = \"reports\"\nname = \"Internal pages\"\nkind = \"dynamic\"\nlisten = 1080\n";
        std::fs::write(&tunnels, saved).expect("tunnels");
        run_with_ssh(move |window| {
            let (flag, dir) = (flag.clone(), dir.clone());
            glib::spawn_future_local(async move {
                let pause = || glib::timeout_future(Duration::from_millis(400));
                let capture = |window: Rc<MainWindow>, name: &str| {
                    let (dir, name) = (dir.clone(), name.to_owned());
                    async move { super::tests::capture(&window, &dir, &name).await }
                };
                let activate = |name: &str, value: Option<glib::Variant>| {
                    WidgetExt::activate_action(
                        &window.window,
                        &format!("win.{name}"),
                        value.as_ref(),
                    )
                    .expect("action");
                };
                let close_dialogs = || {
                    while let Some(dialog) = window.window.visible_dialog() {
                        dialog.force_close();
                    }
                };
                activate("reload-sessions", None);
                pause().await;

                // A first session.
                let web = NewSession {
                    kind: Kind::Ssh,
                    name: "web1".into(),
                    host: "web1.example.com".into(),
                    user: "admin".into(),
                    ..NewSession::default()
                };
                let dialog = window.new_session();
                dialog.click_tile(0);
                dialog.fill(&web);
                pause().await;
                capture(window.clone(), "guide-session").await;
                // Jump hosts.
                dialog.fill(&NewSession {
                    ssh: SshOptions {
                        jump: "bastion.example.com,admin@inner.example.com:2222".into(),
                        ..SshOptions::default()
                    },
                    ..web.clone()
                });
                dialog.open_tab("network");
                pause().await;
                capture(window.clone(), "guide-jump-hosts").await;
                dialog.close();
                pause().await;

                // RDP behind an SSH gateway.
                let dialog = window.new_session();
                dialog.click_tile(3);
                dialog.fill(&NewSession {
                    kind: Kind::Rdp,
                    name: "desk".into(),
                    host: "desk.example.com".into(),
                    user: "admin".into(),
                    gateway: vec!["bastion.example.com".into()],
                    ..NewSession::default()
                });
                dialog.open_tab("network");
                pause().await;
                capture(window.clone(), "guide-rdp-gateway").await;
                dialog.close();
                pause().await;

                // The tunnels: the overview, a database, a SOCKS proxy.
                let overview = window.show_tunnels().expect("tunnels");
                pause().await;
                capture(window.clone(), "guide-tunnels").await;
                let editor = overview.list().press_edit("Database");
                pause().await;
                capture(window.clone(), "guide-tunnel-database").await;
                editor.close();
                pause().await;
                let editor = overview.list().press_edit("Internal pages");
                pause().await;
                capture(window.clone(), "guide-tunnel-socks").await;
                editor.close();
                pause().await;
                // The drawings of the three kinds, dark and light.
                use lotse_core::tunnels::{Kind as Way, Saved, Tunnel};
                let ways = [
                    (
                        "local",
                        Tunnel {
                            kind: Way::Local,
                            listen: 5432,
                            target: Some(("db-01".into(), 5432)),
                            bind_all: false,
                        },
                    ),
                    (
                        "remote",
                        Tunnel {
                            kind: Way::Remote,
                            listen: 8080,
                            target: Some(("localhost".into(), 3000)),
                            bind_all: false,
                        },
                    ),
                    (
                        "socks",
                        Tunnel {
                            kind: Way::Dynamic,
                            listen: 1080,
                            target: None,
                            bind_all: false,
                        },
                    ),
                ];
                for scheme in ["dark", "light"] {
                    activate("color-scheme", Some(scheme.to_variant()));
                    pause().await;
                    for (name, tunnel) in &ways {
                        let editor = overview
                            .list()
                            .edit(Some(Saved::new("reports", tunnel.clone())));
                        pause().await;
                        let file = format!("tunnel-{name}-{scheme}");
                        capture_widget(&editor.drawing(), &dir, &file).await;
                        editor.close();
                        pause().await;
                    }
                }
                activate("color-scheme", Some("dark".to_variant()));
                overview.close();
                pause().await;

                // A file of the server, changed here: the question.
                let page = open_shared(&window, "reports").await;
                platform::unselect(&shown(&page));
                until("files", || window.shows_sftp()).await;
                // The notice in the terminal with example data (see
                // `screenshots`): no label that `capture` reaches.
                let sample = lotse_core::ssh::Endpoint {
                    host: "server01.example.com".into(),
                    user: "admin".into(),
                    port: 22,
                };
                let notice = lotse_core::ssh::connection_notice(&sample, true, Some(&[]));
                let term = window.selected_terminal().expect("terminal");
                term.feed(format!("\x1b[H\x1b[2J\x1b[3J{notice}ready\r\n").as_bytes());
                let browser = window.open.borrow()[1]
                    .browser
                    .borrow()
                    .clone()
                    .expect("browser");
                until("listing", || browser.names() == ["sub", "one.txt"]).await;
                browser.activate_row("one.txt");
                until("opened", || browser.opened_files().len() == 1).await;
                glib::timeout_future(Duration::from_millis(800)).await;
                let copy = browser.opened_files()[0].clone();
                std::fs::write(&copy, "one, changed\n").expect("write");
                until("question", || browser.write_back_question().is_some()).await;
                pause().await;
                capture(window.clone(), "guide-write-back").await;
                if let Some(question) = browser.write_back_question() {
                    question.emit_by_name::<()>("response", &[&"keep"]);
                }
                close_dialogs();
                pause().await;

                // MultiExec: the choice of the terminals.
                window.open_local_terminal();
                pause().await;
                activate("multi-exec", None);
                pause().await;
                capture(window.clone(), "guide-multiexec").await;
                close_dialogs();
                pause().await;

                // Passing sessions on.
                window.export_sessions();
                pause().await;
                capture(window.clone(), "guide-export").await;
                close_dialogs();
                pause().await;

                // A host of ~/.ssh/config, changed: the question before.
                window.sessions.menu_of(Some("app1"));
                window.sessions.pick("edit");
                until("dialog", || {
                    let dialog = window.session_dialog.borrow().upgrade();
                    dialog.is_some_and(|d| d.shown().name == "app1")
                })
                .await;
                let dialog = window.session_dialog.borrow().upgrade().expect("dialog");
                let mut changed = dialog.shown();
                changed.port = "2200".into();
                dialog.fill(&changed);
                dialog.press_save();
                until("question", || dialog.question().is_some()).await;
                pause().await;
                capture(window.clone(), "guide-ssh-config").await;
                if let Some(question) = dialog.question() {
                    question.emit_by_name::<()>("response", &[&"cancel"]);
                    question.force_close();
                }
                dialog.close();
                pause().await;

                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// The icon themes the symbols are tried with.
    #[derive(Clone, Copy, Debug)]
    enum IconSet {
        Adwaita,
        Breeze,
        /// A theme without a single symbol, and no other theme to fall back
        /// to: only what Lotse, GTK and libadwaita bring along is left.
        Empty,
    }

    fn use_icon_set(set: IconSet) {
        let settings = gtk::Settings::default().expect("settings");
        let display = gtk::gdk::Display::default().expect("display");
        let theme = gtk::IconTheme::for_display(&display);
        let name = match set {
            IconSet::Adwaita => "Adwaita",
            IconSet::Breeze => {
                // Only for the tests: package breeze-icon-theme.
                let index = std::path::Path::new("/usr/share/icons/breeze/index.theme");
                assert!(index.is_file(), "breeze-icon-theme is not installed");
                "breeze"
            }
            IconSet::Empty => {
                let root = glib::home_dir().join("empty-icons");
                std::fs::create_dir_all(root.join("lotse-empty")).expect("mkdir");
                let index = "[Icon Theme]\nName=lotse-empty\nComment=No symbols\nDirectories=\n";
                std::fs::write(root.join("lotse-empty/index.theme"), index).expect("write");
                theme.set_search_path(&[root.as_path()]);
                "lotse-empty"
            }
        };
        settings.set_gtk_icon_theme_name(Some(name));
        assert_eq!(theme.theme_name(), name);
        // The theme is what it claims: it has a folder, or nothing at all.
        let themed = !matches!(set, IconSet::Empty);
        assert_eq!(theme.has_icon("folder"), themed, "{set:?}");
        assert_eq!(theme.has_icon("text-x-generic"), themed, "{set:?}");
    }

    /// The pixels of a widget as it is drawn, not premultiplied: RGBA.
    ///
    /// What the widget draws is rendered by a renderer of Cairo, as in
    /// `icons::drawn_in_colors`, not by the one of the window (decision
    /// 309): with GL, each picture is a dmabuf whose file descriptor stays
    /// open, about one per symbol; at the usual limit of 1024 the symbol
    /// tests ran out of them and hung in the Vulkan driver.
    fn drawn_pixels(widget: &gtk::Widget) -> Vec<[u8; 4]> {
        let (width, height) = (widget.width(), widget.height());
        let paintable = gtk::WidgetPaintable::new(Some(widget)).current_image();
        let snapshot = gtk::Snapshot::new();
        paintable.snapshot(&snapshot, f64::from(width), f64::from(height));
        let Some(node) = snapshot.to_node() else {
            return Vec::new();
        };
        let renderer = gtk::gsk::CairoRenderer::new();
        renderer
            .realize_for_display(&WidgetExt::display(widget))
            .expect("renderer of Cairo");
        let area = gtk::graphene::Rect::new(0.0, 0.0, width as f32, height as f32);
        let texture = renderer.render_texture(&node, Some(&area));
        renderer.unrealize();
        let stride = texture.width() as usize * 4;
        let mut data = vec![0; stride * texture.height() as usize];
        texture.download(&mut data, stride);
        data.chunks_exact(4)
            .map(|p| {
                // B, G, R, A, premultiplied.
                let alpha = p[3];
                let plain = |c: u8| match alpha {
                    0 => 0,
                    a => ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8,
                };
                [plain(p[2]), plain(p[1]), plain(p[0]), alpha]
            })
            .collect()
    }

    /// Where an image is, for a message: the tooltip or classes of the
    /// nearest widget above it that has one.
    fn whereabouts(image: &gtk::Image) -> String {
        let mut widget = image.parent();
        while let Some(current) = widget {
            if let Some(tip) = current.tooltip_text() {
                return format!("\"{tip}\"");
            }
            let classes = current.css_classes();
            if !classes.is_empty() {
                return format!("{} .{}", current.type_().name(), classes.join("."));
            }
            widget = current.parent();
        }
        "?".into()
    }

    /// Checks every image that is shown, in all windows and dialogs: GTK
    /// found its symbol (not "image-missing"), it draws something, and one
    /// that is meant to be colored has more than one color. Returns what is
    /// wrong; `seen` gets the names of all that were checked.
    fn bad_symbols(view: &str, seen: &mut std::collections::BTreeSet<String>) -> Vec<String> {
        fn images(widget: &gtk::Widget, out: &mut Vec<gtk::Image>) {
            if let Some(image) = widget.downcast_ref::<gtk::Image>() {
                out.push(image.clone());
            }
            let mut child = widget.first_child();
            while let Some(inner) = child {
                images(&inner, out);
                child = inner.next_sibling();
            }
        }
        let mut found = Vec::new();
        for top in gtk::Window::list_toplevels() {
            images(&top, &mut found);
        }
        let mut bad = Vec::new();
        for image in found {
            if !image.is_mapped() || image.width() == 0 {
                continue;
            }
            // A switch has symbols for on and off that Adwaita hides; they
            // belong to GTK.
            if image.parent().is_some_and(|p| p.is::<gtk::Switch>()) {
                continue;
            }
            let place = whereabouts(&image);
            let display = WidgetExt::display(&image);
            let theme = gtk::IconTheme::for_display(&display);
            let size = if image.pixel_size() > 0 {
                image.pixel_size()
            } else {
                16
            };
            let (scale, ltr) = (image.scale_factor(), gtk::TextDirection::Ltr);
            let flags = gtk::IconLookupFlags::empty();
            let (names, paintable) = match image.storage_type() {
                gtk::ImageType::IconName => {
                    let name = image.icon_name().map(String::from).unwrap_or_default();
                    let paintable = theme.lookup_icon(&name, &[], size, scale, ltr, flags);
                    (vec![name], paintable)
                }
                gtk::ImageType::Gicon => {
                    let Some(icon) = image.gicon() else {
                        bad.push(format!("{view}: an image without a symbol at {place}"));
                        continue;
                    };
                    let names = icon
                        .downcast_ref::<gio::ThemedIcon>()
                        .map(|t| t.names().iter().map(|n| n.to_string()).collect())
                        .unwrap_or_default();
                    (names, theme.lookup_by_gicon(&icon, size, scale, ltr, flags))
                }
                gtk::ImageType::Empty => {
                    bad.push(format!("{view}: an empty image at {place}"));
                    continue;
                }
                _ => continue,
            };
            let name = names.first().cloned().unwrap_or_default();
            seen.insert(name.clone());
            // The tools of the file browser are 16 px, not smaller: the size
            // the image asks for, its button may give it more room.
            if name.starts_with("io.github.der_felix.lotse.files-") {
                let natural = |o| image.measure(o, -1).1;
                let size = (
                    natural(gtk::Orientation::Horizontal),
                    natural(gtk::Orientation::Vertical),
                );
                if size != (16, 16) {
                    bad.push(format!("{view}: {name} is {size:?} at {place}"));
                }
            }
            let shown = paintable
                .icon_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if shown == "image-missing" {
                bad.push(format!(
                    "{view}: {} is missing at {place}",
                    names.join(" | ")
                ));
                continue;
            }
            // GTK shortens a name it does not know at its last dash and
            // tries again: Lotse's own must be found as they are named.
            if name.starts_with("io.github.der_felix.lotse") && shown != name {
                bad.push(format!("{view}: {name} is shown as {shown} at {place}"));
                continue;
            }
            let pixels = drawn_pixels(image.upcast_ref());
            // A locked button shows its symbol at half strength.
            let drawn = pixels.iter().filter(|p| p[3] >= 64).count();
            if drawn < 3 {
                bad.push(format!("{view}: {name} draws nothing at {place}"));
                continue;
            }
            // Colored: Lotse's own and those of folders and files. A locked
            // button greys its symbol on purpose.
            if crate::icons::is_colored(&name) && image.is_sensitive() {
                let flat: Vec<u8> = pixels.concat();
                if !crate::icons::several_colors(&flat) || paintable.is_symbolic() {
                    bad.push(format!(
                        "{view}: {name} ({shown}) is in one color at {place}"
                    ));
                }
            }
        }
        bad
    }

    /// `bad_symbols`, but a symbol that draws nothing counts only if it still
    /// does after five more frames: the tree behind a dialog or a new tab
    /// may be drawn a frame later (decision 300).
    async fn settled_symbols(
        view: &str,
        seen: &mut std::collections::BTreeSet<String>,
        window: &gtk::Window,
    ) -> Vec<String> {
        let mut tries = 0;
        loop {
            let found = bad_symbols(view, seen);
            tries += 1;
            if tries == 6 || !found.iter().any(|b| b.contains(" draws nothing at ")) {
                return found;
            }
            painted(window).await;
            glib::timeout_future(Duration::from_millis(100)).await;
        }
    }

    /// Waits until the window has painted a frame, at most two seconds.
    async fn painted(window: &gtk::Window) {
        let Some(clock) = window.frame_clock() else {
            return;
        };
        let done = Rc::new(Cell::new(false));
        let mark = done.clone();
        let handler = clock.connect_after_paint(move |_| mark.set(true));
        clock.request_phase(gtk::gdk::FrameClockPhase::AFTER_PAINT);
        let end = Instant::now() + Duration::from_secs(2);
        while !done.get() && Instant::now() < end {
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        clock.disconnect(handler);
        // Without a frame, a symbol that "draws nothing" may only be late.
        if !done.get() {
            eprintln!("no frame painted within 2 s; the next check may fail for that");
        }
    }

    /// Opens the views and dialogs of Lotse one after the other and checks
    /// their symbols (see `bad_symbols`) with this icon theme.
    fn symbols_in_every_view(set: IconSet) {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                use std::collections::BTreeSet;
                // A while, and then a frame painted: the pixels that are
                // checked are those of the screen. Opening the session
                // dialog may take longer than the while (decision 297).
                let shown: gtk::Window = window.window.clone().upcast();
                let drawn = shown.clone();
                let pause = move || {
                    let shown = shown.clone();
                    async move {
                        glib::timeout_future(Duration::from_millis(300)).await;
                        painted(&shown).await;
                    }
                };
                use_icon_set(set);
                pause().await;
                let mut bad: Vec<String> = Vec::new();
                let mut seen = BTreeSet::new();
                let activate = |name: &str, value: Option<glib::Variant>| {
                    let name = format!("win.{name}");
                    WidgetExt::activate_action(&window.window, &name, value.as_ref())
                        .expect("action");
                };
                let close_dialogs = || {
                    while let Some(dialog) = window.window.visible_dialog() {
                        dialog.force_close();
                    }
                };

                window.strip.show_home(true);
                pause().await;
                bad.extend(settled_symbols("start page", &mut seen, &drawn).await);
                activate("toolbar", Some("compact".to_variant()));
                pause().await;
                bad.extend(settled_symbols("compact toolbar", &mut seen, &drawn).await);
                activate("toolbar", Some("large".to_variant()));
                window.side.rail.tools.set_active(true);
                pause().await;
                bad.extend(settled_symbols("tools", &mut seen, &drawn).await);
                window.side.rail.sessions.set_active(true);
                into_the_tree(&window, &["shell", "waiting"]).await;
                pause().await;
                bad.extend(settled_symbols("session tree", &mut seen, &drawn).await);

                // Files of several types, and a link, on the server.
                let files = glib::home_dir().parent().expect("work").join("sshd/files");
                for name in ["picture.png", "run.sh", "archive.tar.gz", "plain"] {
                    std::fs::write(files.join(name), b"x").expect("write");
                }
                std::os::unix::fs::symlink("one.txt", files.join("to-one")).expect("link");
                open_shared(&window, "reports").await;
                until("files", || window.shows_sftp()).await;
                let browser = window.open.borrow()[1]
                    .browser
                    .borrow()
                    .clone()
                    .expect("browser");
                until("listing", || browser.names().len() == 7).await;
                browser.select(&["one.txt"]);
                pause().await;
                bad.extend(settled_symbols("file browser", &mut seen, &drawn).await);
                for button in browser.menu_buttons() {
                    button.popup();
                    pause().await;
                    bad.extend(
                        settled_symbols("popover of the file browser", &mut seen, &drawn).await,
                    );
                    button.popdown();
                }
                activate("find", None);
                pause().await;
                bad.extend(settled_symbols("search in the terminal", &mut seen, &drawn).await);
                activate("find", None);
                activate("multi-exec", None);
                pause().await;
                bad.extend(settled_symbols("MultiExec", &mut seen, &drawn).await);
                close_dialogs();

                let count = window.tabs.n_pages();
                window.quick_entry.set_text("sftp://files-only");
                window.quick_connect();
                until("tab", || window.tabs.n_pages() > count).await;
                let session = window.selected_session().expect("session");
                let tab = session.browser.borrow().clone().expect("browser");
                until("files", || tab.names().len() == 7).await;
                pause().await;
                bad.extend(settled_symbols("SFTP tab", &mut seen, &drawn).await);

                // A desktop tab, whose gateway never answers: no connection.
                let gateway = way(&["waiting"]);
                window.open_vnc("127.0.0.1", 5900, Some(&gateway), "desk", None);
                pause().await;
                bad.extend(settled_symbols("VNC tab", &mut seen, &drawn).await);
                let page = window.tabs.selected_page().expect("page");
                window.tabs.close_page(&page);

                for index in 0..7 {
                    let dialog = window.new_session();
                    dialog.click_tile(index);
                    for name in dialog.tab_names() {
                        dialog.open_tab(&name);
                        pause().await;
                        let view = format!("session dialog, kind {index}, tab {name}");
                        bad.extend(settled_symbols(&view, &mut seen, &drawn).await);
                    }
                    dialog.close();
                }
                for action in [
                    "terminal-settings",
                    "tunnel",
                    "export-sessions",
                    "ssh-keygen",
                    "shortcuts",
                    "about",
                ] {
                    activate(action, None);
                    pause().await;
                    bad.extend(
                        settled_symbols(&format!("dialog {action}"), &mut seen, &drawn).await,
                    );
                    close_dialogs();
                    pause().await;
                }
                let source = concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/mobaxterm/sample.mxtsessions"
                );
                let file = glib::home_dir().join("sample.mxtsessions");
                std::fs::copy(source, &file).expect("copy");
                window.import_file(file, ImportSource::MobaXterm);
                until("preview", || {
                    window.import_dialog.borrow().upgrade().is_some()
                })
                .await;
                pause().await;
                bad.extend(settled_symbols("import", &mut seen, &drawn).await);
                close_dialogs();

                assert!(bad.is_empty(), "{set:?}:\n{}", bad.join("\n"));
                // The test saw what it is about.
                for name in [
                    crate::icons::TOOL_TUNNELING,
                    crate::icons::TOOL_SESSION,
                    crate::icons::FILES_UP,
                    crate::icons::FILES_HIDDEN,
                    crate::icons::FILES_FOLLOW_NOW,
                    crate::icons::LINK,
                    crate::icons::SERVER,
                    crate::icons::HELP,
                    crate::icons::INFO,
                    crate::tabstrip::kind_icon(crate::tabstrip::Kind::Ssh),
                ] {
                    assert!(seen.contains(name), "{set:?}: {name} not seen in {seen:?}");
                }
                // Folders and files: Adwaita's colored ones; Breeze draws
                // them in one color at 16 px, so Lotse's, as without a theme.
                let files = match set {
                    IconSet::Adwaita => ["folder", "text-x-generic"],
                    IconSet::Breeze | IconSet::Empty => [crate::icons::FOLDER, crate::icons::FILE],
                };
                for name in files {
                    assert!(seen.contains(name), "{set:?}: {name} not seen in {seen:?}");
                }
                assert!(seen.len() > 50, "{set:?}: only {}", seen.len());
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. Every symbol shows with Adwaita.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_symbols_with_adwaita() {
        symbols_in_every_view(IconSet::Adwaita);
    }

    /// Run with: scripts/ui-test.sh. Every symbol shows with Breeze, which
    /// lacks some names of Adwaita (KDE Plasma).
    #[test]
    #[ignore = "needs a display, the local ssh server and breeze-icon-theme"]
    fn sshd_symbols_with_breeze() {
        symbols_in_every_view(IconSet::Breeze);
    }

    /// Run with: scripts/ui-test.sh. Every symbol shows without any icon
    /// theme: Lotse brings its own.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_symbols_without_icon_theme() {
        symbols_in_every_view(IconSet::Empty);
    }

    /// Run with: scripts/ui-test.sh. An RDP profile behind an SSH gateway (the
    /// local sshd): the desktop is reached through a forwarding from a free
    /// port; the certificate is stored for the desktop, not for that port;
    /// closing the tab ends the forwarding, while the connection stays for
    /// the SSH tab that uses it as well.
    #[test]
    #[ignore = "needs a display, the local ssh server and the RDP test server"]
    fn sshd_rdp_server_through_a_gateway() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                into_the_tree(&window, &["shell"]).await;
                let shell = open_shared(&window, "shell").await;
                let (mut profile, password) = rdp_test_server();
                profile.gateway = Some(way(&["shell"]));
                let tab = window.open_rdp(&profile);
                until("certificate", || heading(&tab) == "Unknown Certificate").await;
                answer(&tab, "always");
                until("login dialog", || heading(&tab) == "Log In").await;
                // Not with type_password, which waits outside of this future.
                let dialog = tab.dialog().expect("dialog");
                let row = find_row(&dialog.extra_child().expect("rows")).expect("password row");
                row.set_text(&password);
                answer(&tab, "login");
                until("image", || tab.texture().is_some()).await;
                let link = {
                    let open = window.open.borrow();
                    let session = open.iter().find(|s| s.kind == Kind::Rdp).expect("rdp");
                    session.gateway.clone().expect("gateway")
                };
                let port = link.local_port().expect("forwarding");
                assert_ne!(port, 3390);
                assert_eq!(knock(port).await, Some(false));
                // The certificate belongs to the desktop.
                let store = glib::user_config_dir().join("lotse/rdp_known_hosts.toml");
                let stored = std::fs::read_to_string(&store).expect("store");
                assert!(stored.contains("\"127.0.0.1:3390\""), "{stored}");
                assert!(!stored.contains(&format!(":{port}\"")), "{stored}");
                // Closing the tab ends the forwarding, not the connection.
                let page = window.tabs.selected_page().expect("page");
                window.tabs.close_page(&page);
                until("forwarding ended", || {
                    std::net::TcpStream::connect(("127.0.0.1", port)).is_err()
                })
                .await;
                window.tabs.set_selected_page(&shell);
                until("still shared", || {
                    window.status_details.label().contains("shared connection")
                })
                .await;
                assert!(!control_sockets(false).is_empty());
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. An RDP tab offers the files of its
    /// computer over SSH (GitHub issue 48): first "Connect over SSH", then
    /// the files, over a connection that an SSH tab could share. The test
    /// server of RDP has no SSH: the login goes to the local sshd instead.
    #[test]
    #[ignore = "needs a display, the local ssh server and the RDP test server"]
    fn sshd_rdp_server_files_over_ssh() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let (profile, _) = rdp_test_server();
                assert!(!window.side.sftp.is_visible());
                let _tab = window.open_rdp(&profile);
                let session = window.selected_session().expect("session");
                assert_eq!(session.kind, Kind::Rdp);
                let target = session.files_target.borrow().clone();
                assert_eq!(
                    target,
                    Some(Target {
                        user: Some("lotsetest".into()),
                        host: "127.0.0.1".into(),
                        port: Some(22),
                        jump: None,
                    })
                );
                // The sshd of the test, as ~/.ssh/config names it.
                session
                    .files_target
                    .replace(Some(Target::alias("rdp-files")));
                until("offered", || window.side.sftp.is_visible()).await;
                // Not by itself: the login may ask.
                assert!(!window.shows_sftp());
                window.choose_sftp(true);
                assert!(window.shows_sftp());
                let offer = session.files_offer.borrow().clone().expect("offer");
                assert_eq!(window.side.browsers.visible_child().as_ref(), Some(&offer));
                assert!(session.browser.borrow().is_none());
                WidgetExt::activate_action(&window.window, "win.files-over-ssh", None)
                    .expect("action");
                until("browser", || session.browser.borrow().is_some()).await;
                let browser = session.browser.borrow().clone().expect("browser");
                assert_eq!(
                    window.side.browsers.visible_child().as_ref(),
                    Some(browser.widget().upcast_ref())
                );
                until("listing", || !browser.names().is_empty()).await;
                let login = session.files_login.borrow().clone().expect("login");
                assert!(
                    login
                        .argv
                        .ends_with(&["--".into(), "rdp-files".into(), "sftp".into()])
                );
                assert!(login.argv.iter().any(|a| a == "ControlMaster=auto"));
                // A connection that the next SSH tab of the computer shares.
                until("shared", || !control_sockets(false).is_empty()).await;
                // The sessions, and back: the files stay.
                window.choose_sftp(false);
                window.choose_sftp(true);
                assert_eq!(
                    window.side.browsers.visible_child().as_ref(),
                    Some(browser.widget().upcast_ref())
                );
                let page = window.tabs.selected_page().expect("page");
                window.tabs.close_page(&page);
                until("gone", || !window.side.sftp.is_visible()).await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. A tab closed while it logs in to its
    /// gateway starts nothing afterwards: no forwarding, no login left.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_gateway_closed_while_logging_in() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                // "waiting" never answers.
                into_the_tree(&window, &["waiting"]).await;
                let gateway = way(&["waiting"]);
                let tab = window.open_vnc("127.0.0.1", 5900, Some(&gateway), "desk", None);
                let link = {
                    let open = window.open.borrow();
                    let session = open.iter().find(|s| s.kind == Kind::Vnc).expect("vnc");
                    session.gateway.clone().expect("gateway")
                };
                until("logging in", || {
                    link.login().is_some() || tab.message_text().is_some()
                })
                .await;
                assert!(link.login().is_some(), "{:?}", tab.message_text());
                // The processes of that login: its ssh, which ignores the
                // hangup of the terminal, and the ProxyCommand of "waiting".
                let sshd = std::env::var("LOTSE_TEST_SSHD").expect("sshd");
                let left = || {
                    let all = std::fs::read_dir("/proc").expect("proc");
                    all.flatten().any(|p| {
                        let line = std::fs::read(p.path().join("cmdline")).unwrap_or_default();
                        let env = std::fs::read(p.path().join("environ")).unwrap_or_default();
                        let ours = String::from_utf8_lossy(&env).contains(&sshd);
                        let line = String::from_utf8_lossy(&line);
                        ours && (line.contains("\0waiting\0") || line == "sleep\x0030\0")
                    })
                };
                until("login runs", left).await;
                let page = window.tabs.selected_page().expect("page");
                window.tabs.close_page(&page);
                assert!(link.is_closed());
                assert!(link.login().is_none());
                // None of them is left.
                until("login ended", || !left()).await;
                glib::timeout_future(Duration::from_secs(2)).await;
                assert!(link.local_port().is_none());
                assert!(!link.is_busy(), "the attempt still runs");
                assert!(link.begin().is_none(), "a closed tab tries again");
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. A desktop behind a gateway of three
    /// stations (c1, c2, c3: each sshd may forward only to the next one, the
    /// last only to the ssh server on 3391, which stands in for the
    /// desktop): the forwarding reaches it; the status bar shows the
    /// stations in their order. (The login terminal, which shows them as
    /// well, is gone once the master stands: chain::tests checks its box.)
    #[test]
    #[ignore = "needs a display and the local ssh servers"]
    fn sshd_chain_gateway_of_three_stations() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                into_the_tree(&window, &["c1", "c2", "c3"]).await;
                for stations in [&["c1", "c2", "c3"][..], &["c1", "c2"][..]] {
                    // Two stations end at c2, which may forward only to c3.
                    let port = if stations.len() == 3 { 3391 } else { 3403 };
                    let gateway = way(stations);
                    let tab = window.open_vnc("127.0.0.1", port, Some(&gateway), "desk", None);
                    let link = {
                        let open = window.open.borrow();
                        let session = open.iter().find(|s| s.kind == Kind::Vnc).expect("vnc");
                        session.gateway.clone().expect("gateway")
                    };
                    until("forwarding", || {
                        link.local_port().is_some() || tab.message_text().is_some()
                    })
                    .await;
                    let local = link
                        .local_port()
                        .unwrap_or_else(|| panic!("{stations:?}: {:?}", tab.message_text()));
                    assert_eq!(knock(local).await, Some(true), "{stations:?}");
                    let details = window.status_details.label().to_string();
                    let wanted = format!("Through {}", stations.join(" → "));
                    assert!(details.starts_with(&wanted), "{details}");
                    let page = window.tabs.selected_page().expect("page");
                    window.tabs.close_page(&page);
                    until("forwarding ended", || {
                        std::net::TcpStream::connect(("127.0.0.1", local)).is_err()
                    })
                    .await;
                }
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. A way in the wrong order, or with the
    /// middle station left out, is refused by the servers, and the message
    /// names the station where it broke.
    #[test]
    #[ignore = "needs a display and the local ssh servers"]
    fn sshd_chain_wrong_ways_name_the_station() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                into_the_tree(&window, &["c1", "c2", "c3"]).await;
                let cases: [(&[&str], u16, &str); 4] = [
                    (
                        &["c2", "c1", "c3"],
                        3391,
                        "The way through SSH broke at station 1 of 3 (c2): it cannot reach c1 (administratively prohibited)",
                    ),
                    (
                        &["c1", "c3"],
                        3391,
                        "The way through SSH broke at station 1 of 2 (c1): it cannot reach c3 (administratively prohibited)",
                    ),
                    (
                        &["c1", "c2", "lotse-nobody@c3"],
                        3391,
                        "The way through SSH broke at station 3 of 3 (lotse-nobody@c3): it refused the login.",
                    ),
                    (
                        &["c1", "c2", "c3"],
                        3398,
                        "The way through SSH broke at station 3 of 3 (c3): it cannot reach 127.0.0.1:3398.",
                    ),
                ];
                for (stations, port, said) in cases {
                    let tab =
                        window.open_vnc("127.0.0.1", port, Some(&way(stations)), "desk", None);
                    until(said, || {
                        tab.message_text().is_some_and(|text| text.contains(said))
                    })
                    .await;
                    assert!(!ssh_masters::tests::is_waiting(), "{said}");
                    let page = window.tabs.selected_page().expect("page");
                    window.tabs.close_page(&page);
                }
                // A word that is no session goes to ssh as a host (the test
                // configuration makes it 127.0.0.1:3391, which c1 may not
                // reach). It logs at ERROR there (Host *), so the station
                // cannot be told, and the message says why.
                let tab = window.open_vnc(
                    "127.0.0.1",
                    3391,
                    Some(&way(&["c1", "nowhere"])),
                    "desk",
                    None,
                );
                let said = "Lotse cannot tell at which station, because nowhere logs below INFO";
                until(said, || {
                    tab.message_text().is_some_and(|text| text.contains(said))
                })
                .await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. SSH tabs over two and three stations:
    /// the notice and the status bar show the jump hosts in their order; a
    /// way in the wrong order or with the middle left out ends with a line
    /// that names the station.
    #[test]
    #[ignore = "needs a display and the local ssh servers"]
    fn sshd_chain_ssh_tabs_name_their_stations() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                into_the_tree(&window, &["two", "three", "numeric", "swapped", "skipped"]).await;
                for (alias, jumps, way) in [
                    ("two", "c1", "c1 → 127.0.0.1:3402"),
                    ("three", "c1 -> c2", "c1 → c2 → 127.0.0.1:3403"),
                    // ssh -G writes a numeric jump host in brackets.
                    (
                        "numeric",
                        "c1 -> [127.0.0.1]:3402",
                        "c1 → [127.0.0.1]:3402 → 127.0.0.1:3403",
                    ),
                ] {
                    let page = open_shared(&window, alias).await;
                    // The way of the configuration goes through Lotse's proxy.
                    let command = {
                        let open = window.open.borrow();
                        let session = open.iter().find(|s| s.page == page).expect("tab");
                        session.command.borrow().clone().expect("command")
                    };
                    assert!(
                        command
                            .argv
                            .iter()
                            .any(|a| a.starts_with("ProxyCommand=env --ignore-signal=HUP")),
                        "{alias}: {:?}",
                        command.argv
                    );
                    let text = platform::select_text(&shown(&page));
                    assert!(
                        text.contains(&format!("Jump hosts:        {jumps} ")),
                        "{text}"
                    );
                    assert_eq!(window.status_target.label(), way);
                    close_tab(&window, &page);
                }
                // The proxies of the way outlive the tab that started the
                // master: a second tab on it goes on after the first ended.
                // Its ssh ends as the leader of the terminal's session, which
                // sends SIGHUP to the process group the proxies were started in.
                let first = open_shared(&window, "three").await;
                let second = open_shared(&window, "three").await;
                platform::compose_text(&shown(&first), "\u{4}");
                until("first ended", || {
                    let open = window.open.borrow();
                    !open.iter().any(|s| s.page == first && s.running.get())
                })
                .await;
                glib::timeout_future(Duration::from_secs(1)).await;
                let master = {
                    let open = window.open.borrow();
                    let session = open.iter().find(|s| s.page == second).expect("second");
                    session.master.expect("master")
                };
                let path = ssh_masters::path(master).expect("path");
                let argv = platform::ssh().check_command(&path).expect("check");
                let alive = io::run(io::succeeds(argv, CHECK_TIME)).await;
                assert_eq!(alive, Some(true), "the master went with the first tab");
                close_tab(&window, &first);
                close_tab(&window, &second);
                for (alias, said) in [
                    (
                        "swapped",
                        "Lotse: The way through SSH broke at station 1 of 3 (c2): it cannot reach c1 (administratively prohibited)",
                    ),
                    (
                        "skipped",
                        "Lotse: The way through SSH broke at station 1 of 2 (c1): it cannot reach 127.0.0.1:3403 (administratively prohibited)",
                    ),
                ] {
                    let count = window.tabs.n_pages();
                    window.open_ssh(&Target::alias(alias));
                    until("tab", || window.tabs.n_pages() > count).await;
                    let page = window.tabs.selected_page().expect("page");
                    let text = || platform::select_text(&shown(&page));
                    let end = Instant::now() + Duration::from_secs(10);
                    while !text().contains(said) && Instant::now() < end {
                        glib::timeout_future(Duration::from_millis(50)).await;
                    }
                    assert!(text().contains(said), "{}", text());
                    // Connect again: the second attempt is told from its own
                    // output only, not from that of the first, still above.
                    let view = {
                        let open = window.open.borrow();
                        let session = open.iter().find(|s| s.page == page).expect("tab");
                        session.view.clone().expect("view")
                    };
                    until("offer", || view.reconnect_offered()).await;
                    view.press_reconnect();
                    let end = Instant::now() + Duration::from_secs(10);
                    while text().matches(said).count() < 2 && Instant::now() < end {
                        glib::timeout_future(Duration::from_millis(50)).await;
                    }
                    assert_eq!(text().matches(said).count(), 2, "{}", text());
                    assert_eq!(text().matches("Lotse: The way").count(), 2, "{}", text());
                    close_tab(&window, &page);
                }
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. "Only in Lotse" (decision 359): a
    /// session that only lotse_config.d knows logs in through two jump
    /// hosts. The tab and every station of the way read Lotse's own
    /// configuration through -F; ~/.ssh/config has no Include line for
    /// lotse_config.d. The stand-in ssh puts the configuration of the test
    /// servers first, and the -F of Lotse comes after it and wins, so the
    /// stations are found only through Lotse's file, which includes
    /// ~/.ssh/config, which here includes the one of the test servers.
    #[test]
    #[ignore = "needs a display and the local ssh servers"]
    fn sshd_chain_only_in_lotse_logs_in_through_jump_hosts() {
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let servers = std::env::var("LOTSE_TEST_SSHD").expect("servers");
        let ssh_config = home.join(".ssh/config");
        let text = std::fs::read_to_string(&ssh_config).expect("config");
        std::fs::write(&ssh_config, format!("Include {servers}/config\n{text}")).expect("write");
        let sessions = home.join(".ssh/lotse_config.d");
        std::fs::create_dir_all(&sessions).expect("dir");
        std::fs::write(
            sessions.join("onlylotse.conf"),
            "# Managed by Lotse.\nHost onlylotse\n    Port 3403\n    ProxyJump c1,c2\n    \
             LogLevel INFO\n    RemoteCommand echo ready; exec cat\n",
        )
        .expect("session");
        let config_dir = paths().config();
        let note = lotse_core::store::keep_ssh_config(&config_dir, platform::ssh_config_path)
            .expect("only in Lotse");
        assert_eq!(note, None);
        let own = lotse_core::ssh::own_config().expect("own configuration");
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let (flag, own) = (flag.clone(), own.clone());
            glib::spawn_future_local(async move {
                let page = open_shared(&window, "onlylotse").await;
                let command = {
                    let open = window.open.borrow();
                    let session = open.iter().find(|s| s.page == page).expect("tab");
                    session.command.borrow().clone().expect("command")
                };
                let argv = &command.argv;
                assert_eq!(argv[1..3], ["-F".to_owned(), own.clone()], "{argv:?}");
                let proxy = argv
                    .iter()
                    .find(|a| a.starts_with("ProxyCommand=env --ignore-signal=HUP"))
                    .expect("proxy");
                assert!(proxy.contains(&format!("-F '{own}'")), "{proxy}");
                assert_eq!(window.status_target.label(), "c1 → c2 → 127.0.0.1:3403");
                close_tab(&window, &page);
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
        // The settings still say "Only in Lotse", ~/.ssh/config got no line.
        let settings =
            std::fs::read_to_string(config_dir.join("lotse/settings.toml")).expect("settings");
        assert!(
            settings.contains("ssh_config_include = false"),
            "{settings}"
        );
        let after = std::fs::read_to_string(&ssh_config).expect("config");
        assert!(!after.contains("lotse_config.d"), "{after}");
    }

    /// Run with: scripts/ui-test.sh. What went wrong on the way through an
    /// SSH gateway is told apart: the gateway does not answer, it refuses
    /// the login, it cannot reach the desktop.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_gateway_failures_are_told_apart() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                into_the_tree(&window, &["shell"]).await;
                let host = |user: Option<&str>, port: u16| {
                    let user = user.map(|u| format!("{u}@")).unwrap_or_default();
                    way(&[&format!("{user}127.0.0.1:{port}")])
                };
                let cases = [
                    (host(None, 3398), 5900, "cannot be reached"),
                    (host(Some("lotse-nobody"), 3391), 5900, "refused the login"),
                    (way(&["shell"]), 3398, "cannot reach 127.0.0.1:3398"),
                    // A word that is no session goes to ssh as a host, as
                    // with ssh -J (here the test configuration makes it
                    // 127.0.0.1).
                    (way(&["nowhere"]), 3398, "cannot reach 127.0.0.1:3398"),
                ];
                for (gateway, port, said) in cases {
                    let tab = window.open_vnc("127.0.0.1", port, Some(&gateway), "desk", None);
                    until(said, || {
                        tab.message_text().is_some_and(|text| text.contains(said))
                    })
                    .await;
                    // A tab with an error holds no master of other tabs back.
                    assert!(!ssh_masters::tests::is_waiting(), "{said}");
                    let page = window.tabs.selected_page().expect("page");
                    window.tabs.close_page(&page);
                }
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. Closing the last tab ends a master at once, even
    /// if the remote program would go on; other aliases of the host count as well.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_master_ends_with_its_last_tab() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let first = open_shared(&window, "shell").await;
                let second = open_shared(&window, "same").await;
                let third = open_shared(&window, "stubborn").await;
                assert_eq!(control_sockets(false).len(), 1);
                close_tab(&window, &first);
                close_tab(&window, &third);
                glib::timeout_future(Duration::from_millis(1500)).await;
                assert_eq!(control_sockets(false).len(), 1);
                assert!(platform::select_text(&shown(&second)).contains("ready"));
                let start = Instant::now();
                let pids = master_pids();
                assert_eq!(pids.len(), 1);
                close_tab(&window, &second);
                until("end", || {
                    control_sockets(true).is_empty() && !running(&pids)
                })
                .await;
                ssh_masters::wait_until_idle().await;
                // Other instances can share connections again.
                drop(other_instance());
                // Not by ControlPersist.
                assert!(start.elapsed() < Duration::from_secs(4));
                // A new tab right after that gets a connection of its own.
                let again = open_shared(&window, "shell").await;
                close_tab(&window, &again);
                let next = open_shared(&window, "shell").await;
                assert_eq!(control_sockets(false).len(), 1);
                glib::timeout_future(Duration::from_millis(500)).await;
                let text = platform::select_text(&shown(&next));
                assert!(!text.contains("Process ended"), "{text}");
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
        assert!(control_sockets(true).is_empty());
    }

    /// Ends the program in some way while two masters run, one of them with a
    /// remote program that would go on.
    fn masters_are_gone_after(end: impl Fn(&MainWindow) + Copy + 'static) {
        let ended = Rc::new(Cell::new(None));
        let pids: Rc<RefCell<Vec<u32>>> = Rc::default();
        let (start, known) = (ended.clone(), pids.clone());
        run_with_ssh(move |window| {
            let (start, known) = (start.clone(), known.clone());
            glib::spawn_future_local(async move {
                open_shared(&window, "stubborn").await;
                open_shared(&window, "other-port").await;
                assert_eq!(control_sockets(false).len(), 2);
                *known.borrow_mut() = master_pids();
                start.set(Some(Instant::now()));
                end(&window);
            });
        });
        // The program has returned, so they have to be gone right now.
        assert!(control_sockets(true).is_empty());
        // The socket goes a moment before its process.
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(pids.borrow().len(), 2);
        assert!(!running(&pids.borrow()));
        let start = ended.get().expect("ended");
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    fn raise(signal: i32) {
        // SAFETY: a signal to this very process, which handles it.
        unsafe { libc::kill(libc::getpid(), signal) };
    }

    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_end_with_the_window() {
        masters_are_gone_after(|window| window.window.close());
    }

    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_end_with_sigint() {
        masters_are_gone_after(|_| raise(libc::SIGINT));
    }

    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_end_with_sigterm() {
        masters_are_gone_after(|_| raise(libc::SIGTERM));
    }

    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_end_with_sighup() {
        masters_are_gone_after(|_| raise(libc::SIGHUP));
    }

    /// What a crashed run left behind: a master and a socket without one.
    fn leave_orphans() {
        let dir = glib::user_runtime_dir().join("lotse");
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .expect("mode");
        let path = format!("ControlPath=\"{}/%C\"", dir.display());
        let status = std::process::Command::new("ssh")
            .args([
                "-o",
                "ControlMaster=auto",
                "-o",
                &path,
                "-o",
                "ControlPersist=10",
                "-f",
                "--",
                "stubborn",
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        assert!(status.expect("ssh").success());
        let dead = dir.join("0123456789abcdef0123456789abcdef01234567");
        drop(std::os::unix::net::UnixListener::bind(dead).expect("socket"));
        drop(std::os::unix::net::UnixListener::bind(dir.join("keep")).expect("socket"));
        assert_eq!(
            (control_sockets(false).len(), control_sockets(true).len()),
            (1, 2)
        );
    }

    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_orphans_are_removed_at_the_start() {
        leave_orphans();
        let pids = master_pids();
        assert!(pids.len() == 1 && running(&pids));
        run_with_ssh(|window| {
            glib::spawn_future_local(async move {
                until("cleanup", || control_sockets(true).is_empty()).await;
                window.window.close();
            });
        });
        assert!(!running(&pids));
        // Not one of ours, by its name.
        let keep = glib::user_runtime_dir().join("lotse/keep");
        assert!(keep.exists());
    }

    /// Holds the lock as another instance does.
    fn other_instance() -> std::fs::File {
        use std::os::fd::AsRawFd;
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(glib::user_runtime_dir().join("lotse/lock"))
            .expect("lock");
        // SAFETY: an all-zero flock is valid; it is filled in and only read.
        let rc = unsafe {
            let mut lock: libc::flock = std::mem::zeroed();
            lock.l_type = libc::F_RDLCK as libc::c_short;
            libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &lock)
        };
        assert_eq!(rc, 0);
        file
    }

    /// Ending the program while another instance runs leaves its masters usable.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_of_another_instance_outlive_this_one() {
        leave_orphans();
        let other = other_instance();
        run_with_ssh(|window| {
            glib::timeout_add_local_once(Duration::from_secs(1), move || window.window.close());
        });
        assert_eq!(control_sockets(false).len(), 1);
        drop(other);
    }

    /// As with a logout, or a terminal that closes.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_end_with_several_signals_at_once() {
        masters_are_gone_after(|_| {
            for signal in [libc::SIGTERM, libc::SIGHUP, libc::SIGHUP, libc::SIGINT] {
                raise(signal);
            }
        });
    }

    /// No window opens any more, and none is left.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_no_new_window_after_a_signal() {
        masters_are_gone_after(|window| {
            let app = window.window.application().expect("application");
            let app = app.downcast::<adw::Application>().expect("application");
            raise(libc::SIGTERM);
            glib::timeout_add_local_once(Duration::from_millis(20), move || {
                super::activate(&app);
                assert!(app.windows().is_empty());
            });
        });
    }

    /// Not a way that Lotse uses itself.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_end_with_a_destroyed_window() {
        masters_are_gone_after(|window| window.window.destroy());
    }

    /// A close request would only close the dialog.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_end_with_a_signal_despite_a_dialog() {
        masters_are_gone_after(|window| {
            adw::AlertDialog::new(Some("question"), None).present(Some(&window.window));
            glib::timeout_add_local_once(Duration::from_millis(500), || raise(libc::SIGTERM));
        });
    }

    /// Nothing is left to do, but the second signal ends whatever is still going on.
    #[test]
    #[ignore = "needs a display"]
    fn the_second_signal_ends_the_process() {
        const CHILD: &str = "LOTSE_TEST_SIGNAL_CHILD";
        if std::env::var_os(CHILD).is_some() {
            platform::watch_end_signals(|| ());
            for signal in [libc::SIGTERM, libc::SIGHUP, libc::SIGTERM, libc::SIGINT] {
                raise(signal);
                settle(100);
            }
            settle(1200);
            raise(libc::SIGHUP);
            settle(100);
            println!("still there");
            raise(libc::SIGINT);
            settle(1000);
            return;
        }
        let name = "window::tests::the_second_signal_ends_the_process";
        let out = std::process::Command::new(std::env::current_exe().expect("program"))
            .args(["--ignored", "--exact", name, "--nocapture"])
            .env(CHILD, "1")
            .output()
            .expect("child");
        assert!(String::from_utf8_lossy(&out.stdout).contains("still there"));
        assert_eq!(out.status.code(), Some(128 + libc::SIGINT));
    }

    /// As with nohup.
    #[test]
    #[ignore = "changes how the process handles signals"]
    fn ignored_signals_stay_ignored() {
        // SAFETY: the test runs alone in its process.
        unsafe { libc::signal(libc::SIGHUP, libc::SIG_IGN) };
        let asked = Rc::new(Cell::new(0));
        let count = asked.clone();
        platform::watch_end_signals(move || count.set(count.get() + 1));
        raise(libc::SIGHUP);
        settle(200);
        assert_eq!(asked.get(), 0);
        raise(libc::SIGTERM);
        settle(200);
        assert_eq!(asked.get(), 1);
    }

    /// The program still ends if the masters cannot be ended in time.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_end_has_a_time_limit() {
        let start = Rc::new(Cell::new(None));
        let set = start.clone();
        run_with_ssh(move |window| {
            let set = set.clone();
            glib::spawn_future_local(async move {
                ssh_masters::wait_until_idle().await;
                // Work that never ends.
                ssh_masters::tests::set_busy(true);
                set.set(Some(Instant::now()));
                window.window.close();
            });
        });
        let time = start.get().expect("start").elapsed();
        assert!(time < Duration::from_secs(9), "{time:?}");
    }

    /// Also if ending the masters itself takes too long.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_end_does_not_wait_for_a_stuck_thread() {
        let start = Rc::new(Cell::new(None));
        let set = start.clone();
        run_with_ssh(move |window| {
            let set = set.clone();
            glib::spawn_future_local(async move {
                ssh_masters::wait_until_idle().await;
                set.set(Some(Instant::now()));
                ssh_masters::tests::shut_down_slowly(Duration::from_secs(20));
                window.window.close();
            });
        });
        let time = start.get().expect("start").elapsed();
        assert!(
            time > Duration::from_secs(1) && time < Duration::from_secs(10),
            "{time:?}"
        );
    }

    /// The window is gone, the program still ends its masters, and the user starts
    /// it again: the new window's connections are not ended with the old ones.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_new_window_during_the_end_keeps_its_connections() {
        let done = Rc::new(Cell::new(false));
        let (flag, count) = (done.clone(), Cell::new(0));
        run_with_ssh(move |window| {
            count.set(count.get() + 1);
            let (first, flag) = (count.get() == 1, flag.clone());
            glib::spawn_future_local(async move {
                if first {
                    open_shared(&window, "stubborn").await;
                    let app = window.window.application().expect("application");
                    window.window.close();
                    // New SSH tabs wait from here on.
                    assert!(!ssh_masters::tests::is_idle());
                    app.activate();
                } else {
                    let page = open_shared(&window, "shell").await;
                    let pids = master_pids();
                    glib::timeout_future(Duration::from_secs(3)).await;
                    assert!(pids.len() == 1 && running(&pids));
                    let text = platform::select_text(&shown(&page));
                    assert!(!text.contains("Process ended"), "{text}");
                    flag.set(true);
                    window.window.close();
                }
            });
        });
        assert!(done.get() && control_sockets(true).is_empty());
    }

    /// The dot shows a connection that answers, not a process that runs.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_dot_follows_the_connection() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                // Its ssh waits for a connection that never comes.
                window.open_ssh(&Target::alias("waiting"));
                until("path", ssh_masters::tests::is_known).await;
                glib::timeout_future(Duration::from_secs(5)).await;
                let open = window.open.borrow().len();
                assert_eq!(open, 2);
                assert!(window.open.borrow()[1].running.get());
                assert!(window.sessions.running_aliases().is_empty());
                assert!(window.status_dot.has_css_class("status-off"));

                let page = open_shared(&window, "shell").await;
                until("dot", || window.sessions.running_aliases() == ["shell"]).await;
                assert!(!window.status_dot.has_css_class("status-off"));
                // The connection hangs while its process is still there.
                let pids = master_pids();
                assert_eq!(pids.len(), 1);
                let signal = |signal| {
                    // SAFETY: a signal for a process that this test started.
                    assert_eq!(unsafe { libc::kill(pids[0] as libc::pid_t, signal) }, 0);
                };
                // Also if the test fails: a stopped master would hold up the cleanup.
                struct Resume(libc::pid_t);
                impl Drop for Resume {
                    fn drop(&mut self) {
                        // SAFETY: a signal for a process that this test started.
                        unsafe { libc::kill(self.0, libc::SIGCONT) };
                    }
                }
                let resume = Resume(pids[0] as libc::pid_t);
                signal(libc::SIGSTOP);
                until("no dot", || window.sessions.running_aliases().is_empty()).await;
                assert!(window.open.borrow()[2].running.get());
                drop(resume);
                until("dot", || window.sessions.running_aliases() == ["shell"]).await;
                close_tab(&window, &page);
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// SFTP runs on the connection of the tab: the server sees one login.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_sftp_uses_the_shared_connection() {
        use crate::sftp::{Client, Error};
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let page = open_shared(&window, "shell").await;
                let path = control_sockets(false).pop().expect("socket");
                let argv = platform::ssh().sftp_command(&path).expect("command");
                let command = argv.clone();
                // Only the directory of this test run is looked at.
                let dir = std::env::var("LOTSE_TEST_SSHD").expect("server");
                let listed = dir.clone().into_bytes();
                let (client, start, entries) = io::run(async move {
                    let client = Client::connect(&command).await.expect("connect");
                    let start = client.real_path(b".").await.expect("start");
                    let entries = client.list(&listed).await.expect("list");
                    (client, start, entries)
                })
                .await
                .expect("run");
                assert!(start.starts_with(b"/"));
                for name in [&b"sshd_config"[..], b"host_key", b"authorized"] {
                    assert!(entries.iter().any(|e| e.name == name), "{name:?}");
                }
                let log = dir + "/log";
                let logins = || {
                    std::fs::read_to_string(&log)
                        .expect("log")
                        .matches("Accepted ")
                        .count()
                };
                assert_eq!(logins(), 1);
                // It goes away with the connection, and nothing new is opened.
                close_tab(&window, &page);
                until("end", || control_sockets(true).is_empty()).await;
                let (gone, again) = io::run(async move {
                    let gone = client.real_path(b".").await;
                    (gone, Client::connect(&argv).await.err())
                })
                .await
                .expect("run");
                assert_eq!(gone, Err(Error::Closed));
                assert!(again.is_some());
                assert_eq!(logins(), 1);
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Whether something answers on a port of this computer, and whether it is
    /// the ssh server of the tests.
    async fn knock(port: u16) -> Option<bool> {
        let asked = gio::spawn_blocking(move || {
            use std::io::Read;
            let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
            let time = Duration::from_secs(2);
            let mut stream = std::net::TcpStream::connect_timeout(&address, time).ok()?;
            stream.set_read_timeout(Some(time)).ok()?;
            let mut start = [0; 4];
            Some(stream.read_exact(&mut start).is_ok() && &start == b"SSH-")
        });
        asked.await.expect("thread")
    }

    /// Tunnels of the overview, in all three directions: on the connection
    /// of a tab, and on the same connection after the tab has gone; those
    /// that start with every connection; and the file that keeps them. Run
    /// with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_tunnels_start_stop_and_come_back() {
        use crate::tunnel_editor::TunnelEditor;
        use lotse_core::tunnels::{Kind, Saved, Tunnel};
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let file = glib::user_config_dir().join("lotse/tunnels.toml");
                let text = || std::fs::read_to_string(&file).unwrap_or_default();
                let page = open_shared(&window, "shell").await;
                assert!(window.tunnel_button.is_sensitive());
                let path = control_sockets(false).pop().expect("socket");
                let dialog = window.show_tunnels().expect("dialog");
                let list = dialog.list().clone();
                forwards::load(false).await;
                until("empty", || list.empty_shown()).await;
                let sessions = vec!["shell".to_owned()];

                // What is typed is checked before ssh sees it.
                let editor = TunnelEditor::new(&sessions, None, None);
                editor.type_in("99999", "127.0.0.1", "3391");
                assert!(!editor.can_save());
                let wrong = "A port is a number from 1 to 65535.".to_owned();
                assert_eq!(editor.port_note(), Some((wrong, true)));
                editor.type_in("3393", "-oProxyCommand=x", "1");
                assert!(!editor.can_save());
                assert_eq!(editor.marked_wrong(), (false, true));
                editor.type_in("3393", "127.0.0.1", "3391");
                assert!(editor.can_save() && editor.target_asked());
                editor.set_kind(Kind::Dynamic);
                editor.type_in("3394", "", "");
                assert!(editor.can_save() && !editor.target_asked());
                editor.close();

                let (local, proxy, remote) = (
                    "localhost:3393 \u{2192} shell \u{2192} 127.0.0.1:3391",
                    "localhost:3394 \u{2192} shell \u{2192} any host",
                    "shell (localhost:3395) \u{2192} this computer \u{2192} 127.0.0.1:3391",
                );
                let keep = |kind, listen: &str, target: &str| {
                    let tunnel = Tunnel::parse(kind, listen, target).expect("tunnel");
                    assert!(forwards::put(None, Saved::new("shell", tunnel.clone())));
                    tunnel
                };
                // Kept, but never started unasked.
                keep(Kind::Local, "3393", "127.0.0.1:3391");
                until("saved", || text().matches("[[tunnel]]").count() == 1).await;
                until("row", || list.shown_rows().len() == 1).await;
                assert_eq!(list.dot_of(local), "tunnel-stopped");
                assert_eq!(knock(3393).await, None);
                list.press_toggle(local);
                until("local", || list.dot_of(local) == "tunnel-running").await;
                assert_eq!(knock(3393).await, Some(true));
                // On the connection of the tab, not on one of its own.
                assert_eq!(control_sockets(false), std::slice::from_ref(&path));
                assert_eq!(list.message_text(), None);

                // A port that is taken on this computer: said with the program,
                // as a note only.
                let taken = [
                    std::net::TcpListener::bind("127.0.0.1:3396").ok(),
                    std::net::TcpListener::bind("[::1]:3396").ok(),
                ];
                assert!(taken[0].is_some());
                let editor = TunnelEditor::new(&sessions, None, None);
                editor.type_in("3396", "127.0.0.1", "3391");
                until("note", || editor.port_note().is_some()).await;
                let (note, error) = editor.port_note().expect("note");
                assert!(
                    note.starts_with("Port 3396 is in use by ") && !error,
                    "{note}"
                );
                assert!(
                    note.contains(&format!("(process {})", std::process::id())),
                    "{note}"
                );
                assert!(editor.can_save());
                editor.press_save();
                let busy = "localhost:3396 \u{2192} shell \u{2192} 127.0.0.1:3391";
                until("row", || list.shown_rows().len() == 2).await;
                list.press_toggle(busy);
                until("failed", || list.dot_of(busy) == "tunnel-failed").await;
                let rows = list.shown_rows();
                let row = rows.iter().find(|r| r.0 == busy).expect("row");
                assert!(row.1.contains("Port 3396 is in use by "), "{row:?}");
                assert_eq!(row.2, "Failed");
                drop(taken);
                // The same tunnel once more is not kept a second time.
                let again = TunnelEditor::new(&sessions, None, None);
                again.type_in("3396", "127.0.0.1", "3391");
                again.press_save();
                assert_eq!(
                    again.message_text().as_deref(),
                    Some("This tunnel is kept already.")
                );
                again.close();
                assert_eq!(list.shown_rows().len(), 2);
                // The port that its own running tunnel holds is no news.
                let editor = list.press_edit(local);
                glib::timeout_future(Duration::from_millis(500)).await;
                assert_eq!(editor.port_note(), None);
                editor.close();
                list.delete_now(busy);
                until("deleted", || list.shown_rows().len() == 1).await;
                assert!(!text().contains("3396"));

                // A proxy and a port on the side of the server.
                keep(Kind::Dynamic, "3394", "");
                let r = keep(Kind::Remote, "3395", "127.0.0.1:3391");
                until("rows", || list.shown_rows().len() == 3).await;
                until("saved", || text().matches("[[tunnel]]").count() == 3).await;
                assert!(!text().contains("auto"));
                list.press_toggle(proxy);
                list.press_toggle(remote);
                until("both", || {
                    list.dot_of(proxy) == "tunnel-running"
                        && list.dot_of(remote) == "tunnel-running"
                })
                .await;
                assert_eq!(knock(3394).await, Some(false));
                assert_eq!(knock(3395).await, Some(true));
                assert_eq!(forwards::active(&path).len(), 3);

                // Changed while it runs: it runs on as it is now, and back.
                let editor = list.press_edit(local);
                editor.type_in("3397", "127.0.0.1", "3391");
                editor.press_save();
                let moved = "localhost:3397 \u{2192} shell \u{2192} 127.0.0.1:3391";
                until("moved", || list.dot_of(moved) == "tunnel-running").await;
                assert_eq!(knock(3393).await, None);
                assert_eq!(knock(3397).await, Some(true));
                let editor = list.press_edit(moved);
                editor.type_in("3393", "127.0.0.1", "3391");
                editor.press_save();
                until("back", || list.dot_of(local) == "tunnel-running").await;
                assert_eq!(knock(3397).await, None);
                assert_eq!(knock(3393).await, Some(true));

                // The proxy alone: its forwarding ends on the connection that
                // stays, the others go on.
                list.press_toggle(proxy);
                until("proxy stopped", || list.dot_of(proxy) == "tunnel-stopped").await;
                assert_eq!(knock(3394).await, None);
                assert_eq!(knock(3395).await, Some(true));
                assert_eq!(control_sockets(false), std::slice::from_ref(&path));
                list.press_toggle(proxy);
                until("proxy again", || list.dot_of(proxy) == "tunnel-running").await;
                assert_eq!(knock(3394).await, Some(false));

                // Stopping ends the forwarding; the tunnel stays in the list.
                list.press_toggle(local);
                until("stopped", || list.dot_of(local) == "tunnel-stopped").await;
                assert_eq!(knock(3393).await, None);
                assert_eq!(knock(3395).await, Some(true));

                // The tab goes; the tunnels of the overview stay on the same
                // connection, longer than it stays for tabs (ControlPersist).
                close_tab(&window, &page);
                glib::timeout_future(Duration::from_secs(12)).await;
                assert_eq!(control_sockets(false), std::slice::from_ref(&path));
                assert_eq!(knock(3394).await, Some(false));
                assert_eq!(knock(3395).await, Some(true));
                // With the last of them the connection goes.
                list.press_toggle(proxy);
                list.press_toggle(remote);
                until("end", || control_sockets(true).is_empty()).await;
                assert!(forwards::active(&path).is_empty());
                assert_eq!((knock(3394).await, knock(3395).await), (None, None));
                until("shown", || list.dot_of(remote) == "tunnel-stopped").await;

                // With every connection of the session, as before.
                let auto = Saved {
                    auto: true,
                    ..Saved::new("shell", r.clone())
                };
                assert!(forwards::put(Some(("shell", &r)), auto));
                until("automatic", || text().contains("auto = true")).await;
                let page = open_shared(&window, "shell").await;
                until("automatic start", || !forwards::active(&path).is_empty()).await;
                assert_eq!(knock(3395).await, Some(true));
                assert_eq!(knock(3394).await, None);
                until("running", || list.dot_of(remote) == "tunnel-running").await;
                assert_eq!(list.dot_of(proxy), "tunnel-stopped");
                // A second tab on the connection does not start it again: that
                // is done once per connection.
                list.press_toggle(remote);
                until("remote ended", || list.dot_of(remote) == "tunnel-stopped").await;
                let second = open_shared(&window, "shell").await;
                assert_eq!(control_sockets(false).len(), 1);
                glib::timeout_future(Duration::from_secs(5)).await;
                assert_eq!(knock(3395).await, None);
                assert!(forwards::active(&path).is_empty());
                close_tab(&window, &second);
                // Forgetting a tunnel and keeping it again does not bring
                // its start with every connection back.
                let kept = text().matches("[[tunnel]]").count();
                assert!(forwards::forget_saved("shell", &r));
                until("forgotten", || !text().contains("auto")).await;
                assert!(forwards::put(None, Saved::new("shell", r.clone())));
                forwards::settled().await;
                until("kept again", || {
                    text().matches("[[tunnel]]").count() == kept
                })
                .await;
                assert!(!text().contains("auto"));
                // "Start with Lotse" is a key of its own.
                list.set_start_with(proxy, true);
                until("on start", || text().contains("on-start = true")).await;
                until("checked", || {
                    list.start_with(proxy) == ("Start with Lotse".to_owned(), true)
                })
                .await;
                list.set_start_with(proxy, false);
                until("off", || !text().contains("on-start")).await;

                // The file stays the user's own. What is written into it by
                // hand is taken over with "Refresh" and survives a change made
                // in the program, with its comments and what Lotse cannot use.
                let by_hand = concat!(
                    "\n# by hand\n[[tunnel]]\nsession = \"shell\"   # the test server\n",
                    "kind = \"dynamic\"\nlisten = 3396\n\n",
                    "[[tunnel]]\nsession = \"shell\"\nkind = \"sideways\"\nlisten = 1\n",
                );
                let own = format!("# my tunnels\n\n{}{by_hand}", text());
                let before = forwards::saved("shell").len();
                std::fs::write(&file, &own).expect("write");
                WidgetExt::activate_action(&window.window, "win.reload-sessions", None)
                    .expect("action");
                until("taken over", || {
                    forwards::saved("shell").len() == before + 1
                })
                .await;
                let notes = forwards::notes();
                let line = own.lines().count() - 3;
                let place = format!("{}:{line}: ", file.display());
                assert!(
                    notes.len() == 1 && notes[0].starts_with(&place),
                    "{notes:?}"
                );
                let extra = Tunnel::parse(Kind::Dynamic, "3398", "").expect("tunnel");
                assert!(forwards::put(None, Saved::new("shell", extra.clone())));
                until("added", || forwards::saved("shell").len() == before + 2).await;
                until("written", || text().len() > own.len()).await;
                assert!(text().starts_with(&own), "{}", text());
                let by_hand = "localhost:3396 \u{2192} shell \u{2192} any host";
                until("shown", || list.dot_of(by_hand) == "tunnel-stopped").await;
                assert!(forwards::forget_saved("shell", &extra));
                until("as before", || text() == own).await;
                // Without "Refresh": what was added by hand meanwhile is neither
                // lost with the next change nor unknown after it.
                let more = "\n[[tunnel]]\nsession = \"shell\"\nkind = \"dynamic\"\nlisten = 3397\n";
                std::fs::write(&file, format!("{own}{more}")).expect("write");
                assert_eq!(forwards::saved("shell").len(), before + 1);
                assert!(forwards::put(None, Saved::new("shell", extra.clone())));
                until("both", || forwards::saved("shell").len() == before + 3).await;
                assert!(text().starts_with(&format!("{own}{more}")), "{}", text());
                assert!(forwards::forget_saved("shell", &extra));
                until("without it", || text() == format!("{own}{more}")).await;
                // A change that the file cannot take is said and not made.
                let inline = "tunnel = [{ session = 'shell', kind = 'dynamic', listen = 3397 }]\n";
                std::fs::write(&file, inline).expect("write");
                list.set_start_with(proxy, true);
                until("refused", || {
                    list.message_text()
                        .is_some_and(|m| m.contains("[[tunnel]]"))
                })
                .await;
                assert_eq!(text(), inline);
                assert_eq!(forwards::saved("shell").len(), 1);
                // The next one works once the file can take it.
                std::fs::write(&file, format!("{own}{more}")).expect("write");
                assert!(forwards::put(None, Saved::new("shell", extra.clone())));
                until("taken", || text().contains("listen = 3398")).await;
                assert!(forwards::forget_saved("shell", &extra));
                until("back", || text() == format!("{own}{more}")).await;
                std::fs::write(&file, inline).expect("write");
                forwards::load(true).await;
                assert_eq!(forwards::saved("shell").len(), 1);
                // A file that cannot be read is said so and never overwritten.
                std::fs::write(&file, "not toml").expect("write");
                forwards::load(true).await;
                let third = "localhost:3397 \u{2192} shell \u{2192} any host";
                until("row", || list.shown_rows().len() == 1).await;
                list.set_start_with(third, true);
                let message = list.message_text().expect("message");
                assert!(message.contains("tunnels.toml"), "{message}");
                // Nor is a tunnel kept for a name that the file could not hold.
                assert!(!forwards::put(None, Saved::new("a\nb", extra.clone())));
                glib::timeout_future(Duration::from_millis(300)).await;
                assert_eq!(text(), "not toml");
                dialog.close();
                std::fs::remove_file(&file).expect("remove");
                forwards::load(true).await;

                // The overview is there without an SSH tab as well.
                window.open_local_terminal();
                assert!(window.tunnel_button.is_sensitive());
                window.show_tunnels().expect("dialog").close();
                close_tab(&window, &page);
                until("end", || control_sockets(true).is_empty()).await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// A server of the test that sends back what it gets, on 127.0.0.1.
    fn echo_server() -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("address").port();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut back = stream;
                    let Ok(mut from) = back.try_clone() else {
                        return;
                    };
                    let _ = std::io::copy(&mut from, &mut back);
                });
            }
        });
        port
    }

    /// Sends a word through a port and returns what comes back; first the
    /// handshake of a SOCKS5 proxy to 127.0.0.1:`socks`, if given.
    async fn through(port: u16, socks: Option<u16>) -> Option<String> {
        let asked = gio::spawn_blocking(move || {
            use std::io::{Read, Write};
            let time = Duration::from_secs(3);
            let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
            let mut stream = std::net::TcpStream::connect_timeout(&address, time).ok()?;
            stream.set_read_timeout(Some(time)).ok()?;
            if let Some(to) = socks {
                stream.write_all(&[5, 1, 0]).ok()?;
                let mut chosen = [0; 2];
                stream.read_exact(&mut chosen).ok()?;
                if chosen != [5, 0] {
                    return None;
                }
                let [high, low] = to.to_be_bytes();
                stream
                    .write_all(&[5, 1, 0, 1, 127, 0, 0, 1, high, low])
                    .ok()?;
                let mut reply = [0; 10];
                stream.read_exact(&mut reply).ok()?;
                if reply[1] != 0 {
                    return None;
                }
            }
            stream.write_all(b"lotse").ok()?;
            let mut back = [0; 5];
            stream.read_exact(&mut back).ok()?;
            Some(String::from_utf8_lossy(&back).into_owned())
        });
        asked.await.ok().flatten()
    }

    /// Each kind of tunnel without any tab: the drawing takes over what is
    /// typed, data goes through, the port listens on the side that the kind
    /// says (so that -L and -R cannot be mixed up), and the connection goes
    /// with the last tunnel and with Lotse. Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_tunnels_of_each_kind_carry_data_without_a_tab() {
        use crate::tunnel_editor::TunnelEditor;
        use lotse_core::tunnels::Kind;
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        let echo = echo_server();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let dialog = window.show_tunnels().expect("dialog");
                let list = dialog.list().clone();
                forwards::load(false).await;
                let sessions = vec!["other-port".to_owned(), "shell".to_owned()];
                let target = format!("127.0.0.1:{echo}");
                let has = |labels: &[String], text: &str| labels.iter().any(|l| l == text);

                // Local: the drawing names this computer first.
                let editor = TunnelEditor::new(&sessions, None, None);
                editor.set_session("shell");
                editor.set_kind(Kind::Local);
                editor.type_in("3393", "127.0.0.1", &echo.to_string());
                let labels = editor.drawn_labels();
                assert_eq!(labels[0], "This computer", "{labels:?}");
                for text in ["localhost:3393", "shell", target.as_str(), "SSH"] {
                    assert!(has(&labels, text), "{text} not in {labels:?}");
                }
                assert_eq!(editor.option_text(), format!("-L 3393:{target}"));
                assert_eq!(editor.listen_title(), "Local port");
                assert!(
                    editor
                        .purpose_text()
                        .contains("as if it ran on this computer")
                );
                assert!(editor.usage_text().contains("localhost:3393"));
                // What is typed changes the drawing at once.
                editor.type_in("3399", "127.0.0.1", &echo.to_string());
                assert!(has(&editor.drawn_labels(), "localhost:3399"));
                editor.set_session("other-port");
                assert!(has(&editor.drawn_labels(), "other-port"));
                editor.set_session("shell");
                editor.type_in("3393", "127.0.0.1", &echo.to_string());
                editor.set_name("Echo here");
                editor.press_save();

                // Remote: the server comes first, with the port.
                let editor = TunnelEditor::new(&sessions, None, None);
                editor.set_session("shell");
                editor.set_kind(Kind::Remote);
                editor.type_in("3395", "127.0.0.1", &echo.to_string());
                let labels = editor.drawn_labels();
                assert_eq!(labels[0], "shell", "{labels:?}");
                assert!(has(&labels, "localhost:3395") && has(&labels, "This computer"));
                assert_eq!(editor.option_text(), format!("-R 3395:{target}"));
                assert_eq!(editor.listen_title(), "Port on the server");
                // On all addresses, with the note that the network reaches it.
                editor.set_bind_all(true);
                assert_eq!(editor.option_text(), format!("-R '*:3395:{target}'"));
                assert!(
                    editor
                        .bind_note()
                        .is_some_and(|n| n.contains("GatewayPorts"))
                );
                editor.set_bind_all(false);
                assert_eq!(editor.bind_note(), None);
                editor.press_save();

                // Dynamic: two stations, no target.
                let editor = TunnelEditor::new(&sessions, None, None);
                editor.set_session("shell");
                editor.set_kind(Kind::Dynamic);
                editor.type_in("3394", "", "");
                assert!(!editor.target_asked());
                assert_eq!(editor.drawn().0.len(), 2);
                assert!(has(&editor.drawn_labels(), "Any host"));
                assert_eq!(editor.option_text(), "-D 3394");
                editor.set_bind_all(true);
                assert_eq!(editor.option_text(), "-D '*:3394'");
                assert!(editor.bind_note().is_some_and(|n| n.contains("network")));
                editor.set_bind_all(false);
                // Below 1024: a note, and it can be saved all the same.
                editor.type_in("1023", "", "");
                let (note, error) = editor.port_note().expect("note");
                assert!(note.contains("1024") && !error, "{note}");
                assert!(editor.can_save());
                editor.type_in("3394", "", "");
                editor.press_save();

                let (local, remote, proxy) = (
                    "Echo here",
                    format!("shell (localhost:3395) \u{2192} this computer \u{2192} {target}"),
                    "localhost:3394 \u{2192} shell \u{2192} any host".to_owned(),
                );
                until("rows", || list.shown_rows().len() == 3).await;
                assert!(control_sockets(false).is_empty());
                for title in [local, remote.as_str(), proxy.as_str()] {
                    list.press_toggle(title);
                    // Until it runs or failed; a failure names its reason.
                    until(title, || {
                        ["tunnel-running", "tunnel-failed"].contains(&list.dot_of(title).as_str())
                    })
                    .await;
                    assert_eq!(
                        list.dot_of(title),
                        "tunnel-running",
                        "{:?}",
                        list.shown_rows()
                    );
                }
                // One connection for the session, without a tab.
                assert_eq!(control_sockets(false).len(), 1);
                assert!(window.open.borrow().iter().all(|s| !s.is_ssh()));
                assert_eq!(through(3393, None).await.as_deref(), Some("lotse"));
                assert_eq!(through(3395, None).await.as_deref(), Some("lotse"));
                assert_eq!(through(3394, Some(echo)).await.as_deref(), Some("lotse"));
                // -L listens in ssh on this side, -R in sshd on the other.
                let user = |port| forwards::port_user(port).map(|(name, _)| name);
                assert_eq!(user(3393).as_deref(), Some("ssh"));
                assert!(
                    user(3395).is_some_and(|name| name.starts_with("sshd")),
                    "{:?}",
                    user(3395)
                );
                assert_eq!(user(3394).as_deref(), Some("ssh"));
                // Longer than a connection stays for tabs.
                glib::timeout_future(Duration::from_secs(12)).await;
                assert_eq!(through(3394, Some(echo)).await.as_deref(), Some("lotse"));
                list.press_toggle(local);
                until("stopped", || list.dot_of(local) == "tunnel-stopped").await;
                assert_eq!(through(3393, None).await, None);
                assert_eq!(through(3395, None).await.as_deref(), Some("lotse"));
                dialog.close();
                flag.set(true);
                // The others end with Lotse.
                window.window.close();
            });
        });
        assert!(done.get());
        assert!(control_sockets(true).is_empty());
        for port in [3394, 3395] {
            let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
            let open = std::net::TcpStream::connect_timeout(&address, Duration::from_secs(1));
            assert!(open.is_err(), "{port} still open");
        }
    }

    /// What GLib logs in this process, while a test keeps it.
    static LOGGED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

    /// The questions of ssh for tunnels without a tab: one at a time, with
    /// the session and the station, the text as plain text; "Cancel" ends
    /// only that tunnel; the host key with its fingerprint and "No" first;
    /// and the answer is in no log, no file and no process. The two tunnels
    /// start with Lotse. Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_tunnels_ask_one_question_at_a_time() {
        use crate::askpass::tests as asked;
        let passphrase = std::env::var("LOTSE_TEST_SSHD_PASSPHRASE").expect("passphrase");
        let sshd = std::env::var("LOTSE_TEST_SSHD").expect("sshd");
        // SAFETY: no other thread runs yet. The processes that Lotse starts
        // shall not find the passphrase in their environment; with the
        // debug output of GLib on, everything that is logged is kept.
        unsafe {
            std::env::remove_var("LOTSE_TEST_SSHD_PASSPHRASE");
            std::env::set_var("G_MESSAGES_DEBUG", "all");
        }
        glib::log_set_writer_func(|_, fields| {
            let mut logged = LOGGED
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            for field in fields {
                if let Some(value) = field.value_str() {
                    logged.push_str(value);
                    logged.push('\n');
                }
            }
            glib::LogWriterOutput::Handled
        });
        let print = std::process::Command::new("ssh-keygen")
            .args(["-l", "-f", &format!("{sshd}/host_key.pub")])
            .output()
            .expect("ssh-keygen");
        let print = String::from_utf8_lossy(&print.stdout);
        let print = print
            .split_whitespace()
            .nth(1)
            .expect("fingerprint")
            .to_owned();
        let echo = echo_server();
        let file = glib::user_config_dir().join("lotse/tunnels.toml");
        std::fs::create_dir_all(file.parent().expect("dir")).expect("dir");
        let saved = format!(
            "[[tunnel]]\nsession = \"locked\"\nkind = \"local\"\nlisten = 3393\nhost = \"127.0.0.1\"\nport = {echo}\non-start = true\n\n[[tunnel]]\nsession = \"stranger\"\nname = \"Proxy\"\nkind = \"dynamic\"\nlisten = 3394\non-start = true\n"
        );
        std::fs::write(&file, saved).expect("write");
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        let secret = passphrase.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            let (print, passphrase) = (print.clone(), secret.clone());
            glib::spawn_future_local(async move {
                let locked = format!("localhost:3393 \u{2192} locked \u{2192} 127.0.0.1:{echo}");
                // The first that starts with Lotse asks first.
                until("question", || asked::shown().is_some()).await;
                let (session, station, text, fingerprint) = asked::shown().expect("shown");
                assert_eq!(
                    (session.as_str(), station.as_str()),
                    ("locked", "the server locked")
                );
                assert!(text.starts_with("Enter passphrase for key"), "{text}");
                assert_eq!(fingerprint, None);
                assert_eq!(asked::defaults(), Some(("ok".into(), "cancel".into())));
                // What the question is for, before session and station.
                let body = asked::body().expect("body");
                assert!(
                    body.starts_with("A tunnel logs in without a terminal"),
                    "{body}"
                );
                assert!(
                    body.contains("Session: locked\nStation: the server locked"),
                    "{body}"
                );
                // The other one, started meanwhile, waits behind it.
                let dialog = window.show_tunnels().expect("dialog");
                let list = dialog.list().clone();
                until("rows", || list.shown_rows().len() == 2).await;
                list.press_toggle("Proxy");
                until("waiting", || asked::waiting() == 1).await;
                assert_eq!(asked::shown().expect("shown").0, "locked");
                // "Cancel" ends only this tunnel; then the next question.
                asked::respond("", "cancel");
                until("failed", || list.dot_of(&locked) == "tunnel-failed").await;
                let rows = list.shown_rows();
                let row = rows.iter().find(|r| r.0 == locked).expect("row");
                assert!(
                    row.1.contains("The login to locked was cancelled."),
                    "{row:?}"
                );
                until("host key", || {
                    asked::shown().is_some_and(|s| s.0 == "stranger")
                })
                .await;
                let (_, station, text, fingerprint) = asked::shown().expect("shown");
                assert_eq!(station, "the server stranger");
                assert!(text.contains("authenticity of host"), "{text}");
                assert_eq!(fingerprint.as_deref(), Some(print.as_str()));
                // "No" is what Enter and Escape choose.
                assert_eq!(asked::defaults(), Some(("no".into(), "no".into())));
                asked::respond("", "no");
                until("refused", || list.dot_of("Proxy") == "tunnel-failed").await;
                let rows = list.shown_rows();
                let row = rows.iter().find(|r| r.0 == "Proxy").expect("row");
                assert!(
                    row.1.contains("The host key of stranger was not accepted."),
                    "{row:?}"
                );
                // Trusted once asked again.
                list.press_toggle("Proxy");
                until("again", || asked::shown().is_some()).await;
                asked::respond("", "yes");
                until("proxy", || list.dot_of("Proxy") == "tunnel-running").await;
                assert_eq!(through(3394, Some(echo)).await.as_deref(), Some("lotse"));
                // Stopped while it asks: the question goes, and the tunnel is
                // stopped, not failed.
                list.press_toggle(&locked);
                until("asked", || asked::shown().is_some()).await;
                until("starting", || list.dot_of(&locked) == "tunnel-starting").await;
                list.press_toggle(&locked);
                until("question gone", || asked::shown().is_none()).await;
                until("stopped", || list.dot_of(&locked) == "tunnel-stopped").await;
                // A wrong passphrase is asked again, the right one opens it.
                list.press_toggle(&locked);
                until("passphrase", || asked::shown().is_some()).await;
                asked::respond("not-the-passphrase", "ok");
                until("again", || asked::shown().is_some()).await;
                asked::respond(&passphrase, "ok");
                until("local", || list.dot_of(&locked) == "tunnel-running").await;
                assert_eq!(through(3393, None).await.as_deref(), Some("lotse"));

                // The answer is in no log, although debug output was on and
                // the questions were logged.
                let logged = LOGGED.lock().expect("log").clone();
                assert!(logged.contains("ssh asks for locked"), "{logged}");
                assert!(!logged.contains(&passphrase));
                assert!(!logged.contains("not-the-passphrase"));
                // Nor in a file of Lotse, nor in the arguments or the
                // environment of a process of its connections.
                let mut files = vec![glib::home_dir()];
                while let Some(path) = files.pop() {
                    if path.is_dir() {
                        let entries = std::fs::read_dir(&path).expect("dir");
                        files.extend(entries.flatten().map(|e| e.path()));
                    } else if let Ok(bytes) = std::fs::read(&path) {
                        let text = String::from_utf8_lossy(&bytes);
                        assert!(!text.contains(&passphrase), "{}", path.display());
                    }
                }
                let runtime = glib::user_runtime_dir().to_string_lossy().into_owned();
                let mut seen = 0;
                for process in std::fs::read_dir("/proc").expect("proc").flatten() {
                    let Ok(line) = std::fs::read(process.path().join("cmdline")) else {
                        continue;
                    };
                    let line = String::from_utf8_lossy(&line).into_owned();
                    // The ssh of the connections of Lotse, which name their
                    // socket; not the programs of the test around it.
                    let program = line.split('\0').next().unwrap_or_default();
                    let ssh = program.rsplit('/').next() == Some("ssh");
                    if !ssh || !line.contains(&runtime) {
                        continue;
                    }
                    seen += 1;
                    let environ = std::fs::read(process.path().join("environ")).unwrap_or_default();
                    let environ = String::from_utf8_lossy(&environ);
                    assert!(!line.contains(&passphrase) && !environ.contains(&passphrase));
                }
                assert!(seen >= 2, "{seen}");
                dialog.close();
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// "Cancel" sends nothing to the server: what was typed into the
    /// question stays in Lotse, and no attempt with a password, not even an
    /// empty one, reaches a server that takes passwords and logs every
    /// attempt. A password that is given does reach it, which shows that
    /// the log would see one. Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the local ssh servers"]
    fn sshd_password_cancel_sends_nothing() {
        use crate::askpass::tests as asked;
        let log = std::env::var("LOTSE_TEST_PASSWORD_LOG").expect("password log");
        let echo = echo_server();
        let file = glib::user_config_dir().join("lotse/tunnels.toml");
        std::fs::create_dir_all(file.parent().expect("dir")).expect("dir");
        let saved = format!(
            "[[tunnel]]\nsession = \"secret\"\nkind = \"local\"\nlisten = 3414\nhost = \"127.0.0.1\"\nport = {echo}\non-start = true\n"
        );
        std::fs::write(&file, saved).expect("write");
        // What the server logged: connections begun and ended, and the
        // attempts with a password, failed or accepted.
        let read = Rc::new(move || {
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            let count = |starts: &[&str]| {
                text.lines()
                    .filter(|l| starts.iter().any(|s| l.starts_with(s)))
                    .count()
            };
            let began = count(&["Connection from "]);
            let ended = count(&["Connection closed ", "Connection reset ", "Disconnected "]);
            let attempts = count(&["Failed password ", "Accepted password "]);
            (began, ended, attempts, text)
        });
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let (flag, read) = (flag.clone(), read.clone());
            glib::spawn_future_local(async move {
                let tunnel = format!("localhost:3414 \u{2192} secret \u{2192} 127.0.0.1:{echo}");
                let dialog = window.show_tunnels().expect("dialog");
                let list = dialog.list().clone();
                until("question", || asked::shown().is_some()).await;
                let (session, station, text, fingerprint) = asked::shown().expect("shown");
                assert_eq!(
                    (session.as_str(), station.as_str()),
                    ("secret", "the server secret")
                );
                assert!(text.trim_end().ends_with("password:"), "{text}");
                assert_eq!(fingerprint, None);
                // Typed, then cancelled: the tunnel fails, the server has
                // seen the connection end without any password.
                asked::respond("typed-then-cancelled", "cancel");
                until("failed", || list.dot_of(&tunnel) == "tunnel-failed").await;
                let rows = list.shown_rows();
                let row = rows.iter().find(|r| r.0 == tunnel).expect("row");
                assert!(
                    row.1.contains("The login to secret was cancelled."),
                    "{row:?}"
                );
                until("ended", || {
                    let (began, ended, _, _) = read();
                    began >= 1 && ended == began
                })
                .await;
                let (_, _, attempts, text) = read();
                assert_eq!(attempts, 0, "{text}");
                // A password that is given is seen there; a cancel after
                // it adds no attempt.
                list.press_toggle(&tunnel);
                until("asked again", || asked::shown().is_some()).await;
                asked::respond("not-a-password", "ok");
                until("attempt", || read().2 == 1).await;
                until("asked once more", || asked::shown().is_some()).await;
                asked::respond("typed-then-cancelled", "cancel");
                until("failed again", || list.dot_of(&tunnel) == "tunnel-failed").await;
                until("ended again", || {
                    let (began, ended, _, _) = read();
                    began >= 2 && ended == began
                })
                .await;
                let (_, _, attempts, text) = read();
                assert_eq!(attempts, 1, "{text}");
                dialog.close();
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// A tunnel through jump hosts: a way that breaks names its station, one
    /// that works carries the tunnel. Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and the local ssh servers"]
    fn sshd_chain_tunnels_name_the_station() {
        use lotse_core::tunnels::{Kind, Saved, Tunnel};
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                forwards::load(false).await;
                let tunnel = Tunnel::parse(Kind::Local, "3393", "127.0.0.1:3391").expect("tunnel");
                assert!(forwards::put(None, Saved::new("swapped", tunnel.clone())));
                let said = forwards::start_saved("swapped", &tunnel)
                    .await
                    .expect_err("broken");
                assert_eq!(
                    said,
                    "The way through SSH broke at station 1 of 3 (c2): it cannot reach c1 (administratively prohibited)."
                );
                assert_eq!(
                    forwards::run("swapped", &tunnel),
                    forwards::Run::Failed(said.clone())
                );
                // The way of three stations, which the last one leaves only to
                // the first server.
                let way = Tunnel::parse(Kind::Local, "3394", "127.0.0.1:3391").expect("tunnel");
                assert!(forwards::put(None, Saved::new("three", way.clone())));
                forwards::start_saved("three", &way).await.expect("started");
                assert_eq!(knock(3394).await, Some(true));
                assert_eq!(forwards::learn_jumps("three").await, ["c1", "c2"]);
                forwards::stop_saved("three", &way).await.expect("stopped");
                until("end", || control_sockets(true).is_empty()).await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Only SSH tabs have files. Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display and a stand-in ssh"]
    fn sftp_is_offered_for_ssh_tabs_only() {
        let log = std::env::var("LOTSE_TEST_SSH_LOG").expect("run through scripts/ui-test.sh");
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(500);
        // The toolbar has no SFTP button any more (step 32): the tab of the
        // rail and the action are what is left. The tab exists only while
        // the selected tab is a connected SSH session (step 39, decision
        // 275); the stand-in ssh never connects.
        assert!(!carries_action(window.window.upcast_ref(), "win.sftp"));
        let offered = || {
            let side = window.side.sftp.is_visible();
            // Never greyed out: there or not there.
            assert!(window.side.sftp.is_sensitive());
            side
        };
        // The local tab.
        assert!(!offered() && !window.shows_sftp());
        let local = window.tabs.selected_page().expect("page");
        window.show_sftp(true);
        assert!(!window.shows_sftp());
        window.sessions.activate_host("web1");
        wait_for_calls(&log, 1);
        settle(300);
        let ssh = window.tabs.selected_page().expect("page");
        // An SSH tab whose connection does not stand has no files.
        assert!(!offered() && !window.shows_sftp());
        WidgetExt::activate_action(&window.window, "win.sftp", None).expect("action");
        assert!(!window.shows_sftp());
        window.show_sftp(true);
        assert!(!window.shows_sftp() && !offered());
        assert!(window.side.sessions.is_active() && !window.side.sftp.is_active());
        assert!(window.open.borrow()[1].browser.borrow().is_none());
        // Another tab has other files, or none.
        window.tabs.set_selected_page(&local);
        settle(100);
        assert!(!offered() && !window.shows_sftp());
        assert!(window.side.sessions.is_active() && !window.side.sftp.is_active());
        WidgetExt::activate_action(&window.window, "win.rdp-test", None).expect("action");
        settle(300);
        assert_eq!(window.tabs.n_pages(), 3);
        assert!(!offered());
        window.tabs.set_selected_page(&ssh);
        settle(100);
        assert!(!offered() && !window.shows_sftp());
        window.window.close();
        settle(300);
    }

    /// Run with: scripts/ui-test.sh. "Open in Two Columns" in the sidebar
    /// of an SSH tab (GitHub issue 49): a tab of its own, this computer on
    /// the left, the server on the right over the same connection; the left
    /// column offers the servers of the other tabs, not its own tab.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_files_open_in_two_columns() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let ssh = open_shared(&window, "reports").await;
                until("files by themselves", || window.shows_sftp()).await;
                let session = window.selected_session().expect("session");
                let side = session.browser.borrow().clone().expect("browser");
                until("listing", || side.names() == ["sub", "one.txt"]).await;
                let pages = window.tabs.n_pages();
                side.press_two_columns();
                until("tab", || window.tabs.n_pages() == pages + 1).await;
                let opened = window.selected_session().expect("session");
                assert_eq!(opened.kind, Kind::Sftp);
                assert_ne!(opened.page, ssh);
                assert_eq!(opened.page.title(), format!("{} (2)", ssh.title()));
                let view = opened.files_view.clone().expect("two columns");
                let remote = opened.browser.borrow().clone().expect("browser");
                until("server column", || remote.names() == ["sub", "one.txt"]).await;
                assert!(view.local().is_local());
                // The SSH tab, not the new tab itself.
                let texts = view.menu_texts();
                assert_eq!(texts.len(), 2, "{texts:?}");
                assert_eq!(texts[0], "This computer");
                assert_eq!(texts[1], ssh.title().as_str());
                view.choose_server(0);
                let left = view.local();
                assert!(!left.is_local());
                until("left column", || left.names() == ["sub", "one.txt"]).await;
                // The sidebar has no files of a tab that shows them itself.
                assert!(!window.side.sftp.is_visible());
                window.tabs.close_page(&opened.page);
                window.tabs.set_selected_page(&ssh);
                until("files again", || window.side.sftp.is_visible()).await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Run with: scripts/ui-test.sh. The sidebar turns to the files of an SSH
    /// tab once it is connected and follows the selected tab; "Sessions"
    /// chosen by hand stays for its tab; the setting switches it off.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_sidebar_follows_the_tab() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                assert!(!window.shows_sftp());
                let page = open_shared(&window, "reports").await;
                until("files by themselves", || window.shows_sftp()).await;
                let browser = window
                    .selected_session()
                    .expect("session")
                    .browser
                    .borrow()
                    .clone();
                let browser = browser.expect("browser");
                assert_eq!(
                    window.side.browsers.visible_child().as_ref(),
                    Some(browser.widget().upcast_ref())
                );
                assert!(window.side.sftp.is_active() && !window.side.sessions.is_active());
                until("listing", || browser.names() == ["sub", "one.txt"]).await;
                // A second SSH tab, opened while the files are shown and the
                // sidebar is hidden: its own files once it stands, listed,
                // and the sidebar stays hidden.
                WidgetExt::activate_action(&window.window, "win.toggle-sidebar", None)
                    .expect("action");
                assert!(!window.sidebar.is_visible());
                let second = open_shared(&window, "reports").await;
                let files = || {
                    window
                        .selected_session()
                        .and_then(|s| s.browser.borrow().clone())
                };
                until("second listing", || {
                    files().is_some_and(|b| b.names() == ["sub", "one.txt"])
                })
                .await;
                let other_files = files().expect("browser");
                assert!(other_files.widget() != browser.widget());
                assert_eq!(
                    window.side.browsers.visible_child().as_ref(),
                    Some(other_files.widget().upcast_ref())
                );
                assert!(window.shows_sftp() && !window.sidebar.is_visible());
                WidgetExt::activate_action(&window.window, "win.toggle-sidebar", None)
                    .expect("action");
                close_tab(&window, &second);
                window.tabs.set_selected_page(&page);
                assert!(window.shows_sftp() && window.sidebar.is_visible());
                // Any other tab shows the sessions, the SSH tab its files again.
                window.open_local_terminal();
                until("local", || {
                    window.tabs.selected_page().as_ref() != Some(&page)
                })
                .await;
                let local = window.tabs.selected_page().expect("page");
                assert!(!window.shows_sftp() && window.side.sessions.is_active());
                window.tabs.set_selected_page(&page);
                until("back", || window.shows_sftp()).await;
                // "Sessions" by hand stays for this tab, also while the
                // connection is checked again.
                window.side.sessions.emit_clicked();
                assert!(!window.shows_sftp());
                window.tabs.set_selected_page(&local);
                window.tabs.set_selected_page(&page);
                glib::timeout_future(CHECK_INTERVAL * 2).await;
                assert!(!window.shows_sftp());
                // The files by hand let it follow again.
                window.side.sftp.emit_clicked();
                assert!(window.shows_sftp());
                window.tabs.set_selected_page(&local);
                assert!(!window.shows_sftp());
                window.tabs.set_selected_page(&page);
                assert!(window.shows_sftp());
                // Switched off: the sidebar stays as the user left it.
                WidgetExt::activate_action(&window.window, "win.sftp-sidebar-auto", None)
                    .expect("action");
                assert!(!window.follows_tabs());
                let file = glib::user_config_dir().join("lotse/settings.toml");
                until("saved", || {
                    std::fs::read_to_string(&file)
                        .is_ok_and(|text| text.contains("sftp_sidebar_auto = false"))
                })
                .await;
                window.side.sessions.emit_clicked();
                let other = open_shared(&window, "shell").await;
                glib::timeout_future(CHECK_INTERVAL * 2).await;
                assert!(!window.shows_sftp());
                window.tabs.set_selected_page(&page);
                assert!(!window.shows_sftp());
                WidgetExt::activate_action(&window.window, "win.sftp-sidebar-auto", None)
                    .expect("action");
                assert!(window.follows_tabs());
                window.tabs.set_selected_page(&other);
                assert!(window.shows_sftp());
                for page in [&other, &local, &page] {
                    close_tab(&window, page);
                }
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// The whole way: the files of the server in the sidebar, on the connection of
    /// the tab, following what the remote shell reports.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_sftp_browser_follows_the_terminal() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let page = open_shared(&window, "reports").await;
                window.show_sftp(true);
                assert!(window.shows_sftp());
                let browser = window.open.borrow()[1]
                    .browser
                    .borrow()
                    .clone()
                    .expect("browser");
                until("listing", || browser.names() == ["sub", "one.txt"]).await;
                assert!(browser.path_text().ends_with("/sshd/files"));
                // A download over the shared connection.
                let down = std::env::var("LOTSE_TEST_SSHD").expect("server") + "/down";
                std::fs::create_dir(&down).expect("mkdir");
                browser.select(&["one.txt", "sub"]);
                let answer = browser.download(down.clone().into()).expect("download");
                let summary = answer.await.expect("answer").expect("summary");
                assert_eq!((summary.files, summary.failed), (1, 0));
                let files = std::env::var("LOTSE_TEST_SSHD").expect("server") + "/files";
                let (there, here) = (files + "/one.txt", down.clone() + "/one.txt");
                assert_eq!(
                    std::fs::read(here).expect("read"),
                    std::fs::read(there).expect("read")
                );
                assert!(std::path::Path::new(&(down + "/sub/deep")).is_dir());
                // A double click in the sidebar opens a file from the cache;
                // the cache folder goes with the tab (below).
                browser.activate_row("one.txt");
                until("opened", || browser.opened_files().len() == 1).await;
                let opened_folder = browser.open_folder().expect("folder");
                let opened = browser.opened_files()[0].clone();
                assert!(opened.starts_with(&opened_folder));
                assert_eq!(std::fs::read(&opened).expect("read"), b"one\n");
                browser.select(&[]);
                until("dot", || {
                    window.status_details.label().contains("shared connection")
                })
                .await;
                assert!(!window.status_details.label().contains("SFTP follows"));
                // The shell has said where it is.
                browser.set_follow(true);
                until("follow", || browser.names() == ["deep"]).await;
                assert!(browser.path_text().ends_with("/sshd/files/sub"));
                let details = window.status_details.label();
                assert!(details.contains("SFTP follows: ") && details.contains("/files/sub"));
                // A later report reaches the browser through the terminal.
                let dir = std::env::var("LOTSE_TEST_SSHD").expect("server");
                let term = window.selected_terminal().expect("terminal");
                term.feed(format!("\x1b]7;file://test{dir}/files/sub/deep\x1b\\").as_bytes());
                until("report", || {
                    browser.path_text().ends_with("/files/sub/deep")
                })
                .await;
                assert!(browser.names().is_empty());
                let log = dir.clone() + "/log";
                let logins = std::fs::read_to_string(&log).expect("log");
                assert_eq!(logins.matches("Accepted ").count(), 1);
                // The server process of SFTP goes with the tab, not with the program.
                // Those of the test server only: other logins of this machine do
                // not count.
                let listener: u32 = std::env::var("LOTSE_TEST_SSHD_PID")
                    .expect("server")
                    .parse()
                    .expect("pid");
                let servers = move || {
                    let out = std::process::Command::new("ps")
                        .args(["-eo", "pid=,ppid=,args="])
                        .output()
                        .expect("ps");
                    let text = String::from_utf8_lossy(&out.stdout).into_owned();
                    let rows: Vec<(u32, u32, &str)> = text
                        .lines()
                        .filter_map(|line| {
                            let mut parts = line.split_whitespace();
                            let pid = parts.next()?.parse().ok()?;
                            let ppid = parts.next()?.parse().ok()?;
                            Some((pid, ppid, line))
                        })
                        .collect();
                    let mut family = vec![listener];
                    loop {
                        let more: Vec<u32> = rows
                            .iter()
                            .filter(|(pid, ppid, _)| family.contains(ppid) && !family.contains(pid))
                            .map(|(pid, _, _)| *pid)
                            .collect();
                        if more.is_empty() {
                            break;
                        }
                        family.extend(more);
                    }
                    rows.iter()
                        .filter(|(pid, _, args)| {
                            family.contains(pid) && args.contains("internal-sftp")
                        })
                        .count()
                };
                assert_eq!(servers(), 1);
                // The second tab only keeps the connection; without the
                // sidebar following tabs it starts no SFTP of its own.
                WidgetExt::activate_action(&window.window, "win.sftp-sidebar-auto", None)
                    .expect("action");
                assert!(!window.follows_tabs());
                window.side.sessions.emit_clicked();
                let other = open_shared(&window, "shell").await;
                close_tab(&window, &page);
                until("server", || servers() == 0).await;
                until("cache removed", || !opened_folder.exists()).await;
                close_tab(&window, &other);
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// A master that is about to end would take a new tab with it.
    #[test]
    #[ignore = "needs a display"]
    fn new_ssh_tabs_wait_for_masters_that_end() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        wait_for("start", ssh_masters::tests::is_idle);
        let count = window.tabs.n_pages();
        ssh_masters::tests::set_busy(true);
        window.open_ssh(&Target::alias("web1"));
        settle(500);
        assert_eq!(window.tabs.n_pages(), count);
        ssh_masters::tests::set_busy(false);
        wait_for("tab", || window.tabs.n_pages() == count + 1);
        ssh_masters::tests::shut_down_slowly(Duration::from_millis(800));
        window.open_ssh(&Target::alias("web1"));
        settle(400);
        assert_eq!(window.tabs.n_pages(), count + 1);
        wait_for("tab", || window.tabs.n_pages() == count + 2);
    }

    /// Another instance: neither its masters nor its tabs are touched.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_masters_of_another_instance_stay() {
        leave_orphans();
        let other = other_instance();
        run_with_ssh(|window| {
            glib::spawn_future_local(async move {
                glib::timeout_future(Duration::from_secs(1)).await;
                assert_eq!(control_sockets(true).len(), 2);
                // Shares the connection of the other instance, as its tabs do.
                let page = open_shared(&window, "shell").await;
                assert_eq!(control_sockets(false).len(), 1);
                close_tab(&window, &page);
                glib::timeout_future(Duration::from_secs(1)).await;
                window.window.close();
            });
        });
        // The other instance keeps what it has, and can still end it.
        assert_eq!(control_sockets(false).len(), 1);
        let stays = || {
            let out = std::process::Command::new("ps")
                .args(["-eo", "args="])
                .output()
                .expect("ps");
            let dir = glib::user_runtime_dir().display().to_string();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.lines()
                .any(|l| l.contains("ssh") && l.contains(&dir) && l.ends_with("stubborn"))
        };
        assert!(stays());
        drop(other);
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn processes_of_closed_tabs_leave_no_zombies() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(500);
        let before = children();
        let open = |script: &str, alias: Option<&str>| {
            let command = Command {
                env: Vec::new(),
                argv: ["sh", "-c", script].map(str::to_owned).to_vec(),
                title: "x".into(),
            };
            window.open_terminal(&command, alias.map(str::to_owned));
            window.tabs.selected_page().expect("page")
        };
        // The second one ignores that its terminal goes away.
        let scripts = ["exec sleep 60", "trap '' HUP; exec sleep 1", "exit 0"];
        for wait in [0, 500] {
            for script in scripts {
                for alias in [None, Some("one")] {
                    let page = open(script, alias);
                    let terminal = window.selected_terminal().expect("terminal");
                    // Right away, VTE has not reported the start yet. Tabs of
                    // ended local shells are gone by themselves.
                    if wait > 0 {
                        settle(wait);
                    }
                    if window.open.borrow().iter().any(|s| s.page == page) {
                        window.tabs.close_page(&page);
                    }
                    drop(page);
                    if wait == 0 {
                        // Otherwise VTE would wait for the process.
                        assert_eq!(terminal.size(), None);
                    }
                    settle(200);
                }
            }
            let new = || {
                let mut all = children();
                all.retain(|(pid, _)| before.iter().all(|b| b.0 != *pid));
                all
            };
            let end = Instant::now() + Duration::from_secs(10);
            while !new().is_empty() {
                assert!(Instant::now() < end, "still there: {:?}", new());
                settle(20);
            }
        }
    }

    fn wait_for(what: &str, done: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < end, "timeout: {what}");
            settle(20);
        }
    }

    /// Run with: scripts/ui-test.sh. Ctrl+F filters the session tree, but
    /// only while the keyboard is not in a tab (GitHub issue 16).
    #[test]
    #[ignore = "needs a display"]
    fn ctrl_f_filters_the_tree_only_outside_the_tabs() {
        let window = rdp_window();
        settle(300);
        let controllers = window.window.observe_controllers();
        let keys = (0..controllers.n_items())
            .filter_map(|i| {
                controllers
                    .item(i)
                    .and_downcast::<gtk::EventControllerKey>()
            })
            .find(|k| k.name().as_deref() == Some("filter-sessions"))
            .expect("controller");
        let press = |key: gtk::gdk::Key| -> bool {
            let ctrl = gtk::gdk::ModifierType::CONTROL_MASK;
            keys.emit_by_name::<bool>("key-pressed", &[&key, &0_u32, &ctrl])
        };
        let in_filter = || {
            let entry: gtk::Widget = window.sessions.filter_entry().clone().upcast();
            gtk::prelude::GtkWindowExt::focus(&window.window)
                .is_some_and(|focus| focus == entry || focus.is_ancestor(&entry))
        };
        // In the terminal of the start: the key is the shell's.
        wait_until("terminal", || window.selected_terminal().is_some());
        window.selected_terminal().expect("terminal").grab_focus();
        settle(200);
        assert!(window.keyboard_in_tab());
        assert!(!press(gtk::gdk::Key::f));
        assert!(!in_filter());
        // In the quick-connect field beside the tree: the filter.
        window.quick_entry.grab_focus();
        settle(100);
        assert!(!window.keyboard_in_tab());
        assert!(press(gtk::gdk::Key::f));
        settle(100);
        assert!(in_filter());
        // The tree hidden behind the tools and the sidebar closed: both
        // come back.
        window.side.tools.emit_clicked();
        window.set_sidebar_shown(false);
        settle(100);
        assert!(press(gtk::gdk::Key::F));
        settle(100);
        assert!(window.sidebar.is_visible() && window.side.sessions.is_active());
        assert!(in_filter());
        // Ctrl+Shift+F stays the search in the terminal.
        let shift = gtk::gdk::ModifierType::CONTROL_MASK | gtk::gdk::ModifierType::SHIFT_MASK;
        let found = keys.emit_by_name::<bool>("key-pressed", &[&gtk::gdk::Key::F, &0_u32, &shift]);
        assert!(!found);
        window.window.close();
    }

    /// Run with: scripts/ui-test.sh. The keys of the shortcuts come from
    /// [shortcuts] in settings.toml where they can be used (GitHub issues
    /// 20 and 24); the rest are reported.
    #[test]
    #[ignore = "needs a display"]
    fn shortcuts_can_be_changed_in_the_settings() {
        let window = rdp_window();
        settle(300);
        let app = window.window.application().expect("app");
        // GTK writes the modifiers in an order of its own: compared parsed.
        let parsed = |keys: &str| gtk::accelerator_parse(keys).expect("keys");
        let keys = |action: &str| -> Vec<(gtk::gdk::Key, gtk::gdk::ModifierType)> {
            app.accels_for_action(action)
                .iter()
                .map(|keys| parsed(keys))
                .collect()
        };
        let is = |action: &str, expected: &str| keys(action) == [parsed(expected)];
        assert!(is("win.new-tab", "<Ctrl><Shift>t"));
        assert!(is("win.split::horizontal", "<Ctrl><Shift>e"));
        assert!(is("win.split::vertical", "<Ctrl><Shift>d"));
        let dir = glib::user_config_dir().join("lotse");
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(
            dir.join("settings.toml"),
            "[shortcuts]\nnew-tab = \"<Ctrl>t\"\nsplit-vertical = \"\"\nfind = \"<Ctrl>nonsense\"\nnope = \"<Ctrl>x\"\n",
        )
        .expect("settings");
        window.load_settings();
        wait_until("keys", || is("win.new-tab", "<Ctrl>t"));
        assert!(keys("win.split::vertical").is_empty());
        assert!(is("win.find", "<Ctrl><Shift>f"));
        assert!(is("win.split::horizontal", "<Ctrl><Shift>e"));
        wait_until("message", || {
            window
                .messages
                .borrow()
                .iter()
                .any(|t| t.contains("nonsense") || t.contains("nope"))
        });
        // Back to the defaults once the table is gone.
        std::fs::write(dir.join("settings.toml"), "").expect("settings");
        window.load_settings();
        wait_until("defaults", || is("win.new-tab", "<Ctrl><Shift>t"));
        assert!(is("win.split::vertical", "<Ctrl><Shift>d"));

        // In the settings window (decision 410): a row takes keys that can
        // be used, refuses others, shows a clash and goes back.
        // Help leads there (GitHub issue 55).
        gio::prelude::ActionGroupExt::activate_action(&window.window, "shortcuts", None);
        settle(300);
        let prefs = window.preferences.borrow().upgrade().expect("settings");
        assert_eq!(
            prefs.dialog.visible_page_name().as_deref(),
            Some(preferences::SHORTCUTS)
        );
        let rows = prefs.rows();
        let names = rows.key_names();
        assert!(names.iter().any(|n| n == "new-tab"), "{names:?}");
        assert!(!names.iter().any(|n| n == "help"), "{names:?}");
        let (_, reset, clash) = rows.keys("new-tab");
        assert!(!reset && !clash);
        assert!(prefs.set_keys("new-tab", "t", false).is_err());
        let taken = prefs.set_keys("new-tab", "<Ctrl><Shift>f", false);
        assert!(taken.is_err_and(|e| e.contains("Find")));
        prefs.set_keys("new-tab", "<Alt>n", false).expect("keys");
        wait_until("new keys", || is("win.new-tab", "<Alt>n"));
        let (_, reset, _) = rows.keys("new-tab");
        assert!(reset);
        let file = dir.join("settings.toml");
        let saved = |text: &str| std::fs::read_to_string(&file).is_ok_and(|t| t.contains(text));
        wait_until("saved", || saved("new-tab = \"<Alt>n\""));
        // Keys given twice by hand: both rows show it, until one is reset.
        window.change_settings(|s| {
            s.shortcuts.insert("find".into(), "<Alt>n".into());
        });
        assert!(rows.keys("new-tab").2 && rows.keys("find").2);
        rows.reset_keys("find");
        assert!(!rows.keys("new-tab").2 && !rows.keys("find").2);
        rows.reset_keys("new-tab");
        wait_until("default", || is("win.new-tab", "<Ctrl><Shift>t"));
        prefs.set_keys("split-vertical", "", false).expect("none");
        wait_until("none", || keys("win.split::vertical").is_empty());
        wait_until("saved", || {
            saved("split-vertical = \"\"") && !saved("new-tab") && !saved("find =")
        });
        prefs.dialog.force_close();
        settle(200);
        window.window.close();
    }

    /// The lists of jump hosts and gateways show marked sessions first
    /// (GitHub issue 30).
    #[test]
    fn marked_jump_hosts_come_first() {
        let names = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let aliases = names(&["a", "b", "bastion", "c", "inner"]);
        let marked = names(&["inner", "gone", "bastion"]);
        assert_eq!(
            marked_first(aliases.clone(), &marked),
            names(&["inner", "bastion", "a", "b", "c"])
        );
        assert_eq!(marked_first(aliases.clone(), &[]), aliases);
    }

    /// "Offered as jump host" (GitHub issue 30) is a row of SSH sessions,
    /// and the dialog gives back what it shows.
    #[test]
    #[ignore = "needs a display"]
    fn the_dialog_offers_a_session_as_jump_host() {
        let window = rdp_window();
        settle(300);
        let dialog = window.new_session();
        dialog.click_tile(0);
        settle(100);
        let ssh = NewSession {
            kind: crate::store::Kind::Ssh,
            name: "bastion".into(),
            host: "bastion.example.org".into(),
            jump_host: true,
            ..NewSession::default()
        };
        dialog.fill(&ssh);
        settle(100);
        assert!(dialog.jump_host_shown());
        assert!(dialog.shown().jump_host);
        dialog.fill(&NewSession {
            jump_host: false,
            ..ssh.clone()
        });
        assert!(!dialog.shown().jump_host);
        dialog.close();
        settle(200);
        let dialog = window.new_session();
        dialog.click_tile(3);
        settle(100);
        dialog.fill(&NewSession {
            kind: crate::store::Kind::Rdp,
            name: "desk".into(),
            host: "desk.example.org".into(),
            jump_host: true,
            ..NewSession::default()
        });
        settle(100);
        assert!(!dialog.jump_host_shown());
        assert!(!dialog.shown().jump_host);
        dialog.close();
        window.window.close();
    }

    /// Which ends close a tab with "close-ended-tabs" (GitHub issue 29).
    #[test]
    fn a_session_ends_well_by_its_exit_code() {
        assert!(ended_well(Kind::Ssh, Some(0)));
        assert!(ended_well(Kind::Ssh, Some(130)));
        assert!(!ended_well(Kind::Ssh, Some(255)));
        assert!(!ended_well(Kind::Ssh, None));
        assert!(ended_well(Kind::Telnet, Some(0)));
        assert!(!ended_well(Kind::Telnet, Some(1)));
        assert!(!ended_well(Kind::Serial, None));
        assert!(!ended_well(Kind::Sftp, Some(0)));
        assert!(!ended_well(Kind::Local, Some(0)));
    }

    fn rdp_window() -> Rc<MainWindow> {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        window
    }

    fn rdp_test_server() -> (Profile, String) {
        let profile = Profile::from_url("rdp://lotsetest@127.0.0.1:3390");
        let password = std::env::var("LOTSE_TEST_RDP_PASSWORD").expect("test server");
        (profile.expect("rdp").expect("valid"), password)
    }

    /// Certificate (first use, stored, changed), NLA with a wrong and the right
    /// password, and the image, against the local test server.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_server_certificate_login_and_image() {
        let window = rdp_window();
        let (profile, password) = rdp_test_server();

        // Declining the certificate: no question for a password.
        let tab = window.open_rdp(&profile);
        wait_until("certificate", || heading(&tab) == "Unknown Certificate");
        let body = tab.dialog().expect("dialog").body().to_string();
        let digits: String = body.chars().filter(char::is_ascii_hexdigit).collect();
        let expected = std::env::var("LOTSE_TEST_RDP_FINGERPRINT").expect("fingerprint");
        assert!(digits.contains(&expected.to_lowercase()), "{body}");
        respond(&tab, "no");
        wait_until("message", || tab.message_text().is_some());
        let text = tab.message_text().expect("text");
        assert!(text.contains("not accepted"), "{text}");
        assert_eq!(tab.last_signal(), None);

        // Trusting it, then a wrong password.
        tab.connect(&profile);
        wait_until("certificate", || heading(&tab) == "Unknown Certificate");
        respond(&tab, "always");
        type_password(&tab, "wrong");
        respond(&tab, "login");
        wait_until("refusal", || tab.message_text().is_some());
        let text = tab.message_text().expect("text");
        assert!(text.contains("refused the login"), "{text}");
        assert_eq!(tab.last_signal(), None);

        // The certificate is known now.
        tab.connect(&profile);
        type_password(&tab, &password);
        respond(&tab, "login");
        wait_until("image", || tab.texture().is_some());
        settle(500);
        let texture = tab.texture().expect("image");
        let (width, height) = (texture.width() as usize, texture.height() as usize);
        assert_eq!((width, height), (800, 600));
        let mut pixels = vec![0; width * height * 4];
        texture.download(&mut pixels, width * 4);
        let expected = [0x99, 0x66, 0x33];
        let same = pixels
            .chunks(4)
            .filter(|p| p.iter().zip(expected).all(|(a, b)| a.abs_diff(b) < 8))
            .count();
        assert!(same * 10 > width * height * 8, "{same} pixels match");
        tab.close();

        // Another certificate than the stored one.
        let store = glib::user_config_dir().join("lotse/rdp_known_hosts.toml");
        let stored = std::fs::read_to_string(&store).expect("store");
        assert!(stored.contains(&expected_fingerprint()), "{stored}");
        let other = format!("\"127.0.0.1:3390\" = \"{}\"\n", "00".repeat(32));
        std::fs::write(&store, &other).expect("write");
        tab.connect(&profile);
        wait_until("warning", || heading(&tab).contains("Has Changed"));
        assert!(tab.dialog().expect("dialog").body().contains("00:00:00"));
        // Closing the tab while the question is open ends the worker.
        let pid = tab.worker_pid().expect("pid");
        let page = window.tabs.selected_page().expect("page");
        window.tabs.close_page(&page);
        wait_until("worker exit", || !alive(pid));
        assert_eq!(std::fs::read_to_string(&store).expect("store"), other);
        // No password has been written anywhere below HOME.
        let home = glib::home_dir();
        let found = std::process::Command::new("grep")
            .args(["-rlF", "--", &password])
            .arg(&home)
            .output()
            .expect("grep");
        assert_eq!(String::from_utf8_lossy(&found.stdout), "");
        window.window.close();
        settle(200);
    }

    fn expected_fingerprint() -> String {
        std::env::var("LOTSE_TEST_RDP_FINGERPRINT")
            .expect("fingerprint")
            .to_lowercase()
    }

    fn server_log() -> Vec<String> {
        let path = std::env::var_os("LOTSE_TEST_RDP_LOG").expect("log");
        let text = std::fs::read_to_string(path).expect("server log");
        text.lines().map(str::to_owned).collect()
    }

    fn logged(line: &str) -> bool {
        server_log().iter().any(|l| l == line)
    }

    fn log_in(window: &Rc<MainWindow>, trust: &str) -> Rc<RdpTab> {
        log_in_with(window, trust, ClipMode::default())
    }

    fn log_in_with(window: &Rc<MainWindow>, trust: &str, clipboard: ClipMode) -> Rc<RdpTab> {
        log_in_as(window, trust, |profile| profile.clipboard = clipboard)
    }

    fn log_in_as(
        window: &Rc<MainWindow>,
        trust: &str,
        set: impl FnOnce(&mut Profile),
    ) -> Rc<RdpTab> {
        let (mut profile, password) = rdp_test_server();
        set(&mut profile);
        let tab = window.open_rdp(&profile);
        wait_until("certificate", || heading(&tab) == "Unknown Certificate");
        // Meant for nobody: the session does not exist yet.
        tab.test_input();
        respond(&tab, trust);
        type_password(&tab, &password);
        respond(&tab, "login");
        tab
    }

    /// Input, dynamic resolution, the bar and the status line.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_input_resize_and_bar() {
        let window = rdp_window();
        let tab = log_in(&window, "always");
        wait_until("display control", || {
            server_log().iter().any(|l| l.starts_with("layout "))
        });
        let in_view = || {
            let (width, height) = tab.device_size();
            (width & !1, height)
        };
        let matches = || {
            let size = tab.texture_size().unwrap_or_default();
            let (width, height) = in_view();
            (u32::try_from(size.0), u32::try_from(size.1)) == (Ok(width), Ok(height))
        };
        wait_until("image in the size of the view", matches);
        assert!(!server_log().iter().any(|l| l.starts_with("key ")));
        assert!(window.status_details.label().contains("RDP · NLA"));
        assert!(window.status_details.label().contains("dynamic"));
        assert!(window.status_details.label().contains("CPU decoding"));
        assert_eq!(window.status_target.label(), "lotsetest@127.0.0.1:3390");

        // Dragging: many sizes, but only the last one is asked for.
        let layouts = || {
            let log = server_log();
            log.iter().filter(|l| l.starts_with("layout ")).count()
        };
        let before = layouts();
        for step in 0..60 {
            window.window.set_default_size(900 + step, 600 + step);
            settle(8);
        }
        wait_until("a new layout", || layouts() > before);
        settle(400);
        assert!(layouts() - before <= 3, "{} layouts", layouts() - before);
        wait_until("image in the new size", matches);

        tab.test_input();
        for line in [
            "key 1e down",
            "key 1e up",
            "key 56 down",
            "key 4d down extended",
            "key 38 up extended",
            "mouse 0800 11 22",
            "xmouse 8001 11 22",
            "xmouse 0001 11 22",
            // One notch down, in two's complement.
            "mouse 9000 11 22",
            "mouse 1000 11 22",
            "mouse 0388 5 6",
            "mouse 02ff 5 6",
            "mouse 02e1 5 6",
            "mouse 04f0 5 6",
            "key 2a down",
            "key 2a up",
        ] {
            wait_until(line, || logged(line));
        }
        let log = server_log().join("\n");
        assert!(log.contains("\nsync "), "{log}");
        assert!(log.contains("key 1d down extended1"), "pause: {log}");
        assert!(!log.contains("key ff"), "{log}");

        tab.press("delete");
        for line in ["key 1d down", "key 38 down", "key 53 down extended"] {
            wait_until(line, || logged(line));
        }
        wait_until("release", || logged("key 53 up extended"));

        tab.press("fullscreen");
        // Without a window manager the state may not change; the rest of the
        // window must follow the state in any case.
        settle(300);
        let full = window.window.is_fullscreen();
        assert_eq!(window.chrome.iter().all(|w| !w.is_visible()), full);
        tab.press("fullscreen");
        settle(300);
        assert!(window.chrome.iter().all(|w| w.is_visible()));
        for button in ["scaling", "shortcuts"] {
            tab.press(button);
            settle(50);
        }
        assert!(!tab.inhibits_shortcuts());

        tab.press("disconnect");
        wait_until("end", || tab.message_text().is_some());
        assert_eq!(tab.last_signal(), None);
        wait_until("server", || logged("disconnected"));
        assert!(!window.status_details.label().contains("NLA"));
        window.window.close();
        settle(200);
    }

    /// A redirected client must check the certificate and ask for a login again,
    /// although the password of the first server is known.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_redirect_asks_again() {
        let window = rdp_window();
        let tab = log_in(&window, "once");
        wait_until("redirection", || logged("redirect 1"));
        let (_, password) = rdp_test_server();
        // "Once" was meant for the first server only.
        wait_until("certificate", || heading(&tab) == "Unknown Certificate");
        respond(&tab, "once");
        wait_until("second login", || heading(&tab) == "Log In");
        type_password(&tab, &password);
        respond(&tab, "login");
        let logins = || {
            server_log()
                .iter()
                .filter(|l| *l == "connected lotsetest")
                .count()
        };
        wait_until("second session", || logins() == 2);
        window.window.close();
        settle(200);
    }

    /// Reads the clipboard the way a paste does.
    fn paste(window: &MainWindow) -> Option<String> {
        let result: Rc<RefCell<Option<Option<String>>>> = Rc::default();
        let slot = result.clone();
        let clipboard = window.window.clipboard();
        glib::spawn_future_local(async move {
            let text = clipboard.read_text_future().await.ok().flatten();
            *slot.borrow_mut() = Some(text.map(String::from));
        });
        wait_until("paste", || result.borrow().is_some());
        result.take().flatten()
    }

    /// A TigerVNC server on 127.0.0.1 with a desktop of its own, ended with
    /// the test.
    struct Xvnc {
        child: std::process::Child,
        display: String,
        folder: PathBuf,
    }

    impl Drop for Xvnc {
        fn drop(&mut self) {
            // SIGTERM, so that it removes its lock and socket.
            let _ = std::process::Command::new("kill")
                .args(["-TERM", &self.child.id().to_string()])
                .status();
            let start = std::time::Instant::now();
            while self.child.try_wait().ok().flatten().is_none() {
                if start.elapsed() > Duration::from_secs(5) {
                    let _ = self.child.kill();
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = self.child.wait();
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }

    impl Xvnc {
        /// `security`: the -SecurityTypes of the server, or its default
        /// (TLSVnc and VncAuth in TigerVNC 1.15).
        fn start(number: u32, port: u16, password: &str, security: Option<&str>) -> Self {
            let socket = PathBuf::from(format!("/tmp/.X11-unix/X{number}"));
            assert!(!socket.exists(), "display :{number} is in use");
            let used = std::net::TcpStream::connect(("127.0.0.1", port)).is_ok();
            assert!(!used, "port {port} is in use");
            let folder =
                std::env::temp_dir().join(format!("lotse-xvnc-{}-{number}", std::process::id()));
            std::fs::create_dir_all(&folder).expect("dir");
            let file = folder.join("passwd");
            let mut made = std::process::Command::new("vncpasswd")
                .arg("-f")
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .expect("vncpasswd");
            use std::io::Write;
            made.stdin
                .take()
                .expect("input")
                .write_all(format!("{password}\n").as_bytes())
                .expect("write");
            let out = made.wait_with_output().expect("vncpasswd");
            std::fs::write(&file, out.stdout).expect("write");
            let display = format!(":{number}");
            let child = std::process::Command::new("Xvnc")
                .arg(&display)
                .args([
                    "-rfbport",
                    &port.to_string(),
                    "-localhost",
                    "-interface",
                    "127.0.0.1",
                ])
                .args(
                    security
                        .map(|s| ["-SecurityTypes", s])
                        .into_iter()
                        .flatten(),
                )
                .arg("-PasswordFile")
                .arg(&file)
                .args(["-geometry", "800x600", "-depth", "24", "-nolisten", "tcp"])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .expect("Xvnc");
            let this = Self {
                child,
                display,
                folder,
            };
            wait_until("Xvnc", || {
                std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() && socket.exists()
            });
            this
        }

        fn run(&self, program: &str, args: &[&str]) {
            let done = std::process::Command::new(program)
                .args(["-display", &self.display])
                .args(args)
                .status()
                .expect(program);
            assert!(done.success(), "{program}");
        }
    }

    /// The colour of a pixel of the image in the tab, as B, G, R.
    fn pixel(tab: &RdpTab, x: i32, y: i32) -> Option<[u8; 3]> {
        let texture = tab.texture()?;
        if x >= texture.width() || y >= texture.height() {
            return None;
        }
        let mut download = gtk::gdk::TextureDownloader::new(&texture);
        download.set_format(gtk::gdk::MemoryFormat::B8g8r8a8);
        let (bytes, stride) = download.download_bytes();
        let at = usize::try_from(y).ok()? * stride + usize::try_from(x).ok()? * 4;
        Some([bytes[at], bytes[at + 1], bytes[at + 2]])
    }

    /// Run with: scripts/ui-test.sh. A VNC session against a TigerVNC server
    /// on 127.0.0.1: password with the password store, image, size, keyboard,
    /// mouse, wheel and clipboard text both ways. The server's side is seen
    /// through a second connection of GTK to its display.
    #[test]
    #[ignore = "needs a display, the worker binary, Xvnc and a keyring"]
    fn vnc_tab_with_tigervnc_and_keyring() {
        assert!(std::env::var("LOTSE_TEST_KEYRING").is_ok());
        // TigerVNC as it comes: it offers TLS as well, which Lotse does not
        // take, and the VNC password (decision 219).
        let server = Xvnc::start(47, 3411, "geheim12", None);
        server.run("xsetroot", &["-solid", "#ff0000"]);
        let window = rdp_window();
        settle(300);
        let dir = glib::user_config_dir().join("lotse/sessions.d");
        std::fs::create_dir_all(&dir).expect("dir");
        let file = "type = 'vnc'\nname = 'Desk'\nhost = '127.0.0.1'\nport = 3411\n";
        std::fs::write(dir.join("desk.toml"), file).expect("write");
        let (stored, _) = crate::plain::load_all(&glib::user_config_dir());
        let desk = stored.iter().find(|s| s.name == "Desk").expect("desk");
        window.open_plain(desk);
        let session = window.selected_session().expect("session");
        assert_eq!(session.kind, Kind::Vnc);
        let tab = session.rdp.clone().expect("tab");
        // A password only, and a wrong one first.
        wait_until("login", || heading(&tab) == "Log In");
        let rows = tab.dialog().and_then(|d| d.extra_child()).expect("rows");
        let user = find_widget::<adw::EntryRow>(&rows).expect("user row");
        assert!(!user.is_visible());
        // Cancelled: no refusal, and the tab's own words.
        respond(&tab, "cancel");
        wait_until("cancelled", || tab.message_text().is_some());
        let text = tab.message_text().expect("text");
        assert!(text.contains("The login was cancelled."), "{text}");
        tab.press("again");
        wait_until("login again", || heading(&tab) == "Log In");
        type_password(&tab, "falsch12");
        respond(&tab, "login");
        wait_until("refused", || {
            tab.message_text().is_some_and(|t| t.contains("refused"))
        });
        tab.press("again");
        wait_until("second login", || heading(&tab) == "Log In");
        type_password(&tab, "geheim12");
        let rows = tab.dialog().and_then(|d| d.extra_child()).expect("rows");
        find_widget::<adw::SwitchRow>(&rows)
            .expect("save")
            .set_active(true);
        respond(&tab, "login");
        wait_until("image", || pixel(&tab, 5, 5).is_some());
        // The red of the server's desktop, in B, G, R.
        wait_until("red", || pixel(&tab, 5, 5) == Some([0, 0, 255]));
        wait_until("status", || {
            window
                .status_details
                .label()
                .starts_with("VNC · not encrypted")
        });
        // The desktop takes the size of the tab.
        let (width, height) = tab.device_size();
        wait_until("size", || {
            tab.texture_size()
                == Some((
                    i32::try_from(width).expect("w"),
                    i32::try_from(height).expect("h"),
                ))
        });

        // A window on the server's desktop sees keys, buttons and the wheel.
        let remote = gtk::gdk::Display::open(Some(&server.display)).expect("server display");
        let seen: Rc<RefCell<Vec<String>>> = Rc::default();
        let target = gtk::Window::builder()
            .default_width(400)
            .default_height(300)
            .build();
        target.set_display(&remote);
        let keys = gtk::EventControllerKey::new();
        let log = seen.clone();
        keys.connect_key_pressed(move |_, keyval, _, _| {
            log.borrow_mut()
                .push(format!("key {}", keyval.name().unwrap_or_default()));
            glib::Propagation::Stop
        });
        target.add_controller(keys);
        let click = gtk::GestureClick::builder().button(0).build();
        let log = seen.clone();
        click.connect_pressed(move |gesture, _, _, _| {
            log.borrow_mut()
                .push(format!("button {}", gesture.current_button()));
        });
        target.add_controller(click);
        let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
        let log = seen.clone();
        wheel.connect_scroll(move |_, _, dy| {
            log.borrow_mut()
                .push(format!("wheel {}", if dy < 0.0 { "up" } else { "down" }));
            glib::Propagation::Stop
        });
        target.add_controller(wheel);
        target.present();
        settle(500);
        tab.grab_focus();
        // Into the window, whose position the server chose.
        tab.send_raw(&ToWorker::MouseMove { x: 50, y: 50 });
        settle(300);
        for (button, pressed) in [
            (crate::rdp::proto::Button::Left, true),
            (crate::rdp::proto::Button::Left, false),
            (crate::rdp::proto::Button::Right, true),
            (crate::rdp::proto::Button::Right, false),
        ] {
            tab.send_raw(&ToWorker::MouseButton {
                button,
                pressed,
                x: 50,
                y: 50,
            });
        }
        tab.send_raw(&ToWorker::Wheel {
            dx: 0,
            dy: 120,
            x: 50,
            y: 50,
        });
        tab.send_raw(&ToWorker::Wheel {
            dx: 0,
            dy: -120,
            x: 50,
            y: 50,
        });
        // "A" with Shift: the keysym as GTK names it, and its release as the
        // same keysym even when Shift goes first.
        let (shift, a) = (50, 38);
        tab.press_key(shift, 0xffe1, true);
        tab.press_key(a, 0x41, true);
        tab.press_key(shift, 0xffe1, false);
        tab.press_key(a, 0x61, false);
        tab.press_key(36, 0xff0d, true);
        tab.press_key(36, 0xff0d, false);
        wait_until("input", || seen.borrow().iter().any(|e| e == "key Return"));
        let events: Vec<String> = seen
            .borrow()
            .iter()
            .filter(|e| !e.starts_with("key Shift"))
            .cloned()
            .collect();
        assert_eq!(
            events,
            [
                "button 1",
                "button 3",
                "wheel up",
                "wheel down",
                "key A",
                "key Return"
            ]
        );

        // Clipboard text, both ways, with the image in use again.
        target.close();
        window.window.present();
        tab.grab_focus();
        settle(300);
        let clipboard = window.window.clipboard();
        clipboard.set_text("from here \u{e4} \u{20ac}");
        wait_until("on the server", || {
            let result: Rc<RefCell<Option<Option<String>>>> = Rc::default();
            let slot = result.clone();
            let remote_clipboard = remote.clipboard();
            glib::spawn_future_local(async move {
                let text = remote_clipboard.read_text_future().await.ok().flatten();
                *slot.borrow_mut() = Some(text.map(String::from));
            });
            wait_until("read", || result.borrow().is_some());
            result.take().flatten().as_deref() == Some("from here \u{e4} \u{20ac}")
        });
        remote.clipboard().set_text("from there \u{df} \u{20ac}");
        wait_until("here", || {
            paste(&window).as_deref() == Some("from there \u{df} \u{20ac}")
        });
        tab.close();
        settle(200);

        // `remote` stays open: closing it while GDK still has its devices
        // gives a Gdk-CRITICAL.

        // The password was kept: the next tab logs in without asking.
        window.open_plain(desk);
        let again = window
            .selected_session()
            .and_then(|s| s.rdp.clone())
            .expect("tab");
        wait_until("again", || pixel(&again, 5, 5).is_some());
        assert!(again.dialog().is_none());
        again.close();

        // A server that offers TLS only: an error, no password question.
        let tls_only = Xvnc::start(48, 3412, "geheim12", Some("TLSVnc"));
        let file = "type = 'vnc'\nname = 'Tls'\nhost = '127.0.0.1'\nport = 3412\n";
        std::fs::write(dir.join("tls.toml"), file).expect("write");
        let (stored, _) = crate::plain::load_all(&glib::user_config_dir());
        let tls = stored.iter().find(|s| s.name == "Tls").expect("tls");
        window.open_plain(tls);
        let refused = window
            .selected_session()
            .and_then(|s| s.rdp.clone())
            .expect("tab");
        wait_until("no common security type", || {
            refused.message_text().is_some()
        });
        let text = refused.message_text().expect("text");
        assert!(text.contains("no login that Lotse supports"), "{text}");
        assert!(refused.dialog().is_none());
        assert!(refused.texture().is_none());
        refused.close();
        drop(tls_only);
        window.window.close();
        settle(200);
    }

    /// Text in both directions, transferred only when it is pasted.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_clipboard() {
        let window = rdp_window();
        let tab = log_in(&window, "once");
        let label = || window.status_details.label();
        wait_until("clipboard", || label().contains("Clipboard: text"));
        tab.grab_focus();
        settle(200);
        let clipboard = window.window.clipboard();
        let count = |line: &str| server_log().iter().filter(|l| l.starts_with(line)).count();
        let (copy, copy_long, server_paste, copy_other) = (75, 76, 74, 73);

        // Local to remote: the offer first, the text when the server pastes.
        clipboard.set_text("a\n\u{e4}");
        wait_until("offer", || count("clip offer 1") == 1);
        settle(200);
        assert_eq!(count("clip text"), 0);
        tab.tap(server_paste);
        wait_until("text", || logged("clip text 61 00 0d 00 0a 00 e4 00 00 00"));
        clipboard.set_text(&"y".repeat(100_000));
        wait_until("second offer", || count("clip offer 1") == 2);
        tab.tap(server_paste);
        wait_until("long text", || logged("clip data 1 200002"));

        // Remote to local.
        tab.tap(copy);
        wait_until("remote offer", || logged("clip accepted 1"));
        wait_until("our content", || clipboard.content().is_some());
        settle(300);
        assert_eq!(count("clip request"), 0);
        assert_eq!(paste(&window).as_deref(), Some("Gr\u{fc}\u{df}e\nx"));
        assert_eq!(count("clip request 13"), 1);
        // What came from the server is not offered back to it.
        assert_eq!(count("clip offer 1"), 2);
        tab.tap(copy_long);
        wait_until("second remote offer", || count("clip accepted 1") >= 2);
        settle(300);
        let text = paste(&window).expect("long text");
        assert!(text.len() == 200_000 && text.bytes().all(|b| b == b'L'));

        // Something else than text on the server ends our text, but must not
        // reach back there: an empty offer would clear the server's clipboard.
        tab.tap(copy_other);
        wait_until("other content", || clipboard.content().is_none());
        settle(300);
        // Checked here, because the test server does not see empty lists after the
        // first one; its log would prove nothing.
        assert_eq!(tab.empty_offers.get(), 0);
        assert!(tab.offers.get() >= 2);
        // Taking back our own text does send one, once.
        clipboard.set_text("ours");
        wait_until("own offer", || count("clip offer 1") == 3);
        let _ = clipboard.set_content(None::<&gtk::gdk::ContentProvider>);
        settle(300);
        assert_eq!(tab.empty_offers.get(), 1);

        // Without the focus the server learns nothing and changes nothing.
        window.quick_entry.grab_focus();
        settle(100);
        clipboard.set_text("secret");
        settle(200);
        assert_eq!(count("clip offer 1"), 3);
        let refused = count("clip data 0");
        tab.tap(server_paste);
        wait_until("refusal", || count("clip data 0") > refused);
        tab.tap(copy);
        settle(400);
        assert_eq!(paste(&window).as_deref(), Some("secret"));
        assert_eq!(count("clip offer 1"), 3);

        // With the focus, the newest copy wins: first the server's, then ours.
        tab.grab_focus();
        settle(200);
        assert_eq!(paste(&window).as_deref(), Some("Gr\u{fc}\u{df}e\nx"));
        window.quick_entry.grab_focus();
        settle(100);
        clipboard.set_text("later");
        tab.grab_focus();
        wait_until("offer on focus", || count("clip offer 1") == 4);

        // With the session, the remote text goes away.
        tab.tap(copy);
        settle(400);
        assert_eq!(paste(&window).as_deref(), Some("Gr\u{fc}\u{df}e\nx"));
        tab.press("disconnect");
        wait_until("end", || tab.message_text().is_some());
        settle(100);
        assert_eq!(paste(&window), None);
        assert_eq!(tab.last_signal(), None);
        window.window.close();
        settle(200);
    }

    /// A host of ~/.ssh/config is edited and deleted (decision 291): only what
    /// was changed is written, after a question every time, into the file
    /// behind the link, with one copy per run; a file changed meanwhile is
    /// read again; a line break never reaches it. HOME is a throwaway copy.
    #[test]
    #[ignore = "needs a display"]
    fn ssh_config_hosts_are_edited_and_deleted() {
        use crate::new_session::question_lines;
        use std::os::unix::fs::{PermissionsExt, symlink};
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let ssh = home.join(".ssh");
        let link = ssh.join("config");
        let target = home.join("dotfiles/ssh_config");
        std::fs::create_dir_all(target.parent().expect("dir")).expect("dir");
        let start = "# Example\nHost *\n    ServerAliveInterval 30\n\n# the web server\nHost web1 # main\n\tHostName 192.0.2.10   # address\n\tUser=admin\n\tPort 2222\n\tLocalForward localhost:8080 127.0.0.1:80\n\t# a comment inside\n\n# the next one\nHost db1 db2\n    User dba\nHost twice\n    IdentityFile ~/.ssh/one\n    IdentityFile ~/.ssh/two\nHost via\n    ProxyJump web1\n";
        std::fs::write(&target, start).expect("write");
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).expect("mode");
        std::fs::remove_file(&link).expect("old config");
        symlink(&target, &link).expect("link");
        // The hosts in a folder, so that the tree shows them.
        let sessions = home.join(".config/lotse/sessions.toml");
        let listed = std::fs::read_to_string(&sessions).expect("sessions.toml");
        let listed =
            format!("{listed}\n[[folder]]\nname = \"Lab\"\nhosts = [\"twice\", \"via\"]\n");
        std::fs::write(&sessions, listed).expect("write");
        // A saved tunnel of web1, and one of another host.
        let tunnels = home.join(".config/lotse/tunnels.toml");
        let saved = "[[tunnel]]\nsession = \"web1\"\nkind = \"dynamic\"\nlisten = 1080\n\n[[tunnel]]\nsession = \"via\"\nkind = \"dynamic\"\nlisten = 1081\n";
        std::fs::write(&tunnels, saved).expect("write");
        let read = || std::fs::read_to_string(&target).expect("read");
        let copies = || -> Vec<String> {
            let names = std::fs::read_dir(&ssh).expect("dir").flatten();
            let names = names.map(|e| e.file_name().to_string_lossy().into_owned());
            names
                .filter(|n| n.starts_with(".config.lotse-backup-"))
                .collect()
        };
        let window = rdp_window();
        settle(300);
        let tree = || window.sessions.texts();
        let has = |name: &str| tree().iter().any(|row| row == name);
        wait_until("tree", || has("web1"));
        let edit = |alias: &str| {
            // Not the one that was closed before.
            *window.session_dialog.borrow_mut() = std::rc::Weak::new();
            window.sessions.menu_of(Some(alias));
            window.sessions.pick("edit");
            wait_until("dialog", || {
                let dialog = window.session_dialog.borrow().upgrade();
                dialog.is_some_and(|d| d.title() == "Edit Host of the SSH Configuration")
            });
            let dialog = window.session_dialog.borrow().upgrade().expect("dialog");
            wait_until("shown", || dialog.shown().name == alias);
            dialog
        };
        let answer = |dialog: &NewSessionDialog, response: &str| {
            wait_until("question", || dialog.question().is_some());
            let question = dialog.question().expect("question");
            let shown = (question.body().to_string(), question_lines(&question));
            // Below the lines: the word that leads to the page about it.
            assert_eq!(
                crate::help::tests::topic_in(&question),
                Some(crate::help::SSH_CONFIG)
            );
            question.emit_by_name::<()>("response", &[&response]);
            question.force_close();
            settle(50);
            shown
        };

        // Shown as the file says; the name stays.
        let dialog = edit("web1");
        let shown = dialog.shown();
        assert_eq!(
            (
                shown.host.as_str(),
                shown.user.as_str(),
                shown.port.as_str()
            ),
            ("192.0.2.10", "admin", "2222")
        );
        assert!(!dialog.name_editable());
        let note = dialog.config_note_text().expect("note");
        assert!(note.contains("From ~/.ssh/config."), "{note}");
        // Saved without a change: not a byte, no copy, no question.
        dialog.press_save();
        wait_until("saved", || dialog.saved());
        assert!(dialog.question().is_none());
        assert_eq!(read(), start);
        assert!(copies().is_empty());

        // One value and the comment of the session: the question shows the
        // lines, a copy comes first, the comment of the line stays.
        let dialog = edit("web1");
        let mut changed = dialog.shown();
        changed.host = "192.0.2.11".into();
        changed.extras.comment = "front".into();
        dialog.fill(&changed);
        dialog.press_save();
        let (body, lines) = answer(&dialog, "write");
        assert!(body.contains(".config.lotse-backup-DATE"), "{body}");
        assert!(
            lines.contains("-     7      HostName 192.0.2.10   # address"),
            "{lines}"
        );
        assert!(
            lines.contains("+     7      HostName 192.0.2.11   # address"),
            "{lines}"
        );
        wait_until("written", || dialog.saved());
        let first = start.replace("192.0.2.10   #", "192.0.2.11   #");
        assert_eq!(read(), first);
        assert!(
            std::fs::symlink_metadata(&link)
                .expect("link")
                .file_type()
                .is_symlink()
        );
        let mode = std::fs::metadata(&target)
            .expect("meta")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(copies().len(), 1);
        let copy = ssh.join(&copies()[0]);
        assert_eq!(std::fs::read_to_string(copy).expect("copy"), start);
        let listed = std::fs::read_to_string(&sessions).expect("sessions.toml");
        assert!(
            listed.contains("[ssh-host.web1]") && listed.contains("front"),
            "{listed}"
        );
        assert!(!read().contains("front"));

        // Asked again, without a second copy.
        let dialog = edit("web1");
        assert_eq!(dialog.shown().extras.comment, "front");
        let mut changed = dialog.shown();
        changed.port = "2200".into();
        dialog.fill(&changed);
        dialog.press_save();
        let (body, _) = answer(&dialog, "write");
        assert!(!body.contains("lotse-backup-DATE"), "{body}");
        wait_until("written", || dialog.saved());
        let second = first.replace("\tPort 2222", "\tPort 2200");
        assert_eq!(read(), second);
        assert_eq!(copies().len(), 1);

        // Changed meanwhile: read again, asked again, what the other wrote stays.
        let dialog = edit("web1");
        let mut changed = dialog.shown();
        changed.port = "2300".into();
        dialog.fill(&changed);
        let other = second.replace("User=admin", "User=root");
        std::fs::write(&target, &other).expect("write");
        dialog.press_save();
        answer(&dialog, "write");
        wait_until("asked again", || dialog.question().is_some());
        // Read again: the forwarding once, not twice.
        assert_eq!(dialog.shown().ssh.forwards.len(), 1);
        let (body, _) = answer(&dialog, "write");
        assert!(body.contains("changed meanwhile"), "{body}");
        wait_until("written", || dialog.saved());
        assert_eq!(read(), other.replace("\tPort 2200", "\tPort 2300"));

        // A line break never gets in.
        let dialog = edit("web1");
        let mut changed = dialog.shown();
        changed.host = "x\n    ProxyCommand touch /tmp/lotse-x".into();
        dialog.fill(&changed);
        assert!(!dialog.can_save());
        dialog.press_save();
        settle(100);
        assert!(dialog.question().is_none());
        dialog.close();
        let now = read();
        assert!(!now.contains("ProxyCommand"), "{now}");

        // What can only be read says why.
        let dialog = edit("twice");
        let note = dialog.config_note_text().expect("note");
        assert!(note.contains("IdentityFile can only be read"), "{note}");
        dialog.close();
        let dialog = edit("db1");
        let note = dialog.config_note_text().expect("note");
        assert!(note.contains("names more than this host"), "{note}");
        assert!(!dialog.host_editable());
        dialog.close();
        // Switched off in the settings: only to read.
        WidgetExt::activate_action(&window.window, "win.edit-ssh-config", None).expect("action");
        wait_until("off", || !window.settings.borrow().edit_ssh_config);
        let dialog = edit("web1");
        let note = dialog.config_note_text().expect("note");
        assert!(note.contains("switched off"), "{note}");
        assert!(!dialog.host_editable());
        dialog.close();
        WidgetExt::activate_action(&window.window, "win.edit-ssh-config", None).expect("action");
        wait_until("on", || window.settings.borrow().edit_ssh_config);

        // Deleted: the question names the block and who goes through it;
        // the comments around it stay, and so does the rest.
        let before = read();
        window.sessions.menu_of(Some("web1"));
        window.sessions.pick("delete");
        wait_until("question", || window.tree_question.upgrade().is_some());
        let question = window.tree_question.upgrade().expect("question");
        let body = question.body().to_string();
        assert!(body.contains("via"), "{body}");
        let lines = question_lines(&question);
        assert!(lines.contains("Host web1 # main"), "{lines}");
        // Its tunnels go only when asked to: the box is unchecked at first.
        let check = crate::new_session::question_check(&question).expect("check box");
        assert!(check.label().is_some_and(|l| l.contains("(1)")));
        assert!(!check.is_active());
        check.set_active(true);
        question.emit_by_name::<()>("response", &[&"delete"]);
        question.force_close();
        wait_until("deleted", || !has("web1"));
        // From its Host line to its last option.
        let block_start = before.find("Host web1").expect("block");
        let last = "\tLocalForward localhost:8080 127.0.0.1:80\n";
        let block_end = before.find(last).expect("block") + last.len();
        let mut expected = before.clone();
        expected.replace_range(block_start..block_end, "");
        assert_eq!(read(), expected);
        assert!(read().contains("# the web server\n"));
        let listed = std::fs::read_to_string(&sessions).expect("sessions.toml");
        assert!(!listed.contains("web1"), "{listed}");
        let saved = std::fs::read_to_string(&tunnels).expect("tunnels.toml");
        assert!(!saved.contains("web1") && saved.contains("via"), "{saved}");
        assert_eq!(copies().len(), 1);
        window.window.close();
        settle(200);
    }

    /// An RDP session becomes an SSH session and the other way round (GitHub
    /// issue 56): what falls away is said before, the way to it goes along.
    #[test]
    #[ignore = "needs a display"]
    fn a_session_changes_between_rdp_and_ssh() {
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let ssh_config = std::fs::read(home.join(".ssh/config")).expect("config");
        let config = glib::user_config_dir().join("lotse");
        let profile = config.join("rdp.d/till-7.toml");
        let ssh_file = home.join(".ssh/lotse_config.d/Till-7.conf");
        std::fs::create_dir_all(config.join("rdp.d")).expect("dir");
        std::fs::write(
            &profile,
            "name = 'Till 7'\nhost = '192.0.2.77'\nuser = 'me'\ndomain = 'CORP'\ncomment = 'mine'\ngateway = ['bastion']\n",
        )
        .expect("profile");
        let window = rdp_window();
        let has = |name: &str| window.sessions.texts().iter().any(|row| row == name);
        let edit = |row: &str| {
            wait_until("row", || has(row));
            window.sessions.menu_of(Some(row));
            window.sessions.pick("edit");
            wait_until("dialog", || {
                let dialog = window.session_dialog.borrow().upgrade();
                dialog.is_some_and(|dialog| dialog.title() == "Edit Session")
            });
            window.session_dialog.borrow().upgrade().expect("dialog")
        };
        let (ssh, rdp) = (0, 3);

        let dialog = edit("Till 7");
        assert_eq!(dialog.kinds_offered(), ["SSH", "RDP"]);
        dialog.click_tile(ssh);
        let shown = dialog.shown();
        // ssh gets one word, the name stays (GitHub issue 59).
        assert_eq!(
            (shown.name.as_str(), shown.title.as_str()),
            ("Till-7", "Till 7")
        );
        assert_eq!(shown.port, "");
        assert_eq!(shown.ssh.jump, "bastion");
        // Back again: as it was.
        dialog.click_tile(rdp);
        let shown = dialog.shown();
        assert_eq!(
            (shown.name.as_str(), shown.port.as_str()),
            ("Till 7", "3389")
        );
        assert_eq!(shown.gateway, ["bastion"]);
        // A port typed for one kind is not the one of the other.
        dialog.click_tile(ssh);
        dialog.type_port("2222");
        dialog.click_tile(rdp);
        assert_eq!(dialog.shown().port, "3389");
        dialog.click_tile(ssh);
        assert_eq!(dialog.shown().port, "2222");
        dialog.type_port("");
        dialog.press_save();
        wait_until("question", || dialog.question().is_some());
        let question = dialog.question().expect("question");
        assert_eq!(question.heading().as_deref(), Some("Change to SSH?"));
        assert_eq!(question.default_response().as_deref(), Some("cancel"));
        assert!(question.body().contains("\u{2022} Domain: CORP\n"));
        assert!(!question.body().contains("gateway"));
        // Declined: nothing happens, and the input stays.
        question.emit_by_name::<()>("response", &[&"cancel"]);
        question.force_close();
        settle(200);
        assert!(profile.exists() && !ssh_file.exists());
        assert_eq!(dialog.kinds_offered(), ["SSH", "RDP"]);
        dialog.press_save();
        wait_until("question", || dialog.question().is_some());
        let question = dialog.question().expect("question");
        question.emit_by_name::<()>("response", &[&"change"]);
        question.force_close();
        // The first SSH session of Lotse: the Include line is asked for, and
        // until then nothing is written.
        wait_until("include", || {
            let question = dialog.question();
            question.is_some_and(|q| q.heading().is_some_and(|h| h.contains("SSH Conf")))
        });
        assert!(profile.exists() && !ssh_file.exists());
        let question = dialog.question().expect("question");
        question.emit_by_name::<()>("response", &[&"add"]);
        question.force_close();
        wait_until("changed", || ssh_file.exists() && !profile.exists());
        let text = std::fs::read_to_string(&ssh_file).expect("ssh file");
        for line in [
            "# lotse-name: Till 7\n",
            "# lotse-comment: mine\n",
            "    HostName 192.0.2.77\n",
            "    User me\n",
            "    ProxyJump bastion\n",
        ] {
            assert!(text.contains(line), "{line} not in {text}");
        }
        assert!(!text.contains("3389"));
        // Its tab has the name, also when it is opened by the alias.
        for name in ["Till 7", "Till-7"] {
            wait_until("read", || window.sessions.title_of("Till-7").is_some());
            window.connect_by_name(name.to_owned());
            let named = || {
                let page = window.tabs.selected_page();
                page.filter(|page| page.title().starts_with("Till 7"))
            };
            wait_until("tab", || named().is_some());
            let open = window.open.borrow();
            let session = open.iter().find(|s| Some(&s.page) == named().as_ref());
            let session = session.expect("session");
            assert_eq!(session.alias.as_deref(), Some("Till-7"));
            assert_eq!(session.label, "me@Till 7");
        }

        // To RDP again: nothing falls away, so there is no question.
        // The question keeps its dialog.
        drop((question, dialog));
        wait_until("closed", || {
            window.session_dialog.borrow().upgrade().is_none()
        });
        wait_until("read", || {
            window.sessions.title_of("Till-7").as_deref() == Some("Till 7")
        });
        let dialog = edit("Till 7");
        dialog.click_tile(rdp);
        assert_eq!(dialog.shown().gateway, ["bastion"]);
        dialog.press_save();
        settle(500);
        assert_eq!(dialog.question().map(|q| q.body()), None);
        assert_eq!(dialog.error_text(), None);
        wait_until("back", || !ssh_file.exists() && profile.exists());
        let text = std::fs::read_to_string(&profile).expect("profile");
        assert!(text.contains("name = \"Till 7\"\n"), "{text}");
        assert!(text.contains("port = 3389\n"), "{text}");
        assert!(text.contains("gateway = [\"bastion\"]\n"), "{text}");
        settle(200);

        std::fs::remove_file(&profile).expect("clean");
        std::fs::write(home.join(".ssh/config"), ssh_config).expect("config");
        window.window.close();
        settle(200);
    }

    /// The menu of the session tree: sessions are edited, copied, moved and
    /// deleted, folders are made, renamed and deleted. HOME is a throwaway copy.
    #[test]
    #[ignore = "needs a display"]
    fn session_tree_menu_manages_sessions_and_folders() {
        use crate::store::{NewSession, SshOptions};
        use crate::tunnels::{Kind as Way, Tunnel};
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let config = std::fs::read(home.join(".ssh/config")).expect("config");
        let tree = || window.sessions.texts();
        let has = |name: &str| tree().iter().any(|row| row == name);
        let menu = |row: Option<&str>| window.sessions.menu_of(row);
        let enabled = |row: Option<&str>| -> Vec<bool> { menu(row).iter().map(|e| e.1).collect() };
        let file = |alias: &str| home.join(format!(".ssh/lotse_config.d/{alias}.conf"));
        let text = |alias: &str| std::fs::read_to_string(file(alias)).expect("session file");
        // Answers the question that is open; `typed` goes into its field.
        let answer = |typed: Option<&str>, response: &str| {
            wait_until("question", || window.tree_question.upgrade().is_some());
            let question = window.tree_question.upgrade().expect("question");
            if let Some(typed) = typed {
                let entry = question.extra_child().and_downcast::<gtk::Entry>();
                entry.expect("entry").set_text(typed);
            }
            question.emit_by_name::<()>("response", &[&response]);
            question.force_close();
            settle(50);
        };

        // A host of ~/.ssh/config is not Lotse's: it can only be moved.
        wait_until("tree", || has("web1"));
        let labels: Vec<String> = menu(Some("web1")).into_iter().map(|e| e.0).collect();
        assert_eq!(
            labels,
            [
                "Log In as Another User\u{2026}",
                "Edit\u{2026}",
                "Duplicate",
                "Move to Folder\u{2026}",
                "Delete\u{2026}",
                "Ping",
                "Check Ports\u{2026}"
            ]
        );
        // Since 1.3 it can be edited and deleted as well (decision 291).
        assert_eq!(
            enabled(Some("web1")),
            [true, true, false, true, true, true, true]
        );
        assert_eq!(enabled(Some("Databases 1")), [true; 6]);
        let labels: Vec<String> = menu(Some("Databases 1")).into_iter().map(|e| e.0).collect();
        assert_eq!(
            labels[4..],
            ["Open All Sessions", "Change Jump Hosts\u{2026}"]
        );
        // The free area: new session, new folder, and the jump hosts of all.
        assert_eq!(menu(None).len(), 3);
        assert!(window.sessions.menu_by_key("web1"));

        // A new session in a folder, with what only ssh knows.
        menu(Some("Databases 1"));
        window.sessions.pick("new-session");
        let dialog = window.session_dialog.borrow().upgrade().expect("dialog");
        assert_eq!(dialog.title(), "New Session");
        assert_eq!(dialog.shown().folder, "Databases");
        assert_eq!(dialog.more_shown(), (true, false));
        let options = SshOptions {
            key_file: "~/.ssh/id_test".into(),
            jump: "me@bastion".into(),
            x11: true,
            agent: false,
            command: "uptime".into(),
            keepalive: "30".into(),
            forwards: Vec::new(),
            compression: false,
            proxy_command: String::new(),
        };
        let forward = Tunnel::parse(Way::Local, "8080", "db:5432").expect("tunnel");
        dialog.fill(&NewSession {
            name: "fresh".into(),
            host: "192.0.2.60".into(),
            folder: "Databases".into(),
            ssh: SshOptions {
                forwards: vec![forward.clone()],
                ..options.clone()
            },
            ..NewSession::default()
        });
        assert_eq!(dialog.more_shown(), (true, true));
        // A forwarding of the ssh file is shown with its note. A session
        // that is not saved yet keeps no tunnels of Lotse: none is added
        // and none is turned into one.
        assert!(dialog.forwards_shown());
        assert_eq!(
            dialog.forward_titles(),
            ["Local port 8080 \u{2192} db:5432"]
        );
        assert!(!dialog.convert_now(0));
        assert!(!dialog.tunnel_list().can_add());
        dialog.press_save();
        wait_until("question", || dialog.question().is_some());
        let question = dialog.question().expect("question");
        question.emit_by_name::<()>("response", &[&"add"]);
        question.force_close();
        wait_until("saved", || has("fresh"));
        let saved = text("fresh");
        for line in [
            "# lotse-folder: Databases\n",
            "    IdentityFile ~/.ssh/id_test\n",
            "    ProxyJump me@bastion\n",
            "    ForwardX11 yes\n",
            "    ServerAliveInterval 30\n",
            "    RemoteCommand uptime\n    RequestTTY yes\n",
            "    LocalForward localhost:8080 db:5432\n",
        ] {
            assert!(saved.contains(line), "{line} not in {saved}");
        }
        assert!(!saved.contains("ForwardAgent"));
        assert_eq!(enabled(Some("fresh")), [true; 7]);

        // Editing shows what the file says, and what was added by hand stays.
        std::fs::write(file("fresh"), format!("{saved}    IPQoS throughput\n")).expect("write");
        menu(Some("fresh"));
        window.sessions.pick("edit");
        wait_until("dialog", || {
            let dialog = window.session_dialog.borrow().upgrade();
            dialog.is_some_and(|dialog| dialog.title() == "Edit Session")
        });
        let dialog = window.session_dialog.borrow().upgrade().expect("dialog");
        // To RDP and back, no other.
        assert_eq!(dialog.kinds_offered(), ["SSH", "RDP"]);
        // From the menu it starts on its first tab with something set, not
        // the name's; the keyboard is in no field of a tab that is not
        // shown, where it would keep Escape (GitHub issue 39).
        settle(300);
        assert_ne!(dialog.tabs_shown().2, "bookmark");
        assert!(!dialog.focus_hidden());
        dialog.close();
        wait_until("closed", || window.window.visible_dialog().is_none());
        // F2 starts on the name, on its tab (GitHub issues 36 and 39).
        window.sessions.select("fresh");
        assert!(window.sessions.press_key(gtk::gdk::Key::F2));
        let first = dialog;
        wait_until("dialog", || {
            let dialog = window.session_dialog.borrow().upgrade();
            dialog.is_some_and(|dialog| !Rc::ptr_eq(&dialog, &first))
        });
        drop(first);
        let dialog = window.session_dialog.borrow().upgrade().expect("dialog");
        wait_until("on the name", || dialog.focus_on_name());
        assert_eq!(dialog.tabs_shown().2, "bookmark");
        assert!(!dialog.focus_hidden());
        let shown = dialog.shown();
        assert_eq!(
            (shown.name.as_str(), shown.host.as_str()),
            ("fresh", "192.0.2.60")
        );
        let forward = Tunnel::parse(Way::Local, "8080", "db:5432").expect("tunnel");
        assert_eq!(
            shown.ssh,
            SshOptions {
                forwards: vec![forward],
                ..options
            }
        );
        dialog.fill(&NewSession {
            name: "fresher".into(),
            user: "me".into(),
            ..shown
        });
        // Now it can become a tunnel of Lotse: out of the ssh file once the
        // session is saved, into tunnels.toml under the name it gets.
        assert!(dialog.tunnel_list().can_add());
        assert!(dialog.convert_now(0));
        assert!(dialog.forward_titles().is_empty() && !dialog.forwards_shown());
        dialog.press_save();
        wait_until("renamed", || has("fresher") && !has("fresh"));
        assert!(!file("fresh").exists());
        let expected = saved
            .replace("Host fresh\n", "Host fresher\n")
            .replace("    LocalForward localhost:8080 db:5432\n", "")
            + "    IPQoS throughput\n    User me\n";
        assert_eq!(text("fresher"), expected);
        let kept = glib::user_config_dir().join("lotse/tunnels.toml");
        wait_until("converted", || {
            let text = std::fs::read_to_string(&kept).unwrap_or_default();
            text.contains("session = \"fresher\"\nkind = \"local\"\nlisten = 8080\nhost = \"db\"\nport = 5432\nauto = true\n")
        });

        // A copy, and moving it into a folder that does not exist yet.
        menu(Some("fresher"));
        window.sessions.pick("duplicate");
        wait_until("copy", || has("fresher-copy"));
        assert_eq!(
            text("fresher-copy"),
            expected.replace("Host fresher", "Host fresher-copy")
        );
        menu(Some("fresher-copy"));
        window.sessions.pick("move");
        let question = window.tree_question.upgrade().expect("question");
        let entry = question.extra_child().and_downcast::<gtk::Entry>();
        assert_eq!(entry.expect("entry").text(), "Databases");
        answer(Some("Lab/One"), "yes");
        wait_until("moved", || has("Lab 1") && has("One 1"));
        assert!(text("fresher-copy").contains("# lotse-folder: Lab/One\n"));
        // A host of ~/.ssh/config goes into sessions.toml.
        menu(Some("web1"));
        window.sessions.pick("move");
        answer(Some("Lab"), "yes");
        wait_until("listed", || has("Lab 2"));
        // Its row under "Favorites" starts from the folder that it is in.
        menu(Some("web1"));
        window.sessions.pick("move");
        let question = window.tree_question.upgrade().expect("question");
        let entry = question.extra_child().and_downcast::<gtk::Entry>();
        assert_eq!(entry.expect("entry").text(), "Lab");
        answer(None, "cancel");

        // Folders: made, renamed, and deleted without deleting a session.
        menu(Some("Lab 2"));
        window.sessions.pick("new-folder");
        // The keyboard is in the field at once (GitHub issue 61).
        wait_until("focus", || {
            let question = window.tree_question.upgrade();
            question.is_some_and(|q| {
                let field = q.extra_child().expect("field");
                gtk::prelude::RootExt::focus(&window.window)
                    .is_some_and(|at| at == field || at.is_ancestor(&field))
            })
        });
        answer(Some("Two"), "yes");
        wait_until("folder", || has("Two 0"));
        menu(None);
        window.sessions.pick("new-folder");
        answer(Some("a/b"), "yes");
        wait_until("refusal", || {
            window
                .messages
                .borrow()
                .iter()
                .any(|t| t.contains("cannot be used"))
        });
        menu(Some("One 1"));
        window.sessions.pick("rename-folder");
        answer(Some("First"), "yes");
        wait_until("renamed", || has("First 1"));
        assert!(text("fresher-copy").contains("# lotse-folder: Lab/First\n"));
        menu(Some("Lab 2"));
        window.sessions.pick("delete-folder");
        // Declined first: nothing happens.
        let question = window.tree_question.upgrade().expect("question");
        assert_eq!(question.default_response().as_deref(), Some("cancel"));
        answer(None, "cancel");
        settle(300);
        assert!(has("Lab 2"));
        menu(Some("Lab 2"));
        window.sessions.pick("delete-folder");
        answer(None, "yes");
        wait_until("folder gone", || !has("Lab 2") && !has("First 1"));
        assert!(has("fresher-copy") && file("fresher-copy").exists());
        assert!(!text("fresher-copy").contains("lotse-folder"));

        // Several sessions at once (GitHub issue 7): moved together.
        window.sessions.select("fresher");
        window.sessions.select_also("fresher-copy");
        let labels: Vec<String> = menu(Some("fresher-copy"))
            .into_iter()
            .map(|e| e.0)
            .collect();
        assert_eq!(
            labels,
            [
                "Open 2 Sessions",
                "Move to Folder\u{2026}",
                "Delete\u{2026}",
                "Change Jump Hosts\u{2026}"
            ]
        );
        window.sessions.pick("move-selected");
        answer(Some("Pair"), "yes");
        wait_until("both moved", || has("Pair 2"));
        for alias in ["fresher", "fresher-copy"] {
            assert!(text(alias).contains("# lotse-folder: Pair\n"), "{alias}");
        }
        // Both in one folder now: that folder is where the entry starts.
        window.sessions.select("fresher");
        window.sessions.select_also("fresher-copy");
        menu(Some("fresher-copy"));
        window.sessions.pick("move-selected");
        wait_until("question", || window.tree_question.upgrade().is_some());
        let question = window.tree_question.upgrade().expect("question");
        let entry = question.extra_child().and_downcast::<gtk::Entry>();
        assert_eq!(entry.expect("entry").text(), "Pair");
        answer(None, "cancel");

        // The jump hosts of a folder, replaced and removed together.
        menu(Some("Pair 2"));
        window.sessions.pick("change-ways");
        wait_until("question", || window.tree_question.upgrade().is_some());
        let question = window.tree_question.upgrade().expect("question");
        assert!(question.heading().is_some_and(|h| h.contains('2')));
        // Nothing to replace with yet.
        assert!(!question.is_response_enabled("yes"));
        crate::tree_actions::fill_ways(&question, false, "bastion.example.org");
        assert!(question.is_response_enabled("yes"));
        answer(None, "yes");
        let jumped = |alias: &str| text(alias).contains("ProxyJump bastion.example.org\n");
        wait_until("replaced", || jumped("fresher") && jumped("fresher-copy"));
        menu(Some("Pair 2"));
        window.sessions.pick("change-ways");
        wait_until("question", || window.tree_question.upgrade().is_some());
        let question = window.tree_question.upgrade().expect("question");
        crate::tree_actions::fill_ways(&question, true, "");
        answer(None, "yes");
        wait_until("removed", || {
            !text("fresher").contains("ProxyJump") && !text("fresher-copy").contains("ProxyJump")
        });

        // Deleting a session asks first.
        menu(Some("fresher"));
        window.sessions.pick("delete");
        answer(None, "cancel");
        settle(300);
        assert!(file("fresher").exists());
        menu(Some("fresher"));
        window.sessions.pick("delete");
        answer(None, "yes");
        wait_until("deleted", || !has("fresher"));
        assert!(!file("fresher").exists() && file("fresher-copy").exists());
        // ~/.ssh/config got its one line and nothing else.
        let now = std::fs::read(home.join(".ssh/config")).expect("config");
        let expected = [b"Include lotse_config.d/*.conf\n".to_vec(), config].concat();
        assert_eq!(now, expected);

        // Two folders at once by the key Delete, after one question (GitHub
        // issue 18); the session in one of them stays and moves up.
        menu(None);
        window.sessions.pick("new-folder");
        answer(Some("Empty"), "yes");
        wait_until("folder", || has("Empty 0") && has("Pair 1"));
        window.sessions.select("Pair 1");
        window.sessions.select_also("Empty 0");
        assert!(window.sessions.press_key(gtk::gdk::Key::Delete));
        wait_until("question", || window.tree_question.upgrade().is_some());
        let question = window.tree_question.upgrade().expect("question");
        assert_eq!(question.heading().as_deref(), Some("Delete 2 Folders?"));
        assert_eq!(question.default_response().as_deref(), Some("cancel"));
        answer(None, "yes");
        wait_until("folders gone", || !has("Pair 1") && !has("Empty 0"));
        assert!(has("fresher-copy") && !text("fresher-copy").contains("lotse-folder"));

        // Two deleted at once by the key Delete, after one question.
        menu(Some("fresher-copy"));
        window.sessions.pick("duplicate");
        let copy_of = || {
            tree()
                .into_iter()
                .find(|row| row.starts_with("fresher-copy-"))
        };
        wait_until("copy", || copy_of().is_some());
        let copy = copy_of().expect("copy");
        window.sessions.select("fresher-copy");
        window.sessions.select_also(&copy);
        assert!(window.sessions.press_key(gtk::gdk::Key::Delete));
        let question = window.tree_question.upgrade().expect("question");
        assert_eq!(question.default_response().as_deref(), Some("cancel"));
        answer(None, "yes");
        wait_until("both deleted", || !has("fresher-copy") && !has(&copy));
        assert!(!file("fresher-copy").exists() && !file(&copy).exists());

        // A folder deleted with its sessions, ticked in the question (GitHub
        // issue 17); a host of ~/.ssh/config in it only moves up.
        let dialog = window.new_session();
        settle(100);
        dialog.fill(&NewSession {
            name: "doomed".into(),
            host: "192.0.2.62".into(),
            folder: "Gone".into(),
            ..NewSession::default()
        });
        dialog.press_save();
        wait_until("saved", || has("doomed") && has("Gone 1"));
        menu(Some("web1"));
        window.sessions.pick("move");
        answer(Some("Gone"), "yes");
        wait_until("moved", || has("Gone 2"));
        menu(Some("Gone 2"));
        window.sessions.pick("delete-folder");
        wait_until("question", || window.tree_question.upgrade().is_some());
        let question = window.tree_question.upgrade().expect("question");
        assert!(
            question.body().contains("~/.ssh/config"),
            "{}",
            question.body()
        );
        let check = question.extra_child().and_downcast::<gtk::CheckButton>();
        let check = check.expect("check box");
        assert!(!check.is_active());
        check.set_active(true);
        answer(None, "yes");
        wait_until("folder and session gone", || {
            !has("Gone 2") && !has("doomed")
        });
        assert!(!file("doomed").exists());
        assert!(has("web1"));
        assert_eq!(
            std::fs::read(home.join(".ssh/config")).expect("config"),
            expected
        );
        window.window.close();
    }

    /// The list of suggestions below a field, and whether it is open.
    fn suggestion_list(entry: &gtk::Entry) -> Option<(gtk::ListBox, bool)> {
        fn list_in(widget: &gtk::Widget) -> Option<gtk::ListBox> {
            if let Some(list) = widget.downcast_ref::<gtk::ListBox>() {
                return Some(list.clone());
            }
            let mut child = widget.first_child();
            while let Some(inner) = child {
                if let Some(list) = list_in(&inner) {
                    return Some(list);
                }
                child = inner.next_sibling();
            }
            None
        }
        let mut child = entry.first_child();
        while let Some(widget) = child {
            if widget.has_css_class("suggestions") {
                return list_in(&widget).map(|list| (list, widget.is_visible()));
            }
            child = widget.next_sibling();
        }
        None
    }

    /// What the list below a field of a folder offers, if it is open.
    fn suggested(entry: &gtk::Entry) -> Option<Vec<String>> {
        let (list, open) = suggestion_list(entry)?;
        if !open {
            return None;
        }
        let mut out = Vec::new();
        while let Some(row) = list.row_at_index(i32::try_from(out.len()).ok()?) {
            let label = row.child().and_downcast::<gtk::Label>()?;
            out.push(label.label().to_string());
        }
        Some(out)
    }

    /// Presses at a point of the window or dialog around a field as a click
    /// does, for the open list of suggestions. False if nothing waits for one.
    fn press_beside_suggestions(around: &gtk::Widget, x: f64, y: f64) -> bool {
        let gesture = around
            .observe_controllers()
            .snapshot()
            .into_iter()
            .filter_map(|c| c.downcast::<gtk::GestureClick>().ok())
            .find(|c| c.name().as_deref() == Some(crate::suggest::BESIDE));
        if let Some(gesture) = &gesture {
            gesture.emit_by_name::<()>("pressed", &[&1i32, &x, &y]);
        }
        gesture.is_some()
    }

    /// Picks the suggestion at `index` below a field, as a click does.
    fn pick_suggestion(entry: &gtk::Entry, index: i32) {
        let (list, _) = suggestion_list(entry).expect("suggestions");
        list.row_at_index(index).expect("row").activate();
    }

    /// Sessions are dragged onto folders of the tree, one or all of a
    /// selection; not onto Favorites (GitHub issue 51). HOME is a throwaway
    /// copy.
    #[test]
    #[ignore = "needs a display"]
    fn sessions_are_dragged_onto_folders() {
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let tree = || window.sessions.texts();
        wait_until("tree", || tree().iter().any(|row| row == "web1"));
        let has = |name: &str| tree().iter().any(|row| row == name);
        let moving = gtk::gdk::DragAction::MOVE;
        let none = gtk::gdk::DragAction::empty();
        // One session onto a folder.
        assert_eq!(
            window.sessions.drag_onto("loose", "Databases 1"),
            (moving, true)
        );
        wait_until("into Databases", || has("Databases 2"));
        // From Favorites onto a folder in a folder: the session moves, its
        // place in Favorites stays.
        assert_eq!(
            window.sessions.drag_onto("web1", "Floor 1 1"),
            (moving, true)
        );
        wait_until("into Floor 1", || has("Floor 1 2") && has("Office 2"));
        assert_eq!(tree()[1], "web1");
        // Not onto Favorites, and nothing from a folder or a heading.
        assert_eq!(window.sessions.drag_onto("db1", "rds1"), (none, false));
        assert!(!window.sessions.drag_onto("Office 2", "Databases 2").1);
        assert!(!window.sessions.drag_onto("[Favorites]", "Databases 2").1);
        // Onto the folder that it is in: nothing to do.
        assert_eq!(
            window.sessions.drag_onto("db1", "Databases 2"),
            (moving, false)
        );
        settle(200);
        assert!(has("Databases 2"));
        // A selection goes together, from the row of one of them.
        window.sessions.select("db1");
        window.sessions.select_also("loose");
        assert_eq!(
            window.sessions.drag_onto("loose", "Floor 1 2"),
            (moving, true)
        );
        wait_until("both moved", || has("Floor 1 4") && has("Databases 0"));
        // A row of the folder takes them into that folder too, and the top
        // node to the top of the tree.
        assert_eq!(
            window.sessions.drag_onto("db1", "Databases 0"),
            (moving, true)
        );
        wait_until("back", || has("Databases 1") && has("Floor 1 3"));
        assert_eq!(
            window.sessions.drag_onto("loose", "[User sessions]"),
            (moving, true)
        );
        wait_until("to the top", || has("Floor 1 2"));
        let rows = tree();
        assert_eq!(rows.last().map(String::as_str), Some("loose"), "{rows:?}");
        let profile = home.join(".config/lotse/rdp.d/loose.toml");
        let text = std::fs::read_to_string(profile).expect("profile");
        assert!(!text.contains("folder = \"Office"), "{text}");
        window.window.close();
        settle(200);
    }

    /// The folders of the tree are offered where a folder is typed: in the
    /// dialog of a session and in the question of a move (GitHub issue 52).
    /// HOME is a throwaway copy.
    #[test]
    #[ignore = "needs a display"]
    fn folders_are_offered_where_a_folder_is_typed() {
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let tree = || window.sessions.texts();
        wait_until("tree", || tree().iter().any(|row| row == "web1"));
        let all = ["Databases", "Office", "Office/Floor 1"];
        assert_eq!(window.sessions.folder_names(), all);

        // The dialog of a new session in a folder: the folder is filled in
        // without opening the list.
        window.sessions.menu_of(Some("Databases 1"));
        window.sessions.pick("new-session");
        let dialog = window.session_dialog.borrow().upgrade().expect("dialog");
        let entry = dialog.folder_entry();
        settle(100);
        assert_eq!(entry.text(), "Databases");
        assert_eq!(suggested(&entry), None);
        // Typing shows the folders that contain the text.
        entry.set_text("floor");
        settle(50);
        assert_eq!(
            suggested(&entry).as_deref(),
            Some(&["Office/Floor 1".to_owned()][..])
        );
        entry.set_text("");
        settle(50);
        assert_eq!(suggested(&entry), None);
        // The symbol at the end shows all of them; a pick fills the field
        // and offers the folders below it.
        entry.emit_by_name::<()>("icon-press", &[&gtk::EntryIconPosition::Secondary]);
        settle(50);
        assert_eq!(suggested(&entry), Some(all.map(str::to_owned).to_vec()));
        pick_suggestion(&entry, 1);
        settle(50);
        assert_eq!(entry.text(), "Office");
        assert_eq!(
            suggested(&entry).as_deref(),
            Some(&["Office/Floor 1".to_owned()][..])
        );
        pick_suggestion(&entry, 0);
        settle(50);
        assert_eq!(entry.text(), "Office/Floor 1");
        assert_eq!(suggested(&entry), None);
        // A click beside the field closes the list, though the focus stays in
        // the field (GitHub issue 53); one into the field does not.
        // A dialog keeps the clicks for itself, so the dialog has to hear them.
        let root = entry.ancestor(adw::Dialog::static_type()).expect("dialog");
        let root = &root;
        assert!(!press_beside_suggestions(root, 2.0, 2.0));
        entry.grab_focus();
        entry.emit_by_name::<()>("icon-press", &[&gtk::EntryIconPosition::Secondary]);
        settle(50);
        assert!(suggested(&entry).is_some());
        let field = entry.compute_bounds(root).expect("bounds").center();
        assert!(press_beside_suggestions(
            root,
            field.x().into(),
            field.y().into()
        ));
        settle(50);
        assert!(suggested(&entry).is_some());
        assert!(press_beside_suggestions(root, 2.0, 2.0));
        settle(50);
        assert_eq!(suggested(&entry), None);
        assert_eq!(entry.text(), "Office/Floor 1");
        assert!(!press_beside_suggestions(root, 2.0, 2.0));
        // A new folder can still be typed.
        entry.set_text("Lab/New");
        settle(50);
        assert_eq!(suggested(&entry), None);
        assert_eq!(dialog.shown().folder, "Lab/New");
        dialog.close();
        settle(100);

        // The question of a move offers them as well.
        window.sessions.menu_of(Some("web1"));
        window.sessions.pick("move");
        wait_until("question", || window.tree_question.upgrade().is_some());
        let question = window.tree_question.upgrade().expect("question");
        let entry = question
            .extra_child()
            .and_downcast::<gtk::Entry>()
            .expect("entry");
        settle(100);
        assert_eq!(suggested(&entry), None);
        entry.set_text("data");
        settle(50);
        assert_eq!(
            suggested(&entry).as_deref(),
            Some(&["Databases".to_owned()][..])
        );
        pick_suggestion(&entry, 0);
        settle(50);
        assert_eq!(entry.text(), "Databases");
        question.emit_by_name::<()>("response", &[&"yes"]);
        question.force_close();
        wait_until("moved", || tree().iter().any(|row| row == "Databases 2"));
        window.window.close();
        settle(200);
    }

    /// Both kinds of sessions through the dialog. HOME is a throwaway copy.
    /// "Only in Lotse" in the question about the Include line: ~/.ssh/config
    /// stays as it is, and ssh reads the configuration of Lotse (decision 359).
    #[test]
    #[ignore = "needs a display and a stand-in ssh"]
    fn only_in_lotse_leaves_ssh_config_alone() {
        use crate::new_session::ONLY_IN_LOTSE;
        use crate::store::NewSession;
        let log = std::env::var("LOTSE_TEST_SSH_LOG").expect("run through scripts/ui-test.sh");
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let config = home.join(".ssh/config");
        let old = std::fs::read(&config).expect("config");
        let save = |name: &str| {
            let dialog = window.new_session();
            settle(100);
            dialog.fill(&NewSession {
                name: name.into(),
                host: "192.0.2.61".into(),
                ..NewSession::default()
            });
            dialog.press_save();
            dialog
        };
        let file = |name: &str| home.join(format!(".ssh/lotse_config.d/{name}.conf"));
        let lotse = glib::user_config_dir().join("lotse");
        let settings = || std::fs::read_to_string(lotse.join("settings.toml")).unwrap_or_default();

        let dialog = save("kept");
        wait_until("question", || dialog.question().is_some());
        let question = dialog.question().expect("question");
        assert!(
            question.body().contains("ssh_config_include"),
            "{}",
            question.body()
        );
        assert_eq!(question.response_label(ONLY_IN_LOTSE), "Only in _Lotse");
        question.emit_by_name::<()>("response", &[&ONLY_IN_LOTSE]);
        question.force_close();
        wait_until("saved", || file("kept").exists());
        assert_eq!(std::fs::read(&config).expect("config"), old);
        assert!(!home.join(".ssh/.config.lotse-backup-1").exists());
        assert!(
            settings().contains("ssh_config_include = false"),
            "{}",
            settings()
        );
        let own = lotse.join("ssh_config");
        let text = std::fs::read_to_string(&own).expect("own configuration");
        assert!(
            text.contains("Include ~/.ssh/lotse_config.d/*.conf\nInclude ~/.ssh/config\n"),
            "{text}"
        );

        // The next session is not asked about.
        let dialog = save("second");
        wait_until("saved", || file("second").exists());
        assert!(dialog.question().is_none());
        assert_eq!(std::fs::read(&config).expect("config"), old);

        // Other settings of the window are saved; the choice stays.
        window.set_show_ssh_hosts(true);
        wait_until("settings", || settings().contains("show-ssh-hosts = true"));
        assert!(
            settings().contains("ssh_config_include = false"),
            "{}",
            settings()
        );

        // ssh is given the configuration of Lotse.
        window.open_ssh(&Target::alias("kept"));
        let calls = wait_for_calls(&log, 1);
        assert_eq!(calls[0][..2], ["-F".to_owned(), own.display().to_string()]);
    }

    #[test]
    #[ignore = "needs a display"]
    fn new_session_dialog_saves_and_reloads() {
        use crate::store::{Kind, NewSession};
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let ssh = NewSession {
            name: "fresh".into(),
            host: "192.0.2.60".into(),
            port: "2200".into(),
            user: "me".into(),
            folder: "Databases".into(),
            favorite: true,
            ..NewSession::default()
        };
        let old = std::fs::read(home.join(".ssh/config")).expect("config");
        let tree = || window.sessions.texts();
        assert!(!tree().contains(&"fresh".to_owned()));

        // What the toolbar button does.
        assert!(window.window.visible_dialog().is_none());
        WidgetExt::activate_action(&window.window, "win.new-session", None).expect("action");
        settle(100);
        let shown = window.window.visible_dialog().expect("dialog");
        assert_eq!(shown.title(), "New Session");
        shown.force_close();
        settle(100);

        let dialog = window.new_session();
        settle(100);
        assert!(!dialog.can_save());
        assert!(!dialog.domain_shown() && !dialog.clipboard_shown());
        assert!(!dialog.sign_out_shown());
        assert_eq!(dialog.error_text(), None);
        dialog.fill(&NewSession {
            name: "a b".into(),
            ..ssh.clone()
        });
        // Spaces in the name are fine (GitHub issue 59), not in the host.
        assert!(dialog.can_save());
        dialog.fill(&NewSession {
            host: "a b".into(),
            ..ssh.clone()
        });
        assert!(!dialog.can_save());
        assert!(dialog.error_text().is_some());
        dialog.fill(&ssh);
        assert!(dialog.can_save());
        dialog.press_save();
        // Neither a second save nor closing while this one runs.
        assert!(!dialog.can_save() && !dialog.can_close());

        // The first time, the change of ~/.ssh/config is shown. Declined, nothing
        // is written and the input stays.
        wait_until("question", || dialog.question().is_some());
        settle(50);
        let question = dialog.question().expect("question");
        let body = question.body();
        for part in [
            "Include lotse_config.d/*.conf",
            &home.join(".ssh/config").display().to_string(),
            &home
                .join(".ssh/.config.lotse-backup-1")
                .display()
                .to_string(),
        ] {
            assert!(body.contains(part), "{part} not in {body}");
        }
        assert_eq!(question.default_response().as_deref(), Some("cancel"));
        question.emit_by_name::<()>("response", &[&"cancel"]);
        question.force_close();
        settle(200);
        assert_eq!(
            std::fs::read(home.join(".ssh/config")).expect("config"),
            old
        );
        assert!(!home.join(".ssh/lotse_config.d").exists());
        assert!(!home.join(".ssh/.config.lotse-backup-1").exists());
        assert!(dialog.can_save() && dialog.can_close());
        assert!(dialog.question().is_none());

        dialog.press_save();
        wait_until("second question", || dialog.question().is_some());
        settle(50);
        let question = dialog.question().expect("question");
        question.emit_by_name::<()>("response", &[&"add"]);
        question.force_close();
        // In the favorites and in the existing folder.
        wait_until("reload", || {
            tree().iter().filter(|t| *t == "fresh").count() == 2
        });
        let new = std::fs::read(home.join(".ssh/config")).expect("config");
        let expected = [b"Include lotse_config.d/*.conf\n".to_vec(), old.clone()].concat();
        assert_eq!(new, expected);
        let backup = std::fs::read(home.join(".ssh/.config.lotse-backup-1")).expect("backup");
        assert_eq!(backup, old);

        // An existing name is reported and the dialog stays.
        let dialog = window.new_session();
        dialog.fill(&ssh);
        dialog.press_save();
        wait_until("refusal", || dialog.error_text().is_some());
        assert!(dialog.can_save() && dialog.can_close());
        dialog.close();
        settle(50);

        let dialog = window.new_session();
        dialog.fill(&NewSession {
            kind: Kind::Rdp,
            name: "Win box".into(),
            domain: "DOM".into(),
            port: String::new(),
            folder: "Brand/New".into(),
            favorite: false,
            clipboard: ClipMode::Off,
            sign_out: Some(true),
            ..ssh
        });
        assert!(dialog.clipboard_shown());
        assert!(dialog.domain_shown());
        // Signing out on "Disconnect" (GitHub issue 45).
        assert!(dialog.sign_out_shown() && dialog.shown().sign_out == Some(true));
        assert!(dialog.can_save());
        dialog.press_save();
        let file = glib::user_config_dir().join("lotse/rdp.d/win-box.toml");
        wait_until("profile", || file.exists());
        let text = std::fs::read_to_string(&file).expect("profile");
        assert!(text.contains("clipboard = \"off\""), "{text}");
        assert!(text.contains("sign-out = true"), "{text}");
        wait_until("reload", || tree().contains(&"Win box".to_owned()));
        assert_eq!(
            std::fs::read(home.join(".ssh/config")).expect("config"),
            new
        );
        // Telnet, serial and SFTP show only their own rows.
        let dialog = window.new_session();
        let telnet = NewSession {
            kind: Kind::Telnet,
            name: "Old switch".into(),
            host: "192.0.2.7".into(),
            port: String::new(),
            user: String::new(),
            domain: String::new(),
            folder: "Network".into(),
            favorite: true,
            ..NewSession::default()
        };
        dialog.fill(&telnet);
        let rows = ["Name", "Host", "Port", "Folder"];
        assert_eq!(dialog.rows_shown(), rows);
        // A user from an earlier kind in the hidden row does not count.
        dialog.fill(&NewSession {
            user: "me".into(),
            ..telnet.clone()
        });
        assert!(dialog.can_save());
        let line = NewSession {
            kind: Kind::Serial,
            name: "Console".into(),
            serial: crate::plain::Serial {
                device: "/dev/ttyUSB7".into(),
                baud: 115_200,
                data_bits: 7,
                parity: crate::plain::Parity::Even,
                stop_bits: 2,
                flow: crate::plain::Flow::Software,
            },
            ..NewSession::default()
        };
        dialog.fill(&line);
        let rows = [
            "Name",
            "Folder",
            "Device",
            "Speed (baud)",
            "Data bits",
            "Parity",
            "Stop bits",
            "Flow control",
        ];
        assert_eq!(dialog.rows_shown(), rows);
        dialog.fill(&NewSession {
            serial: crate::plain::Serial {
                device: "ttyUSB7".into(),
                ..line.serial.clone()
            },
            ..line.clone()
        });
        assert!(!dialog.can_save());
        assert_eq!(
            dialog.error_text().as_deref(),
            Some("The device must be a path such as /dev/ttyUSB0.")
        );
        dialog.fill(&line);
        assert!(dialog.can_save());
        dialog.press_save();
        let saved = glib::user_config_dir().join("lotse/sessions.d/console.toml");
        wait_until("serial file", || saved.exists());
        let text = std::fs::read_to_string(&saved).expect("file");
        for part in [
            "device = \"/dev/ttyUSB7\"",
            "baud = 115200",
            "data-bits = 7",
            "parity = \"even\"",
            "stop-bits = 2",
            "flow = \"software\"",
        ] {
            assert!(text.contains(part), "{part} not in {text}");
        }
        wait_until("serial in tree", || tree().contains(&"Console".to_owned()));
        let dialog = window.new_session();
        dialog.fill(&NewSession {
            kind: Kind::Sftp,
            name: "Files".into(),
            host: "192.0.2.8".into(),
            user: "me".into(),
            ..NewSession::default()
        });
        assert!(dialog.rows_shown().contains(&"Specify user".to_owned()));
        assert!(!dialog.rows_shown().contains(&"Domain".to_owned()));
        dialog.press_save();
        wait_until("sftp in tree", || tree().contains(&"Files".to_owned()));
        let dialog = window.new_session();
        dialog.fill(&NewSession {
            kind: Kind::Ftps,
            name: "Backups".into(),
            host: "192.0.2.9".into(),
            user: "me@corp".into(),
            port: "2121".into(),
            ..NewSession::default()
        });
        let rows = ["Name", "Host", "Port", "Specify user", "Folder"];
        assert_eq!(dialog.rows_shown(), rows);
        dialog.press_save();
        let saved = glib::user_config_dir().join("lotse/sessions.d/backups.toml");
        wait_until("ftps file", || saved.exists());
        let text = std::fs::read_to_string(&saved).expect("file");
        assert!(
            text.contains("type = \"ftps\"") && text.contains("user = \"me@corp\""),
            "{text}"
        );
        assert!(
            text.contains("port = 2121") && !text.contains("password"),
            "{text}"
        );
        // VNC: no user row, and a user from before does not count.
        let dialog = window.new_session();
        let vnc = NewSession {
            kind: Kind::Vnc,
            name: "Screen".into(),
            host: "192.0.2.10".into(),
            user: "me".into(),
            ..NewSession::default()
        };
        dialog.fill(&vnc);
        let rows = ["Name", "Host", "Port", "Folder"];
        assert_eq!(dialog.rows_shown(), rows);
        assert!(dialog.can_save());
        dialog.press_save();
        let saved = glib::user_config_dir().join("lotse/sessions.d/screen.toml");
        wait_until("vnc file", || saved.exists());
        let text = std::fs::read_to_string(&saved).expect("file");
        assert!(
            text.contains("type = \"vnc\"")
                && text.contains("port = 5900")
                && !text.contains("user"),
            "{text}"
        );
        wait_until("vnc in tree", || tree().contains(&"Screen".to_owned()));
        let dialog = window.new_session();
        dialog.fill(&telnet);
        dialog.press_save();
        wait_until("telnet in tree", || {
            tree().iter().filter(|t| *t == "Old switch").count() == 2
        });
        assert_eq!(
            std::fs::read(home.join(".ssh/config")).expect("config"),
            new
        );
        // The state goes away with the dialog.
        let weak = Rc::downgrade(&dialog);
        drop(dialog);
        settle(500);
        assert!(weak.upgrade().is_none());
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. Lotse's own symbols in the tree, the
    /// tabs, the toolbar and the session dialog; folders in color; a symbol
    /// chosen for a folder and one written for a session.
    #[test]
    #[ignore = "needs a display"]
    fn own_symbols_everywhere() {
        use crate::extras::Icon;
        use crate::sidebar::symbol_icon;
        use crate::tabstrip::kind_icon;
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        // The bundle is there for the icon theme.
        let theme = gtk::IconTheme::for_display(&WidgetExt::display(&window.window));
        let kinds = [
            Kind::Ssh,
            Kind::Rdp,
            Kind::Telnet,
            Kind::Serial,
            Kind::Sftp,
            Kind::Ftp,
            Kind::Ftps,
            Kind::Vnc,
        ];
        let names = kinds
            .map(kind_icon)
            .into_iter()
            .chain(Icon::ALL.map(symbol_icon));
        for name in names {
            assert!(theme.has_icon(name), "{name}");
        }
        // The tree: the kind of a session, colored folders.
        wait_until("tree", || {
            window.sessions.texts().contains(&"web1".to_owned())
        });
        settle(200);
        let own = |name: &str| Some(name.to_owned());
        assert_eq!(
            window.sessions.icons_of("web1"),
            (None, own(kind_icon(Kind::Ssh)))
        );
        assert_eq!(
            window.sessions.icons_of("rds1"),
            (None, own(kind_icon(Kind::Rdp)))
        );
        assert_eq!(
            window.sessions.icons_of("Databases 1"),
            (own("folder"), None)
        );
        // A symbol for a folder, from the Tools menu.
        window.sessions.select("Databases 1");
        WidgetExt::activate_action(&window.window, "win.folder-symbol-selected", None)
            .expect("action");
        let question = window.tree_question.upgrade().expect("question");
        assert_eq!(question.heading().as_deref(), Some("Symbol of the Folder"));
        let choice = question
            .extra_child()
            .and_downcast::<gtk::DropDown>()
            .expect("choice");
        assert_eq!(choice.selected(), 0);
        choice.set_selected(3);
        question.emit_by_name::<()>("response", &[&"set"]);
        question.force_close();
        let tree = home.join(".config/lotse/sessions.toml");
        wait_until("stored", || {
            std::fs::read_to_string(&tree).is_ok_and(|t| t.contains("icon = \"database\""))
        });
        wait_until("folder symbol", || {
            window.sessions.icons_of("Databases 1")
                == (own("folder"), own(symbol_icon(Icon::Database)))
        });
        // A symbol written for a session stands for its kind in the tree.
        let desk = home.join(".config/lotse/rdp.d/desk.toml");
        let text = std::fs::read_to_string(&desk).expect("profile");
        std::fs::write(&desk, format!("{text}icon = \"windows\"\n")).expect("write");
        WidgetExt::activate_action(&window.window, "win.reload-sessions", None).expect("action");
        wait_until("session symbol", || {
            window.sessions.icons_of("Desk PC") == (None, own(symbol_icon(Icon::Windows)))
        });
        // Tabs: the kind, a terminal for a local one.
        let command = Command {
            env: Vec::new(),
            argv: ["sh", "-c", "sleep 30"].map(str::to_owned).to_vec(),
            title: "here".into(),
        };
        window.open_terminal(&command, None);
        let page = window.tabs.selected_page().expect("page");
        assert_eq!(
            window.strip.icon_of(&page).as_deref(),
            Some(crate::icons::TERMINAL)
        );
        window.open_terminal(&command, Some("web1".into()));
        let page = window.tabs.selected_page().expect("page");
        assert_eq!(
            window.strip.icon_of(&page).as_deref(),
            Some(kind_icon(Kind::Ssh))
        );
        // The toolbar (step 38, decision 274): every button a symbol of 32
        // pixels above its text, all of the same height and width.
        fn find(widget: &gtk::Widget, class: &str) -> Option<gtk::Widget> {
            if widget.has_css_class(class) {
                return Some(widget.clone());
            }
            let mut child = widget.first_child();
            while let Some(inner) = child {
                if let Some(found) = find(&inner, class) {
                    return Some(found);
                }
                child = inner.next_sibling();
            }
            None
        }
        let row = find(window.window.upcast_ref(), "main-toolbar").expect("toolbar");
        let mut buttons = Vec::new();
        let mut widths = Vec::new();
        let mut child = row.first_child();
        while let Some(widget) = child {
            if widget.has_css_class("tool") {
                let content = if let Some(menu) = widget.downcast_ref::<gtk::MenuButton>() {
                    menu.child()
                } else {
                    widget.downcast_ref::<gtk::Button>().and_then(|b| b.child())
                };
                let content = content.expect("content");
                let image = content
                    .first_child()
                    .and_downcast::<gtk::Image>()
                    .expect("image");
                let label = content
                    .last_child()
                    .and_downcast::<gtk::Label>()
                    .expect("label");
                // With padding and border, which a menu button has inside.
                let (width, height) = toolbar::outer_size(&widget, &row);
                buttons.push((label.label().to_string(), image.pixel_size(), height));
                widths.push(width);
            }
            child = widget.next_sibling();
        }
        let labels: Vec<&str> = buttons.iter().map(|(l, ..)| l.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Session",
                "Tools",
                "View",
                "Split",
                "MultiExec",
                "Tunneling",
                "Settings",
                "Help"
            ]
        );
        assert!(
            buttons.iter().all(|(_, size, _)| *size == 32),
            "{buttons:?}"
        );
        assert!(
            widths[0] > 0 && widths.iter().all(|w| *w == widths[0]),
            "{widths:?}"
        );
        let height = buttons[0].2;
        assert!(
            height > 0 && buttons.iter().all(|(.., h)| *h == height),
            "{buttons:?}"
        );
        // The tiles of the session dialog.
        let dialog = window.new_session();
        assert_eq!(
            dialog.tile_icons(),
            [
                Kind::Ssh,
                Kind::Sftp,
                Kind::Ftp,
                Kind::Rdp,
                Kind::Vnc,
                Kind::Telnet,
                Kind::Serial
            ]
            .map(kind_icon)
        );
        dialog.close();
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. The start page is the first tab: quick
    /// connect, the sessions opened last as tiles, buttons for a new session
    /// and a local terminal; it is shown when no tab is left.
    #[test]
    #[ignore = "needs a display"]
    fn start_page_with_recent_sessions() {
        use crate::tabstrip::kind_icon;
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        // Kept from an earlier run; a session that is gone is left out.
        let state = home.join(".local/state/lotse");
        std::fs::create_dir_all(&state).expect("state");
        let file = state.join("recent.toml");
        std::fs::write(&file, "sessions = [\"gone\", \"db1\"]\n").expect("recent");
        let window = rdp_window();
        settle(300);
        // It starts with a terminal; the start page is the tab before it.
        assert_eq!(window.tabs.n_pages(), 1);
        assert!(!window.strip.home_shown() && !window.strip.home_marked());
        window.strip.show_home(true);
        assert!(window.strip.home_marked());
        assert_eq!(window.views.visible_child_name().as_deref(), Some("home"));
        assert_eq!(window.active_page(), None);
        assert!(!window.status_dot.is_visible());
        assert_eq!(
            window.home.action_texts(),
            ["New session", "Local terminal"]
        );
        wait_until("tiles", || window.home.tiles().len() == 1);
        assert!(!window.home.shows_empty());
        assert!(!window.home.places_take_focus());
        assert_eq!(
            window.home.tiles(),
            [("db1".to_owned(), kind_icon(Kind::Ssh).to_owned())]
        );
        let names = || -> Vec<String> { window.home.tiles().into_iter().map(|(n, _)| n).collect() };
        // A session from the tree comes first; its tab is shown.
        window.sessions.activate_host("web1");
        wait_until("tab", || window.tabs.n_pages() == 2);
        assert!(!window.strip.home_shown() && !window.strip.home_marked());
        assert_eq!(window.views.visible_child_name().as_deref(), Some("tabs"));
        assert_eq!(names(), ["web1", "db1"]);
        // The file keeps what is not shown: the session may come back.
        let kept = || crate::recent::parse(&std::fs::read_to_string(&file).unwrap_or_default());
        wait_until("saved", || kept() == ["web1", "gone", "db1"]);
        // A tile opens its session.
        window.strip.show_home(true);
        window.home.press_tile("db1");
        wait_until("tile", || window.tabs.n_pages() == 3);
        assert!(!window.strip.home_shown());
        assert_eq!(names(), ["db1", "web1"]);
        // The quick connect of the start page.
        window.strip.show_home(true);
        let entry = window.home.entry();
        entry.set_text("no host here");
        entry.emit_activate();
        assert!(entry.has_css_class("error"));
        assert_eq!(window.tabs.n_pages(), 3);
        entry.set_text("no host her");
        assert!(!entry.has_css_class("error"));
        entry.set_text("me@127.0.0.1:2200");
        entry.emit_activate();
        wait_until("quick", || window.tabs.n_pages() == 4);
        assert_eq!(entry.text(), "");
        assert!(!window.strip.home_shown());
        // A typed address is no session of the tree.
        assert_eq!(names(), ["db1", "web1"]);
        // A tab that closes behind the start page does not end it; the
        // next tab does.
        window.strip.show_home(true);
        let behind = window.tabs.selected_page().expect("page");
        window.tabs.close_page(&behind);
        settle(100);
        assert_eq!(window.tabs.n_pages(), 3);
        assert!(window.strip.home_shown());
        WidgetExt::activate_action(&window.window, "win.next-tab", None).expect("action");
        assert!(!window.strip.home_shown());
        // Without tabs the start page is shown.
        while let Some(page) = window.tabs.selected_page() {
            window.tabs.close_page(&page);
            settle(50);
        }
        wait_until("home", || window.strip.home_shown());
        assert_eq!(window.views.visible_child_name().as_deref(), Some("home"));
        // Its button for a local terminal.
        WidgetExt::activate_action(&window.window, "win.new-tab", None).expect("action");
        assert_eq!(window.tabs.n_pages(), 1);
        assert!(!window.strip.home_shown());
        assert_eq!(window.views.visible_child_name().as_deref(), Some("tabs"));
        window.window.close();
        settle(200);
    }

    fn sample_of_mobaxterm() -> std::path::PathBuf {
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let source = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/mobaxterm/sample.mxtsessions"
        );
        let file = home.join("sample.mxtsessions");
        std::fs::copy(source, &file).expect("copy");
        file
    }

    fn import_dialog_of(window: &MainWindow, old: Option<&Rc<ImportDialog>>) -> Rc<ImportDialog> {
        let new = || {
            let shown = window.import_dialog.borrow().upgrade();
            shown.filter(|d| old.is_none_or(|old| !Rc::ptr_eq(d, old)))
        };
        let failed = || {
            let messages = window.messages.borrow();
            messages
                .iter()
                .find(|m| m.contains("cannot be imported"))
                .cloned()
        };
        let end = Instant::now() + Duration::from_secs(10);
        while new().is_none() && failed().is_none() && Instant::now() < end {
            settle(50);
        }
        assert_eq!(failed(), None);
        let messages = window.messages.borrow().clone();
        new().unwrap_or_else(|| panic!("no preview: {messages:?}"))
    }

    /// Run with: scripts/ui-test.sh. A file of MobaXterm is shown before it
    /// is imported: each session with a check box; ~/.ssh/config gets its
    /// Include line only after the question; the report names what was done.
    /// A second import meets taken names: skipped unless renamed.
    #[test]
    #[ignore = "needs a display"]
    fn sessions_are_imported_from_mobaxterm() {
        let window = rdp_window();
        settle(300);
        let home = glib::home_dir();
        let file = sample_of_mobaxterm();
        let config = home.join(".ssh/config");
        let old = std::fs::read_to_string(&config).expect("config");
        window.import_file(file.clone(), ImportSource::MobaXterm);
        let dialog = import_dialog_of(&window, None);
        let row = |name: &str, conflict: bool| (name.to_owned(), true, conflict);
        assert_eq!(
            dialog.shown(),
            [
                row("GiteaPublic", false),
                row("RDS Host", false),
                row("NextcloudDMZ", false)
            ]
        );
        for name in ["GiteaPublic", "RDS Host", "NextcloudDMZ"] {
            dialog.set_checked(name, false);
        }
        assert!(!dialog.can_import());
        dialog.set_checked("GiteaPublic", true);
        dialog.set_checked("RDS Host", true);
        assert!(dialog.can_import());
        dialog.press_import();
        // Nothing is written before the question is answered.
        wait_until("question", || dialog.answer("add"));
        wait_until("report", || dialog.report().is_some());
        let report = dialog.report().expect("report");
        assert!(report.contains("Imported: 2"), "{report}");
        let now = std::fs::read_to_string(&config).expect("config");
        assert!(
            now.ends_with(&old) && now.starts_with("Include lotse_config.d/"),
            "{now}"
        );
        assert_eq!(now.lines().count(), old.lines().count() + 1);
        dialog.close_report();
        wait_until("tree", || {
            let texts = window.sessions.texts();
            texts.contains(&"GiteaPublic".to_owned()) && texts.contains(&"RDS Host".to_owned())
        });
        assert!(!window.sessions.texts().contains(&"NextcloudDMZ".to_owned()));
        let gitea = crate::manage::read(
            &home,
            &paths().config(),
            &crate::manage::Target::Ssh("GiteaPublic".into()),
        )
        .expect("read");
        assert_eq!(
            gitea.ssh.jump,
            "alice@jump.example.org:22,alice@jump-dmz.example.org:22,alice-wan@jump-wan.example.org:22"
        );
        assert_eq!(gitea.extras.comment, "Gitea Server");

        // Again: two names are taken now.
        window.import_file(file, ImportSource::MobaXterm);
        let again = import_dialog_of(&window, Some(&dialog));
        assert_eq!(
            again.shown(),
            [
                row("GiteaPublic", true),
                row("RDS Host", true),
                row("NextcloudDMZ", false)
            ]
        );
        again.choose("RDS Host", Choice::Rename);
        again.press_import();
        wait_until("report", || again.report().is_some());
        let report = again.report().expect("report");
        assert!(report.contains("Imported: 2"), "{report}");
        assert!(
            report.contains("Renamed: RDS Host to RDS Host (2)"),
            "{report}"
        );
        assert!(report.contains("Not imported: GiteaPublic"), "{report}");
        // No second Include line.
        assert_eq!(std::fs::read_to_string(&config).expect("config"), now);
        again.close_report();
        wait_until("renamed", || {
            window.sessions.texts().contains(&"RDS Host (2)".to_owned())
        });
        assert!(window.sessions.texts().contains(&"NextcloudDMZ".to_owned()));
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. Chosen sessions and folders go into one
    /// file; sessions of ~/.ssh/config are shown but not exported. Imported
    /// again, every name is taken and can be replaced.
    #[test]
    #[ignore = "needs a display"]
    fn sessions_are_exported_and_imported_again() {
        let window = rdp_window();
        settle(300);
        let home = glib::home_dir();
        window.import_file(sample_of_mobaxterm(), ImportSource::MobaXterm);
        let first = import_dialog_of(&window, None);
        first.press_import();
        wait_until("question", || first.answer("add"));
        wait_until("report", || first.report().is_some());
        first.close_report();

        window.export_sessions();
        wait_until("export", || {
            window.export_dialog.borrow().upgrade().is_some()
        });
        let export = window.export_dialog.borrow().upgrade().expect("export");
        let shown = export.shown();
        // Simple hosts of ~/.ssh/config go along (decision 293), others not.
        assert!(
            shown.contains(&("web1".to_owned(), true, true)),
            "{shown:?}"
        );
        assert!(
            shown.contains(&("db1".to_owned(), false, false)),
            "{shown:?}"
        );
        assert!(
            shown.contains(&("GiteaPublic".to_owned(), true, true)),
            "{shown:?}"
        );
        // The folder takes its sessions along.
        export.set_folder(&["DMZ"], false);
        assert!(
            export
                .shown()
                .contains(&("NextcloudDMZ".to_owned(), false, true))
        );
        export.set_session("RDS Host", false);
        assert!(
            export
                .shown()
                .contains(&("RDS Host".to_owned(), false, true))
        );
        export.set_session("RDS Host", true);
        assert!(export.can_export());
        let file = home.join("exported.toml");
        export.write_to(file.clone());
        wait_until("written", || {
            window
                .messages
                .borrow()
                .iter()
                .any(|m| m.starts_with("Sessions exported"))
        });
        assert!(
            window
                .messages
                .borrow()
                .contains(&"Sessions exported: 8".to_owned()),
            "{:?}",
            window.messages.borrow()
        );
        // An option that Lotse cannot show is not taken along.
        assert!(
            window.messages.borrow().iter().any(|m| m
                .starts_with("Exported without what belongs to this computer: ")
                && m.contains("web1 (without User: set more than once in the block)")
                && m.contains("web1 (without serveraliveinterval, which ")),
            "{:?}",
            window.messages.borrow()
        );
        let text = std::fs::read_to_string(&file).expect("file");
        assert!(
            text.contains("name = \"GiteaPublic\"")
                && text.contains("gateway = [\"alice@jump.example.org:22\"]"),
            "{text}"
        );
        assert!(
            !text.contains("NextcloudDMZ")
                && text.contains("name = \"web1\"")
                && !text.contains("name = \"db1\""),
            "{text}"
        );

        window.import_file(file, ImportSource::Lotse);
        let again = import_dialog_of(&window, Some(&first));
        let names: Vec<(String, bool)> =
            again.shown().into_iter().map(|(n, _, c)| (n, c)).collect();
        assert!(
            names.contains(&("GiteaPublic".to_owned(), true)),
            "{names:?}"
        );
        assert!(names.contains(&("RDS Host".to_owned(), true)), "{names:?}");
        again.choose("GiteaPublic", Choice::Replace);
        again.press_import();
        wait_until("report", || again.report().is_some());
        let report = again.report().expect("report");
        assert!(report.contains("Replaced: GiteaPublic"), "{report}");
        again.close_report();

        // To MobaXterm, without the hosts of ~/.ssh/config: the line of
        // the file that GiteaPublic came from, through two imports.
        *window.export_dialog.borrow_mut() = std::rc::Weak::new();
        window.export_sessions();
        wait_until("export", || {
            window.export_dialog.borrow().upgrade().is_some()
        });
        let export = window.export_dialog.borrow().upgrade().expect("export");
        export.set_format(crate::export_dialog::Format::MobaXterm);
        export.set_include_config(false);
        assert!(
            export.shown().contains(&("web1".to_owned(), true, false)),
            "{:?}",
            export.shown()
        );
        let file = home.join("exported.mxtsessions");
        export.write_to(file.clone());
        wait_until("report", || export.report().is_some());
        let report = export.report().expect("report");
        assert!(report.starts_with("Left out: "), "{report}");
        let bytes = std::fs::read(&file).expect("file");
        assert!(bytes.starts_with(b"[Bookmarks]\r\nSubRep=\r\nImgNum=42\r\n"));
        let sample = std::fs::read(sample_of_mobaxterm()).expect("sample");
        let line = sample
            .split(|b| *b == b'\n')
            .find(|l| l.starts_with(b"GiteaPublic="))
            .expect("line");
        assert!(
            bytes.windows(line.len()).any(|w| w == line),
            "{}",
            String::from_utf8_lossy(&bytes)
        );
        assert!(!String::from_utf8_lossy(&bytes).contains("web1="));
        export.close_report();
        settle(200);

        // As a page of HTML with links (decision 294); the box for links
        // only for the page. Read again, the file of Lotse on it counts.
        *window.export_dialog.borrow_mut() = std::rc::Weak::new();
        window.export_sessions();
        wait_until("export", || {
            window.export_dialog.borrow().upgrade().is_some()
        });
        let export = window.export_dialog.borrow().upgrade().expect("export");
        assert!(!export.links_offered());
        export.set_format(crate::export_dialog::Format::Html);
        assert!(export.links_offered());
        let file = home.join("exported.html");
        export.write_to(file.clone());
        wait_until("report", || export.report().is_some());
        let report = export.report().expect("report");
        assert!(report.contains("Links for MobaXterm: "), "{report}");
        let page = std::fs::read_to_string(&file).expect("page");
        assert!(page.contains("<meta name=\"generator\" content=\"Lotse "));
        assert!(page.contains("<pre id=\"lotse-sessions\" hidden>"));
        let theirs = include_str!("../tests/fixtures/mobaxterm/sample.html");
        let link = theirs
            .split('\'')
            .find(|part| part.starts_with("mobaxterm:GiteaPublic"))
            .expect("link");
        assert!(page.contains(&format!("href=\"{link}\"")), "{page}");
        export.close_report();
        settle(200);
        // Without links, none, and the report does not name them.
        *window.export_dialog.borrow_mut() = std::rc::Weak::new();
        window.export_sessions();
        wait_until("export", || {
            window.export_dialog.borrow().upgrade().is_some()
        });
        let plain = window.export_dialog.borrow().upgrade().expect("export");
        plain.set_format(crate::export_dialog::Format::Html);
        plain.set_links(false);
        let without = home.join("without-links.html");
        plain.write_to(without.clone());
        wait_until("report", || plain.report().is_some());
        let report = plain.report().expect("report");
        assert!(!report.contains("Links for MobaXterm"), "{report}");
        let text = std::fs::read_to_string(&without).expect("page");
        assert!(!text.contains("mobaxterm:") && text.contains("GiteaPublic"));
        plain.close_report();
        settle(200);
        window.import_file(file, ImportSource::MobaXterm);
        let third = import_dialog_of(&window, Some(&again));
        let names: Vec<String> = third.shown().into_iter().map(|(n, _, _)| n).collect();
        assert!(names.contains(&"web1".to_owned()), "{names:?}");
        assert_eq!(
            names.iter().filter(|n| *n == "GiteaPublic").count(),
            1,
            "{names:?}"
        );
        third.close();
        settle(200);
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. Importing and exporting are under
    /// "Tools" and, for importing, on the start page.
    #[test]
    #[ignore = "needs a display"]
    fn import_and_export_are_offered() {
        let window = rdp_window();
        settle(300);
        assert_eq!(
            window.home.import_texts(),
            ["Import from MobaXterm…", "Import Sessions…"]
        );
        for name in ["import-mobaxterm", "import-sessions", "export-sessions"] {
            let action = window.window.lookup_action(name).expect(name);
            assert!(action.is_enabled(), "{name}");
        }
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. A comment is kept with the session.
    #[test]
    #[ignore = "needs a display"]
    fn new_session_dialog_keeps_a_comment() {
        use crate::store::{Kind, NewSession};
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let dialog = window.new_session();
        let mut session = NewSession {
            kind: Kind::Telnet,
            name: "Noted".into(),
            host: "192.0.2.80".into(),
            ..NewSession::default()
        };
        session.extras.comment = "Rack 3, Büro".into();
        dialog.fill(&session);
        assert_eq!(dialog.shown().extras.comment, "Rack 3, Büro");
        session.extras.comment = "two\nlines".into();
        dialog.fill(&session);
        assert!(!dialog.can_save());
        session.extras.comment = "Rack 3, Büro".into();
        dialog.fill(&session);
        assert!(dialog.can_save());
        dialog.press_save();
        let file = home.join(".config/lotse/sessions.d/noted.toml");
        wait_until("saved", || file.exists());
        let text = std::fs::read_to_string(&file).expect("file");
        assert!(text.contains("comment = \"Rack 3, Büro\""), "{text}");
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. RDP and VNC sessions keep an SSH gateway
    /// through the dialog: a session or a host with port and user, never
    /// both; other kinds have none. The tab "Network" is not shown for them
    /// (decision 255).
    #[test]
    #[ignore = "needs a display"]
    fn new_session_dialog_takes_an_ssh_gateway() {
        use crate::store::{Kind, NewSession};
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let values = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let network = || "Network".to_owned();
        let dialog = window.new_session();
        let rdp = NewSession {
            kind: Kind::Rdp,
            name: "Behind".into(),
            host: "192.0.2.70".into(),
            gateway: values(&["bastion"]),
            ..NewSession::default()
        };
        dialog.set_sessions(values(&["bastion", "inner"]));
        dialog.fill(&rdp);
        // Shown for RDP and VNC as well (decision 290).
        assert!(dialog.tabs_shown().1.contains(&network()));
        assert_eq!(dialog.network_rows(), (true, false));
        assert_eq!(dialog.shown().gateway, rdp.gateway);
        assert!(dialog.can_save());
        // Stations added, moved and removed; the order is kept.
        let list = dialog.gateway_list();
        list.type_host("jump.example.org", "2222", "alice");
        list.press_add();
        list.choose_session("inner");
        list.press_add();
        assert_eq!(
            list.titles(),
            ["1. bastion", "2. alice@jump.example.org:2222", "3. inner"]
        );
        list.press(2, 0);
        assert_eq!(
            dialog.shown().gateway,
            ["bastion", "inner", "alice@jump.example.org:2222"]
        );
        list.press(0, 1);
        list.press(2, 2);
        assert_eq!(dialog.shown().gateway, ["inner", "bastion"]);
        // What the line to add one holds counts; what is no station is refused.
        list.type_host("last.example.org", "", "");
        assert_eq!(
            dialog.shown().gateway,
            ["inner", "bastion", "last.example.org"]
        );
        list.type_host("a b", "", "");
        assert!(!dialog.can_save());
        let text = dialog.error_text().unwrap_or_default();
        assert!(text.starts_with("The SSH gateway is not valid"), "{text}");
        list.type_host("", "", "");
        assert!(dialog.can_save());
        // SSH has its jump host there, telnet no tab "Network" at all.
        dialog.fill(&NewSession {
            kind: Kind::Ssh,
            name: "behind".into(),
            ..rdp.clone()
        });
        assert_eq!(dialog.network_rows(), (false, true));
        assert!(dialog.shown().gateway.is_empty());
        // Its jump hosts are the same kind of list, written as ProxyJump.
        let jumps = dialog.jump_list();
        jumps.choose_session("bastion");
        jumps.press_add();
        jumps.type_host("j2.example.org", "2200", "me");
        jumps.press_add();
        assert_eq!(dialog.shown().ssh.jump, "bastion,me@j2.example.org:2200");
        jumps.press(1, 0);
        assert_eq!(dialog.shown().ssh.jump, "me@j2.example.org:2200,bastion");
        dialog.fill(&NewSession {
            kind: Kind::Telnet,
            ..rdp.clone()
        });
        assert!(!dialog.tabs_shown().1.contains(&network()));
        assert!(dialog.shown().gateway.is_empty());
        // VNC behind a host with port and user, saved.
        let vnc = NewSession {
            kind: Kind::Vnc,
            name: "Screen".into(),
            host: "192.0.2.71".into(),
            gateway: values(&["bastion", "me@127.0.0.1:2222"]),
            ..NewSession::default()
        };
        dialog.fill(&vnc);
        assert_eq!(dialog.network_rows(), (true, false));
        assert!(dialog.can_save());
        dialog.press_save();
        let file = home.join(".config/lotse/sessions.d/screen.toml");
        wait_until("saved", || file.exists());
        let text = std::fs::read_to_string(&file).expect("file");
        assert!(
            text.contains("gateway = [\"bastion\", \"me@127.0.0.1:2222\"]\n"),
            "{text}"
        );
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. Step 42: a fixed size, a framed block of
    /// basic settings with a heading per kind, fields in two columns that
    /// close up, "Specify user", OK and Cancel in the middle, and without a
    /// host OK is insensitive and the host is marked.
    #[test]
    #[ignore = "needs a display"]
    fn session_dialog_is_laid_out_in_two_columns() {
        use crate::store::{Kind, NewSession, SshOptions};
        let window = rdp_window();
        settle(300);
        let dialog = window.new_session();
        // Laid out once it has a width; under load that takes longer than
        // a fixed pause.
        wait_until("laid out", || dialog.width_and_buttons().0 > 0);
        settle(100);
        let (width, buttons) = dialog.width_and_buttons();
        // The height is that of what is shown (another test).
        assert_eq!(width, 860);
        assert_eq!(buttons, ["_OK", "_Cancel"]);
        assert_eq!(dialog.heading(), "Basic SSH settings");
        // Fields 28 px with their border, tabs as high, and room for the two
        // lines of a serial line whatever the kind.
        assert_eq!(dialog.heights(), (28, 28, 64));
        // Empty: OK is insensitive and the host is marked from the start.
        assert!(!dialog.can_save() && dialog.layout().0);
        let ssh = NewSession {
            kind: Kind::Ssh,
            name: "web1".into(),
            host: "192.0.2.20".into(),
            ..NewSession::default()
        };
        dialog.fill(&ssh);
        assert!(dialog.can_save() && !dialog.layout().0);
        dialog.fill(&NewSession {
            host: String::new(),
            ..ssh.clone()
        });
        assert!(!dialog.can_save() && dialog.layout().0);
        dialog.fill(&ssh);
        // The user counts only where it is ticked.
        assert!(dialog.shown().user.is_empty());
        dialog.type_user(Some("admin"));
        assert_eq!(dialog.shown().user, "admin");
        dialog.type_user(None);
        assert!(dialog.shown().user.is_empty());
        // The keyboard reaches everything: Alt+U goes on to the field, the
        // buttons that choose a path take the focus.
        assert!(dialog.press_specify_user_key());
        dialog.type_user(None);
        assert!(dialog.choosers_focusable());
        // Bookmark in front: two columns, labels before their fields.
        let at = |text: &str, column: i32, row: i32| (text.to_owned(), column, row);
        assert_eq!(
            dialog.layout().1,
            [
                at("Name", 1, 0),
                at("Folder", 3, 0),
                at("Comment", 1, 1),
                at("Symbol", 3, 1),
                at("Favorite", 1, 2),
                at("Offered as jump host", 3, 2),
            ]
        );
        // Something set under Advanced brings it to the front.
        dialog.fill(&NewSession {
            ssh: SshOptions {
                x11: true,
                ..SshOptions::default()
            },
            ..ssh.clone()
        });
        assert_eq!(
            dialog.layout().1,
            [
                at("Key file", 1, 0),
                at("Keepalive", 3, 0),
                at("Command at login", 1, 1),
                at("Forward X11", 3, 1),
                at("Forward the agent", 1, 2),
                at("Compression", 3, 2),
                at("Follow terminal folder", 1, 3),
                at("Server load", 3, 3),
            ]
        );
        // RDP: the hidden SSH fields leave no gap.
        dialog.press_tile(3);
        assert_eq!(dialog.heading(), "Basic RDP settings");
        assert_eq!(
            dialog.layout().1,
            [
                at("Clipboard", 1, 0),
                at("Decoding", 3, 0),
                at("Sign out when disconnecting", 1, 1),
            ]
        );
        for (tile, heading) in [
            (1, "Basic SFTP settings"),
            (2, "Basic FTP settings"),
            (4, "Basic VNC settings"),
            (5, "Basic Telnet settings"),
            (6, "Basic serial line settings"),
        ] {
            dialog.press_tile(tile);
            assert_eq!(dialog.heading(), heading);
        }
        // A serial line needs no host, and its empty line takes no room.
        assert!(!dialog.layout().0);
        assert!(!dialog.serial_state().0);
        dialog.fill(&NewSession {
            kind: Kind::Serial,
            name: "Console".into(),
            ..NewSession::default()
        });
        assert_eq!(dialog.serial_state(), (false, true));
        dialog.close();
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. A click beside a dialog closes it, as
    /// Escape does, but not once something in it was changed by hand.
    #[test]
    #[ignore = "needs a display"]
    fn a_click_beside_a_dialog_closes_it_unless_it_was_changed() {
        /// A click of the primary button on a point of the dialog.
        fn click(dialog: &adw::Dialog, x: f64, y: f64) {
            let controllers = dialog.observe_controllers();
            let gesture = (0..controllers.n_items())
                .filter_map(|i| controllers.item(i).and_downcast::<gtk::GestureClick>())
                .find(|c| c.name().as_deref() == Some(crate::widgets::BESIDE))
                .expect("gesture");
            for signal in ["pressed", "released"] {
                gesture.emit_by_name::<()>(signal, &[&1i32, &x, &y]);
            }
            settle(400);
        }
        let window = rdp_window();
        settle(300);
        let open = || window.window.visible_dialog();
        let inside = |dialog: &adw::Dialog| {
            let (x, y) = (dialog.width() / 2, dialog.height() / 2);
            click(dialog, f64::from(x), f64::from(y));
        };

        // Untouched: a click inside keeps it, one beside closes it.
        window.new_session();
        settle(400);
        let dialog = open().expect("new session");
        assert_eq!(dialog.width(), window.window.width());
        inside(&dialog);
        assert!(open().is_some());
        click(&dialog, 5.0, 5.0);
        assert!(open().is_none());

        // Changed after a click inside: it stays, until changed back.
        window.new_session();
        settle(400);
        let dialog = open().expect("new session");
        inside(&dialog);
        let host = dialog.focus().and_downcast::<gtk::Text>().expect("host");
        host.set_text("web.example.org");
        click(&dialog, 5.0, 5.0);
        assert!(open().is_some(), "the input was lost");
        host.set_text("");
        click(&dialog, 5.0, 5.0);
        assert!(open().is_none());

        // Another tab in front is no change.
        window.new_session();
        settle(400);
        let dialog = open().expect("new session");
        inside(&dialog);
        let tabs = dialog
            .child()
            .and_then(|child| find_below::<adw::ViewStack>(&child))
            .expect("tabs");
        tabs.set_visible_child_name("advanced");
        click(&dialog, 5.0, 5.0);
        assert!(open().is_none());

        // Jump hosts are no fields: one added, which empties its line again,
        // and one removed both count.
        let session = window.new_session();
        settle(400);
        let dialog = open().expect("new session");
        let jumps = session.jump_list();
        jumps.type_host("jump.example.org", "", "");
        jumps.press_add();
        click(&dialog, 5.0, 5.0);
        assert!(open().is_some(), "the added jump host was lost");
        session.close();
        settle(200);
        let with_jump = crate::store::NewSession {
            name: "web1".into(),
            host: "192.0.2.20".into(),
            ssh: crate::store::SshOptions {
                jump: "jump.example.org".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let target = crate::manage::Target::Ssh("web1".into());
        let edit = NewSessionDialog::edit(target, &with_jump, |_| {});
        edit.present(&window.window);
        settle(400);
        let dialog = open().expect("edit session");
        // The third button of a station removes it.
        edit.jump_list().press(0, 2);
        click(&dialog, 5.0, 5.0);
        assert!(open().is_some(), "the removed jump host came back");
        edit.close();
        settle(200);

        // Untouched, the dialogs with input close too.
        let target = crate::manage::Target::Ssh("web1".into());
        let edit = NewSessionDialog::edit(target, &with_jump, |_| {});
        edit.present(&window.window);
        settle(600);
        click(&open().expect("edit session"), 5.0, 5.0);
        assert!(open().is_none(), "edit session");
        let editor = crate::tunnel_editor::TunnelEditor::new(&window.ssh_sessions(), None, None);
        editor.present(&window.window);
        settle(600);
        click(&open().expect("tunnel editor"), 5.0, 5.0);
        assert!(open().is_none(), "tunnel editor");
        window.export_sessions();
        wait_until("export", || open().is_some());
        settle(600);
        click(&open().expect("export"), 5.0, 5.0);
        assert!(open().is_none(), "export");

        // A question with a field closes while nothing was typed, one
        // without a field never (GitHub issue 54).
        let ask = |request| {
            window.tree_request(request);
            settle(400);
            let question = open().and_downcast::<adw::AlertDialog>();
            question.expect("question")
        };
        let question = ask(crate::sidebar::Request::NewFolder(Vec::new()));
        inside(question.upcast_ref());
        assert!(open().is_some());
        let field = question.extra_child().and_downcast::<gtk::Entry>();
        let field = field.expect("field");
        field.set_text("Office/Floor 1");
        click(question.upcast_ref(), 5.0, 5.0);
        assert!(open().is_some(), "the typed folder was lost");
        field.set_text("");
        click(question.upcast_ref(), 5.0, 5.0);
        assert!(open().is_none(), "new folder");
        let question = ask(crate::sidebar::Request::DeleteFolder {
            path: vec!["Office".into()],
            inside: Default::default(),
        });
        let controllers = question.observe_controllers();
        assert!(
            !(0..controllers.n_items())
                .filter_map(|i| controllers.item(i).and_downcast::<gtk::GestureClick>())
                .any(|c| c.name().as_deref() == Some(crate::widgets::BESIDE))
        );
        question.force_close();
        settle(300);

        // The settings are saved at once and close whatever was done.
        let prefs = window.show_preferences(None);
        settle(400);
        let prefs: &adw::Dialog = prefs.dialog.upcast_ref();
        inside(prefs);
        assert!(open().is_some());
        click(prefs, 5.0, 5.0);
        assert!(open().is_none(), "settings");
        window.window.close();
        settle(200);
    }

    /// The first widget of the type below one.
    fn find_below<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Option<T> {
        if let Some(found) = widget.downcast_ref::<T>() {
            return Some(found.clone());
        }
        let mut next = widget.first_child();
        while let Some(child) = next {
            if let Some(found) = find_below(&child) {
                return Some(found);
            }
            next = child.next_sibling();
        }
        None
    }

    /// Run with: scripts/ui-test.sh. GitHub issue 2: the dialog is as high as
    /// the tab in front needs, with no empty area in its block, and the same
    /// again when that tab is back.
    #[test]
    #[ignore = "needs a display"]
    fn session_dialog_is_as_high_as_its_tab() {
        let window = rdp_window();
        settle(300);
        window.new_session();
        settle(600);
        let dialog = window.window.visible_dialog().expect("new session");
        let child = dialog.child().expect("content");
        let tabs = find_below::<adw::ViewStack>(&child).expect("tabs");
        let shown = |name: &str| {
            tabs.set_visible_child_name(name);
            settle(600);
            let page = tabs.visible_child().expect("page");
            let needed = page.measure(gtk::Orientation::Vertical, tabs.width()).1;
            assert_eq!(tabs.height(), needed, "{name}: empty area");
            (child.height(), tabs.height())
        };
        let bookmark = shown("bookmark");
        let network = shown("network");
        assert!(network.1 > bookmark.1, "{network:?} {bookmark:?}");
        // GitHub issue 15: the label of a list of stations and its "i" are
        // level with the line of fields, not above it.
        let page = tabs.visible_child().expect("page");
        let middle = |widget: &gtk::Widget| {
            let bounds = widget.compute_bounds(&page).expect("bounds");
            bounds.y() + bounds.height() / 2.0
        };
        let mut level = 0;
        let mut next = find_below::<gtk::Grid>(&page).and_then(|grid| grid.first_child());
        while let Some(widget) = next {
            next = widget.next_sibling();
            let Some(label) = widget.downcast_ref::<gtk::Label>() else {
                continue;
            };
            let Some(field) = label.mnemonic_widget().filter(|f| f.is_visible()) else {
                continue;
            };
            let (Some(entry), Some(info)) = (
                find_below::<gtk::Entry>(&field),
                find_below::<gtk::MenuButton>(&field),
            ) else {
                continue;
            };
            let line = middle(entry.upcast_ref());
            let text = label.text();
            for (what, at) in [
                ("label", middle(label.upcast_ref())),
                ("i", middle(info.upcast_ref())),
            ] {
                assert!(
                    (at - line).abs() <= 2.0,
                    "{text}: {what} at {at}, fields at {line}"
                );
            }
            level += 1;
        }
        assert!(level > 0, "no list of stations shown");
        assert_eq!(network.0 - bookmark.0, network.1 - bookmark.1);
        assert_eq!(shown("bookmark"), bookmark);
        // A window lower than the form: the dialog fits in and scrolls.
        window.window.set_default_size(1100, 420);
        tabs.set_visible_child_name("network");
        wait_until("lower", || window.window.height() <= 420);
        settle(600);
        let scrolled = tabs
            .ancestor(gtk::ScrolledWindow::static_type())
            .and_downcast::<gtk::ScrolledWindow>()
            .expect("scrolled");
        let range = scrolled.vadjustment();
        assert!(
            child.height() <= window.window.height(),
            "{}",
            child.height()
        );
        assert!(range.upper() > range.page_size(), "{}", range.upper());
        dialog.force_close();
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. The kinds are tiles, the rest is in tabs
    /// that only the kinds that need them show. What the tabs hold is stored,
    /// shown again for a change, and used by the tabs of the session.
    #[test]
    #[ignore = "needs a display"]
    fn new_session_dialog_has_tiles_and_tabs() {
        use crate::extras::{Extras, Icon};
        use crate::settings::TerminalColors;
        use crate::store::{Kind, NewSession};
        let home = glib::home_dir();
        assert!(
            home.to_string_lossy().contains("lotse-ui"),
            "not a test home"
        );
        let window = rdp_window();
        settle(300);
        let dialog = window.new_session();
        settle(100);
        let (tiles, tabs, front) = dialog.tabs_shown();
        assert_eq!(
            tiles,
            ["SSH", "SFTP", "FTP", "RDP", "VNC", "Telnet", "Serial"]
        );
        assert_eq!(tabs, ["Advanced", "Terminal", "Network", "Bookmark"]);
        assert_eq!(front, "bookmark");
        assert_eq!(dialog.chosen_tile().as_deref(), Some("SSH"));
        assert_eq!(
            dialog.button_texts(),
            ("_Cancel".to_owned(), "_OK".to_owned())
        );
        // Each kind shows only the tabs that it needs.
        let wanted: [(usize, &[&str]); 7] = [
            (1, &["Bookmark"]),
            (2, &["Bookmark"]),
            (3, &["Advanced", "Network", "Bookmark"]),
            (4, &["Network", "Bookmark"]),
            (5, &["Terminal", "Bookmark"]),
            (6, &["Terminal", "Bookmark"]),
            (0, &["Advanced", "Terminal", "Network", "Bookmark"]),
        ];
        for (tile, tabs) in wanted {
            dialog.press_tile(tile);
            assert_eq!(dialog.tabs_shown().1, tabs, "tile {tile}");
        }
        // The FTP tile is FTPS until its switch is turned off; what that
        // means is said.
        dialog.press_tile(2);
        assert_eq!(dialog.shown().kind, Kind::Ftps);
        assert_eq!(dialog.hint_text(), None);
        dialog.set_encrypted(false);
        assert_eq!(dialog.shown().kind, Kind::Ftp);
        assert!(dialog.hint_text().is_some_and(|t| t.contains("plain text")));
        dialog.press_tile(4);
        assert!(
            dialog
                .hint_text()
                .is_some_and(|t| t.contains("SSH gateway (tab \"Network\")"))
        );
        // The font of the settings, until one is chosen.
        dialog.press_tile(0);
        assert_eq!(dialog.shown().extras.terminal_font, "");
        dialog.choose_font("Monospace 13");
        assert_eq!(dialog.shown().extras.terminal_font, "Monospace 13");
        dialog.press_font_reset();
        assert_eq!(dialog.shown().extras.terminal_font, "");

        // A folder for recordings must say where it is.
        let extras = Extras {
            icon: Some(Icon::Network),
            follow_folder: true,
            server_load: None,
            terminal_font: "Monospace 13".into(),
            terminal_colors: Some(TerminalColors::SolarizedLight),
            record_to: "recordings".into(),
            comment: String::new(),
            mobaxterm_icon: None,
        };
        let telnet = NewSession {
            kind: Kind::Telnet,
            name: "Lab switch".into(),
            host: "127.0.0.1".into(),
            port: "9".into(),
            extras: extras.clone(),
            ..NewSession::default()
        };
        dialog.fill(&telnet);
        assert_eq!(dialog.tabs_shown().2, "terminal");
        assert_eq!(
            dialog.recording_note(),
            "A recording holds what is typed and shown in the terminal as plain text."
        );
        assert!(!dialog.can_save());
        assert_eq!(
            dialog.error_text().as_deref(),
            Some("The folder for recordings must start with / or ~/.")
        );
        let extras = Extras {
            record_to: "~/recordings".into(),
            comment: String::new(),
            ..extras
        };
        let telnet = NewSession {
            extras: extras.clone(),
            ..telnet
        };
        dialog.fill(&telnet);
        assert!(dialog.can_save());
        // Following the terminal folder is for SSH only.
        let stored = Extras {
            follow_folder: false,
            ..extras.clone()
        };
        assert_eq!(dialog.shown().extras, stored);
        dialog.press_save();
        let saved = glib::user_config_dir().join("lotse/sessions.d/lab-switch.toml");
        wait_until("file", || saved.exists());
        let text = std::fs::read_to_string(&saved).expect("file");
        for part in [
            "icon = \"network\"",
            "terminal-font = \"Monospace 13\"",
            "terminal-colors = \"solarized-light\"",
            "record-to = \"~/recordings\"",
        ] {
            assert!(text.contains(part), "{part} not in {text}");
        }
        assert!(!text.contains("follow"), "{text}");

        // The same dialog changes it; the kind stays.
        let target = crate::manage::Target::Plain("lab-switch".into());
        let session = crate::manage::read(&home, &glib::user_config_dir(), &target).expect("read");
        assert_eq!(session.extras, stored);
        let edit = NewSessionDialog::edit(target, &session, |_| {});
        edit.present(&window.window);
        settle(100);
        assert!(!edit.kind_can_change());
        assert_eq!(edit.title(), "Edit Session");
        assert_eq!(edit.chosen_tile().as_deref(), Some("Telnet"));
        assert_eq!(edit.shown().extras, stored);
        assert_eq!(edit.tabs_shown().2, "terminal");
        edit.close();
        settle(100);

        // Its tabs look as it says, and record into its folder.
        wait_until("tree", || {
            window.sessions.extras_of("telnet:lab-switch") == Some(stored.clone())
        });
        let command = Command {
            env: Vec::new(),
            argv: ["sh", "-c", "echo ready; sleep 30"]
                .map(str::to_owned)
                .to_vec(),
            title: "Lab switch".into(),
        };
        window.open_terminal(&command, Some("telnet:lab-switch".into()));
        let page = window.tabs.selected_page().expect("page");
        let color = |text: &str| gtk::gdk::RGBA::parse(text).ok();
        assert_eq!(
            platform::font(&shown(&page)).as_deref(),
            Some("Monospace 13")
        );
        assert_eq!(Some(platform::background(&shown(&page))), color("#fdf6e3"));
        let folder = home.join("recordings");
        wait_until("recording", || {
            window
                .selected_view()
                .is_some_and(|view| view.is_recording())
        });
        let recorded = || {
            std::fs::read_dir(&folder)
                .into_iter()
                .flatten()
                .flatten()
                .map(|entry| entry.path())
                .find(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("lotse-Lab-switch-"))
                })
        };
        assert!(recorded().is_some());
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&folder)
                .expect("folder")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o700);
        }
        // A change of the settings leaves what the session says.
        window.change_settings(|settings| settings.terminal_font = "Monospace 9".into());
        assert_eq!(
            platform::font(&shown(&page)).as_deref(),
            Some("Monospace 13")
        );
        window
            .selected_terminal()
            .expect("terminal")
            .feed(b" recorded words");
        wait_until("shown", || {
            platform::text(&shown(&page)).contains("recorded words")
        });
        window.tabs.close_page(&page);
        let file = recorded().expect("file");
        wait_until("written", || {
            std::fs::read_to_string(&file).is_ok_and(|text| text.contains("recorded words"))
        });
        // Two more tabs at once: each records into a file of its own, also
        // within the same second.
        window.open_terminal(&command, Some("telnet:lab-switch".into()));
        window.open_terminal(&command, Some("telnet:lab-switch".into()));
        let count = || {
            std::fs::read_dir(&folder)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("lotse-Lab-switch-")
                })
                .count()
        };
        wait_until("three recordings", || count() == 3);
        for _ in 0..2 {
            let page = window.tabs.selected_page().expect("page");
            window.tabs.close_page(&page);
            settle(100);
        }

        // An SSH session that follows the terminal folder: its browser starts
        // following.
        let dialog = window.new_session();
        dialog.fill(&NewSession {
            name: "follower".into(),
            host: "192.0.2.61".into(),
            ssh: crate::store::SshOptions {
                compression: true,
                ..crate::store::SshOptions::default()
            },
            extras: Extras {
                follow_folder: true,
                ..Extras::default()
            },
            ..NewSession::default()
        });
        assert_eq!(dialog.more_shown(), (true, true));
        dialog.press_save();
        wait_until("question", || dialog.question().is_some());
        let question = dialog.question().expect("question");
        question.emit_by_name::<()>("response", &[&"add"]);
        question.force_close();
        let conf = home.join(".ssh/lotse_config.d/follower.conf");
        wait_until("saved", || conf.exists());
        let text = std::fs::read_to_string(&conf).expect("conf");
        assert!(text.contains("# lotse-follow-folder: yes\n"), "{text}");
        assert!(text.contains("    Compression yes\n"), "{text}");
        wait_until("tree", || {
            window
                .sessions
                .extras_of("follower")
                .is_some_and(|extras| extras.follow_folder)
        });
        window.open_terminal(&command, Some("follower".into()));
        let page = window.tabs.selected_page().expect("page");
        let session = window
            .open
            .borrow()
            .iter()
            .find(|s| s.page == page)
            .cloned()
            .expect("session");
        let follower = window.browser_of(&session);
        assert!(follower.is_following());
        // The check box of the sidebar is stored for the session at once:
        // only its line changes, and the tree knows it.
        follower.click_follow();
        wait_until("stored off", || {
            std::fs::read_to_string(&conf)
                .is_ok_and(|now| now == text.replace("# lotse-follow-folder: yes\n", ""))
        });
        wait_until("tree off", || {
            window
                .sessions
                .extras_of("follower")
                .is_none_or(|extras| !extras.follow_folder)
        });
        follower.click_follow();
        wait_until("stored on", || {
            std::fs::read_to_string(&conf).is_ok_and(|now| now == text)
        });
        // Without it, a browser does not follow.
        window.open_terminal(&command, Some("other".into()));
        let page = window.tabs.selected_page().expect("page");
        let session = window
            .open
            .borrow()
            .iter()
            .find(|s| s.page == page)
            .cloned()
            .expect("session");
        let other = window.browser_of(&session);
        assert!(!other.is_following());
        // A session that is not Lotse's: the check box holds for the tab,
        // and no file is written.
        let config_before = std::fs::read_to_string(home.join(".ssh/config")).unwrap_or_default();
        other.click_follow();
        assert!(other.is_following());
        settle(300);
        assert_eq!(
            std::fs::read_to_string(home.join(".ssh/config")).unwrap_or_default(),
            config_before
        );
        assert!(other.message().is_none(), "{:?}", other.message());

        // A ProxyCommand written by hand is shown, not changed, and kept.
        let proxied = home.join(".ssh/lotse_config.d/proxied.conf");
        let by_hand = "# Managed by Lotse.\nHost proxied\n    HostName 192.0.2.62\n    ProxyCommand nc -x proxy.example:1080 %h %p\n";
        std::fs::write(&proxied, by_hand).expect("write");
        let target = crate::manage::Target::Ssh("proxied".into());
        let session = crate::manage::read(&home, &glib::user_config_dir(), &target).expect("read");
        let edit = NewSessionDialog::edit(target, &session, |_| {});
        edit.present(&window.window);
        settle(100);
        assert_eq!(
            edit.proxy_shown().as_deref(),
            Some("nc -x proxy.example:1080 %h %p")
        );
        assert_eq!(edit.tabs_shown().2, "network");
        // Never a jump host next to it.
        edit.fill(&NewSession {
            ssh: crate::store::SshOptions {
                jump: "me@bastion".into(),
                ..session.ssh.clone()
            },
            ..session.clone()
        });
        assert!(!edit.can_save());
        assert_eq!(
            edit.error_text().as_deref(),
            Some("A jump host cannot be set next to the ProxyCommand that was set by hand.")
        );
        edit.fill(&NewSession {
            user: "me".into(),
            ..session.clone()
        });
        assert!(edit.can_save());
        edit.press_save();
        wait_until("saved", || {
            std::fs::read_to_string(&proxied).is_ok_and(|text| text.contains("User me"))
        });
        assert_eq!(
            std::fs::read_to_string(&proxied).expect("read"),
            format!("{by_hand}    User me\n")
        );
        // Without one, no such row.
        let dialog = window.new_session();
        assert_eq!(dialog.proxy_shown(), None);
        dialog.close();
        window.window.close();
        settle(200);
    }

    /// A socat counterpart: what the test writes to its input goes to the
    /// other side, and what comes from there is collected.
    struct Counterpart {
        child: std::process::Child,
        input: Option<std::process::ChildStdin>,
        got: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
        ready: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl Counterpart {
        fn start(address: &str) -> Self {
            use std::io::{BufRead, Read};
            use std::sync::atomic::{AtomicBool, Ordering};
            use std::sync::{Arc, Mutex};
            let mut child = std::process::Command::new("socat")
                .args(["-d", "-d", "-b", "64", address, "STDIO"])
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .expect("socat");
            let got = Arc::new(Mutex::new(Vec::new()));
            let ready = Arc::new(AtomicBool::new(false));
            let mut output = child.stdout.take().expect("output");
            let filled = got.clone();
            std::thread::spawn(move || {
                let mut buffer = [0; 256];
                while let Ok(count @ 1..) = output.read(&mut buffer) {
                    filled.lock().expect("lock").extend(&buffer[..count]);
                }
            });
            let errors = child.stderr.take().expect("errors");
            let told = ready.clone();
            std::thread::spawn(move || {
                for line in std::io::BufReader::new(errors)
                    .lines()
                    .map_while(Result::ok)
                {
                    if line.contains("listening on") || line.contains("starting data transfer") {
                        told.store(true, Ordering::SeqCst);
                    }
                }
            });
            let input = child.stdin.take();
            Self {
                child,
                input,
                got,
                ready,
            }
        }

        fn ready(&self) -> bool {
            self.ready.load(std::sync::atomic::Ordering::SeqCst)
        }

        fn say(&mut self, bytes: &[u8]) {
            use std::io::Write;
            let input = self.input.as_mut().expect("input");
            input
                .write_all(bytes)
                .and_then(|()| input.flush())
                .expect("say");
        }

        fn got(&self, bytes: &[u8]) -> bool {
            let got = self.got.lock().expect("lock");
            got.windows(bytes.len()).any(|w| w == bytes)
        }

        /// Ends the other side.
        fn hang_up(&mut self) {
            self.input.take();
        }
    }

    impl Drop for Counterpart {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    /// Run with: scripts/ui-test.sh. A stored telnet session and a typed serial
    /// line, each against socat on this machine.
    #[test]
    #[ignore = "needs a display, the binary and socat"]
    fn telnet_and_serial_tabs_talk_to_socat() {
        let window = rdp_window();
        settle(300);
        let mut server = Counterpart::start("TCP-LISTEN:3401,bind=127.0.0.1,reuseaddr");
        wait_until("listening", || server.ready());
        let dir = glib::user_config_dir().join("lotse/sessions.d");
        std::fs::create_dir_all(&dir).expect("dir");
        let file = "type = 'telnet'\nname = 'Switch'\nhost = '127.0.0.1'\nport = 3401\n";
        std::fs::write(dir.join("sw.toml"), file).expect("write");
        window.sessions.reload();
        wait_until("tree", || {
            window.sessions.texts().contains(&"Switch".to_owned())
        });
        let (stored, _) = crate::plain::load_all(&glib::user_config_dir());
        window.open_plain(&stored[0]);
        let session = window.selected_session().expect("session");
        assert_eq!(session.kind, Kind::Telnet);
        assert_eq!(session.page.title(), "Switch");
        let page = session.page.clone();
        let text = || platform::text(&shown(&page));
        wait_until("connected", || text().contains("Connected."));
        assert!(text().contains("Connecting to 127.0.0.1, port 3401 (telnet, not encrypted)"));
        wait_until("dot", || window.sessions.running_aliases() == ["telnet:sw"]);
        // Without echo of the server a line is typed; Ctrl+C is part of it.
        let term = window.selected_terminal().expect("terminal");
        term.send(b"a\x03b\r");
        wait_until("line", || server.got(b"a\x03b\r\n"));
        // Ctrl+D at the start of a line is a character too, not the end.
        term.send(b"\x04x\r");
        wait_until("no end", || server.got(b"\x04x\r\n"));
        // The server echoes, so keys go as they are typed.
        server.say(&[255, 251, 1]);
        server.say(b"login: ");
        wait_until("prompt", || text().contains("login: "));
        wait_until("agreed", || server.got(&[255, 253, 1]));
        term.send(b"me\r");
        wait_until("typed", || server.got(b"me\r\0"));
        // MultiExec has a terminal here.
        assert!(window.terminal_pages().contains(&page));
        server.hang_up();
        let view = window.selected_view().expect("view");
        wait_until("closed", || text().contains("The connection was closed."));
        wait_until("offer", || view.reconnect_offered());
        wait_until("no dot", || window.sessions.running_aliases().is_empty());
        drop(server);

        // A serial line between two pseudo terminals.
        let pair = glib::user_cache_dir().join("serial");
        std::fs::create_dir_all(&pair).expect("dir");
        let (a, b) = (pair.join("a"), pair.join("b"));
        let link = |p: &std::path::Path| format!("pty,link={},raw,echo=0", p.display());
        let mut child = std::process::Command::new("socat")
            .args([link(&a), link(&b)])
            .spawn()
            .expect("socat");
        wait_until("pair", || a.exists() && b.exists());
        let device = std::fs::canonicalize(&a).expect("device");
        window
            .quick_entry
            .set_text(&format!("serial:{}:115200", device.display()));
        window.quick_connect();
        let session = window.selected_session().expect("session");
        assert_eq!(session.kind, Kind::Serial);
        let page = session.page.clone();
        let text = || platform::text(&shown(&page));
        wait_until("open", || text().contains("The line is open."));
        assert!(text().contains("115200 8N1"), "{}", text());
        let mut other = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&b)
            .expect("other end");
        use std::io::{Read, Write};
        other.write_all(b"router> ").expect("write");
        wait_until("output", || text().contains("router> "));
        let term = window.selected_terminal().expect("terminal");
        term.send(b"show\r");
        let mut got = Vec::new();
        let mut buffer = [0; 64];
        while !got.ends_with(b"show\r") {
            let count = other.read(&mut buffer).expect("read");
            got.extend(&buffer[..count]);
        }
        assert_eq!(got, b"show\r");
        let _ = child.kill();
        let _ = child.wait();
        let view = window.selected_view().expect("view");
        wait_until("line gone", || view.reconnect_offered());
        // An unusable address is refused in the entry.
        window.quick_entry.set_text("serial:ttyUSB0");
        let count = window.tabs.n_pages();
        window.quick_connect();
        assert!(window.quick_entry.has_css_class("error"));
        assert_eq!(window.tabs.n_pages(), count);
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. An SFTP tab logs in with a terminal and
    /// then shows only the files.
    #[test]
    #[ignore = "needs a display and the local ssh server"]
    fn sshd_sftp_tab_shows_files_without_a_terminal() {
        let done = Rc::new(Cell::new(false));
        let flag = done.clone();
        run_with_ssh(move |window| {
            let flag = flag.clone();
            glib::spawn_future_local(async move {
                let count = window.tabs.n_pages();
                window.quick_entry.set_text("sftp://files-only");
                window.quick_connect();
                until("tab", || window.tabs.n_pages() > count).await;
                let session = window.selected_session().expect("session");
                assert_eq!(session.kind, Kind::Sftp);
                // Not even while ssh still logs in.
                assert!(session.running.get());
                assert!(!window.terminal_pages().contains(&session.page));
                let stack = session.files.clone().expect("stack");
                let browser = session.browser.borrow().clone().expect("browser");
                let login = session.terminal.clone().expect("terminal");
                let end = Instant::now() + Duration::from_secs(10);
                while stack.visible_child_name().as_deref() != Some("files") {
                    let text = platform::text(&shown(&session.page));
                    let state = (session.running.get(), session.connected.get());
                    assert!(Instant::now() < end, "no files: {state:?} {text}");
                    glib::timeout_future(Duration::from_millis(50)).await;
                }
                drop(login);
                until("listing", || browser.names() == ["sub", "one.txt"]).await;
                // ssh runs without a command, and the tab is no terminal for
                // MultiExec, nor one with a sidebar of files.
                let command = session.command.borrow().clone().expect("command");
                assert_eq!(command.argv[1], "-N");
                assert!(!window.terminal_pages().contains(&session.page));
                assert!(!session.is_ssh());
                until("status", || {
                    window.status_details.label().starts_with("SFTP")
                })
                .await;
                // The login process ends once the connection stands; the
                // shared connection stays for the files (GitHub issue 5
                // ends it only for terminal tabs).
                glib::timeout_future(Duration::from_secs(2)).await;
                assert_eq!(control_sockets(false).len(), 1, "master of the files");
                assert!(window.side.browsers.first_child().is_none());
                // Two columns, this computer and the server; the sidebar
                // shows the sessions. The divider starts where it was left.
                let view = session.files_view.clone().expect("columns");
                assert!(view.local().widget().is_ancestor(&stack));
                assert!(browser.widget().is_ancestor(view.widget()));
                assert!(!window.shows_sftp());
                assert_eq!(
                    view.divider().position(),
                    crate::files_view::DEFAULT_DIVIDER
                );
                view.divider().set_position(333);
                let file = glib::user_config_dir().join("lotse/settings.toml");
                until("divider saved", || {
                    std::fs::read_to_string(&file).is_ok_and(|t| t.contains("files-divider = 333"))
                })
                .await;
                // Closing the tab ends the connection.
                let page = session.page.clone();
                drop(session);
                close_tab(&window, &page);
                until("closed", || window.tabs.n_pages() == count).await;
                flag.set(true);
                window.window.close();
            });
        });
        assert!(done.get());
    }

    /// Whether a widget in this tree runs this action.
    fn carries_action(widget: &gtk::Widget, action: &str) -> bool {
        let actionable = widget.dynamic_cast_ref::<gtk::Actionable>();
        if actionable.and_then(|a| a.action_name()).as_deref() == Some(action) {
            return true;
        }
        let mut child = widget.first_child();
        while let Some(c) = child {
            if carries_action(&c, action) {
                return true;
            }
            child = c.next_sibling();
        }
        false
    }

    fn find_widget<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Option<T> {
        if let Some(found) = widget.downcast_ref::<T>() {
            return Some(found.clone());
        }
        let mut child = widget.first_child();
        while let Some(c) = child {
            if let Some(found) = find_widget::<T>(&c) {
                return Some(found);
            }
            child = c.next_sibling();
        }
        None
    }

    fn answer_question(question: &adw::AlertDialog, response: &str) {
        question.emit_by_name::<()>("response", &[&response]);
        question.force_close();
        settle(50);
    }

    fn answer_asked(question: &crate::question::Question, response: &str) {
        question.respond(response);
        settle(50);
    }

    fn ftp_question(tab: &FtpTab, heading: &str) -> crate::question::Question {
        wait_until(heading, || {
            tab.question()
                .is_some_and(|q| q.heading().as_deref() == Some(heading))
        });
        tab.question().expect("question")
    }

    /// Types the password into the question, saves it if asked to, and logs in.
    fn ftp_log_in(tab: &FtpTab, password: &str, save: bool) -> String {
        let question = ftp_question(tab, "Log In");
        let rows = question.extra_child().expect("rows");
        find_row(&rows).expect("password").set_text(password);
        find_widget::<adw::SwitchRow>(&rows)
            .expect("save")
            .set_active(save);
        let body = question.body().to_string();
        answer_asked(&question, "login");
        body
    }

    fn open_ftp_address(window: &Rc<MainWindow>, address: &str) -> Rc<FtpTab> {
        window.quick_entry.set_text(address);
        window.quick_connect();
        let session = window.selected_session().expect("session");
        session.ftp.clone().expect("ftp tab")
    }

    /// Run with: scripts/ui-test.sh, which starts a throwaway keyring. FTP
    /// against pyftpdlib and FTPS against tests/ftps_server.py on 127.0.0.1.
    #[test]
    #[ignore = "needs a display, pyftpdlib, openssl and a keyring"]
    fn ftp_tabs_with_keyring_warn_ask_and_show_files() {
        assert!(std::env::var("LOTSE_TEST_KEYRING").is_ok());
        let window = rdp_window();
        settle(300);
        let _plain = crate::ftp::tests::plain_server("tab", 3406);
        let tab = open_ftp_address(&window, "ftp://me@127.0.0.1:3406");
        assert_eq!(window.selected_session().expect("session").kind, Kind::Ftp);
        // Not encrypted: asked first, and no is the default.
        let warning = ftp_question(&tab, "Connect Without Encryption?");
        assert_eq!(warning.default_response().as_deref(), Some("cancel"));
        assert!(warning.body().contains("me@127.0.0.1:3406"));
        answer_asked(&warning, "cancel");
        wait_until("stopped", || tab.state() == FtpState::Stopped);
        assert!(
            tab.status_text().contains("would not be encrypted"),
            "{}",
            tab.status_text()
        );
        tab.start();
        answer_asked(
            &ftp_question(&tab, "Connect Without Encryption?"),
            "connect",
        );
        ftp_log_in(&tab, "wrong", true);
        let body = ftp_log_in(&tab, "secret", true);
        assert!(body.contains("refused"), "{body}");
        wait_until("connected", || tab.state() == FtpState::Connected);
        let browser = tab.browser().clone();
        wait_until("listing", || browser.names() == ["sub dir", "one.txt"]);
        wait_until("status", || {
            window
                .status_details
                .label()
                .contains("FTP · not encrypted")
        });
        // No terminal for MultiExec.
        let page = window.selected_session().expect("session").page.clone();
        assert!(!window.terminal_pages().contains(&page));
        // The saved password is used next time; the warning stays.
        let again = open_ftp_address(&window, "ftp://me@127.0.0.1:3406");
        answer_asked(
            &ftp_question(&again, "Connect Without Encryption?"),
            "connect",
        );
        wait_until("connected again", || again.state() == FtpState::Connected);
        assert!(again.question().is_none());

        // FTPS: no warning, the certificate is asked about once and kept.
        let tls = crate::ftp::tests::tls_server("tabtls", 3407);
        let expected = crate::ftp::tests::openssl_fingerprint(tls.cert.as_deref().expect("cert"));
        let secure = open_ftp_address(&window, "ftps://me@127.0.0.1:3407");
        assert_eq!(window.selected_session().expect("session").kind, Kind::Ftps);
        ftp_log_in(&secure, "secret", false);
        let question = ftp_question(&secure, "Unknown Certificate");
        let shown: String = question
            .body()
            .chars()
            .filter(char::is_ascii_hexdigit)
            .collect::<String>()
            .to_ascii_lowercase();
        assert!(shown.contains(&expected), "{}", question.body());
        assert_eq!(question.default_response().as_deref(), Some("no"));
        answer_asked(&question, "always");
        wait_until("secure", || secure.state() == FtpState::Connected);
        wait_until("secure listing", || {
            secure.browser().names() == ["sub dir", "one.txt"]
        });
        assert!(window.status_details.label().starts_with("FTPS"));
        let known = glib::user_config_dir().join("lotse/ftp_known_hosts.toml");
        let text = std::fs::read_to_string(known).expect("known");
        assert!(
            text.contains(&format!("\"127.0.0.1:3407\" = \"{expected}\"")),
            "{text}"
        );
        // Not saved: asked again, but the certificate is known now.
        let later = open_ftp_address(&window, "ftps://me@127.0.0.1:3407");
        ftp_log_in(&later, "secret", false);
        wait_until("later", || later.state() == FtpState::Connected);
        // Closing the tabs ends them.
        for _ in 0..4 {
            let page = window.tabs.selected_page().expect("page");
            close_tab(&window, &page);
            settle(100);
        }
        window.window.close();
        settle(200);
    }

    fn tree_answer(window: &MainWindow, what: &str) -> String {
        wait_until(what, || {
            window
                .tree_question
                .upgrade()
                .is_some_and(|q| q.extra_child().is_none())
        });
        let question = window.tree_question.upgrade().expect("question");
        let body = question.body().to_string();
        answer_question(&question, "close");
        body
    }

    /// Run with: scripts/ui-test.sh. Ping, port check and "open all" from
    /// the tools for the selection in the tree and from the menu of the rows,
    /// and sessions opened by name, against socat on 127.0.0.1.
    #[test]
    #[ignore = "needs a display, socat and ping"]
    fn tree_helpers_check_hosts_and_open_sessions() {
        let window = rdp_window();
        settle(300);
        let server = Counterpart::start("TCP-LISTEN:3409,bind=127.0.0.1,reuseaddr,fork");
        wait_until("listening", || server.ready());
        let closed = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let closed_port = closed.local_addr().expect("addr").port();
        drop(closed);
        let config = glib::user_config_dir().join("lotse");
        let dir = config.join("sessions.d");
        std::fs::create_dir_all(&dir).expect("dir");
        let telnet = |name: &str, port: u16| {
            format!("type = 'telnet'\nname = '{name}'\nhost = '127.0.0.1'\nport = {port}\n")
        };
        std::fs::write(dir.join("up.toml"), telnet("Up", 3409)).expect("write");
        std::fs::write(dir.join("down.toml"), telnet("Down", closed_port)).expect("write");
        std::fs::write(
            dir.join("line.toml"),
            "type = 'serial'\nname = 'Line'\ndevice = '/dev/null'\n",
        )
        .expect("write");
        for n in 0..11 {
            std::fs::write(
                dir.join(format!("many{n}.toml")),
                telnet(&format!("Many {n}"), closed_port),
            )
            .expect("write");
        }
        let many: Vec<String> = (0..11).map(|n| format!("'telnet:many{n}'")).collect();
        let tree = format!(
            "[[folder]]\nname = 'Lab'\nhosts = ['telnet:up', 'telnet:down', 'serial:line']\n\n\
             [[folder]]\nname = 'Big'\nhosts = [{}]\n",
            many.join(", ")
        );
        std::fs::write(config.join("sessions.toml"), tree).expect("write");
        window.sessions.reload();
        wait_until("tree", || {
            window.sessions.texts().contains(&"Up".to_owned())
        });
        let tool = |row: &str, action: &str| {
            window.sessions.select(row);
            WidgetExt::activate_action(&window.window, action, None).expect("action");
        };
        // The port of the selected session is checked at once.
        let ports = || {
            let dialog = window.ports_dialog.borrow().upgrade().expect("ports");
            wait_until("checked", || !dialog.is_running());
            dialog
        };
        tool("Up", "win.check-port-selected");
        let dialog = ports();
        assert_eq!(dialog.dialog.title(), "Ports of Up");
        assert_eq!(dialog.fields(), ("127.0.0.1".into(), "3409".into()));
        let said = dialog.said();
        let open = "Port 3409 of 127.0.0.1 is open (answer after ";
        assert!(said.starts_with(open) && said.ends_with(" ms)."), "{said}");
        // More of them (GitHub issue 57): a few with a row each.
        dialog.fill("127.0.0.1", &format!("3409, {closed_port}"));
        dialog.press();
        assert!(dialog.is_running());
        wait_until("both", || !dialog.is_running());
        assert_eq!(dialog.said(), "1 open, 1 closed, 0 without an answer.");
        let mut both = [3409, closed_port];
        both.sort_unstable();
        assert_eq!(dialog.listed(), both);
        // Many: only the open ones are listed.
        dialog.fill("127.0.0.1", "3380-3460");
        dialog.press();
        wait_until("many", || !dialog.is_running());
        assert_eq!(dialog.said(), "1 open, 80 closed, 0 without an answer.");
        assert_eq!(dialog.listed(), [3409]);
        // Stopped in between, and nothing more comes of it.
        dialog.fill("127.0.0.1", "1-65535");
        dialog.press();
        dialog.press();
        assert!(!dialog.is_running());
        let said = dialog.said();
        assert!(
            said.starts_with("Stopped after 0 of 65535 ports: "),
            "{said}"
        );
        settle(300);
        assert_eq!(dialog.said(), said);
        for (host, list) in [("", "22"), ("a b", "22"), ("host", ""), ("host", "70000")] {
            dialog.fill(host, list);
            assert!(!dialog.can_check(), "{host} {list}");
        }
        dialog.dialog.force_close();
        settle(200);
        // Nothing keeps it once it is closed.
        drop(dialog);
        assert!(window.ports_dialog.borrow().upgrade().is_none());
        // Nothing selected but a folder: empty fields, for any computer.
        tool("Lab 3", "win.check-port-selected");
        let dialog = ports();
        assert_eq!(dialog.dialog.title(), "Check Ports");
        assert_eq!(dialog.fields(), (String::new(), String::new()));
        assert!(!dialog.can_check() && dialog.said().is_empty());
        dialog.dialog.force_close();
        settle(200);
        tool("Up", "win.ping-selected");
        let body = tree_answer(&window, "ping");
        assert!(
            body.starts_with("4 of 4 answers from 127.0.0.1, on average "),
            "{body}"
        );
        // The same from the menu of the rows.
        window.tree_question.set(None);
        window.sessions.menu_of(Some("Down"));
        window.sessions.pick("check-port");
        let dialog = ports();
        assert_eq!(dialog.dialog.title(), "Ports of Down");
        assert_eq!(
            dialog.said(),
            format!("Port {closed_port} of 127.0.0.1 is closed: the host refused the connection.")
        );
        dialog.dialog.force_close();
        settle(200);
        window.sessions.menu_of(Some("Up"));
        window.sessions.pick("ping");
        let heading = window.tree_question.upgrade().and_then(|q| q.heading());
        assert_eq!(heading.as_deref(), Some("Ping Up"));
        let body = tree_answer(&window, "ping from the menu");
        assert!(body.starts_with("4 of 4 answers from 127.0.0.1"), "{body}");
        let line: Vec<bool> = window
            .sessions
            .menu_of(Some("Line"))
            .iter()
            .map(|e| e.1)
            .collect();
        // Only SSH sessions log in as another user.
        assert_eq!((line[0], &line[5..]), (false, &[false, false][..]));
        window.sessions.menu_of(Some("Big 11"));
        window.sessions.pick("open-all");
        let question = window
            .tree_question
            .upgrade()
            .expect("question from the menu");
        assert!(question.body().contains("holds 11 sessions"));
        answer_question(&question, "cancel");
        settle(100);
        // Nothing to check for a serial line, and no session in a folder.
        window.tree_question.set(None);
        tool("Line", "win.ping-selected");
        tool("Lab 3", "win.ping-selected");
        tool("Up", "win.open-folder-selected");
        assert!(window.tree_question.upgrade().is_none());
        let messages = window.messages.borrow().clone();
        for message in [
            "A serial line has no host to check.",
            "Select a session in the session tree first.",
            "Select a folder in the session tree first.",
        ] {
            assert!(messages.iter().any(|m| m == message), "{messages:?}");
        }
        // A folder: all its sessions, each in a tab.
        let before = window.tabs.n_pages();
        tool("Lab 3", "win.open-folder-selected");
        assert!(window.tree_question.upgrade().is_none());
        wait_until("three tabs", || window.tabs.n_pages() == before + 3);
        let titles: Vec<String> = window
            .open
            .borrow()
            .iter()
            .map(|s| s.page.title().to_string())
            .collect();
        for title in ["Up", "Down", "Line"] {
            assert!(titles.contains(&title.to_owned()), "{titles:?}");
        }
        // Many: asked first, and nothing without a yes.
        tool("Big 11", "win.open-folder-selected");
        let question = window.tree_question.upgrade().expect("question");
        assert_eq!(question.default_response().as_deref(), Some("cancel"));
        assert!(
            question.body().contains("holds 11 sessions"),
            "{}",
            question.body()
        );
        answer_question(&question, "cancel");
        settle(200);
        assert_eq!(window.tabs.n_pages(), before + 3);
        tool("Big 11", "win.open-folder-selected");
        let question = window.tree_question.upgrade().expect("question");
        answer_question(&question, "open");
        wait_until("eleven more", || window.tabs.n_pages() == before + 14);
        for _ in 0..11 {
            let page = window.tabs.selected_page().expect("page");
            close_tab(&window, &page);
            settle(50);
        }
        assert_eq!(window.tabs.n_pages(), before + 3);
        // By name, as `lotse --connect` does in the running program.
        window.connect_by_name("telnet:up".into());
        wait_until("by name", || window.tabs.n_pages() == before + 4);
        assert_eq!(
            window.selected_session().expect("session").page.title(),
            "Up (2)"
        );
        window.connect_by_name("nobody".into());
        wait_until("message", || {
            window
                .messages
                .borrow()
                .iter()
                .any(|m| m == "There is no session named “nobody”.")
        });
        assert_eq!(window.tabs.n_pages(), before + 4);
        for _ in 0..4 {
            let page = window.tabs.selected_page().expect("page");
            close_tab(&window, &page);
            settle(100);
        }
        window.window.close();
        settle(200);
    }

    /// Run with: scripts/ui-test.sh. The program itself with `--connect`:
    /// a wrong name ends with an error before anything is shown; a right one
    /// opens the session, also when the program runs already.
    #[test]
    #[ignore = "needs a display, socat and the built program"]
    fn command_line_connects_by_name() {
        let program = std::env::var("LOTSE_TEST_WORKER").expect("program");
        let run = |name: &str| {
            let mut command = std::process::Command::new(&program);
            command
                .args(["--connect", name])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::piped());
            command
        };
        let missing = run("nobody").output().expect("run");
        assert_eq!(missing.status.code(), Some(1));
        let said = String::from_utf8_lossy(&missing.stderr);
        assert!(
            said.contains("there is no session named “nobody”"),
            "{said}"
        );
        let server = Counterpart::start("TCP-LISTEN:3410,bind=127.0.0.1,reuseaddr,fork");
        wait_until("listening", || server.ready());
        let dir = glib::user_config_dir().join("lotse/sessions.d");
        std::fs::create_dir_all(&dir).expect("dir");
        let file = "type = 'telnet'\nname = 'Cli'\nhost = '127.0.0.1'\nport = 3410\n";
        std::fs::write(dir.join("cli.toml"), file).expect("write");
        /// Ends the first program also when the test fails.
        struct Ending(std::process::Child);
        impl Drop for Ending {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let mut first = run("Cli");
        first.stderr(std::process::Stdio::null());
        let mut first = Ending(first.spawn().expect("start"));
        let connections = || {
            let out = std::process::Command::new("ss")
                .args(["-Htn", "state", "established", "( dport = :3410 )"])
                .output()
                .expect("ss");
            String::from_utf8_lossy(&out.stdout).lines().count()
        };
        wait_until("connected", || connections() == 1);
        // A second call hands over to the first and ends.
        let start = std::time::Instant::now();
        let second = run("telnet:cli").output().expect("run");
        assert_eq!(second.status.code(), Some(0));
        assert!(start.elapsed() < Duration::from_secs(20));
        wait_until("second tab", || connections() == 2);
        let wrong = run("nobody").output().expect("run");
        assert_eq!(wrong.status.code(), Some(1));
        assert!(
            first.0.try_wait().expect("wait").is_none(),
            "the first ended"
        );
        let _ = std::process::Command::new("kill")
            .args(["-TERM", &first.0.id().to_string()])
            .status();
        let ended = std::time::Instant::now();
        while first.0.try_wait().expect("wait").is_none() {
            assert!(ended.elapsed() < Duration::from_secs(10), "no end");
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = std::fs::remove_file(dir.join("cli.toml"));
    }

    /// Run with: scripts/ui-test.sh, which gives each test a throwaway HOME.
    /// The key dialog makes a key with a passphrase in ~/.ssh, which it
    /// creates.
    #[test]
    #[ignore = "needs a display and ssh-keygen"]
    fn key_dialog_makes_a_key_with_a_passphrase() {
        let home = paths().home();
        // Only in the HOME that scripts/ui-test.sh made for this test.
        assert!(
            home.to_string_lossy().contains("lotse"),
            "not a test home: {home:?}"
        );
        let work = std::env::var("LOTSE_TEST_KEYRING").expect("scripts/ui-test.sh");
        assert!(home.starts_with(&work), "not a test home: {home:?}");
        // The HOME of this test only: without ~/.ssh, which the dialog makes.
        let _ = std::fs::remove_dir_all(home.join(".ssh"));
        let window = rdp_window();
        settle(300);
        WidgetExt::activate_action(&window.window, "win.ssh-keygen", None).expect("action");
        let dialog = window.key_dialog.borrow().upgrade().expect("dialog");
        let expected = crate::helpers::free_key_path(&home, lotse_core::helpers::KeyKind::Ed25519);
        let rsa = crate::helpers::free_key_path(&home, lotse_core::helpers::KeyKind::Rsa);
        wait_until("path", || {
            dialog.path.text().as_str() == expected.to_string_lossy()
        });
        assert!(dialog.comment.text().contains('@'));
        // Not yet: the passphrases differ.
        dialog.passphrase.set_text("one two");
        dialog.again.set_text("one");
        assert!(!dialog.dialog.is_response_enabled("generate"));
        assert_eq!(dialog.problem.label(), "The passphrases differ.");
        dialog.again.set_text("one two");
        assert!(dialog.dialog.is_response_enabled("generate"));
        dialog.comment.set_text("a\tb");
        assert!(!dialog.dialog.is_response_enabled("generate"));
        dialog.comment.set_text("test@lotse");
        // Another type suggests its own file.
        dialog.kind.set_selected(1);
        wait_until("rsa path", || {
            dialog.path.text().as_str() == rsa.to_string_lossy()
        });
        dialog.kind.set_selected(0);
        wait_until("path again", || {
            dialog.path.text().as_str() == expected.to_string_lossy()
        });
        answer_question(&dialog.dialog, "generate");
        wait_until("result", || window.key_result.upgrade().is_some());
        let result = window.key_result.upgrade().expect("result");
        assert_eq!(result.heading().as_deref(), Some("Key Generated"));
        let label = result
            .extra_child()
            .and_downcast::<gtk::Label>()
            .expect("label");
        assert!(
            label.label().starts_with("ssh-ed25519 ") && label.label().ends_with(" test@lotse")
        );
        answer_question(&result, "close");
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(home.join(".ssh"))
            .expect("dir")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700);
        // Only the key is left: its scratch folder went.
        let mut left: Vec<String> = std::fs::read_dir(home.join(".ssh"))
            .expect("dir")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["id_ed25519", "id_ed25519.pub"]);
        let opens = |passphrase: &str| {
            std::process::Command::new("ssh-keygen")
                .args(["-y", "-P", passphrase, "-f"])
                .arg(&expected)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .expect("ssh-keygen")
                .success()
        };
        assert!(opens("one two"));
        assert!(!opens("one"));
        // The next one gets a free name; an existing key is never replaced.
        WidgetExt::activate_action(&window.window, "win.ssh-keygen", None).expect("action");
        let second = window.key_dialog.borrow().upgrade().expect("dialog");
        let free = crate::helpers::free_key_path(&home, lotse_core::helpers::KeyKind::Ed25519);
        assert_ne!(free, expected);
        wait_until("free path", || {
            second.path.text().as_str() == free.to_string_lossy()
        });
        second.path.set_text(&expected.to_string_lossy());
        window.key_result.set(None);
        answer_question(&second.dialog, "generate");
        wait_until("refused", || window.key_result.upgrade().is_some());
        let refused = window.key_result.upgrade().expect("result");
        assert_eq!(refused.heading().as_deref(), Some("No Key Generated"));
        assert_eq!(refused.body(), "A file of this name exists already.");
        answer_question(&refused, "close");
        assert!(opens("one two"));
        std::fs::remove_dir_all(home.join(".ssh")).expect("clean");
        window.window.close();
        settle(200);
    }

    /// What the clipboard holds as a picture: size and pixels as B, G, R, A.
    fn paste_picture(window: &MainWindow) -> Option<(i32, i32, Vec<u8>)> {
        let result: Rc<RefCell<Option<Option<gtk::gdk::Texture>>>> = Rc::default();
        let slot = result.clone();
        let clipboard = window.window.clipboard();
        glib::spawn_future_local(async move {
            let texture = clipboard.read_texture_future().await.ok().flatten();
            *slot.borrow_mut() = Some(texture);
        });
        wait_until("picture", || result.borrow().is_some());
        let texture = result.take().flatten()?;
        let mut download = gtk::gdk::TextureDownloader::new(&texture);
        download.set_format(gtk::gdk::MemoryFormat::B8g8r8a8);
        let (bytes, stride) = download.download_bytes();
        let row = usize::try_from(texture.width()).expect("width") * 4;
        let pixels = bytes.chunks(stride).flat_map(|line| line[..row].to_vec());
        Some((texture.width(), texture.height(), pixels.collect()))
    }

    fn picture(pixels: &[[u8; 4]], width: i32) -> gtk::gdk::Texture {
        let bytes = glib::Bytes::from_owned(pixels.concat());
        let height = i32::try_from(pixels.len()).expect("size") / width;
        let format = gtk::gdk::MemoryFormat::B8g8r8a8;
        let stride = usize::try_from(width).expect("width") * 4;
        gtk::gdk::MemoryTexture::new(width, height, format, &bytes, stride).upcast()
    }

    /// Pictures in both directions, transferred only when they are pasted, and
    /// a picture of the server whose header lies.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_clipboard_pictures() {
        let window = rdp_window();
        let tab = log_in(&window, "once");
        let label = || window.status_details.label();
        wait_until("clipboard", || {
            label().contains("Clipboard: text and pictures")
        });
        tab.grab_focus();
        settle(200);
        let clipboard = window.window.clipboard();
        let (bad_picture, server_paste, copy_picture, copy_text) = (70, 71, 72, 75);
        let has = |mime: &str| clipboard.formats().contain_mime_type(mime);

        // Remote to local: nothing is fetched before somebody pastes.
        tab.tap(copy_picture);
        wait_until("our content", || clipboard.content().is_some());
        assert!(has("image/png") && !has("text/plain"));
        settle(300);
        assert_eq!(logged_times("clip request"), 0);
        let (width, height, pixels) = paste_picture(&window).expect("picture");
        assert_eq!((width, height), (2, 2));
        let expected = [
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [255; 4],
        ];
        assert_eq!(pixels, expected.concat());
        assert_eq!(logged_times("clip request 8"), 1);
        // There is no text in it.
        assert_eq!(paste(&window), None);
        assert_eq!(logged_times("clip request"), 1);
        // What came from the server is not offered back to it.
        assert_eq!(tab.offers.get(), 0);

        // A picture that is not what its header says is none. The worker goes on.
        tab.tap(bad_picture);
        wait_until("second offer", || logged_times("clip accepted 1") >= 2);
        settle(300);
        assert_eq!(paste_picture(&window), None);
        assert_eq!(logged_times("clip request 8"), 2);
        assert!(label().contains("Clipboard: text and pictures"));
        // Text after that works as before.
        tab.tap(copy_text);
        wait_until("text offer", || has("text/plain"));
        assert!(!has("image/png"));
        assert_eq!(paste(&window).as_deref(), Some("Gr\u{fc}\u{df}e\nx"));

        // Local to remote: the offer first, the picture when the server pastes.
        // Three pixels in a row; the last one is half transparent black.
        let ours = [[1, 2, 3, 255], [40, 50, 60, 255], [0, 0, 0, 128]];
        clipboard.set_texture(&picture(&ours, 3));
        wait_until("offer", || logged("clip formats 8"));
        settle(200);
        assert_eq!(logged_times("clip picture"), 0);
        tab.tap(server_paste);
        // Laid over white, since Windows programs ignore transparency.
        let line = "clip picture 52 40 3 1 32 01 02 03 ff 28 32 3c ff 7f 7f 7f ff";
        wait_until("picture", || logged(line));
        // Text and a picture at once are both offered.
        let both = gtk::gdk::ContentProvider::new_union(&[
            gtk::gdk::ContentProvider::for_value(&"words".to_value()),
            gtk::gdk::ContentProvider::for_value(&picture(&ours, 3).to_value()),
        ]);
        clipboard.set_content(Some(&both)).expect("content");
        wait_until("both", || logged("clip formats 13 8"));

        // Without the focus the server gets no picture.
        window.quick_entry.grab_focus();
        settle(100);
        clipboard.set_texture(&picture(&[[9, 9, 9, 255]], 1));
        settle(200);
        let refused = logged_times("clip data 0");
        tab.tap(server_paste);
        wait_until("refusal", || logged_times("clip data 0") > refused);
        assert_eq!(logged_times("clip picture"), 1);

        // With the session, the remote picture goes away.
        tab.grab_focus();
        settle(200);
        tab.tap(copy_picture);
        wait_until("remote again", || has("image/png") && tab.owns_remote());
        tab.press("disconnect");
        wait_until("end", || tab.message_text().is_some());
        settle(100);
        assert_eq!(paste_picture(&window), None);
        assert_eq!(tab.last_signal(), None);
        window.window.close();
        settle(200);
    }

    /// Server to client only: its picture can be pasted here, ours never gets
    /// there, not even past the tab.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_clipboard_pictures_from_server() {
        let window = rdp_window();
        let tab = log_in_with(&window, "once", ClipMode::FromServer);
        let label = || window.status_details.label();
        wait_until("clipboard", || {
            label().contains("Clipboard: from server only")
        });
        tab.grab_focus();
        settle(200);
        let clipboard = window.window.clipboard();
        let (server_paste, copy_picture) = (71, 72);
        clipboard.set_texture(&picture(&[[1, 2, 3, 255]], 1));
        settle(300);
        assert_eq!(tab.offers.get(), 0);
        tab.tap(server_paste);
        wait_until("refusal", || logged_times("clip data 0") == 1);
        // Past the tab: the worker refuses as well.
        tab.send_raw(&ToWorker::ClipboardKinds {
            text: false,
            image: true,
            files: false,
        });
        tab.tap(server_paste);
        wait_until("second refusal", || logged_times("clip data 0") == 2);
        settle(300);
        assert_eq!(logged_times("clip formats 8"), 0);
        assert_eq!(logged_times("clip picture"), 0);
        // Files neither: the worker does not even name them.
        tab.send_raw(&ToWorker::ClipboardKinds {
            text: false,
            image: false,
            files: true,
        });
        tab.tap(PASTE_FILES);
        wait_until("no files", || logged("clip no files"));

        tab.tap(copy_picture);
        wait_until("remote offer", || tab.owns_remote());
        let (width, height, _) = paste_picture(&window).expect("picture");
        assert_eq!((width, height), (2, 2));
        window.window.close();
        settle(200);
    }

    /// F1 of the RDP test server: it pastes files. F12: it reads them again.
    const PASTE_FILES: u32 = 67;
    const READ_FILES_AGAIN: u32 = 96;

    /// Local files pasted on the server (GitHub issue 50): offered when they
    /// are copied, their list and contents only when the server pastes, and
    /// not without the focus.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_clipboard_files() {
        let window = rdp_window();
        let tab = log_in(&window, "once");
        let label = || window.status_details.label();
        wait_until("clipboard", || {
            label().contains("Clipboard: text and pictures")
        });
        tab.grab_focus();
        settle(200);
        let base = glib::tmp_dir().join("paste");
        std::fs::create_dir_all(base.join("docs")).expect("folders");
        std::fs::write(base.join("notes.txt"), "first file").expect("file");
        std::fs::write(base.join("docs/inner.txt"), "inner text").expect("file");
        let files = |names: &[&str]| {
            let files: Vec<gio::File> = names
                .iter()
                .map(|name| gio::File::for_path(base.join(name)))
                .collect();
            gtk::gdk::FileList::from_array(&files)
        };
        let clipboard = window.window.clipboard();
        clipboard.set(&files(&["notes.txt", "docs"]));
        let offered = || {
            server_log()
                .iter()
                .filter(|l| l.starts_with("clip formats") && l.contains("FileGroupDescriptorW"))
                .count()
        };
        wait_until("offer", || offered() == 1);
        settle(200);
        assert_eq!(logged_times("clip files"), 0);

        tab.tap(PASTE_FILES);
        wait_until("list", || logged("clip files 3"));
        assert!(logged("clip file 0 file notes.txt"));
        assert!(logged("clip file 1 folder docs"));
        assert!(logged("clip file 2 file docs\\inner.txt"));
        wait_until("contents", || logged("clip contents 99 refused"));
        assert!(logged("clip contents 98 refused"));
        assert!(logged("clip size 0 10"));
        assert!(logged("clip contents 0 first file"));
        assert!(logged("clip size 2 10"));
        assert!(logged("clip contents 2 inner text"));
        assert_eq!(logged_times("clip contents 1"), 0);
        // As long as nothing else is copied, it reads them again.
        tab.tap(READ_FILES_AGAIN);
        wait_until("again", || logged_times("clip contents 99 refused") == 2);
        assert_eq!(logged_times("clip contents 0 first file"), 2);

        // Something else copied, even without the focus: the server cannot
        // read them any more, nor get a list.
        window.quick_entry.grab_focus();
        settle(100);
        clipboard.set(&files(&["notes.txt"]));
        settle(300);
        assert_eq!(offered(), 1);
        tab.tap(READ_FILES_AGAIN);
        wait_until("forgotten", || {
            logged_times("clip contents 99 refused") == 3
        });
        assert!(logged("clip contents 0 refused"));
        assert!(logged("clip contents 102 refused"));
        assert_eq!(logged_times("clip contents 0 first file"), 2);
        let refused = logged_times("clip data 0");
        tab.tap(PASTE_FILES);
        wait_until("refusal", || logged_times("clip data 0") > refused);
        assert_eq!(logged_times("clip files"), 1);

        // Back in use, the files of now are offered; text replaces them.
        tab.grab_focus();
        wait_until("second offer", || offered() == 2);
        clipboard.set_text("words");
        wait_until("text offer", || logged("clip formats 13"));
        assert_eq!(offered(), 2);
        window.window.close();
        settle(200);
    }

    /// Without graphics hardware that FreeRDP can use, "GPU" and "Automatic"
    /// both end at the CPU, and the status line says what is used.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_decoding_without_hardware_is_the_cpu() {
        let window = rdp_window();
        let label = || window.status_details.label();
        for (decode, shown, not_shown) in [
            (Decode::Gpu, "CPU decoding (GPU not available)", "H.264"),
            (Decode::Auto, "CPU decoding", "GPU"),
            (Decode::Cpu, "CPU decoding", "GPU"),
        ] {
            let tab = log_in_as(&window, "once", |profile| profile.decode = decode);
            wait_until("image", || tab.frames() > 0);
            wait_until("status", || label().contains(shown));
            assert!(!label().contains(not_shown), "{}", label());
            tab.press("disconnect");
            wait_until("end", || tab.message_text().is_some());
            settle(200);
        }
        window.window.close();
        settle(200);
    }

    fn logged_times(line: &str) -> usize {
        server_log().iter().filter(|l| l.starts_with(line)).count()
    }

    /// Server to client only: pasting works here, nothing of ours goes there,
    /// not even if the tab itself did not check.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_clipboard_from_server() {
        let window = rdp_window();
        let tab = log_in_with(&window, "once", ClipMode::FromServer);
        let label = || window.status_details.label();
        wait_until("clipboard", || {
            label().contains("Clipboard: from server only")
        });
        tab.grab_focus();
        settle(200);
        let clipboard = window.window.clipboard();
        let (copy, server_paste) = (75, 74);

        clipboard.set_text("secret");
        settle(300);
        // The tab itself; the worker would hide a mistake here.
        assert_eq!(tab.offers.get(), 0);
        tab.tap(server_paste);
        wait_until("refusal", || logged_times("clip data 0") == 1);
        // Past the tab: the worker refuses as well.
        tab.send_raw(&ToWorker::ClipboardOffer { has_text: true });
        tab.send_raw(&ToWorker::ClipboardText {
            text: "secret".into(),
        });
        tab.tap(server_paste);
        wait_until("second refusal", || logged_times("clip data 0") == 2);
        settle(300);
        assert_eq!(logged_times("clip offer 1"), 0);
        assert_eq!(logged_times("clip text"), 0);
        assert_eq!(logged_times("clip data 1"), 0);

        tab.tap(copy);
        wait_until("remote offer", || clipboard.content().is_some());
        settle(300);
        assert_eq!(paste(&window).as_deref(), Some("Gr\u{fc}\u{df}e\nx"));
        window.window.close();
        settle(200);
    }

    /// "Disconnect" of a profile with "sign-out" signs out first: Windows+R,
    /// "logoff" as Unicode and Enter, and the server ends the session as a
    /// logoff. Where Run does nothing, the tab disconnects after a while and
    /// says so; without "sign-out" it disconnects at once (GitHub issue 45).
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_disconnect_signs_out_first() {
        let window = rdp_window();
        let open = |tab: &Rc<RdpTab>| {
            wait_until("image", || tab.texture().is_some());
            settle(300);
            assert!(tab.reached());
        };
        let runs = || {
            server_log()
                .iter()
                .filter(|l| l.starts_with("run "))
                .count()
        };

        // Off: no Windows+R, the plain end of the connection.
        let tab = log_in(&window, "once");
        open(&tab);
        tab.press("disconnect");
        wait_until("end", || tab.message_text().is_some());
        assert_eq!(runs(), 0);
        assert!(!server_log().iter().any(|l| l.starts_with("unicode ")));
        window
            .tabs
            .close_page(&window.tabs.selected_page().expect("page"));
        settle(200);

        // On in the settings, but the session says no: as before.
        window.change_settings(|s| s.rdp_sign_out = true);
        let tab = log_in_as(&window, "once", |profile| profile.sign_out = Some(false));
        open(&tab);
        tab.press("disconnect");
        wait_until("end", || tab.message_text().is_some());
        assert_eq!(runs(), 0);
        window
            .tabs
            .close_page(&window.tabs.selected_page().expect("page"));
        settle(200);

        // On in the settings alone, turned on while the tab is open: signed
        // out, a regular end.
        window.change_settings(|s| s.rdp_sign_out = false);
        let tab = log_in(&window, "once");
        window.change_settings(|s| s.rdp_sign_out = true);
        open(&tab);
        tab.press("disconnect");
        wait_until("signed out", || tab.message_text().is_some());
        assert!(logged("run logoff"), "{:?}", server_log());
        assert!(logged("unicode 006c down") && logged("unicode 0066 up"));
        assert!(logged(&format!("end {:x} 1", 0xc)), "{:?}", server_log());
        assert_eq!(
            tab.message_text().as_deref(),
            Some("The connection has ended.")
        );
        assert!(tab.ended_well());
        window
            .tabs
            .close_page(&window.tabs.selected_page().expect("page"));
        settle(200);

        // Run turned off on the server (F11 there): disconnected after a
        // while, with a note that the session may still run.
        window.change_settings(|s| s.rdp_sign_out = false);
        let tab = log_in_as(&window, "once", |profile| profile.sign_out = Some(true));
        open(&tab);
        tab.tap(95);
        settle(200);
        tab.press("disconnect");
        settle(2500);
        assert_eq!(runs(), 1, "{:?}", server_log());
        assert!(tab.message_text().is_none());
        wait_until("given up", || tab.message_text().is_some());
        let text = tab.message_text().expect("text");
        assert!(text.contains("did not sign out in time"), "{text}");
        window.window.close();
        settle(200);
    }

    /// The menu of a tab (GitHub issue 46): "Bookmark This Session…" for a
    /// connection that was typed, with its values in a new session dialog;
    /// "Edit Session…" for one of the tree; nothing to save of a local
    /// terminal; "Close Tab".
    #[test]
    #[ignore = "needs a display"]
    fn tab_menu_bookmarks_and_edits() {
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let app = adw::Application::builder()
            .application_id("io.github.der_felix.lotse.test")
            .build();
        app.register(gio::Cancellable::NONE).expect("register");
        startup(&app);
        let window = MainWindow::new(&app);
        window.present();
        settle(300);
        let entries = |page: &adw::TabPage| -> Vec<(String, bool)> {
            let entries = window.tab_menu_entries(page);
            entries.into_iter().map(|(t, _, on)| (t, on)).collect()
        };
        let action = |name: &str| {
            let action = window.tab_actions.lookup_action(name).expect("action");
            action.activate(None);
        };

        // A local terminal has nothing to save.
        window.open_local_terminal();
        let local = window.tabs.selected_page().expect("page");
        assert_eq!(
            entries(&local),
            [
                ("Bookmark This Session…".to_owned(), false),
                ("Close Tab".to_owned(), true)
            ]
        );

        // A typed address: its values in the dialog, the name to change.
        window.quick_entry.set_text("me@192.0.2.9:2222");
        window.quick_connect();
        settle(300);
        let typed = window.tabs.selected_page().expect("page");
        assert_ne!(typed, local);
        assert_eq!(
            entries(&typed)[0],
            ("Bookmark This Session…".to_owned(), true)
        );
        // The right button opens it, on the tab.
        window.strip.press_menu(&typed);
        assert_eq!(window.menu_page.borrow().as_ref(), Some(&typed));
        action("bookmark");
        let dialog = window.session_dialog.borrow().upgrade().expect("dialog");
        wait_until("dialog", || dialog.focus_on_name());
        let shown = dialog.shown();
        assert_eq!(shown.kind, crate::store::Kind::Ssh);
        assert_eq!(
            (
                shown.name.as_str(),
                shown.host.as_str(),
                shown.port.as_str()
            ),
            ("192.0.2.9", "192.0.2.9", "2222")
        );
        assert_eq!(shown.user, "me");
        assert!(dialog.kind_can_change());
        dialog.close();
        settle(100);

        // A host of the tree: "Edit Session…" opens its dialog.
        wait_until("tree", || {
            window.sessions.tree().host_by_key("web1").is_some()
        });
        window.quick_entry.set_text("web1");
        window.quick_connect();
        settle(300);
        let saved = window.tabs.selected_page().expect("page");
        assert_eq!(entries(&saved)[0], ("Edit Session…".to_owned(), true));
        window.strip.press_menu(&saved);
        action("edit");
        wait_until("edit", || {
            window
                .session_dialog
                .borrow()
                .upgrade()
                .is_some_and(|d| !Rc::ptr_eq(&d, &dialog))
        });
        let edit = window.session_dialog.borrow().upgrade().expect("dialog");
        assert!(!edit.kind_can_change());
        edit.close();
        settle(100);

        // "Close Tab" closes the tab the menu was opened on.
        let pages = window.tabs.n_pages();
        window.strip.press_menu(&local);
        action("close");
        settle(200);
        assert_eq!(window.tabs.n_pages(), pages - 1);
        assert!((0..window.tabs.n_pages()).all(|i| window.tabs.nth_page(i) != local));
        window.window.close();
        settle(200);
    }

    /// A logoff on the server is a regular end: with "close-ended-tabs" the
    /// tab closes, without it the tab says the connection has ended. An idle
    /// timeout keeps the tab and its reason (GitHub issue 29).
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_a_logoff_ends_regularly() {
        let window = rdp_window();
        let (logoff, idle) = (69, 68);
        let open = |tab: &Rc<RdpTab>| {
            wait_until("image", || tab.texture().is_some());
            settle(300);
            assert!(tab.reached());
        };
        // The start page, if it is a page.
        let base = window.tabs.n_pages();
        let pages = || window.tabs.n_pages() - base;

        // Off: the tab stays, without an error.
        let tab = log_in(&window, "once");
        open(&tab);
        tab.tap(logoff);
        wait_until("end", || tab.message_text().is_some());
        assert!(logged("end c 1"), "{:?}", server_log());
        assert_eq!(
            tab.message_text().as_deref(),
            Some("The connection has ended.")
        );
        assert!(tab.ended_well());
        assert_eq!(pages(), 1);
        window
            .tabs
            .close_page(&window.tabs.selected_page().expect("page"));
        settle(200);

        // On: the tab closes.
        WidgetExt::activate_action(&window.window, "win.close-ended-tabs", None).expect("action");
        assert!(window.settings.borrow().close_ended_tabs);
        let tab = log_in(&window, "once");
        open(&tab);
        assert_eq!(pages(), 1);
        tab.tap(logoff);
        wait_until("closed", || pages() == 0);

        // An idle timeout is no regular end: the tab stays with its reason.
        let tab = log_in(&window, "once");
        open(&tab);
        tab.tap(idle);
        wait_until("end", || tab.message_text().is_some());
        assert!(logged("end 3 1"), "{:?}", server_log());
        settle(300);
        assert_eq!(pages(), 1);
        assert!(!tab.ended_well());
        let text = tab.message_text().expect("text");
        assert_ne!(text, "The connection has ended.");
        WidgetExt::activate_action(&window.window, "win.close-ended-tabs", None).expect("action");
        window.window.close();
        settle(200);
    }

    /// Off: the channel is not even opened.
    #[test]
    #[ignore = "needs a display, the worker binary and the RDP test server"]
    fn rdp_control_clipboard_off() {
        let window = rdp_window();
        let tab = log_in_with(&window, "once", ClipMode::Off);
        let label = || window.status_details.label();
        wait_until("connected", || label().contains("Clipboard: off"));
        wait_until("active", || logged("activate"));
        tab.grab_focus();
        window.window.clipboard().set_text("secret");
        settle(200);
        assert_eq!(tab.offers.get(), 0);
        tab.send_raw(&ToWorker::ClipboardOffer { has_text: true });
        tab.send_raw(&ToWorker::ClipboardText {
            text: "secret".into(),
        });
        for key in [75, 74] {
            tab.tap(key);
        }
        // The keys arrived, so the server had its chance.
        wait_until("display channel", || logged_times("disp") > 0);
        settle(500);
        assert_eq!(logged_times("clip"), 0);
        assert_eq!(paste(&window).as_deref(), Some("secret"));
        window.window.close();
        settle(200);
    }

    /// A profile with an error must not turn into a connection with defaults.
    #[test]
    #[ignore = "needs a display"]
    fn broken_rdp_profile_is_not_opened() {
        let dir = glib::user_config_dir().join("lotse/rdp.d");
        let broken = "host = '127.0.0.1'\nname = 'Other'\nclipboard = 'of'\n";
        std::fs::write(dir.join("broken.toml"), broken).expect("write");
        let window = rdp_window();
        settle(300);
        let before = window.tabs.n_pages();
        for url in ["rdp://broken", "rdp://Other", "rdp://me@other"] {
            let profile = Profile::from_url(url).expect("rdp").expect("valid");
            window.open_rdp_url(profile);
            settle(300);
            assert_eq!(window.tabs.n_pages(), before, "{url}");
        }
        // The tree has loaded this one, then it was changed.
        assert!(window.sessions.texts().contains(&"loose".to_owned()));
        let file = dir.join("loose.toml");
        // Nobody listens there. Tests connect to this host only.
        let fine = "host = '127.0.0.1'\nport = 1\n";
        std::fs::write(&file, format!("{fine}clipboard = 'of'\n")).expect("write");
        window.open_stored_rdp("loose");
        settle(300);
        assert_eq!(window.tabs.n_pages(), before);
        std::fs::write(&file, format!("{fine}clipboard = 'off'\n")).expect("write");
        window.open_stored_rdp("loose");
        wait_until("tab", || window.tabs.n_pages() == before + 1);
        let open = window.open.borrow().clone();
        let tab = open.iter().find_map(|s| s.rdp.clone()).expect("rdp tab");
        wait_until("profile", || tab.profile_mode() == Some(ClipMode::Off));

        // A typed address for the same host and port takes the restriction over,
        // and the name of the profile is found in any case. The broken file has
        // this host as well and has to go first.
        std::fs::remove_file(dir.join("broken.toml")).expect("remove");
        let named = "host = '127.0.0.1'\nname = 'Loose'\nport = 1\nclipboard = 'off'\n";
        std::fs::write(&file, named).expect("write");
        for (n, url) in ["rdp://me@127.0.0.1:1", "rdp://LOOSE"].iter().enumerate() {
            let typed = Profile::from_url(url).expect("rdp").expect("valid");
            window.open_rdp_url(typed);
            wait_until("tab", || window.open.borrow().len() >= 2 + n);
            let open = window.open.borrow().clone();
            let tab = open.last().and_then(|s| s.rdp.clone()).expect("rdp tab");
            wait_until("mode", || tab.profile_mode().is_some());
            assert_eq!(tab.profile_mode(), Some(ClipMode::Off), "{url}");
        }
        window.window.close();
        settle(200);
    }
}

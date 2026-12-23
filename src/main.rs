// SPDX-License-Identifier: GPL-3.0-or-later
//! Lotse: native remote client.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
// The helpers that tests of the window use go unused where those tests do
// not run yet.
#![cfg_attr(
    all(test, not(unix)),
    allow(dead_code, reason = "the tests of the window run on Unix for now")
)]

mod askpass;
mod carriers;
mod export_dialog;
mod files_view;
mod form;
mod forwards;
mod ftp;
mod ftp_tab;
mod gateway_link;
mod help;
mod helpers;
mod home;
mod i18n;
mod icons;
mod import_dialog;
mod io;
mod multi_exec;
mod new_session;
mod news;
mod opened;
mod platform;
mod preferences;
mod question;
mod rail;
mod rdp;
mod remote_ops;
mod sftp;
mod sftp_browser;
mod sidebar;
mod split;
mod ssh_masters;
mod stations;
mod suggest;
mod tabstrip;
mod terminal;
mod terminal_log;
mod terminal_settings;
mod terminal_view;
mod theme;
mod toolbar;
mod transfer_panel;
mod transfers;
mod tree_actions;
mod tunnel_dialog;
mod tunnel_editor;
mod widgets;
mod window;

use adw::prelude::*;
use gtk::glib;
use lotse_core::{
    chain, extras, folds, manage, plain, recent, sessions, settings, ssh, ssh_config,
    ssh_config_edit, store, tunnels,
};

pub const APP_ID: &str = "io.github.der_felix.lotse";

fn main() -> glib::ExitCode {
    // The worker needs neither GTK nor translations of its own.
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == rdp::WORKER_ARG)
    {
        return rdp::worker::main();
    }
    // SAFETY: nothing has started a thread yet.
    #[cfg(target_os = "macos")]
    unsafe {
        platform::set_language();
        platform::use_bundled_data();
    }
    // Lotse as the askpass program of ssh for a connection of tunnels: the
    // question goes to the Lotse that started it.
    if let Some(code) = askpass::helper_main() {
        return if code == std::process::ExitCode::SUCCESS {
            glib::ExitCode::SUCCESS
        } else {
            glib::ExitCode::FAILURE
        };
    }
    // Lotse as the askpass program of ssh-keygen, for the passphrase of a
    // new key.
    if let Some(code) = helpers::askpass_main() {
        return if code == std::process::ExitCode::SUCCESS {
            glib::ExitCode::SUCCESS
        } else {
            glib::ExitCode::FAILURE
        };
    }
    i18n::init();
    // Lotse as the program in the terminal of a telnet or serial session.
    let arguments = std::env::args_os().skip(1);
    let arguments: Vec<String> = arguments
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    if let Some(code) = platform::line_main(&arguments) {
        return if code == std::process::ExitCode::SUCCESS {
            glib::ExitCode::SUCCESS
        } else {
            glib::ExitCode::FAILURE
        };
    }
    // Before the first terminal is started.
    #[cfg(target_os = "macos")]
    platform::limit_open_files();
    // What Lotse starts ends with it, also when it is ended from outside.
    #[cfg(windows)]
    platform::end_children_with_lotse();
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    app.add_main_option(
        window::CONNECT_OPTION,
        glib::Char::from(b'c'),
        glib::OptionFlags::NONE,
        glib::OptionArg::String,
        &i18n::gettext("Open the session of this name, as the session tree names it"),
        Some(&i18n::gettext("NAME")),
    );
    app.connect_handle_local_options(|_, options| window::local_options(options));
    app.connect_startup(window::startup);
    app.connect_activate(window::activate);
    app.connect_command_line(window::command_line);
    let code = app.run();
    // Cancelled downloads remove their half files; the main loop has ended.
    transfers::wait_idle(std::time::Duration::from_secs(2));
    // Files that were opened from servers do not stay in the cache.
    opened::remove_all();
    code
}

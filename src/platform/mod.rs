// SPDX-License-Identifier: GPL-3.0-or-later
//! What depends on the system. The rest of the program only uses what is
//! exported here.

pub mod rdp;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as system;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as system;

/// What Linux and macOS share.
#[cfg(unix)]
mod unix;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
compile_error!("Lotse has no platform code for this system yet, see docs/PORTING.md");

#[cfg(target_os = "macos")]
pub use system::bundle::{bind_library_translations, use_bundled_data};
#[cfg(target_os = "macos")]
pub use system::keys::{caps_locked, layout_name};
#[cfg(target_os = "macos")]
pub use system::locale::set_language;
#[cfg(target_os = "macos")]
pub use system::process::limit_open_files;
#[cfg(unix)]
pub use system::process::{alive, last_argument};
#[cfg(all(any(windows, target_os = "macos"), not(test)))]
pub use system::viewers::{open_as_text, show_in_folder};
#[cfg(windows)]
pub use windows::CREATE_NO_WINDOW;
#[cfg(windows)]
pub use windows::{end_children_with_lotse, parent_process, pipe_client, process_start};

pub use lotse_core::platform::Account;
use lotse_core::platform::{Passwords, Paths};
use lotse_core::ssh::Launcher;
pub use system::i18n::bind_translations;
pub use system::line::main as line_main;
pub use system::line::program as line_program;
pub use system::process::{parent_of, port_user};
pub use system::process_gone;
pub use system::rdp_keycode;
pub use system::signals::watch_end_signals;
// For the tests of the window, which run on Unix for now.
#[cfg(all(test, unix))]
pub use system::terminal::tests::{
    background, compose_text, font, press_key, select_text, terminal_has_focus, text, type_text,
    unselect,
};
pub use system::terminal::{create_terminal, local_shell};

pub fn paths() -> &'static dyn Paths {
    &system::paths::SystemPaths
}

pub fn passwords() -> &'static dyn Passwords {
    &system::keyring::Keyring
}

pub fn ssh() -> &'static dyn Launcher {
    &system::ssh::OpenSsh
}

/// Lotse's own ssh configuration as ssh is given it (`-F`, decision 359);
/// an error is a note for the user (lotse_core::store::ForSsh).
pub fn ssh_config_path(path: &std::path::Path) -> Result<std::path::PathBuf, String> {
    system::ssh::config_path(path)
}

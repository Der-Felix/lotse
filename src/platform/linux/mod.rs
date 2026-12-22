// SPDX-License-Identifier: GPL-3.0-or-later
mod ipc;
pub mod keyring;
pub mod paths;
pub mod process;
pub mod rdp;
mod shm;

pub use super::unix::{i18n, line, process_gone, signals, ssh, terminal};

/// The keycode for RDP: GTK's keycodes are XKB keycodes here already.
pub fn rdp_keycode(keycode: u32, _pressed: bool) -> Option<u32> {
    Some(keycode)
}

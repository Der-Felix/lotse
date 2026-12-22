// SPDX-License-Identifier: GPL-3.0-or-later
//! macOS. RDP and VNC are not done yet; docs/MACOS.md has the plan. What is
//! not here is shared with Linux (`platform/unix`).
pub mod keyring;
pub mod paths;
pub mod process;
pub mod rdp;
#[cfg(not(test))]
pub mod viewers;

pub use super::unix::{i18n, line, process_gone, signals, ssh, terminal};

/// The keycode for RDP. GTK's keycodes are those of macOS here, which no table
/// translates yet.
pub fn rdp_keycode(_keycode: u32, _pressed: bool) -> Option<u32> {
    None
}

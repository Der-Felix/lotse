// SPDX-License-Identifier: GPL-3.0-or-later
//! macOS. What is not here is shared with Linux (`platform/unix`).
pub mod bundle;
mod ipc;
pub mod keyring;
pub mod keys;
pub mod locale;
pub mod paths;
pub mod process;
pub mod rdp;
mod shm;
#[cfg(not(test))]
pub mod viewers;

pub use super::unix::{i18n, line, process_gone, signals, ssh, terminal};

pub use keys::rdp_keycode;

// SPDX-License-Identifier: GPL-3.0-or-later
pub mod i18n;
mod ipc;
pub mod keyring;
pub mod line;
pub mod paths;
pub mod rdp;
mod shm;
pub mod signals;
pub mod ssh;
pub mod terminal;

/// The keycode for RDP: GTK's keycodes are XKB keycodes here already.
pub fn rdp_keycode(keycode: u32, _pressed: bool) -> Option<u32> {
    Some(keycode)
}

/// Whether no process has this number (any more).
pub fn process_gone(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY: signal 0 only asks whether the process exists.
    let failed = unsafe { libc::kill(pid, 0) } != 0;
    failed && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

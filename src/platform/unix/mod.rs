// SPDX-License-Identifier: GPL-3.0-or-later
//! What Linux and macOS share. What differs between them is in `process` and
//! `paths` of the system.
pub mod i18n;
pub mod line;
pub mod signals;
pub mod ssh;
pub mod terminal;

/// Whether no process has this number (any more).
pub fn process_gone(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    // SAFETY: signal 0 only asks whether the process exists.
    let failed = unsafe { libc::kill(pid, 0) } != 0;
    failed && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows. What is not done yet is said where it is missing; docs/PORTING.md
//! has the plan.
pub mod i18n;
pub mod keyring;
mod keys;
pub mod line;
mod output;
mod palette;
pub mod paths;
pub mod rdp;
pub mod signals;
pub mod ssh;
pub mod terminal;

/// No console window for a helper that runs in the background.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Whether no process has this number (any more). A process that cannot be
/// opened for other reasons, as one of another user, is not gone.
pub fn process_gone(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_INVALID_PARAMETER, GetLastError, STILL_ACTIVE,
    };
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    // SAFETY: plain calls; the handle is closed again.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return GetLastError() == ERROR_INVALID_PARAMETER;
        }
        let mut code = 0;
        let read = GetExitCodeProcess(process, &mut code);
        CloseHandle(process);
        read != 0 && code != STILL_ACTIVE as u32
    }
}

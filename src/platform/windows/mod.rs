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

/// The process that started this one, as Windows noted it: that one may
/// have ended, and its number may be another's by now (see `process_start`).
pub fn parent_process(pid: u32) -> Option<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    // SAFETY: a snapshot of the processes, walked with an entry of the
    // size that it says; the handle is closed again.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = None;
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            if entry.th32ProcessID == pid {
                found = Some(entry.th32ParentProcessID);
                break;
            }
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        found
    }
}

/// When a process that still runs was started, in units of 100 ns.
pub fn process_start(pid: u32) -> Option<u64> {
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
    use windows_sys::Win32::System::Threading::{
        GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    // SAFETY: plain calls with times of the right type; the handle is
    // closed again.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let zero = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        let read = GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user);
        CloseHandle(process);
        (read != 0)
            .then(|| (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
    }
}

/// The process at the other end of a named pipe.
pub fn pipe_client(pipe: &impl std::os::windows::io::AsRawHandle) -> Option<u32> {
    use windows_sys::Win32::System::Pipes::GetNamedPipeClientProcessId;
    let mut pid = 0;
    // SAFETY: the handle is the one of a pipe that lives while it is asked.
    let read = unsafe { GetNamedPipeClientProcessId(pipe.as_raw_handle(), &mut pid) };
    (read != 0 && pid != 0).then_some(pid)
}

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

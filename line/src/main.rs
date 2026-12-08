// SPDX-License-Identifier: GPL-3.0-or-later
//! The console program of telnet and serial sessions on Windows. Lotse is a
//! program of the Windows subsystem, so that it opens no console window; such
//! a program gets no console either when a terminal starts it with a pseudo
//! console. This one does: it starts the `lotse.exe` next to it with the same
//! arguments, which takes over this console (AttachConsole), and ends with
//! it. On other systems Lotse runs in the terminal itself, and this program
//! is not used.

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use std::process::{Command, ExitCode};
    use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;

    // Ctrl+C is a key for the line, not the end of this program; Lotse
    // inherits this until it sets the modes of the console itself.
    // SAFETY: a plain call without a handler of our own.
    unsafe { SetConsoleCtrlHandler(None, 1) };
    let lotse = match std::env::current_exe() {
        Ok(me) => me.with_file_name("lotse.exe"),
        Err(error) => {
            eprintln!("lotse-line: {error}");
            return ExitCode::FAILURE;
        }
    };
    match Command::new(&lotse)
        .args(std::env::args_os().skip(1))
        .status()
    {
        Ok(status) => match status.code().and_then(|code| u8::try_from(code).ok()) {
            Some(code) => ExitCode::from(code),
            None => ExitCode::FAILURE,
        },
        Err(error) => {
            eprintln!("lotse-line: {}: {error}", lotse.display());
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() {}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Programs of Windows that show a file of a server without running it, for
//! the types that Lotse does not give to their own program there (decision
//! 378): Notepad shows any file as text, Explorer shows it in its folder.
//! Both by their full path, never looked up.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn system_program(name: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    PathBuf::from(root).join(name)
}

/// Opens the file as text in Notepad. Starts a process: not on the main
/// thread.
// Windows keeps no zombies; Notepad lives on by itself.
#[allow(clippy::zombie_processes)]
pub fn open_as_text(path: &Path) -> Result<(), String> {
    Command::new(system_program(r"System32\notepad.exe"))
        .arg(path)
        .spawn()
        .map(drop)
        .map_err(|error| error.to_string())
}

/// Shows the folder of the file in Explorer, the file selected. Starts a
/// process: not on the main thread.
#[allow(clippy::zombie_processes)]
pub fn show_in_folder(path: &Path) -> Result<(), String> {
    // Explorer reads its command line itself: the path in quotes after the
    // comma. A path of Windows has no quotes.
    Command::new(system_program("explorer.exe"))
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()
        .map(drop)
        .map_err(|error| error.to_string())
}

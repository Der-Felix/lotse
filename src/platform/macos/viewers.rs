// SPDX-License-Identifier: GPL-3.0-or-later
//! Files that Lotse does not give to the program of their type.

use std::path::Path;
use std::process::{Command, Stdio};

/// Opens a file in the text editor, whatever its type. Blocking.
pub fn open_as_text(path: &Path) -> Result<(), String> {
    open("-t", path)
}

/// Shows a file in the Finder. Blocking.
pub fn show_in_folder(path: &Path) -> Result<(), String> {
    open("-R", path)
}

fn open(how: &str, path: &Path) -> Result<(), String> {
    // An absolute path, which is no option.
    let path = std::path::absolute(path).map_err(|error| error.to_string())?;
    let out = Command::new("/usr/bin/open")
        .arg(how)
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Telnet and serial sessions, which Lotse runs itself in the terminal of a
//! tab (`lotse --telnet HOST PORT`, `lotse --serial ...`). They come with the
//! terminal of Windows; until then such a session says so and ends.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::i18n::gettext;

pub const TELNET_ARG: &str = "--telnet";
pub const SERIAL_ARG: &str = "--serial";

/// Runs a session if the arguments ask for one.
pub fn main(arguments: &[String]) -> Option<ExitCode> {
    let kind = arguments.first()?;
    if kind != TELNET_ARG && kind != SERIAL_ARG {
        return None;
    }
    let mut out = io::stdout().lock();
    let text = gettext("Telnet and serial lines are not available on Windows yet.");
    let _ = write!(out, "\r\n{text}\r\n");
    let _ = out.flush();
    Some(ExitCode::FAILURE)
}

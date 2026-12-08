// SPDX-License-Identifier: GPL-3.0-or-later
//! Requests to end the program. A Windows program with a window has no
//! console that could send Ctrl+C, and GTK closes the windows itself when the
//! session ends, which ends the program the regular way.

/// Never calls `f` on Windows: see above.
pub fn watch_end_signals(f: impl Fn() + 'static) {
    drop(f);
}

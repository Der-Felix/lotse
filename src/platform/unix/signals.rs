// SPDX-License-Identifier: GPL-3.0-or-later
//! Signals that ask the program to end.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::glib;

/// Signals that come sooner belong to the first one.
const PATIENCE: Duration = Duration::from_secs(1);

/// Calls `f` once, on the main thread, when the user or the system asks for the end, such
/// as with Ctrl+C in the terminal. If the user insists, the process ends at once. A
/// signal that is ignored, as with nohup, stays ignored.
pub fn watch_end_signals(f: impl Fn() + 'static) {
    let f = Rc::new(f);
    let first = Rc::new(Cell::new(None::<Instant>));
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        if is_ignored(signal) {
            continue;
        }
        let (f, first) = (f.clone(), first.clone());
        glib::unix_signal_add_local(signal, move || {
            match first.get() {
                None => first.set(Some(Instant::now())),
                // A terminal that closes, or a logout, sends several at once, and a
                // hangup is never the user insisting.
                Some(time) if signal != libc::SIGHUP && time.elapsed() >= PATIENCE => {
                    // SAFETY: ends the process without running anything else.
                    unsafe { libc::_exit(128 + signal) };
                }
                Some(_) => return glib::ControlFlow::Continue,
            }
            f();
            glib::ControlFlow::Continue
        });
    }
}

fn is_ignored(signal: libc::c_int) -> bool {
    // SAFETY: only asks, into a zeroed structure of the right type.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        libc::sigaction(signal, std::ptr::null(), &mut action) == 0
            && action.sa_sigaction == libc::SIG_IGN
    }
}

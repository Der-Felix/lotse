// SPDX-License-Identifier: GPL-3.0-or-later
//! The shared ssh connections of this process, whichever window opened them. All
//! functions run on the main thread; what blocks gets a thread of its own, so that
//! other work cannot hold it up.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gtk::gio::prelude::*;
use gtk::{gio, glib};
pub use lotse_core::masters::Found;
use lotse_core::masters::Masters;

use crate::platform;

/// How long the program goes on without a window.
const SHUT_DOWN_TIME: Duration = Duration::from_secs(6);

thread_local! {
    static MASTERS: RefCell<Masters> = RefCell::default();
    static STARTED: Cell<bool> = const { Cell::new(false) };
    /// Work that is going on; new SSH tabs wait for it.
    static BUSY: Cell<u32> = const { Cell::new(0) };
    /// All masters are being ended; new SSH tabs wait for that as well.
    static SHUTTING_DOWN: Cell<bool> = const { Cell::new(false) };
    /// Shutdowns that ended nothing, because the time was over.
    #[cfg(test)]
    static SKIPPED: Cell<u32> = const { Cell::new(0) };
}

/// A tab that is about to open. From here on no master ends that it might use.
pub fn add() -> u64 {
    MASTERS.with_borrow_mut(Masters::add)
}

/// A tab that gave up with `Found::NotShared` tries again.
pub fn again(id: u64) {
    MASTERS.with_borrow_mut(|m| m.again(id));
}

pub fn resolved(id: u64, found: Found) {
    end(MASTERS.with_borrow_mut(|m| m.resolved(id, found)));
}

/// The control path of an open tab, once it is known.
pub fn path(id: u64) -> Option<PathBuf> {
    MASTERS.with_borrow(|m| m.path(id).cloned())
}

pub fn closed(id: u64) {
    end(MASTERS.with_borrow_mut(|m| m.closed(id)));
}

/// The process of a tab ended, the tab stays: a master that no other tab
/// uses ends.
pub fn idle(id: u64) {
    end(MASTERS.with_borrow_mut(|m| m.idle(id)));
}

/// The tab starts its process again. Like a new tab it waits for a master
/// that is ending (`wait_until_idle`).
pub fn resumed(id: u64) {
    MASTERS.with_borrow_mut(|m| m.resumed(id));
}

/// A master that is about to end would take a new tab with it.
pub async fn wait_until_idle() {
    while BUSY.get() > 0 || SHUTTING_DOWN.get() {
        glib::timeout_future(Duration::from_millis(20)).await;
    }
}

/// Ends what a previous run left behind. Only the first window does.
pub fn start_up() {
    if STARTED.replace(true) {
        return;
    }
    glib::spawn_future_local(busy(|| platform::ssh().start_up()));
}

/// Ends all masters. The program goes on until that is done, but not for longer
/// than some seconds.
pub fn shut_down() {
    run_shut_down(SHUT_DOWN_TIME, || platform::ssh().shut_down());
}

fn run_shut_down(time: Duration, work: impl FnOnce() + Send + 'static) {
    // Tabs that are gone without a word, with their window.
    MASTERS.with_borrow_mut(Masters::clear);
    crate::carriers::forget_all();
    crate::askpass::close();
    crate::forwards::forget_all();
    // Since the one that is running has begun, no SSH tab has opened.
    if SHUTTING_DOWN.replace(true) {
        return;
    }
    // Not from the window, which may have left its application already.
    let mut hold = gio::Application::default().map(|app| app.hold());
    let limit = Instant::now() + time;
    glib::spawn_future_local(async move {
        // What was going on before this.
        while BUSY.get() > 0 && Instant::now() < limit {
            glib::timeout_future(Duration::from_millis(20)).await;
        }
        // Not later than that: there may be a new window by then.
        if BUSY.get() == 0 {
            let done = thread(work);
            while !done.load(Ordering::Acquire) {
                if Instant::now() >= limit {
                    // The program may end; new tabs still wait for the thread.
                    hold.take();
                }
                glib::timeout_future(Duration::from_millis(10)).await;
            }
        } else {
            // They stay until ControlPersist or the next start ends them.
            glib::g_message!("lotse", "no time left to end the ssh connections");
            #[cfg(test)]
            SKIPPED.set(SKIPPED.get() + 1);
        }
        SHUTTING_DOWN.set(false);
        drop(hold);
    });
}

fn end(paths: Vec<PathBuf>) {
    // Tunnels end with the connection that carries them.
    for path in &paths {
        crate::forwards::forget(path);
    }
    if !paths.is_empty() {
        glib::spawn_future_local(busy(move || platform::ssh().end(&paths)));
    }
}

/// Counts from the call on, not from when the future starts.
fn busy(work: impl FnOnce() + Send + 'static) -> impl Future<Output = ()> {
    BUSY.set(BUSY.get() + 1);
    let done = thread(work);
    async move {
        while !done.load(Ordering::Acquire) {
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        BUSY.set(BUSY.get() - 1);
    }
}

fn thread(work: impl FnOnce() + Send + 'static) -> Arc<AtomicBool> {
    /// Also if the work panics.
    struct Done(Arc<AtomicBool>);
    impl Drop for Done {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Release);
        }
    }
    let done = Arc::new(AtomicBool::new(false));
    let guard = Done(done.clone());
    // Without a thread the guard is dropped right away.
    let _ = std::thread::Builder::new().spawn(move || {
        let _guard = guard;
        work();
    });
    done
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A tab is still opening or unclear: no master ends.
    pub fn is_waiting() -> bool {
        MASTERS.with_borrow(Masters::is_waiting)
    }

    pub fn set_busy(busy: bool) {
        BUSY.set(u32::from(busy));
    }

    pub fn is_idle() -> bool {
        BUSY.get() == 0 && !SHUTTING_DOWN.get()
    }

    /// Shutting down takes this long, and the program waits for less than that.
    pub fn shut_down_slowly(time: Duration) {
        run_shut_down(time / 10, move || std::thread::sleep(time));
    }

    /// Whether all tabs are known and there is at least one.
    pub fn is_known() -> bool {
        MASTERS.with_borrow(|m| !m.all().is_empty() && !m.is_waiting())
    }

    fn turn(time: Duration) {
        let end = Instant::now() + time;
        while Instant::now() < end {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// Run with: scripts/ui-test.sh, because it uses the main context.
    #[test]
    #[ignore = "needs the main context"]
    fn shutting_down_is_limited_but_never_overlaps_new_tabs() {
        let count = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let work = |millis| {
            let count = count.clone();
            move || {
                std::thread::sleep(Duration::from_millis(millis));
                count.fetch_add(1, Ordering::SeqCst);
            }
        };
        // Longer than the limit: new tabs go on waiting.
        run_shut_down(Duration::from_millis(100), work(800));
        turn(Duration::from_millis(400));
        assert!(!is_idle());
        // A second one joins the first.
        run_shut_down(Duration::from_millis(100), work(0));
        turn(Duration::from_millis(1000));
        assert!(is_idle());
        assert_eq!(count.load(Ordering::SeqCst), 1);
        // Other work takes up all the time: nothing starts after the limit.
        set_busy(true);
        run_shut_down(Duration::from_millis(100), work(0));
        turn(Duration::from_millis(300));
        set_busy(false);
        turn(Duration::from_millis(300));
        assert!(is_idle());
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert_eq!(SKIPPED.get(), 1);
        // Within the limit it waits for that work.
        set_busy(true);
        run_shut_down(Duration::from_secs(5), work(0));
        turn(Duration::from_millis(200));
        assert_eq!(count.load(Ordering::SeqCst), 1);
        set_busy(false);
        turn(Duration::from_millis(300));
        assert_eq!(count.load(Ordering::SeqCst), 2);
        assert_eq!(SKIPPED.get(), 1);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! A GLib source that calls back while an event is set: what a watch of a
//! descriptor is on Unix. GLib polls handles on Windows, but glib-rs offers
//! no source for one, so this is a small one of its own.

use std::os::windows::io::{BorrowedHandle, IntoRawHandle, OwnedHandle};

use gtk::glib;
use gtk::glib::ffi;
use gtk::glib::translate::{FromGlib, IntoGlib, ToGlibPtr};
use windows_sys::Win32::Foundation::CloseHandle;

type Callback = Box<dyn FnMut() -> glib::ControlFlow>;

/// The source as GLib allocates it: its own part first.
#[repr(C)]
struct EventSource {
    base: ffi::GSource,
    poll: ffi::GPollFD,
    callback: Option<Callback>,
}

static FUNCS: ffi::GSourceFuncs = ffi::GSourceFuncs {
    prepare: None,
    check: Some(check),
    dispatch: Some(dispatch),
    finalize: Some(finalize),
    closure_callback: None,
    closure_marshal: None,
};

/// Calls `f` on the default main context while `event` is set, until it
/// returns `Break` or the source is removed. The source has a copy of the
/// event of its own, so the original may be closed first. Without a copy
/// (no handles left), `f` is called every few milliseconds instead, which
/// a watch must cope with anyway.
pub fn add(
    event: BorrowedHandle,
    priority: glib::Priority,
    f: impl FnMut() -> glib::ControlFlow + 'static,
) -> glib::SourceId {
    match event.try_clone_to_owned() {
        Ok(copy) => attach(copy, priority, Box::new(f), None),
        Err(_) => glib::timeout_add_local_full(std::time::Duration::from_millis(10), priority, f),
    }
}

/// The source of `add` for the event `copy`, which it then owns, on
/// `context` or, without one, on the default main context. The tests use a
/// context of their own: the default one is shared with the other tests
/// that run at the same time.
fn attach(
    copy: OwnedHandle,
    priority: glib::Priority,
    f: Callback,
    context: Option<&glib::MainContext>,
) -> glib::SourceId {
    let copy = copy.into_raw_handle();
    let context: *mut ffi::GMainContext = match context {
        Some(context) => context.to_glib_none().0,
        None => std::ptr::null_mut(),
    };
    // SAFETY: GLib allocates the size of the whole struct and zeroes it; the
    // fields of our part are written before the source is attached, and
    // `finalize` takes them back. GLib never writes to the functions.
    unsafe {
        let source = ffi::g_source_new(
            (&raw const FUNCS).cast_mut(),
            size_of::<EventSource>() as u32,
        );
        let this = source.cast::<EventSource>();
        (&raw mut (*this).poll).write(ffi::GPollFD {
            fd: copy as i64,
            events: ffi::G_IO_IN as u16,
            revents: 0,
        });
        (&raw mut (*this).callback).write(Some(f));
        ffi::g_source_add_poll(source, &raw mut (*this).poll);
        ffi::g_source_set_priority(source, priority.into_glib());
        let id = ffi::g_source_attach(source, context);
        ffi::g_source_unref(source);
        glib::SourceId::from_glib(id)
    }
}

unsafe extern "C" fn check(source: *mut ffi::GSource) -> ffi::gboolean {
    // SAFETY: GLib passes one of our sources.
    let set = unsafe { (*source.cast::<EventSource>()).poll.revents != 0 };
    set.into_glib()
}

unsafe extern "C" fn dispatch(
    source: *mut ffi::GSource,
    _callback: ffi::GSourceFunc,
    _data: ffi::gpointer,
) -> ffi::gboolean {
    // SAFETY: GLib passes one of our sources and keeps it alive while it
    // dispatches, also if the callback removes it.
    let callback = unsafe { &mut (*source.cast::<EventSource>()).callback };
    let flow = match callback {
        Some(f) => f(),
        None => glib::ControlFlow::Break,
    };
    flow.is_continue().into_glib()
}

unsafe extern "C" fn finalize(source: *mut ffi::GSource) {
    // SAFETY: GLib passes one of our sources once, at its end; the handle is
    // the copy that `add` made.
    unsafe {
        let this = source.cast::<EventSource>();
        drop((*this).callback.take());
        CloseHandle((*this).poll.fd as _);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle};
    use std::rc::Rc;
    use windows_sys::Win32::System::Threading::{CreateEventW, ResetEvent, SetEvent};

    fn event() -> OwnedHandle {
        // SAFETY: a new manual-reset event without a name.
        unsafe {
            let handle = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
            assert!(!handle.is_null());
            OwnedHandle::from_raw_handle(handle)
        }
    }

    /// Adds the source to `context`, as `add` does to the default one. Not
    /// the default context: another test of this process may run there at
    /// the same time, and turning it here would call back a source of that
    /// test on this thread (a child watch of glib-rs panics then).
    fn add_to(
        context: &glib::MainContext,
        event: &OwnedHandle,
        priority: glib::Priority,
        f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        let copy = event.try_clone().expect("copy");
        attach(copy, priority, Box::new(f), Some(context))
    }

    fn turn(context: &glib::MainContext, times: usize) {
        for _ in 0..times {
            context.iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    #[test]
    fn calls_back_while_the_event_is_set() {
        let context = glib::MainContext::new();
        let event = event();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let id = add_to(&context, &event, glib::Priority::DEFAULT, move || {
            count.set(count.get() + 1);
            glib::ControlFlow::Continue
        });
        turn(&context, 10);
        assert_eq!(calls.get(), 0);
        // SAFETY: our own event.
        unsafe { SetEvent(event.as_raw_handle()) };
        turn(&context, 10);
        assert!(calls.get() >= 2, "{}", calls.get());
        // SAFETY: our own event.
        unsafe { ResetEvent(event.as_raw_handle()) };
        turn(&context, 3);
        let seen = calls.get();
        turn(&context, 10);
        assert_eq!(calls.get(), seen);
        // The source keeps a copy: closing ours does no harm. SourceId::remove
        // looks in the default context only, so the source is found here.
        drop(event);
        context.find_source_by_id(&id).expect("source").destroy();
        turn(&context, 3);
    }

    /// `add` itself, on the default context: no other test of this module
    /// turns that one, and this one does not turn it either.
    #[test]
    fn add_keeps_a_copy_of_the_event() {
        let event = event();
        let id = add(event.as_handle(), glib::Priority::DEFAULT, || {
            glib::ControlFlow::Continue
        });
        drop(event);
        id.remove();
    }

    #[test]
    fn ends_with_break() {
        let event = event();
        // SAFETY: our own event.
        unsafe { SetEvent(event.as_raw_handle()) };
        let context = glib::MainContext::new();
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        add_to(&context, &event, glib::Priority::DEFAULT_IDLE, move || {
            count.set(count.get() + 1);
            glib::ControlFlow::Break
        });
        turn(&context, 10);
        assert_eq!(calls.get(), 1);
    }
}

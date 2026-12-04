// SPDX-License-Identifier: GPL-3.0-or-later
//! Worker side of a VNC connection: libvncclient through csrc/vnc.c, over the
//! same channel and pixel buffers as RDP.

use std::cell::{Cell, RefCell};
use std::ffi::{CString, c_char, c_int, c_void};
use std::thread::ThreadId;

use super::pixels::{MAX_BLOB, PIXEL};
use super::proto::{Button, MAX_TEXT, Rect, Status, ToMain, ToWorker};
use super::surface::{Image, Surface};
use super::worker::{Channel, Incoming};
use crate::platform::rdp::{Handle, Interest};
use crate::ssh_config::printable;

/// Declarations for csrc/vnc.h. Keep both in step.
mod ffi {
    use std::ffi::{c_char, c_int, c_void};

    pub const PASSWORD_MAX: usize = 512;
    pub const POLL_ENDED: u32 = 1;
    pub const POLL_CHANNEL: u32 = 2;

    #[repr(C)]
    pub struct Vnc {
        _opaque: [u8; 0],
    }

    #[repr(C)]
    pub struct Callbacks {
        pub user: *mut c_void,
        pub password: unsafe extern "C" fn(*mut c_void, *mut c_char, usize) -> bool,
    }

    unsafe extern "C" {
        pub fn lotse_vnc_new(callbacks: *const Callbacks) -> *mut Vnc;
        pub fn lotse_vnc_connect(vnc: *mut Vnc, host: *const c_char, port: u16) -> bool;
        pub fn lotse_vnc_error(vnc: *const Vnc) -> *const c_char;
        pub fn lotse_vnc_auth_failed(vnc: *const Vnc) -> bool;
        pub fn lotse_vnc_poll(vnc: *mut Vnc, channel: c_int, timeout_ms: c_int) -> u32;
        pub fn lotse_vnc_pixels(vnc: *const Vnc, width: *mut u32, height: *mut u32) -> *const u8;
        pub fn lotse_vnc_take_damage(
            vnc: *mut Vnc,
            x: *mut u32,
            y: *mut u32,
            w: *mut u32,
            h: *mut u32,
        ) -> bool;
        pub fn lotse_vnc_take_text(
            vnc: *mut Vnc,
            length: *mut usize,
            latin1: *mut bool,
        ) -> *mut c_char;
        pub fn lotse_vnc_free_text(text: *mut c_char);
        pub fn lotse_vnc_key(vnc: *mut Vnc, keysym: u32, down: bool);
        pub fn lotse_vnc_pointer(vnc: *mut Vnc, x: u16, y: u16, buttons: u8);
        pub fn lotse_vnc_text(
            vnc: *mut Vnc,
            utf8: *const c_char,
            utf8_length: usize,
            latin1: *const c_char,
            latin1_length: usize,
        );
        pub fn lotse_vnc_resize(vnc: *mut Vnc, width: u32, height: u32) -> bool;
        pub fn lotse_vnc_free(vnc: *mut Vnc);
    }
}

const _: () = assert!(ffi::PASSWORD_MAX == super::proto::MAX_SHORT + 1);

pub struct Params {
    pub host: String,
    pub port: u16,
}

/// State of the password callback, which runs only inside `connect`.
struct State<'a> {
    channel: &'a Channel,
    /// Messages that arrived while the password was asked for.
    held: RefCell<Vec<(ToWorker, Vec<Handle>)>>,
    stop: Cell<bool>,
    thread: ThreadId,
}

impl State<'_> {
    fn send(&self, message: &ToMain) {
        if !self.channel.send(message) {
            self.stop.set(true);
        }
    }
}

/// The password from the main process: from its store or from the user.
unsafe extern "C" fn password(user: *mut c_void, target: *mut c_char, size: usize) -> bool {
    // SAFETY: `run` registered its state, which lives during `connect`; the
    // thread is checked before anything else is read.
    let thread = unsafe { (&raw const (*user.cast::<State>()).thread).read() };
    assert_eq!(thread, std::thread::current().id(), "foreign thread");
    // SAFETY: as above.
    let state = unsafe { &*user.cast::<State>() };
    state.send(&ToMain::NeedCredentials {
        user: String::new(),
        domain: String::new(),
    });
    let mut answer = None;
    while !state.stop.get() && answer.is_none() {
        match state.channel.receive() {
            Incoming::Message(ToWorker::Credentials { password, .. }, _) => {
                answer = Some(Some(password));
            }
            Incoming::Message(ToWorker::NoCredentials, _) => answer = Some(None),
            Incoming::Message(ToWorker::Disconnect, _) | Incoming::End => state.stop.set(true),
            Incoming::Message(
                message @ (ToWorker::Buffers { .. }
                | ToWorker::Release { .. }
                | ToWorker::Resize { .. }
                | ToWorker::ClipboardOffer { .. }
                | ToWorker::ClipboardKinds { .. }),
                handles,
            ) => state.held.borrow_mut().push((message, handles)),
            // Typed meanwhile: not meant for the server.
            Incoming::Message(..) => {}
            Incoming::Empty => {
                if !state.channel.wait(Interest::Readable, None) {
                    state.stop.set(true);
                }
            }
        }
    }
    let Some(Some(password)) = answer else {
        return false;
    };
    let bytes = password.expose().as_bytes();
    if bytes.len() >= size.min(ffi::PASSWORD_MAX) || bytes.contains(&0) {
        return false;
    }
    // SAFETY: the shim gives a zeroed buffer of `size` bytes; one is left
    // for the NUL.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr().cast(), target, bytes.len()) };
    true
}

/// The connection in the shim; freed when dropped.
struct Client(*mut ffi::Vnc);

impl Drop for Client {
    fn drop(&mut self) {
        // SAFETY: made by lotse_vnc_new and freed only here.
        unsafe { ffi::lotse_vnc_free(self.0) };
    }
}

impl Client {
    /// The last error of libvncclient, which may quote the server: printable
    /// and on one line.
    fn error(&self) -> String {
        // SAFETY: a live client; the string is copied at once.
        let text = unsafe { std::ffi::CStr::from_ptr(ffi::lotse_vnc_error(self.0)) };
        printable(&text.to_string_lossy()).replace('\n', " ")
    }

    fn image(&self) -> Option<Image<'_>> {
        let (mut width, mut height) = (0, 0);
        // SAFETY: a live client; the pixels stay as they are until the next
        // call into the shim, and the image does not outlive this borrow.
        let pixels = unsafe { ffi::lotse_vnc_pixels(self.0, &mut width, &mut height) };
        let stride = usize::try_from(width).ok()? * PIXEL;
        let length = stride.checked_mul(usize::try_from(height).ok()?)?;
        if pixels.is_null() || length == 0 {
            return None;
        }
        // SAFETY: the shim keeps `width * height * 4` bytes there.
        let pixels = unsafe { std::slice::from_raw_parts(pixels, length) };
        Some(Image {
            pixels,
            stride,
            width,
            height,
        })
    }
}

/// What the server and the main process know of the session.
struct Session<'a> {
    channel: &'a Channel,
    client: Client,
    surface: Surface,
    /// Buttons held down, as VNC counts them.
    buttons: u8,
    /// The last text of the server's clipboard.
    remote_text: Option<String>,
    stop: bool,
}

/// The bit of a button: 1 left, 2 middle, 3 right; 4 to 7 are the wheel.
fn button_bit(button: Button) -> Option<u8> {
    match button {
        Button::Left => Some(1),
        Button::Middle => Some(2),
        Button::Right => Some(4),
        Button::Back | Button::Forward => None,
    }
}

/// Wheel steps as clicks of the buttons 4 to 7, one for each notch.
fn wheel_clicks(dx: i16, dy: i16) -> Vec<u8> {
    let notches = |v: i16| usize::from((v.unsigned_abs() + 60) / 120).min(10);
    let mut clicks = Vec::new();
    // RDP counts upwards, as `dy` comes.
    let up = if dy > 0 { 8 } else { 16 };
    clicks.extend(std::iter::repeat_n(up, notches(dy)));
    let right = if dx > 0 { 64 } else { 32 };
    clicks.extend(std::iter::repeat_n(right, notches(dx)));
    clicks
}

/// Text for the server: without NULs, which some servers take as the end.
fn usable_text(text: &str) -> String {
    text.replace('\0', "")
}

/// For servers that know the classic message only: Latin-1, other
/// characters as "?".
fn to_latin1(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?'))
        .collect()
}

/// The text of the classic message, which is Latin-1.
fn from_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// What the server put into its clipboard, if it is text.
fn remote_text(bytes: Vec<u8>, latin1: bool) -> Option<String> {
    if latin1 {
        Some(from_latin1(&bytes))
    } else {
        String::from_utf8(bytes).ok()
    }
}

impl Session<'_> {
    fn send(&mut self, message: &ToMain) {
        if !self.channel.send(message) {
            self.stop = true;
        }
    }

    fn send_text(&mut self, text: &str) {
        if text.len() <= MAX_TEXT {
            let text = text.to_owned();
            self.send(&ToMain::ClipboardText { text });
            return;
        }
        let blob = (text.len() <= MAX_BLOB)
            .then(|| Handle::write_blob(text.as_bytes()).ok())
            .flatten();
        match (blob, u32::try_from(text.len())) {
            (Some(handle), Ok(size)) => {
                if !self
                    .channel
                    .send_with(&ToMain::ClipboardData { size }, &[handle])
                {
                    self.stop = true;
                }
            }
            _ => self.send(&ToMain::ClipboardText {
                text: String::new(),
            }),
        }
    }

    fn to_server(&self, text: &str) {
        let utf8 = usable_text(text);
        let latin1 = to_latin1(&utf8);
        // SAFETY: a live client; both texts are only read, with their lengths.
        unsafe {
            ffi::lotse_vnc_text(
                self.client.0,
                utf8.as_ptr().cast(),
                utf8.len(),
                latin1.as_ptr().cast(),
                latin1.len(),
            );
        };
    }

    fn pointer(&self, x: u32, y: u32, buttons: u8) {
        let clamp = |v: u32| u16::try_from(v).unwrap_or(u16::MAX);
        // SAFETY: a live client.
        unsafe { ffi::lotse_vnc_pointer(self.client.0, clamp(x), clamp(y), buttons) };
    }

    fn handle(&mut self, message: ToWorker, handles: &[Handle]) {
        match message {
            ToWorker::Buffers {
                generation,
                width,
                height,
            } => {
                if !self.surface.set_buffers(generation, width, height, handles) {
                    self.stop = true;
                }
            }
            ToWorker::Release { generation, index } => self.surface.release(generation, index),
            ToWorker::KeySym { keysym, pressed } => {
                // SAFETY: a live client.
                unsafe { ffi::lotse_vnc_key(self.client.0, keysym, pressed) };
            }
            ToWorker::MouseMove { x, y } => self.pointer(x, y, self.buttons),
            ToWorker::MouseButton {
                button,
                pressed,
                x,
                y,
            } => {
                if let Some(bit) = button_bit(button) {
                    if pressed {
                        self.buttons |= bit;
                    } else {
                        self.buttons &= !bit;
                    }
                }
                self.pointer(x, y, self.buttons);
            }
            ToWorker::Wheel { dx, dy, x, y } => {
                for click in wheel_clicks(dx, dy) {
                    self.pointer(x, y, self.buttons | click);
                    self.pointer(x, y, self.buttons);
                }
            }
            ToWorker::Resize { width, height, .. } => {
                // SAFETY: a live client. A server that cannot keeps its size;
                // the view then scales the image.
                unsafe { ffi::lotse_vnc_resize(self.client.0, width, height) };
            }
            // Our clipboard changed: the text goes to the server at once, as
            // VNC has no offers.
            ToWorker::ClipboardOffer { has_text: true }
            | ToWorker::ClipboardKinds { text: true, .. } => self.send(&ToMain::ClipboardRequest),
            ToWorker::ClipboardText { text } => self.to_server(&text),
            ToWorker::ClipboardData { size } => {
                let size = usize::try_from(size).unwrap_or(usize::MAX);
                let bytes = handles
                    .first()
                    .and_then(|h| h.try_clone().ok())
                    .and_then(|h| h.read_blob(size).ok());
                let text = bytes.and_then(|b| String::from_utf8(b).ok());
                self.to_server(&text.unwrap_or_default());
            }
            ToWorker::ClipboardRequest => {
                let text = self.remote_text.clone().unwrap_or_default();
                self.send_text(&text);
            }
            // No pictures over VNC.
            ToWorker::ClipboardImageRequest => self.send_text(""),
            ToWorker::Disconnect => self.stop = true,
            _ => {}
        }
    }

    /// What the server sent: a new size, a changed image, clipboard text.
    fn update(&mut self) {
        let Some(image) = self.client.image() else {
            return;
        };
        let (width, height) = (image.width, image.height);
        if let Some(request) = self.surface.resize(width, height) {
            self.send(&request);
        }
        let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
        // SAFETY: a live client.
        if unsafe { ffi::lotse_vnc_take_damage(self.client.0, &mut x, &mut y, &mut w, &mut h) } {
            self.surface.damage(Rect {
                x,
                y,
                width: w,
                height: h,
            });
        }
        let Some(image) = self.client.image() else {
            return;
        };
        if let Some(frame) = self.surface.flush(image) {
            if !self.channel.send(&frame) {
                self.stop = true;
            }
        }
        let (mut length, mut latin1) = (0, false);
        // SAFETY: a live client; the text is ours until it is freed below.
        let text = unsafe { ffi::lotse_vnc_take_text(self.client.0, &mut length, &mut latin1) };
        if !text.is_null() {
            // SAFETY: the shim made `length` bytes there.
            let bytes = unsafe { std::slice::from_raw_parts(text.cast::<u8>(), length) }.to_vec();
            // SAFETY: made by the shim, freed once.
            unsafe { ffi::lotse_vnc_free_text(text) };
            if let Some(text) = remote_text(bytes, latin1) {
                self.remote_text = Some(text);
                self.send(&ToMain::ClipboardKinds {
                    text: true,
                    image: false,
                });
            }
        }
    }
}

pub fn run(channel: &Channel, params: &Params) {
    let Ok(host) = CString::new(params.host.as_str()) else {
        let text = "the host is not usable".to_owned();
        channel.send(&ToMain::Error { text });
        return;
    };
    let state = State {
        channel,
        held: RefCell::default(),
        stop: Cell::new(false),
        thread: std::thread::current().id(),
    };
    let callbacks = ffi::Callbacks {
        user: (&raw const state).cast_mut().cast(),
        password,
    };
    state.send(&ToMain::Status(Status::Connecting));
    // SAFETY: the callbacks are copied; `state` outlives the client.
    let raw = unsafe { ffi::lotse_vnc_new(&callbacks) };
    if raw.is_null() {
        let text = "libvncclient could not be initialised".to_owned();
        state.send(&ToMain::Error { text });
        return;
    }
    let client = Client(raw);
    // SAFETY: a live client and a C string.
    if !unsafe { ffi::lotse_vnc_connect(client.0, host.as_ptr(), params.port) } {
        // SAFETY: a live wrapper; the client inside may be gone.
        if unsafe { ffi::lotse_vnc_auth_failed(client.0) } {
            state.send(&ToMain::LogonFailed);
        }
        let error = client.error();
        if !error.is_empty() {
            state.send(&ToMain::Error { text: error });
        }
        state.send(&ToMain::Status(Status::Disconnected));
        return;
    }
    let held = state.held.take();
    let mut session = Session {
        channel,
        client,
        surface: Surface::default(),
        buttons: 0,
        remote_text: None,
        stop: state.stop.get(),
    };
    session.send(&ToMain::Status(Status::Connected));
    session.send(&ToMain::ClipboardReady);
    // The tab sends its size; a server without ExtendedDesktopSize keeps its own.
    session.send(&ToMain::Dynamic { on: true });
    for (message, handles) in held {
        session.handle(message, &handles);
    }
    let Ok(wait) = c_int::try_from(channel.wait_handle()) else {
        return;
    };
    while !session.stop {
        loop {
            match channel.receive() {
                Incoming::Empty => break,
                Incoming::End => session.stop = true,
                Incoming::Message(message, handles) => session.handle(message, &handles),
            }
            if session.stop {
                return;
            }
        }
        session.update();
        if session.stop {
            break;
        }
        // SAFETY: a live client; no borrow of its image is held.
        let events = unsafe { ffi::lotse_vnc_poll(session.client.0, wait, 1000) };
        if events & ffi::POLL_ENDED != 0 {
            session.update();
            let error = session.client.error();
            let text = if error.is_empty() {
                "the server ended the connection".to_owned()
            } else {
                error
            };
            session.send(&ToMain::Error { text });
            session.send(&ToMain::Status(Status::Disconnected));
            break;
        }
        if events & ffi::POLL_CHANNEL != 0
            && !channel.wait(Interest::Readable, Some(Default::default()))
        {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_and_wheel_as_vnc_counts_them() {
        assert_eq!(button_bit(Button::Left), Some(1));
        assert_eq!(button_bit(Button::Middle), Some(2));
        assert_eq!(button_bit(Button::Right), Some(4));
        assert_eq!(button_bit(Button::Back), None);
        // Up is button 4, down 5, left 6, right 7; one click per notch.
        assert_eq!(wheel_clicks(0, 120), [8]);
        assert_eq!(wheel_clicks(0, -240), [16, 16]);
        assert_eq!(wheel_clicks(120, 0), [64]);
        assert_eq!(wheel_clicks(-120, 0), [32]);
        assert_eq!(wheel_clicks(0, 30), Vec::<u8>::new());
        assert_eq!(wheel_clicks(0, i16::MAX).len(), 10);
    }

    #[test]
    fn clipboard_text_in_both_encodings() {
        assert_eq!(usable_text("a\0b"), "ab");
        // Latin-1 keeps what it can; the rest becomes "?".
        assert_eq!(
            to_latin1("a\u{e4}\u{ff}\u{20ac}\u{1f600}b"),
            b"a\xe4\xff??b"
        );
        assert_eq!(from_latin1(b"a\xe4\xffb"), "a\u{e4}\u{ff}b");
        let latin1 = remote_text(b"\xdf\x80".to_vec(), true);
        assert_eq!(latin1.as_deref(), Some("\u{df}\u{80}"));
        // UTF-8 must be UTF-8: broken text is not taken.
        let utf8 = remote_text("\u{20ac}".as_bytes().to_vec(), false);
        assert_eq!(utf8.as_deref(), Some("\u{20ac}"));
        assert_eq!(remote_text(b"\xdf".to_vec(), false), None);
    }
}

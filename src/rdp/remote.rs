// SPDX-License-Identifier: GPL-3.0-or-later
//! Worker side of a real connection: FreeRDP through the shim.

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString, c_char, c_void};

use std::thread::ThreadId;

use super::dib;
use super::ffi;
use super::pixels::{MAX_BLOB, MAX_DIB, PIXEL};
use super::proto::{
    ClipMode, Decode, MAX_SIZE, MAX_TEXT, MIN_SIZE, Rect, Status, ToMain, ToWorker,
};
use super::secret::Secret;
use super::surface::{Image, Surface};
use super::worker::{Channel, Incoming};
use crate::platform::rdp::{Handle, Interest};

pub struct Params {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub domain: String,
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    pub layout: u32,
    pub clipboard: ClipMode,
    pub decode: Decode,
    /// Through an SSH gateway: the host and port that the certificate belongs
    /// to, as the main process knows them.
    pub through: Option<(String, u16)>,
}

/// State the callbacks work on. They only run inside `connect` and `poll`, and
/// no borrow is held while those run.
struct State<'a> {
    channel: &'a Channel,
    surface: RefCell<Surface>,
    /// Messages that arrived while a question was open.
    held: RefCell<Vec<(ToWorker, Vec<Handle>)>>,
    /// The main process is gone or wants to disconnect.
    stop: Cell<bool>,
    /// A question was asked since the last look.
    asked: Cell<bool>,
    /// The only thread that may use this: the cells are not thread-safe.
    thread: ThreadId,
    /// Through an SSH gateway: whose certificate it is.
    through: Option<(String, u16)>,
}

impl State<'_> {
    fn send(&self, message: &ToMain) {
        if !self.channel.send(message) {
            self.stop.set(true);
        }
    }

    /// Sends a question and waits until `answer` recognises the reply. `None`
    /// if the session has to end.
    fn ask<T>(
        &self,
        question: &ToMain,
        mut answer: impl FnMut(&ToWorker) -> Option<T>,
    ) -> Option<T> {
        self.asked.set(true);
        self.send(question);
        while !self.stop.get() {
            match self.channel.receive() {
                Incoming::Message(ToWorker::Disconnect, _) | Incoming::End => self.stop.set(true),
                Incoming::Message(message, handles) => match answer(&message) {
                    Some(value) => return Some(value),
                    // Input typed meanwhile is not meant for the server.
                    None if matches!(
                        message,
                        ToWorker::Buffers { .. }
                            | ToWorker::Release { .. }
                            | ToWorker::Resize { .. }
                            | ToWorker::ClipboardOffer { .. }
                            | ToWorker::ClipboardKinds { .. }
                    ) =>
                    {
                        self.held.borrow_mut().push((message, handles));
                    }
                    None => {}
                },
                Incoming::Empty => {
                    if !self.channel.wait(Interest::Readable, None) {
                        self.stop.set(true);
                    }
                }
            }
        }
        None
    }
}

/// # Safety
/// `user` is the pointer registered in `run`, whose state is still alive.
unsafe fn state<'a>(user: *mut c_void) -> &'a State<'a> {
    // `thread` is never written after the start, so reading it is safe on any
    // thread. A panic here ends the process instead of racing.
    let thread = unsafe { (&raw const (*user.cast::<State>()).thread).read() };
    assert_eq!(thread, std::thread::current().id(), "foreign thread");
    unsafe { &*user.cast::<State>() }
}

/// # Safety
/// `text` is null or a valid C string.
unsafe fn text(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().into_owned()
}

unsafe extern "C" fn verify(
    user: *mut c_void,
    host: *const c_char,
    port: u16,
    fingerprint: *const c_char,
    subject: *const c_char,
    issuer: *const c_char,
) -> bool {
    // SAFETY: the shim passes back what `run` registered, and C strings.
    let (state, mut question) = unsafe {
        (
            state(user),
            ToMain::Certificate {
                host: text(host),
                port,
                fingerprint: text(fingerprint),
                subject: text(subject),
                issuer: text(issuer),
            },
        )
    };
    // Through an SSH gateway FreeRDP sees the local end of the forwarding;
    // the certificate is that of the host behind the gateway, and stored as
    // such.
    if let (Some((name, real)), ToMain::Certificate { host, port, .. }) =
        (&state.through, &mut question)
    {
        host.clone_from(name);
        *port = *real;
    }
    state
        .ask(&question, |message| match message {
            ToWorker::CertificateAnswer { accept } => Some(*accept),
            _ => None,
        })
        .unwrap_or(false)
}

/// Copies text into a C array. False if it does not fit.
fn fill(target: &mut [c_char; ffi::CREDENTIAL_MAX], source: &str) -> bool {
    let bytes = source.as_bytes();
    if bytes.len() >= target.len() || bytes.contains(&0) {
        return false;
    }
    for (to, from) in target.iter_mut().zip(bytes.iter().chain([&0])) {
        *to = c_char::from_ne_bytes([*from]);
    }
    true
}

unsafe extern "C" fn credentials(user: *mut c_void, data: *mut ffi::Credentials) -> bool {
    // SAFETY: the shim passes back what `run` registered, and its own structure,
    // which is initialised, NUL-terminated and not used elsewhere meanwhile.
    let (state, data) = unsafe { (state(user), &mut *data) };
    // SAFETY: as above.
    let question = unsafe {
        ToMain::NeedCredentials {
            user: text(data.user.as_ptr()),
            domain: text(data.domain.as_ptr()),
        }
    };
    let answer = state.ask(&question, |message| match message {
        ToWorker::Credentials {
            user,
            domain,
            password,
        } => Some(Some((user.clone(), domain.clone(), password.clone()))),
        ToWorker::NoCredentials => Some(None),
        _ => None,
    });
    let Some(Some((user, domain, password))) = answer else {
        return false;
    };
    let password: Secret = password;
    let ok = fill(&mut data.user, &user)
        && fill(&mut data.domain, &domain)
        && fill(&mut data.password, password.expose());
    if !ok {
        let text = "user, domain or password are not usable".to_owned();
        state.send(&ToMain::Error { text });
    }
    ok
}

/// The connection in the shim; freed when dropped.
struct Client(*mut ffi::Rdp);

impl Drop for Client {
    fn drop(&mut self) {
        // SAFETY: created by lotse_rdp_new and freed only here.
        unsafe { ffi::lotse_rdp_free(self.0) };
    }
}

struct Unlock(*mut ffi::Rdp);

impl Drop for Unlock {
    fn drop(&mut self) {
        // SAFETY: created right after locking a client that is still alive.
        unsafe { ffi::lotse_rdp_unlock(self.0) };
    }
}

impl Client {
    /// Passes the changes on: new buffers for a new size, or a frame.
    fn update(&self, state: &State) {
        let empty = ffi::FrameRect {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
        let mut frame = ffi::Frame {
            pixels: std::ptr::null(),
            width: 0,
            height: 0,
            stride: 0,
            count: 0,
            damage: [empty; ffi::MAX_DAMAGE],
        };
        let mut surface = state.surface.borrow_mut();
        let (mut request, mut output) = (None, None);
        // SAFETY: a live client and a valid pointer. The guard unlocks on this
        // thread, also in case of a panic.
        unsafe { ffi::lotse_rdp_lock(self.0, &mut frame) };
        let guard = Unlock(self.0);
        if let Some(image) = frame_image(&frame) {
            request = surface.resize(image.width, image.height);
            let count = usize::try_from(frame.count).unwrap_or(0);
            for r in frame.damage.iter().take(count) {
                surface.damage(Rect {
                    x: r.x,
                    y: r.y,
                    width: r.width,
                    height: r.height,
                });
            }
            output = surface.flush(image);
        }
        // The image is not used any more.
        drop(guard);
        drop(surface);
        let range = MIN_SIZE..=MAX_SIZE;
        let supported = range.contains(&frame.width) && range.contains(&frame.height);
        if !frame.pixels.is_null() && !supported {
            let text = format!("unsupported image size {}x{}", frame.width, frame.height);
            state.send(&ToMain::Error { text });
            state.stop.set(true);
            return;
        }
        // Outside the lock: sending may wait for the main process.
        for message in [request, output].into_iter().flatten() {
            state.send(&message);
        }
    }
}

/// The locked image, if there is one of a supported size.
fn frame_image(frame: &ffi::Frame) -> Option<Image<'_>> {
    let range = MIN_SIZE..=MAX_SIZE;
    if frame.pixels.is_null() || !range.contains(&frame.width) || !range.contains(&frame.height) {
        return None;
    }
    let stride = usize::try_from(frame.stride).ok()?;
    let rows = usize::try_from(frame.height).ok()?;
    let row = usize::try_from(frame.width).ok()?.checked_mul(PIXEL)?;
    if stride < row {
        return None;
    }
    // SAFETY: the shim's image holds `height` rows of `stride` bytes, and the
    // lock keeps it alive and unchanged.
    let pixels = unsafe { std::slice::from_raw_parts(frame.pixels, stride.checked_mul(rows)?) };
    Some(Image {
        pixels,
        stride,
        width: frame.width,
        height: frame.height,
    })
}

pub fn run(channel: &Channel, params: &Params) {
    let strings = [&params.host, &params.user, &params.domain].map(|s| CString::new(s.as_str()));
    let [Ok(host), Ok(user), Ok(domain)] = strings else {
        let text = "host, user or domain are not usable".to_owned();
        channel.send(&ToMain::Error { text });
        return;
    };
    let name = match &params.through {
        None => None,
        Some((name, _)) => match CString::new(name.as_str()) {
            Ok(name) => Some(name),
            Err(_) => {
                let text = "host is not usable".to_owned();
                channel.send(&ToMain::Error { text });
                return;
            }
        },
    };
    let state = State {
        channel,
        surface: RefCell::default(),
        held: RefCell::default(),
        stop: Cell::new(false),
        asked: Cell::new(false),
        thread: std::thread::current().id(),
        through: params.through.clone(),
    };
    let raw_params = ffi::Params {
        host: host.as_ptr(),
        port: params.port,
        user: user.as_ptr(),
        domain: domain.as_ptr(),
        width: params.width,
        height: params.height,
        scale: params.scale,
        layout: params.layout,
        clipboard: params.clipboard.code(),
        decode: params.decode.code(),
        name: name.as_ref().map_or(std::ptr::null(), |name| name.as_ptr()),
    };
    let callbacks = ffi::Callbacks {
        user: (&raw const state).cast_mut().cast(),
        verify,
        credentials,
    };
    state.send(&ToMain::Status(Status::Connecting));
    // SAFETY: all pointers are valid during the call, which copies the strings
    // and the callbacks. `state` outlives the client (declared before it).
    let raw = unsafe { ffi::lotse_rdp_new(&raw_params, &callbacks) };
    if raw.is_null() {
        let text = "FreeRDP could not be initialised".to_owned();
        state.send(&ToMain::Error { text });
        return;
    }
    let client = Client(raw);
    // SAFETY: a live client; no borrow of the state is held.
    if !unsafe { ffi::lotse_rdp_connect(client.0) } {
        report(&state, &client);
        return;
    }
    state.send(&ToMain::Status(Status::Connected));
    state.asked.set(false);
    // SAFETY: a live client, no borrow held.
    let hardware = unsafe { ffi::lotse_rdp_hardware(client.0) };
    state.send(&ToMain::Decoding { hardware });
    let mut dynamic = false;
    while !state.stop.get() {
        // SAFETY: a live client, no borrow held.
        let now = unsafe { ffi::lotse_rdp_dynamic(client.0) };
        if now != dynamic {
            dynamic = now;
            state.send(&ToMain::Dynamic { on: now });
        }
        let held = state.held.take();
        for (message, handles) in held {
            handle(&state, &client, message, &handles);
        }
        loop {
            match channel.receive() {
                Incoming::Empty => break,
                Incoming::End => state.stop.set(true),
                Incoming::Message(message, handles) => handle(&state, &client, message, &handles),
            }
            if state.stop.get() {
                return;
            }
        }
        client.update(&state);
        if state.stop.get() {
            return;
        }
        // SAFETY: a live client; no borrow of the state or the image is held.
        let events = unsafe { ffi::lotse_rdp_poll(client.0, channel.wait_handle(), 1000) };
        // Redirected: what was typed meanwhile is not meant for the new server.
        if state.asked.take() {
            drop_input(&state, &client);
        }
        clipboard(&state, &client);
        if events & ffi::POLL_ENDED != 0 {
            report(&state, &client);
            break;
        }
        if events & ffi::POLL_CHANNEL != 0
            && !channel.wait(Interest::Readable, Some(Default::default()))
        {
            break;
        }
    }
}

/// Handles what is waiting in the channel, except for input.
fn drop_input(state: &State, client: &Client) {
    while !state.stop.get() {
        match state.channel.receive() {
            Incoming::Empty => break,
            Incoming::End => state.stop.set(true),
            Incoming::Message(
                ToWorker::Key { .. }
                | ToWorker::Type { .. }
                | ToWorker::MouseMove { .. }
                | ToWorker::MouseButton { .. }
                | ToWorker::Wheel { .. },
                _,
            ) => {}
            Incoming::Message(message, handles) => handle(state, client, message, &handles),
        }
    }
}

/// Passes clipboard events of the server on.
fn clipboard(state: &State, client: &Client) {
    // SAFETY: a live client, no borrow held.
    let events = unsafe { ffi::lotse_rdp_clip_events(client.0) };
    if events & ffi::CLIP_READY != 0 {
        state.send(&ToMain::ClipboardReady);
    }
    // The answer to an older offer comes before a new offer.
    if events & ffi::CLIP_DATA != 0 {
        let (data, kind) = take(client);
        if kind == ffi::KIND_IMAGE {
            send_image(state, data.as_deref());
        } else {
            send_text(
                state,
                &data.map(|d| text_from_utf16(&d)).unwrap_or_default(),
            );
        }
    }
    let (text, image) = (
        events & ffi::CLIP_REMOTE_TEXT != 0,
        events & ffi::CLIP_REMOTE_IMAGE != 0,
    );
    if text || image || events & ffi::CLIP_REMOTE_OTHER != 0 {
        state.send(&ToMain::ClipboardKinds { text, image });
    }
    if events & ffi::CLIP_REQUEST != 0 {
        state.send(&ToMain::ClipboardRequest);
    }
    if events & ffi::CLIP_REQUEST_IMAGE != 0 {
        state.send(&ToMain::ClipboardImageRequest);
    }
    if events & ffi::CLIP_REQUEST_FILES != 0 {
        state.send(&ToMain::ClipboardFilesRequest);
    }
}

/// The server's answer, as it came, and what was asked for.
fn take(client: &Client) -> (Option<Vec<u8>>, u32) {
    let (mut size, mut kind) = (0, 0);
    // SAFETY: a live client and valid pointers.
    let data = unsafe { ffi::lotse_rdp_clip_take(client.0, &mut size, &mut kind) };
    if data.is_null() {
        return (None, kind);
    }
    let len = usize::try_from(size).unwrap_or(0);
    // SAFETY: the shim handed over `size` bytes, which nobody else uses.
    let bytes = unsafe { std::slice::from_raw_parts(data, len) }.to_vec();
    // SAFETY: from lotse_rdp_clip_take, freed once; the slice is gone.
    unsafe { ffi::lotse_rdp_clip_free(data) };
    (Some(bytes), kind)
}

/// Passes the server's picture on as plain pixels, or says that there is none.
/// What the server sent is only believed as far as it can be taken apart.
fn send_image(state: &State, data: Option<&[u8]>) {
    let image = data.and_then(dib::decode);
    let sent = image.and_then(|image| {
        let handle = Handle::write_blob(&image.pixels).ok()?;
        let message = ToMain::ClipboardImage {
            width: image.width,
            height: image.height,
        };
        Some(state.channel.send_with(&message, &[handle]))
    });
    match sent {
        Some(true) => {}
        Some(false) => state.stop.set(true),
        None => state.send(&ToMain::ClipboardText {
            text: String::new(),
        }),
    }
}

fn text_from_utf16(bytes: &[u8]) -> String {
    let units = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|unit| *unit != 0);
    let text: String = char::decode_utf16(units)
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
    text.replace("\r\n", "\n")
}

/// UTF-16LE with Windows line ends and the final zero.
fn utf16_from_text(text: &str) -> Vec<u8> {
    let text = text.replace("\r\n", "\n").replace('\n', "\r\n");
    let units = text.encode_utf16().filter(|unit| *unit != 0).chain([0]);
    units.flat_map(u16::to_le_bytes).collect()
}

fn send_text(state: &State, text: &str) {
    if text.len() <= MAX_TEXT {
        let text = text.to_owned();
        state.send(&ToMain::ClipboardText { text });
        return;
    }
    let blob = (text.len() <= MAX_BLOB)
        .then(|| Handle::write_blob(text.as_bytes()).ok())
        .flatten();
    match (blob, u32::try_from(text.len())) {
        (Some(handle), Ok(size)) => {
            if !state
                .channel
                .send_with(&ToMain::ClipboardData { size }, &[handle])
            {
                state.stop.set(true);
            }
        }
        _ => state.send(&ToMain::ClipboardText {
            text: String::new(),
        }),
    }
}

fn kinds(text: bool, image: bool) -> u32 {
    (if text { ffi::KIND_TEXT } else { 0 }) | (if image { ffi::KIND_IMAGE } else { 0 })
}

/// Answers the server's request for our text; empty means that there is none.
fn answer(client: &Client, text: &str) {
    let data = utf16_from_text(text);
    if text.is_empty() || data.len() > MAX_BLOB {
        answer_raw(client, &[]);
    } else {
        answer_raw(client, &data);
    }
}

/// Answers the server with the data as the protocol has it; none means that
/// there is nothing.
fn answer_raw(client: &Client, data: &[u8]) {
    let size = u32::try_from(data.len()).unwrap_or(0);
    let nothing = data.len() > MAX_DIB || size == 0;
    let pointer = if nothing {
        std::ptr::null()
    } else {
        data.as_ptr()
    };
    // SAFETY: a live client; null or `size` bytes that outlive the call, which
    // copies them.
    unsafe { ffi::lotse_rdp_clip_answer(client.0, pointer, size) };
}

fn report(state: &State, client: &Client) {
    // SAFETY: a live client; the string is copied at once.
    let (error, refused) = unsafe {
        (
            text(ffi::lotse_rdp_error(client.0)),
            ffi::lotse_rdp_auth_failed(client.0),
        )
    };
    if refused {
        state.send(&ToMain::LogonFailed);
    }
    if !error.is_empty() {
        state.send(&ToMain::Error { text: error });
    }
    state.send(&ToMain::Status(Status::Disconnected));
}

fn handle(state: &State, client: &Client, message: ToWorker, handles: &[Handle]) {
    let clamp = |v: u32| u16::try_from(v).unwrap_or(u16::MAX);
    match message {
        ToWorker::Buffers {
            generation,
            width,
            height,
        } => {
            let ok = state
                .surface
                .borrow_mut()
                .set_buffers(generation, width, height, handles);
            if !ok {
                state.stop.set(true);
            }
        }
        ToWorker::Release { generation, index } => {
            state.surface.borrow_mut().release(generation, index);
        }
        // SAFETY (all input calls): a live client, no borrow held.
        ToWorker::Key { keycode, pressed } => unsafe {
            ffi::lotse_rdp_key(client.0, keycode, pressed);
        },
        ToWorker::Type { text } => {
            let units: Vec<u16> = text.encode_utf16().collect();
            unsafe { ffi::lotse_rdp_type(client.0, units.as_ptr(), units.len()) }
        }
        ToWorker::MouseMove { x, y } => unsafe {
            ffi::lotse_rdp_move(client.0, clamp(x), clamp(y));
        },
        ToWorker::MouseButton {
            button,
            pressed,
            x,
            y,
        } => unsafe {
            ffi::lotse_rdp_button(client.0, button.code(), pressed, clamp(x), clamp(y));
        },
        ToWorker::Wheel { dx, dy, x, y } => unsafe {
            ffi::lotse_rdp_wheel(client.0, dx.into(), dy.into(), clamp(x), clamp(y));
        },
        ToWorker::Locks { scroll, num, caps } => unsafe {
            ffi::lotse_rdp_locks(client.0, scroll, num, caps);
        },
        ToWorker::Resize {
            width,
            height,
            scale,
        } => unsafe {
            ffi::lotse_rdp_resize(client.0, width, height, scale);
        },
        ToWorker::ClipboardOffer { has_text } => unsafe {
            ffi::lotse_rdp_clip_offer(client.0, kinds(has_text, false));
        },
        ToWorker::ClipboardKinds { text, image, files } => unsafe {
            let files = if files { ffi::KIND_FILES } else { 0 };
            ffi::lotse_rdp_clip_offer(client.0, kinds(text, image) | files);
        },
        ToWorker::ClipboardFiles { size } => {
            let size = usize::try_from(size).unwrap_or(usize::MAX);
            let bytes = handles
                .first()
                .filter(|_| size > 0)
                .and_then(|h| h.try_clone().ok())
                .and_then(|h| h.read_blob(size).ok())
                .unwrap_or_default();
            let len = u32::try_from(bytes.len()).unwrap_or(0);
            // SAFETY: a live client; `len` bytes at the pointer, or none.
            unsafe { ffi::lotse_rdp_clip_answer_files(client.0, bytes.as_ptr(), len) };
        }
        ToWorker::ClipboardRequest => {
            // SAFETY: as above.
            if !unsafe { ffi::lotse_rdp_clip_request(client.0, ffi::KIND_TEXT) } {
                send_text(state, "");
            }
        }
        ToWorker::ClipboardImageRequest => {
            // SAFETY: as above.
            if !unsafe { ffi::lotse_rdp_clip_request(client.0, ffi::KIND_IMAGE) } {
                send_text(state, "");
            }
        }
        ToWorker::ClipboardImage { size } => {
            let size = usize::try_from(size).unwrap_or(usize::MAX);
            let bytes = handles
                .first()
                .and_then(|h| h.try_clone().ok())
                .and_then(|h| h.read_image(size).ok());
            answer_raw(client, bytes.as_deref().unwrap_or_default());
        }
        ToWorker::ClipboardText { text } => answer(client, &text),
        ToWorker::ClipboardData { size } => {
            let size = usize::try_from(size).unwrap_or(usize::MAX);
            let bytes = handles
                .first()
                .and_then(|h| h.try_clone().ok())
                .and_then(|h| h.read_blob(size).ok());
            let text = bytes.and_then(|b| String::from_utf8(b).ok());
            answer(client, &text.unwrap_or_default());
        }
        ToWorker::Disconnect => state.stop.set(true),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_text_conversion() {
        let bytes = utf16_from_text("a\nb\r\n\u{1f600}\u{e4}");
        assert_eq!(&bytes[..8], b"a\0\r\0\n\0b\0");
        assert_eq!(&bytes[bytes.len() - 2..], &[0, 0]);
        assert_eq!(text_from_utf16(&bytes), "a\nb\n\u{1f600}\u{e4}");
        // Odd length, no end, a lone surrogate, text after the end.
        assert_eq!(text_from_utf16(&[b'x', 0, 7]), "x");
        assert_eq!(text_from_utf16(&[0, 0xd8, b'x', 0]), "\u{fffd}x");
        assert_eq!(text_from_utf16(&[b'x', 0, 0, 0, b'y', 0]), "x");
        assert_eq!(text_from_utf16(&[]), "");
    }
}

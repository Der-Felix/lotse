// SPDX-License-Identifier: GPL-3.0-or-later
//! Main process side of one worker.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::io;
use std::process::{Command, Stdio};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{cairo, gdk, gio, glib};

use super::dib;
use super::pixels::{self, MAX_BLOB, PIXEL};
use super::proto::{MAX_TEXT, Rect, Status, ToMain, ToWorker};
use super::secret::wipe;
use crate::platform;
use crate::platform::rdp::{Channel, Ending, Handle, Mapping, Worker};

/// Kinds of clipboard content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Image,
}

/// What a session reports to its tab.
pub enum Event {
    Frame(gdk::Texture),
    Status(Status),
    Error(String),
    ClipboardReady,
    /// What the server's clipboard holds.
    ClipboardOffer {
        text: bool,
        image: bool,
    },
    ClipboardText(String),
    /// The server's picture as PNG, or that there is none after all.
    ClipboardImage(Option<glib::Bytes>),
    ClipboardRequest,
    ClipboardImageRequest,
    /// The server pastes local files (GitHub issue 50).
    ClipboardFilesRequest,
    /// Whether the image is decoded with the graphics hardware.
    Decoding(bool),
    Certificate(Certificate),
    NeedCredentials {
        user: String,
        domain: String,
    },
    LogonFailed,
    Dynamic(bool),
    /// The worker is gone. `fault` is set if that was the main process's doing.
    Ended {
        ending: Ending,
        fault: Option<Fault>,
    },
}

/// A certificate to decide about.
#[derive(Debug, Clone)]
pub struct Certificate {
    pub host: String,
    pub port: u16,
    pub fingerprint: String,
    pub subject: String,
    pub issuer: String,
}

struct Buffers {
    generation: u32,
    width: u32,
    height: u32,
    maps: [Arc<Mapping>; 2],
    /// Lent to GTK: the worker must not write to it.
    lent: [bool; 2],
    /// The previous frame, as the base for partial updates.
    last: Option<gdk::Texture>,
}

/// Why the main process ended a worker, for the message in the tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Protocol,
    Resources,
    Stuck,
}

type Handler = Rc<dyn Fn(&Event)>;

pub struct Session {
    id: u64,
    worker: Worker,
    channel: RefCell<Option<Channel>>,
    queue: RefCell<VecDeque<(Vec<u8>, Vec<Handle>)>>,
    readable: RefCell<Option<glib::SourceId>>,
    writable: RefCell<Option<glib::SourceId>>,
    buffers: RefCell<Option<Buffers>>,
    generation: Cell<u32>,
    fault: Cell<Option<Fault>>,
    /// A request for the server's text or picture is on its way, since when.
    asked: Cell<Option<(Kind, Instant)>>,
    /// What is asked for after that. The server answers one at a time.
    waiting: RefCell<Vec<Kind>>,
    /// Start of the current second and buffer requests in it.
    requests: Cell<(Option<Instant>, u32)>,
    handler: RefCell<Option<Handler>>,
}

thread_local! {
    /// Running sessions, so that a buffer can find its session when GTK drops
    /// it, possibly on another thread and after the session's end.
    static SESSIONS: RefCell<HashMap<u64, Weak<Session>>> = RefCell::default();
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

/// Time a worker gets to end by itself.
const GRACE: Duration = Duration::from_secs(2);
/// Messages waiting for a worker that does not read. Beyond this it is stuck.
const MAX_QUEUE: usize = 4096;
/// Messages handled before other events get their turn.
const BATCH: usize = 32;
/// Buffer requests per second. The tab debounces resizing far below this.
const MAX_REQUESTS: u32 = 60;
/// Messages still read after the worker's exit. More than fit into a socket
/// buffer can only come from another process that holds the channel.
const MAX_DRAIN: usize = 1024;

fn find(id: u64) -> Option<Rc<Session>> {
    SESSIONS.with_borrow(|all| all.get(&id).and_then(Weak::upgrade))
}

/// The bytes of a lent buffer. Dropping it gives the buffer back.
struct Lease {
    map: Arc<Mapping>,
    session: u64,
    generation: u32,
    index: u8,
}

impl AsRef<[u8]> for Lease {
    fn as_ref(&self) -> &[u8] {
        // SAFETY: the mapping is alive as long as the lease, has this length
        // and cannot shrink (sealed). Another process may write to the memory,
        // which Rust does not allow behind a `&[u8]`. Therefore no Rust code may
        // read through this slice: `Bytes::from_owned` only takes its pointer
        // and length, and afterwards only C code (GTK, the GPU upload) reads.
        // A worker that breaks the handshake can change pixel values at most.
        unsafe { std::slice::from_raw_parts(self.map.as_ptr(), self.map.len()) }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let (session, generation, index) = (self.session, self.generation, self.index);
        // Always deferred, never `invoke`: this can run inside any GTK call and
        // while the session's cells are borrowed, or on another thread.
        glib::idle_add_full(glib::Priority::DEFAULT, move || {
            if let Some(session) = find(session) {
                session.release(generation, index);
            }
            glib::ControlFlow::Break
        });
    }
}

/// Program for the worker: this very binary, even if the file was replaced by
/// an update in the meantime.
fn program() -> std::ffi::OsString {
    #[cfg(test)]
    if let Some(path) = std::env::var_os("LOTSE_TEST_WORKER") {
        return path;
    }
    platform::paths().own_program().into()
}

impl Drop for Session {
    fn drop(&mut self) {
        self.clear_queue();
    }
}

impl Session {
    /// Drops what waits to be sent; it may hold a password.
    fn clear_queue(&self) {
        for (mut bytes, _) in self.queue.take() {
            wipe(&mut bytes);
        }
    }

    /// Starts a worker. Must be called on the main thread, to which the worker's
    /// life is tied.
    pub fn start(handler: impl Fn(&Event) + 'static) -> io::Result<Rc<Self>> {
        let mut command = Command::new(program());
        // FreeRDP's log settings: they could make it log to a file.
        for (name, _) in std::env::vars_os() {
            if name.as_encoded_bytes().starts_with(b"WLOG_") {
                command.env_remove(name);
            }
        }
        command.arg(super::WORKER_ARG).stdout(Stdio::null());
        let (worker, ours) = Worker::spawn(command)?;
        Ok(Self::attach(ours, worker, handler))
    }

    /// Takes over the channel to a worker.
    fn attach(ours: Channel, worker: Worker, handler: impl Fn(&Event) + 'static) -> Rc<Self> {
        let id = NEXT_ID.replace(NEXT_ID.get() + 1);
        let this = Rc::new(Self {
            id,
            worker,
            channel: RefCell::new(None),
            queue: RefCell::default(),
            readable: RefCell::default(),
            writable: RefCell::default(),
            buffers: RefCell::default(),
            generation: Cell::new(0),
            fault: Cell::new(None),
            asked: Cell::new(None),
            waiting: RefCell::default(),
            requests: Cell::new((None, 0)),
            handler: RefCell::new(Some(Rc::new(handler))),
        });
        SESSIONS.with_borrow_mut(|all| all.insert(id, Rc::downgrade(&this)));
        let weak = Rc::downgrade(&this);
        // Below GTK's redraw priority: a worker that floods the channel must not
        // keep the window from drawing.
        let source = ours.watch_readable(move || match weak.upgrade() {
            Some(this) => {
                let flow = this.on_readable();
                if flow.is_break() {
                    // Removed by returning Break, so forget the id.
                    this.readable.take();
                }
                flow
            }
            None => glib::ControlFlow::Break,
        });
        *this.channel.borrow_mut() = Some(ours);
        *this.readable.borrow_mut() = Some(source);
        // Owns the session until the process has been reaped.
        let owner = this.clone();
        this.worker.watch(move |ending| owner.on_exit(ending));
        this
    }

    #[cfg(test)]
    pub fn pid(&self) -> i32 {
        self.worker.pid()
    }

    pub fn send(&self, message: &ToWorker) {
        self.send_with(message, Vec::new());
    }

    /// Reads long text from a worker, which may take a moment.
    fn read_text(&self, handle: Handle, size: u32) {
        let id = self.id;
        glib::spawn_future_local(async move {
            let text = gio::spawn_blocking(move || {
                let size = usize::try_from(size).unwrap_or(usize::MAX);
                let bytes = handle.read_blob(size).ok()?;
                String::from_utf8(bytes).ok()
            });
            let text = text.await.ok().flatten().unwrap_or_default();
            if let Some(this) = find(id) {
                this.emit(&Event::ClipboardText(text));
            }
        });
    }

    /// Reads the server's picture, which may take a moment, and turns it into
    /// a PNG, which is what programs paste.
    fn read_image(&self, handle: Handle, width: u32, height: u32) {
        let id = self.id;
        glib::spawn_future_local(async move {
            let png = gio::spawn_blocking(move || {
                let size = dib::image_size(width, height)?;
                let bytes = glib::Bytes::from_owned(handle.read_image(size).ok()?);
                let (w, h) = (i32::try_from(width).ok()?, i32::try_from(height).ok()?);
                let format = gdk::MemoryFormat::B8g8r8x8;
                let texture =
                    gdk::MemoryTexture::new(w, h, format, &bytes, size / usize::try_from(h).ok()?);
                Some(texture.save_to_png_bytes())
            });
            let png = png.await.ok().flatten();
            if let Some(this) = find(id) {
                this.emit(&Event::ClipboardImage(png));
            }
        });
    }

    /// Asks for the server's text. Text that nobody asked for is ignored.
    pub fn request_text(&self) {
        self.request(Kind::Text);
    }

    /// Asks for the server's picture.
    pub fn request_image(&self) {
        self.request(Kind::Image);
    }

    /// One request at a time: the worker only keeps the newest answer.
    fn request(&self, kind: Kind) {
        let busy = |(_, since): (Kind, Instant)| since.elapsed() < super::clipboard::TIMEOUT;
        if self.asked.get().is_some_and(|asked| !busy(asked)) {
            // Given up, and with it what waited behind it: those pastes have
            // ended as well.
            self.waiting.borrow_mut().clear();
        }
        match self.asked.get().filter(|asked| busy(*asked)) {
            Some((asked, _)) if asked == kind => {}
            Some(_) => {
                let mut waiting = self.waiting.borrow_mut();
                if !waiting.contains(&kind) {
                    waiting.push(kind);
                }
            }
            None => self.ask(kind),
        }
    }

    fn ask(&self, kind: Kind) {
        self.asked.set(Some((kind, Instant::now())));
        self.send(&match kind {
            Kind::Text => ToWorker::ClipboardRequest,
            Kind::Image => ToWorker::ClipboardImageRequest,
        });
    }

    /// An answer has come: what it was asked for, if anything. The next
    /// request goes out.
    fn answered(&self) -> Option<Kind> {
        let (kind, _) = self.asked.take()?;
        let next = {
            let mut waiting = self.waiting.borrow_mut();
            (!waiting.is_empty()).then(|| waiting.remove(0))
        };
        if let Some(next) = next {
            self.ask(next);
        }
        Some(kind)
    }

    /// Sends the local clipboard picture: pixels as B, G, R, A, not
    /// premultiplied, in rows of `stride` bytes. Nothing if it is too large.
    pub fn send_image(&self, width: u32, height: u32, pixels: glib::Bytes, stride: usize) {
        if self.blob_waits() {
            self.fail(Fault::Stuck);
            return;
        }
        let id = self.id;
        glib::spawn_future_local(async move {
            let blob = gio::spawn_blocking(move || {
                let row = usize::try_from(width).ok()?.checked_mul(PIXEL)?;
                if stride < row {
                    return None;
                }
                let rows = pixels.chunks(stride).take(usize::try_from(height).ok()?);
                let mut packed = Vec::with_capacity(dib::image_size(width, height)?);
                for line in rows {
                    packed.extend_from_slice(line.get(..row)?);
                }
                let picture = dib::encode(width, height, &packed)?;
                let size = u32::try_from(picture.len()).ok()?;
                Some((Handle::write_blob(&picture).ok()?, size))
            });
            let blob = blob.await.ok().flatten();
            let Some(this) = find(id) else { return };
            match blob {
                // Another one may have been made at the same time.
                Some(_) if this.blob_waits() => this.fail(Fault::Stuck),
                Some((handle, size)) => {
                    this.send_with(&ToWorker::ClipboardImage { size }, vec![handle]);
                }
                None => this.send(&ToWorker::ClipboardText {
                    text: String::new(),
                }),
            }
        });
    }

    /// Whether clipboard data in a memfd still waits to be sent. A worker that
    /// asks without reading does not pile up handles.
    fn blob_waits(&self) -> bool {
        let waiting = |(bytes, _): &(Vec<u8>, _)| {
            matches!(
                ToWorker::decode(bytes),
                Some(
                    ToWorker::ClipboardData { .. }
                        | ToWorker::ClipboardImage { .. }
                        | ToWorker::ClipboardFiles { .. }
                )
            )
        };
        self.queue.borrow().iter().any(waiting)
    }

    /// Answers a paste of files by the server with their list, as a
    /// text/uri-list; an empty one refuses (GitHub issue 50).
    /// An empty one, also unasked, ends the reading of those given before.
    pub fn send_files(&self, uris: &str) {
        if uris.is_empty() {
            self.send(&ToWorker::ClipboardFiles { size: 0 });
            return;
        }
        if self.blob_waits() {
            self.fail(Fault::Stuck);
            return;
        }
        let blob = (!uris.is_empty() && uris.len() <= MAX_BLOB)
            .then(|| Handle::write_blob(uris.as_bytes()).ok())
            .flatten();
        match (blob, u32::try_from(uris.len())) {
            (Some(handle), Ok(size)) => {
                self.send_with(&ToWorker::ClipboardFiles { size }, vec![handle]);
            }
            _ => self.send(&ToWorker::ClipboardFiles { size: 0 }),
        }
    }

    /// Sends the local clipboard text, or an empty one if it is too long.
    pub fn send_text(&self, text: &str) {
        if self.blob_waits() {
            self.fail(Fault::Stuck);
            return;
        }
        if text.len() <= MAX_TEXT {
            let text = text.to_owned();
            self.send(&ToWorker::ClipboardText { text });
            return;
        }
        let blob = (text.len() <= MAX_BLOB)
            .then(|| Handle::write_blob(text.as_bytes()).ok())
            .flatten();
        match (blob, u32::try_from(text.len())) {
            (Some(handle), Ok(size)) => {
                self.send_with(&ToWorker::ClipboardData { size }, vec![handle]);
            }
            _ => self.send(&ToWorker::ClipboardText {
                text: String::new(),
            }),
        }
    }

    fn send_with(&self, message: &ToWorker, handles: Vec<Handle>) {
        if self.channel.borrow().is_none() {
            return;
        }
        if self.queue.borrow().len() >= MAX_QUEUE {
            self.fail(Fault::Stuck);
            return;
        }
        self.queue
            .borrow_mut()
            .push_back((message.encode(), handles));
        self.flush();
    }

    /// Sends what is queued. If the channel is full, a source continues later.
    fn flush(&self) {
        let channel = self.channel.borrow();
        let Some(channel) = &*channel else { return };
        let mut queue = self.queue.borrow_mut();
        while let Some((bytes, handles)) = queue.front_mut() {
            match channel.send(bytes, handles) {
                Ok(()) => {
                    // It may have held a password.
                    wipe(bytes);
                    queue.pop_front();
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                    self.watch_writable(channel);
                    return;
                }
                // The end of the stream shows up on the reading side.
                Err(err)
                    if matches!(
                        err.kind(),
                        io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
                    ) =>
                {
                    queue.iter_mut().for_each(|(bytes, _)| wipe(bytes));
                    queue.clear();
                    return;
                }
                // Losing a message would stall the handshake.
                Err(_) => {
                    queue.iter_mut().for_each(|(bytes, _)| wipe(bytes));
                    queue.clear();
                    self.fail(Fault::Resources);
                    return;
                }
            }
        }
    }

    fn watch_writable(&self, channel: &Channel) {
        if self.writable.borrow().is_some() {
            return;
        }
        let id = self.id;
        let source = channel.watch_writable(move || {
            if let Some(this) = find(id) {
                // Returning Break removes the source, so forget it first.
                this.writable.take();
                this.flush();
            }
            glib::ControlFlow::Break
        });
        *self.writable.borrow_mut() = Some(source);
    }

    fn on_readable(&self) -> glib::ControlFlow {
        for _ in 0..BATCH {
            let received = match &*self.channel.borrow() {
                Some(channel) => channel.receive(),
                None => return glib::ControlFlow::Break,
            };
            match received {
                Ok(Some(received)) => {
                    let valid = ToMain::decode(&received.bytes)
                        .is_some_and(|message| self.on_message(message, received.handles));
                    if !valid {
                        self.fail(Fault::Protocol);
                        self.close_channel();
                        return glib::ControlFlow::Break;
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                // The worker exited without reading everything. What it sent
                // before that is still there and is read next.
                Err(err) if err.kind() == io::ErrorKind::ConnectionReset => {}
                Ok(None) | Err(_) => {
                    self.close_channel();
                    self.kill_later();
                    return glib::ControlFlow::Break;
                }
            }
        }
        glib::ControlFlow::Continue
    }

    /// Handles a message; false if it breaks the protocol.
    fn on_message(&self, message: ToMain, mut handles: Vec<Handle>) -> bool {
        // Handles only come with the one message that needs them.
        let blob = handles.pop();
        let carries = matches!(
            message,
            ToMain::ClipboardData { .. } | ToMain::ClipboardImage { .. }
        );
        if !handles.is_empty() || blob.is_some() != carries {
            return false;
        }
        match message {
            ToMain::NeedBuffers { width, height } => return self.create_buffers(width, height),
            ToMain::Frame {
                generation,
                index,
                rects,
            } => return self.on_frame(generation, index, &rects),
            ToMain::Status(status) => self.emit(&Event::Status(status)),
            ToMain::Error { text } => self.emit(&Event::Error(text)),
            ToMain::ClipboardOffer { has_text } => self.emit(&Event::ClipboardOffer {
                text: has_text,
                image: false,
            }),
            ToMain::ClipboardKinds { text, image, .. } => {
                self.emit(&Event::ClipboardOffer { text, image });
            }
            ToMain::ClipboardText { .. }
            | ToMain::ClipboardData { .. }
            | ToMain::ClipboardImage { .. } => {
                // Nobody asked: not even read.
                let Some(kind) = self.answered() else {
                    return true;
                };
                match (message, blob, kind) {
                    (ToMain::ClipboardText { text }, _, Kind::Text) => {
                        self.emit(&Event::ClipboardText(text));
                    }
                    (ToMain::ClipboardData { size }, Some(handle), Kind::Text) => {
                        self.read_text(handle, size);
                    }
                    (ToMain::ClipboardImage { width, height }, Some(handle), Kind::Image) => {
                        self.read_image(handle, width, height);
                    }
                    // Not what was asked for: there is nothing, then.
                    (_, _, Kind::Text) => self.emit(&Event::ClipboardText(String::new())),
                    (_, _, Kind::Image) => self.emit(&Event::ClipboardImage(None)),
                }
            }
            ToMain::ClipboardImageRequest => self.emit(&Event::ClipboardImageRequest),
            ToMain::ClipboardFilesRequest => self.emit(&Event::ClipboardFilesRequest),
            ToMain::Decoding { hardware } => self.emit(&Event::Decoding(hardware)),
            ToMain::ClipboardReady => self.emit(&Event::ClipboardReady),
            ToMain::ClipboardRequest => self.emit(&Event::ClipboardRequest),
            ToMain::Certificate {
                host,
                port,
                fingerprint,
                subject,
                issuer,
            } => self.emit(&Event::Certificate(Certificate {
                host,
                port,
                fingerprint,
                subject,
                issuer,
            })),
            ToMain::NeedCredentials { user, domain } => {
                self.emit(&Event::NeedCredentials { user, domain });
            }
            ToMain::LogonFailed => self.emit(&Event::LogonFailed),
            ToMain::Dynamic { on } => self.emit(&Event::Dynamic(on)),
        }
        true
    }

    fn emit(&self, event: &Event) {
        // Not borrowed during the call: the handler may close the session.
        let handler = self.handler.borrow().clone();
        if let Some(handler) = handler {
            handler(event);
        }
    }

    fn create_buffers(&self, width: u32, height: u32) -> bool {
        let now = Instant::now();
        let (start, count) = match self.requests.get() {
            (Some(start), count) if now.duration_since(start) < Duration::from_secs(1) => {
                (start, count + 1)
            }
            _ => (now, 1),
        };
        self.requests.set((Some(start), count));
        let Some(generation) = self.generation.get().checked_add(1) else {
            return false;
        };
        if count > MAX_REQUESTS {
            return false;
        }
        self.generation.set(generation);
        let create = || -> io::Result<(Vec<Handle>, [Arc<Mapping>; 2])> {
            let size = pixels::byte_size(width, height).ok_or(io::ErrorKind::InvalidInput)?;
            let (a, b) = (Handle::create(size)?, Handle::create(size)?);
            let maps = [Arc::new(a.map(size, false)?), Arc::new(b.map(size, false)?)];
            Ok((vec![a, b], maps))
        };
        let Ok((handles, maps)) = create() else {
            self.fail(Fault::Resources);
            return false;
        };
        // The old buffers are dropped after the borrow has ended.
        let old = self.buffers.replace(Some(Buffers {
            generation,
            width,
            height,
            maps,
            lent: [false; 2],
            last: None,
        }));
        drop(old);
        let message = ToWorker::Buffers {
            generation,
            width,
            height,
        };
        // At most one set of handles waits for a slow worker: the newest.
        self.queue.borrow_mut().retain(|(bytes, _)| {
            !matches!(ToWorker::decode(bytes), Some(ToWorker::Buffers { .. }))
        });
        self.send_with(&message, handles);
        true
    }

    fn on_frame(&self, generation: u32, index: u8, rects: &[Rect]) -> bool {
        let texture = {
            let mut slot = self.buffers.borrow_mut();
            let Some(buffers) = &mut *slot else {
                return false;
            };
            if buffers.generation != generation {
                // Sent before the worker saw the new buffers.
                return generation < buffers.generation;
            }
            let i = usize::from(index);
            let valid = rects.iter().all(|r| r.fits(buffers.width, buffers.height));
            if buffers.lent[i] || !valid {
                return false;
            }
            buffers.lent[i] = true;
            let lease = Lease {
                map: buffers.maps[i].clone(),
                session: self.id,
                generation,
                index,
            };
            let int = |v: u32| i32::try_from(v).unwrap_or(0);
            // Dropping `previous`, the builder or the lease inside this block is
            // safe, because a lease only schedules its release.
            let previous = buffers.last.take();
            let mut builder = gdk::MemoryTextureBuilder::new()
                .set_bytes(Some(&glib::Bytes::from_owned(lease)))
                .set_stride(buffers.width as usize * PIXEL)
                .set_width(int(buffers.width))
                .set_height(int(buffers.height))
                .set_format(gdk::MemoryFormat::B8g8r8x8);
            if let Some(last) = &previous {
                let region = cairo::Region::create();
                for r in rects {
                    let r =
                        cairo::RectangleInt::new(int(r.x), int(r.y), int(r.width), int(r.height));
                    // Without the rectangle the region would be incomplete.
                    if region.union_rectangle(&r).is_err() {
                        return false;
                    }
                }
                builder = builder
                    .set_update_texture(Some(last))
                    .set_update_region(Some(&region));
            }
            let texture: gdk::Texture = builder.build().upcast();
            buffers.last = Some(texture.clone());
            texture
        };
        self.emit(&Event::Frame(texture));
        true
    }

    fn release(&self, generation: u32, index: u8) {
        if let Some(buffers) = &mut *self.buffers.borrow_mut() {
            if buffers.generation == generation {
                buffers.lent[usize::from(index)] = false;
            }
        }
        self.send(&ToWorker::Release { generation, index });
    }

    /// Ends the session: no more events, and the worker exits.
    pub fn close(&self) {
        self.handler.take();
        self.send(&ToWorker::Disconnect);
        if let Some(source) = self.readable.take() {
            source.remove();
        }
        self.close_channel();
        self.kill_later();
    }

    fn close_channel(&self) {
        if let Some(source) = self.writable.take() {
            source.remove();
        }
        self.clear_queue();
        self.channel.take();
        // Gives up our references; GTK may still show the last frame.
        self.buffers.take();
    }

    fn kill_later(&self) {
        let id = self.id;
        glib::timeout_add_local_once(GRACE, move || {
            if let Some(this) = find(id) {
                this.fail(Fault::Stuck);
            }
        });
    }

    /// Ends a worker that misbehaves; the first reason counts.
    fn fail(&self, fault: Fault) {
        if self.fault.get().is_none() && !self.worker.exited() {
            self.fault.set(Some(fault));
        }
        self.kill();
    }

    fn kill(&self) {
        self.worker.kill();
    }

    fn on_exit(&self, ending: Ending) {
        if let Some(source) = self.readable.take() {
            source.remove();
        }
        // Messages sent right before the end, such as the error text.
        for _ in 0..MAX_DRAIN / BATCH {
            let more = match &*self.channel.borrow() {
                Some(channel) => channel.has_input(),
                None => false,
            };
            if !more || self.on_readable().is_break() {
                break;
            }
        }
        self.close_channel();
        SESSIONS.with_borrow_mut(|all| all.remove(&self.id));
        if let Some(handler) = self.handler.take() {
            handler(&Event::Ended {
                ending,
                fault: self.fault.get(),
            });
        }
    }
}

// The session's child watch reaps the processes.
#[cfg(test)]
#[expect(clippy::zombie_processes)]
mod tests {
    use super::*;

    /// A session whose worker is played by the test. The process behind it
    /// only exists to be killed and reaped.
    struct Fake {
        session: Rc<Session>,
        worker: Option<Channel>,
        events: Rc<RefCell<Vec<String>>>,
        textures: Rc<RefCell<Vec<gdk::Texture>>>,
    }

    impl Fake {
        fn new() -> Self {
            gtk::init().expect("display");
            let (ours, theirs) = Channel::pair().expect("pair");
            let child = Command::new("sleep").arg("60").spawn().expect("child");
            let events: Rc<RefCell<Vec<String>>> = Rc::default();
            let textures: Rc<RefCell<Vec<gdk::Texture>>> = Rc::default();
            let (log, kept) = (events.clone(), textures.clone());
            let process = Worker::from_child(&child).expect("pid");
            let session = Session::attach(ours, process, move |event| {
                log.borrow_mut().push(match event {
                    Event::Frame(texture) => {
                        kept.borrow_mut().push(texture.clone());
                        "frame".to_owned()
                    }
                    Event::Error(text) => format!("error {text}"),
                    Event::ClipboardText(text) => format!("text {text}"),
                    Event::ClipboardImage(png) => {
                        format!("picture {:?}", png.as_ref().map(|p| p[..4].to_vec()))
                    }
                    Event::Ended { ending, fault } => {
                        format!("ended {:?} {fault:?}", ending.signal())
                    }
                    _ => "other".to_owned(),
                });
            });
            Self {
                session,
                worker: Some(theirs),
                events,
                textures,
            }
        }

        fn say(&self, message: &ToMain) {
            self.say_bytes(&message.encode());
        }

        fn say_bytes(&self, bytes: &[u8]) {
            let worker = self.worker.as_ref().expect("open");
            let _ = worker.send(bytes, &[]);
        }

        fn say_with(&self, message: &ToMain, handle: Handle) {
            let worker = self.worker.as_ref().expect("open");
            let _ = worker.send(&message.encode(), &[handle]);
        }

        fn last(&self) -> Option<String> {
            self.run();
            self.events.borrow().last().cloned()
        }

        fn frame(&self, generation: u32, index: u8, rects: Vec<Rect>) {
            self.say(&ToMain::Frame {
                generation,
                index,
                rects,
            });
        }

        /// What the main process sent, without the size of the pipeline.
        fn heard(&self) -> Vec<ToWorker> {
            let worker = self.worker.as_ref().expect("open");
            let mut out = Vec::new();
            while let Ok(Some(message)) = worker.receive() {
                out.extend(ToWorker::decode(&message.bytes));
            }
            out
        }

        fn run(&self) {
            let end = Instant::now() + Duration::from_millis(150);
            while Instant::now() < end {
                glib::MainContext::default().iteration(false);
                std::thread::sleep(Duration::from_millis(1));
            }
        }

        fn buffers(&self) {
            self.say(&ToMain::NeedBuffers {
                width: 64,
                height: 64,
            });
            self.run();
        }

        fn ended(&self) -> Option<String> {
            self.run();
            let events = self.events.borrow();
            events.iter().find(|e| e.starts_with("ended")).cloned()
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            self.session.kill();
        }
    }

    const WHOLE: Rect = Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 64,
    };

    #[test]
    #[ignore = "needs a display"]
    fn release_comes_after_the_last_user() {
        let fake = Fake::new();
        fake.buffers();
        assert!(matches!(
            fake.heard()[..],
            [ToWorker::Buffers { generation: 1, .. }]
        ));
        fake.frame(1, 0, vec![WHOLE]);
        fake.run();
        fake.frame(1, 1, vec![WHOLE]);
        fake.run();
        // The test still holds both textures, so nothing is released.
        assert_eq!(fake.heard(), []);
        fake.textures.borrow_mut().remove(0);
        fake.run();
        let release = ToWorker::Release {
            generation: 1,
            index: 0,
        };
        assert_eq!(fake.heard(), [release]);
        fake.frame(1, 0, vec![WHOLE]);
        assert_eq!(fake.ended(), None);
        assert_eq!(fake.textures.borrow().len(), 2);
        fake.session.close();
    }

    #[test]
    #[ignore = "needs a display"]
    fn violations_end_the_worker() {
        let outside = Rect { x: 1, ..WHOLE };
        let cases: [&dyn Fn(&Fake); 5] = [
            // A frame in a buffer that is still lent.
            &|f| {
                f.frame(1, 0, vec![WHOLE]);
                f.frame(1, 0, vec![WHOLE]);
            },
            &|f| f.frame(1, 0, vec![outside]),
            // A generation that does not exist yet.
            &|f| f.frame(2, 0, vec![WHOLE]),
            &|f| f.say_bytes(b"\xff"),
            // Endless requests for buffers.
            &|f| {
                for _ in 0..100 {
                    f.say(&ToMain::NeedBuffers {
                        width: 64,
                        height: 64,
                    });
                }
            },
        ];
        for case in cases {
            let fake = Fake::new();
            fake.buffers();
            case(&fake);
            let ended = fake.ended().expect("ended");
            assert_eq!(ended, "ended Some(9) Some(Protocol)");
        }
    }

    /// Only the newest buffers wait for a worker that does not read.
    #[test]
    #[ignore = "needs a display"]
    fn requests_in_quick_succession_are_not_a_violation() {
        let fake = Fake::new();
        // Fill the socket, so that everything else queues up.
        for x in 0..3000 {
            fake.session.send(&ToWorker::MouseMove { x, y: 0 });
        }
        for width in 100..140 {
            fake.say(&ToMain::NeedBuffers { width, height: 64 });
        }
        assert_eq!(fake.ended(), None);
        let waiting = |fake: &Fake| {
            let queue = fake.session.queue.borrow();
            queue
                .iter()
                .filter(|(_, handles)| !handles.is_empty())
                .count()
        };
        assert_eq!(waiting(&fake), 1);
        let mut widths = Vec::new();
        for _ in 0..20 {
            for message in fake.heard() {
                if let ToWorker::Buffers { width, .. } = message {
                    widths.push(width);
                }
            }
            fake.run();
        }
        assert_eq!(widths, [139]);
        fake.session.close();
    }

    /// The worker keeps only the newest answer, so one request goes out at a
    /// time, and an answer is only taken for what was asked.
    #[test]
    #[ignore = "needs a display"]
    fn clipboard_requests_go_out_one_at_a_time() {
        let fake = Fake::new();
        let picture = |width, height, bytes: usize| {
            let handle = Handle::write_blob(&vec![7; bytes]).expect("blob");
            fake.say_with(&ToMain::ClipboardImage { width, height }, handle);
        };
        fake.session.request_text();
        fake.session.request_image();
        fake.session.request_image();
        fake.session.request_text();
        fake.run();
        assert_eq!(fake.heard(), [ToWorker::ClipboardRequest]);
        // A picture where text was asked for is no text.
        picture(2, 2, 16);
        assert_eq!(fake.last().as_deref(), Some("text "));
        assert_eq!(fake.heard(), [ToWorker::ClipboardImageRequest]);
        // Now it is the answer, and it arrives as a PNG.
        picture(2, 2, 16);
        let png = "picture Some([137, 80, 78, 71])";
        assert_eq!(fake.last().as_deref(), Some(png));
        assert_eq!(fake.heard(), []);
        // Nobody asked: not even read.
        let count = fake.events.borrow().len();
        picture(2, 2, 16);
        let text = "x".to_owned();
        fake.say(&ToMain::ClipboardText { text });
        fake.run();
        assert_eq!(fake.events.borrow().len(), count);
        // Less memory than the size says, and text where a picture was asked for.
        fake.session.request_image();
        picture(3, 3, 16);
        assert_eq!(fake.last().as_deref(), Some("picture None"));
        fake.session.request_image();
        let text = "x".to_owned();
        fake.say(&ToMain::ClipboardText { text });
        assert_eq!(fake.last().as_deref(), Some("picture None"));
        assert_eq!(fake.events.borrow().len(), count + 2);
        assert_eq!(fake.ended(), None);
        // A picture without its memory breaks the protocol.
        fake.session.request_image();
        fake.say(&ToMain::ClipboardImage {
            width: 2,
            height: 2,
        });
        assert!(fake.ended().is_some());
    }

    #[test]
    #[ignore = "needs a display"]
    fn old_generations_are_ignored() {
        let fake = Fake::new();
        fake.buffers();
        fake.buffers();
        fake.frame(1, 0, vec![WHOLE]);
        fake.frame(1, 0, vec![WHOLE]);
        assert_eq!(fake.ended(), None);
        assert!(fake.textures.borrow().is_empty());
        fake.session.close();
    }

    /// Buffers must be replaceable while nobody but the session holds frames.
    #[test]
    #[ignore = "needs a display"]
    fn dropping_the_last_frame_inside_the_session_is_safe() {
        let fake = Fake::new();
        for generation in 1..20 {
            fake.buffers();
            for index in [0, 1] {
                fake.frame(generation, index, vec![WHOLE]);
                fake.run();
                fake.textures.borrow_mut().clear();
            }
        }
        assert_eq!(fake.ended(), None);
        fake.session.close();
    }

    #[test]
    #[ignore = "needs a display"]
    fn the_error_text_survives_an_early_exit() {
        let mut fake = Fake::new();
        fake.session.send(&ToWorker::ClipboardRequest);
        let text = "reason".to_owned();
        fake.say(&ToMain::Error { text });
        // Unread input in the worker makes the first read fail with ECONNRESET.
        fake.worker = None;
        fake.run();
        assert_eq!(
            fake.events.borrow().first().map(String::as_str),
            Some("error reason")
        );
    }

    #[test]
    #[ignore = "needs a display"]
    fn a_handler_may_close_the_session() {
        gtk::init().expect("display");
        let (ours, theirs) = Channel::pair().expect("pair");
        let child = Command::new("sleep").arg("60").spawn().expect("child");
        let slot: Rc<RefCell<Option<Rc<Session>>>> = Rc::default();
        let inner = slot.clone();
        let count = Rc::new(Cell::new(0));
        let counter = count.clone();
        let process = Worker::from_child(&child).expect("pid");
        let session = Session::attach(ours, process, move |_| {
            counter.set(counter.get() + 1);
            let session = inner.borrow().clone();
            session.expect("session").close();
        });
        *slot.borrow_mut() = Some(session);
        for _ in 0..3 {
            let message = ToMain::Status(Status::Connected).encode();
            theirs.send(&message, &[]).expect("send");
        }
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end {
            glib::MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(count.get(), 1);
    }

    /// Redraw and timers must go on while a worker floods the channel.
    #[test]
    #[ignore = "needs a display"]
    fn a_flood_does_not_starve_the_main_loop() {
        let fake = Fake::new();
        let ticks = Rc::new(Cell::new(0));
        let counter = ticks.clone();
        // GTK redraws at this priority.
        let redraw = glib::Priority::from(120);
        glib::timeout_add_local_full(Duration::from_millis(10), redraw, move || {
            counter.set(counter.get() + 1);
            glib::ControlFlow::Continue
        });
        let end = Instant::now() + Duration::from_millis(500);
        while Instant::now() < end {
            for _ in 0..50 {
                fake.say(&ToMain::Status(Status::Connected));
            }
            glib::MainContext::default().iteration(false);
        }
        assert!(ticks.get() > 20, "only {} ticks", ticks.get());
        fake.session.close();
    }
}

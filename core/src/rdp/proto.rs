// SPDX-License-Identifier: GPL-3.0-or-later
//! Messages between the main process and an RDP worker. One message is one
//! SOCK_SEQPACKET datagram: a type byte followed by little-endian fields. Every
//! decoder rejects short, long or out-of-range input instead of panicking.

use super::secret::Secret;

/// Upper bound for one datagram, well below the default socket buffer.
pub const MAX_MESSAGE: usize = 64 * 1024;
/// Text in a single message (clipboard data beyond this goes through a memfd).
pub const MAX_TEXT: usize = 32 * 1024;
/// Names, passwords and certificate fields. A password must never be cut, so
/// the dialog limits the input to this.
pub const MAX_SHORT: usize = 511;
pub const MAX_RECTS: usize = 64;
pub const MAX_SIZE: u32 = 8192;
pub const MIN_SIZE: u32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// Whether the rectangle is non-empty and inside a `width` x `height` image.
    pub fn fits(&self, width: u32, height: u32) -> bool {
        self.width > 0
            && self.height > 0
            && self.x.checked_add(self.width).is_some_and(|r| r <= width)
            && self.y.checked_add(self.height).is_some_and(|b| b <= height)
    }

    /// Smallest rectangle containing both.
    pub fn union(&self, other: &Rect) -> Rect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Rect {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }
}

/// Mouse buttons as the protocol numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

impl Button {
    pub fn code(self) -> u8 {
        match self {
            Self::Left => 1,
            Self::Right => 2,
            Self::Middle => 3,
            Self::Back => 4,
            Self::Forward => 5,
        }
    }

    fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            1 => Self::Left,
            2 => Self::Right,
            3 => Self::Middle,
            4 => Self::Back,
            5 => Self::Forward,
            _ => return None,
        })
    }
}

/// What a profile allows the clipboard to do, the strictest first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClipMode {
    Off,
    /// The server's text can be pasted here, but the server gets none of ours.
    FromServer,
    #[default]
    Both,
}

impl ClipMode {
    /// LOTSE_CLIP_MODE_* of the shim.
    pub fn code(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::FromServer => 1,
            Self::Both => 2,
        }
    }

    fn from_code(code: u32) -> Option<Self> {
        [Self::Off, Self::FromServer, Self::Both]
            .into_iter()
            .find(|mode| mode.code() == code)
    }

    /// The value in a profile.
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::FromServer => "from-server",
            Self::Both => "both",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Off, Self::FromServer, Self::Both]
            .into_iter()
            .find(|mode| mode.name() == name)
    }
}

/// How a profile wants the image decoded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Decode {
    /// With the graphics hardware where that works, else without.
    #[default]
    Auto,
    Gpu,
    Cpu,
}

impl Decode {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Gpu, Self::Cpu];

    /// LOTSE_DECODE_* of the shim.
    pub fn code(self) -> u32 {
        match self {
            Self::Auto => 0,
            Self::Gpu => 1,
            Self::Cpu => 2,
        }
    }

    fn from_code(code: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|decode| decode.code() == code)
    }

    /// The value in a profile.
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Gpu => "gpu",
            Self::Cpu => "cpu",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|decode| decode.name() == name)
    }
}

/// Main process to worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToWorker {
    /// Show the animated test pattern instead of connecting.
    StartTest {
        width: u32,
        height: u32,
    },
    /// Two pixel buffers, passed as two file descriptors with this message.
    Buffers {
        generation: u32,
        width: u32,
        height: u32,
    },
    /// Nobody reads this buffer any more.
    Release {
        generation: u32,
        index: u8,
    },
    /// The view has this size now.
    Resize {
        width: u32,
        height: u32,
        /// Desktop scale in per cent.
        scale: u32,
    },
    /// Hardware keycode as in X11/XKB (evdev + 8).
    Key {
        keycode: u32,
        pressed: bool,
    },
    MouseMove {
        x: u32,
        y: u32,
    },
    MouseButton {
        button: Button,
        pressed: bool,
        x: u32,
        y: u32,
    },
    /// Wheel movement in units of 1/120 notch.
    Wheel {
        dx: i16,
        dy: i16,
        x: u32,
        y: u32,
    },
    /// The local clipboard changed; `has_text` says whether it holds text.
    ClipboardOffer {
        has_text: bool,
    },
    /// Answer to `ToMain::ClipboardRequest`.
    ClipboardText {
        text: String,
    },
    /// The same for longer text: UTF-8 in a memfd that is passed along.
    ClipboardData {
        size: u32,
    },
    /// The local side wants the remote clipboard text.
    ClipboardRequest,
    /// The local clipboard changed; says what it holds that can be passed on.
    ClipboardKinds {
        text: bool,
        image: bool,
        /// Local files, which the server can paste (GitHub issue 50).
        files: bool,
    },
    /// Answer to `ToMain::ClipboardFilesRequest`: the files as a
    /// text/uri-list in a memfd that is passed along; size 0 and no memfd
    /// for none. The server reads the files until the next one of these,
    /// which is sent unasked with size 0 when the local clipboard changes.
    ClipboardFiles {
        size: u32,
    },
    /// The local side wants the remote clipboard picture.
    ClipboardImageRequest,
    /// Answer to `ToMain::ClipboardImageRequest`: a picture as the protocol
    /// has it, in a memfd that is passed along.
    ClipboardImage {
        size: u32,
    },
    Disconnect,
    Connect {
        host: String,
        port: u16,
        user: String,
        domain: String,
        width: u32,
        height: u32,
        scale: u32,
        layout: u32,
        clipboard: ClipMode,
        decode: Decode,
    },
    /// Answer to `ToMain::Certificate`.
    CertificateAnswer {
        accept: bool,
    },
    /// Answers to `ToMain::NeedCredentials`.
    Credentials {
        user: String,
        domain: String,
        password: Secret,
    },
    NoCredentials,
    /// State of the lock keys when the view gets the focus.
    Locks {
        scroll: bool,
        num: bool,
        caps: bool,
    },
    /// Connects to a VNC server instead; the password comes as `Credentials`.
    ConnectVnc {
        host: String,
        port: u16,
        width: u32,
        height: u32,
    },
    /// A key as X11 names it (keysym), which VNC sends instead of keycodes.
    KeySym {
        keysym: u32,
        pressed: bool,
    },
    /// The next `Connect` goes to the local end of an SSH gateway: the
    /// certificate is that of `name` and `port`, and the server may not send
    /// the client to another host, which would bypass the gateway.
    Through {
        name: String,
        port: u16,
    },
    /// Text typed as Unicode characters, whatever the keyboard layout of
    /// the server (GitHub issue 45).
    Type {
        text: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Connecting,
    Connected,
    Disconnected,
}

/// Worker to main process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToMain {
    /// The image has a new size; the main process answers with `Buffers`.
    NeedBuffers {
        width: u32,
        height: u32,
    },
    /// A buffer holds a complete frame; `rects` changed since the last frame.
    Frame {
        generation: u32,
        index: u8,
        rects: Vec<Rect>,
    },
    Status(Status),
    Error {
        text: String,
    },
    ClipboardOffer {
        has_text: bool,
    },
    ClipboardText {
        text: String,
    },
    /// The same for longer text: UTF-8 in a memfd that is passed along.
    ClipboardData {
        size: u32,
    },
    /// The clipboard channel works.
    ClipboardReady,
    ClipboardRequest,
    /// What the server's clipboard holds that can be passed on.
    ClipboardKinds {
        text: bool,
        image: bool,
    },
    /// The server wants our picture.
    ClipboardImageRequest,
    /// The server pastes our files.
    ClipboardFilesRequest,
    /// The server's picture: B, G, R, 255 for every pixel, row by row, in a
    /// memfd that is passed along.
    ClipboardImage {
        width: u32,
        height: u32,
    },
    /// Whether the image is decoded with the graphics hardware.
    Decoding {
        hardware: bool,
    },
    /// Asks whether to trust the server's certificate.
    Certificate {
        host: String,
        port: u16,
        fingerprint: String,
        subject: String,
        issuer: String,
    },
    NeedCredentials {
        user: String,
        domain: String,
    },
    /// The server refused the credentials; an error text follows.
    LogonFailed,
    /// Whether the server lets us change the desktop size.
    Dynamic {
        on: bool,
    },
}

#[derive(Default)]
pub struct Writer(Vec<u8>);

impl Writer {
    fn new(kind: u8) -> Self {
        Self(vec![kind])
    }
    pub fn u8(mut self, v: u8) -> Self {
        self.0.push(v);
        self
    }
    fn u16(mut self, v: u16) -> Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    pub fn bool(self, v: bool) -> Self {
        self.u8(u8::from(v))
    }
    pub fn u32(mut self, v: u32) -> Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn i16(mut self, v: i16) -> Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    /// Room for everything, so that a secret is not left behind by growing.
    fn with_capacity(kind: u8, capacity: usize) -> Self {
        let mut bytes = Vec::with_capacity(capacity);
        bytes.push(kind);
        Self(bytes)
    }
    /// A name or the like, of at most `MAX_SHORT` bytes.
    fn short(self, text: &str) -> Self {
        self.cut(text, MAX_SHORT)
    }
    /// Longer text is cut at a character boundary.
    pub fn text(self, text: &str) -> Self {
        self.cut(text, MAX_TEXT)
    }
    fn cut(self, text: &str, max: usize) -> Self {
        let mut end = text.len().min(max);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let mut this = self.u32(u32::try_from(end).unwrap_or(0));
        this.0.extend(&text.as_bytes()[..end]);
        this
    }
}

pub struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    pub fn bool(&mut self) -> Option<bool> {
        match self.u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn i16(&mut self) -> Option<i16> {
        Some(i16::from_le_bytes(self.take(2)?.try_into().ok()?))
    }
    fn short(&mut self) -> Option<String> {
        self.limited(MAX_SHORT)
    }
    pub fn text(&mut self) -> Option<String> {
        self.limited(MAX_TEXT)
    }
    fn limited(&mut self, max: usize) -> Option<String> {
        let len = usize::try_from(self.u32()?).ok()?;
        if len > max {
            return None;
        }
        String::from_utf8(self.take(len)?.to_vec()).ok()
    }
    /// An image size within the supported range.
    fn size(&mut self) -> Option<(u32, u32)> {
        let (width, height) = (self.u32()?, self.u32()?);
        let range = MIN_SIZE..=MAX_SIZE;
        (range.contains(&width) && range.contains(&height)).then_some((width, height))
    }
}

fn decode<T>(bytes: &[u8], parse: impl FnOnce(u8, &mut Reader) -> Option<T>) -> Option<T> {
    let mut reader = Reader(bytes);
    let kind = reader.u8()?;
    let message = parse(kind, &mut reader)?;
    reader.0.is_empty().then_some(message)
}

impl ToWorker {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::StartTest { width, height } => Writer::new(1).u32(*width).u32(*height),
            Self::Buffers {
                generation,
                width,
                height,
            } => Writer::new(2).u32(*generation).u32(*width).u32(*height),
            Self::Release { generation, index } => Writer::new(3).u32(*generation).u8(*index),
            Self::Resize {
                width,
                height,
                scale,
            } => Writer::new(4).u32(*width).u32(*height).u32(*scale),
            Self::Key { keycode, pressed } => Writer::new(5).u32(*keycode).bool(*pressed),
            Self::MouseMove { x, y } => Writer::new(6).u32(*x).u32(*y),
            Self::MouseButton {
                button,
                pressed,
                x,
                y,
            } => Writer::new(7)
                .u8(button.code())
                .bool(*pressed)
                .u32(*x)
                .u32(*y),
            Self::Wheel { dx, dy, x, y } => Writer::new(8).i16(*dx).i16(*dy).u32(*x).u32(*y),
            Self::ClipboardOffer { has_text } => Writer::new(9).bool(*has_text),
            Self::ClipboardText { text } => Writer::new(10).text(text),
            Self::ClipboardRequest => Writer::new(11),
            Self::Disconnect => Writer::new(12),
            Self::Connect {
                host,
                port,
                user,
                domain,
                width,
                height,
                scale,
                layout,
                clipboard,
                decode,
            } => Writer::new(13)
                .short(host)
                .u16(*port)
                .short(user)
                .short(domain)
                .u32(*width)
                .u32(*height)
                .u32(*scale)
                .u32(*layout)
                .u32(clipboard.code())
                .u32(decode.code()),
            Self::CertificateAnswer { accept } => Writer::new(14).bool(*accept),
            Self::Credentials {
                user,
                domain,
                password,
            } => Writer::with_capacity(15, 4096)
                .short(user)
                .short(domain)
                .short(password.expose()),
            Self::NoCredentials => Writer::new(16),
            Self::ClipboardData { size } => Writer::new(18).u32(*size),
            Self::ClipboardKinds { text, image, files } => {
                Writer::new(19).bool(*text).bool(*image).bool(*files)
            }
            Self::ClipboardImageRequest => Writer::new(20),
            Self::ClipboardImage { size } => Writer::new(21).u32(*size),
            Self::ClipboardFiles { size } => Writer::new(26).u32(*size),
            Self::Locks { scroll, num, caps } => {
                Writer::new(17).bool(*scroll).bool(*num).bool(*caps)
            }
            Self::ConnectVnc {
                host,
                port,
                width,
                height,
            } => Writer::new(22)
                .short(host)
                .u16(*port)
                .u32(*width)
                .u32(*height),
            Self::KeySym { keysym, pressed } => Writer::new(23).u32(*keysym).bool(*pressed),
            Self::Through { name, port } => Writer::new(24).short(name).u16(*port),
            Self::Type { text } => Writer::new(25).short(text),
        }
        .0
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        decode(bytes, |kind, r| {
            Some(match kind {
                1 => {
                    let (width, height) = r.size()?;
                    Self::StartTest { width, height }
                }
                2 => {
                    let generation = r.u32()?;
                    let (width, height) = r.size()?;
                    Self::Buffers {
                        generation,
                        width,
                        height,
                    }
                }
                3 => Self::Release {
                    generation: r.u32()?,
                    index: r.u8().filter(|i| *i < 2)?,
                },
                4 => {
                    let (width, height) = r.size()?;
                    Self::Resize {
                        width,
                        height,
                        scale: r.u32()?,
                    }
                }
                5 => Self::Key {
                    keycode: r.u32()?,
                    pressed: r.bool()?,
                },
                6 => Self::MouseMove {
                    x: r.u32()?,
                    y: r.u32()?,
                },
                7 => Self::MouseButton {
                    button: Button::from_code(r.u8()?)?,
                    pressed: r.bool()?,
                    x: r.u32()?,
                    y: r.u32()?,
                },
                8 => Self::Wheel {
                    dx: r.i16()?,
                    dy: r.i16()?,
                    x: r.u32()?,
                    y: r.u32()?,
                },
                9 => Self::ClipboardOffer {
                    has_text: r.bool()?,
                },
                10 => Self::ClipboardText { text: r.text()? },
                11 => Self::ClipboardRequest,
                12 => Self::Disconnect,
                13 => {
                    let (host, port) = (r.short()?, r.u16()?);
                    let (user, domain) = (r.short()?, r.short()?);
                    let (width, height) = r.size()?;
                    Self::Connect {
                        host,
                        port,
                        user,
                        domain,
                        width,
                        height,
                        scale: r.u32()?,
                        layout: r.u32()?,
                        clipboard: ClipMode::from_code(r.u32()?)?,
                        decode: Decode::from_code(r.u32()?)?,
                    }
                }
                14 => Self::CertificateAnswer { accept: r.bool()? },
                15 => Self::Credentials {
                    user: r.short()?,
                    domain: r.short()?,
                    password: Secret::new(r.short()?),
                },
                16 => Self::NoCredentials,
                18 => Self::ClipboardData { size: r.u32()? },
                19 => Self::ClipboardKinds {
                    text: r.bool()?,
                    image: r.bool()?,
                    files: r.bool()?,
                },
                20 => Self::ClipboardImageRequest,
                21 => Self::ClipboardImage { size: r.u32()? },
                26 => Self::ClipboardFiles { size: r.u32()? },
                17 => Self::Locks {
                    scroll: r.bool()?,
                    num: r.bool()?,
                    caps: r.bool()?,
                },
                22 => {
                    let (host, port) = (r.short()?, r.u16()?);
                    let (width, height) = r.size()?;
                    Self::ConnectVnc {
                        host,
                        port,
                        width,
                        height,
                    }
                }
                23 => Self::KeySym {
                    keysym: r.u32()?,
                    pressed: r.bool()?,
                },
                24 => Self::Through {
                    name: r.short()?,
                    port: r.u16()?,
                },
                25 => Self::Type { text: r.short()? },
                _ => return None,
            })
        })
    }
}

impl ToMain {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::NeedBuffers { width, height } => Writer::new(1).u32(*width).u32(*height),
            Self::Frame {
                generation,
                index,
                rects,
            } => {
                let mut w = Writer::new(2)
                    .u32(*generation)
                    .u8(*index)
                    .u8(u8::try_from(rects.len().min(MAX_RECTS)).unwrap_or(0));
                for r in rects.iter().take(MAX_RECTS) {
                    w = w.u32(r.x).u32(r.y).u32(r.width).u32(r.height);
                }
                w
            }
            Self::Status(status) => Writer::new(3).u8(match status {
                Status::Connecting => 0,
                Status::Connected => 1,
                Status::Disconnected => 2,
            }),
            Self::Error { text } => Writer::new(4).text(text),
            Self::ClipboardOffer { has_text } => Writer::new(5).bool(*has_text),
            Self::ClipboardText { text } => Writer::new(6).text(text),
            Self::ClipboardRequest => Writer::new(7),
            Self::Certificate {
                host,
                port,
                fingerprint,
                subject,
                issuer,
            } => Writer::new(8)
                .short(host)
                .u16(*port)
                .short(fingerprint)
                .short(subject)
                .short(issuer),
            Self::NeedCredentials { user, domain } => Writer::new(9).short(user).short(domain),
            Self::LogonFailed => Writer::new(10),
            Self::ClipboardData { size } => Writer::new(12).u32(*size),
            Self::ClipboardReady => Writer::new(13),
            Self::ClipboardKinds { text, image } => Writer::new(14).bool(*text).bool(*image),
            Self::ClipboardImageRequest => Writer::new(15),
            Self::ClipboardImage { width, height } => Writer::new(16).u32(*width).u32(*height),
            Self::ClipboardFilesRequest => Writer::new(18),
            Self::Decoding { hardware } => Writer::new(17).bool(*hardware),
            Self::Dynamic { on } => Writer::new(11).bool(*on),
        }
        .0
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        decode(bytes, |kind, r| {
            Some(match kind {
                1 => {
                    let (width, height) = r.size()?;
                    Self::NeedBuffers { width, height }
                }
                2 => {
                    let generation = r.u32()?;
                    let index = r.u8().filter(|i| *i < 2)?;
                    let count = usize::from(r.u8()?);
                    if count > MAX_RECTS {
                        return None;
                    }
                    let mut rects = Vec::with_capacity(count);
                    for _ in 0..count {
                        rects.push(Rect {
                            x: r.u32()?,
                            y: r.u32()?,
                            width: r.u32()?,
                            height: r.u32()?,
                        });
                    }
                    Self::Frame {
                        generation,
                        index,
                        rects,
                    }
                }
                3 => Self::Status(match r.u8()? {
                    0 => Status::Connecting,
                    1 => Status::Connected,
                    2 => Status::Disconnected,
                    _ => return None,
                }),
                4 => Self::Error { text: r.text()? },
                5 => Self::ClipboardOffer {
                    has_text: r.bool()?,
                },
                6 => Self::ClipboardText { text: r.text()? },
                7 => Self::ClipboardRequest,
                8 => Self::Certificate {
                    host: r.short()?,
                    port: r.u16()?,
                    fingerprint: r.short()?,
                    subject: r.short()?,
                    issuer: r.short()?,
                },
                9 => Self::NeedCredentials {
                    user: r.short()?,
                    domain: r.short()?,
                },
                10 => Self::LogonFailed,
                12 => Self::ClipboardData { size: r.u32()? },
                13 => Self::ClipboardReady,
                14 => Self::ClipboardKinds {
                    text: r.bool()?,
                    image: r.bool()?,
                },
                15 => Self::ClipboardImageRequest,
                18 => Self::ClipboardFilesRequest,
                16 => {
                    let (width, height) = (r.u32()?, r.u32()?);
                    super::dib::image_size(width, height)?;
                    Self::ClipboardImage { width, height }
                }
                17 => Self::Decoding {
                    hardware: r.bool()?,
                },
                11 => Self::Dynamic { on: r.bool()? },
                _ => return None,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worker_messages() -> Vec<ToWorker> {
        vec![
            ToWorker::StartTest {
                width: 640,
                height: 480,
            },
            ToWorker::Buffers {
                generation: 7,
                width: 64,
                height: 8192,
            },
            ToWorker::Release {
                generation: 7,
                index: 1,
            },
            ToWorker::Resize {
                width: 800,
                height: 600,
                scale: 125,
            },
            ToWorker::Key {
                keycode: 38,
                pressed: true,
            },
            ToWorker::MouseMove { x: 1, y: 2 },
            ToWorker::MouseButton {
                button: Button::Forward,
                pressed: false,
                x: 3,
                y: 4,
            },
            ToWorker::Wheel {
                dx: -120,
                dy: 240,
                x: 5,
                y: 6,
            },
            ToWorker::ClipboardOffer { has_text: true },
            ToWorker::ClipboardText {
                text: "äöü\0".into(),
            },
            ToWorker::ClipboardRequest,
            ToWorker::Disconnect,
            ToWorker::Connect {
                host: "h".into(),
                port: 3389,
                user: "u".into(),
                domain: String::new(),
                width: 64,
                height: 65,
                scale: 100,
                layout: 0x407,
                clipboard: ClipMode::FromServer,
                decode: Decode::Gpu,
            },
            ToWorker::ClipboardKinds {
                text: false,
                image: true,
                files: true,
            },
            ToWorker::ClipboardImageRequest,
            ToWorker::ClipboardImage { size: 56 },
            ToWorker::ClipboardFiles { size: 0 },
            ToWorker::CertificateAnswer { accept: true },
            ToWorker::Credentials {
                user: "u".into(),
                domain: "d".into(),
                password: Secret::new("ä".into()),
            },
            ToWorker::NoCredentials,
            ToWorker::ClipboardData { size: 5 },
            ToWorker::Locks {
                scroll: false,
                num: true,
                caps: false,
            },
            ToWorker::ConnectVnc {
                host: "v".into(),
                port: 5900,
                width: 640,
                height: 480,
            },
            ToWorker::KeySym {
                keysym: 0xff0d,
                pressed: true,
            },
            ToWorker::Through {
                name: "desk.example.org".into(),
                port: 3389,
            },
            ToWorker::Type {
                text: "logoff ä€😀".into(),
            },
        ]
    }

    fn main_messages() -> Vec<ToMain> {
        let rect = Rect {
            x: 1,
            y: 2,
            width: 3,
            height: 4,
        };
        vec![
            ToMain::NeedBuffers {
                width: 1024,
                height: 768,
            },
            ToMain::Frame {
                generation: 1,
                index: 0,
                rects: vec![rect; MAX_RECTS],
            },
            ToMain::Status(Status::Connected),
            ToMain::Error { text: "x".into() },
            ToMain::ClipboardOffer { has_text: false },
            ToMain::ClipboardText { text: "y".into() },
            ToMain::ClipboardRequest,
            ToMain::Certificate {
                host: "h".into(),
                port: 1,
                fingerprint: "f".into(),
                subject: "s".into(),
                issuer: String::new(),
            },
            ToMain::NeedCredentials {
                user: "u".into(),
                domain: "d".into(),
            },
            ToMain::LogonFailed,
            ToMain::ClipboardData { size: 5 },
            ToMain::ClipboardReady,
            ToMain::Dynamic { on: true },
            ToMain::ClipboardKinds {
                text: true,
                image: false,
            },
            ToMain::ClipboardImageRequest,
            ToMain::ClipboardFilesRequest,
            ToMain::ClipboardImage {
                width: 4096,
                height: 1,
            },
            ToMain::Decoding { hardware: true },
        ]
    }

    #[test]
    fn round_trip() {
        for m in worker_messages() {
            assert_eq!(ToWorker::decode(&m.encode()), Some(m));
        }
        for m in main_messages() {
            assert!(m.encode().len() <= MAX_MESSAGE);
            assert_eq!(ToMain::decode(&m.encode()), Some(m));
        }
    }

    #[test]
    fn malformed_input_is_rejected() {
        for bytes in worker_messages().iter().map(ToWorker::encode) {
            for end in 0..bytes.len() {
                assert_eq!(ToWorker::decode(&bytes[..end]), None);
            }
            assert_eq!(ToWorker::decode(&[&bytes[..], &[0]].concat()), None);
        }
        for bytes in main_messages().iter().map(ToMain::encode) {
            for end in 0..bytes.len() {
                assert_eq!(ToMain::decode(&bytes[..end]), None);
            }
            assert_eq!(ToMain::decode(&[&bytes[..], &[0]].concat()), None);
        }
        // Sizes outside the supported range, a bad index, invalid UTF-8.
        for (w, h) in [(0, 100), (100, 63), (8193, 100), (u32::MAX, u32::MAX)] {
            let bytes = Writer::new(1).u32(w).u32(h).0;
            assert_eq!(ToMain::decode(&bytes), None);
        }
        assert_eq!(ToMain::decode(&Writer::new(2).u32(1).u8(2).u8(0).0), None);
        assert_eq!(ToMain::decode(&[4, 1, 0, 0, 0, 0xff]), None);
        // Pictures that are empty or larger than what is passed on.
        for (w, h) in [(0, 1), (1, 0), (16385, 1), (16384, 16384)] {
            let bytes = Writer::new(16).u32(w).u32(h).0;
            assert_eq!(ToMain::decode(&bytes), None, "{w} {h}");
        }
        // A way of decoding that does not exist.
        let connect = worker_messages().into_iter().find_map(|m| match m {
            ToWorker::Connect { .. } => Some(m.encode()),
            _ => None,
        });
        let mut connect = connect.expect("connect");
        let last = connect.len() - 4;
        connect[last] = 3;
        assert_eq!(ToWorker::decode(&connect), None);
    }

    /// Arbitrary bytes must never panic.
    #[test]
    fn random_input_never_panics() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        for _ in 0..100_000 {
            let mut bytes = Vec::new();
            for _ in 0..state % 40 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                bytes.push(state.to_le_bytes()[0]);
            }
            state ^= state << 13;
            state ^= state >> 7;
            if let Some(kind) = bytes.first_mut() {
                *kind %= 24;
            }
            let _ = ToMain::decode(&bytes);
            let _ = ToWorker::decode(&bytes);
        }
    }

    #[test]
    fn long_text_is_cut_at_a_character() {
        let text = "ä".repeat(MAX_TEXT);
        let bytes = ToMain::Error { text }.encode();
        assert!(
            matches!(ToMain::decode(&bytes), Some(ToMain::Error { text })
            if text.len() == MAX_TEXT && text.chars().all(|c| c == 'ä'))
        );
    }

    #[test]
    fn rects() {
        let r = Rect {
            x: 10,
            y: 10,
            width: u32::MAX,
            height: 1,
        };
        assert!(!r.fits(100, 100));
        let r = Rect {
            x: 10,
            y: 10,
            width: 90,
            height: 90,
        };
        assert!(r.fits(100, 100) && !r.fits(99, 100));
    }
}

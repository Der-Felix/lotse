// SPDX-License-Identifier: GPL-3.0-or-later
//! The worker process: `lotse --rdp-worker`, with a channel to the main process.

use std::io;
use std::time::{Duration, Instant};

use super::pixels::PIXEL;
use super::proto::{Rect, Status, ToMain, ToWorker};
use super::remote;
use super::secret::wipe;
use super::surface::{Image, Surface};
use crate::platform::rdp::{self, EnterError, Handle, Interest, Received, WaitHandle};

/// The worker's end of the channel.
pub struct Channel(rdp::Channel);

pub enum Incoming {
    Message(ToWorker, Vec<Handle>),
    /// Nothing to read at the moment.
    Empty,
    /// The main process is gone or sent something invalid.
    End,
}

impl Channel {
    /// Sends and waits if the socket buffer is full. False at the end.
    pub fn send(&self, message: &ToMain) -> bool {
        self.send_with(message, &[])
    }

    pub fn send_with(&self, message: &ToMain, handles: &[Handle]) -> bool {
        let bytes = message.encode();
        loop {
            match self.0.send(&bytes, handles) {
                Ok(()) => return true,
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                    if !self.wait(Interest::Writable, None) {
                        return false;
                    }
                }
                Err(_) => return false,
            }
        }
    }

    pub fn wait_handle(&self) -> WaitHandle {
        self.0.wait_handle()
    }

    pub fn receive(&self) -> Incoming {
        match self.0.receive() {
            Ok(Some(Received { mut bytes, handles })) => {
                let message = ToWorker::decode(&bytes);
                // It may have held a password.
                wipe(&mut bytes);
                match message {
                    Some(message) => Incoming::Message(message, handles),
                    None => Incoming::End,
                }
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => Incoming::Empty,
            Ok(None) | Err(_) => Incoming::End,
        }
    }

    /// Waits until the channel is ready. False if the main process has hung up.
    pub fn wait(&self, interest: Interest, timeout: Option<Duration>) -> bool {
        self.0.wait(interest, timeout)
    }
}

/// Entry point.
pub fn main() -> gtk::glib::ExitCode {
    let channel = match rdp::enter_worker() {
        Ok(channel) => Channel(channel),
        Err(EnterError::Unprotected) => return gtk::glib::ExitCode::FAILURE,
        Err(EnterError::NoChannel) => {
            eprintln!("lotse: --rdp-worker is for internal use only");
            return gtk::glib::ExitCode::from(2);
        }
    };
    // Through an SSH gateway: whose certificate the next connection meets.
    let mut through = None;
    loop {
        match channel.receive() {
            Incoming::Message(ToWorker::Through { name, port }, _) => {
                through = Some((name, port));
            }
            Incoming::Message(ToWorker::StartTest { width, height }, _) => {
                run_test(&channel, width, height);
                break;
            }
            Incoming::Message(
                ToWorker::Connect {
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
                },
                _,
            ) => {
                let params = remote::Params {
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
                    through: through.take(),
                };
                remote::run(&channel, &params);
                break;
            }
            Incoming::Message(
                ToWorker::ConnectVnc {
                    host,
                    port,
                    width: _,
                    height: _,
                },
                _,
            ) => {
                super::vnc::run(&channel, &super::vnc::Params { host, port });
                break;
            }
            Incoming::Message(..) | Incoming::End => break,
            Incoming::Empty => {
                if !channel.wait(Interest::Readable, None) {
                    break;
                }
            }
        }
    }
    gtk::glib::ExitCode::SUCCESS
}

/// Animated test pattern: a gradient with a square that moves across it. It
/// marks key presses by changing color.
struct Pattern {
    pixels: Vec<u8>,
    width: u32,
    height: u32,
    step: u32,
    tint: u8,
}

const SQUARE: u32 = 32;

impl Pattern {
    fn new(width: u32, height: u32) -> Self {
        let mut this = Self {
            pixels: vec![0; width as usize * height as usize * PIXEL],
            width,
            height,
            step: 0,
            tint: 0,
        };
        this.fill(Rect {
            x: 0,
            y: 0,
            width,
            height,
        });
        this
    }

    fn square(&self) -> Rect {
        Rect {
            x: (self.step * 4) % (self.width - SQUARE),
            y: self.height / 2 - SQUARE / 2,
            width: SQUARE,
            height: SQUARE,
        }
    }

    fn fill(&mut self, rect: Rect) {
        let square = self.square();
        for y in rect.y..rect.y + rect.height {
            for x in rect.x..rect.x + rect.width {
                let inside = x >= square.x
                    && x < square.x + square.width
                    && y >= square.y
                    && y < square.y + square.height;
                let i = (y as usize * self.width as usize + x as usize) * PIXEL;
                let scale = |v: u32, max: u32| u8::try_from(v * 200 / max).unwrap_or(200);
                self.pixels[i..i + PIXEL].copy_from_slice(&if inside {
                    [self.tint, 255, 255, 255]
                } else {
                    [scale(x, self.width), scale(y, self.height), 60, 255]
                });
            }
        }
    }

    /// Moves the square and returns what changed.
    fn advance(&mut self) -> Rect {
        let before = self.square();
        self.step += 1;
        let changed = before.union(&self.square());
        self.fill(changed);
        changed
    }

    fn image(&self) -> Image<'_> {
        Image {
            pixels: &self.pixels,
            stride: self.width as usize * PIXEL,
            width: self.width,
            height: self.height,
        }
    }
}

fn run_test(channel: &Channel, width: u32, height: u32) {
    let mut pattern = Pattern::new(width, height);
    let mut surface = Surface::default();
    let mut ok = channel.send(&ToMain::Status(Status::Connected));
    if let Some(request) = surface.resize(width, height) {
        ok &= channel.send(&request);
    }
    let period = Duration::from_millis(33);
    let mut next = Instant::now() + period;
    while ok {
        ok = channel.wait(
            Interest::Readable,
            Some(next.saturating_duration_since(Instant::now())),
        );
        loop {
            match channel.receive() {
                Incoming::Empty => break,
                Incoming::End => return,
                Incoming::Message(message, handles) => match message {
                    ToWorker::Buffers {
                        generation,
                        width,
                        height,
                    } => {
                        if !surface.set_buffers(generation, width, height, &handles) {
                            return;
                        }
                    }
                    ToWorker::Release { generation, index } => surface.release(generation, index),
                    ToWorker::Resize { width, height, .. } => {
                        if let Some(request) = surface.resize(width, height) {
                            pattern = Pattern::new(width, height);
                            ok &= channel.send(&request);
                        }
                    }
                    ToWorker::Key { pressed, .. } => {
                        pattern.tint = if pressed { 255 } else { 0 };
                    }
                    ToWorker::ClipboardRequest => {
                        let text = "test".to_owned();
                        ok &= channel.send(&ToMain::ClipboardText { text });
                    }
                    ToWorker::Disconnect => {
                        channel.send(&ToMain::Status(Status::Disconnected));
                        return;
                    }
                    _ => {}
                },
            }
        }
        if Instant::now() >= next {
            next = Instant::now() + period;
            let changed = pattern.advance();
            surface.damage(changed);
        }
        if let Some(frame) = surface.flush(pattern.image()) {
            ok &= channel.send(&frame);
        }
    }
}

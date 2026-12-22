// SPDX-License-Identifier: GPL-3.0-or-later
//! What RDP needs from the system: shared memory, a channel of messages between
//! the main process and a worker, and the supervision of the worker. Each system
//! provides these types; what they promise is written here.
//!
//! `Handle`: shared memory that can be sent along with a message.
//! - `create` gives it a fixed size. Neither side can change that later, so that
//!   reading it never fails.
//! - `write_blob` and `read_blob` move data that is too large for a message. The
//!   sender is not trusted: reading never blocks and copies, and anything but
//!   shared memory is refused.
//! - It may be dropped as soon as it was sent, and may move between threads.
//!
//! `Mapping`: the memory of a handle in this process. A handle that is too small
//! or could still shrink is refused. The contents may change at any time. It may be
//! used and dropped on any thread.
//!
//! `Channel`: one end of a private connection, which never blocks.
//! - Messages arrive whole, in order and with their handles, or not at all. The
//!   other process has no other way to get at a handle.
//! - `send` fails with `WouldBlock` if nothing was sent, and with `BrokenPipe` or
//!   `ConnectionReset` if the other end is gone.
//! - `receive` returns `None` at the end. `ConnectionReset` means that the other
//!   end is gone without reading everything; what it had sent can still be read.
//! - Nobody else inherits it, except the worker it is made for.
//! - The `watch` functions call back on the main thread. Reading has a lower
//!   priority than drawing, so that a flood does not stop the window. The channel
//!   may be closed while a watch exists.
//! - Messages that are buffered in this process count as readable everywhere, and
//!   buffers are wiped, because a message may hold a password.
//!
//! `Worker`: the process at the other end, seen from the main process. It ends
//! with the main process, also if that crashes. It is started, watched and killed
//! on the main thread; killing one that has ended does nothing. It is watched once.
//!
//! `enter_worker`: called by the worker before anything else. It protects the
//! process, whose memory will hold a password, and returns its channel. Once.

pub use super::system::rdp::{Channel, Handle, Mapping, WaitHandle, Worker, enter_worker};

/// What to wait for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interest {
    Readable,
    Writable,
}

/// A received message.
pub struct Received {
    pub bytes: Vec<u8>,
    pub handles: Vec<Handle>,
}

/// How a worker ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    target_os = "macos",
    allow(dead_code, reason = "macOS has no workers yet")
)]
pub enum Ending {
    /// By itself, whatever its exit status.
    Exited,
    /// By a crash, or because it was killed. Not every system has a number.
    Crashed { signal: Option<i32> },
}

impl Ending {
    #[cfg(test)]
    pub fn signal(self) -> Option<i32> {
        match self {
            Self::Exited => None,
            Self::Crashed { signal } => signal,
        }
    }
}

/// Why a process cannot be a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    any(windows, target_os = "macos"),
    allow(
        dead_code,
        reason = "Windows has no check that could fail, macOS no worker yet"
    )
)]
pub enum EnterError {
    Unprotected,
    NoChannel,
}

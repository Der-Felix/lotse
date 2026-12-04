// SPDX-License-Identifier: GPL-3.0-or-later
//! RDP and VNC sessions. Each one runs in its own worker process
//! (`lotse --rdp-worker`), so that a crash there ends a single tab only.

pub mod clipboard;
pub mod dialogs;
pub mod ffi;
pub mod remote;
pub mod session;
pub mod surface;
pub mod tab;
pub mod view;
pub mod vnc;
pub mod worker;

pub use lotse_core::rdp::{dib, keymap, known, pixels, profile, proto, secret};

/// The argument that turns the binary into a worker.
pub const WORKER_ARG: &str = "--rdp-worker";

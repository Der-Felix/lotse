// SPDX-License-Identifier: GPL-3.0-or-later
//! What the file system has to offer beyond the standard library: private files,
//! opening without blocking, and questions about ownership. The only part of
//! this crate that uses functions of one system.

use std::fs::{File, Metadata};
use std::io;
use std::path::Path;

#[cfg(unix)]
#[path = "unix.rs"]
mod system;

// Nothing runs there. The target only serves to check that the rest of this
// crate does not depend on a system.
#[cfg(all(target_family = "wasm", not(unix)))]
#[path = "none.rs"]
mod system;

#[cfg(not(any(unix, target_family = "wasm")))]
compile_error!("lotse-core has no implementation of `files` for this system yet");

/// Who may access a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access(system::Access);

impl Access {
    /// Only the user.
    pub const PRIVATE: Self = Self(system::PRIVATE);

    /// As an existing file has it.
    pub fn of(meta: &Metadata) -> Self {
        Self(system::access_of(meta))
    }
}

/// Opens for reading. Never blocks, not even for a FIFO or device, which the
/// caller has to refuse afterwards.
pub fn open_without_blocking(path: &Path) -> io::Result<File> {
    system::open_without_blocking(path)
}

/// Creates a file for writing. Fails if there is one already.
pub fn create_new(path: &Path, access: Access) -> io::Result<File> {
    system::create_new(path, access.0)
}

/// Sets the access exactly, whatever the system took away at creation.
pub fn set_access(file: &File, access: Access) -> io::Result<()> {
    system::set_access(file, access.0)
}

/// Creates a directory that only the user can access.
pub fn create_private_dir(path: &Path) -> io::Result<()> {
    system::create_private_dir(path)
}

/// Whether it belongs to the user and nobody else has access.
pub fn is_private(meta: &Metadata) -> bool {
    system::is_private(meta)
}

/// Whether replacing the file by a new one loses nothing: it is the user's own,
/// writable, and has no other name.
pub fn is_replaceable(meta: &Metadata) -> bool {
    system::is_replaceable(meta)
}

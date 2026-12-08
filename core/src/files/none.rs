// SPDX-License-Identifier: GPL-3.0-or-later
use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::path::Path;

pub type Access = ();

pub const PRIVATE: Access = ();

pub fn access_of(_meta: &Metadata) -> Access {}

pub fn open_without_blocking(_path: &Path) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn no_follow(_options: &mut OpenOptions) {}

pub fn create_new(_path: &Path, _access: Access) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn set_access(_file: &File, _access: Access) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn set_access_at(_path: &Path, _access: Access) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn create_private_dir(_path: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn create_private_dirs(_path: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn reclaim_dir(_path: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

pub fn is_private(_meta: &Metadata) -> bool {
    false
}

pub fn is_replaceable(_meta: &Metadata) -> bool {
    false
}

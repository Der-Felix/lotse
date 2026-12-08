// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows, with the standard library only. Files below the user's profile
//! inherit an access list that grants the user, SYSTEM and the administrators,
//! which is what Lotse writes to. Reading and setting access lists needs
//! windows-sys and comes later (docs/PORTING.md, section 11.3): until then a
//! file counts as private, and access is the read-only flag.

use std::fs::{self, File, Metadata, OpenOptions};
use std::io;
use std::path::Path;

/// Whether the file may be written.
pub type Access = bool;

pub const PRIVATE: Access = true;

pub fn access_of(meta: &Metadata) -> Access {
    !meta.permissions().readonly()
}

/// Files do not block on opening there; a named pipe is refused by the
/// caller's check for a regular file.
pub fn open_without_blocking(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).open(path)
}

/// FILE_FLAG_OPEN_REPARSE_POINT. Opening never blocks there.
pub fn no_follow(options: &mut OpenOptions) {
    use std::os::windows::fs::OpenOptionsExt;
    options.custom_flags(0x0020_0000);
}

pub fn create_new(path: &Path, access: Access) -> io::Result<File> {
    let file = OpenOptions::new().write(true).create_new(true).open(path)?;
    set_access(&file, access)?;
    Ok(file)
}

pub fn set_access(file: &File, access: Access) -> io::Result<()> {
    let mut permissions = file.metadata()?.permissions();
    if permissions.readonly() == access {
        permissions.set_readonly(!access);
        file.set_permissions(permissions)?;
    }
    Ok(())
}

pub fn set_access_at(path: &Path, access: Access) -> io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    if permissions.readonly() == access {
        permissions.set_readonly(!access);
        fs::set_permissions(path, permissions)?;
    }
    Ok(())
}

pub fn create_private_dir(path: &Path) -> io::Result<()> {
    fs::create_dir(path)
}

pub fn create_private_dirs(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

/// The read-only flag of a directory: Explorer ignores it, but some programs
/// refuse to change what is inside.
pub fn reclaim_dir(path: &Path) -> io::Result<()> {
    set_access_at(path, PRIVATE)
}

pub fn is_private(_meta: &Metadata) -> bool {
    true
}

pub fn is_replaceable(meta: &Metadata) -> bool {
    !meta.permissions().readonly()
}

#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn access_is_the_read_only_flag() {
        let base = crate::testdir::TestDir::new("st-files");
        let dir = base.join("private");
        create_private_dir(&dir).expect("dir");
        assert!(create_private_dir(&dir).is_err());
        let path = dir.join("file");
        let file = create_new(&path, Access::PRIVATE).expect("create");
        assert!(create_new(&path, Access::PRIVATE).is_err());
        let meta = || std::fs::metadata(&path).expect("meta");
        assert!(is_private(&meta()) && is_replaceable(&meta()));
        assert_eq!(Access::of(&meta()), Access::PRIVATE);
        set_access(&file, Access(false)).expect("access");
        assert!(!is_replaceable(&meta()));
        set_access(&file, Access::PRIVATE).expect("access");
        assert!(is_replaceable(&meta()));
        set_access_at(&path, Access(false)).expect("access");
        assert!(!is_replaceable(&meta()));
        set_access_at(&path, Access::PRIVATE).expect("access");
        assert!(is_replaceable(&meta()));
        let deep = dir.join("a").join("b");
        create_private_dirs(&deep).expect("dirs");
        create_private_dirs(&deep).expect("again");
        reclaim_dir(&deep).expect("reclaim");
        assert!(deep.is_dir());
    }
}

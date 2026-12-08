// SPDX-License-Identifier: GPL-3.0-or-later
use std::fs::{DirBuilder, File, Metadata, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// Mode bits.
pub type Access = u32;

pub const PRIVATE: Access = 0o600;

pub fn access_of(meta: &Metadata) -> Access {
    meta.permissions().mode() & 0o777
}

pub fn open_without_blocking(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path)
}

pub fn no_follow(options: &mut OpenOptions) {
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
}

pub fn create_new(path: &Path, access: Access) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(access)
        .open(path)
}

pub fn set_access(file: &File, access: Access) -> io::Result<()> {
    file.set_permissions(Permissions::from_mode(access))
}

pub fn create_private_dir(path: &Path) -> io::Result<()> {
    DirBuilder::new().mode(0o700).create(path)
}

pub fn set_access_at(path: &Path, access: Access) -> io::Result<()> {
    std::fs::set_permissions(path, Permissions::from_mode(access))
}

pub fn create_private_dirs(path: &Path) -> io::Result<()> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)
}

pub fn reclaim_dir(path: &Path) -> io::Result<()> {
    std::fs::set_permissions(path, Permissions::from_mode(0o700))
}

fn is_own(meta: &Metadata) -> bool {
    // SAFETY: geteuid has no preconditions.
    meta.uid() == unsafe { libc::geteuid() }
}

pub fn is_private(meta: &Metadata) -> bool {
    is_own(meta) && meta.mode() & 0o077 == 0
}

pub fn is_replaceable(meta: &Metadata) -> bool {
    is_own(meta) && meta.nlink() <= 1 && meta.mode() & 0o200 != 0
}

#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};

    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    use super::super::*;

    #[test]
    fn access_and_ownership() {
        let base = crate::testdir::TestDir::new("st-files");
        let dir = base.join("private");
        create_private_dir(&dir).expect("dir");
        assert!(create_private_dir(&dir).is_err());
        let meta = || fs::metadata(&dir).expect("meta");
        assert!(is_private(&meta()));
        let path = dir.join("file");
        let file = create_new(&path, Access::PRIVATE).expect("create");
        assert!(create_new(&path, Access::PRIVATE).is_err());
        let meta = || fs::metadata(&path).expect("meta");
        assert!(is_private(&meta()) && is_replaceable(&meta()));
        assert_eq!(Access::of(&meta()), Access::PRIVATE);
        // Each of these alone makes the difference.
        set_access(&file, Access(super::super::system::PRIVATE | 0o004)).expect("access");
        assert!(!is_private(&meta()) && is_replaceable(&meta()));
        set_access(&file, Access(0o400)).expect("access");
        assert!(is_private(&meta()) && !is_replaceable(&meta()));
        set_access(&file, Access::PRIVATE).expect("access");
        fs::hard_link(&path, dir.join("other")).expect("link");
        assert!(is_private(&meta()) && !is_replaceable(&meta()));
        set_access(&file, Access(0o640)).expect("access");
        assert!(!is_private(&meta()));
        set_access_at(&path, Access::PRIVATE).expect("access");
        assert!(is_private(&meta()));
        // Each new one private, an existing one as it was.
        let deep = dir.join("a/b");
        create_private_dirs(&deep).expect("dirs");
        create_private_dirs(&deep).expect("again");
        for made in [dir.join("a"), deep.clone()] {
            assert!(is_private(&fs::metadata(made).expect("meta")));
        }
        fs::set_permissions(&deep, Permissions::from_mode(0o555)).expect("mode");
        reclaim_dir(&deep).expect("reclaim");
        assert_eq!(fs::metadata(&deep).expect("meta").mode() & 0o777, 0o700);
        // Not ours, but otherwise fine. Skipped where it is not like that.
        // SAFETY: geteuid has no preconditions.
        let foreign = |meta: &Metadata| meta.uid() != unsafe { libc::geteuid() };
        let file = fs::metadata("/etc/passwd").expect("other");
        if foreign(&file) && file.nlink() == 1 && file.mode() & 0o200 != 0 {
            assert!(!is_replaceable(&file));
        }
        if let Ok(home) = fs::metadata("/root") {
            if foreign(&home) && home.mode() & 0o077 == 0 {
                assert!(!is_private(&home));
            }
        }
    }
}

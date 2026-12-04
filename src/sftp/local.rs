// SPDX-License-Identifier: GPL-3.0-or-later
//! The files of this computer, for the left column of an SFTP or FTP tab. The
//! same interface as a server, so that the browser shows both alike. Runs on
//! the runtime of `crate::io`, never on the thread of GTK.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use gtk::glib;
use lotse_core::remote::{Attributes, Entry, Kind};

use super::Error;
use crate::i18n::gettext;

/// More entries than this in one folder are not shown, as for a server.
const MAX_ENTRIES: usize = 200_000;

#[derive(Clone, Default)]
pub struct LocalClient;

fn path_of(path: &[u8]) -> PathBuf {
    Path::new(OsStr::from_bytes(path)).to_owned()
}

fn error(error: &std::io::Error) -> Error {
    match error.kind() {
        std::io::ErrorKind::NotFound => Error::NotFound,
        std::io::ErrorKind::PermissionDenied => Error::Denied,
        std::io::ErrorKind::NotADirectory => Error::Local(gettext("That is not a folder.")),
        _ => Error::Local(error.to_string()),
    }
}

fn attributes(meta: &std::fs::Metadata) -> Attributes {
    let kind = if meta.file_type().is_symlink() {
        Kind::Link
    } else if meta.is_dir() {
        Kind::Directory
    } else if meta.is_file() {
        Kind::File
    } else {
        Kind::Other
    };
    Attributes {
        kind,
        size: meta.is_file().then_some(meta.len()),
        modified: u32::try_from(meta.mtime()).ok(),
        mode: Some(meta.mode()),
    }
}

impl LocalClient {
    /// "." is the home folder, as it is on a server.
    pub async fn real_path(&self, path: &[u8]) -> Result<Vec<u8>, Error> {
        let path = if path == b"." {
            glib::home_dir()
        } else {
            path_of(path)
        };
        let real = tokio::fs::canonicalize(&path)
            .await
            .map_err(|e| error(&e))?;
        Ok(real.into_os_string().into_encoded_bytes())
    }

    /// The whole folder in one blocking task: one per entry would be slow
    /// for large folders.
    pub async fn list(&self, path: &[u8]) -> Result<Vec<Entry>, Error> {
        let path = path_of(path);
        let listed = tokio::task::spawn_blocking(move || {
            let mut entries = Vec::new();
            for item in std::fs::read_dir(&path).map_err(|e| error(&e))? {
                let item = item.map_err(|e| error(&e))?;
                if entries.len() >= MAX_ENTRIES {
                    return Err(Error::Local(gettext(
                        "The folder has more entries than can be shown.",
                    )));
                }
                // Gone meanwhile, or not readable: left out.
                let Ok(meta) = item.metadata() else {
                    continue;
                };
                entries.push(Entry {
                    name: item.file_name().into_encoded_bytes(),
                    attributes: attributes(&meta),
                });
            }
            Ok(entries)
        });
        listed
            .await
            .unwrap_or_else(|_| Err(Error::Local(gettext("The folder could not be read."))))
    }

    pub async fn stat(&self, path: &[u8]) -> Result<Attributes, Error> {
        let meta = tokio::fs::metadata(path_of(path))
            .await
            .map_err(|e| error(&e))?;
        Ok(attributes(&meta))
    }

    pub async fn lstat(&self, path: &[u8]) -> Result<Attributes, Error> {
        let meta = tokio::fs::symlink_metadata(path_of(path))
            .await
            .map_err(|e| error(&e))?;
        Ok(attributes(&meta))
    }

    pub async fn make_dir(&self, path: &[u8]) -> Result<(), Error> {
        tokio::fs::create_dir(path_of(path))
            .await
            .map_err(|e| error(&e))
    }
}

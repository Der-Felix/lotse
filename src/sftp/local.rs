// SPDX-License-Identifier: GPL-3.0-or-later
//! The files of this computer, for the left column of an SFTP or FTP tab. The
//! same interface as a server, so that the browser shows both alike. Runs on
//! the runtime of `crate::io`, never on the thread of GTK.

use std::ffi::OsStr;
use std::path::PathBuf;

use gtk::glib;
use lotse_core::remote::{Attributes, Entry, Kind};

use super::Error;
use crate::i18n::gettext;

/// More entries than this in one folder are not shown, as for a server.
const MAX_ENTRIES: usize = 200_000;

#[derive(Clone, Default)]
pub struct LocalClient;

/// A path of this computer from the bytes that the browser works with.
pub fn path_of(path: &[u8]) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        std::path::Path::new(OsStr::from_bytes(path)).to_owned()
    }
    #[cfg(not(unix))]
    PathBuf::from(String::from_utf8_lossy(path).into_owned())
}

/// The bytes of a path or name of this computer, as the browser works with
/// them. On Windows that is UTF-8 with forward slashes, which the browser
/// splits paths at and Windows takes as well, without the prefix of
/// extended paths.
pub fn bytes_of(path: &OsStr) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        path.as_bytes().to_vec()
    }
    #[cfg(not(unix))]
    {
        let text = path.to_string_lossy().replace('\\', "/");
        let text = match text.strip_prefix("//?/") {
            Some(unc) if unc.starts_with("UNC/") => format!("/{}", &unc[3..]),
            Some(rest) => rest.to_owned(),
            None => text,
        };
        text.into_bytes()
    }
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
        modified: meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|since| u32::try_from(since.as_secs()).ok()),
        mode: mode(meta),
    }
}

#[cfg(unix)]
fn mode(meta: &std::fs::Metadata) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    Some(meta.mode())
}

/// Windows has no mode bits.
#[cfg(not(unix))]
fn mode(_meta: &std::fs::Metadata) -> Option<u32> {
    None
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
        Ok(bytes_of(real.as_os_str()))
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
                    name: bytes_of(&item.file_name()),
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

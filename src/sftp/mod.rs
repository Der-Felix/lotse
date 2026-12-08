// SPDX-License-Identifier: GPL-3.0-or-later
//! SFTP over the input and output of a process, which is ssh on a connection that
//! a tab has opened. Everything here runs on the runtime of `crate::io`.
//!
//! Whatever the server sends is untrusted: sizes are checked, names stay bytes,
//! and texts for the user go through `lotse_core::remote::display`.

mod client;
pub mod local;
mod transfer;

pub use client::Client as SftpClient;
pub use local::LocalClient;
use lotse_core::remote;
pub use lotse_core::remote::{Attributes, Entry};

use crate::i18n::gettext;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    NotFound,
    Denied,
    /// The connection is gone or was never there.
    Closed,
    Timeout,
    /// The server answered against the protocol.
    Protocol,
    /// More than this program is willing to hold.
    TooMuch,
    /// The server refused, with its own words.
    Server(String),
    /// The process that carries the connection ended, with its own words.
    Process(String),
    /// A file of this computer.
    Local(String),
}

impl Error {
    pub fn message(&self) -> String {
        match self {
            Self::NotFound => gettext("No such file or folder."),
            Self::Denied => gettext("Permission denied."),
            Self::Closed => gettext("The connection is closed."),
            Self::Timeout => gettext("The server did not answer in time."),
            Self::Protocol => gettext("The server sent an invalid answer."),
            Self::TooMuch => gettext("The server sent more than can be shown."),
            Self::Server(text) => gettext("The server refused: {reason}").replace("{reason}", text),
            Self::Process(text) => {
                gettext("The connection failed: {reason}").replace("{reason}", text)
            }
            Self::Local(text) => text.clone(),
        }
    }

    fn local(error: &std::io::Error) -> Self {
        Self::Local(error.to_string())
    }
}

/// How the process of an SFTP connection is started.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Start {
    pub argv: Vec<String>,
    pub env: Vec<(String, String)>,
    /// It logs in by itself and may ask the user what ssh asks (askpass):
    /// the name of the session and its stations, jump hosts first.
    pub login: Option<(String, Vec<String>)>,
}

impl From<Vec<String>> for Start {
    fn from(argv: Vec<String>) -> Self {
        Self {
            argv,
            ..Self::default()
        }
    }
}

/// A connection to the files of a server: SFTP over ssh, or FTP. The browser
/// and the transfers use both alike. Cheap to clone.
#[derive(Clone)]
pub enum Client {
    Sftp(SftpClient),
    Ftp(crate::ftp::Client),
    /// The files of this computer, for the left column of a files tab. It
    /// is browsed only; transfers always go between it and a server.
    Local(LocalClient),
}

/// What a transfer cannot do with the files of this computer on both ends.
fn not_for_local() -> Error {
    Error::Local(gettext("Transfers go between this computer and a server."))
}

impl Client {
    /// SFTP over the input and output of `argv`.
    #[cfg(test)]
    pub async fn connect(argv: &[String]) -> Result<Self, Error> {
        SftpClient::connect(argv).await.map(Self::Sftp)
    }

    /// SFTP over the input and output of a process started so.
    pub async fn start(start: &Start) -> Result<Self, Error> {
        SftpClient::start(start).await.map(Self::Sftp)
    }

    pub async fn real_path(&self, path: &[u8]) -> Result<Vec<u8>, Error> {
        match self {
            Self::Sftp(client) => client.real_path(path).await,
            Self::Ftp(client) => client.real_path(path).await,
            Self::Local(client) => client.real_path(path).await,
        }
    }

    pub async fn list(&self, path: &[u8]) -> Result<Vec<Entry>, Error> {
        match self {
            Self::Sftp(client) => client.list(path).await,
            Self::Ftp(client) => client.list(path).await,
            Self::Local(client) => client.list(path).await,
        }
    }

    pub async fn stat(&self, path: &[u8]) -> Result<Attributes, Error> {
        match self {
            Self::Sftp(client) => client.stat(path).await,
            Self::Ftp(client) => client.stat(path).await,
            Self::Local(client) => client.stat(path).await,
        }
    }

    pub async fn lstat(&self, path: &[u8]) -> Result<Attributes, Error> {
        match self {
            Self::Sftp(client) => client.lstat(path).await,
            Self::Ftp(client) => client.lstat(path).await,
            Self::Local(client) => client.lstat(path).await,
        }
    }

    pub async fn download(
        &self,
        path: &[u8],
        out: &mut (impl tokio::io::AsyncWrite + Unpin),
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        match self {
            Self::Sftp(client) => client.download(path, out, progress).await,
            Self::Ftp(client) => client.download(path, out, progress).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }

    pub async fn upload(
        &self,
        path: &[u8],
        input: &mut (impl tokio::io::AsyncRead + Unpin),
        new_only: bool,
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        match self {
            Self::Sftp(client) => client.upload(path, input, new_only, progress).await,
            Self::Ftp(client) => client.upload(path, input, new_only, progress).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }

    pub async fn make_dir(&self, path: &[u8]) -> Result<(), Error> {
        match self {
            Self::Sftp(client) => client.make_dir(path).await,
            Self::Ftp(client) => client.make_dir(path).await,
            Self::Local(client) => client.make_dir(path).await,
        }
    }

    /// Writes `input` into a new file, which fails if it exists; with
    /// `private` it is readable for its owner only while it fills, where the
    /// protocol allows (FTP: made empty first, then SITE CHMOD).
    pub async fn upload_new(
        &self,
        path: &[u8],
        input: &mut (impl tokio::io::AsyncRead + Unpin),
        private: bool,
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        match self {
            Self::Sftp(client) => client.upload_new(path, input, private, progress).await,
            Self::Ftp(client) if private => {
                client
                    .upload(path, &mut tokio::io::empty(), true, &mut |_| {})
                    .await?;
                // Servers without SITE CHMOD leave it as they make files.
                let _ = client.set_mode(path, 0o600).await;
                client.upload(path, input, false, progress).await
            }
            Self::Ftp(client) => client.upload(path, input, true, progress).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }

    pub async fn remove(&self, path: &[u8]) -> Result<(), Error> {
        match self {
            Self::Sftp(client) => client.remove(path).await,
            Self::Ftp(client) => client.remove(path).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }

    /// An empty folder.
    pub async fn remove_dir(&self, path: &[u8]) -> Result<(), Error> {
        match self {
            Self::Sftp(client) => client.remove_dir(path).await,
            Self::Ftp(client) => client.remove_dir(path).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }

    /// May fail where `to` exists.
    pub async fn rename(&self, from: &[u8], to: &[u8]) -> Result<(), Error> {
        match self {
            Self::Sftp(client) => client.rename(from, to).await,
            Self::Ftp(client) => client.rename(from, to).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }

    /// Renames onto an existing `to` in one step, where the protocol has a
    /// way for that; `false` otherwise.
    pub async fn posix_rename(&self, from: &[u8], to: &[u8]) -> Result<bool, Error> {
        match self {
            Self::Sftp(client) => client.posix_rename(from, to).await,
            Self::Ftp(_) => Ok(false),
            Self::Local(_) => Err(not_for_local()),
        }
    }

    pub async fn set_mode(&self, path: &[u8], mode: u32) -> Result<(), Error> {
        match self {
            Self::Sftp(client) => client.set_mode(path, mode).await,
            Self::Ftp(client) => client.set_mode(path, mode).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }

    /// User and group by number; FTP does not tell them.
    pub async fn owner(&self, path: &[u8]) -> Result<Option<(u32, u32)>, Error> {
        match self {
            Self::Sftp(client) => client.owner(path).await,
            Self::Ftp(_) => Ok(None),
            Self::Local(_) => Err(not_for_local()),
        }
    }

    pub async fn set_owner(&self, path: &[u8], owner: (u32, u32)) -> Result<(), Error> {
        match self {
            Self::Sftp(client) => client.set_owner(path, owner).await,
            Self::Ftp(_) | Self::Local(_) => Err(not_for_local()),
        }
    }

    pub async fn set_modified(&self, path: &[u8], seconds: u32) -> Result<(), Error> {
        match self {
            Self::Sftp(client) => client.set_modified(path, seconds).await,
            Self::Ftp(client) => client.set_modified(path, seconds).await,
            Self::Local(_) => Err(not_for_local()),
        }
    }
}

impl From<russh_sftp::client::error::Error> for Error {
    fn from(error: russh_sftp::client::error::Error) -> Self {
        use russh_sftp::client::error::Error as E;
        use russh_sftp::protocol::StatusCode;
        match error {
            E::Status(status) => match status.status_code {
                StatusCode::NoSuchFile => Self::NotFound,
                StatusCode::PermissionDenied => Self::Denied,
                StatusCode::NoConnection | StatusCode::ConnectionLost => Self::Closed,
                StatusCode::BadMessage => Self::Protocol,
                // Also "Ok" and "Eof" where they make no sense.
                _ => Self::Server(remote::display(status.error_message.as_bytes())),
            },
            E::Timeout => Self::Timeout,
            E::IO(_) => Self::Closed,
            E::Limited(_) => Self::TooMuch,
            E::UnexpectedPacket => Self::Protocol,
            // The crate reports a closed session this way as well.
            E::UnexpectedBehavior(_) => Self::Closed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_has_a_message_with_its_reason() {
        let plain = [
            Error::NotFound,
            Error::Denied,
            Error::Closed,
            Error::Timeout,
            Error::Protocol,
            Error::TooMuch,
        ];
        let mut texts: Vec<String> = plain.iter().map(Error::message).collect();
        assert!(texts.iter().all(|text| text.len() > 10));
        texts.sort();
        texts.dedup();
        assert_eq!(texts.len(), plain.len());
        for error in [
            Error::Server("quota".into()),
            Error::Process("no route".into()),
        ] {
            let text = error.message();
            assert!(
                text.contains("quota") || text.contains("no route"),
                "{text}"
            );
            assert!(!text.contains("{reason}"));
        }
        assert_eq!(Error::Local("disk full".into()).message(), "disk full");
    }
}

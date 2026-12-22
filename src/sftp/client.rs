// SPDX-License-Identifier: GPL-3.0-or-later
//! The connection to one server.

use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use lotse_core::remote::{self, Kind};
use russh_sftp::client::rawsession::{Limits, RawSftpSession};
use russh_sftp::client::{Config, error::Error as Raw};
use russh_sftp::protocol::{FileAttributes, OpenFlags, SftpHandle, StatusCode};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite};
use tokio::sync::oneshot;

use super::transfer::{self, ReadAt, WriteAt};
use super::{Attributes, Entry, Error, Start};
use crate::i18n::gettext;

/// A directory with more entries is refused. The largest that was tried has
/// 50 000; this and the next two limits keep a server from filling the memory.
const MAX_ENTRIES: usize = 500_000;
/// A longer name is against the protocol as servers speak it; file systems allow
/// 255 bytes.
const MAX_NAME: usize = 4096;
/// The names of one directory together.
const MAX_NAMES: usize = 64 * 1024 * 1024;
/// For the first answer of the server, which includes starting ssh.
const START_TIME: Duration = Duration::from_secs(20);
/// For every later answer.
const ANSWER_SECONDS: u64 = 30;
/// For the first answer of a process that logs in by itself, at most.
const LOGIN_SECONDS: u64 = 3600;
/// Bytes per request if the server names no limits, as the protocol guarantees.
const SAFE_CHUNK: u32 = 32 * 1024;
/// More per request does not make it faster.
const MAX_CHUNK: u32 = 128 * 1024;
/// How much of what the process says about its failure is kept.
const MAX_COMPLAINT: u64 = 2048;

/// The first answer of the server, or why there is none.
enum Answer<T> {
    Given(T),
    /// The user cancelled a question of the login.
    Cancelled,
    Late,
}

/// Waits for the first answer: `START_TIME` at most, or with a login of its
/// own as long as questions are open and `START_TIME` after the last one.
async fn first_answer<T>(
    work: impl std::future::Future<Output = T>,
    login: Option<&crate::askpass::Registered>,
) -> Answer<T> {
    let Some(login) = login else {
        return match tokio::time::timeout(START_TIME, work).await {
            Ok(given) => Answer::Given(given),
            Err(_) => Answer::Late,
        };
    };
    tokio::pin!(work);
    let mut tick = tokio::time::interval(Duration::from_millis(200));
    loop {
        tokio::select! {
            given = &mut work => return Answer::Given(given),
            _ = tick.tick() => {
                if login.cancelled() {
                    return Answer::Cancelled;
                }
                if login.idle() > START_TIME {
                    return Answer::Late;
                }
            }
        }
    }
}

/// Cheap to clone; the connection ends with the last clone.
#[derive(Clone)]
pub struct Client(Arc<Inner>);

struct Inner {
    raw: RawSftpSession,
    read_chunk: u32,
    write_chunk: u32,
    /// The server renames onto an existing name in one step.
    posix_rename: bool,
    /// Dropped with this, which tells the task that owns the process.
    _open: oneshot::Sender<()>,
}

impl Client {
    /// Starts the command and greets the server on its input and output.
    #[cfg(test)]
    pub async fn connect(argv: &[String]) -> Result<Self, Error> {
        Self::start(&Start::from(argv.to_vec())).await
    }

    /// The same for a process with its environment, which may log in by
    /// itself: then its questions are answered while it does, and the time
    /// for the first answer runs only while none is open.
    pub async fn start(start: &Start) -> Result<Self, Error> {
        let (program, args) = start.argv.split_first().ok_or(Error::Closed)?;
        let mut command = tokio::process::Command::new(program);
        command
            .args(args)
            .envs(start.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = crate::io::apart(&mut command)
            .spawn()
            .map_err(|e| Error::local(&e))?;
        let login = match (&start.login, child.id()) {
            (Some((session, stations)), Some(pid)) => Some((
                session.clone(),
                crate::askpass::Registered::new(
                    pid,
                    crate::askpass::Purpose::Files,
                    session,
                    stations.clone(),
                ),
            )),
            _ => None,
        };
        let (Some(stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(Error::Closed);
        };
        let (open, closed) = oneshot::channel::<()>();
        // The process is never dropped while it runs: tokio would install a
        // signal handler for that. This task waits for it in every case.
        tokio::spawn(async move {
            tokio::select! {
                _ = child.wait() => return,
                _ = closed => {}
            }
            // Its input is closed by now, which ends it.
            if tokio::time::timeout(Duration::from_secs(2), child.wait())
                .await
                .is_err()
            {
                let _ = child.start_kill();
                let _ = child.wait().await;
            }
        });
        // The first words of the process are kept for an error. Whatever else it
        // says is read and dropped: with a full or closed pipe it would hang or end.
        let (say, complaint) = oneshot::channel();
        tokio::spawn(async move {
            let mut stderr = stderr;
            let mut text = Vec::new();
            let _ = (&mut stderr)
                .take(MAX_COMPLAINT)
                .read_to_end(&mut text)
                .await;
            let _ = say.send(text);
            let _ = tokio::io::copy(&mut stderr, &mut tokio::io::sink()).await;
        });
        let config = Config {
            request_timeout_secs: ANSWER_SECONDS,
            ..Config::default()
        };
        let max_packet = config.max_packet_len;
        let mut raw = RawSftpSession::new_with_config(tokio::io::join(stdout, stdin), config);
        // A login of its own takes as long as the user needs for its questions;
        // `first_answer` keeps the time instead.
        if login.is_some() {
            raw.set_timeout(LOGIN_SECONDS);
        }
        let version = match first_answer(raw.init(), login.as_ref().map(|(_, l)| l)).await {
            Answer::Cancelled => {
                let name = login.map(|(session, _)| session).unwrap_or_default();
                return Err(Error::Local(
                    gettext("The login to {name} was cancelled.").replace("{name}", &name),
                ));
            }
            Answer::Given(Ok(version)) => version,
            Answer::Given(Err(_)) => {
                // The process has ended, so what it said is complete.
                let said = tokio::time::timeout(Duration::from_secs(2), complaint).await;
                let text = said.ok().and_then(Result::ok).unwrap_or_default();
                return Err(match text.trim_ascii() {
                    [] => Error::Closed,
                    text => Error::Process(remote::display(text)),
                });
            }
            Answer::Late => return Err(Error::Timeout),
        };
        drop(login);
        raw.set_timeout(ANSWER_SECONDS);
        let posix_rename = version
            .extensions
            .get("posix-rename@openssh.com")
            .is_some_and(|v| v == "1");
        let (mut read_chunk, mut write_chunk) = (SAFE_CHUNK, SAFE_CHUNK);
        if version
            .extensions
            .get("limits@openssh.com")
            .is_some_and(|v| v == "1")
        {
            if let Ok(limits) = raw.limits().await {
                let limits = Limits::from(limits);
                // A request and its answer must also fit into one packet, of the
                // server and of this program. Less than the server allows is fine.
                let packet = limits
                    .packet_len
                    .unwrap_or(u64::MAX)
                    .min(u64::from(max_packet));
                let fit = |limit: Option<u64>| {
                    let limit = limit.unwrap_or(u64::from(SAFE_CHUNK));
                    let limit = limit.min(packet.saturating_sub(1024));
                    u32::try_from(limit)
                        .unwrap_or(SAFE_CHUNK)
                        .clamp(1, MAX_CHUNK)
                };
                read_chunk = fit(limits.read_len);
                write_chunk = fit(limits.write_len);
                raw.set_limits(limits);
            }
        }
        Ok(Self(Arc::new(Inner {
            raw,
            read_chunk,
            write_chunk,
            posix_rename,
            _open: open,
        })))
    }

    /// The absolute form of a path; of `.` it is the directory where the session
    /// starts.
    pub async fn real_path(&self, path: &[u8]) -> Result<Vec<u8>, Error> {
        let mut name = self.0.raw.realpath(path.to_vec()).await?;
        let path = match (name.files.pop(), name.files.is_empty()) {
            (Some(file), true) => file.filename.into_bytes(),
            _ => return Err(Error::Protocol),
        };
        let absolute = path.starts_with(b"/") && path.len() <= MAX_NAME && !path.contains(&0);
        absolute.then_some(path).ok_or(Error::Protocol)
    }

    /// All entries of a directory, in the order of the server. Entries whose name
    /// is not a single component are left out.
    pub async fn list(&self, path: &[u8]) -> Result<Vec<Entry>, Error> {
        let raw = &self.0.raw;
        let dir = Handle::new(self, raw.opendir(path.to_vec()).await?.handle);
        let mut entries = Vec::new();
        let mut bytes = 0;
        let result = loop {
            match raw.readdir(dir.handle.clone()).await {
                Ok(name) if name.files.is_empty() => break Err(Error::Protocol),
                Ok(name) => {
                    if entries.len() + name.files.len() > MAX_ENTRIES {
                        break Err(Error::TooMuch);
                    }
                    if name.files.iter().any(|file| file.filename.len() > MAX_NAME) {
                        break Err(Error::Protocol);
                    }
                    bytes += name
                        .files
                        .iter()
                        .map(|file| file.filename.len())
                        .sum::<usize>();
                    if bytes > MAX_NAMES {
                        break Err(Error::TooMuch);
                    }
                    entries.extend(name.files.into_iter().filter_map(|file| {
                        let name = file.filename.into_bytes();
                        remote::is_plain_name(&name).then(|| Entry {
                            name,
                            attributes: attributes(&file.attrs),
                        })
                    }));
                }
                Err(Raw::Status(status)) if status.status_code == StatusCode::Eof => break Ok(()),
                Err(error) => break Err(error.into()),
            }
        };
        let _ = dir.close().await;
        result.map(|()| entries)
    }

    /// Follows links.
    pub async fn stat(&self, path: &[u8]) -> Result<Attributes, Error> {
        Ok(attributes(&self.0.raw.stat(path.to_vec()).await?.attrs))
    }

    /// Of a link itself.
    pub async fn lstat(&self, path: &[u8]) -> Result<Attributes, Error> {
        Ok(attributes(&self.0.raw.lstat(path.to_vec()).await?.attrs))
    }

    /// Copies a file of the server into `out` and returns its length.
    pub async fn download(
        &self,
        path: &[u8],
        out: &mut (impl AsyncWrite + Unpin),
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        let file = self.open(path, OpenFlags::READ).await?;
        // A file may say that it is empty and still have content, such as in /proc.
        let hint = match self.0.raw.fstat(file.handle.clone()).await {
            Ok(attrs) => attrs.attrs.size.unwrap_or(0),
            Err(_) => 0,
        };
        let result = transfer::read_all(&file, self.0.read_chunk, hint, out, progress).await;
        // The first failure is the one to report.
        let closed = file.close().await;
        result.and_then(|length| closed.map(|()| length))
    }

    /// Writes `input` into a file of the server, which it creates or empties, and
    /// returns the length. With `new_only` an existing file is an error.
    pub async fn upload(
        &self,
        path: &[u8],
        input: &mut (impl AsyncRead + Unpin),
        new_only: bool,
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        let mut flags = OpenFlags::WRITE | OpenFlags::CREATE;
        flags |= if new_only {
            OpenFlags::EXCLUDE
        } else {
            OpenFlags::TRUNCATE
        };
        let file = self.open(path, flags).await?;
        let result = transfer::write_all(&file, self.0.write_chunk, input, progress).await;
        // Closing is what reports some errors, such as a full disk.
        let closed = file.close().await;
        result.and_then(|length| closed.map(|()| length))
    }

    /// Writes `input` into a new file, which fails if it exists; with
    /// `private` it is made readable for its owner only from the start.
    pub async fn upload_new(
        &self,
        path: &[u8],
        input: &mut (impl AsyncRead + Unpin),
        private: bool,
        progress: &mut (dyn FnMut(u64) + Send),
    ) -> Result<u64, Error> {
        let attrs = FileAttributes {
            permissions: private.then_some(0o600),
            ..FileAttributes::empty()
        };
        let flags = OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::EXCLUDE;
        let handle = self.0.raw.open(path.to_vec(), flags, attrs).await?.handle;
        let file = Arc::new(Handle::new(self, handle));
        let result = transfer::write_all(&file, self.0.write_chunk, input, progress).await;
        let closed = file.close().await;
        result.and_then(|length| closed.map(|()| length))
    }

    /// Creates a folder.
    pub async fn make_dir(&self, path: &[u8]) -> Result<(), Error> {
        self.0
            .raw
            .mkdir(path.to_vec(), FileAttributes::empty())
            .await?;
        Ok(())
    }

    pub async fn remove(&self, path: &[u8]) -> Result<(), Error> {
        self.0.raw.remove(path.to_vec()).await?;
        Ok(())
    }

    /// An empty folder.
    pub async fn remove_dir(&self, path: &[u8]) -> Result<(), Error> {
        self.0.raw.rmdir(path.to_vec()).await?;
        Ok(())
    }

    /// Fails if `to` exists (SFTP version 3).
    pub async fn rename(&self, from: &[u8], to: &[u8]) -> Result<(), Error> {
        self.0.raw.rename(from.to_vec(), to.to_vec()).await?;
        Ok(())
    }

    /// Renames onto `to` in one step, replacing it; `false` if the server
    /// does not offer posix-rename@openssh.com.
    pub async fn posix_rename(&self, from: &[u8], to: &[u8]) -> Result<bool, Error> {
        if !self.0.posix_rename {
            return Ok(false);
        }
        self.0.raw.posix_rename(from.to_vec(), to.to_vec()).await?;
        Ok(true)
    }

    /// The bits of the permissions, `0o7777` at most.
    pub async fn set_mode(&self, path: &[u8], mode: u32) -> Result<(), Error> {
        let attrs = FileAttributes {
            permissions: Some(mode & 0o7777),
            ..FileAttributes::empty()
        };
        self.0.raw.setstat(path.to_vec(), attrs).await?;
        Ok(())
    }

    /// User and group by number, of a link itself, if the server says.
    pub async fn owner(&self, path: &[u8]) -> Result<Option<(u32, u32)>, Error> {
        let attrs = self.0.raw.lstat(path.to_vec()).await?.attrs;
        Ok(attrs.uid.zip(attrs.gid))
    }

    pub async fn set_owner(&self, path: &[u8], owner: (u32, u32)) -> Result<(), Error> {
        let attrs = FileAttributes {
            uid: Some(owner.0),
            gid: Some(owner.1),
            ..FileAttributes::empty()
        };
        self.0.raw.setstat(path.to_vec(), attrs).await?;
        Ok(())
    }

    /// Sets the time of the last change, and the time of the last access with it,
    /// because the protocol only knows both together.
    pub async fn set_modified(&self, path: &[u8], seconds: u32) -> Result<(), Error> {
        let attrs = FileAttributes {
            atime: Some(seconds),
            mtime: Some(seconds),
            ..FileAttributes::empty()
        };
        self.0.raw.setstat(path.to_vec(), attrs).await?;
        Ok(())
    }

    async fn open(&self, path: &[u8], flags: OpenFlags) -> Result<Arc<Handle>, Error> {
        let raw = &self.0.raw;
        let handle = raw
            .open(path.to_vec(), flags, FileAttributes::empty())
            .await?
            .handle;
        Ok(Arc::new(Handle::new(self, handle)))
    }
}

fn attributes(attrs: &FileAttributes) -> Attributes {
    Attributes {
        kind: Kind::of_mode(attrs.permissions),
        size: attrs.size,
        modified: attrs.mtime,
        mode: attrs.permissions,
    }
}

/// An open file or directory of the server.
struct Handle {
    client: Client,
    handle: SftpHandle,
    closed: std::sync::atomic::AtomicBool,
}

impl Handle {
    fn new(client: &Client, handle: SftpHandle) -> Self {
        Self {
            client: client.clone(),
            handle,
            closed: false.into(),
        }
    }

    async fn close(&self) -> Result<(), Error> {
        self.closed
            .store(true, std::sync::atomic::Ordering::Release);
        self.client.0.raw.close(self.handle.clone()).await?;
        Ok(())
    }
}

impl Drop for Handle {
    /// Work that was cancelled leaves it open; the server has a limit for that.
    fn drop(&mut self) {
        if !*self.closed.get_mut() {
            let (client, handle) = (self.client.clone(), self.handle.clone());
            crate::io::spawn(async move {
                let _ = client.0.raw.close(handle).await;
            });
        }
    }
}

impl ReadAt for Handle {
    async fn read_at(&self, offset: u64, length: u32) -> Result<Option<Vec<u8>>, Error> {
        match self
            .client
            .0
            .raw
            .read(self.handle.clone(), offset, length)
            .await
        {
            Ok(data) => Ok(Some(data.data)),
            Err(Raw::Status(status)) if status.status_code == StatusCode::Eof => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

impl WriteAt for Handle {
    async fn write_at(&self, offset: u64, data: Vec<u8>) -> Result<(), Error> {
        self.client
            .0
            .raw
            .write(self.handle.clone(), offset, data)
            .await?;
        Ok(())
    }
}

// Their servers, files and signals are those of Unix; on Windows they run
// once the parts they test are there (docs/PORTING.md).
#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{MetadataExt, symlink};
    use std::path::Path;

    use super::*;
    use crate::io::tests::block_on;

    const SERVER: &str = if cfg!(target_os = "macos") {
        "/usr/libexec/sftp-server"
    } else {
        "/usr/lib/openssh/sftp-server"
    };

    fn scratch(name: &str) -> lotse_core::testdir::TestDir {
        lotse_core::testdir::TestDir::new(&format!("st-sftp-{name}"))
    }

    fn bytes(path: &Path) -> Vec<u8> {
        path.as_os_str().as_bytes().to_vec()
    }

    /// A name with a line break and a control character, and with a byte that
    /// is no UTF-8 where the system takes such names; APFS of macOS does not.
    const ODD: &[u8] = if cfg!(target_os = "macos") {
        b"odd\x1b[31m\nname"
    } else {
        b"odd\xff\x1b[31m\nname"
    };

    async fn connect() -> Client {
        Client::connect(&[SERVER.to_owned(), "-e".to_owned()])
            .await
            .expect("server")
    }

    /// Run with: scripts/ui-test.sh. Needs openssh-sftp-server, which speaks
    /// directly on its input and output; no network and no login are involved.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn files_of_a_real_server() {
        let dir = scratch("files");
        std::fs::write(dir.join("plain.txt"), b"hello").expect("write");
        std::fs::create_dir(dir.join("sub")).expect("mkdir");
        symlink("plain.txt", dir.join("link")).expect("symlink");
        symlink("nowhere", dir.join("dangling")).expect("symlink");
        let odd = std::ffi::OsStr::from_bytes(ODD);
        std::fs::write(dir.join(odd), b"").expect("write");
        let content: Vec<u8> = (0..3_000_000_u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(dir.join("big"), &content).expect("write");
        let expected = content.clone();
        // The temporary folder of macOS is behind a link, which the server follows.
        let root = std::fs::canonicalize(&*dir).expect("path");
        block_on(async move {
            let client = connect().await;
            assert!(client.0.read_chunk > SAFE_CHUNK && client.0.write_chunk > SAFE_CHUNK);
            assert_eq!(
                client.real_path(&bytes(&root.join("sub/.."))).await,
                Ok(bytes(&root))
            );
            let mut entries = client.list(&bytes(&root)).await.expect("list");
            entries.sort_by(|a, b| a.name.cmp(&b.name));
            let names: Vec<&[u8]> = entries.iter().map(|e| &e.name[..]).collect();
            let all: [&[u8]; 6] = [b"big", b"dangling", b"link", ODD, b"plain.txt", b"sub"];
            assert_eq!(names, all);
            let kinds: Vec<Kind> = entries.iter().map(|e| e.attributes.kind).collect();
            use Kind::{Directory, File, Link};
            assert_eq!(kinds, [File, Link, Link, File, File, Directory]);
            assert_eq!(entries[0].attributes.size, Some(3_000_000));
            assert!(
                entries[4]
                    .attributes
                    .modified
                    .is_some_and(|t| t > 1_700_000_000)
            );
            // Links are followed only when asked for.
            let link = bytes(&root.join("link"));
            assert_eq!(client.lstat(&link).await.expect("lstat").kind, Link);
            assert_eq!(client.stat(&link).await.expect("stat").kind, File);
            assert_eq!(
                client.stat(&bytes(&root.join("dangling"))).await,
                Err(Error::NotFound)
            );
            assert_eq!(
                client.list(&bytes(&root.join("none"))).await,
                Err(Error::NotFound)
            );
            assert!(client.list(&bytes(&root.join("plain.txt"))).await.is_err());

            let mut out = Vec::new();
            let mut steps = Vec::new();
            let big = bytes(&root.join("big"));
            let length = client
                .download(&big, &mut out, &mut |n| steps.push(n))
                .await;
            assert_eq!(length, Ok(3_000_000));
            assert!(out == expected);
            assert!(steps.len() > 3 && steps.is_sorted() && steps.last() == Some(&3_000_000));
            let mut out = Vec::new();
            let none = bytes(&root.join("none"));
            assert_eq!(
                client.download(&none, &mut out, &mut |_| ()).await,
                Err(Error::NotFound)
            );

            let copy = bytes(&root.join("copy"));
            let sent = client
                .upload(&copy, &mut &expected[..], true, &mut |_| ())
                .await;
            assert_eq!(sent, Ok(3_000_000));
            assert!(std::fs::read(root.join("copy")).expect("read") == expected);
            // Only a new file was asked for.
            let again = client
                .upload(&copy, &mut &b"x"[..], true, &mut |_| ())
                .await;
            assert!(again.is_err());
            assert_eq!(
                std::fs::metadata(root.join("copy")).expect("stat").len(),
                3_000_000
            );
            assert_eq!(
                client
                    .upload(&copy, &mut &b"short"[..], false, &mut |_| ())
                    .await,
                Ok(5)
            );
            assert_eq!(std::fs::read(root.join("copy")).expect("read"), b"short");
            client
                .set_modified(&copy, 1_600_000_000)
                .await
                .expect("time");
            assert_eq!(
                std::fs::metadata(root.join("copy")).expect("stat").mtime(),
                1_600_000_000
            );
        });
    }

    /// Files in /proc claim to be empty.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_file_with_a_wrong_size_is_read_to_its_end() {
        block_on(async {
            let client = connect().await;
            let mut out = Vec::new();
            let length = client
                .download(b"/proc/self/status", &mut out, &mut |_| ())
                .await;
            assert_eq!(length, Ok(out.len() as u64));
            assert!(
                out.starts_with(b"Name:\tsftp-server"),
                "{:?}",
                String::from_utf8_lossy(&out)
            );
        });
    }

    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_large_directory_is_listed() {
        let dir = scratch("many");
        for i in 0..50_000 {
            std::fs::File::create(dir.join(format!("file-{i:05}"))).expect("create");
        }
        let root = dir.to_path_buf();
        block_on(async move {
            let client = connect().await;
            let start = std::time::Instant::now();
            let entries = client.list(&bytes(&root)).await.expect("list");
            assert_eq!(entries.len(), 50_000);
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "{:?}",
                start.elapsed()
            );
        });
    }

    /// The process ends with the last clone, and a process that is no server is
    /// an error with its own words, without control characters.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn the_process_ends_with_the_client() {
        let count = |name: &str| {
            let mine = std::process::id().to_string();
            let out = std::process::Command::new("ps")
                .args(["-A", "-o", "ppid=,args="])
                .output()
                .expect("ps");
            let text = String::from_utf8_lossy(&out.stdout);
            let children = text.lines().filter_map(|line| {
                let (parent, args) = line.trim_start().split_once(' ')?;
                (parent == mine).then_some(args)
            });
            children
                .map(|args| args.matches(name).count())
                .sum::<usize>()
        };
        let children = || count("sftp-server");
        block_on(async {
            let client = connect().await;
            let clone = client.clone();
            assert_eq!(children(), 1);
            drop(client);
            assert!(clone.real_path(b".").await.is_ok());
            drop(clone);
            let end = std::time::Instant::now() + Duration::from_secs(5);
            while children() > 0 {
                assert!(std::time::Instant::now() < end, "the server is still there");
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            // A process that does not end by itself is ended.
            let stubborn = format!("{SERVER}; exec sleep 61");
            let argv = ["sh", "-c", &stubborn].map(str::to_owned);
            let client = Client::connect(&argv).await.expect("server");
            drop(client);
            tokio::time::sleep(Duration::from_secs(1)).await;
            assert_eq!(count("sleep 61"), 1);
            let end = std::time::Instant::now() + Duration::from_secs(8);
            while count("sleep 61") > 0 {
                assert!(
                    std::time::Instant::now() < end,
                    "the process is still there"
                );
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            let argv = ["sh", "-c", "printf 'no \\033[31mway\\n' >&2; exit 3"].map(str::to_owned);
            let error = Client::connect(&argv).await.err().expect("error");
            assert_eq!(error, Error::Process("no \u{fffd}[31mway".to_owned()));
            // A process that says more than is kept goes on.
            let noisy = format!("head -c 300000 /dev/zero >&2; exec {SERVER} -l DEBUG3 -e");
            let argv = ["sh", "-c", &noisy].map(str::to_owned);
            let client = Client::connect(&argv).await.expect("server");
            for _ in 0..200 {
                assert!(client.real_path(b".").await.is_ok());
            }
            drop(client);
            let argv = ["true".to_owned()];
            assert_eq!(Client::connect(&argv).await.err(), Some(Error::Closed));
            let argv = ["lotse-no-such-program".to_owned()];
            assert!(matches!(
                Client::connect(&argv).await.err(),
                Some(Error::Local(_))
            ));
        });
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Copies files and whole folders between this computer and a server. Runs on the
//! runtime of `crate::io`; whoever started it hears of it through events.
//!
//! The server is not trusted: its names must be single components, links inside
//! a folder are never followed, what it sends is limited, and a download is
//! written to a hidden file next to its target and renamed when it is complete.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

use lotse_core::remote::{self, Kind};
use tokio::sync::{mpsc, oneshot};

use crate::i18n::gettext;
use crate::sftp::{Client, Error};

/// Folders below folders. Deeper trees are refused: a server can invent them.
const MAX_DEPTH: usize = 64;
/// Files and folders of one transfer.
const MAX_STEPS: usize = 200_000;
/// Bytes of names and paths that the plan of one transfer may hold.
const MAX_PLAN_BYTES: usize = 64 << 20;
/// The longest path of the server that is used.
const MAX_PATH: usize = 4096;
/// How often progress is reported at most.
const REPORT_EVERY: Duration = Duration::from_millis(100);

/// Transfers that are running, or being taken down after a cancel.
static RUNNING: AtomicUsize = AtomicUsize::new(0);

struct Running;

impl Running {
    fn begin() -> Self {
        RUNNING.fetch_add(1, Ordering::AcqRel);
        Self
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Waits until cancelled transfers have removed their half files, for a limited
/// time. For the end of the program, after the main loop: it blocks.
pub fn wait_idle(limit: Duration) {
    let end = Instant::now() + limit;
    while RUNNING.load(Ordering::Acquire) > 0 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Something of the server that the user chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The folder it is in.
    pub folder: Vec<u8>,
    pub name: Vec<u8>,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Into a folder of this computer, which the user chose and which exists.
    Download { items: Vec<Item>, into: PathBuf },
    /// Into a folder of the server.
    Upload { files: Vec<PathBuf>, into: Vec<u8> },
    /// A file that was opened from the server and changed here, back under
    /// its name in its folder of the server: the user has said yes to
    /// replacing it.
    WriteBack {
        file: PathBuf,
        into: Vec<u8>,
        name: Vec<u8>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Overwrite,
    OverwriteAll,
    Skip,
    SkipAll,
    Cancel,
}

pub enum Event {
    /// All bytes of the transfer so far, of how many, and the file at work, for
    /// showing.
    Progress {
        name: String,
        bytes: u64,
        total: u64,
    },
    /// A file exists where one is to be written. The transfer waits.
    Ask {
        name: String,
        reply: oneshot::Sender<Answer>,
    },
    /// A file of the server cannot be replaced through a temporary file
    /// (the folder takes no new file, or the file is a link): may it be
    /// overwritten in place? Asked once per transfer.
    AskDirect {
        name: String,
        why: Why,
        reply: oneshot::Sender<bool>,
    },
    /// A hidden file of this transfer that stays on the server: its removal
    /// after a cancel failed, or the old file of a replace is under this
    /// name. Sent also after the transfer was cancelled.
    LeftBehind { name: String },
}

/// Why a file of the server cannot be replaced through a temporary file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// It is a symbolic link.
    Link,
    /// Its folder takes no new file.
    NoNewFile,
    /// Its folder does not let another file take its place (a sticky
    /// folder with a file of somebody else).
    NoReplace,
}

/// How a transfer ended.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    pub files: u64,
    pub bytes: u64,
    /// Links are not followed, and neither are devices and the like copied.
    pub skipped_links: u64,
    /// Names of the server that cannot be names here.
    pub skipped_names: u64,
    /// Files that the user chose to keep.
    pub kept: u64,
    pub failed: u64,
    pub first_error: Option<Error>,
    pub cancelled: bool,
    /// What did not go as asked although the files arrived: permissions or
    /// owner that could not be kept, a temporary file left on the server.
    pub notes: Vec<String>,
}

/// A folder of the server and the one of this computer that belongs to it.
struct Pair {
    remote: Vec<u8>,
    local: PathBuf,
}

enum Step {
    /// Create the folder of this computer, by its number.
    LocalFolder(usize),
    RemoteFolder(usize),
    Get {
        folder: usize,
        name: Vec<u8>,
        size: u64,
        modified: Option<u32>,
    },
    Put {
        folder: usize,
        from: PathBuf,
        name: Vec<u8>,
        size: u64,
        modified: Option<u32>,
        /// The user chose this file itself; below a folder links are not opened.
        chosen: bool,
    },
}

/// What a transfer is going to do. Every file names its folder by number, so
/// that a long path is held once however many files are in it.
#[derive(Default)]
struct Plan {
    folders: Vec<Pair>,
    steps: Vec<Step>,
    bytes: usize,
}

impl Plan {
    fn spend(&mut self, bytes: usize) -> Result<(), Error> {
        self.bytes = self.bytes.saturating_add(bytes).saturating_add(64);
        if self.bytes > MAX_PLAN_BYTES {
            return Err(Error::TooMuch);
        }
        Ok(())
    }

    fn folder(&mut self, remote: Vec<u8>, local: PathBuf) -> Result<usize, Error> {
        if remote.len() > MAX_PATH {
            return Err(Error::TooMuch);
        }
        self.spend(remote.len() + local.as_os_str().len())?;
        self.folders.push(Pair { remote, local });
        Ok(self.folders.len() - 1)
    }

    fn step(&mut self, step: Step) -> Result<(), Error> {
        if self.steps.len() >= MAX_STEPS {
            return Err(Error::TooMuch);
        }
        self.spend(match &step {
            Step::Get { name, .. } => name.len(),
            Step::Put { name, from, .. } => name.len() + from.as_os_str().len(),
            Step::LocalFolder(_) | Step::RemoteFolder(_) => 0,
        })?;
        self.steps.push(step);
        Ok(())
    }
}

#[derive(PartialEq)]
enum Policy {
    Ask,
    Always,
    Never,
}

struct Run {
    client: Client,
    events: mpsc::UnboundedSender<Event>,
    summary: Summary,
    policy: Policy,
    /// The answer to `Event::AskDirect`, once given.
    direct: Option<bool>,
    /// For each kind of note the first file and how many there were, so
    /// that a large folder gives one line per kind.
    notes: std::collections::BTreeMap<Note, (String, u64)>,
    total: u64,
    reported: Instant,
}

/// A path of this computer, for showing: it may hold a name of the server.
fn shown(path: &Path) -> String {
    remote::display(path.as_os_str().as_encoded_bytes())
}

fn below(folders: &[Vec<u8>], path: &[u8]) -> bool {
    folders.iter().any(|folder| {
        path.strip_prefix(folder.as_slice())
            .is_some_and(|rest| rest.is_empty() || rest[0] == b'/')
    })
}

/// Runs a transfer to its end. Dropping the future cancels it; what was being
/// written then is removed.
pub async fn run(
    client: Client,
    request: Request,
    events: mpsc::UnboundedSender<Event>,
) -> Summary {
    // First, so that it is dropped last: after the half file is removed.
    let _running = Running::begin();
    let mut run = Run {
        client,
        events,
        summary: Summary::default(),
        policy: Policy::Ask,
        direct: None,
        notes: Default::default(),
        total: 0,
        reported: Instant::now(),
    };
    let mut plan = Plan::default();
    let planned = match request {
        Request::Download { items, into } => run.plan_download(&items, &into, &mut plan).await,
        Request::Upload { files, into } => run.plan_upload(&files, &into, &mut plan).await,
        Request::WriteBack { file, into, name } => {
            run.policy = Policy::Always;
            run.plan_write_back(file, &into, name, &mut plan).await
        }
    };
    if let Err(error) = planned {
        run.failed(error);
        return run.finish();
    }
    let Plan { folders, steps, .. } = plan;
    run.total = steps
        .iter()
        .fold(0, |sum: u64, step| sum.saturating_add(step.size()));
    // Folders that could not be used. Nothing is written below them: where a
    // link stands in place of a folder, it would lead elsewhere.
    let mut refused_local: Vec<PathBuf> = Vec::new();
    let mut refused_remote: Vec<Vec<u8>> = Vec::new();
    for step in steps {
        let skip = match &step {
            Step::LocalFolder(folder) | Step::Get { folder, .. } => {
                let path = &folders[*folder].local;
                refused_local
                    .iter()
                    .any(|refused| path.starts_with(refused))
            }
            Step::RemoteFolder(folder) | Step::Put { folder, .. } => {
                below(&refused_remote, &folders[*folder].remote)
            }
        };
        if skip {
            run.total = run.total.saturating_sub(step.size());
            continue;
        }
        let result = match step {
            Step::LocalFolder(folder) => {
                let path = &folders[folder].local;
                let made = local_folder(path).await;
                if made.is_err() {
                    refused_local.push(path.clone());
                }
                made
            }
            Step::RemoteFolder(folder) => {
                let path = &folders[folder].remote;
                let made = run.remote_folder(path).await;
                if made.is_err() {
                    refused_remote.push(path.clone());
                }
                made
            }
            Step::Get {
                folder,
                name,
                size,
                modified,
            } => run.get(&folders[folder], &name, size, modified).await,
            Step::Put {
                folder,
                from,
                name,
                size,
                modified,
                chosen,
            } => {
                let to = remote::join(&folders[folder].remote, &name);
                run.put(&from, &to, size, modified, chosen).await
            }
        };
        match result {
            Ok(()) => {}
            // Without the connection nothing else can work.
            Err(Stop::Failed(error @ (Error::Closed | Error::Timeout))) => {
                run.failed(error);
                break;
            }
            Err(Stop::Failed(error)) => run.failed(error),
            Err(Stop::Cancelled) => {
                run.summary.cancelled = true;
                break;
            }
        }
    }
    run.finish()
}

enum Stop {
    Failed(Error),
    Cancelled,
}

/// What did not go as asked although a file arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Note {
    Mode,
    Owner,
    /// FTP does not tell the owner.
    OwnerUnknown,
    OldNotRemoved,
}

impl Note {
    fn text(self, name: &str, more: u64) -> String {
        let text = match self {
            Self::Mode => gettext("The permissions of “{name}” could not be kept."),
            Self::Owner => gettext(
                "The owner of “{name}” could not be kept; the file now belongs to the user of the connection.",
            ),
            Self::OwnerUnknown => gettext(
                "The server does not tell the owner of “{name}”; the file now belongs to the user of the connection.",
            ),
            Self::OldNotRemoved => {
                gettext("The old file could not be removed from the server: “{name}”.")
            }
        };
        let text = text.replace("{name}", name);
        if more == 0 {
            return text;
        }
        let also =
            gettext("The same for {count} more files.").replace("{count}", &more.to_string());
        format!("{text} {also}")
    }
}

impl From<Error> for Stop {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

impl From<std::io::Error> for Stop {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(local(error))
    }
}

impl Step {
    fn size(&self) -> u64 {
        match self {
            Self::Get { size, .. } | Self::Put { size, .. } => *size,
            Self::LocalFolder(_) | Self::RemoteFolder(_) => 0,
        }
    }
}

fn local(error: std::io::Error) -> Error {
    Error::Local(error.to_string())
}

/// Makes sure that a folder of this computer exists and is a folder itself, not
/// a link to one: a link could lead a download anywhere.
async fn local_folder(path: &Path) -> Result<(), Stop> {
    match tokio::fs::symlink_metadata(path).await {
        Ok(found) if found.is_dir() => Ok(()),
        Ok(_) => Err(Stop::Failed(Error::Local(format!(
            "{}: {}",
            shown(path),
            crate::i18n::gettext("exists and is not a folder")
        )))),
        Err(_) => Ok(tokio::fs::create_dir(path).await?),
    }
}

impl Run {
    fn failed(&mut self, error: Error) {
        self.summary.failed += 1;
        self.summary.first_error.get_or_insert(error);
    }

    async fn plan_download(
        &mut self,
        items: &[Item],
        into: &Path,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        for item in items {
            let path = remote::join(&item.folder, &item.name);
            let Some(name) = remote::local_name(&item.name) else {
                self.summary.skipped_names += 1;
                continue;
            };
            // The user chose this one by name, so a link is followed here, once.
            let found = match item.kind {
                Kind::Link => self.client.stat(&path).await,
                _ => self.client.lstat(&path).await,
            };
            let attributes = match found {
                Ok(attributes) => attributes,
                Err(error @ (Error::Closed | Error::Timeout)) => return Err(error),
                Err(error) => {
                    self.failed(error);
                    continue;
                }
            };
            match attributes.kind {
                Kind::File => {
                    let folder = plan.folder(item.folder.clone(), into.to_owned())?;
                    plan.step(Step::Get {
                        folder,
                        name: item.name.clone(),
                        size: attributes.size.unwrap_or(0),
                        modified: attributes.modified,
                    })?;
                }
                Kind::Directory => {
                    let folder = plan.folder(path, into.join(name))?;
                    self.plan_folder(folder, plan).await?;
                }
                Kind::Link | Kind::Other => self.summary.skipped_links += 1,
            }
        }
        Ok(())
    }

    /// Lists a folder of the server and all folders below it, without recursion,
    /// so that a deep tree cannot use up the stack.
    async fn plan_folder(&mut self, folder: usize, plan: &mut Plan) -> Result<(), Error> {
        let mut open = vec![(folder, 0_usize)];
        while let Some((folder, depth)) = open.pop() {
            if depth > MAX_DEPTH {
                return Err(Error::TooMuch);
            }
            plan.step(Step::LocalFolder(folder))?;
            let listed = self.client.list(&plan.folders[folder].remote).await;
            let entries = match listed {
                Ok(entries) => entries,
                Err(error @ (Error::Closed | Error::Timeout | Error::TooMuch)) => {
                    return Err(error);
                }
                Err(error) => {
                    self.failed(error);
                    continue;
                }
            };
            for entry in entries {
                // The listing only holds plain names; this turns them into names
                // of this computer.
                let Some(name) = remote::local_name(&entry.name) else {
                    self.summary.skipped_names += 1;
                    continue;
                };
                match entry.attributes.kind {
                    Kind::File => plan.step(Step::Get {
                        folder,
                        name: entry.name,
                        size: entry.attributes.size.unwrap_or(0),
                        modified: entry.attributes.modified,
                    })?,
                    Kind::Directory => {
                        let pair = &plan.folders[folder];
                        let (remote, local) = (
                            remote::join(&pair.remote, &entry.name),
                            pair.local.join(name),
                        );
                        open.push((plan.folder(remote, local)?, depth + 1));
                    }
                    // Never followed: a link may lead out of the folder, and the
                    // server decides where.
                    Kind::Link | Kind::Other => self.summary.skipped_links += 1,
                }
            }
        }
        Ok(())
    }

    async fn plan_write_back(
        &mut self,
        from: PathBuf,
        into: &[u8],
        name: Vec<u8>,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        if !remote::is_plain_name(&name) {
            return Err(Error::Protocol);
        }
        let folder = plan.folder(into.to_vec(), PathBuf::new())?;
        let found = tokio::fs::symlink_metadata(&from).await.map_err(local)?;
        if !found.is_file() {
            return Err(Error::NotFound);
        }
        let since = found
            .modified()
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok());
        plan.step(Step::Put {
            folder,
            from,
            name,
            size: found.len(),
            modified: since.and_then(|d| u32::try_from(d.as_secs()).ok()),
            chosen: false,
        })
    }

    async fn plan_upload(
        &mut self,
        files: &[PathBuf],
        into: &[u8],
        plan: &mut Plan,
    ) -> Result<(), Error> {
        let root = plan.folder(into.to_vec(), PathBuf::new())?;
        // What the user chose is followed if it is a link; what is below is not.
        let mut open: Vec<(PathBuf, usize, usize, bool)> = files
            .iter()
            .rev()
            .map(|file| (file.clone(), root, 0, true))
            .collect();
        while let Some((from, folder, depth, chosen)) = open.pop() {
            if depth > MAX_DEPTH {
                return Err(Error::TooMuch);
            }
            let name = from
                .file_name()
                .map(|name| name.as_encoded_bytes().to_vec());
            let Some(name) = name.filter(|name| remote::is_plain_name(name)) else {
                self.summary.skipped_names += 1;
                continue;
            };
            let found = if chosen {
                tokio::fs::metadata(&from).await
            } else {
                tokio::fs::symlink_metadata(&from).await
            };
            let found = match found {
                Ok(found) => found,
                Err(error) => {
                    self.failed(local(error));
                    continue;
                }
            };
            if found.is_file() {
                let since = found
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok());
                plan.step(Step::Put {
                    folder,
                    from,
                    name,
                    size: found.len(),
                    modified: since.and_then(|d| u32::try_from(d.as_secs()).ok()),
                    chosen,
                })?;
            } else if found.is_dir() {
                let to = remote::join(&plan.folders[folder].remote, &name);
                let below = plan.folder(to, PathBuf::new())?;
                plan.step(Step::RemoteFolder(below))?;
                let mut entries = match tokio::fs::read_dir(&from).await {
                    Ok(entries) => entries,
                    Err(error) => {
                        self.failed(local(error));
                        continue;
                    }
                };
                let mut inside = Vec::new();
                while let Ok(Some(entry)) = entries.next_entry().await {
                    let path = entry.path();
                    plan.spend(path.as_os_str().len())?;
                    inside.push(path);
                }
                inside.sort();
                // Reversed, so that they are taken in order.
                open.extend(
                    inside
                        .into_iter()
                        .rev()
                        .map(|path| (path, below, depth + 1, false)),
                );
            } else {
                self.summary.skipped_links += 1;
            }
        }
        Ok(())
    }

    async fn remote_folder(&mut self, path: &[u8]) -> Result<(), Stop> {
        match self.client.lstat(path).await {
            Ok(found) if found.kind == Kind::Directory => Ok(()),
            Ok(_) => Err(Stop::Failed(Error::Server(format!(
                "{}: {}",
                remote::display(path),
                crate::i18n::gettext("exists and is not a folder")
            )))),
            Err(Error::NotFound) => Ok(self.client.make_dir(path).await?),
            Err(error) => Err(error.into()),
        }
    }

    /// Whether to write a file that exists. Asks unless the user has answered
    /// for all files.
    async fn may_replace(&mut self, name: &str) -> Result<bool, Stop> {
        let answer = match self.policy {
            Policy::Always => return Ok(true),
            Policy::Never => Answer::Skip,
            Policy::Ask => {
                let (reply, answer) = oneshot::channel();
                let name = name.to_owned();
                let _ = self.events.send(Event::Ask { name, reply });
                // Nobody is there to answer: nothing is overwritten.
                answer.await.unwrap_or(Answer::Cancel)
            }
        };
        match answer {
            Answer::Overwrite => Ok(true),
            Answer::OverwriteAll => {
                self.policy = Policy::Always;
                Ok(true)
            }
            Answer::Skip | Answer::SkipAll => {
                if answer == Answer::SkipAll {
                    self.policy = Policy::Never;
                }
                self.summary.kept += 1;
                Ok(false)
            }
            Answer::Cancel => Err(Stop::Cancelled),
        }
    }

    fn report(&mut self, name: &str, bytes: u64, force: bool) {
        if force || self.reported.elapsed() >= REPORT_EVERY {
            self.reported = Instant::now();
            let _ = self.events.send(Event::Progress {
                name: name.to_owned(),
                bytes,
                // The size was a claim; never show more than everything.
                total: self.total.max(bytes),
            });
        }
    }

    /// Reports from inside a copy, which cannot borrow this.
    fn progress(&self, shown: &str) -> impl FnMut(u64) + use<> {
        let (events, total, before) = (self.events.clone(), self.total, self.summary.bytes);
        let mut reported = Instant::now();
        let name = shown.to_owned();
        move |bytes: u64| {
            if reported.elapsed() >= REPORT_EVERY {
                reported = Instant::now();
                let bytes = before.saturating_add(bytes);
                let _ = events.send(Event::Progress {
                    name: name.clone(),
                    bytes,
                    total: total.max(bytes),
                });
            }
        }
    }

    fn finished(&mut self, shown: &str, size: u64, length: u64) {
        self.summary.files += 1;
        self.summary.bytes = self.summary.bytes.saturating_add(length);
        self.total = self.total.saturating_sub(size).saturating_add(length);
        self.report(shown, self.summary.bytes, true);
    }

    async fn get(
        &mut self,
        pair: &Pair,
        name: &[u8],
        size: u64,
        modified: Option<u32>,
    ) -> Result<(), Stop> {
        let Some(local_name) = remote::local_name(name) else {
            self.summary.skipped_names += 1;
            return Ok(());
        };
        let from = remote::join(&pair.remote, name);
        let target = pair.local.join(&local_name);
        let shown_name = remote::display(name);
        match tokio::fs::symlink_metadata(&target).await {
            Ok(found) if found.is_dir() => {
                return Err(Stop::Failed(Error::Local(format!(
                    "{}: {}",
                    shown(&target),
                    crate::i18n::gettext("is a folder")
                ))));
            }
            Ok(_) => {
                if !self.may_replace(&shown_name).await? {
                    self.total = self.total.saturating_sub(size);
                    return Ok(());
                }
            }
            Err(_) => {}
        }
        let (part, file) = create_part(&pair.local, name).await?;
        let mut file = tokio::io::BufWriter::new(file);
        let mut progress = self.progress(&shown_name);
        let client = self.client.clone();
        let length = client.download(&from, &mut file, &mut progress).await?;
        use tokio::io::AsyncWriteExt;
        file.flush().await?;
        let file = file.into_inner().into_std().await;
        if let Some(seconds) = modified {
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(u64::from(seconds));
            // Not every file system keeps times; the content is what counts.
            let _ = file.set_modified(time);
        }
        drop(file);
        tokio::fs::rename(&part.0, &target).await?;
        part.keep();
        self.finished(&shown_name, size, length);
        Ok(())
    }

    async fn put(
        &mut self,
        from: &Path,
        to: &[u8],
        size: u64,
        modified: Option<u32>,
        chosen: bool,
    ) -> Result<(), Stop> {
        let name = to.rsplit(|&byte| byte == b'/').next().unwrap_or(to);
        let shown_name = remote::display(name);
        let exists = match self.client.lstat(to).await {
            Ok(found) if found.kind == Kind::Directory => {
                return Err(Stop::Failed(Error::Server(format!(
                    "{}: {}",
                    remote::display(to),
                    crate::i18n::gettext("is a folder")
                ))));
            }
            Ok(_) => true,
            Err(Error::NotFound) => false,
            Err(error) => return Err(error.into()),
        };
        if exists && !self.may_replace(&shown_name).await? {
            self.total = self.total.saturating_sub(size);
            return Ok(());
        }
        let mut options = tokio::fs::OpenOptions::new();
        options.read(true);
        if !chosen {
            // It was a file when the folder was read; a link that took its
            // place since is not followed, and a pipe does not block.
            options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let mut file = options.open(from).await?;
        // Not a pipe or a device that took the place of the file.
        if !file.metadata().await?.is_file() {
            self.summary.skipped_links += 1;
            self.total = self.total.saturating_sub(size);
            return Ok(());
        }
        if exists {
            return self
                .replace(&mut file, to, size, modified, &shown_name)
                .await;
        }
        // A file that appeared since the question is not overwritten unasked.
        self.put_new(&mut file, to, size, modified, &shown_name)
            .await
    }

    /// Replaces a file of the server: the new content goes into a hidden
    /// file next to it, made readable for the owner only, which takes the
    /// owner (where the server lets it) and the permissions of the old one
    /// and is then renamed onto it. If anything breaks off before, the old
    /// file is as it was. Where no such file can be made, the old one is a
    /// link, or the folder does not let it be replaced by another file, the
    /// user is asked once whether to overwrite in place.
    async fn replace(
        &mut self,
        file: &mut tokio::fs::File,
        to: &[u8],
        size: u64,
        modified: Option<u32>,
        shown_name: &str,
    ) -> Result<(), Stop> {
        let client = self.client.clone();
        let mut old = match client.lstat(to).await {
            Ok(old) => old,
            // Gone since the question: written as a new file.
            Err(Error::NotFound) => {
                return self.put_new(file, to, size, modified, shown_name).await;
            }
            Err(error) => return Err(error.into()),
        };
        if old.mode.is_none() {
            // FTP without MLST: the listing of the folder tells permissions
            // and links.
            if let Some(listed) = listed(&client, to).await {
                old = listed;
            }
        }
        if old.kind == Kind::Link {
            return self
                .direct(file, to, size, modified, shown_name, Why::Link)
                .await;
        }
        let part = part_name(to);
        // Before it is made: a cancel while it is made removes it as well.
        let mut guard = RemotePart::new(client.clone(), part.clone(), self.events.clone());
        // Private while it fills, so that no other user of the server reads
        // the new content; only where the old permissions are known and can
        // be given to it at the end.
        let private = old.mode.is_some();
        let mut progress = self.progress(shown_name);
        let length = match client.upload_new(&part, file, private, &mut progress).await {
            Ok(length) => length,
            Err(error @ (Error::Closed | Error::Timeout)) => return Err(guard.fail(error).await),
            Err(error) => match client.lstat(&part).await {
                // Not made: the folder takes no new file.
                Err(Error::NotFound) => {
                    guard.keep();
                    use tokio::io::AsyncSeekExt;
                    file.seek(std::io::SeekFrom::Start(0)).await?;
                    return self
                        .direct(file, to, size, modified, shown_name, Why::NoNewFile)
                        .await;
                }
                _ => return Err(guard.fail(error).await),
            },
        };
        // From here on it is not cancelled: a rename half done would leave
        // the old file under another name.
        guard.keep();
        let finish = Finish {
            client: client.clone(),
            part,
            to: to.to_vec(),
            old,
            modified,
            shown: shown_name.to_owned(),
            events: self.events.clone(),
        };
        let (done, outcome) = oneshot::channel();
        let running = Running::begin();
        tokio::spawn(async move {
            let _running = running;
            let result = finish.run().await;
            if let Err((_, _, left)) = done.send(result) {
                // Cancelled meanwhile: the panel still hears of it.
                for name in left {
                    let _ = finish.events.send(Event::LeftBehind { name });
                }
            }
        });
        let Ok((result, notes, left)) = outcome.await else {
            return Err(Stop::Failed(Error::Closed));
        };
        match result {
            Ok(()) => {}
            // The folder does not let the old file be replaced (a sticky
            // folder with a file of somebody else); it is as it was, and so
            // are its owner and permissions: the notes do not hold.
            Err(Swap::Untouched(Error::Denied)) => {
                use tokio::io::AsyncSeekExt;
                file.seek(std::io::SeekFrom::Start(0)).await?;
                return self
                    .direct(file, to, size, modified, shown_name, Why::NoReplace)
                    .await;
            }
            Err(Swap::Untouched(error) | Swap::Moved(error)) => {
                let error = match left.first() {
                    Some(name) => with_name_left(error, name),
                    None => error,
                };
                return Err(Stop::Failed(error));
            }
        }
        for (note, name) in notes {
            self.note(note, &name);
        }
        self.finished(shown_name, size, length);
        Ok(())
    }

    /// A file that does not exist on the server, created as new.
    async fn put_new(
        &mut self,
        file: &mut tokio::fs::File,
        to: &[u8],
        size: u64,
        modified: Option<u32>,
        shown_name: &str,
    ) -> Result<(), Stop> {
        let mut progress = self.progress(shown_name);
        let client = self.client.clone();
        let length = client.upload(to, file, true, &mut progress).await?;
        if let Some(seconds) = modified {
            // Some servers refuse; the content is what counts.
            let _ = client.set_modified(to, seconds).await;
        }
        self.finished(shown_name, size, length);
        Ok(())
    }

    fn note(&mut self, note: Note, name: &str) {
        self.notes
            .entry(note)
            .and_modify(|(_, count)| *count += 1)
            .or_insert_with(|| (name.to_owned(), 1));
    }

    /// The summary, with one note per kind.
    fn finish(mut self) -> Summary {
        for (note, (name, count)) in std::mem::take(&mut self.notes) {
            self.summary.notes.push(note.text(&name, count - 1));
        }
        self.summary
    }

    /// Overwrites a file in place, if the user agrees; else it stays.
    async fn direct(
        &mut self,
        file: &mut tokio::fs::File,
        to: &[u8],
        size: u64,
        modified: Option<u32>,
        shown_name: &str,
        why: Why,
    ) -> Result<(), Stop> {
        let agreed = match self.direct {
            Some(agreed) => agreed,
            None => {
                let (reply, answer) = oneshot::channel();
                let name = shown_name.to_owned();
                let _ = self.events.send(Event::AskDirect { name, why, reply });
                // Nobody is there to answer: nothing is overwritten.
                let agreed = answer.await.unwrap_or(false);
                self.direct = Some(agreed);
                agreed
            }
        };
        if !agreed {
            self.total = self.total.saturating_sub(size);
            self.summary.kept += 1;
            return Ok(());
        }
        let mut progress = self.progress(shown_name);
        let client = self.client.clone();
        let length = client.upload(to, file, false, &mut progress).await?;
        if let Some(seconds) = modified {
            let _ = client.set_modified(to, seconds).await;
        }
        self.finished(shown_name, size, length);
        Ok(())
    }
}

/// A hidden name next to `to` for the new content of a file: a dot, the
/// name and a random tail, so that it is new in the folder. A long name is
/// shortened, so that the whole stays within 255 bytes.
fn part_name(to: &[u8]) -> Vec<u8> {
    let (folder, name) = match to.iter().rposition(|&byte| byte == b'/') {
        Some(at) => (&to[..=at], &to[at + 1..]),
        None => (&b""[..], to),
    };
    let mut random = [0u8; 6];
    // SAFETY: the buffer is valid for its length.
    let got = unsafe { libc::getrandom(random.as_mut_ptr().cast(), random.len(), 0) };
    if got != random.len() as isize {
        // Unique enough for one transfer at a time.
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        random.copy_from_slice(&nanos.to_le_bytes()[..6]);
    }
    let tail = u64::from_le_bytes([
        random[0], random[1], random[2], random[3], random[4], random[5], 0, 0,
    ]);
    let tail = format!(".lotse-{tail:012x}");
    let room = 255 - 1 - tail.len();
    let mut path = folder.to_vec();
    path.push(b'.');
    let mut cut = name.len().min(room);
    // Not inside a character of UTF-8.
    while cut > 0 && cut < name.len() && name[cut] & 0xC0 == 0x80 {
        cut -= 1;
    }
    path.extend_from_slice(&name[..cut]);
    path.extend_from_slice(tail.as_bytes());
    path
}

/// A file as the listing of its folder shows it.
async fn listed(client: &Client, path: &[u8]) -> Option<remote::Attributes> {
    let at = path.iter().rposition(|&byte| byte == b'/')?;
    let (folder, name) = (&path[..at.max(1)], &path[at + 1..]);
    let entries = client.list(folder).await.ok()?;
    entries
        .into_iter()
        .find(|entry| entry.name == name)
        .map(|entry| entry.attributes)
}

/// How putting the new file in place failed.
enum Swap {
    /// The old file is where it was.
    Untouched(Error),
    /// The old file could not be put back; it is named in what is left.
    Moved(Error),
}

/// The part of a replace after the content arrived: owner, permissions,
/// time and the rename. It runs as a task of its own and is not cancelled.
struct Finish {
    client: Client,
    part: Vec<u8>,
    to: Vec<u8>,
    old: remote::Attributes,
    modified: Option<u32>,
    shown: String,
    events: mpsc::UnboundedSender<Event>,
}

/// What `Finish` did: its result, its notes, and hidden files it left.
type Finished = (Result<(), Swap>, Vec<(Note, String)>, Vec<String>);

impl Finish {
    async fn run(&self) -> Finished {
        let (client, part, to) = (&self.client, &self.part[..], &self.to[..]);
        let mut notes = Vec::new();
        let mut left = Vec::new();
        // The owner first: a change of owner clears set-user-ID bits.
        match client.owner(to).await {
            Ok(Some((user, group))) => {
                let now = client.owner(part).await.ok().flatten();
                if now != Some((user, group)) {
                    let both = client.set_owner(part, (user, group)).await.is_ok();
                    // The group alone, where the user is a member of it.
                    if !both {
                        if let Some((mine, _)) = now {
                            let _ = client.set_owner(part, (mine, group)).await;
                        }
                        notes.push((Note::Owner, self.shown.clone()));
                    }
                }
            }
            Ok(None) => notes.push((Note::OwnerUnknown, self.shown.clone())),
            Err(_) => notes.push((Note::Owner, self.shown.clone())),
        }
        let kept = match self.old.mode {
            Some(mode) => client.set_mode(part, mode).await.is_ok(),
            // FTP servers that do not tell them.
            None => false,
        };
        if !kept {
            // It keeps what it has: owner only, where that could be set.
            notes.push((Note::Mode, self.shown.clone()));
        }
        if let Some(seconds) = self.modified {
            let _ = client.set_modified(part, seconds).await;
        }
        let result = self.swap(&mut notes, &mut left).await;
        if result.is_err() {
            // The new content goes; the old file is where the result says.
            match client.remove(part).await {
                Ok(()) | Err(Error::NotFound) => {}
                Err(_) if client.lstat(part).await == Err(Error::NotFound) => {}
                Err(_) => left.push(remote::display(part)),
            }
        }
        (result, notes, left)
    }

    /// Puts the hidden file in the place of the old one: in one step where
    /// the server can, else the old file is moved aside first and removed
    /// after.
    async fn swap(
        &self,
        notes: &mut Vec<(Note, String)>,
        left: &mut Vec<String>,
    ) -> Result<(), Swap> {
        let (client, part, to) = (&self.client, &self.part[..], &self.to[..]);
        match client.posix_rename(part, to).await {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error @ (Error::Denied | Error::Closed | Error::Timeout)) => {
                return Err(Swap::Untouched(error));
            }
            // Refused for another reason: the other ways are tried.
            Err(_) => {}
        }
        // Some servers replace with a plain rename (FTP on Unix does).
        if client.rename(part, to).await.is_ok() {
            return Ok(());
        }
        let aside = part_name(to);
        if let Err(error) = client.rename(to, &aside).await {
            return Err(Swap::Untouched(error));
        }
        if let Err(error) = client.rename(part, to).await {
            // The old file goes back where it was.
            if client.rename(&aside, to).await.is_ok() {
                return Err(Swap::Untouched(error));
            }
            left.push(remote::display(&aside));
            return Err(Swap::Moved(error));
        }
        match client.remove(&aside).await {
            Ok(()) | Err(Error::NotFound) => {}
            Err(_) => notes.push((Note::OldNotRemoved, remote::display(&aside))),
        }
        Ok(())
    }
}

/// The temporary file of a replace on the server while its content goes
/// over. Removed when dropped, unless kept; a cancelled transfer drops it.
/// If it cannot be removed then, its name is sent as `Event::LeftBehind`.
struct RemotePart {
    client: Client,
    path: Vec<u8>,
    events: mpsc::UnboundedSender<Event>,
    kept: bool,
}

impl RemotePart {
    fn new(client: Client, path: Vec<u8>, events: mpsc::UnboundedSender<Event>) -> Self {
        Self {
            client,
            path,
            events,
            kept: false,
        }
    }

    fn keep(&mut self) {
        self.kept = true;
    }

    /// The error of a failed transfer, after the file was removed, or with
    /// its name if that failed as well.
    async fn fail(&mut self, error: Error) -> Stop {
        self.kept = true;
        if matches!(error, Error::Closed | Error::Timeout) {
            // Nothing can be removed any more.
            return Stop::Failed(with_name_left(error, &remote::display(&self.path)));
        }
        if removed(&self.client, &self.path).await {
            Stop::Failed(error)
        } else {
            Stop::Failed(with_name_left(error, &remote::display(&self.path)))
        }
    }
}

/// Removes a file of the server; one that is not there counts as removed
/// (an FTP server answers 550 for both).
async fn removed(client: &Client, path: &[u8]) -> bool {
    match client.remove(path).await {
        Ok(()) | Err(Error::NotFound) => true,
        Err(_) => client.lstat(path).await == Err(Error::NotFound),
    }
}

/// The error, with the name of a hidden file that stays on the server.
fn with_name_left(error: Error, name: &str) -> Error {
    let text = gettext("The temporary file “{name}” could not be removed from the server.")
        .replace("{name}", name);
    Error::Local(format!("{} {text}", error.message()))
}

impl Drop for RemotePart {
    fn drop(&mut self) {
        if self.kept {
            return;
        }
        let (client, path, events) = (
            self.client.clone(),
            std::mem::take(&mut self.path),
            self.events.clone(),
        );
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            let _ = events.send(Event::LeftBehind {
                name: remote::display(&path),
            });
            return;
        };
        let running = Running::begin();
        runtime.spawn(async move {
            let _running = running;
            let gone = tokio::time::timeout(Duration::from_secs(5), removed(&client, &path)).await;
            if gone != Ok(true) {
                let _ = events.send(Event::LeftBehind {
                    name: remote::display(&path),
                });
            }
        });
    }
}

/// The file that a download is written to first. Removed when dropped, unless
/// it was renamed.
struct Part(PathBuf, bool);

impl Part {
    fn keep(mut self) {
        self.1 = true;
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        if !self.1 {
            let _ = std::fs::remove_file(&self.0);
        }
    }
}

/// Creates the hidden file for a download. It must not exist: a link that
/// somebody put there is not followed.
async fn create_part(folder: &Path, name: &[u8]) -> Result<(Part, tokio::fs::File), Stop> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    for _ in 0..8 {
        let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let nanos = since.map(|d| d.as_nanos() as u64).unwrap_or(0);
        let token = nanos
            ^ (u64::from(std::process::id()) << 40)
            ^ COUNTER.fetch_add(1, Ordering::Relaxed).rotate_left(20);
        let Some(part) = remote::local_name(&remote::part_name(name, token)) else {
            break;
        };
        // Before the file: a cancel while it is being created removes it too.
        let part = Part(folder.join(part), false);
        let mut options = tokio::fs::OpenOptions::new();
        match options.write(true).create_new(true).open(&part.0).await {
            Ok(file) => return Ok((part, file)),
            Err(error) => {
                // Whatever is there is not ours.
                part.keep();
                if error.kind() != std::io::ErrorKind::AlreadyExists {
                    return Err(error.into());
                }
            }
        }
    }
    Err(Stop::Failed(Error::Local(crate::i18n::gettext(
        "no temporary file could be created",
    ))))
}

#[cfg(test)]
mod tests {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{MetadataExt, symlink};

    use super::*;
    use crate::io::tests::block_on;

    const SERVER: &str = "/usr/lib/openssh/sftp-server";

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("lotse-st-transfer-{name}-{}", std::process::id()));
        std::fs::create_dir(&dir).expect("dir");
        dir
    }

    fn bytes(path: &Path) -> Vec<u8> {
        path.as_os_str().as_bytes().to_vec()
    }

    fn item(folder: &Path, name: &str, kind: Kind) -> Item {
        Item {
            folder: bytes(folder),
            name: name.as_bytes().to_vec(),
            kind,
        }
    }

    /// Runs a transfer and answers its questions in order. Returns the summary,
    /// what was asked, and the progress that was reported.
    fn transfer(request: Request, answers: &[Answer]) -> (Summary, Vec<String>, Vec<(u64, u64)>) {
        transfer_with(request, answers, &[], false)
    }

    /// The same with more arguments for the server, and the answer to the
    /// question whether to overwrite in place, which is noted as `direct:NAME`
    /// or `link:NAME`.
    fn transfer_with(
        request: Request,
        answers: &[Answer],
        server_args: &[&str],
        direct: bool,
    ) -> (Summary, Vec<String>, Vec<(u64, u64)>) {
        let answers = answers.to_vec();
        let server_args: Vec<String> = server_args.iter().map(|a| (*a).to_owned()).collect();
        block_on(async move {
            let mut argv = vec![SERVER.to_owned(), "-e".to_owned()];
            argv.extend(server_args);
            let client = Client::connect(&argv).await.expect("server");
            let (events, mut inbox) = mpsc::unbounded_channel();
            let work = tokio::spawn(run(client, request, events));
            let (mut asked, mut progress) = (Vec::new(), Vec::new());
            let mut answers = answers.into_iter();
            while let Some(event) = inbox.recv().await {
                match event {
                    Event::Ask { name, reply } => {
                        asked.push(name);
                        let _ = reply.send(answers.next().expect("an answer for every question"));
                    }
                    Event::AskDirect { name, why, reply } => {
                        let why = match why {
                            Why::Link => "link",
                            Why::NoNewFile => "direct",
                            Why::NoReplace => "sticky",
                        };
                        asked.push(format!("{why}:{name}"));
                        let _ = reply.send(direct);
                    }
                    Event::Progress { bytes, total, .. } => progress.push((bytes, total)),
                    Event::LeftBehind { name } => panic!("left behind: {name}"),
                }
            }
            (work.await.expect("run"), asked, progress)
        })
    }

    fn tree(root: &Path) -> Vec<String> {
        let mut found = Vec::new();
        let mut open = vec![root.to_owned()];
        while let Some(dir) = open.pop() {
            for entry in std::fs::read_dir(&dir).expect("read").flatten() {
                let path = entry.path();
                let kind = std::fs::symlink_metadata(&path).expect("stat").file_type();
                let name = path
                    .strip_prefix(root)
                    .expect("prefix")
                    .to_string_lossy()
                    .into_owned();
                if kind.is_dir() {
                    found.push(format!("{name}/"));
                    open.push(path);
                } else if kind.is_symlink() {
                    found.push(format!("{name}@"));
                } else {
                    found.push(name);
                }
            }
        }
        found.sort();
        found
    }

    /// Run with: scripts/ui-test.sh. A folder of the server with everything that
    /// can go wrong in it.
    fn remote_tree(root: &Path) {
        let server = root.join("server");
        std::fs::create_dir_all(server.join("site/assets/deep")).expect("mkdir");
        std::fs::create_dir(root.join("secret")).expect("mkdir");
        std::fs::write(root.join("secret/key"), b"private").expect("write");
        std::fs::write(server.join("site/index.html"), b"<html>").expect("write");
        std::fs::write(server.join("site/assets/app.js"), vec![7; 300_000]).expect("write");
        std::fs::write(server.join("site/assets/deep/x"), b"x").expect("write");
        std::fs::write(server.join("single.txt"), b"single").expect("write");
        // Links that lead out of the folder, to a file and to a folder.
        symlink("../../secret/key", server.join("site/key-link")).expect("link");
        symlink("../../secret", server.join("site/secret-link")).expect("link");
        symlink("single.txt", server.join("chosen-link")).expect("link");
        let old = std::fs::File::open(server.join("site/index.html")).expect("open");
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_500_000_000);
        old.set_modified(time).expect("time");
    }

    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_folder_is_downloaded_without_following_its_links() {
        let root = scratch("down");
        remote_tree(&root);
        let (server, into) = (root.join("server"), root.join("local"));
        std::fs::create_dir(&into).expect("mkdir");
        let request = Request::Download {
            items: vec![
                item(&server, "site", Kind::Directory),
                item(&server, "single.txt", Kind::File),
                item(&server, "chosen-link", Kind::Link),
                item(&server, "gone", Kind::File),
            ],
            into: into.clone(),
        };
        let (summary, asked, progress) = transfer(request, &[]);
        assert!(asked.is_empty());
        assert_eq!(
            tree(&into),
            [
                "chosen-link",
                "single.txt",
                "site/",
                "site/assets/",
                "site/assets/app.js",
                "site/assets/deep/",
                "site/assets/deep/x",
                "site/index.html",
            ]
        );
        // The links inside the folder were left out; nothing of "secret" came.
        assert_eq!((summary.files, summary.skipped_links), (5, 2));
        assert_eq!(
            (summary.failed, summary.first_error.clone()),
            (1, Some(Error::NotFound))
        );
        assert_eq!(summary.bytes, 6 + 300_000 + 1 + 6 + 6);
        assert!(!summary.cancelled);
        assert_eq!(
            std::fs::read(into.join("chosen-link")).expect("read"),
            b"single"
        );
        assert_eq!(
            std::fs::read(into.join("site/assets/app.js")).expect("read"),
            vec![7; 300_000]
        );
        // The time of the last change came along.
        let time = std::fs::metadata(into.join("site/index.html"))
            .expect("stat")
            .mtime();
        assert_eq!(time, 1_500_000_000);
        // Progress only grows and ends at everything.
        assert!(progress.is_sorted_by(|a, b| a.0 <= b.0));
        assert_eq!(progress.last(), Some(&(summary.bytes, summary.bytes)));
        assert!(progress.iter().all(|(bytes, total)| bytes <= total));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn existing_files_are_only_replaced_when_the_user_says_so() {
        let root = scratch("ask");
        remote_tree(&root);
        let (server, into) = (root.join("server"), root.join("local"));
        std::fs::create_dir_all(into.join("site/assets")).expect("mkdir");
        std::fs::write(into.join("single.txt"), b"mine").expect("write");
        std::fs::write(into.join("site/index.html"), b"mine").expect("write");
        std::fs::write(into.join("site/assets/app.js"), b"mine").expect("write");
        let request = || Request::Download {
            items: vec![
                item(&server, "single.txt", Kind::File),
                item(&server, "site", Kind::Directory),
            ],
            into: into.clone(),
        };
        // Keep the first, replace the second, keep all others.
        let (summary, asked, _) = transfer(
            request(),
            &[Answer::Skip, Answer::Overwrite, Answer::SkipAll],
        );
        assert_eq!(asked.len(), 3);
        assert_eq!(asked[0], "single.txt");
        assert_eq!(
            std::fs::read(into.join("single.txt")).expect("read"),
            b"mine"
        );
        let texts = [
            std::fs::read(into.join("site/index.html")).expect("read"),
            std::fs::read(into.join("site/assets/app.js")).expect("read"),
        ];
        // One of the two was replaced, whichever came first; the other was kept.
        assert_eq!(texts.iter().filter(|text| *text == b"mine").count(), 1);
        assert_eq!((summary.kept, summary.files, summary.failed), (2, 2, 0));
        // "All" is asked once.
        let (summary, asked, _) = transfer(request(), &[Answer::OverwriteAll]);
        assert_eq!((asked.len(), summary.kept, summary.files), (1, 0, 4));
        assert_eq!(
            std::fs::read(into.join("single.txt")).expect("read"),
            b"single"
        );
        // Cancel ends the transfer and leaves what is there.
        std::fs::write(into.join("single.txt"), b"mine").expect("write");
        let (summary, asked, _) = transfer(request(), &[Answer::Cancel]);
        assert_eq!(
            (asked.len(), summary.cancelled, summary.files),
            (1, true, 0)
        );
        assert_eq!(
            std::fs::read(into.join("single.txt")).expect("read"),
            b"mine"
        );
        // No temporary file stays behind in any case.
        assert!(tree(&into).iter().all(|name| !name.contains("lotse-part")));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    /// Whatever stands where a folder should be created is not followed.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_download_does_not_leave_its_target_folder() {
        let root = scratch("escape");
        remote_tree(&root);
        let (server, into, outside) = (
            root.join("server"),
            root.join("local"),
            root.join("outside"),
        );
        std::fs::create_dir(&into).expect("mkdir");
        std::fs::create_dir(&outside).expect("mkdir");
        // A link on this computer where the folder would be created.
        symlink(&outside, into.join("site")).expect("link");
        // And one where a file would be written, pointing at a file to protect.
        std::fs::write(outside.join("precious"), b"keep").expect("write");
        symlink(outside.join("precious"), into.join("single.txt")).expect("link");
        let request = Request::Download {
            items: vec![
                item(&server, "site", Kind::Directory),
                item(&server, "single.txt", Kind::File),
            ],
            into: into.clone(),
        };
        let (summary, asked, _) = transfer(request, &[Answer::Overwrite]);
        // The link is replaced, not written through.
        assert_eq!(asked, ["single.txt"]);
        assert_eq!(
            std::fs::read(outside.join("precious")).expect("read"),
            b"keep"
        );
        assert_eq!(
            std::fs::read(into.join("single.txt")).expect("read"),
            b"single"
        );
        assert!(
            !std::fs::symlink_metadata(into.join("single.txt"))
                .expect("stat")
                .is_symlink()
        );
        // Nothing went through the link to the folder.
        assert_eq!(tree(&outside), ["precious"]);
        assert!(summary.failed >= 1 && summary.files == 1, "{summary:?}");
        // A name that is none is not asked of the server at all.
        let request = Request::Download {
            items: vec![
                item(&server, "../secret/key", Kind::File),
                item(&server, "..", Kind::Directory),
            ],
            into: into.clone(),
        };
        let (summary, _, _) = transfer(request, &[]);
        assert_eq!(
            (summary.skipped_names, summary.files, summary.failed),
            (2, 0, 0)
        );
        assert_eq!(tree(&root.join("secret")), ["key"]);
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_plan_is_limited_in_steps_and_bytes() {
        let mut plan = Plan::default();
        assert_eq!(
            plan.folder(vec![b'x'; MAX_PATH + 1], PathBuf::new()),
            Err(Error::TooMuch)
        );
        let folder = plan
            .folder(vec![b'x'; MAX_PATH], PathBuf::from("/t"))
            .expect("folder");
        for _ in 0..MAX_STEPS {
            plan.step(Step::LocalFolder(folder)).expect("step");
        }
        assert_eq!(
            plan.step(Step::LocalFolder(folder)).err(),
            Some(Error::TooMuch)
        );
        // Long paths count, however few steps there are.
        let mut plan = Plan::default();
        let mut refused = None;
        for count in 0..MAX_STEPS {
            if plan.folder(vec![b'x'; MAX_PATH], PathBuf::new()).is_err() {
                refused = Some(count);
                break;
            }
        }
        let count = refused.expect("refused");
        assert!(
            count * MAX_PATH <= MAX_PLAN_BYTES && count > 1000,
            "{count}"
        );
        // Sizes that the server claims do not overflow.
        let get = |size| Step::Get {
            folder: 0,
            name: Vec::new(),
            size,
            modified: None,
        };
        let steps = [get(u64::MAX), get(u64::MAX)];
        let total = steps
            .iter()
            .fold(0, |sum: u64, step| sum.saturating_add(step.size()));
        assert_eq!(total, u64::MAX);
    }

    #[test]
    fn folders_below_a_refused_one_are_found_by_component() {
        let refused = [b"/srv/project".to_vec()];
        assert!(below(&refused, b"/srv/project"));
        assert!(below(&refused, b"/srv/project/src"));
        assert!(!below(&refused, b"/srv/project2"));
        assert!(!below(&refused, b"/srv"));
        assert!(!below(&[], b"/srv"));
    }

    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn hostile_trees_are_refused_and_named_plainly() {
        let root = scratch("hostile");
        let (server, into) = (root.join("server"), root.join("local"));
        std::fs::create_dir_all(&server).expect("mkdir");
        std::fs::create_dir(&into).expect("mkdir");
        // Deeper than any real tree.
        let mut deep = server.join("deep");
        for _ in 0..MAX_DEPTH + 2 {
            deep.push("d");
        }
        std::fs::create_dir_all(&deep).expect("mkdir");
        std::fs::write(server.join("deep/file"), b"x").expect("write");
        let request = Request::Download {
            items: vec![item(&server, "deep", Kind::Directory)],
            into: into.clone(),
        };
        let (summary, _, _) = transfer(request, &[]);
        assert_eq!(
            (summary.files, summary.first_error),
            (0, Some(Error::TooMuch))
        );
        // Nothing of it was started.
        assert!(tree(&into).is_empty());

        // A name with control characters, where a file of this computer is in
        // the way of a folder: the reason names it in plain text.
        let evil = std::ffi::OsStr::from_bytes(b"ev\x1b[2Jil\xe2\x80\xae\nx");
        std::fs::create_dir(server.join(evil)).expect("mkdir");
        std::fs::write(server.join(evil).join("inside"), b"x").expect("write");
        std::fs::write(into.join(evil), b"mine").expect("write");
        let request = Request::Download {
            items: vec![Item {
                folder: bytes(&server),
                name: evil.as_bytes().to_vec(),
                kind: Kind::Directory,
            }],
            into: into.clone(),
        };
        let (summary, _, _) = transfer(request, &[]);
        assert_eq!((summary.files, summary.failed), (0, 1));
        let reason = summary.first_error.expect("reason").message();
        assert!(reason.contains("exists and is not a folder"), "{reason}");
        assert!(
            !reason.contains(|c: char| c.is_control() || c == '\u{202e}'),
            "{reason:?}"
        );
        assert_eq!(std::fs::read(into.join(evil)).expect("read"), b"mine");

        // A link on the server where a folder is to be filled: nothing is
        // uploaded through it.
        let (local, elsewhere) = (root.join("up"), root.join("elsewhere"));
        std::fs::create_dir_all(local.join("project/src")).expect("mkdir");
        std::fs::create_dir(&elsewhere).expect("mkdir");
        std::fs::write(local.join("project/a"), b"a").expect("write");
        std::fs::write(local.join("project/src/b"), b"b").expect("write");
        symlink(&elsewhere, server.join("project")).expect("link");
        let request = Request::Upload {
            files: vec![local.join("project")],
            into: bytes(&server),
        };
        let (summary, asked, _) = transfer(request, &[]);
        assert!(asked.is_empty());
        assert_eq!((summary.files, summary.failed), (0, 1));
        assert!(tree(&elsewhere).is_empty(), "{:?}", tree(&elsewhere));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    /// Hidden temporary files of a replace that are still on the server.
    fn parts_in(dir: &Path) -> Vec<String> {
        tree(dir)
            .into_iter()
            .filter(|name| name.contains(".lotse-"))
            .collect()
    }

    /// Run with: scripts/ui-test.sh. A replaced file of the server gets the
    /// new content through a temporary file, keeps its permissions, and no
    /// temporary file stays; also where the server has no posix-rename.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_replaced_file_keeps_its_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("replace");
        let (local, server) = (root.join("local"), root.join("server"));
        std::fs::create_dir_all(&local).expect("mkdir");
        std::fs::create_dir_all(&server).expect("mkdir");
        for (round, args) in [&[][..], &["-P", "posix-rename"][..]]
            .into_iter()
            .enumerate()
        {
            let target = server.join("notes.txt");
            std::fs::write(&target, b"old").expect("write");
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640))
                .expect("mode");
            let new = format!("new content {round}");
            std::fs::write(local.join("notes.txt"), &new).expect("write");
            let request = Request::Upload {
                files: vec![local.join("notes.txt")],
                into: bytes(&server),
            };
            let (summary, asked, _) = transfer_with(request, &[Answer::Overwrite], args, false);
            assert_eq!(asked, ["notes.txt"], "round {round}");
            assert_eq!((summary.files, summary.failed), (1, 0), "{summary:?}");
            assert!(summary.notes.is_empty(), "{:?}", summary.notes);
            assert_eq!(std::fs::read(&target).expect("read"), new.as_bytes());
            let mode = std::fs::metadata(&target).expect("stat").mode() & 0o7777;
            assert_eq!(mode, 0o640, "round {round}");
            assert_eq!(parts_in(&server), Vec::<String>::new(), "round {round}");
            assert_eq!(tree(&server), ["notes.txt"], "round {round}");
        }
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    /// Run with: scripts/ui-test.sh. A replace that is cancelled while the
    /// new content goes over leaves the old file byte for byte, and its
    /// temporary file is removed; where that fails, its name is given.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_cancelled_replace_leaves_the_old_file_whole() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("cancel-replace");
        let (local, server) = (root.join("local"), root.join("server"));
        std::fs::create_dir_all(&local).expect("mkdir");
        std::fs::create_dir_all(&server).expect("mkdir");
        let old: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(server.join("big.bin"), &old).expect("write");
        std::fs::write(local.join("big.bin"), vec![9u8; 64 * 1024 * 1024]).expect("write");
        // The second round locks the folder before the cancel, so that the
        // temporary file cannot be removed. Root may remove it anyway.
        // SAFETY: no arguments, no side effects.
        let rounds = if unsafe { libc::geteuid() } == 0 {
            1
        } else {
            2
        };
        for locked in [false, true].into_iter().take(rounds) {
            let request = Request::Upload {
                files: vec![local.join("big.bin")],
                into: bytes(&server),
            };
            let dir = server.clone();
            let (cancelled, left) = block_on(async move {
                let argv = [SERVER.to_owned(), "-e".to_owned()];
                let client = Client::connect(&argv).await.expect("server");
                let (events, mut inbox) = mpsc::unbounded_channel();
                let work = tokio::spawn(run(client, request, events));
                // Ends when the transfer and what it left to do have ended.
                let watch = tokio::spawn(async move {
                    let mut left = Vec::new();
                    while let Some(event) = inbox.recv().await {
                        match event {
                            Event::Ask { reply, .. } => drop(reply.send(Answer::Overwrite)),
                            Event::LeftBehind { name } => left.push(name),
                            _ => {}
                        }
                    }
                    left
                });
                // Cancelled once part of the new content is on the server, in
                // a temporary file or, written in place, in the old one.
                let end = Instant::now() + Duration::from_secs(20);
                loop {
                    let started = std::fs::read_dir(&dir).expect("read").flatten().any(|e| {
                        let length = e.metadata().map(|m| m.len()).unwrap_or(0);
                        if e.file_name() == "big.bin" {
                            length != 300_000
                        } else {
                            e.file_name().to_string_lossy().contains(".lotse-") && length > 0
                        }
                    });
                    if started || work.is_finished() || Instant::now() > end {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
                // Nobody else on the server reads the new content meanwhile.
                for entry in std::fs::read_dir(&dir).expect("read").flatten() {
                    if entry.file_name().to_string_lossy().contains(".lotse-") {
                        let mode = entry.metadata().expect("stat").mode() & 0o7777;
                        assert_eq!(mode, 0o600, "{:?}", entry.file_name());
                    }
                }
                if locked {
                    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555))
                        .expect("mode");
                }
                work.abort();
                let cancelled = work.await.is_err();
                let left = tokio::time::timeout(Duration::from_secs(10), watch)
                    .await
                    .expect("the removal ends")
                    .expect("watch");
                (cancelled, left)
            });
            std::fs::set_permissions(&server, std::fs::Permissions::from_mode(0o755))
                .expect("mode");
            assert!(cancelled, "the transfer ended before it could be cancelled");
            let now = std::fs::read(server.join("big.bin")).expect("read");
            assert!(now == old, "the old file was changed: {} bytes", now.len());
            let parts = parts_in(&server);
            if locked {
                // Named with its whole path, as the server knows it.
                assert_eq!(parts.len(), 1, "{parts:?}");
                let path = server.join(&parts[0]);
                assert_eq!(left, [path.to_string_lossy().into_owned()]);
                std::fs::remove_file(path).expect("remove");
            } else {
                assert_eq!(left, Vec::<String>::new());
                assert_eq!(parts, Vec::<String>::new());
            }
        }
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    /// Run with: scripts/ui-test.sh. Cancelled at many points of a replace,
    /// on a server without posix-rename (where the old file is moved aside
    /// for a moment): the file is always there, with the old or the whole
    /// new content, and no hidden file stays.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_replace_cancelled_at_any_point_keeps_one_whole_file() {
        let root = scratch("cancel-points");
        let (local, server) = (root.join("local"), root.join("server"));
        std::fs::create_dir_all(&local).expect("mkdir");
        std::fs::create_dir_all(&server).expect("mkdir");
        let new = vec![5u8; 200_000];
        std::fs::write(local.join("f.bin"), &new).expect("write");
        let mut seen = std::collections::BTreeSet::new();
        for point in 0..40u64 {
            std::fs::write(server.join("f.bin"), b"old").expect("write");
            let request = Request::Upload {
                files: vec![local.join("f.bin")],
                into: bytes(&server),
            };
            let left = block_on(async move {
                let argv = [SERVER, "-e", "-P", "posix-rename"].map(str::to_owned);
                let client = Client::connect(&argv).await.expect("server");
                let (events, mut inbox) = mpsc::unbounded_channel();
                let work = tokio::spawn(run(client, request, events));
                let watch = tokio::spawn(async move {
                    let mut left = Vec::new();
                    while let Some(event) = inbox.recv().await {
                        match event {
                            Event::Ask { reply, .. } => drop(reply.send(Answer::Overwrite)),
                            Event::LeftBehind { name } => left.push(name),
                            _ => {}
                        }
                    }
                    left
                });
                tokio::time::sleep(Duration::from_micros(point * 150)).await;
                work.abort();
                let _ = work.await;
                tokio::time::timeout(Duration::from_secs(10), watch)
                    .await
                    .expect("the removal ends")
                    .expect("watch")
            });
            let now = std::fs::read(server.join("f.bin")).expect("the file is there");
            assert!(
                now == b"old" || now == new,
                "point {point}: {} bytes",
                now.len()
            );
            seen.insert(now == new);
            assert_eq!(left, Vec::<String>::new(), "point {point}");
            assert_eq!(tree(&server), ["f.bin"], "point {point}");
        }
        // Both ends were reached, so the points in between were too.
        assert_eq!(seen.len(), 2, "{seen:?}");
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_hidden_name_stays_within_255_bytes() {
        let long = [b'/']
            .iter()
            .chain(&[b'x'; 255])
            .copied()
            .collect::<Vec<u8>>();
        let part = part_name(&long);
        let name = &part[1..];
        assert!(
            name.len() <= 255 && name.starts_with(b".xxx"),
            "{}",
            name.len()
        );
        let short = part_name(b"/srv/a.txt");
        let shown = String::from_utf8(short).expect("utf8");
        assert!(
            shown.starts_with("/srv/.a.txt.lotse-") && shown.len() == 30,
            "{shown}"
        );
        assert_ne!(part_name(b"a"), part_name(b"a"));
        // Shortened between characters, not inside one.
        let wide = [b'/']
            .iter()
            .chain("ä".repeat(130).as_bytes())
            .copied()
            .collect::<Vec<u8>>();
        let part = part_name(&wide);
        let name = std::str::from_utf8(&part[1..]).expect("whole characters");
        assert!(name.len() <= 255, "{}", name.len());
    }

    /// Run with: scripts/ui-test.sh. A link on the server, and a folder that
    /// takes no new file: overwritten in place only if the user agrees,
    /// asked once per transfer.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn in_place_only_when_the_user_agrees() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("in-place");
        let (local, server) = (root.join("local"), root.join("server"));
        std::fs::create_dir_all(&local).expect("mkdir");
        std::fs::create_dir_all(server.join("locked")).expect("mkdir");
        std::fs::write(server.join("real.txt"), b"old").expect("write");
        symlink("real.txt", server.join("link.txt")).expect("link");
        std::fs::write(local.join("link.txt"), b"through the link").expect("write");
        let request = || Request::Upload {
            files: vec![local.join("link.txt")],
            into: bytes(&server),
        };
        let (summary, asked, _) = transfer_with(request(), &[Answer::Overwrite], &[], false);
        assert_eq!(asked, ["link.txt", "link:link.txt"]);
        assert_eq!((summary.kept, summary.files), (1, 0));
        assert_eq!(
            std::fs::read(server.join("real.txt")).expect("read"),
            b"old"
        );
        let (summary, _, _) = transfer_with(request(), &[Answer::Overwrite], &[], true);
        assert_eq!(summary.files, 1);
        assert!(
            std::fs::symlink_metadata(server.join("link.txt"))
                .expect("stat")
                .is_symlink()
        );
        assert_eq!(
            std::fs::read(server.join("real.txt")).expect("read"),
            b"through the link"
        );
        // Root may write anywhere, so the folder would not be locked.
        // SAFETY: no arguments, no side effects.
        if unsafe { libc::geteuid() } != 0 {
            let locked = server.join("locked");
            std::fs::write(locked.join("a.txt"), b"old a").expect("write");
            std::fs::write(locked.join("b.txt"), b"old b").expect("write");
            std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555))
                .expect("mode");
            std::fs::write(local.join("a.txt"), b"new a").expect("write");
            std::fs::write(local.join("b.txt"), b"new b").expect("write");
            let request = || Request::Upload {
                files: vec![local.join("a.txt"), local.join("b.txt")],
                into: bytes(&locked),
            };
            let (summary, asked, _) = transfer_with(request(), &[Answer::OverwriteAll], &[], false);
            assert_eq!(asked, ["a.txt", "direct:a.txt"]);
            assert_eq!((summary.kept, summary.files), (2, 0));
            assert_eq!(std::fs::read(locked.join("a.txt")).expect("read"), b"old a");
            let (summary, asked, _) = transfer_with(request(), &[Answer::OverwriteAll], &[], true);
            assert_eq!(asked, ["a.txt", "direct:a.txt"]);
            assert_eq!(summary.files, 2);
            assert_eq!(std::fs::read(locked.join("b.txt")).expect("read"), b"new b");
            std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755))
                .expect("mode");
        }
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn files_and_folders_are_uploaded() {
        let root = scratch("up");
        let (local, server) = (root.join("local"), root.join("server"));
        std::fs::create_dir_all(local.join("project/src")).expect("mkdir");
        std::fs::create_dir_all(server.join("project")).expect("mkdir");
        std::fs::write(local.join("project/readme"), b"new").expect("write");
        std::fs::write(local.join("project/src/main"), vec![3; 200_000]).expect("write");
        std::fs::write(local.join("note"), b"note").expect("write");
        std::fs::write(server.join("project/readme"), b"old").expect("write");
        symlink("/etc/hostname", local.join("project/link")).expect("link");
        symlink(local.join("note"), local.join("chosen")).expect("link");
        let file = std::fs::File::open(local.join("note")).expect("open");
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_400_000_000))
            .expect("time");
        let request = || Request::Upload {
            files: vec![
                local.join("project"),
                local.join("note"),
                local.join("chosen"),
                local.join("gone"),
            ],
            into: bytes(&server),
        };
        let (summary, asked, progress) = transfer(request(), &[Answer::Skip]);
        assert_eq!(asked, ["readme"]);
        assert_eq!(
            tree(&server),
            [
                "chosen",
                "note",
                "project/",
                "project/readme",
                "project/src/",
                "project/src/main"
            ]
        );
        assert_eq!(
            std::fs::read(server.join("project/readme")).expect("read"),
            b"old"
        );
        assert_eq!(std::fs::read(server.join("chosen")).expect("read"), b"note");
        assert_eq!(
            std::fs::read(server.join("project/src/main")).expect("read"),
            vec![3; 200_000]
        );
        assert_eq!(
            std::fs::metadata(server.join("note"))
                .expect("stat")
                .mtime(),
            1_400_000_000
        );
        assert_eq!(
            (
                summary.files,
                summary.kept,
                summary.skipped_links,
                summary.failed
            ),
            (3, 1, 1, 1)
        );
        assert_eq!(progress.last(), Some(&(summary.bytes, summary.bytes)));
        let (summary, asked, _) = transfer(request(), &[Answer::OverwriteAll]);
        assert_eq!((asked.len(), summary.files), (1, 4));
        assert_eq!(
            std::fs::read(server.join("project/readme")).expect("read"),
            b"new"
        );
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    /// Cancelling drops the transfer; the half-written file goes away.
    #[test]
    #[ignore = "needs openssh-sftp-server"]
    fn a_cancelled_download_leaves_nothing_behind() {
        let root = scratch("cancel");
        let (server, into) = (root.join("server"), root.join("local"));
        std::fs::create_dir(&server).expect("mkdir");
        std::fs::create_dir(&into).expect("mkdir");
        // A file that takes long: eight GiB of nothing, which use no disk space.
        let endless = std::fs::File::create(server.join("endless")).expect("create");
        endless.set_len(8 << 30).expect("size");
        symlink("/dev/zero", server.join("zero")).expect("link");
        let request = Request::Download {
            items: vec![item(&server, "endless", Kind::File)],
            into: into.clone(),
        };
        let seen = into.clone();
        block_on(async move {
            let argv = [SERVER.to_owned(), "-e".to_owned()];
            let client = Client::connect(&argv).await.expect("server");
            let (events, mut inbox) = mpsc::unbounded_channel();
            let work = tokio::spawn(run(client.clone(), request, events));
            let mut most = 0;
            while most < 5_000_000 {
                match inbox.recv().await.expect("the transfer goes on") {
                    Event::Progress { bytes, .. } => most = bytes,
                    Event::Ask { .. } | Event::AskDirect { .. } | Event::LeftBehind { .. } => {
                        panic!("nothing to ask")
                    }
                }
            }
            assert_eq!(tree(&seen).len(), 1);
            work.abort();
            assert!(work.await.is_err());
            tokio::time::sleep(Duration::from_millis(300)).await;
            assert!(tree(&seen).is_empty(), "{:?}", tree(&seen));
            // The connection is still good for more.
            assert!(client.real_path(b".").await.is_ok());
        });
        // A link to a device is not taken for a file, whatever the listing said,
        // and a device that the user chose is not read either.
        let request = Request::Download {
            items: vec![
                item(&server, "zero", Kind::File),
                item(&server, "zero", Kind::Link),
            ],
            into: into.clone(),
        };
        let (summary, _, _) = transfer(request, &[]);
        assert_eq!((summary.files, summary.skipped_links), (0, 2));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }
}

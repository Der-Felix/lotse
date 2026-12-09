// SPDX-License-Identifier: GPL-3.0-or-later
//! RDP and VNC workers on Windows: sections of shared memory, a named pipe in
//! message mode with overlapped I/O, and the job of Lotse
//! (`end_children_with_lotse`), which ends a worker with the main process.
//!
//! A handle travels as its number in the message. The main process holds the
//! process handle of the worker and does the moving on both ways: it puts its
//! handles into the worker, and takes those of the worker out of it (and
//! closes them there). A worker needs no handle of the main process, so it
//! cannot reach into it.

use std::cell::Cell;
use std::io;
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use gtk::glib;
use lotse_core::rdp::proto::MAX_MESSAGE;
use windows_sys::Win32::Foundation::{
    DUPLICATE_CLOSE_SOURCE, DUPLICATE_SAME_ACCESS, DuplicateHandle, ERROR_IO_INCOMPLETE,
    ERROR_IO_PENDING, ERROR_MORE_DATA, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE,
    INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_TYPE_PIPE, GetFileType,
    OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
    WriteFile,
};
use windows_sys::Win32::System::Console::{GetStdHandle, STD_INPUT_HANDLE, SetStdHandle};
use windows_sys::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX, SetErrorMode,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Memory::{SECTION_MAP_READ, SECTION_MAP_WRITE, SECTION_QUERY};
use windows_sys::Win32::System::Pipes::{
    CreateNamedPipeW, GetNamedPipeInfo, PIPE_READMODE_MESSAGE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_SERVER_END, PIPE_TYPE_MESSAGE, SetNamedPipeHandleState,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, INFINITE, SetEvent, TerminateProcess, WaitForSingleObject,
};

use super::{shm, watch};
use crate::platform::rdp::{Ending, EnterError, Interest, Received};
pub use shm::Mapping;

/// What the shim waits for: an event handle, set while something can be read.
pub type WaitHandle = isize;

/// At most this many handles travel with a message.
const MAX_HANDLES: usize = 2;
/// A message on the pipe: the number of handles, each as 8 bytes, the bytes.
const MAX_FRAME: usize = 1 + 8 * MAX_HANDLES + MAX_MESSAGE;
/// The code that `kill` ends a worker with, as Windows' own for a process
/// that was stopped from outside (STATUS_CONTROL_C_EXIT).
const KILLED: u32 = 0xC000_013A;
/// How long a worker that ends waits for its last message to be taken.
const LAST_WORDS: u32 = 5000;

/// A section of shared memory.
pub struct Handle(OwnedHandle);

impl Handle {
    pub fn create(size: usize) -> io::Result<Self> {
        shm::create(size).map(Self)
    }

    pub fn write_blob(bytes: &[u8]) -> io::Result<Self> {
        shm::write_blob(bytes).map(Self)
    }

    pub fn read_blob(self, size: usize) -> io::Result<Vec<u8>> {
        shm::read_blob(self.0, size)
    }

    /// A picture of the clipboard, which may be larger than other data.
    pub fn read_image(self, size: usize) -> io::Result<Vec<u8>> {
        shm::read_image(self.0, size)
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        self.0.try_clone().map(Self)
    }

    pub fn map(&self, size: usize, writable: bool) -> io::Result<Mapping> {
        Mapping::new(self.0.as_handle(), size, writable)
    }
}

/// One overlapped operation on the pipe, with its buffer. Boxed, because
/// Windows writes into both while it runs.
struct Io {
    overlapped: Box<OVERLAPPED>,
    buffer: Vec<u8>,
    running: bool,
    /// The pipe is closed or out of step.
    ended: bool,
}

// SAFETY: the raw pointers in OVERLAPPED are an event handle and Windows'
// own bookkeeping, valid from any thread; Io is only used under its mutex.
unsafe impl Send for Io {}

impl Io {
    fn new() -> Self {
        Self {
            // SAFETY: an all-zero OVERLAPPED is valid.
            overlapped: Box::new(unsafe { std::mem::zeroed() }),
            buffer: Vec::with_capacity(MAX_FRAME),
            running: false,
            ended: false,
        }
    }

    /// Fresh for the next operation, which signals `event`.
    fn reset(&mut self, event: &OwnedHandle) {
        // SAFETY: as above; nothing runs on it now.
        *self.overlapped = unsafe { std::mem::zeroed() };
        self.overlapped.hEvent = event.as_raw_handle();
    }

    /// The buffer may have held a password.
    fn wipe(&mut self) {
        self.buffer.fill(0);
        self.buffer.clear();
    }
}

pub struct Channel {
    pipe: OwnedHandle,
    /// The worker, seen from the main process; None in the worker.
    peer: Option<OwnedHandle>,
    reading: Mutex<Io>,
    writing: Mutex<Io>,
    /// Set while a message, or the end, can be received.
    readable: OwnedHandle,
    /// Set while no write is under way.
    writable: OwnedHandle,
}

fn lock(io: &Mutex<Io>) -> MutexGuard<'_, Io> {
    io.lock().unwrap_or_else(PoisonError::into_inner)
}

fn last_error() -> u32 {
    // SAFETY: reads the error of this thread.
    unsafe { GetLastError() }
}

/// A manual-reset event.
fn event(set: bool) -> io::Result<OwnedHandle> {
    // SAFETY: a new event without a name; the handle is ours.
    unsafe {
        let handle = CreateEventW(ptr::null(), 1, i32::from(set), ptr::null());
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(OwnedHandle::from_raw_handle(handle))
    }
}

fn set(event: &OwnedHandle) {
    // SAFETY: an event of ours.
    unsafe { SetEvent(event.as_raw_handle()) };
}

/// Waits until the event is set or the timeout has passed. Windows ends a
/// wait up to a tick of its clock (about 16 ms) before the time asked for;
/// what is left is waited for again, so that a timeout means the whole time.
fn wait_for(event: &OwnedHandle, timeout: Option<Duration>) {
    let deadline = timeout.map(|t| Instant::now() + t);
    loop {
        let left = deadline.map(|d| d.saturating_duration_since(Instant::now()));
        // SAFETY: an event of ours.
        let result = unsafe { WaitForSingleObject(event.as_raw_handle(), millis(left)) };
        match deadline {
            Some(deadline) if result == WAIT_TIMEOUT && Instant::now() < deadline => {}
            _ => return,
        }
    }
}

fn millis(timeout: Option<Duration>) -> u32 {
    timeout.map_or(INFINITE, |t| {
        u32::try_from(t.as_micros().div_ceil(1000)).map_or(INFINITE - 1, |ms| ms.min(INFINITE - 1))
    })
}

/// Copies a handle into `target` (another process, or this one).
fn duplicate(
    source_process: HANDLE,
    handle: HANDLE,
    target_process: HANDLE,
    access: Option<u32>,
    close_source: bool,
) -> io::Result<HANDLE> {
    let mut out = ptr::null_mut();
    let options = if access.is_none() {
        DUPLICATE_SAME_ACCESS
    } else {
        0
    } | if close_source {
        DUPLICATE_CLOSE_SOURCE
    } else {
        0
    };
    // SAFETY: plain call; the new handle is not inheritable.
    let done = unsafe {
        DuplicateHandle(
            source_process,
            handle,
            target_process,
            &mut out,
            access.unwrap_or(0),
            0,
            options,
        )
    };
    if done == 0 || out.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(out)
}

fn current_process() -> HANDLE {
    // SAFETY: a pseudo handle, valid in this process always.
    unsafe { GetCurrentProcess() }
}

impl Channel {
    fn new(pipe: OwnedHandle, peer: Option<OwnedHandle>) -> io::Result<Self> {
        let this = Self {
            pipe,
            peer,
            reading: Mutex::new(Io::new()),
            writing: Mutex::new(Io::new()),
            readable: event(false)?,
            writable: event(true)?,
        };
        this.start_read(&mut lock(&this.reading));
        Ok(this)
    }

    /// Two connected ends in this process, the first one as the main process.
    #[cfg_attr(not(test), expect(dead_code, reason = "used by tests"))]
    pub fn pair() -> io::Result<(Self, Self)> {
        let (server, client) = pipe_pair()?;
        let process = duplicate(
            current_process(),
            current_process(),
            current_process(),
            None,
            false,
        )?;
        // SAFETY: a new handle of ours.
        let process = unsafe { OwnedHandle::from_raw_handle(process) };
        Ok((Self::new(server, Some(process))?, Self::new(client, None)?))
    }

    fn start_read(&self, io: &mut Io) {
        io.reset(&self.readable);
        io.buffer.resize(MAX_FRAME, 0);
        // SAFETY: the buffer and the OVERLAPPED are boxed and stay until the
        // read has ended (see Drop).
        let done = unsafe {
            ReadFile(
                self.pipe.as_raw_handle(),
                io.buffer.as_mut_ptr(),
                MAX_FRAME as u32,
                ptr::null_mut(),
                &mut *io.overlapped,
            )
        };
        if done != 0 || matches!(last_error(), ERROR_IO_PENDING | ERROR_MORE_DATA) {
            io.running = true;
        } else {
            io.running = false;
            io.ended = true;
            set(&self.readable);
        }
    }

    /// How the running read stands: Some(len) when a message is there. Notes
    /// the end, which also counts as readable.
    fn read_result(&self, io: &mut Io) -> io::Result<Option<usize>> {
        if io.ended || !io.running {
            return Ok(None);
        }
        let mut len = 0;
        // SAFETY: the OVERLAPPED of the running read; no waiting.
        let done =
            unsafe { GetOverlappedResult(self.pipe.as_raw_handle(), &*io.overlapped, &mut len, 0) };
        if done != 0 {
            return Ok(Some(len as usize));
        }
        match last_error() {
            ERROR_IO_INCOMPLETE => Err(io::ErrorKind::WouldBlock.into()),
            error => {
                io.running = false;
                io.ended = true;
                io.wipe();
                set(&self.readable);
                if error == ERROR_MORE_DATA {
                    // Too large: what follows is out of step.
                    Err(io::ErrorKind::InvalidData.into())
                } else {
                    Ok(None)
                }
            }
        }
    }

    pub fn send(&self, bytes: &[u8], handles: &[Handle]) -> io::Result<()> {
        if bytes.is_empty() || bytes.len() > MAX_MESSAGE || handles.len() > MAX_HANDLES {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut io = lock(&self.writing);
        self.finish_write(&mut io, false);
        if io.running {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        if io.ended {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let mut given = Vec::with_capacity(handles.len());
        for handle in handles {
            match self.give(&handle.0) {
                Ok(value) => given.push(value),
                Err(err) => {
                    given.into_iter().for_each(|value| self.take_back(value));
                    return Err(err);
                }
            }
        }
        io.wipe();
        io.buffer.push(given.len() as u8);
        for value in &given {
            io.buffer.extend_from_slice(&(*value as u64).to_le_bytes());
        }
        io.buffer.extend_from_slice(bytes);
        io.reset(&self.writable);
        // SAFETY: the buffer and the OVERLAPPED are boxed and stay until the
        // write has ended (see finish_write and Drop).
        let done = unsafe {
            WriteFile(
                self.pipe.as_raw_handle(),
                io.buffer.as_ptr(),
                io.buffer.len() as u32,
                ptr::null_mut(),
                &mut *io.overlapped,
            )
        };
        if done != 0 || last_error() == ERROR_IO_PENDING {
            io.running = true;
            self.finish_write(&mut io, false);
            return Ok(());
        }
        let err = io::Error::last_os_error();
        io.ended = true;
        io.wipe();
        set(&self.writable);
        given.into_iter().for_each(|value| self.take_back(value));
        // ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_NOT_CONNECTED: the
        // other end is gone.
        Err(match err.raw_os_error() {
            Some(109 | 232 | 233) => io::ErrorKind::BrokenPipe.into(),
            _ => err,
        })
    }

    /// Notes a write that has ended, waiting for it if asked to.
    fn finish_write(&self, io: &mut Io, wait: bool) {
        if !io.running {
            return;
        }
        let mut len = 0;
        // SAFETY: the OVERLAPPED of the running write.
        let done = unsafe {
            GetOverlappedResult(
                self.pipe.as_raw_handle(),
                &*io.overlapped,
                &mut len,
                i32::from(wait),
            )
        };
        if done == 0 && last_error() == ERROR_IO_INCOMPLETE {
            return;
        }
        io.running = false;
        io.ended |= done == 0;
        io.wipe();
        set(&self.writable);
    }

    /// A handle of ours as a number valid in the other process.
    fn give(&self, handle: &OwnedHandle) -> io::Result<isize> {
        let target = self
            .peer
            .as_ref()
            .map_or(current_process(), |p| p.as_raw_handle());
        // A worker sends a copy that stays open until the main process has
        // taken it out.
        duplicate(
            current_process(),
            handle.as_raw_handle(),
            target,
            None,
            false,
        )
        .map(|h| h as isize)
    }

    /// Closes a handle that was given, if the message did not go.
    fn take_back(&self, value: isize) {
        let process = self
            .peer
            .as_ref()
            .map_or(current_process(), |p| p.as_raw_handle());
        // SAFETY: closes the copy in the process that it was made for.
        unsafe {
            DuplicateHandle(
                process,
                value as HANDLE,
                ptr::null_mut(),
                ptr::null_mut(),
                0,
                0,
                DUPLICATE_CLOSE_SOURCE,
            )
        };
    }

    /// A handle that came with a message. The main process takes it out of
    /// the worker, as a section and nothing else; a worker trusts the main
    /// process, which has put it there.
    fn take(&self, value: u64) -> io::Result<Handle> {
        let raw = value as isize as HANDLE;
        if raw.is_null() || raw == INVALID_HANDLE_VALUE {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let own = match &self.peer {
            Some(peer) => duplicate(
                peer.as_raw_handle(),
                raw,
                current_process(),
                Some(SECTION_QUERY | SECTION_MAP_READ | SECTION_MAP_WRITE),
                true,
            )?,
            None => raw,
        };
        // SAFETY: a handle that is ours now, once.
        Ok(Handle(unsafe { OwnedHandle::from_raw_handle(own) }))
    }

    pub fn receive(&self) -> io::Result<Option<Received>> {
        let mut io = lock(&self.reading);
        let Some(len) = self.read_result(&mut io)? else {
            return Ok(None);
        };
        let mut frame = io.buffer[..len].to_vec();
        io.wipe();
        self.start_read(&mut io);
        drop(io);
        let received = self.decode(&frame);
        frame.fill(0);
        received.map(Some)
    }

    fn decode(&self, frame: &[u8]) -> io::Result<Received> {
        let count = usize::from(*frame.first().ok_or(io::ErrorKind::InvalidData)?);
        let start = 1 + 8 * count;
        if count > MAX_HANDLES || frame.len() <= start {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let handles = frame[1..start]
            .chunks_exact(8)
            .map(|value| {
                let value = u64::from_le_bytes(value.try_into().unwrap_or_default());
                self.take(value)
            })
            .collect::<io::Result<Vec<_>>>()?;
        Ok(Received {
            bytes: frame[start..].to_vec(),
            handles,
        })
    }

    /// Waits until the channel is ready. False if the other end has hung up;
    /// but as long as there is something to read, which the end itself
    /// counts as, waiting for that succeeds.
    pub fn wait(&self, interest: Interest, timeout: Option<Duration>) -> bool {
        match interest {
            Interest::Readable => {
                wait_for(&self.readable, timeout);
                true
            }
            Interest::Writable => {
                wait_for(&self.writable, timeout);
                let mut writing = lock(&self.writing);
                self.finish_write(&mut writing, false);
                let mut reading = lock(&self.reading);
                // A message that waits is no end yet.
                let _ = self.read_result(&mut reading);
                !writing.ended && !reading.ended
            }
        }
    }

    /// Whether something can be received right now.
    pub fn has_input(&self) -> bool {
        // SAFETY: an event of ours, no waiting.
        unsafe { WaitForSingleObject(self.readable.as_raw_handle(), 0) == WAIT_OBJECT_0 }
    }

    /// For the shim, which waits for the server and the channel together.
    pub fn wait_handle(&self) -> WaitHandle {
        self.readable.as_raw_handle() as WaitHandle
    }

    pub fn watch_readable(&self, f: impl FnMut() -> glib::ControlFlow + 'static) -> glib::SourceId {
        // Below GTK's redraw priority.
        watch::add(self.readable.as_handle(), glib::Priority::DEFAULT_IDLE, f)
    }

    pub fn watch_writable(&self, f: impl FnMut() -> glib::ControlFlow + 'static) -> glib::SourceId {
        watch::add(self.writable.as_handle(), glib::Priority::DEFAULT, f)
    }
}

impl Drop for Channel {
    fn drop(&mut self) {
        let pipe = self.pipe.as_raw_handle();
        let writing = self
            .writing
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        if writing.running && self.peer.is_none() {
            // The last words of a worker, as an error, should arrive.
            // SAFETY: an event of ours.
            unsafe { WaitForSingleObject(self.writable.as_raw_handle(), LAST_WORDS) };
        }
        let reading = self
            .reading
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner);
        for io in [writing, reading] {
            if io.running {
                let mut len = 0;
                // SAFETY: cancels the operation and waits until Windows is
                // done with its buffer, which goes away next.
                unsafe {
                    CancelIoEx(pipe, &*io.overlapped);
                    GetOverlappedResult(pipe, &*io.overlapped, &mut len, 1);
                }
                io.running = false;
            }
            io.buffer.fill(0);
        }
    }
}

// SAFETY: the handles are valid in every thread of the process, and all
// changing state is under the mutexes.
unsafe impl Sync for Channel {}

/// A new pipe in message mode with both of its ends, which nobody else can
/// have opened: the name is new and random, there is one instance, and the
/// client is checked.
fn pipe_pair() -> io::Result<(OwnedHandle, OwnedHandle)> {
    use std::hash::{BuildHasher, RandomState};
    let tail = RandomState::new().hash_one(std::time::SystemTime::now());
    let name = format!(r"\\.\pipe\lotse-rdp-{}-{tail:016x}", std::process::id());
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let size = MAX_FRAME as u32;
    // SAFETY: plain calls with a terminated name; the handles are new and
    // ours.
    unsafe {
        let server = CreateNamedPipeW(
            wide.as_ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            size,
            size,
            0,
            ptr::null(),
        );
        if server == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let server = OwnedHandle::from_raw_handle(server);
        let client = CreateFileW(
            wide.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
            ptr::null_mut(),
        );
        if client == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let client = OwnedHandle::from_raw_handle(client);
        let mode = PIPE_READMODE_MESSAGE;
        if SetNamedPipeHandleState(client.as_raw_handle(), &mode, ptr::null(), ptr::null()) == 0 {
            return Err(io::Error::last_os_error());
        }
        if super::pipe_client(&server) != Some(std::process::id()) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok((server, client))
    }
}

pub struct Worker {
    process: Rc<OwnedHandle>,
    /// The end has been reported.
    exited: Rc<Cell<bool>>,
}

impl Worker {
    /// Starts a worker and returns the channel to it. The worker gets its end
    /// as its input; the job of Lotse ends it with the main process.
    pub fn spawn(mut command: Command) -> io::Result<(Self, Channel)> {
        let (ours, theirs) = pipe_pair()?;
        let child = command
            .creation_flags(super::CREATE_NO_WINDOW)
            .stdin(Stdio::from(theirs))
            .spawn()?;
        let worker = Self::from_child(&child)?;
        let peer = worker.process.try_clone()?;
        match Channel::new(ours, Some(peer)) {
            Ok(channel) => Ok((worker, channel)),
            Err(err) => {
                worker.kill();
                Err(err)
            }
        }
    }

    /// Public for tests of the session, which play the worker themselves.
    pub fn from_child(child: &Child) -> io::Result<Self> {
        let process = duplicate(
            current_process(),
            child.as_raw_handle(),
            current_process(),
            None,
            false,
        )?;
        Ok(Self {
            // SAFETY: a new handle of ours.
            process: Rc::new(unsafe { OwnedHandle::from_raw_handle(process) }),
            exited: Rc::default(),
        })
    }

    /// Reports the end, once.
    pub fn watch(&self, f: impl FnOnce(Ending) + 'static) {
        let exited = self.exited.clone();
        // GLib waits on the handle, so it stays open as long as the watch.
        let process = self.process.clone();
        let mut f = Some(f);
        glib::child_watch_add_local(glib::Pid(process.as_raw_handle()), move |_, code| {
            let _ = &process;
            exited.set(true);
            if let Some(f) = f.take() {
                f(ending(code as u32));
            }
        });
    }

    pub fn exited(&self) -> bool {
        self.exited.get()
    }

    pub fn kill(&self) {
        if !self.exited.get() {
            // SAFETY: our handle of the process, which stays valid also after
            // the process ended; then this does nothing.
            unsafe { TerminateProcess(self.process.as_raw_handle(), KILLED) };
        }
    }

    #[cfg(test)]
    pub fn pid(&self) -> i32 {
        // SAFETY: our handle of the process.
        let pid = unsafe {
            windows_sys::Win32::System::Threading::GetProcessId(self.process.as_raw_handle())
        };
        pid as i32
    }
}

/// Codes of the kind 0xC0000000 are errors of the system: an access
/// violation, a failed check, or KILLED.
fn ending(code: u32) -> Ending {
    if code & 0xC000_0000 == 0xC000_0000 {
        Ending::Crashed { signal: None }
    } else {
        Ending::Exited
    }
}

/// Takes the channel from the input and protects the process. The main
/// process may have ended before; the end of the channel covers that.
pub fn enter_worker() -> Result<Channel, EnterError> {
    harden();
    take_channel().map_err(|_| EnterError::NoChannel)
}

/// No dialogs on errors and no report to Windows Error Reporting, which would
/// take the memory of the process along: it will hold a password.
fn harden() {
    // SAFETY: sets flags of this process.
    unsafe {
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX)
    };
}

/// The input must be the client end of a pipe in message mode. It becomes
/// ours alone, not inherited by anything that the worker starts, and the
/// input is NUL from then on.
fn take_channel() -> io::Result<Channel> {
    let null = std::fs::File::open("NUL")?;
    // SAFETY: plain calls on the standard input, which is taken over once.
    unsafe {
        let input = GetStdHandle(STD_INPUT_HANDLE);
        if input.is_null() || input == INVALID_HANDLE_VALUE || GetFileType(input) != FILE_TYPE_PIPE
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut flags = 0;
        let info = GetNamedPipeInfo(
            input,
            &mut flags,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        if info == 0 || flags & PIPE_TYPE_MESSAGE == 0 || flags & PIPE_SERVER_END != 0 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let own = duplicate(current_process(), input, current_process(), None, true)?;
        let own = OwnedHandle::from_raw_handle(own);
        SetStdHandle(STD_INPUT_HANDLE, null.into_raw_handle());
        Channel::new(own, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn messages_carry_handles() {
        let (a, b) = Channel::pair().expect("pair");
        assert!(!b.has_input());
        let handles = [1, 2].map(|n| Handle::write_blob(&[n; 3]).expect("blob"));
        a.send(b"x", &handles).expect("send");
        assert!(b.wait(Interest::Readable, None) && b.has_input());
        let got = b.receive().expect("receive").expect("message");
        assert_eq!(got.bytes, b"x");
        // In order, and readable more than once.
        let read = |h: &Handle| h.try_clone().and_then(|h| h.read_blob(3)).expect("read");
        assert_eq!(
            got.handles.iter().map(read).collect::<Vec<_>>(),
            [[1; 3], [2; 3]]
        );
        assert_eq!(read(&got.handles[0]), [1; 3]);
        // The other way, as from a worker.
        b.send(b"back", &[Handle::write_blob(&[9; 2]).expect("blob")])
            .expect("send");
        assert!(a.wait(Interest::Readable, Some(Duration::from_secs(5))));
        let got = a.receive().expect("receive").expect("message");
        assert_eq!(got.bytes, b"back");
        let blob = got.handles.into_iter().next().expect("handle");
        assert_eq!(blob.read_blob(2).expect("read"), [9; 2]);
        // What was sent before the hang-up can still be read.
        a.send(b"last", &[]).expect("send");
        drop(a);
        assert!(b.wait(Interest::Readable, None));
        assert_eq!(
            b.receive().expect("receive").expect("message").bytes,
            b"last"
        );
        // The end counts as something to read, but nobody waits for room.
        assert!(b.wait(Interest::Readable, None) && b.has_input());
        assert!(b.receive().expect("receive").is_none());
        assert!(!b.wait(Interest::Writable, None));
        let err = b.send(b"x", &[]).expect_err("gone");
        assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn empty_and_large_messages_are_refused() {
        let (a, b) = Channel::pair().expect("pair");
        assert!(a.send(b"", &[]).is_err());
        assert!(a.send(&vec![0; MAX_MESSAGE + 1], &[]).is_err());
        a.send(&vec![1; MAX_MESSAGE], &[]).expect("largest message");
        assert!(b.wait(Interest::Readable, Some(Duration::from_secs(5))));
        let got = b.receive().expect("receive").expect("message");
        assert_eq!(got.bytes.len(), MAX_MESSAGE);
        let err = b.receive().err().expect("empty");
        assert_eq!(err.kind(), io::ErrorKind::WouldBlock);
    }

    #[test]
    fn waiting_ends_after_the_timeout() {
        let (a, b) = Channel::pair().expect("pair");
        let start = Instant::now();
        assert!(b.wait(Interest::Readable, Some(Duration::from_millis(30))));
        assert!(start.elapsed() >= Duration::from_millis(30));
        // Nobody reads: sending blocks at some point, and reading ends that.
        while a.send(&[0; 1024], &[]).is_ok() {}
        let writable = || {
            let start = Instant::now();
            a.wait(Interest::Writable, Some(Duration::from_secs(2)));
            start.elapsed() < Duration::from_secs(2)
        };
        assert!(!writable());
        while b.receive().is_ok() {}
        assert!(writable());
    }

    #[test]
    fn endings() {
        assert_eq!(ending(0), Ending::Exited);
        assert_eq!(ending(3), Ending::Exited);
        assert_eq!(ending(0xC000_0005), Ending::Crashed { signal: None });
        assert_eq!(ending(KILLED), Ending::Crashed { signal: None });
    }

    /// The other side of `a_worker_gets_its_channel_and_handles`, run in a
    /// process of its own.
    #[test]
    #[ignore = "started by another test as a worker"]
    fn play_the_worker() {
        if std::env::var_os("LOTSE_TEST_WORKER").is_none() {
            return;
        }
        let channel = enter_worker().expect("channel");
        assert!(channel.wait(Interest::Readable, Some(Duration::from_secs(10))));
        let got = channel.receive().expect("receive").expect("message");
        let blob = got.handles.into_iter().next().expect("handle");
        let mut bytes = blob.read_blob(got.bytes.len()).expect("read");
        bytes.reverse();
        let reply = Handle::write_blob(&bytes).expect("blob");
        channel.send(&got.bytes, &[reply]).expect("send");
        // Ends at once: the reply still arrives.
    }

    #[test]
    fn a_worker_gets_its_channel_and_handles() {
        let mut command = Command::new(std::env::current_exe().expect("test program"));
        command
            .args([
                "platform::windows::rdp::tests::play_the_worker",
                "--exact",
                "--ignored",
                "--quiet",
            ])
            .env("LOTSE_TEST_WORKER", "1")
            .stdout(Stdio::null());
        let (worker, channel) = Worker::spawn(command).expect("worker");
        let blob = Handle::write_blob(b"abc").expect("blob");
        channel.send(b"xyz", &[blob]).expect("send");
        assert!(channel.wait(Interest::Readable, Some(Duration::from_secs(20))));
        let got = channel.receive().expect("receive").expect("reply");
        assert_eq!(got.bytes, b"xyz");
        let reply = got.handles.into_iter().next().expect("handle");
        assert_eq!(reply.read_blob(3).expect("read"), b"cba");
        assert!(channel.wait(Interest::Readable, Some(Duration::from_secs(20))));
        assert!(channel.receive().expect("receive").is_none());
        assert!(worker.pid() > 0);
    }

    /// Uses the default main context, which other tests here do not.
    #[test]
    fn workers_are_watched_and_killed() {
        let start = |program: &str, args: &[&str]| {
            let mut command = Command::new(program);
            command.args(args).stdout(Stdio::null());
            let (worker, ours) = Worker::spawn(command).expect("start");
            let ends = Rc::new(std::cell::RefCell::new(Vec::new()));
            let log = ends.clone();
            worker.watch(move |ending| log.borrow_mut().push(ending));
            (ours, worker, ends)
        };
        let run = |limit: u64, until: &dyn Fn() -> bool| {
            let end = Instant::now() + Duration::from_millis(limit);
            while Instant::now() < end && !until() {
                glib::MainContext::default().iteration(false);
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        let (channel, worker, ends) = start("ping", &["-n", "60", "127.0.0.1"]);
        run(500, &|| false);
        assert!(!worker.exited() && ends.borrow().is_empty());
        worker.kill();
        run(10_000, &|| worker.exited());
        assert_eq!(*ends.borrow(), [Ending::Crashed { signal: None }]);
        // Nothing happens to a process that has ended.
        worker.kill();
        // Only the worker held the other end.
        assert!(channel.wait(Interest::Readable, Some(Duration::from_secs(5))));
        assert!(channel.receive().is_ok_and(|message| message.is_none()));
        let (_channel, worker, ends) = start("cmd", &["/c", "exit 1"]);
        run(10_000, &|| worker.exited());
        assert_eq!(*ends.borrow(), [Ending::Exited]);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Sealed memfds, a SOCK_SEQPACKET socket pair and PR_SET_PDEATHSIG.

use std::cell::Cell;
use std::io;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;

use super::{ipc, shm};
use crate::platform::rdp::{Ending, EnterError, Interest, Received};
pub use shm::Mapping;

/// What the shim waits for.
pub type WaitHandle = isize;

/// A memfd.
pub struct Handle(OwnedFd);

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
        Mapping::new(self.0.as_fd(), size, writable)
    }
}

pub struct Channel(OwnedFd);

impl Channel {
    pub fn pair() -> io::Result<(Self, Self)> {
        let (a, b) = ipc::pair()?;
        Ok((Self(a), Self(b)))
    }

    pub fn send(&self, bytes: &[u8], handles: &[Handle]) -> io::Result<()> {
        let raw: Vec<_> = handles.iter().map(|h| h.0.as_raw_fd()).collect();
        ipc::send_raw(self.0.as_fd(), bytes, &raw)
    }

    pub fn receive(&self) -> io::Result<Option<Received>> {
        let received = ipc::receive(self.0.as_fd())?;
        Ok(received.map(|ipc::Received { bytes, fds }| Received {
            bytes,
            handles: fds.into_iter().map(Handle).collect(),
        }))
    }

    /// Waits until the channel is ready. False if the other end has hung up; but
    /// as long as there is something to read, which the end itself counts as,
    /// waiting for that succeeds.
    pub fn wait(&self, interest: Interest, timeout: Option<Duration>) -> bool {
        let events = match interest {
            Interest::Readable => libc::POLLIN,
            Interest::Writable => libc::POLLOUT,
        };
        let mut poll = libc::pollfd {
            fd: self.0.as_raw_fd(),
            events,
            revents: 0,
        };
        let millis = timeout.map_or(-1, |t| {
            i32::try_from(t.as_micros().div_ceil(1000)).unwrap_or(i32::MAX)
        });
        // SAFETY: one valid pollfd.
        unsafe { libc::poll(&mut poll, 1, millis) };
        // Data that arrived before the hang-up can still be read.
        poll.revents & libc::POLLIN != 0 || poll.revents & (libc::POLLHUP | libc::POLLERR) == 0
    }

    /// Whether something can be received right now.
    pub fn has_input(&self) -> bool {
        let mut poll = libc::pollfd {
            fd: self.0.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd, no waiting.
        unsafe { libc::poll(&mut poll, 1, 0) > 0 && poll.revents & libc::POLLIN != 0 }
    }

    /// For the shim, which waits for the server and the channel together.
    pub fn wait_handle(&self) -> WaitHandle {
        // Lossless: a descriptor is a C int.
        self.0.as_raw_fd() as WaitHandle
    }

    pub fn watch_readable(
        &self,
        mut f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        // Below GTK's redraw priority.
        glib::unix_fd_add_local_full(
            self.0.as_raw_fd(),
            glib::Priority::DEFAULT_IDLE,
            glib::IOCondition::IN,
            move |_, _| f(),
        )
    }

    pub fn watch_writable(
        &self,
        mut f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        glib::unix_fd_add_local(self.0.as_raw_fd(), glib::IOCondition::OUT, move |_, _| f())
    }
}

pub struct Worker {
    pid: i32,
    /// The process has been reaped, so the PID may belong to another one.
    exited: Rc<Cell<bool>>,
}

impl Worker {
    /// Starts a worker and returns the channel to it. Must be called on the main
    /// thread: PR_SET_PDEATHSIG is tied to the thread that created the process.
    pub fn spawn(mut command: Command) -> io::Result<(Self, Channel)> {
        let (ours, theirs) = Channel::pair()?;
        let child = command.stdin(Stdio::from(theirs.0)).spawn()?;
        Ok((Self::from_child(&child)?, ours))
    }

    /// Public for tests of the session, which play the worker themselves.
    pub fn from_child(child: &Child) -> io::Result<Self> {
        Ok(Self {
            pid: i32::try_from(child.id()).map_err(|_| io::ErrorKind::InvalidData)?,
            exited: Rc::default(),
        })
    }

    /// Reports the end, once.
    pub fn watch(&self, f: impl FnOnce(Ending) + 'static) {
        let exited = self.exited.clone();
        let mut f = Some(f);
        glib::child_watch_add_local(glib::Pid(self.pid), move |_, status| {
            exited.set(true);
            if let Some(f) = f.take() {
                f(ending(status));
            }
        });
    }

    pub fn exited(&self) -> bool {
        self.exited.get()
    }

    pub fn kill(&self) {
        if !self.exited.get() {
            // SAFETY: the process has not been reaped yet (that happens in the
            // child watch on this thread), so the PID is still ours.
            unsafe { libc::kill(self.pid, libc::SIGKILL) };
        }
    }

    #[cfg(test)]
    pub fn pid(&self) -> i32 {
        self.pid
    }
}

fn ending(status: i32) -> Ending {
    if libc::WIFSIGNALED(status) {
        Ending::Crashed {
            signal: Some(libc::WTERMSIG(status)),
        }
    } else {
        Ending::Exited
    }
}

/// The parent may have died before PDEATHSIG was set; the end of the stream on
/// the channel covers that.
pub fn enter_worker() -> Result<Channel, EnterError> {
    if !harden() {
        return Err(EnterError::Unprotected);
    }
    take_channel().map_err(|_| EnterError::NoChannel)
}

/// Takes the channel from stdin and replaces stdin by /dev/null.
fn take_channel() -> io::Result<Channel> {
    let null = std::fs::OpenOptions::new().read(true).open("/dev/null")?;
    // SAFETY: plain calls on descriptors; the duplicate is new and ours.
    unsafe {
        let fd = libc::fcntl(0, libc::F_DUPFD_CLOEXEC, 3);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let fd = OwnedFd::from_raw_fd(fd);
        let flags = libc::fcntl(fd.as_raw_fd(), libc::F_GETFL);
        if flags < 0 || libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK) < 0 {
            return Err(io::Error::last_os_error());
        }
        if libc::dup2(null.as_raw_fd(), 0) < 0 {
            return Err(io::Error::last_os_error());
        }
        let mut kind: libc::c_int = 0;
        let mut len = libc::socklen_t::try_from(size_of_val(&kind)).unwrap_or(0);
        let rc = libc::getsockopt(
            fd.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_TYPE,
            (&raw mut kind).cast(),
            &mut len,
        );
        if rc != 0 || kind != libc::SOCK_SEQPACKET {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(Channel(fd))
    }
}

/// Ties the process to its parent and keeps its memory out of core dumps: it
/// will hold a password. Must run before anything else.
fn harden() -> bool {
    // SAFETY: prctl calls without pointers, except for a valid C string, and
    // resetting signals to their default action.
    unsafe {
        // Rust's own handlers, meant for stack overflows, would swallow the
        // first of these signals when it comes from outside.
        libc::signal(libc::SIGSEGV, libc::SIG_DFL);
        libc::signal(libc::SIGBUS, libc::SIG_DFL);
        libc::prctl(libc::PR_SET_NAME, c"lotse-rdp".as_ptr());
        // The kernel reads these arguments as unsigned long.
        let zero: libc::c_ulong = 0;
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as libc::c_ulong) == 0
            && libc::prctl(libc::PR_SET_DUMPABLE, zero) == 0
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
        assert!(b.has_input() && b.wait(Interest::Readable, None));
        let got = b.receive().expect("receive").expect("message");
        assert_eq!(got.bytes, b"x");
        // In order, and readable more than once.
        let read = |h: &Handle| h.try_clone().and_then(|h| h.read_blob(3)).expect("read");
        assert_eq!(
            got.handles.iter().map(read).collect::<Vec<_>>(),
            [[1; 3], [2; 3]]
        );
        assert_eq!(read(&got.handles[0]), [1; 3]);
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
        assert_eq!(ending(3 << 8), Ending::Exited);
        let signal = Some(libc::SIGSEGV);
        assert_eq!(ending(libc::SIGSEGV), Ending::Crashed { signal });
    }

    /// Run with: scripts/ui-test.sh, because it uses the main context.
    #[test]
    #[ignore = "needs the main context"]
    fn workers_are_watched_and_killed() {
        let start = |program: &str, args: &[&str]| {
            let mut command = Command::new(program);
            command.args(args);
            let (worker, ours) = Worker::spawn(command).expect("start");
            let ends = Rc::new(std::cell::RefCell::new(Vec::new()));
            let log = ends.clone();
            worker.watch(move |ending| log.borrow_mut().push(ending));
            (ours, worker, ends)
        };
        let run = || {
            let end = Instant::now() + Duration::from_millis(500);
            while Instant::now() < end {
                glib::MainContext::default().iteration(false);
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        let (channel, worker, ends) = start("sleep", &["60"]);
        run();
        assert!(!worker.exited() && ends.borrow().is_empty());
        worker.kill();
        run();
        assert!(worker.exited());
        let signal = Some(libc::SIGKILL);
        assert_eq!(*ends.borrow(), [Ending::Crashed { signal }]);
        // Nothing happens to whoever has the PID now.
        worker.kill();
        // Only the worker held the other end.
        assert!(channel.receive().is_ok_and(|message| message.is_none()));
        let (_channel, worker, ends) = start("false", &[]);
        run();
        assert!(worker.exited());
        assert_eq!(*ends.borrow(), [Ending::Exited]);
    }
}

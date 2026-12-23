// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared memory without a name, a stream socket pair, and a kqueue that waits
//! for the end of the main process. The worker itself is as on Linux.

use std::cell::{Cell, RefCell};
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

/// Shared memory.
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

pub struct Channel {
    socket: OwnedFd,
    reader: RefCell<ipc::Reader>,
}

impl Channel {
    fn new(socket: OwnedFd) -> Self {
        Self {
            socket,
            reader: RefCell::default(),
        }
    }

    pub fn pair() -> io::Result<(Self, Self)> {
        let (a, b) = ipc::pair()?;
        Ok((Self::new(a), Self::new(b)))
    }

    pub fn send(&self, bytes: &[u8], handles: &[Handle]) -> io::Result<()> {
        let raw: Vec<_> = handles.iter().map(|h| h.0.as_raw_fd()).collect();
        ipc::send_raw(self.socket.as_fd(), bytes, &raw)
    }

    pub fn receive(&self) -> io::Result<Option<Received>> {
        let received = self.reader.borrow_mut().receive(self.socket.as_fd())?;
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
            fd: self.socket.as_raw_fd(),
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
            fd: self.socket.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd, no waiting.
        unsafe { libc::poll(&mut poll, 1, 0) > 0 && poll.revents & libc::POLLIN != 0 }
    }

    /// For the shim, which waits for the server and the channel together.
    pub fn wait_handle(&self) -> WaitHandle {
        // Lossless: a descriptor is a C int.
        self.socket.as_raw_fd() as WaitHandle
    }

    pub fn watch_readable(
        &self,
        mut f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        // Below GTK's redraw priority.
        glib::unix_fd_add_local_full(
            self.socket.as_raw_fd(),
            glib::Priority::DEFAULT_IDLE,
            glib::IOCondition::IN,
            move |_, _| f(),
        )
    }

    pub fn watch_writable(
        &self,
        mut f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        glib::unix_fd_add_local(
            self.socket.as_raw_fd(),
            glib::IOCondition::OUT,
            move |_, _| f(),
        )
    }
}

pub struct Worker {
    pid: i32,
    /// The process has been reaped, so the PID may belong to another one.
    exited: Rc<Cell<bool>>,
}

impl Worker {
    /// Starts a worker and returns the channel to it.
    pub fn spawn(mut command: Command) -> io::Result<(Self, Channel)> {
        let (ours, theirs) = Channel::pair()?;
        let child = command.stdin(Stdio::from(theirs.socket)).spawn()?;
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

pub fn enter_worker() -> Result<Channel, EnterError> {
    // SAFETY: the worker has just started and has no other thread.
    unsafe { super::bundle::use_bundled_openssl() };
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
        if rc != 0 || kind != libc::SOCK_STREAM {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(Channel::new(fd))
    }
}

/// Ties the process to its parent and keeps others from its memory, which will
/// hold a password: no core dumps, and no debugger. Must run before anything
/// else.
fn harden() -> bool {
    let none = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: plain calls, one of them with a structure of our own, and
    // resetting signals to their default action.
    let hidden = unsafe {
        // Rust's own handlers, meant for stack overflows, would swallow the
        // first of these signals when it comes from outside.
        libc::signal(libc::SIGSEGV, libc::SIG_DFL);
        libc::signal(libc::SIGBUS, libc::SIG_DFL);
        libc::setrlimit(libc::RLIMIT_CORE, &none) == 0
            && libc::ptrace(libc::PT_DENY_ATTACH, 0, std::ptr::null_mut(), 0) == 0
    };
    hidden && end_with_parent().is_ok()
}

/// Kills this process as soon as its parent has ended, however that happens.
/// The end of the stream on the channel says so as well, but not while the
/// worker is busy with the server.
fn end_with_parent() -> io::Result<()> {
    // SAFETY: plain calls; the new descriptor is ours, and the event is a
    // structure of our own.
    let queue = unsafe {
        let parent = libc::getppid();
        let queue = libc::kqueue();
        if queue < 0 {
            return Err(io::Error::last_os_error());
        }
        let queue = OwnedFd::from_raw_fd(queue);
        let mut event: libc::kevent = std::mem::zeroed();
        event.ident = libc::uintptr_t::try_from(parent).map_err(|_| io::ErrorKind::NotFound)?;
        event.filter = libc::EVFILT_PROC;
        event.flags = libc::EV_ADD;
        event.fflags = libc::NOTE_EXIT;
        let null = std::ptr::null_mut();
        if libc::kevent(queue.as_raw_fd(), &event, 1, null, 0, std::ptr::null()) != 0 {
            return Err(io::Error::last_os_error());
        }
        // It ended before the kernel was asked: then 1 is the parent, and it
        // was from the start or has become it.
        if parent == 1 || libc::getppid() != parent {
            return Err(io::ErrorKind::NotFound.into());
        }
        queue
    };
    std::thread::Builder::new()
        .name("parent".to_owned())
        .spawn(move || {
            // SAFETY: as above; the signal goes to this very process.
            unsafe {
                let mut event: libc::kevent = std::mem::zeroed();
                let (fd, null) = (queue.as_raw_fd(), std::ptr::null());
                while libc::kevent(fd, null, 0, &mut event, 1, null.cast()) < 0
                    && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted
                {
                }
                libc::kill(libc::getpid(), libc::SIGKILL);
            }
        })?;
    Ok(())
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
    fn the_other_end_gets_shared_memory_that_was_dropped() {
        let (a, b) = Channel::pair().expect("pair");
        for n in 0..50 {
            // Dropped before it is received.
            let blob = Handle::write_blob(&[n; 70_000]).expect("blob");
            a.send(&[n], &[blob]).expect("send");
        }
        for n in 0..50 {
            let got = b.receive().expect("receive").expect("message");
            let blob = got.handles.into_iter().next().expect("handle");
            assert_eq!(blob.read_blob(70_000).expect("read"), [n; 70_000]);
        }
    }

    /// Runs one of the ignored tests below in a process of its own.
    fn play(name: &str) -> Command {
        let mut command = Command::new(std::env::current_exe().expect("test program"));
        let name = format!("platform::macos::rdp::tests::{name}");
        command
            .args([&name, "--exact", "--ignored", "--quiet"])
            .env("LOTSE_TEST_PLAY", "1")
            .stdout(Stdio::null());
        command
    }

    fn playing() -> bool {
        std::env::var_os("LOTSE_TEST_PLAY").is_some()
    }

    #[test]
    #[ignore = "started by another test as a worker"]
    fn play_the_worker() {
        if !playing() {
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
        let (worker, channel) = Worker::spawn(play("play_the_worker")).expect("worker");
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

    /// A worker that never looks at its channel.
    #[test]
    #[ignore = "started by another test as a worker"]
    fn play_a_busy_worker() {
        if !playing() {
            return;
        }
        let channel = enter_worker().expect("channel");
        let pid = std::process::id().to_le_bytes();
        channel.send(&pid, &[]).expect("send");
        std::thread::sleep(Duration::from_secs(30));
    }

    /// Stands for Lotse: starts a worker, passes its number on and is killed.
    #[test]
    #[ignore = "started by another test as the main process"]
    fn play_the_main_process() {
        if !playing() {
            return;
        }
        let outer = take_channel().expect("channel");
        let (_worker, channel) = Worker::spawn(play("play_a_busy_worker")).expect("worker");
        assert!(channel.wait(Interest::Readable, Some(Duration::from_secs(20))));
        let got = channel.receive().expect("receive").expect("message");
        outer.send(&got.bytes, &[]).expect("send");
        std::thread::sleep(Duration::from_secs(30));
    }

    #[test]
    fn a_worker_ends_with_a_main_process_that_is_killed() {
        let (main, channel) = Worker::spawn(play("play_the_main_process")).expect("start");
        assert!(channel.wait(Interest::Readable, Some(Duration::from_secs(40))));
        let got = channel.receive().expect("receive").expect("message");
        let pid = u32::from_le_bytes(got.bytes.try_into().expect("a number"));
        let alive = crate::platform::alive;
        assert!(alive(pid));
        main.kill();
        let end = Instant::now() + Duration::from_secs(5);
        while alive(pid) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!alive(pid));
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

    /// Uses the default main context, which other tests here do not.
    #[test]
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

    /// A whole session without the window, whose tests cannot run on macOS:
    /// the test program has no main thread to give to AppKit. Needs
    /// scripts/rdp-test-server.c on 127.0.0.1:3390 with the account lotsetest
    /// and the password throwaway, what it prints in the file LOTSE_TEST_RDP_LOG,
    /// and Lotse as LOTSE_TEST_WORKER.
    #[test]
    #[ignore = "needs the RDP test server"]
    fn a_session_with_a_real_server() {
        use lotse_core::rdp::proto::{Button, ClipMode, Decode, Status, ToMain, ToWorker};
        use lotse_core::rdp::secret::Secret;

        /// The main process, reduced to what the worker needs from it.
        struct Main {
            channel: Channel,
            maps: Vec<Mapping>,
            size: (u32, u32),
            frames: usize,
            log: std::path::PathBuf,
            start: usize,
        }
        impl Main {
            fn send(&self, message: &ToWorker) {
                self.channel.send(&message.encode(), &[]).expect("send");
            }
            /// Everything until the message that is wanted.
            fn until(
                &mut self,
                what: &str,
                wanted: impl Fn(&ToMain) -> bool,
            ) -> (ToMain, Vec<Handle>) {
                let end = Instant::now() + Duration::from_secs(15);
                loop {
                    assert!(Instant::now() < end, "no {what}");
                    self.channel
                        .wait(Interest::Readable, Some(Duration::from_millis(200)));
                    let got = match self.channel.receive() {
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => continue,
                        other => other
                            .expect("receive")
                            .unwrap_or_else(|| panic!("end, no {what}")),
                    };
                    let message = ToMain::decode(&got.bytes).expect("valid");
                    match &message {
                        ToMain::NeedBuffers { width, height } => {
                            let bytes = *width as usize * *height as usize * 4;
                            let new = [(); 2].map(|()| Handle::create(bytes).expect("memory"));
                            self.maps = new
                                .iter()
                                .map(|h| h.map(bytes, false).expect("map"))
                                .collect();
                            self.size = (*width, *height);
                            let generation = self.generation() + 1;
                            self.frames = 0;
                            GENERATION.set(generation);
                            let answer = ToWorker::Buffers {
                                generation,
                                width: *width,
                                height: *height,
                            };
                            self.channel.send(&answer.encode(), &new).expect("send");
                        }
                        ToMain::Frame {
                            generation, index, ..
                        } if *generation == self.generation() => {
                            self.frames += 1;
                            self.send(&ToWorker::Release {
                                generation: *generation,
                                index: *index,
                            });
                        }
                        ToMain::Error { text } => panic!("{text}"),
                        _ => {}
                    }
                    if wanted(&message) {
                        return (message, got.handles);
                    }
                }
            }
            fn generation(&self) -> u32 {
                GENERATION.get()
            }
            /// What the server has printed since this test began.
            fn log(&self) -> String {
                let text = std::fs::read(&self.log).expect("log");
                String::from_utf8_lossy(&text[self.start..]).into_owned()
            }
            fn reported(&self, line: &str) {
                let end = Instant::now() + Duration::from_secs(5);
                while !self.log().lines().any(|l| l == line) {
                    assert!(Instant::now() < end, "no {line:?} in\n{}", self.log());
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
            fn press(&self, virtual_keycode: u32) {
                for pressed in [true, false] {
                    let keycode = crate::platform::rdp_keycode(virtual_keycode, pressed);
                    let keycode = keycode.expect("a place");
                    self.send(&ToWorker::Key { keycode, pressed });
                }
            }
        }
        thread_local! {
            static GENERATION: Cell<u32> = const { Cell::new(0) };
        }

        let program = std::env::var_os("LOTSE_TEST_WORKER").expect("LOTSE_TEST_WORKER");
        let log = std::path::PathBuf::from(std::env::var_os("LOTSE_TEST_RDP_LOG").expect("log"));
        let start = std::fs::read(&log).expect("log").len();
        let mut command = Command::new(program);
        command.arg("--rdp-worker");
        let (worker, channel) = Worker::spawn(command).expect("worker");
        let mut main = Main {
            channel,
            maps: Vec::new(),
            size: (0, 0),
            frames: 0,
            log,
            start,
        };
        main.send(&ToWorker::Connect {
            host: "127.0.0.1".to_owned(),
            port: 3390,
            user: "lotsetest".to_owned(),
            domain: String::new(),
            width: 1280,
            height: 800,
            scale: 200,
            layout: 0x0407,
            clipboard: ClipMode::Both,
            decode: Decode::Auto,
        });
        // What the worker has open must not grow with each time it waits.
        let open = || {
            let pid = worker.pid().to_string();
            let out = Command::new("/usr/sbin/lsof").args(["-p", &pid]).output();
            String::from_utf8_lossy(&out.expect("lsof").stdout)
                .lines()
                .count()
        };
        main.until("certificate", |m| matches!(m, ToMain::Certificate { .. }));
        main.send(&ToWorker::CertificateAnswer { accept: true });
        main.until("question", |m| matches!(m, ToMain::NeedCredentials { .. }));
        main.send(&ToWorker::Credentials {
            user: "lotsetest".to_owned(),
            domain: String::new(),
            password: Secret::new("throwaway".to_owned()),
        });
        main.until("connection", |m| *m == ToMain::Status(Status::Connected));
        let (frame, _) = main.until("frame", |m| matches!(m, ToMain::Frame { .. }));
        let ToMain::Frame { index, .. } = frame else {
            unreachable!()
        };
        assert_eq!(main.size, (1280, 800));
        let map = &main.maps[usize::from(index)];
        // SAFETY: the mapping has this size; the worker has no new image yet.
        let pixels = unsafe { std::slice::from_raw_parts(map.as_ptr(), map.len()) };
        assert!(
            pixels.chunks_exact(4).any(|p| p[..3] != [0; 3]),
            "a black image"
        );

        // A, an arrow, the right Option as AltGr.
        for key in [0x00, 0x7E, 0x3D] {
            main.press(key);
        }
        main.reported("key 1e down");
        main.reported("key 1e up");
        main.reported("key 48 down extended");
        main.reported("key 38 up extended");
        main.send(&ToWorker::MouseMove { x: 100, y: 50 });
        for pressed in [true, false] {
            main.send(&ToWorker::MouseButton {
                button: Button::Left,
                pressed,
                x: 100,
                y: 50,
            });
        }
        main.reported("mouse 0800 100 50");
        main.reported("mouse 9000 100 50");
        main.reported("mouse 1000 100 50");

        let before = open();
        for _ in 0..200 {
            main.press(0x00);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(open() <= before + 3, "{} files, then {}", before, open());

        // F10 copies a long text there, which comes in shared memory.
        main.press(0x6D);
        main.until("offer", |m| {
            matches!(m, ToMain::ClipboardKinds { text: true, .. })
        });
        main.send(&ToWorker::ClipboardRequest);
        let (text, handles) = main.until("text", |m| {
            matches!(
                m,
                ToMain::ClipboardData { .. } | ToMain::ClipboardText { .. }
            )
        });
        let ToMain::ClipboardData { size } = text else {
            panic!("not long: {text:?}")
        };
        let blob = handles.into_iter().next().expect("handle");
        let bytes = blob.read_blob(size as usize).expect("read");
        assert!(bytes.len() > 32 * 1024 && String::from_utf8(bytes).is_ok());

        main.send(&ToWorker::Resize {
            width: 1000,
            height: 700,
            scale: 200,
        });
        main.until("new size", |m| {
            matches!(
                m,
                ToMain::NeedBuffers {
                    width: 1000,
                    height: 700
                }
            )
        });
        main.until("frame of the new size", |m| {
            matches!(m, ToMain::Frame { .. })
        });
        main.send(&ToWorker::Disconnect);
        let end = Instant::now() + Duration::from_secs(5);
        while !matches!(main.channel.receive(), Ok(None)) {
            assert!(Instant::now() < end, "the worker does not end");
            std::thread::sleep(Duration::from_millis(10));
        }
        main.reported("disconnected");
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Whole messages with file descriptors over a stream socket: macOS has no
//! SOCK_SEQPACKET for local sockets. In front of each message stand its length
//! and the number of its descriptors, 4 bytes each.

use std::io;
use std::mem::{size_of, zeroed};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};
use std::ptr;

use lotse_core::rdp::proto::MAX_MESSAGE;
use lotse_core::rdp::secret::wipe;

/// File descriptors per message: the two pixel buffers.
const MAX_FDS: usize = 2;
const HEADER: usize = 8;
const MAX_FRAME: usize = HEADER + MAX_MESSAGE;
/// Room for the control message, aligned as cmsghdr requires.
#[repr(C, align(8))]
struct Control([u8; 64]);

fn set_option(fd: &OwnedFd, name: libc::c_int, value: usize) -> io::Result<()> {
    let value = libc::c_int::try_from(value).map_err(|_| io::ErrorKind::InvalidInput)?;
    let size = libc::socklen_t::try_from(size_of_val(&value)).unwrap_or(0);
    let value = (&raw const value).cast();
    // SAFETY: a C int and its size.
    let rc = unsafe { libc::setsockopt(fd.as_raw_fd(), libc::SOL_SOCKET, name, value, size) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// A pair of connected sockets that never block. A program that another thread
/// starts between the first two calls could inherit them, since macOS has no
/// SOCK_CLOEXEC; a worker does not outlive Lotse even then (`rdp::harden`).
pub fn pair() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut fds = [0; 2];
    // SAFETY: `fds` has room for the two descriptors that the call writes;
    // they are open then and owned by nobody else.
    let pair = unsafe {
        if libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM, 0, fds.as_mut_ptr()) != 0 {
            return Err(io::Error::last_os_error());
        }
        [OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])]
    };
    for fd in &pair {
        // SAFETY: plain calls on an open descriptor.
        unsafe {
            if libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) < 0
                || libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) < 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        // macOS has no MSG_NOSIGNAL.
        set_option(fd, libc::SO_NOSIGPIPE, 1)?;
        set_option(fd, libc::SO_SNDBUF, 4 * MAX_FRAME)?;
        // Not only for reading: with the default one, a socket that was full
        // does not become writable again, however much is read.
        set_option(fd, libc::SO_RCVBUF, 4 * MAX_FRAME)?;
        // With less room than the largest message the socket is not writable
        // and takes nothing, so that a message is sent whole or not at all.
        set_option(fd, libc::SO_SNDLOWAT, MAX_FRAME)?;
    }
    let [a, b] = pair;
    Ok((a, b))
}

/// Sends one message. `WouldBlock` means that nothing was sent.
pub fn send_raw(socket: BorrowedFd, bytes: &[u8], raw: &[RawFd]) -> io::Result<()> {
    if bytes.is_empty() || bytes.len() > MAX_MESSAGE || raw.len() > MAX_FDS {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // Both are small, as was just checked.
    let mut head = [0; HEADER];
    head[..4].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    head[4..].copy_from_slice(&(raw.len() as u32).to_le_bytes());
    let mut control = Control([0; 64]);
    let mut iov = [
        libc::iovec {
            iov_base: head.as_mut_ptr().cast(),
            iov_len: HEADER,
        },
        libc::iovec {
            iov_base: bytes.as_ptr().cast_mut().cast(),
            iov_len: bytes.len(),
        },
    ];
    // SAFETY: an all-zero msghdr is valid; it is filled in below.
    let mut header: libc::msghdr = unsafe { zeroed() };
    header.msg_iov = iov.as_mut_ptr();
    header.msg_iovlen = 2;
    if !raw.is_empty() {
        let len = size_of_val(raw);
        // SAFETY: the control buffer is aligned and larger than
        // CMSG_SPACE(MAX_FDS * 4), and `raw` holds `len` bytes.
        unsafe {
            header.msg_control = control.0.as_mut_ptr().cast();
            header.msg_controllen = libc::CMSG_SPACE(len as u32);
            let cmsg = libc::CMSG_FIRSTHDR(&header);
            (*cmsg).cmsg_level = libc::SOL_SOCKET;
            (*cmsg).cmsg_type = libc::SCM_RIGHTS;
            (*cmsg).cmsg_len = libc::CMSG_LEN(len as u32);
            ptr::copy_nonoverlapping(raw.as_ptr().cast::<u8>(), libc::CMSG_DATA(cmsg), len);
        }
    }
    loop {
        // SAFETY: the header points to buffers that outlive the call.
        let rc = unsafe { libc::sendmsg(socket.as_raw_fd(), &header, 0) };
        match usize::try_from(rc) {
            Ok(sent) if sent == HEADER + bytes.len() => return Ok(()),
            Ok(_) => {
                // Only if the system ran out of memory halfway. The other end
                // cannot make sense of what follows, so nothing does.
                // SAFETY: a plain call on an open descriptor.
                unsafe { libc::shutdown(socket.as_raw_fd(), libc::SHUT_RDWR) };
                return Err(io::ErrorKind::ConnectionReset.into());
            }
            Err(_) => {
                let err = io::Error::last_os_error();
                if err.kind() != io::ErrorKind::Interrupted {
                    return Err(err);
                }
            }
        }
    }
}

/// A received message.
pub struct Received {
    pub bytes: Vec<u8>,
    pub fds: Vec<OwnedFd>,
}

/// Puts messages together. No more than one message is read at a time, so that
/// whole ones only ever wait in the socket, where poll sees them.
#[derive(Default)]
pub struct Reader {
    head: [u8; HEADER],
    /// How much of the header and the message is there.
    have: usize,
    bytes: Vec<u8>,
    fds: Vec<OwnedFd>,
}

impl Reader {
    /// Receives one message, or `None` at the end of the stream. `WouldBlock`
    /// also if only a part of one is there.
    pub fn receive(&mut self, socket: BorrowedFd) -> io::Result<Option<Received>> {
        while self.have < HEADER {
            let len = read(socket, &mut self.head[self.have..], &mut self.fds)?;
            if len == 0 {
                return if self.have == 0 {
                    Ok(None)
                } else {
                    Err(io::ErrorKind::UnexpectedEof.into())
                };
            }
            self.have += len;
        }
        // Checked each time, so that a stream that is broken stays it.
        let number = |at: usize| {
            let bytes: [u8; 4] = self.head[at..at + 4].try_into().unwrap_or_default();
            usize::try_from(u32::from_le_bytes(bytes)).unwrap_or(usize::MAX)
        };
        let (len, count) = (number(0), number(4));
        if !(1..=MAX_MESSAGE).contains(&len) || count > MAX_FDS {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if self.bytes.is_empty() {
            self.bytes = vec![0; len];
        }
        while self.have < HEADER + len {
            let at = self.have - HEADER;
            let more = read(socket, &mut self.bytes[at..], &mut self.fds)?;
            if more == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            self.have += more;
        }
        if self.fds.len() != count {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.have = 0;
        Ok(Some(Received {
            bytes: std::mem::take(&mut self.bytes),
            fds: std::mem::take(&mut self.fds),
        }))
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        // The part of a message may hold a password.
        wipe(&mut self.bytes);
    }
}

/// Reads at most as much as fits, and adds the descriptors that come with it;
/// none of them is leaked.
fn read(socket: BorrowedFd, buffer: &mut [u8], fds: &mut Vec<OwnedFd>) -> io::Result<usize> {
    let mut control = Control([0; 64]);
    let mut iov = libc::iovec {
        iov_base: buffer.as_mut_ptr().cast(),
        iov_len: buffer.len(),
    };
    // SAFETY: an all-zero msghdr is valid; it is filled in below.
    let mut header: libc::msghdr = unsafe { zeroed() };
    header.msg_iov = &mut iov;
    header.msg_iovlen = 1;
    let len = loop {
        header.msg_control = control.0.as_mut_ptr().cast();
        header.msg_controllen = control.0.len() as libc::socklen_t;
        // SAFETY: the header points to writable buffers that outlive the call.
        let rc = unsafe { libc::recvmsg(socket.as_raw_fd(), &mut header, 0) };
        match usize::try_from(rc) {
            Ok(len) => break len,
            Err(_) => {
                let err = io::Error::last_os_error();
                if err.kind() != io::ErrorKind::Interrupted {
                    return Err(err);
                }
            }
        }
    };
    // SAFETY: the kernel filled the control buffer; the CMSG macros stay within
    // msg_controllen. Each descriptor is taken over exactly once.
    unsafe {
        let mut cmsg = libc::CMSG_FIRSTHDR(&header);
        while !cmsg.is_null() {
            if (*cmsg).cmsg_level == libc::SOL_SOCKET && (*cmsg).cmsg_type == libc::SCM_RIGHTS {
                let bytes = ((*cmsg).cmsg_len as usize).saturating_sub(libc::CMSG_LEN(0) as usize);
                for i in 0..bytes / size_of::<RawFd>() {
                    let data = libc::CMSG_DATA(cmsg).cast::<RawFd>().add(i);
                    let fd = OwnedFd::from_raw_fd(ptr::read_unaligned(data));
                    // macOS has no MSG_CMSG_CLOEXEC.
                    libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC);
                    fds.push(fd);
                }
            }
            cmsg = libc::CMSG_NXTHDR(&header, cmsg);
        }
    }
    if header.msg_flags & libc::MSG_CTRUNC != 0 || fds.len() > MAX_FDS {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::os::fd::AsFd;

    fn send(socket: BorrowedFd, bytes: &[u8], fds: &[OwnedFd]) -> io::Result<()> {
        let raw: Vec<RawFd> = fds.iter().map(AsRawFd::as_raw_fd).collect();
        send_raw(socket, bytes, &raw)
    }

    fn null() -> OwnedFd {
        File::open("/dev/null").expect("open").into()
    }

    /// Writes bytes as they are.
    fn write(socket: &OwnedFd, bytes: &[u8]) {
        // SAFETY: a buffer and its length.
        let rc = unsafe { libc::write(socket.as_raw_fd(), bytes.as_ptr().cast(), bytes.len()) };
        assert_eq!(usize::try_from(rc).ok(), Some(bytes.len()));
    }

    fn error(result: io::Result<Option<Received>>) -> io::ErrorKind {
        result.err().expect("an error").kind()
    }

    #[test]
    fn messages_and_end_of_stream() {
        let (a, b) = pair().expect("pair");
        let mut reader = Reader::default();
        send(a.as_fd(), b"one", &[]).expect("send");
        send(a.as_fd(), b"three", &[]).expect("send");
        for expected in [&b"one"[..], b"three"] {
            let got = reader.receive(b.as_fd()).expect("receive").expect("one");
            assert_eq!(got.bytes, expected);
        }
        assert_eq!(error(reader.receive(b.as_fd())), io::ErrorKind::WouldBlock);
        drop(a);
        assert!(reader.receive(b.as_fd()).expect("receive").is_none());
        let err = send(b.as_fd(), b"x", &[]).expect_err("gone");
        assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
    }

    /// Each message has its own descriptors, also if several wait.
    #[test]
    fn descriptors_stay_with_their_message() {
        let (a, b) = pair().expect("pair");
        send(a.as_fd(), b"x", &[null(), null()]).expect("send");
        send(a.as_fd(), b"none", &[]).expect("send");
        send(a.as_fd(), b"y", &[null()]).expect("send");
        let mut reader = Reader::default();
        for (bytes, count) in [(&b"x"[..], 2), (b"none", 0), (b"y", 1)] {
            let got = reader.receive(b.as_fd()).expect("receive").expect("one");
            assert_eq!((&got.bytes[..], got.fds.len()), (bytes, count));
            for fd in &got.fds {
                // SAFETY: F_GETFD on an open descriptor has no side effects.
                let flags = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFD) };
                assert_eq!(flags & libc::FD_CLOEXEC, libc::FD_CLOEXEC);
            }
        }
    }

    #[test]
    fn a_message_in_parts_arrives_whole() {
        let (a, b) = pair().expect("pair");
        let mut reader = Reader::default();
        let frame = [&3_u32.to_le_bytes()[..], &0_u32.to_le_bytes(), b"abc"].concat();
        let (last, first) = frame.split_last().expect("bytes");
        for byte in first {
            write(&a, &[*byte]);
            assert_eq!(error(reader.receive(b.as_fd())), io::ErrorKind::WouldBlock);
        }
        write(&a, &[*last]);
        let got = reader.receive(b.as_fd()).expect("receive").expect("one");
        assert_eq!(got.bytes, b"abc");
        // The end within a message is no regular end.
        write(&a, &frame[..9]);
        drop(a);
        assert_eq!(
            error(reader.receive(b.as_fd())),
            io::ErrorKind::UnexpectedEof
        );
    }

    #[test]
    fn invalid_headers_are_refused_for_good() {
        let too_long = u32::try_from(MAX_MESSAGE + 1).expect("small");
        for (len, count) in [(0_u32, 0_u32), (too_long, 0), (u32::MAX, 0), (1, 3), (1, 1)] {
            let (a, b) = pair().expect("pair");
            let mut reader = Reader::default();
            write(&a, &[len.to_le_bytes(), count.to_le_bytes()].concat());
            write(&a, b"x");
            for _ in 0..2 {
                assert_eq!(error(reader.receive(b.as_fd())), io::ErrorKind::InvalidData);
            }
        }
    }

    #[test]
    fn limits() {
        let (a, b) = pair().expect("pair");
        assert!(send(a.as_fd(), &[], &[]).is_err());
        assert!(send(a.as_fd(), &vec![0; MAX_MESSAGE + 1], &[]).is_err());
        assert!(send(a.as_fd(), b"x", &[null(), null(), null()]).is_err());
        send(a.as_fd(), &vec![1; MAX_MESSAGE], &[]).expect("largest message");
        let mut reader = Reader::default();
        let got = reader.receive(b.as_fd()).expect("receive").expect("one");
        assert_eq!(got.bytes.len(), MAX_MESSAGE);
    }

    /// A slow reader and messages of all sizes: each is sent whole or not at
    /// all, and once the socket is writable, the largest one fits.
    #[test]
    fn a_flood_arrives_whole_and_in_order() {
        const COUNT: usize = 20_000;
        let len = |i: usize| {
            if i % 5 == 0 {
                MAX_MESSAGE - i
            } else {
                4 + i % 300
            }
        };
        let ready = |fd: &OwnedFd, events: libc::c_short| {
            let mut poll = libc::pollfd {
                fd: fd.as_raw_fd(),
                events,
                revents: 0,
            };
            // SAFETY: one valid pollfd.
            assert_eq!(unsafe { libc::poll(&mut poll, 1, 10_000) }, 1);
        };
        let (a, b) = pair().expect("pair");
        let sender = std::thread::spawn(move || {
            let mut full = 0;
            for i in 0..COUNT {
                let mut bytes = vec![0; len(i)];
                bytes[..4].copy_from_slice(&u32::try_from(i).expect("small").to_le_bytes());
                let fds: Vec<OwnedFd> = (0..i % 3).map(|_| null()).collect();
                if let Err(err) = send(a.as_fd(), &bytes, &fds) {
                    assert_eq!(err.kind(), io::ErrorKind::WouldBlock);
                    full += 1;
                    ready(&a, libc::POLLOUT);
                    send(a.as_fd(), &bytes, &fds).expect("writable");
                }
            }
            full
        });
        let mut reader = Reader::default();
        for i in 0..COUNT {
            if i % 4000 == 0 {
                // Long enough for the socket to become full.
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            let got = loop {
                match reader.receive(b.as_fd()) {
                    Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                        ready(&b, libc::POLLIN);
                    }
                    other => break other.expect("receive").expect("message"),
                }
            };
            assert_eq!((got.bytes.len(), got.fds.len()), (len(i), i % 3));
            assert_eq!(
                got.bytes[..4],
                u32::try_from(i).expect("small").to_le_bytes()
            );
        }
        assert!(sender.join().expect("sender") > 0);
    }
}

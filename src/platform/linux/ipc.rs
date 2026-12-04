// SPDX-License-Identifier: GPL-3.0-or-later
//! SOCK_SEQPACKET channel with file descriptor passing.

use std::io;
use std::mem::{size_of, zeroed};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};
use std::ptr;

use lotse_core::rdp::proto::MAX_MESSAGE;

/// File descriptors per message: the two pixel buffers.
const MAX_FDS: usize = 2;
/// Room for the control message, aligned as cmsghdr requires.
#[repr(C, align(8))]
struct Control([u8; 64]);

/// A pair of connected sockets. Both are non-blocking and close-on-exec.
pub fn pair() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut fds = [0; 2];
    // SAFETY: `fds` has room for the two descriptors that the call writes.
    let rc = unsafe {
        libc::socketpair(
            libc::AF_UNIX,
            libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
            0,
            fds.as_mut_ptr(),
        )
    };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so both are open and owned by nobody else.
    Ok(unsafe { (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1])) })
}

/// Sends one datagram. `WouldBlock` means that nothing was sent.
pub fn send_raw(socket: BorrowedFd, bytes: &[u8], raw: &[RawFd]) -> io::Result<()> {
    if bytes.is_empty() || bytes.len() > MAX_MESSAGE || raw.len() > MAX_FDS {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut control = Control([0; 64]);
    let mut iov = libc::iovec {
        iov_base: bytes.as_ptr().cast_mut().cast(),
        iov_len: bytes.len(),
    };
    // SAFETY: an all-zero msghdr is valid; it is filled in below.
    let mut header: libc::msghdr = unsafe { zeroed() };
    header.msg_iov = &mut iov;
    header.msg_iovlen = 1;
    if !raw.is_empty() {
        let len = size_of_val(raw);
        // SAFETY: the control buffer is aligned and larger than
        // CMSG_SPACE(MAX_FDS * 4) = 24, and `raw` holds `len` bytes.
        unsafe {
            header.msg_control = control.0.as_mut_ptr().cast();
            header.msg_controllen = libc::CMSG_SPACE(len as u32) as usize;
            let cmsg = libc::CMSG_FIRSTHDR(&header);
            (*cmsg).cmsg_level = libc::SOL_SOCKET;
            (*cmsg).cmsg_type = libc::SCM_RIGHTS;
            (*cmsg).cmsg_len = libc::CMSG_LEN(len as u32) as usize;
            ptr::copy_nonoverlapping(raw.as_ptr().cast::<u8>(), libc::CMSG_DATA(cmsg), len);
        }
    }
    loop {
        // SAFETY: the header points to buffers that outlive the call.
        let rc = unsafe { libc::sendmsg(socket.as_raw_fd(), &header, libc::MSG_NOSIGNAL) };
        if rc >= 0 {
            return Ok(());
        }
        let err = io::Error::last_os_error();
        if err.kind() != io::ErrorKind::Interrupted {
            return Err(err);
        }
    }
}

/// A received datagram.
pub struct Received {
    pub bytes: Vec<u8>,
    pub fds: Vec<OwnedFd>,
}

/// Receives one datagram, or `None` at the end of the stream. Truncated
/// datagrams are an error; received descriptors are never leaked.
pub fn receive(socket: BorrowedFd) -> io::Result<Option<Received>> {
    let mut buffer = vec![0_u8; MAX_MESSAGE];
    let mut control = Control([0; 64]);
    let mut iov = libc::iovec {
        iov_base: buffer.as_mut_ptr().cast(),
        iov_len: buffer.len(),
    };
    // SAFETY: an all-zero msghdr is valid; it is filled in below.
    let mut header: libc::msghdr = unsafe { zeroed() };
    header.msg_iov = &mut iov;
    header.msg_iovlen = 1;
    header.msg_control = control.0.as_mut_ptr().cast();
    header.msg_controllen = control.0.len();
    let len = loop {
        // SAFETY: the header points to writable buffers that outlive the call.
        let rc = unsafe { libc::recvmsg(socket.as_raw_fd(), &mut header, libc::MSG_CMSG_CLOEXEC) };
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
    let mut fds = Vec::new();
    // SAFETY: the kernel filled the control buffer; the CMSG macros stay within
    // msg_controllen. Each descriptor is taken over exactly once.
    unsafe {
        let mut cmsg = libc::CMSG_FIRSTHDR(&header);
        while !cmsg.is_null() {
            if (*cmsg).cmsg_level == libc::SOL_SOCKET && (*cmsg).cmsg_type == libc::SCM_RIGHTS {
                let bytes = (*cmsg).cmsg_len - libc::CMSG_LEN(0) as usize;
                for i in 0..bytes / size_of::<RawFd>() {
                    let data = libc::CMSG_DATA(cmsg).cast::<RawFd>().add(i);
                    fds.push(OwnedFd::from_raw_fd(ptr::read_unaligned(data)));
                }
            }
            cmsg = libc::CMSG_NXTHDR(&header, cmsg);
        }
    }
    if header.msg_flags & (libc::MSG_TRUNC | libc::MSG_CTRUNC) != 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    if len == 0 {
        return Ok(None);
    }
    buffer.truncate(len);
    Ok(Some(Received { bytes: buffer, fds }))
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

    #[test]
    fn datagrams_and_end_of_stream() {
        let (a, b) = pair().expect("pair");
        send(a.as_fd(), b"one", &[]).expect("send");
        send(a.as_fd(), b"two", &[]).expect("send");
        for expected in [b"one", b"two"] {
            let got = receive(b.as_fd()).expect("receive").expect("message");
            assert_eq!(got.bytes, expected);
        }
        let err = receive(b.as_fd()).err().expect("empty");
        assert_eq!(err.kind(), io::ErrorKind::WouldBlock);
        drop(a);
        assert!(receive(b.as_fd()).expect("receive").is_none());
        assert!(send(b.as_fd(), b"x", &[]).is_err());
    }

    #[test]
    fn descriptors_are_passed_close_on_exec() {
        let (a, b) = pair().expect("pair");
        let null = || OwnedFd::from(File::open("/dev/null").expect("open"));
        send(a.as_fd(), b"x", &[null(), null()]).expect("send");
        let got = receive(b.as_fd()).expect("receive").expect("message");
        assert_eq!(got.fds.len(), 2);
        for fd in &got.fds {
            // SAFETY: F_GETFD on an open descriptor has no side effects.
            let flags = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFD) };
            assert_eq!(flags & libc::FD_CLOEXEC, libc::FD_CLOEXEC);
        }
    }

    #[test]
    fn limits() {
        let (a, b) = pair().expect("pair");
        assert!(send(a.as_fd(), &[], &[]).is_err());
        assert!(send(a.as_fd(), &vec![0; MAX_MESSAGE + 1], &[]).is_err());
        send(a.as_fd(), &vec![1; MAX_MESSAGE], &[]).expect("largest message");
        let got = receive(b.as_fd()).expect("receive").expect("message");
        assert_eq!(got.bytes.len(), MAX_MESSAGE);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Memory shared between the main process and a worker: POSIX shared memory
//! whose name is taken away at once. macOS sets its size once and refuses every
//! later change, which is what the seals of a memfd are for on Linux. The size
//! is rounded up to whole pages of 16 KiB; the rest is zeros.

use std::ffi::{CString, c_void};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicU32, Ordering};

use lotse_core::rdp::pixels::{MAX_BLOB, MAX_DIB};

/// Creates shared memory of a fixed size, which no program inherits.
pub fn create(size: usize) -> io::Result<OwnedFd> {
    let size = libc::off_t::try_from(size).map_err(|_| io::ErrorKind::InvalidInput)?;
    let fd = open_new()?;
    // SAFETY: a plain call on an open descriptor.
    if unsafe { libc::ftruncate(fd.as_raw_fd(), size) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(fd)
}

/// New memory without a size and without a name.
fn open_new() -> io::Result<OwnedFd> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    // A name may be left over from a process with the same number that ended
    // between the two calls below.
    for _ in 0..100 {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        // At most 31 bytes (PSHMNAMLEN).
        let name = CString::new(format!("/lotse-{:x}-{number:x}", std::process::id()))?;
        let mode: libc::c_uint = 0o600;
        let flags = libc::O_RDWR | libc::O_CREAT | libc::O_EXCL;
        // SAFETY: a valid C string; the new descriptor is ours. It is
        // close-on-exec, as POSIX has it for shm_open.
        unsafe {
            let fd = libc::shm_open(name.as_ptr(), flags, mode);
            if fd >= 0 {
                let fd = OwnedFd::from_raw_fd(fd);
                libc::shm_unlink(name.as_ptr());
                return Ok(fd);
            }
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::AlreadyExists {
            return Err(error);
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// The size of shared memory; anything else is refused. It is the only kind of
/// descriptor for which fstat names no type.
fn size_of_shared(fd: BorrowedFd) -> io::Result<usize> {
    // SAFETY: fstat writes into a zeroed structure of the right type.
    let stat = unsafe {
        let mut stat: libc::stat = std::mem::zeroed();
        if libc::fstat(fd.as_raw_fd(), &mut stat) != 0 {
            return Err(io::Error::last_os_error());
        }
        stat
    };
    if stat.st_mode & libc::S_IFMT != 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    usize::try_from(stat.st_size).map_err(|_| io::ErrorKind::InvalidInput.into())
}

/// Data too large for a message, in memory of its own.
pub fn write_blob(bytes: &[u8]) -> io::Result<OwnedFd> {
    // Memory without a size cannot be told from memory that got none yet.
    let fd = create(bytes.len().max(1))?;
    let map = Mapping::new(fd.as_fd(), bytes.len().max(1), true)?;
    // SAFETY: the mapping is at least as long, and nobody else has it yet.
    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), map.as_ptr(), bytes.len()) };
    Ok(fd)
}

/// Reads such data. The sender is not trusted: only shared memory is accepted,
/// because reading anything else could block. Its size cannot change, so that
/// the copy cannot fail.
pub fn read_blob(fd: OwnedFd, size: usize) -> io::Result<Vec<u8>> {
    read_limited(fd, size, MAX_BLOB)
}

/// The same for a picture, which may be larger.
pub fn read_image(fd: OwnedFd, size: usize) -> io::Result<Vec<u8>> {
    read_limited(fd, size, MAX_DIB)
}

fn read_limited(fd: OwnedFd, size: usize, most: usize) -> io::Result<Vec<u8>> {
    if size > most {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if size == 0 {
        size_of_shared(fd.as_fd())?;
        return Ok(Vec::new());
    }
    let map = Mapping::new(fd.as_fd(), size, false)?;
    let mut bytes = vec![0; size];
    // SAFETY: both are `size` bytes long and do not overlap. The sender may
    // still write; then the copy is a mixture of bytes, and they are checked
    // by whoever asked for them.
    unsafe { ptr::copy_nonoverlapping(map.as_ptr(), bytes.as_mut_ptr(), size) };
    Ok(bytes)
}

/// A shared mapping of a whole buffer, unmapped on drop.
pub struct Mapping {
    address: NonNull<c_void>,
    size: usize,
}

// SAFETY: the mapping is plain memory that is valid from any thread. Who may
// access it when is settled by the release handshake, not by this type.
unsafe impl Send for Mapping {}
unsafe impl Sync for Mapping {}

impl Mapping {
    /// Maps `size` bytes of a buffer. A descriptor that is smaller, or no
    /// shared memory, is refused.
    pub fn new(fd: BorrowedFd, size: usize, writable: bool) -> io::Result<Self> {
        if size == 0 || size_of_shared(fd)? < size {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let protection = if writable {
            libc::PROT_READ | libc::PROT_WRITE
        } else {
            libc::PROT_READ
        };
        // SAFETY: a fresh shared mapping of an open descriptor; the size was
        // checked and cannot change any more.
        let address = unsafe {
            libc::mmap(
                ptr::null_mut(),
                size,
                protection,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        if address == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let address = NonNull::new(address).ok_or(io::ErrorKind::Other)?;
        Ok(Self { address, size })
    }

    pub fn as_ptr(&self) -> *mut u8 {
        self.address.as_ptr().cast()
    }

    pub fn len(&self) -> usize {
        self.size
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: exactly the range that mmap returned; nobody uses it any more.
        unsafe { libc::munmap(self.address.as_ptr(), self.size) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    /// A page, which macOS rounds up to; a multiple of those of other Macs.
    const PAGE: usize = 16384;

    /// `std::io::pipe` is newer than Rust 1.85.
    fn pipe() -> (OwnedFd, OwnedFd) {
        let mut fds = [0; 2];
        // SAFETY: room for the two descriptors, which are ours from then on.
        unsafe {
            assert_eq!(libc::pipe(fds.as_mut_ptr()), 0);
            (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1]))
        }
    }

    #[test]
    fn buffers_keep_their_size_and_are_not_inherited() {
        let fd = create(PAGE).expect("memory");
        // SAFETY: plain calls on an open descriptor.
        unsafe {
            assert_ne!(libc::ftruncate(fd.as_raw_fd(), 0), 0);
            assert_ne!(libc::ftruncate(fd.as_raw_fd(), 65536), 0);
            let flags = libc::fcntl(fd.as_raw_fd(), libc::F_GETFD);
            assert_eq!(flags & libc::FD_CLOEXEC, libc::FD_CLOEXEC);
        }
        assert_eq!(size_of_shared(fd.as_fd()).expect("size"), PAGE);
    }

    #[test]
    fn mappings_share_memory() {
        let fd = create(4096).expect("memory");
        let writer = Mapping::new(fd.as_fd(), 4096, true).expect("map");
        let reader = Mapping::new(fd.as_fd(), 4096, false).expect("map");
        // SAFETY: both mappings cover 4096 bytes and no one else uses them.
        unsafe {
            writer.as_ptr().add(4095).write_volatile(42);
            assert_eq!(reader.as_ptr().add(4095).read_volatile(), 42);
        }
        assert_eq!(reader.len(), 4096);
    }

    #[test]
    fn unsuitable_descriptors_are_refused() {
        let fd = create(PAGE).expect("memory");
        assert!(Mapping::new(fd.as_fd(), PAGE + 1, false).is_err());
        assert!(Mapping::new(fd.as_fd(), 0, false).is_err());
        // Without a size, which its maker could still set.
        let open = open_new().expect("memory");
        assert!(Mapping::new(open.as_fd(), 1, false).is_err());
        let file = File::open(std::env::current_exe().expect("path")).expect("file");
        assert!(Mapping::new(file.as_fd(), 64, false).is_err());
        // SAFETY: the new descriptor is ours.
        let queue = unsafe { OwnedFd::from_raw_fd(libc::kqueue()) };
        assert!(size_of_shared(queue.as_fd()).is_err());
    }

    #[test]
    fn blobs() {
        let fd = write_blob(b"text").expect("blob");
        let copy = || fd.try_clone().expect("clone");
        assert_eq!(read_blob(copy(), 4).expect("read"), b"text");
        assert!(read_blob(copy(), PAGE + 1).is_err());
        assert!(read_blob(copy(), MAX_BLOB + 1).is_err());
        let empty = write_blob(b"").expect("blob");
        assert_eq!(read_blob(empty, 0).expect("read"), b"");
        let file = File::open("/dev/zero").expect("open");
        assert!(read_blob(file.into(), 4).is_err());
        // Would block if they were read.
        let (reader, _writer) = super::super::ipc::pair().expect("pair");
        assert!(read_blob(reader, 4).is_err());
        let (reader, _writer) = pipe();
        assert!(read_blob(reader, 4).is_err());
    }
}

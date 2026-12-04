// SPDX-License-Identifier: GPL-3.0-or-later
//! Pixel buffers shared between the main process and a worker.

use std::ffi::c_void;
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::fs::FileExt;
use std::ptr::{self, NonNull};

use lotse_core::rdp::pixels::{MAX_BLOB, MAX_DIB};

/// Creates a memfd of a fixed size. The seals keep a worker from shrinking it,
/// which would turn reads in the main process into SIGBUS.
pub fn create(size: usize) -> io::Result<OwnedFd> {
    let flags = libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING;
    // SAFETY: the name is a valid C string.
    let fd = unsafe { libc::memfd_create(c"lotse-rdp".as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so the descriptor is open and ours.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    let size = libc::off_t::try_from(size).map_err(|_| io::ErrorKind::InvalidInput)?;
    // SAFETY: plain calls on an open descriptor.
    unsafe {
        if libc::ftruncate(fd.as_raw_fd(), size) != 0 {
            return Err(io::Error::last_os_error());
        }
        let seals = libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_SEAL;
        if libc::fcntl(fd.as_raw_fd(), libc::F_ADD_SEALS, seals) != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(fd)
}

/// Data too large for a message, in a memfd of its own.
pub fn write_blob(bytes: &[u8]) -> io::Result<OwnedFd> {
    let fd = create(bytes.len())?;
    let file = File::from(fd.try_clone()?);
    file.write_all_at(bytes, 0)?;
    Ok(fd)
}

/// Reads such data. The sender is not trusted: only memory files are accepted,
/// because reading anything else could block, and they are read, not mapped, so
/// that the other side cannot cause a SIGBUS.
pub fn read_blob(fd: OwnedFd, size: usize) -> io::Result<Vec<u8>> {
    read_limited(fd, size, MAX_BLOB)
}

/// The same for a picture, which may be larger.
pub fn read_image(fd: OwnedFd, size: usize) -> io::Result<Vec<u8>> {
    read_limited(fd, size, MAX_DIB)
}

fn read_limited(fd: OwnedFd, size: usize, most: usize) -> io::Result<Vec<u8>> {
    // SAFETY: only queries the seals; fails for anything but memory files.
    if size > most || unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GET_SEALS) } < 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut bytes = vec![0; size];
    File::from(fd).read_exact_at(&mut bytes, 0)?;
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
    /// Maps `size` bytes of a buffer. A descriptor that is smaller, or not
    /// sealed against shrinking, is refused.
    pub fn new(fd: BorrowedFd, size: usize, writable: bool) -> io::Result<Self> {
        // SAFETY: fstat writes into a zeroed struct of the right type, and
        // F_GET_SEALS only reads.
        let (actual, seals) = unsafe {
            let mut stat: libc::stat = std::mem::zeroed();
            if libc::fstat(fd.as_raw_fd(), &mut stat) != 0 {
                return Err(io::Error::last_os_error());
            }
            (stat.st_size, libc::fcntl(fd.as_raw_fd(), libc::F_GET_SEALS))
        };
        let large_enough = usize::try_from(actual).is_ok_and(|actual| actual >= size);
        if size == 0 || !large_enough || seals < 0 || seals & libc::F_SEAL_SHRINK == 0 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let protection = if writable {
            libc::PROT_READ | libc::PROT_WRITE
        } else {
            libc::PROT_READ
        };
        // SAFETY: a fresh shared mapping of an open descriptor; the size was
        // checked and cannot shrink.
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
    use std::os::fd::AsFd;

    #[test]
    fn buffers_cannot_shrink() {
        let fd = create(4096).expect("memfd");
        // SAFETY: plain calls on an open descriptor.
        unsafe {
            assert_ne!(libc::ftruncate(fd.as_raw_fd(), 0), 0);
            assert_ne!(libc::ftruncate(fd.as_raw_fd(), 8192), 0);
            let seal = libc::fcntl(fd.as_raw_fd(), libc::F_ADD_SEALS, libc::F_SEAL_WRITE);
            assert_ne!(seal, 0);
        }
    }

    #[test]
    fn mappings_share_memory() {
        let fd = create(4096).expect("memfd");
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
        let fd = create(4096).expect("memfd");
        assert!(Mapping::new(fd.as_fd(), 4097, false).is_err());
        assert!(Mapping::new(fd.as_fd(), 0, false).is_err());
        // Not sealed at all.
        let flags = libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING;
        // SAFETY: the name is valid; the new descriptor is ours.
        let open =
            unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"lotse-test".as_ptr(), flags)) };
        // SAFETY: plain call on an open descriptor.
        assert_eq!(unsafe { libc::ftruncate(open.as_raw_fd(), 4096) }, 0);
        assert!(Mapping::new(open.as_fd(), 4096, false).is_err());
        let file = std::fs::File::open("/proc/self/exe").expect("file");
        assert!(Mapping::new(file.as_fd(), 64, false).is_err());
    }

    #[test]
    fn blobs() {
        let fd = write_blob(b"text").expect("blob");
        let copy = || fd.try_clone().expect("clone");
        assert_eq!(read_blob(copy(), 4).expect("read"), b"text");
        assert!(read_blob(copy(), 5).is_err());
        assert!(read_blob(copy(), MAX_BLOB + 1).is_err());
        let file = File::open("/dev/zero").expect("open");
        assert!(read_blob(file.into(), 4).is_err());
        // Would block if it were read.
        let (reader, _writer) = super::super::ipc::pair().expect("pair");
        assert!(read_blob(reader, 4).is_err());
    }
}

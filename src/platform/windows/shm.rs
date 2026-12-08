// SPDX-License-Identifier: GPL-3.0-or-later
//! Pixel buffers shared between the main process and a worker: sections of
//! memory that the paging file backs. Such a section cannot shrink, so that a
//! mapping of it never loses pages under the reader.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsHandle, AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::ptr::{self, NonNull};

use lotse_core::rdp::pixels::{MAX_BLOB, MAX_DIB};
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_READ, FILE_MAP_WRITE, MEM_COMMIT, MEMORY_BASIC_INFORMATION,
    MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, PAGE_READWRITE, UnmapViewOfFile, VirtualQuery,
};
use windows_sys::Win32::System::ProcessStatus::K32GetMappedFileNameW;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// A new section of a fixed size, filled with zeros.
pub fn create(size: usize) -> io::Result<OwnedHandle> {
    if size == 0 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let size = u64::try_from(size).map_err(|_| io::ErrorKind::InvalidInput)?;
    // SAFETY: a section of the paging file without a name; the handle is new
    // and ours.
    unsafe {
        let handle = CreateFileMappingW(
            INVALID_HANDLE_VALUE,
            ptr::null(),
            PAGE_READWRITE,
            (size >> 32) as u32,
            size as u32,
            ptr::null(),
        );
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(OwnedHandle::from_raw_handle(handle))
    }
}

/// Data too large for a message, in a section of its own.
pub fn write_blob(bytes: &[u8]) -> io::Result<OwnedHandle> {
    let handle = create(bytes.len())?;
    let mapping = Mapping::new(handle.as_handle(), bytes.len(), true)?;
    // SAFETY: the mapping holds exactly as many bytes, and nobody else has
    // the section yet.
    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), mapping.as_ptr(), bytes.len()) };
    Ok(handle)
}

/// Reads such data. The sender is not trusted: only sections of the paging
/// file with all their pages committed are accepted, because reading anything
/// else could block or fault.
pub fn read_blob(handle: OwnedHandle, size: usize) -> io::Result<Vec<u8>> {
    read_limited(handle, size, MAX_BLOB)
}

/// The same for a picture, which may be larger.
pub fn read_image(handle: OwnedHandle, size: usize) -> io::Result<Vec<u8>> {
    read_limited(handle, size, MAX_DIB)
}

fn read_limited(handle: OwnedHandle, size: usize, most: usize) -> io::Result<Vec<u8>> {
    if size > most {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if size == 0 {
        return Ok(Vec::new());
    }
    let mapping = Mapping::new(handle.as_handle(), size, false)?;
    let mut bytes = vec![0; size];
    // SAFETY: both hold `size` bytes. The other side may write meanwhile,
    // which gives odd bytes, nothing worse.
    unsafe { ptr::copy_nonoverlapping(mapping.as_ptr(), bytes.as_mut_ptr(), size) };
    Ok(bytes)
}

/// A view of a whole buffer, unmapped on drop.
pub struct Mapping {
    address: NonNull<c_void>,
    size: usize,
}

// SAFETY: the view is plain memory that is valid from any thread. Who may
// access it when is settled by the release handshake, not by this type.
unsafe impl Send for Mapping {}
unsafe impl Sync for Mapping {}

impl Mapping {
    /// Maps `size` bytes of a section. A section that is smaller, that a file
    /// backs, or whose pages are not all committed is refused, as is anything
    /// that is no section at all.
    pub fn new(handle: BorrowedHandle, size: usize, writable: bool) -> io::Result<Self> {
        if size == 0 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let access = if writable {
            FILE_MAP_READ | FILE_MAP_WRITE
        } else {
            FILE_MAP_READ
        };
        // SAFETY: maps a view of `size` bytes, which fails for a smaller
        // section and for any other kind of handle.
        let view = unsafe { MapViewOfFile(handle.as_raw_handle(), access, 0, 0, size) };
        let address = NonNull::new(view.Value).ok_or_else(io::Error::last_os_error)?;
        let this = Self { address, size };
        if !this.is_plain_memory() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(this)
    }

    /// No file behind it, and every page there.
    fn is_plain_memory(&self) -> bool {
        let mut name = [0_u16; 8];
        // SAFETY: asks for the file behind our own view into a buffer of the
        // given length; it fails when there is none.
        let file = unsafe {
            K32GetMappedFileNameW(
                GetCurrentProcess(),
                self.address.as_ptr(),
                name.as_mut_ptr(),
                name.len() as u32,
            )
        };
        if file != 0 {
            return false;
        }
        let start = self.address.as_ptr() as usize;
        let mut at = start;
        while at < start + self.size {
            // SAFETY: an all-zero struct of the right type, filled in for an
            // address inside our view.
            let info = unsafe {
                let mut info: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
                let len = VirtualQuery(
                    at as *const c_void,
                    &mut info,
                    size_of::<MEMORY_BASIC_INFORMATION>(),
                );
                if len == 0 {
                    return false;
                }
                info
            };
            if info.State != MEM_COMMIT || info.RegionSize == 0 {
                return false;
            }
            at = info.BaseAddress as usize + info.RegionSize;
        }
        true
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
        // SAFETY: the view was mapped in `new` and is unmapped once.
        unsafe {
            UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS {
                Value: self.address.as_ptr(),
            })
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blobs_go_through_sections() {
        let handle = write_blob(b"hello").expect("blob");
        let copy = handle.try_clone().expect("clone");
        assert_eq!(read_blob(handle, 5).expect("read"), b"hello");
        // Shorter is fine, longer is not.
        assert_eq!(
            read_blob(copy.try_clone().expect("clone"), 2).expect("read"),
            b"he"
        );
        // The section has a page at least, but not 2 MiB.
        assert!(read_blob(copy, 2 << 20).is_err());
        assert!(read_blob(create(1).expect("section"), MAX_BLOB + 1).is_err());
    }

    #[test]
    fn views_share_memory() {
        let handle = create(4096).expect("section");
        let a = Mapping::new(handle.as_handle(), 4096, true).expect("map");
        let b = Mapping::new(handle.as_handle(), 4096, false).expect("map");
        // SAFETY: both views hold 4096 bytes.
        unsafe {
            *a.as_ptr().add(4095) = 7;
            assert_eq!(*b.as_ptr().add(4095), 7);
        }
        assert_eq!(b.len(), 4096);
        assert!(Mapping::new(handle.as_handle(), 0, false).is_err());
    }

    #[test]
    fn files_and_other_handles_are_refused() {
        let dir = lotse_core::testdir::TestDir::new("shm-file");
        let path = dir.path().join("data");
        std::fs::write(&path, [1_u8; 4096]).expect("write");
        let file = std::fs::File::open(&path).expect("open");
        // SAFETY: a section of our own file, read only.
        let section = unsafe {
            let handle = windows_sys::Win32::System::Memory::CreateFileMappingW(
                file.as_raw_handle(),
                ptr::null(),
                windows_sys::Win32::System::Memory::PAGE_READONLY,
                0,
                0,
                ptr::null(),
            );
            assert!(!handle.is_null());
            OwnedHandle::from_raw_handle(handle)
        };
        assert!(Mapping::new(section.as_handle(), 4096, false).is_err());
        assert!(read_blob(section, 16).is_err());
        let other = OwnedHandle::from(file);
        assert!(Mapping::new(other.as_handle(), 16, false).is_err());
    }
}

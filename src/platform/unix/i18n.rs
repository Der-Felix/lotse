// SPDX-License-Identifier: GPL-3.0-or-later
//! gettext: that of glibc, or libintl on macOS.

use std::ffi::{CStr, CString, c_char};
use std::path::Path;

#[cfg_attr(target_os = "macos", link(name = "intl"))]
unsafe extern "C" {
    fn bindtextdomain(domain: *const c_char, dir: *const c_char) -> *const c_char;
    fn bind_textdomain_codeset(domain: *const c_char, codeset: *const c_char) -> *const c_char;
}

/// Selects the locale and binds the translation domain. Must run before any
/// other thread is started.
pub fn bind_translations(domain: &str, dir: &Path) {
    let dir = dir.as_os_str().as_encoded_bytes();
    let (Ok(dir), Ok(domain)) = (CString::new(dir), CString::new(domain)) else {
        return;
    };
    const UTF8: &CStr = c"UTF-8";
    // SAFETY: called single-threaded at startup; all pointers are valid,
    // NUL-terminated strings that libc copies.
    unsafe {
        libc::setlocale(libc::LC_ALL, c"".as_ptr());
        bindtextdomain(domain.as_ptr(), dir.as_ptr());
        bind_textdomain_codeset(domain.as_ptr(), UTF8.as_ptr());
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! GNU libintl, which GLib uses for its lookups as well. On Windows it takes
//! the language from LANGUAGE, LC_ALL or LANG, else from the settings of the
//! user.

use std::ffi::{CStr, c_char, c_int};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

#[link(name = "intl")]
unsafe extern "C" {
    fn libintl_setlocale(category: c_int, locale: *const c_char) -> *const c_char;
    fn libintl_wbindtextdomain(domain: *const c_char, dir: *const u16) -> *const u16;
    fn libintl_bind_textdomain_codeset(
        domain: *const c_char,
        codeset: *const c_char,
    ) -> *const c_char;
}

/// LC_ALL of the C runtime.
const LC_ALL: c_int = 0;

/// Selects the locale and binds the translation domain. Must run before any
/// other thread is started.
pub fn bind_translations(domain: &str, dir: &Path) {
    let Ok(domain) = std::ffi::CString::new(domain) else {
        return;
    };
    // UTF-16, as Windows names files.
    let mut wide: Vec<u16> = dir.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return;
    }
    wide.push(0);
    const UTF8: &CStr = c"UTF-8";
    // SAFETY: called single-threaded at startup; all pointers are valid,
    // NUL-terminated strings that libintl copies.
    unsafe {
        libintl_setlocale(LC_ALL, c"".as_ptr());
        libintl_wbindtextdomain(domain.as_ptr(), wide.as_ptr());
        libintl_bind_textdomain_codeset(domain.as_ptr(), UTF8.as_ptr());
    }
}

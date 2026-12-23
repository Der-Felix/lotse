// SPDX-License-Identifier: GPL-3.0-or-later
//! What the libraries in Lotse.app look for. The paths built into them are
//! those of Homebrew, which another Mac does not have; without a bundle, or in
//! one that has no libraries of its own, nothing changes here.

use std::ffi::{CString, OsString, c_char};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use gtk::glib;

/// The translations of the libraries that show text.
const DOMAINS: [&str; 4] = ["gtk40", "libadwaita", "glib20", "vte-2.91"];

unsafe extern "C" {
    fn bindtextdomain(domain: *const c_char, dir: *const c_char) -> *const c_char;
}

/// A folder in `Lotse.app/Contents`, if this program is in one.
pub fn folder(name: &str) -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let contents = program.parent()?.parent()?;
    Some(contents.join(name)).filter(|dir| dir.is_dir())
}

/// Lets GLib and GTK find the settings schemas and symbols of the bundle. GLib
/// reads the variable once and keeps the list, so it is put back at once: what
/// runs in the terminal must not inherit it.
///
/// # Safety
/// No other thread may run yet, since it could read the environment.
pub unsafe fn use_bundled_data() {
    const NAME: &str = "XDG_DATA_DIRS";
    let Some(share) = folder("Resources/share") else {
        return;
    };
    let before = std::env::var_os(NAME);
    let dirs = data_dirs(&share, before.clone());
    // SAFETY: as the caller promises.
    unsafe {
        std::env::set_var(NAME, dirs);
        let _ = glib::system_data_dirs();
        match before {
            Some(before) => std::env::set_var(NAME, before),
            None => std::env::remove_var(NAME),
        }
    }
}

fn data_dirs(share: &Path, before: Option<OsString>) -> OsString {
    let mut dirs = share.as_os_str().to_owned();
    dirs.push(":");
    dirs.push(
        before
            .filter(|dirs| !dirs.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into()),
    );
    dirs
}

/// The translations of the libraries. After GTK and libadwaita were
/// initialized, since they bind their own folders then.
pub fn bind_library_translations() {
    if folder("Resources/share").is_none() {
        return;
    }
    let Some(dir) = folder("Resources/locale") else {
        return;
    };
    let Ok(dir) = CString::new(dir.as_os_str().as_bytes()) else {
        return;
    };
    // GLib binds its own at its first message; that must have been before.
    let _ = glib::dgettext(Some("glib20"), "");
    for domain in DOMAINS {
        let Ok(domain) = CString::new(domain) else {
            continue;
        };
        // SAFETY: valid C strings, which libintl copies.
        unsafe { bindtextdomain(domain.as_ptr(), dir.as_ptr()) };
    }
}

/// Lets OpenSSL find its legacy provider: NTLM of FreeRDP asks for MD4. For
/// the worker, which starts no other programs.
///
/// # Safety
/// As with [`use_bundled_data`].
pub unsafe fn use_bundled_openssl() {
    let modules = folder("Frameworks").filter(|dir| dir.join("legacy.dylib").is_file());
    if let Some(modules) = modules {
        // SAFETY: as the caller promises.
        unsafe { std::env::set_var("OPENSSL_MODULES", modules) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundle_comes_first() {
        let dirs = |before: Option<&str>| data_dirs(Path::new("/A/share"), before.map(Into::into));
        assert_eq!(dirs(None), "/A/share:/usr/local/share:/usr/share");
        assert_eq!(dirs(Some("")), "/A/share:/usr/local/share:/usr/share");
        assert_eq!(dirs(Some("/x:/y")), "/A/share:/x:/y");
        // The tests are in no bundle.
        assert_eq!(folder("Resources/share"), None);
    }
}

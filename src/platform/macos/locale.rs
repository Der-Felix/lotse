// SPDX-License-Identifier: GPL-3.0-or-later
//! The language of what Lotse starts. A program that the Finder starts has no
//! LANG, and without it a shell and vim take every character beyond ASCII for
//! bytes. The Terminal of macOS sets it as well.

use std::ffi::{CString, c_char, c_void};

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFLocaleCopyCurrent() -> *const c_void;
    fn CFLocaleGetIdentifier(locale: *const c_void) -> *const c_void;
    fn CFStringGetCString(text: *const c_void, to: *mut c_char, size: isize, code: u32) -> u8;
    fn CFRelease(object: *const c_void);
}

/// Sets LANG from the language and region of the user, unless the environment
/// names a language already.
///
/// # Safety
/// No other thread may run yet, since it could read the environment.
pub unsafe fn set_language() {
    let named = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    if ["LC_ALL", "LC_CTYPE", "LANG"].into_iter().any(named) {
        return;
    }
    let language = choose(&current().unwrap_or_default(), exists);
    // SAFETY: as the caller promises.
    unsafe { std::env::set_var("LANG", language) };
}

/// Such as "de_DE", also "en_DE" or "de_DE@rg=atzzzz".
fn current() -> Option<String> {
    const UTF8: u32 = 0x0800_0100;
    let mut id = [0_u8; 128];
    // SAFETY: the locale is ours and released once; its identifier belongs to
    // it. The text is written with a final zero into a buffer of the given size.
    let known = unsafe {
        let locale = CFLocaleCopyCurrent();
        if locale.is_null() {
            return None;
        }
        let size = isize::try_from(id.len()).unwrap_or(0);
        let to = id.as_mut_ptr().cast();
        let known = CFStringGetCString(CFLocaleGetIdentifier(locale), to, size, UTF8) != 0;
        CFRelease(locale);
        known
    };
    let id = id.split(|b| *b == 0).next().filter(|_| known)?;
    String::from_utf8(id.to_vec()).ok()
}

/// The locale for an identifier: with its region, else that of the language in
/// its own country, else English. macOS has no "en_DE", and a name that does
/// not exist would be no better than none, here and on the servers that ssh
/// passes it on to.
fn choose(id: &str, exists: impl Fn(&str) -> bool) -> String {
    let id = id.split('@').next().unwrap_or("");
    let language = id.split(['_', '-']).next().unwrap_or("");
    let region = id.rsplit('_').next().unwrap_or("");
    let own = language.to_uppercase();
    [region, &own]
        .into_iter()
        .map(|region| format!("{language}_{region}.UTF-8"))
        .find(|name| exists(name))
        .unwrap_or_else(|| "en_US.UTF-8".to_owned())
}

fn exists(name: &str) -> bool {
    let Ok(name) = CString::new(name) else {
        return false;
    };
    // SAFETY: a valid C string; the locale is freed at once.
    unsafe {
        let locale = libc::newlocale(libc::LC_ALL_MASK, name.as_ptr(), std::ptr::null_mut());
        if locale.is_null() {
            return false;
        }
        libc::freelocale(locale);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_that_exist_are_chosen() {
        let choose = |id| choose(id, exists);
        assert_eq!(choose("de_DE"), "de_DE.UTF-8");
        assert_eq!(choose("de_AT@rg=chzzzz"), "de_AT.UTF-8");
        assert_eq!(choose("en_GB"), "en_GB.UTF-8");
        // German in the United States, English in Germany.
        assert_eq!(choose("de_US"), "de_DE.UTF-8");
        assert_eq!(choose("en_DE"), "en_US.UTF-8");
        assert_eq!(choose("zh-Hans_CN"), "zh_CN.UTF-8");
        for id in ["", "xx_YY", "../../x", "a\0b"] {
            assert_eq!(choose(id), "en_US.UTF-8");
        }
        assert!(current().is_some_and(|id| !id.is_empty()));
    }
}

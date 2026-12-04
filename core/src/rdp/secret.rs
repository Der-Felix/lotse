// SPDX-License-Identifier: GPL-3.0-or-later
//! A password in memory: never printed, wiped when dropped.

use std::ffi::{CStr, CString};
use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(text: String) -> Self {
        Self(text)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Calls `f` with a C string that is wiped afterwards.
    pub fn with_c_str<T>(&self, f: impl FnOnce(&CStr) -> T) -> Option<T> {
        // One byte more, so that CString does not move the text elsewhere.
        let mut bytes = Vec::with_capacity(self.0.len() + 1);
        bytes.extend_from_slice(self.0.as_bytes());
        match CString::new(bytes) {
            Ok(text) => {
                let result = f(&text);
                wipe(&mut text.into_bytes());
                Some(result)
            }
            Err(err) => {
                wipe(&mut err.into_vec());
                None
            }
        }
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Secret(...)")
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        wipe(&mut std::mem::take(&mut self.0).into_bytes());
    }
}

/// Overwrites the bytes in a way that the compiler does not remove.
pub fn wipe(bytes: &mut [u8]) {
    for byte in bytes {
        // SAFETY: a valid, exclusive reference.
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_hides_the_text() {
        let secret = Secret::new("hunter2".into());
        assert!(!format!("{secret:?}").contains("hunter2"));
        let seen = secret.with_c_str(|c| c.to_str().map(str::to_owned));
        assert_eq!(seen, Some(Ok("hunter2".to_owned())));
        assert_eq!(Secret::new("a\0b".into()).with_c_str(|_| ()), None);
    }
}

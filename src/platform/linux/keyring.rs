// SPDX-License-Identifier: GPL-3.0-or-later
//! Passwords in the keyring (Secret Service), through libsecret. All functions
//! block and run outside the main thread.

use std::ffi::{CString, c_char, c_int};

use lotse_core::platform::{Account, Passwords};
use lotse_core::rdp::known::Service;
use lotse_core::rdp::proto::MAX_SHORT;
use lotse_core::rdp::secret::{Secret, wipe};

/// A longer password could not be handed to the worker.
const PASSWORD_MAX: usize = MAX_SHORT + 1;

pub struct Keyring;

impl Passwords for Keyring {
    fn lookup(&self, account: &Account) -> Option<Secret> {
        lookup(account)
    }

    fn store(&self, account: &Account, password: &Secret) -> bool {
        store(account, password)
    }
}

// csrc/keyring.h
unsafe extern "C" {
    fn lotse_keyring_lookup(
        service: c_int,
        host: *const c_char,
        port: u16,
        user: *const c_char,
        domain: *const c_char,
        password: *mut c_char,
        size: usize,
    ) -> c_int;
    fn lotse_keyring_store(
        service: c_int,
        label: *const c_char,
        host: *const c_char,
        port: u16,
        user: *const c_char,
        domain: *const c_char,
        password: *const c_char,
    ) -> bool;
}

/// The numbers of csrc/keyring.h.
fn service(account: &Account) -> c_int {
    match account.service {
        Service::Rdp => 0,
        Service::Ftp => 1,
        Service::Vnc => 2,
    }
}

fn strings(account: &Account) -> Option<[CString; 3]> {
    Some([
        CString::new(account.host.to_ascii_lowercase()).ok()?,
        CString::new(account.user.as_str()).ok()?,
        CString::new(account.domain.as_str()).ok()?,
    ])
}

/// The stored password. Errors, such as a missing keyring, count as "none".
fn lookup(account: &Account) -> Option<Secret> {
    let [host, user, domain] = strings(account)?;
    let mut buffer = [0_u8; PASSWORD_MAX];
    // SAFETY: valid C strings, and a buffer of the size that is passed along.
    let rc = unsafe {
        lotse_keyring_lookup(
            service(account),
            host.as_ptr(),
            account.port,
            user.as_ptr(),
            domain.as_ptr(),
            buffer.as_mut_ptr().cast::<c_char>(),
            buffer.len(),
        )
    };
    let found = (rc == 0)
        .then(|| buffer.iter().position(|b| *b == 0))
        .flatten()
        .and_then(|end| std::str::from_utf8(&buffer[..end]).ok())
        .map(|text| Secret::new(text.to_owned()));
    wipe(&mut buffer);
    found
}

fn store(account: &Account, password: &Secret) -> bool {
    let Some([host, user, domain]) = strings(account) else {
        return false;
    };
    let kind = match account.service {
        Service::Rdp => "RDP",
        Service::Ftp => "FTP",
        Service::Vnc => "VNC",
    };
    let label = format!("Lotse {kind} {}@{}", account.user, account.host);
    let Ok(label) = CString::new(label) else {
        return false;
    };
    password
        .with_c_str(|password| {
            // SAFETY: valid C strings; libsecret copies what it keeps.
            unsafe {
                lotse_keyring_store(
                    service(account),
                    label.as_ptr(),
                    host.as_ptr(),
                    account.port,
                    user.as_ptr(),
                    domain.as_ptr(),
                    password.as_ptr(),
                )
            }
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a keyring on a private session bus"]
    fn keyring_stores_and_finds_passwords() {
        // Never the user's own keyring: the script sets a throwaway HOME.
        assert!(std::env::var("LOTSE_TEST_KEYRING").is_ok());
        let account = |user: &str| Account {
            service: Service::Rdp,
            host: "Host".into(),
            port: 3389,
            user: user.into(),
            domain: "DOM".into(),
        };
        assert!(lookup(&account("me")).is_none());
        let secret = Secret::new("p\u{e4}ss \"1\"".into());
        assert!(store(&account("me"), &secret));
        assert!(lookup(&account("me")) == Some(secret));
        assert!(lookup(&account("other")).is_none());
        // As long as the worker accepts, and one byte more.
        for (length, found) in [(511, true), (512, false)] {
            let long = Secret::new("x".repeat(length));
            assert!(store(&account("long"), &long));
            assert_eq!(lookup(&account("long")).is_some(), found);
        }
        // The password of an FTP server is not that of an RDP server.
        let ftp = Account {
            service: Service::Ftp,
            ..account("me")
        };
        assert!(lookup(&ftp).is_none());
        let other = Secret::new("ftp".into());
        assert!(store(&ftp, &other));
        assert!(lookup(&ftp) == Some(other));
        assert!(lookup(&account("me")) == Some(Secret::new("p\u{e4}ss \"1\"".into())));
        // Nor that of a VNC server, which has no user; not even an RDP
        // password stored for the same host without user and domain.
        let vnc = Account {
            service: Service::Vnc,
            user: String::new(),
            domain: String::new(),
            ..account("me")
        };
        let empty_rdp = Account {
            service: Service::Rdp,
            ..vnc.clone()
        };
        assert!(store(&empty_rdp, &Secret::new("rdp".into())));
        let empty_ftp = Account {
            service: Service::Ftp,
            ..vnc.clone()
        };
        assert!(store(&empty_ftp, &Secret::new("ftp2".into())));
        assert!(lookup(&vnc).is_none());
        let third = Secret::new("vnc".into());
        assert!(store(&vnc, &third));
        assert!(lookup(&vnc) == Some(third));
        assert!(lookup(&ftp) == Some(Secret::new("ftp".into())));
    }
}

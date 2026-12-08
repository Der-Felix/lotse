// SPDX-License-Identifier: GPL-3.0-or-later
//! Passwords in the Credential Manager of Windows, as generic credentials of
//! this machine (they do not roam with the profile). All functions block and
//! run outside the main thread.
//!
//! The target name says whose password it is, as the attributes do in the
//! Secret Service on Linux: `lotse/rdp/host:port/domain\user`, the host in
//! lower case, with `%`, `/`, `\` and `:` in the parts written as `%25`,
//! `%2F`, `%5C` and `%3A`, so that no two accounts share a name.

use std::ptr;

use lotse_core::platform::{Account, Passwords};
use lotse_core::rdp::known::Service;
use lotse_core::rdp::proto::MAX_SHORT;
use lotse_core::rdp::secret::{Secret, wipe};
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredFree, CredReadW, CredWriteW,
};

/// The first part of every target name. Tests have their own, so that they
/// never meet the passwords of the user.
#[cfg(not(test))]
const PREFIX: &str = "lotse";
#[cfg(test)]
const PREFIX: &str = "lotse-test";

pub struct Keyring;

impl Passwords for Keyring {
    fn lookup(&self, account: &Account) -> Option<Secret> {
        lookup(account)
    }

    fn store(&self, account: &Account, password: &Secret) -> bool {
        store(account, password)
    }
}

fn kind(account: &Account) -> &'static str {
    match account.service {
        Service::Rdp => "rdp",
        Service::Ftp => "ftp",
        Service::Vnc => "vnc",
    }
}

/// A part of the name, so that it cannot be taken for a separator.
fn escape(part: &str) -> String {
    let mut out = String::with_capacity(part.len());
    for c in part.chars() {
        match c {
            '%' => out.push_str("%25"),
            '/' => out.push_str("%2F"),
            '\\' => out.push_str("%5C"),
            ':' => out.push_str("%3A"),
            c => out.push(c),
        }
    }
    out
}

fn target(account: &Account) -> String {
    format!(
        "{PREFIX}/{}/{}:{}/{}\\{}",
        kind(account),
        escape(&account.host.to_ascii_lowercase()),
        account.port,
        escape(&account.domain),
        escape(&account.user),
    )
}

/// A terminated wide string; None if the text holds a NUL.
fn wide(text: &str) -> Option<Vec<u16>> {
    if text.contains('\0') {
        return None;
    }
    Some(text.encode_utf16().chain([0]).collect())
}

/// The stored password. Errors, and passwords longer than a worker takes,
/// count as "none".
fn lookup(account: &Account) -> Option<Secret> {
    let name = wide(&target(account))?;
    let mut found: *mut CREDENTIALW = ptr::null_mut();
    // SAFETY: a terminated name; Windows allocates the result, which is
    // freed below.
    if unsafe { CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut found) } == 0 {
        return None;
    }
    // SAFETY: the credential that Windows returned, with a blob of the size
    // that it states; the blob is wiped before it is freed.
    unsafe {
        let size = (*found).CredentialBlobSize as usize;
        let blob = (*found).CredentialBlob;
        let mut bytes = if blob.is_null() || size == 0 {
            Some(Vec::new())
        } else if size > MAX_SHORT {
            None
        } else {
            Some(std::slice::from_raw_parts(blob, size).to_vec())
        };
        if !blob.is_null() {
            ptr::write_bytes(blob, 0, size);
        }
        CredFree(found.cast());
        let secret = bytes
            .as_deref()
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
            .map(|text| Secret::new(text.to_owned()));
        if let Some(bytes) = &mut bytes {
            wipe(bytes);
        }
        secret
    }
}

fn store(account: &Account, password: &Secret) -> bool {
    let (Some(mut name), Some(mut comment), Some(mut user)) = (
        wide(&target(account)),
        wide(&format!(
            "Lotse {} {}@{}",
            kind(account).to_ascii_uppercase(),
            account.user,
            account.host
        )),
        wide(&account.user),
    ) else {
        return false;
    };
    let mut blob = password.expose().as_bytes().to_vec();
    let Ok(size) = u32::try_from(blob.len()) else {
        wipe(&mut blob);
        return false;
    };
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: name.as_mut_ptr(),
        Comment: comment.as_mut_ptr(),
        CredentialBlobSize: size,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: user.as_mut_ptr(),
        ..CREDENTIALW::default()
    };
    // SAFETY: all pointers are to buffers that live until the call returns;
    // Windows copies what it keeps.
    let written = unsafe { CredWriteW(&credential, 0) } != 0;
    wipe(&mut blob);
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Security::Credentials::CredDeleteW;

    #[test]
    fn names_are_unambiguous() {
        let account = |host: &str, user: &str, domain: &str| Account {
            service: Service::Rdp,
            host: host.into(),
            port: 3389,
            user: user.into(),
            domain: domain.into(),
        };
        assert_eq!(
            target(&account("Host", "me", "DOM")),
            "lotse-test/rdp/host:3389/DOM\\me"
        );
        assert_ne!(
            target(&account("h", "a\\b", "")),
            target(&account("h", "b", "a"))
        );
        assert_eq!(
            target(&account("::1", "x/y", "%")),
            "lotse-test/rdp/%3A%3A1:3389/%25\\x%2Fy"
        );
        assert!(wide("a\0b").is_none());
    }

    /// Writes into the Credential Manager of whoever runs it, under names of
    /// its own, and removes them again.
    #[test]
    #[ignore = "writes into the Credential Manager of this user"]
    fn credentials_are_stored_and_found() {
        let account = |user: &str| Account {
            service: Service::Rdp,
            host: "Host".into(),
            port: 3389,
            user: user.into(),
            domain: "DOM".into(),
        };
        let ftp = Account {
            service: Service::Ftp,
            ..account("me")
        };
        let vnc = Account {
            service: Service::Vnc,
            user: String::new(),
            domain: String::new(),
            ..account("me")
        };
        let all = [account("me"), account("long"), ftp.clone(), vnc.clone()];
        let remove = || {
            for account in &all {
                let name = wide(&target(account)).expect("name");
                // SAFETY: a terminated name of this test.
                unsafe { CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) };
            }
        };
        remove();
        assert!(lookup(&account("me")).is_none());
        let secret = Secret::new("p\u{e4}ss \"1\"".into());
        assert!(store(&account("me"), &secret));
        assert!(lookup(&account("me")) == Some(secret.clone()));
        // Hosts in any case.
        let upper = Account {
            host: "HOST".into(),
            ..account("me")
        };
        assert!(lookup(&upper) == Some(secret.clone()));
        assert!(lookup(&account("other")).is_none());
        // As long as the worker accepts, and one byte more.
        for (length, found) in [(511, true), (512, false)] {
            let long = Secret::new("x".repeat(length));
            assert!(store(&account("long"), &long));
            assert_eq!(lookup(&account("long")).is_some(), found);
        }
        assert!(lookup(&ftp).is_none());
        assert!(store(&ftp, &Secret::new("ftp".into())));
        assert!(lookup(&ftp) == Some(Secret::new("ftp".into())));
        assert!(lookup(&vnc).is_none());
        assert!(store(&vnc, &Secret::new("vnc".into())));
        assert!(lookup(&vnc) == Some(Secret::new("vnc".into())));
        assert!(lookup(&account("me")) == Some(secret));
        remove();
        assert!(lookup(&vnc).is_none());
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Passwords in the keychain, as generic passwords. All functions block and
//! run outside the main thread; the system may ask the user first.

use lotse_core::platform::{Account, Passwords};
use lotse_core::rdp::known::Service;
use lotse_core::rdp::proto::MAX_SHORT;
use lotse_core::rdp::secret::{Secret, wipe};
use security_framework::passwords::{get_generic_password, set_generic_password};

pub struct Keyring;

impl Passwords for Keyring {
    /// The stored password. Errors count as "none".
    fn lookup(&self, account: &Account) -> Option<Secret> {
        let (service, name) = entry(account)?;
        let mut bytes = get_generic_password(&service, &name).ok()?;
        // A longer password could not be handed to the worker.
        let found = (bytes.len() <= MAX_SHORT)
            .then(|| std::str::from_utf8(&bytes).ok())
            .flatten()
            .filter(|text| !text.contains('\0'))
            .map(|text| Secret::new(text.to_owned()));
        wipe(&mut bytes);
        found
    }

    fn store(&self, account: &Account, password: &Secret) -> bool {
        let Some((service, name)) = entry(account) else {
            return false;
        };
        password
            .with_c_str(|password| {
                set_generic_password(&service, &name, password.to_bytes()).is_ok()
            })
            .unwrap_or(false)
    }
}

/// How an entry is called: the server as the service, the user as the account.
/// Two different accounts never get the same names, so what would separate the
/// domain from the user is written as %5C within them.
fn entry(account: &Account) -> Option<(String, String)> {
    let kind = match account.service {
        Service::Rdp => "RDP",
        Service::Ftp => "FTP",
        Service::Vnc => "VNC",
    };
    let host = account.host.to_ascii_lowercase();
    let part = |text: &str| text.replace('%', "%25").replace('\\', "%5C");
    let mut name = part(&account.user);
    if !account.domain.is_empty() {
        name = format!("{}\\{name}", part(&account.domain));
    }
    let service = format!("Lotse {kind} {host}:{}", account.port);
    (!service.contains('\0') && !name.contains('\0')).then_some((service, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(user: &str, domain: &str) -> Account {
        Account {
            service: Service::Ftp,
            host: "Host".into(),
            port: 21,
            user: user.into(),
            domain: domain.into(),
        }
    }

    #[test]
    fn entries_have_names_of_their_own() {
        let name = |user, domain| entry(&account(user, domain)).expect("entry");
        assert_eq!(
            name("me", "DOM"),
            ("Lotse FTP host:21".to_owned(), "DOM\\me".to_owned())
        );
        assert_eq!(name("me", "").1, "me");
        assert_ne!(name("DOM\\me", ""), name("me", "DOM"));
        assert_ne!(name("a%5Cb", ""), name("a\\b", ""));
        assert!(entry(&account("a\0b", "")).is_none());
    }

    /// Writes into the keychain of the user, so it runs only when asked for,
    /// with a name that no real server has. It takes its entry away again.
    #[test]
    #[ignore = "writes into the keychain of the user"]
    fn keychain_stores_and_finds_passwords() {
        assert!(std::env::var("LOTSE_TEST_KEYRING").is_ok());
        let mut account = account("me", "");
        account.host = format!("lotse-test-{}.invalid", std::process::id());
        assert!(Keyring.lookup(&account).is_none());
        for text in ["p\u{e4}ss \"1\"", "second"] {
            let secret = Secret::new(text.into());
            assert!(Keyring.store(&account, &secret));
            assert!(Keyring.lookup(&account) == Some(secret));
        }
        let (service, name) = entry(&account).expect("entry");
        security_framework::passwords::delete_generic_password(&service, &name).expect("delete");
        assert!(Keyring.lookup(&account).is_none());
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Passwords between sessions. Not yet kept on Windows: the Credential
//! Manager follows (docs/PORTING.md). Until then nothing is stored, and the
//! user is asked each time; nothing goes into a file.

use lotse_core::platform::{Account, Passwords};
use lotse_core::rdp::secret::Secret;

pub struct Keyring;

impl Passwords for Keyring {
    fn lookup(&self, _account: &Account) -> Option<Secret> {
        None
    }

    fn store(&self, _account: &Account, _password: &Secret) -> bool {
        false
    }
}

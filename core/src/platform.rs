// SPDX-License-Identifier: GPL-3.0-or-later
//! What the program has to provide for each system.

use std::path::PathBuf;

use crate::rdp::secret::Secret;

/// Where things are.
pub trait Paths {
    fn home(&self) -> PathBuf;

    /// Configuration of all programs; Lotse's own is in "lotse" below it.
    fn config(&self) -> PathBuf;

    /// Files that can be created again, of all programs.
    fn cache(&self) -> PathBuf;

    /// What programs keep between runs that is no configuration, such as the
    /// sessions opened last; Lotse's own is in "lotse" below it.
    fn state(&self) -> PathBuf;

    /// For sockets: private to the user and cleared at logout. There is no
    /// fallback to a place that is not.
    fn runtime(&self) -> Option<PathBuf>;

    /// Translations.
    fn locale(&self) -> PathBuf;

    /// The pages of the documentation as installed (index.html in it), if
    /// they are.
    fn docs(&self) -> PathBuf;

    /// This very program, even if its file was replaced in the meantime.
    fn own_program(&self) -> PathBuf;
}

/// Whose password it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// RDP or FTP: the passwords of one never answer for the other.
    pub service: crate::rdp::known::Service,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub domain: String,
}

/// Where passwords are kept between sessions: only the password store of the
/// system, never a file. Implementations wipe their buffers, compare hosts without
/// regard to ASCII case, and looking up ignores passwords longer than
/// `proto::MAX_SHORT`. The
/// functions block and run outside the main thread.
pub trait Passwords: Sync {
    /// The stored password. Errors count as "none".
    fn lookup(&self, account: &Account) -> Option<Secret>;

    /// Whether it was stored.
    fn store(&self, account: &Account, password: &Secret) -> bool;
}

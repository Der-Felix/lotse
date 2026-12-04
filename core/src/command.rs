// SPDX-License-Identifier: GPL-3.0-or-later
//! What runs inside a terminal tab.

/// A process to run inside a terminal tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub argv: Vec<String>,
    pub title: String,
    /// Set in its environment besides what Lotse has.
    pub env: Vec<(String, String)>,
}

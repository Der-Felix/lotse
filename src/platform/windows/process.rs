// SPDX-License-Identifier: GPL-3.0-or-later
//! Processes and ports.

/// The parent of a process. Windows keeps the number of one that ended.
pub fn parent_of(pid: u32) -> Option<u32> {
    super::parent_process(pid)
}

/// The program that listens on a port: not looked for yet.
pub fn port_user(_port: u16) -> Option<(String, u32)> {
    None
}

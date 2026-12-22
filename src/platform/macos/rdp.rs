// SPDX-License-Identifier: GPL-3.0-or-later
//! Not done yet (docs/MACOS.md, step 2): nothing here can be made, so that the
//! rest of the program compiles; what would need one fails or does nothing.
//! The window offers neither RDP nor VNC (`platform::DESKTOPS`).

use std::io;
use std::process::Command;
use std::time::Duration;

use gtk::glib;

use crate::platform::rdp::{Ending, EnterError, Interest, Received};

pub type WaitHandle = isize;

fn missing<T>() -> io::Result<T> {
    Err(io::ErrorKind::Unsupported.into())
}

pub struct Handle(());

impl Handle {
    pub fn create(_size: usize) -> io::Result<Self> {
        missing()
    }

    pub fn write_blob(_bytes: &[u8]) -> io::Result<Self> {
        missing()
    }

    pub fn read_blob(self, _size: usize) -> io::Result<Vec<u8>> {
        missing()
    }

    pub fn read_image(self, _size: usize) -> io::Result<Vec<u8>> {
        missing()
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        missing()
    }

    pub fn map(&self, _size: usize, _writable: bool) -> io::Result<Mapping> {
        missing()
    }
}

pub struct Mapping(());

impl Mapping {
    pub fn as_ptr(&self) -> *mut u8 {
        std::ptr::null_mut()
    }

    pub fn len(&self) -> usize {
        0
    }
}

pub struct Channel(());

impl Channel {
    #[cfg(test)]
    pub fn pair() -> io::Result<(Self, Self)> {
        missing()
    }

    pub fn send(&self, _bytes: &[u8], _handles: &[Handle]) -> io::Result<()> {
        missing()
    }

    pub fn receive(&self) -> io::Result<Option<Received>> {
        missing()
    }

    pub fn wait(&self, _interest: Interest, _timeout: Option<Duration>) -> bool {
        false
    }

    pub fn has_input(&self) -> bool {
        false
    }

    pub fn wait_handle(&self) -> WaitHandle {
        0
    }

    pub fn watch_readable(
        &self,
        _f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        glib::idle_add_local_once(|| ())
    }

    pub fn watch_writable(
        &self,
        _f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        glib::idle_add_local_once(|| ())
    }
}

pub struct Worker(());

impl Worker {
    pub fn spawn(_command: Command) -> io::Result<(Self, Channel)> {
        missing()
    }

    #[cfg(test)]
    pub fn from_child(_child: &std::process::Child) -> io::Result<Self> {
        missing()
    }

    pub fn watch(&self, _f: impl FnOnce(Ending) + 'static) {}

    pub fn exited(&self) -> bool {
        true
    }

    pub fn kill(&self) {}

    #[cfg(test)]
    pub fn pid(&self) -> i32 {
        0
    }
}

pub fn enter_worker() -> Result<Channel, EnterError> {
    Err(EnterError::NoChannel)
}

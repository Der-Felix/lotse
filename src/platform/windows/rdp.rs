// SPDX-License-Identifier: GPL-3.0-or-later
//! RDP and VNC workers on Windows: not there yet. The plan (docs/PORTING.md)
//! is a named pipe in message mode, sections of shared memory and a job object
//! that ends the worker with the main process. Until then nothing can be
//! created, so no value of these types exists.

use std::convert::Infallible;
use std::io;
use std::process::{Child, Command};
use std::time::Duration;

use gtk::glib;

use crate::platform::rdp::{Ending, EnterError, Interest, Received};

/// What the shim waits for: an event handle.
pub type WaitHandle = isize;

fn missing() -> io::Error {
    io::ErrorKind::Unsupported.into()
}

pub struct Handle(Infallible);

impl Handle {
    pub fn create(_size: usize) -> io::Result<Self> {
        Err(missing())
    }

    pub fn write_blob(_bytes: &[u8]) -> io::Result<Self> {
        Err(missing())
    }

    pub fn read_blob(self, _size: usize) -> io::Result<Vec<u8>> {
        match self.0 {}
    }

    pub fn read_image(self, _size: usize) -> io::Result<Vec<u8>> {
        match self.0 {}
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        match self.0 {}
    }

    pub fn map(&self, _size: usize, _writable: bool) -> io::Result<Mapping> {
        match self.0 {}
    }
}

pub struct Mapping(Infallible);

impl Mapping {
    pub fn as_ptr(&self) -> *mut u8 {
        match self.0 {}
    }

    pub fn len(&self) -> usize {
        match self.0 {}
    }
}

pub struct Channel(Infallible);

impl Channel {
    #[cfg_attr(not(test), expect(dead_code, reason = "used by tests"))]
    pub fn pair() -> io::Result<(Self, Self)> {
        Err(missing())
    }

    pub fn send(&self, _bytes: &[u8], _handles: &[Handle]) -> io::Result<()> {
        match self.0 {}
    }

    pub fn receive(&self) -> io::Result<Option<Received>> {
        match self.0 {}
    }

    pub fn wait(&self, _interest: Interest, _timeout: Option<Duration>) -> bool {
        match self.0 {}
    }

    pub fn has_input(&self) -> bool {
        match self.0 {}
    }

    pub fn wait_handle(&self) -> WaitHandle {
        match self.0 {}
    }

    pub fn watch_readable(
        &self,
        _f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        match self.0 {}
    }

    pub fn watch_writable(
        &self,
        _f: impl FnMut() -> glib::ControlFlow + 'static,
    ) -> glib::SourceId {
        match self.0 {}
    }
}

pub struct Worker(Infallible);

impl Worker {
    pub fn spawn(_command: Command) -> io::Result<(Self, Channel)> {
        Err(missing())
    }

    #[cfg_attr(not(test), expect(dead_code, reason = "used by tests"))]
    pub fn from_child(_child: &Child) -> io::Result<Self> {
        Err(missing())
    }

    pub fn watch(&self, _f: impl FnOnce(Ending) + 'static) {
        match self.0 {}
    }

    pub fn exited(&self) -> bool {
        match self.0 {}
    }

    pub fn kill(&self) {
        match self.0 {}
    }

    #[cfg(test)]
    pub fn pid(&self) -> i32 {
        match self.0 {}
    }
}

pub fn enter_worker() -> Result<Channel, EnterError> {
    Err(EnterError::NoChannel)
}

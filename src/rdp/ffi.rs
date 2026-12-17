// SPDX-License-Identifier: GPL-3.0-or-later
//! Declarations for csrc/shim.h. Keep both in step: the layouts and signatures
//! must be identical.

use std::ffi::{c_char, c_int, c_void};

use crate::platform::rdp::WaitHandle;

pub const CREDENTIAL_MAX: usize = 512;
const _: () = assert!(CREDENTIAL_MAX == super::proto::MAX_SHORT + 1);
pub const POLL_CHANNEL: u32 = 1;
pub const CLIP_READY: u32 = 1;
pub const CLIP_REMOTE_TEXT: u32 = 2;
pub const CLIP_REMOTE_OTHER: u32 = 4;
pub const CLIP_REQUEST: u32 = 8;
pub const CLIP_DATA: u32 = 16;
pub const CLIP_REMOTE_IMAGE: u32 = 32;
pub const CLIP_REQUEST_IMAGE: u32 = 64;
pub const CLIP_REQUEST_FILES: u32 = 128;
pub const KIND_TEXT: u32 = 1;
pub const KIND_IMAGE: u32 = 2;
pub const KIND_FILES: u32 = 4;
pub const POLL_ENDED: u32 = 2;

#[repr(C)]
pub struct Rdp {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct Credentials {
    pub user: [c_char; CREDENTIAL_MAX],
    pub domain: [c_char; CREDENTIAL_MAX],
    pub password: [c_char; CREDENTIAL_MAX],
}

#[repr(C)]
pub struct Callbacks {
    pub user: *mut c_void,
    pub verify: unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        u16,
        *const c_char,
        *const c_char,
        *const c_char,
    ) -> bool,
    pub credentials: unsafe extern "C" fn(*mut c_void, *mut Credentials) -> bool,
}

#[repr(C)]
pub struct Params {
    pub host: *const c_char,
    pub port: u16,
    pub user: *const c_char,
    pub domain: *const c_char,
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    pub layout: u32,
    pub clipboard: u32,
    pub decode: u32,
    /// Null, or the host that the certificate belongs to when `host` is the
    /// local end of an SSH gateway.
    pub name: *const c_char,
}

pub const MAX_DAMAGE: usize = 64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
pub struct Frame {
    pub pixels: *const u8,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub count: u32,
    pub damage: [FrameRect; MAX_DAMAGE],
}

unsafe extern "C" {
    pub fn lotse_rdp_new(params: *const Params, callbacks: *const Callbacks) -> *mut Rdp;
    pub fn lotse_rdp_connect(rdp: *mut Rdp) -> bool;
    pub fn lotse_rdp_poll(rdp: *mut Rdp, channel: WaitHandle, timeout_ms: u32) -> u32;
    pub fn lotse_rdp_lock(rdp: *mut Rdp, frame: *mut Frame);
    pub fn lotse_rdp_unlock(rdp: *mut Rdp);
    pub fn lotse_rdp_error(rdp: *mut Rdp) -> *const c_char;
    pub fn lotse_rdp_auth_failed(rdp: *mut Rdp) -> bool;
    pub fn lotse_rdp_free(rdp: *mut Rdp);
    pub fn lotse_rdp_resize(rdp: *mut Rdp, width: u32, height: u32, scale: u32);
    pub fn lotse_rdp_dynamic(rdp: *mut Rdp) -> bool;
    pub fn lotse_rdp_wheel(rdp: *mut Rdp, dx: c_int, dy: c_int, x: u16, y: u16);
    pub fn lotse_rdp_locks(rdp: *mut Rdp, scroll: bool, num: bool, caps: bool);
    pub fn lotse_rdp_clip_events(rdp: *mut Rdp) -> u32;
    pub fn lotse_rdp_hardware(rdp: *mut Rdp) -> bool;
    pub fn lotse_rdp_clip_offer(rdp: *mut Rdp, kinds: u32);
    pub fn lotse_rdp_clip_request(rdp: *mut Rdp, kind: u32) -> bool;
    pub fn lotse_rdp_clip_answer(rdp: *mut Rdp, data: *const u8, size: u32);
    pub fn lotse_rdp_clip_answer_files(rdp: *mut Rdp, uris: *const u8, size: u32);
    pub fn lotse_rdp_clip_take(rdp: *mut Rdp, size: *mut u32, kind: *mut u32) -> *mut u8;
    pub fn lotse_rdp_clip_free(data: *mut u8);
    pub fn lotse_rdp_key(rdp: *mut Rdp, keycode: u32, pressed: bool);
    pub fn lotse_rdp_type(rdp: *mut Rdp, units: *const u16, count: usize);
    pub fn lotse_rdp_move(rdp: *mut Rdp, x: u16, y: u16);
    pub fn lotse_rdp_button(rdp: *mut Rdp, button: u8, pressed: bool, x: u16, y: u16);
}

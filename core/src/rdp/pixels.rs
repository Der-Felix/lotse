// SPDX-License-Identifier: GPL-3.0-or-later
//! Sizes of images and other shared data.

/// Largest clipboard text, as UTF-8 and as the UTF-16 of the protocol.
pub const MAX_BLOB: usize = 16 * 1024 * 1024;
/// Most pixel bytes of a clipboard picture: 4096 by 4096.
pub const MAX_IMAGE: usize = 64 * 1024 * 1024;
/// The same picture as the protocol has it, with its header.
pub const MAX_DIB: usize = MAX_IMAGE + 4096;
/// Bytes per pixel (B, G, R, unused).
pub const PIXEL: usize = 4;

/// Bytes of an image, or `None` on overflow.
pub fn byte_size(width: u32, height: u32) -> Option<usize> {
    usize::try_from(width)
        .ok()?
        .checked_mul(usize::try_from(height).ok()?)?
        .checked_mul(PIXEL)
}

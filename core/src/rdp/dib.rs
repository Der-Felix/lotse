// SPDX-License-Identifier: GPL-3.0-or-later
//! Pictures of the clipboard as Windows has them (CF_DIB): a BITMAPINFOHEADER
//! followed by the pixels. What the server sends is taken apart here with every
//! size checked; nothing in it is trusted.

use super::pixels::{MAX_IMAGE, PIXEL};

/// Longest side of a picture.
pub const MAX_SIDE: u32 = 16384;
const HEADER: usize = 40;
const BI_RGB: u32 = 0;
const BI_BITFIELDS: u32 = 3;

/// Opaque pixels as B, G, R, 255, row by row from the top, without padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Bytes of a picture of this size, if it is one that is passed on.
pub fn image_size(width: u32, height: u32) -> Option<usize> {
    let sides = 1..=MAX_SIDE;
    if !sides.contains(&width) || !sides.contains(&height) {
        return None;
    }
    let size = super::pixels::byte_size(width, height)?;
    (size <= MAX_IMAGE).then_some(size)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let field = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(field.try_into().ok()?))
}

/// Where a color sits in a 32 bit pixel: only whole bytes are understood.
fn byte_of(mask: u32) -> Option<usize> {
    [0xff, 0xff00, 0x00ff_0000, 0xff00_0000]
        .iter()
        .position(|m| *m == mask)
}

/// Reads an uncompressed picture with 24 or 32 bits per pixel. `None` for
/// anything else, and for anything that does not add up.
pub fn decode(bytes: &[u8]) -> Option<Image> {
    let header = usize::try_from(u32_at(bytes, 0)?).ok()?;
    if header < HEADER || header > bytes.len() {
        return None;
    }
    let width = i32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?);
    let rows = i32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?);
    let bits = u16::from_le_bytes(bytes.get(14..16)?.try_into().ok()?);
    let compression = u32_at(bytes, 16)?;
    let colors = usize::try_from(u32_at(bytes, 32)?).ok()?;
    let width = u32::try_from(width).ok()?;
    // A negative height means that the first row is the top one.
    let (height, top_down) = (rows.unsigned_abs(), rows < 0);
    let size = image_size(width, height)?;
    let step = match bits {
        24 => 3,
        32 => 4,
        _ => return None,
    };
    // Blue, green, red.
    let mut order = [0, 1, 2];
    let mut start = header;
    match compression {
        BI_RGB => {}
        BI_BITFIELDS if bits == 32 => {
            // Behind a plain header, inside the longer ones.
            let masks = if header == HEADER { header } else { HEADER };
            let at = |n: usize| byte_of(u32_at(bytes, masks + 4 * n)?);
            order = [at(2)?, at(1)?, at(0)?];
            if order[0] == order[1] || order[1] == order[2] || order[0] == order[2] {
                return None;
            }
            if header == HEADER {
                start = start.checked_add(12)?;
            }
        }
        _ => return None,
    }
    if colors > 256 {
        return None;
    }
    start = start.checked_add(colors.checked_mul(4)?)?;
    let (w, h) = (usize::try_from(width).ok()?, usize::try_from(height).ok()?);
    // Rows are padded to four bytes.
    let stride = w.checked_mul(step)?.checked_add(3)? / 4 * 4;
    let end = start.checked_add(stride.checked_mul(h)?)?;
    let data = bytes.get(start..end)?;
    let mut pixels = vec![255; size];
    for (row, target) in pixels.chunks_exact_mut(w * PIXEL).enumerate() {
        let from = if top_down { row } else { h - 1 - row };
        let source = &data[from * stride..][..w * step];
        for (pixel, out) in source
            .chunks_exact(step)
            .zip(target.chunks_exact_mut(PIXEL))
        {
            out[0] = pixel[order[0]];
            out[1] = pixel[order[1]];
            out[2] = pixel[order[2]];
        }
    }
    Some(Image {
        width,
        height,
        pixels,
    })
}

/// Writes a picture from B, G, R, A pixels (not premultiplied, rows from the
/// top, no padding). Windows programs mostly ignore transparency, so it is laid
/// over white. `None` if the size and the pixels do not fit.
pub fn encode(width: u32, height: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    let size = image_size(width, height)?;
    if pixels.len() != size {
        return None;
    }
    let row = usize::try_from(width).ok()? * PIXEL;
    let mut bytes = Vec::with_capacity(HEADER + size);
    bytes.extend(u32::try_from(HEADER).ok()?.to_le_bytes());
    bytes.extend(i32::try_from(width).ok()?.to_le_bytes());
    bytes.extend(i32::try_from(height).ok()?.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(32_u16.to_le_bytes());
    bytes.extend(BI_RGB.to_le_bytes());
    bytes.extend(u32::try_from(size).ok()?.to_le_bytes());
    // 96 dpi, no palette.
    for field in [3780_u32, 3780, 0, 0] {
        bytes.extend(field.to_le_bytes());
    }
    // The bottom row comes first.
    for line in pixels.chunks_exact(row).rev() {
        for pixel in line.chunks_exact(PIXEL) {
            let alpha = u32::from(pixel[3]);
            let over_white = |c: u8| (u32::from(c) * alpha + 255 * (255 - alpha) + 127) / 255;
            for color in &pixel[..3] {
                bytes.push(u8::try_from(over_white(*color)).unwrap_or(255));
            }
            bytes.push(255);
        }
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(width: i32, height: i32, bits: u16, compression: u32) -> Vec<u8> {
        let mut bytes = 40_u32.to_le_bytes().to_vec();
        bytes.extend(width.to_le_bytes());
        bytes.extend(height.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(bits.to_le_bytes());
        bytes.extend(compression.to_le_bytes());
        bytes.extend([0; 20]);
        bytes
    }

    #[test]
    fn a_picture_survives_both_ways() {
        // Two by two: blue, green / red, half transparent black.
        let pixels = [
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [0, 0, 0, 128],
        ]
        .concat();
        let dib = encode(2, 2, &pixels).expect("dib");
        assert_eq!(dib.len(), 40 + 16);
        // Bottom row first.
        assert_eq!(dib[40..44], [0, 0, 255, 255]);
        let image = decode(&dib).expect("image");
        assert_eq!((image.width, image.height), (2, 2));
        assert_eq!(image.pixels[..12], pixels[..12]);
        // Laid over white.
        assert_eq!(image.pixels[12..], [127, 127, 127, 255]);
    }

    #[test]
    fn rows_of_three_bytes_are_padded_and_may_start_at_the_top() {
        // Three pixels wide: nine bytes and three of padding per row.
        let mut bottom_up = header(3, 2, 24, BI_RGB);
        bottom_up.extend([1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 0, 0]);
        bottom_up.extend([11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 0, 0]);
        let image = decode(&bottom_up).expect("image");
        assert_eq!(image.pixels[..8], [11, 12, 13, 255, 14, 15, 16, 255]);
        assert_eq!(image.pixels[12..16], [1, 2, 3, 255]);
        let mut top_down = header(3, -2, 24, BI_RGB);
        top_down.extend_from_slice(&bottom_up[40..]);
        let image = decode(&top_down).expect("image");
        assert_eq!(image.pixels[..4], [1, 2, 3, 255]);
        // A row short, or a byte.
        assert_eq!(decode(&bottom_up[..bottom_up.len() - 1]), None);
        assert_eq!(decode(&bottom_up[..52]), None);
    }

    #[test]
    fn masks_say_where_the_colors_are() {
        let mut bytes = header(1, 1, 32, BI_BITFIELDS);
        // Red in the lowest byte, then green, then blue.
        for mask in [0xff_u32, 0xff00, 0x00ff_0000] {
            bytes.extend(mask.to_le_bytes());
        }
        bytes.extend([10, 20, 30, 0]);
        assert_eq!(decode(&bytes).expect("image").pixels, [30, 20, 10, 255]);
        // Masks that are no whole bytes, or the same twice.
        let mut odd = bytes.clone();
        odd[40..44].copy_from_slice(&0x1f_u32.to_le_bytes());
        assert_eq!(decode(&odd), None);
        let mut twice = bytes.clone();
        twice[44..48].copy_from_slice(&0xff_u32.to_le_bytes());
        assert_eq!(decode(&twice), None);
        // Without the masks there are no pixels.
        assert_eq!(decode(&bytes[..44]), None);
    }

    #[test]
    fn what_does_not_add_up_is_refused() {
        let pixel = [1, 2, 3, 4];
        let with = |width, height, bits, compression| {
            let mut bytes = header(width, height, bits, compression);
            bytes.extend(pixel);
            decode(&bytes)
        };
        assert!(with(1, 1, 32, BI_RGB).is_some());
        assert!(with(1, -1, 32, BI_RGB).is_some());
        for (width, height) in [(0, 1), (1, 0), (-1, 1), (2, 1), (1, 2), (16385, 1)] {
            assert_eq!(with(width, height, 32, BI_RGB), None, "{width} {height}");
        }
        assert_eq!(with(1, i32::MIN, 32, BI_RGB), None);
        assert_eq!(with(i32::MAX, i32::MAX, 32, BI_RGB), None);
        // More pixels than are passed on, even if they were there.
        assert_eq!(with(16384, 16384, 32, BI_RGB), None);
        for bits in [0, 1, 8, 16, 31, 33] {
            assert_eq!(with(1, 1, bits, BI_RGB), None, "{bits}");
        }
        // Compressed, or masks for three bytes.
        for compression in [1, 2, 4, 5, 6] {
            assert_eq!(with(1, 1, 32, compression), None, "{compression}");
        }
        assert_eq!(with(1, 1, 24, BI_BITFIELDS), None);
        // A header that is longer than the data, shorter than a header, or cut.
        let mut bytes = header(1, 1, 32, BI_RGB);
        bytes.extend(pixel);
        for size in [0_u32, 39, 45, u32::MAX] {
            let mut bad = bytes.clone();
            bad[..4].copy_from_slice(&size.to_le_bytes());
            assert_eq!(decode(&bad), None, "{size}");
        }
        for end in 0..bytes.len() {
            assert_eq!(decode(&bytes[..end]), None, "{end}");
        }
        // A palette moves the pixels; too many colors are not believed.
        let mut palette = bytes.clone();
        palette[32..36].copy_from_slice(&1_u32.to_le_bytes());
        assert_eq!(decode(&palette), None);
        palette.extend([9, 9, 9, 9]);
        assert_eq!(decode(&palette).expect("image").pixels, [9, 9, 9, 255]);
        palette[32..36].copy_from_slice(&257_u32.to_le_bytes());
        assert_eq!(decode(&palette), None);
        palette[32..36].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(decode(&palette), None);
    }

    #[test]
    fn longer_headers_carry_their_masks() {
        // A header of 108 bytes (version 4) with the masks at their place.
        let mut bytes = header(1, 1, 32, BI_BITFIELDS);
        bytes[..4].copy_from_slice(&108_u32.to_le_bytes());
        for mask in [0x00ff_0000_u32, 0xff00, 0xff, 0xff00_0000] {
            bytes.extend(mask.to_le_bytes());
        }
        bytes.resize(108, 0);
        bytes.extend([1, 2, 3, 4]);
        assert_eq!(decode(&bytes).expect("image").pixels, [1, 2, 3, 255]);
    }

    #[test]
    fn only_whole_pictures_are_written() {
        assert_eq!(encode(1, 1, &[0; 3]), None);
        assert_eq!(encode(1, 1, &[0; 5]), None);
        assert_eq!(encode(0, 1, &[]), None);
        assert_eq!(encode(16385, 1, &[0; 16385 * 4]), None);
        assert!(encode(1, 1, &[0; 4]).is_some());
    }

    /// Arbitrary bytes must never panic.
    #[test]
    fn noise_is_survived() {
        let mut seed = 0x2545_f491_u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let mut good = header(3, 2, 24, BI_RGB);
        good.extend([7; 24]);
        for _ in 0..20_000 {
            let mut bytes = good.clone();
            for _ in 0..1 + next() % 4 {
                let at = next() as usize % bytes.len();
                bytes[at] = next().to_le_bytes()[0];
            }
            bytes.truncate(next() as usize % (bytes.len() + 1));
            if let Some(image) = decode(&bytes) {
                let size = image_size(image.width, image.height).expect("size");
                assert_eq!(image.pixels.len(), size);
            }
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Worker side of the two shared pixel buffers.

use super::pixels::{self, PIXEL};
use super::proto::{MAX_RECTS, Rect, ToMain};
use crate::platform::rdp::{Handle, Mapping};

struct Buffer {
    map: Mapping,
    /// Not lent to the main process.
    free: bool,
    /// Areas of the image that this buffer does not hold yet.
    stale: Vec<Rect>,
}

struct Buffers {
    generation: u32,
    width: u32,
    height: u32,
    pair: [Buffer; 2],
}

/// Copies a private image into whichever shared buffer is free.
#[derive(Default)]
pub struct Surface {
    buffers: Option<Buffers>,
    /// Changed since the last frame that was sent.
    unsent: Vec<Rect>,
    /// Size asked for, as long as no matching buffers have arrived.
    wanted: Option<(u32, u32)>,
}

/// The private image that frames are copied from.
#[derive(Clone, Copy)]
pub struct Image<'a> {
    pub pixels: &'a [u8],
    pub stride: usize,
    pub width: u32,
    pub height: u32,
}

impl Surface {
    /// Asks for new buffers unless the current ones already have this size.
    pub fn resize(&mut self, width: u32, height: u32) -> Option<ToMain> {
        let same = |b: &Buffers| (b.width, b.height) == (width, height);
        if self.wanted == Some((width, height))
            || (self.wanted.is_none() && self.buffers.as_ref().is_some_and(same))
        {
            return None;
        }
        self.wanted = Some((width, height));
        Some(ToMain::NeedBuffers { width, height })
    }

    /// Takes over new buffers. They are entirely stale. Returns false for
    /// handles that do not fit.
    pub fn set_buffers(
        &mut self,
        generation: u32,
        width: u32,
        height: u32,
        handles: &[Handle],
    ) -> bool {
        let Some(size) = pixels::byte_size(width, height) else {
            return false;
        };
        let [first, second] = handles else {
            return false;
        };
        let whole = Rect {
            x: 0,
            y: 0,
            width,
            height,
        };
        let map = |handle: &Handle| {
            Some(Buffer {
                map: handle.map(size, true).ok()?,
                free: true,
                stale: vec![whole],
            })
        };
        let (Some(first), Some(second)) = (map(first), map(second)) else {
            return false;
        };
        if self.wanted == Some((width, height)) {
            self.wanted = None;
        }
        self.unsent = vec![whole];
        self.buffers = Some(Buffers {
            generation,
            width,
            height,
            pair: [first, second],
        });
        true
    }

    pub fn release(&mut self, generation: u32, index: u8) {
        if let Some(buffers) = &mut self.buffers {
            if buffers.generation == generation {
                if let Some(buffer) = buffers.pair.get_mut(usize::from(index)) {
                    buffer.free = true;
                }
            }
        }
    }

    /// Notes that a part of the private image changed.
    pub fn damage(&mut self, rect: Rect) {
        let Some(buffers) = &mut self.buffers else {
            return;
        };
        if !rect.fits(buffers.width, buffers.height) {
            return;
        }
        add(&mut self.unsent, rect);
        for buffer in &mut buffers.pair {
            add(&mut buffer.stale, rect);
        }
    }

    /// Copies what is missing into a free buffer and returns the frame to send.
    /// `None` if nothing changed, or while both buffers are lent.
    pub fn flush(&mut self, image: Image) -> Option<ToMain> {
        let buffers = self.buffers.as_mut()?;
        let fits = (buffers.width, buffers.height) == (image.width, image.height)
            && image.stride >= usize::try_from(image.width).ok()? * PIXEL
            && image.pixels.len() >= image.stride * usize::try_from(image.height).ok()?;
        // With new buffers on the way, the old ones may fit only by chance.
        if self.unsent.is_empty() || !fits || self.wanted.is_some() {
            return None;
        }
        let index = buffers.pair.iter().position(|b| b.free)?;
        let width = buffers.width;
        let buffer = &mut buffers.pair[index];
        for rect in buffer.stale.drain(..) {
            copy(image, &buffer.map, width, rect);
        }
        buffer.free = false;
        Some(ToMain::Frame {
            generation: buffers.generation,
            index: u8::try_from(index).ok()?,
            rects: std::mem::take(&mut self.unsent),
        })
    }
}

/// Adds a rectangle; a long list collapses into its bounding box.
fn add(list: &mut Vec<Rect>, rect: Rect) {
    if list.len() < MAX_RECTS {
        list.push(rect);
    } else {
        let all = list.iter().fold(rect, |all, r| all.union(r));
        *list = vec![all];
    }
}

fn copy(image: Image, map: &Mapping, width: u32, rect: Rect) {
    let stride = width as usize * PIXEL;
    let (x, y) = (rect.x as usize * PIXEL, rect.y as usize);
    let bytes = rect.width as usize * PIXEL;
    for row in y..y + rect.height as usize {
        let source = &image.pixels[row * image.stride + x..][..bytes];
        let target = row * stride + x;
        assert!(target + bytes <= map.len());
        // SAFETY: the target range lies inside the mapping (checked above), the
        // source is a separate private image, and the buffer is not lent, so
        // the main process does not read it.
        unsafe {
            std::ptr::copy_nonoverlapping(source.as_ptr(), map.as_ptr().add(target), bytes);
        }
    }
}

// Shared memory for workers is not there on Windows yet.
#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const W: u32 = 64;
    const H: u32 = 64;

    fn surface() -> Surface {
        let mut s = Surface::default();
        assert!(s.resize(W, H).is_some());
        assert!(s.resize(W, H).is_none());
        let size = pixels::byte_size(W, H).expect("size");
        let fds = [(); 2].map(|()| Handle::create(size).expect("memfd"));
        assert!(s.set_buffers(1, W, H, &fds));
        s
    }

    fn image(pixels: &[u8]) -> Image<'_> {
        Image {
            pixels,
            stride: W as usize * PIXEL,
            width: W,
            height: H,
        }
    }

    fn index(frame: Option<ToMain>) -> u8 {
        match frame {
            Some(ToMain::Frame { index, .. }) => index,
            other => panic!("no frame: {other:?}"),
        }
    }

    #[test]
    #[cfg_attr(target_os = "macos", ignore = "RDP is not done there yet")]
    fn a_lent_buffer_is_never_written() {
        let mut s = surface();
        let mut pixels = vec![1; W as usize * H as usize * PIXEL];
        let rect = Rect {
            x: 3,
            y: 5,
            width: 10,
            height: 2,
        };
        let a = index(s.flush(image(&pixels)));
        pixels.fill(2);
        s.damage(rect);
        let b = index(s.flush(image(&pixels)));
        assert_ne!(a, b);
        pixels.fill(3);
        s.damage(rect);
        // Both are lent now.
        assert_eq!(s.flush(image(&pixels)), None);
        s.release(99, a);
        assert_eq!(s.flush(image(&pixels)), None);
        s.release(1, a);
        assert_eq!(index(s.flush(image(&pixels))), a);
    }

    #[test]
    #[cfg_attr(target_os = "macos", ignore = "RDP is not done there yet")]
    fn both_buffers_catch_up_with_missed_changes() {
        let mut s = surface();
        let mut pixels = vec![0; W as usize * H as usize * PIXEL];
        let first = index(s.flush(image(&pixels)));
        for step in 1..20_u8 {
            let rect = Rect {
                x: u32::from(step),
                y: 2,
                width: 1,
                height: 1,
            };
            pixels[(2 * W as usize + usize::from(step)) * PIXEL] = step;
            s.damage(rect);
            let i = index(s.flush(image(&pixels)));
            let buffers = s.buffers.as_ref().expect("buffers");
            let map = &buffers.pair[usize::from(i)].map;
            // SAFETY: the mapping has this size and nothing writes to it now.
            let seen = unsafe { std::slice::from_raw_parts(map.as_ptr(), map.len()) };
            assert_eq!(seen, pixels);
            s.release(1, i);
            s.release(1, first);
        }
    }

    #[test]
    #[cfg_attr(target_os = "macos", ignore = "RDP is not done there yet")]
    fn many_rects_collapse_and_bad_ones_are_dropped() {
        let mut s = surface();
        let pixels = vec![0; W as usize * H as usize * PIXEL];
        let i = index(s.flush(image(&pixels)));
        s.release(1, i);
        s.damage(Rect {
            x: 60,
            y: 0,
            width: 5,
            height: 1,
        });
        assert_eq!(s.flush(image(&pixels)), None);
        for n in 0..500 {
            s.damage(Rect {
                x: n % W,
                y: n % H,
                width: 1,
                height: 1,
            });
        }
        let Some(ToMain::Frame { rects, .. }) = s.flush(image(&pixels)) else {
            panic!("no frame");
        };
        assert!(rects.len() <= MAX_RECTS && rects.iter().all(|r| r.fits(W, H)));
    }
}

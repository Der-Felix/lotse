// SPDX-License-Identifier: GPL-3.0-or-later
//! Keys for RDP. GTK on macOS names a key by its virtual keycode, which stands
//! for a place on the keyboard, whatever the layout. The worker takes the XKB
//! keycodes that GTK gives on Linux, so a key becomes the keycode that Linux
//! would give for the same place.

use std::ffi::{c_char, c_void};

/// XKB keycodes are evdev codes plus 8.
const XKB: u32 = 8;
/// The keycodes of Caps Lock and of the two keys that macOS swaps on keyboards
/// with the key between the left Shift and Z (or Y): there the key left of 1 is
/// `SECTION`, and the additional one `GRAVE`. Without that key, `GRAVE` is the
/// one left of 1.
const CAPS_LOCK: u32 = 0x39;
const SECTION: u32 = 0x0A;
const GRAVE: u32 = 0x32;

// Of Carbon, whose part for keyboards is still the only one there is. All of
// them are for the main thread.
#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn LMGetKbdType() -> u8;
    fn KBGetLayoutType(keyboard: i16) -> u32;
    fn GetCurrentKeyModifiers() -> u32;
    fn TISCopyCurrentKeyboardLayoutInputSource() -> *const c_void;
    fn TISGetInputSourceProperty(source: *const c_void, key: *const c_void) -> *const c_void;
    static kTISPropertyInputSourceID: *const c_void;
    fn CFStringGetCString(text: *const c_void, to: *mut c_char, size: isize, code: u32) -> u8;
    fn CFRelease(object: *const c_void);
}

/// The XKB keycode of the place of a key that GTK reported with `keycode`. None
/// for keys without a place on a PC keyboard, and for Caps Lock: macOS reports
/// that it is on or off, not that it goes down and up. `caps_locked` has its
/// state. Must be called on the main thread.
pub fn rdp_keycode(keycode: u32, _pressed: bool) -> Option<u32> {
    // SAFETY: two queries without pointers. 'ISO ' is kKeyboardISO.
    let iso =
        || unsafe { KBGetLayoutType(i16::from(LMGetKbdType())) == u32::from_be_bytes(*b"ISO ") };
    let swapped = matches!(keycode, SECTION | GRAVE) && iso();
    evdev(keycode, swapped).map(|code| code + XKB)
}

/// Whether Caps Lock is on. Must be called on the main thread.
pub fn caps_locked() -> bool {
    /// alphaLock of Carbon.
    const ALPHA_LOCK: u32 = 1 << 10;
    // SAFETY: a query without pointers.
    unsafe { GetCurrentKeyModifiers() & ALPHA_LOCK != 0 }
}

/// The current layout by the name that `keymap::windows_layout` knows, which is
/// the one of XKB. None if there is none for it. Must be called on the main
/// thread.
pub fn layout_name() -> Option<&'static str> {
    const UTF8: u32 = 0x0800_0100;
    let mut id = [0_u8; 256];
    // SAFETY: the source is ours and released once; its property belongs to it.
    // The text is written with a final zero into a buffer of the given size.
    let known = unsafe {
        let source = TISCopyCurrentKeyboardLayoutInputSource();
        if source.is_null() {
            return None;
        }
        let text = TISGetInputSourceProperty(source, kTISPropertyInputSourceID);
        let size = isize::try_from(id.len()).unwrap_or(0);
        let known =
            !text.is_null() && CFStringGetCString(text, id.as_mut_ptr().cast(), size, UTF8) != 0;
        CFRelease(source);
        known
    };
    let id = id.split(|b| *b == 0).next().filter(|_| known)?;
    name_of(std::str::from_utf8(id).ok()?)
}

/// By the identifier of the layout, such as "com.apple.keylayout.German".
fn name_of(id: &str) -> Option<&'static str> {
    // Longer beginnings first: "SwissFrench" and "French-PC" are different.
    const LAYOUTS: &[(&str, &str)] = &[
        ("ABC-QWERTZ", "German"),
        ("ABC-AZERTY", "French"),
        ("ABC", "English (US)"),
        ("Austrian", "German (Austria)"),
        ("Belgian", "Belgian"),
        ("Brazilian", "Portuguese (Brazil)"),
        ("British", "English (UK)"),
        ("Canadian", "French (Canada)"),
        ("Czech", "Czech"),
        ("Danish", "Danish"),
        ("Dutch", "Dutch"),
        ("Dvorak", "English (Dvorak)"),
        ("Finnish", "Finnish"),
        ("French", "French"),
        ("German", "German"),
        ("Hungarian", "Hungarian"),
        ("Italian", "Italian"),
        ("LatinAmerican", "Spanish (Latin American)"),
        ("Norwegian", "Norwegian"),
        ("Polish", "Polish"),
        ("Portuguese", "Portuguese"),
        ("Russian", "Russian"),
        ("Spanish", "Spanish"),
        ("Swedish", "Swedish"),
        ("SwissFrench", "French (Switzerland)"),
        ("SwissGerman", "German (Switzerland)"),
        ("Turkish", "Turkish"),
        ("US", "English (US)"),
    ];
    let id = id.strip_prefix("com.apple.keylayout.")?;
    let found = LAYOUTS.iter().find(|(start, _)| id.starts_with(start));
    found.map(|(_, name)| *name)
}

/// The evdev code of a virtual keycode (kVK_... in Carbon's Events.h).
/// `swapped` says that `SECTION` and `GRAVE` have changed places.
fn evdev(keycode: u32, swapped: bool) -> Option<u32> {
    Some(match keycode {
        SECTION if swapped => 41,
        SECTION => 86,
        GRAVE if swapped => 86,
        GRAVE => 41,
        CAPS_LOCK => return None,
        // Letters, by their place on a US keyboard.
        0x00 => 30,
        0x01 => 31,
        0x02 => 32,
        0x03 => 33,
        0x04 => 35,
        0x05 => 34,
        0x06 => 44,
        0x07 => 45,
        0x08 => 46,
        0x09 => 47,
        0x0B => 48,
        0x0C => 16,
        0x0D => 17,
        0x0E => 18,
        0x0F => 19,
        0x10 => 21,
        0x11 => 20,
        0x1F => 24,
        0x20 => 22,
        0x22 => 23,
        0x23 => 25,
        0x25 => 38,
        0x26 => 36,
        0x28 => 37,
        0x2D => 49,
        0x2E => 50,
        // 1 to 0, minus and equals.
        0x12 => 2,
        0x13 => 3,
        0x14 => 4,
        0x15 => 5,
        0x17 => 6,
        0x16 => 7,
        0x1A => 8,
        0x1C => 9,
        0x19 => 10,
        0x1D => 11,
        0x1B => 12,
        0x18 => 13,
        // The other keys with characters.
        0x21 => 26,
        0x1E => 27,
        0x29 => 39,
        0x27 => 40,
        0x2A => 43,
        0x2B => 51,
        0x2F => 52,
        0x2C => 53,
        0x24 => 28,
        0x30 => 15,
        0x31 => 57,
        0x33 => 14,
        0x35 => 1,
        // Command is the Windows key, Option is Alt; the right one is AltGr.
        0x37 => 125,
        0x36 => 126,
        0x38 => 42,
        0x3C => 54,
        0x3A => 56,
        0x3D => 100,
        0x3B => 29,
        0x3E => 97,
        // The keypad; Clear is where a PC has Num Lock.
        0x41 => 83,
        0x43 => 55,
        0x45 => 78,
        0x47 => 69,
        0x4B => 98,
        0x4C => 96,
        0x4E => 74,
        0x51 => 117,
        0x52 => 82,
        0x53 => 79,
        0x54 => 80,
        0x55 => 81,
        0x56 => 75,
        0x57 => 76,
        0x58 => 77,
        0x59 => 71,
        0x5B => 72,
        0x5C => 73,
        // Japanese keyboards: Yen, underscore, the comma of the keypad.
        0x5D => 124,
        0x5E => 89,
        0x5F => 121,
        // F1 to F12.
        0x7A => 59,
        0x78 => 60,
        0x63 => 61,
        0x76 => 62,
        0x60 => 63,
        0x61 => 64,
        0x62 => 65,
        0x64 => 66,
        0x65 => 67,
        0x6D => 68,
        0x67 => 87,
        0x6F => 88,
        // F13 to F15 are where a PC has Print, Scroll Lock and Pause.
        0x69 => 99,
        0x6B => 70,
        0x71 => 119,
        0x6E => 127,
        // Help is where a PC has Insert.
        0x72 => 110,
        0x73 => 102,
        0x74 => 104,
        0x75 => 111,
        0x77 => 107,
        0x79 => 109,
        0x7B => 105,
        0x7C => 106,
        0x7D => 108,
        0x7E => 103,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lotse_core::rdp::keymap::windows_layout;
    use std::collections::BTreeSet;

    #[test]
    fn keys_become_the_keycodes_of_their_places() {
        let key = |code| rdp_keycode(code, true);
        // The same keycodes that the tab uses itself: Return, the left Ctrl
        // and Option, Delete forwards, the left Command, and R.
        assert_eq!(
            [0x24, 0x3B, 0x3A, 0x75, 0x37, 0x0F].map(key),
            [36, 37, 64, 119, 133, 27].map(Some)
        );
        // AltGr, and an arrow.
        assert_eq!([0x3D, 0x7E].map(key), [108, 111].map(Some));
        assert_eq!([CAPS_LOCK, 0x3F, 0x80, u32::MAX].map(key), [None; 4]);
    }

    #[test]
    fn the_key_beside_the_left_shift() {
        // 49 is left of 1, 94 beside the left Shift.
        assert_eq!([SECTION, GRAVE].map(|k| evdev(k, true)), [41, 86].map(Some));
        assert_eq!(
            [GRAVE, SECTION].map(|k| evdev(k, false)),
            [41, 86].map(Some)
        );
    }

    #[test]
    fn no_two_keys_share_a_place() {
        let places: Vec<u32> = (0..0x80).filter_map(|k| evdev(k, false)).collect();
        let different: BTreeSet<&u32> = places.iter().collect();
        assert_eq!(places.len(), different.len());
        // All of a PC keyboard up to F12, but for Caps Lock.
        assert!((1..=88).all(|code| different.contains(&code) || matches!(code, 58 | 84 | 85)));
    }

    #[test]
    fn layouts_are_known_to_windows() {
        let layout = |id: &str| {
            let name = name_of(&format!("com.apple.keylayout.{id}"));
            name.map(|name| windows_layout(name, ""))
        };
        assert_eq!(layout("German"), Some(0x0407));
        assert_eq!(layout("German-DIN-2137"), Some(0x0407));
        assert_eq!(layout("SwissGerman"), Some(0x0807));
        assert_eq!(layout("SwissFrench"), Some(0x100c));
        assert_eq!(layout("ABC"), Some(0x0409));
        assert_eq!(layout("USInternational-PC"), Some(0x0409));
        assert_eq!(layout("British-PC"), Some(0x0809));
        assert_eq!(layout("Klingon"), None);
        assert_eq!(name_of("org.example.German"), None);
    }
}

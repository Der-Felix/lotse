// SPDX-License-Identifier: GPL-3.0-or-later
//! Keys for RDP. GTK on Windows names a key by its virtual key, which follows
//! the layout; RDP wants the place of the key on the keyboard. The worker
//! takes the XKB keycodes that GTK gives on Linux, which also name places, so
//! a key becomes the keycode that Linux would give for the same place.

use std::cell::Cell;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, MAPVK_VK_TO_VSC_EX, MapVirtualKeyW, VIRTUAL_KEY, VK_APPS, VK_CONTROL, VK_DELETE,
    VK_DIVIDE, VK_DOWN, VK_END, VK_HOME, VK_INSERT, VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT,
    VK_LWIN, VK_MENU, VK_NEXT, VK_NUMLOCK, VK_PAUSE, VK_PRIOR, VK_RCONTROL, VK_RIGHT, VK_RMENU,
    VK_RSHIFT, VK_RWIN, VK_SHIFT, VK_SNAPSHOT, VK_UP,
};

/// XKB keycodes are evdev codes plus 8.
const XKB: u32 = 8;
/// evdev's KEY_PAUSE, which has no scancode of its own.
const PAUSE: u32 = 119;

thread_local! {
    /// Which Shift, Ctrl and Alt went down, for their release.
    static SIDES: [Cell<VIRTUAL_KEY>; 3] = const { [Cell::new(0), Cell::new(0), Cell::new(0)] };
}

/// The XKB keycode of the place of a key that GTK reported with `keycode`,
/// a virtual key. None for keys that no keyboard place belongs to. Must be
/// called while GTK handles the key, on its thread: the layout and the
/// state of the keys are read from there.
pub fn rdp_keycode(keycode: u32, pressed: bool) -> Option<u32> {
    let vk = side(VIRTUAL_KEY::try_from(keycode).ok()?, pressed);
    if vk == VK_PAUSE {
        return Some(PAUSE + XKB);
    }
    // SAFETY: a plain query with the layout of this thread.
    let code = unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC_EX) };
    // Windows does not always mark these as extended (the arrows share
    // their scancodes with the keypad).
    let extended = matches!(
        vk,
        VK_UP
            | VK_DOWN
            | VK_LEFT
            | VK_RIGHT
            | VK_HOME
            | VK_END
            | VK_PRIOR
            | VK_NEXT
            | VK_INSERT
            | VK_DELETE
            | VK_RCONTROL
            | VK_RMENU
            | VK_LWIN
            | VK_RWIN
            | VK_APPS
            | VK_DIVIDE
            | VK_SNAPSHOT
            | VK_NUMLOCK
    );
    let code = if extended && code & 0xFF != 0 {
        0xE000 | (code & 0xFF)
    } else {
        code
    };
    evdev(code).map(|code| code + XKB)
}

/// Shift, Ctrl and Alt as the left or the right one. The right one when it
/// is down as the key goes down; the release takes the same side.
fn side(vk: VIRTUAL_KEY, pressed: bool) -> VIRTUAL_KEY {
    let (index, left, right) = match vk {
        VK_SHIFT => (0, VK_LSHIFT, VK_RSHIFT),
        VK_CONTROL => (1, VK_LCONTROL, VK_RCONTROL),
        VK_MENU => (2, VK_LMENU, VK_RMENU),
        _ => return vk,
    };
    SIDES.with(|sides| {
        if pressed {
            // SAFETY: reads the state of a key as of the message in hand.
            let right_down = unsafe { GetKeyState(i32::from(right)) } < 0;
            sides[index].set(if right_down { right } else { left });
        }
        match sides[index].get() {
            0 => left,
            chosen => chosen,
        }
    })
}

/// The evdev code of a scancode as MapVirtualKeyW gives it, with 0xE0 in the
/// second byte for the extended keys.
fn evdev(code: u32) -> Option<u32> {
    let low = code & 0xFF;
    if code >> 8 != 0xE0 {
        return match low {
            // Set 1 and evdev agree up to F12, the 102nd key included.
            0x01..=0x58 => Some(low),
            // Japanese keyboards.
            0x70 => Some(93),
            0x73 => Some(89),
            0x79 => Some(92),
            0x7B => Some(94),
            0x7D => Some(124),
            _ => None,
        };
    }
    Some(match low {
        0x1C => 96,  // Enter of the keypad
        0x1D => 97,  // right Ctrl
        0x35 => 98,  // / of the keypad
        0x37 => 99,  // Print
        0x38 => 100, // right Alt
        0x45 => 69,  // Num Lock, which Windows calls extended
        0x47 => 102, // Home
        0x48 => 103, // Up
        0x49 => 104, // Page Up
        0x4B => 105, // Left
        0x4D => 106, // Right
        0x4F => 107, // End
        0x50 => 108, // Down
        0x51 => 109, // Page Down
        0x52 => 110, // Insert
        0x53 => 111, // Delete
        0x5B => 125, // left Windows key
        0x5C => 126, // right Windows key
        0x5D => 127, // Menu
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_DELETE, VK_F12, VK_RETURN, VK_UP};

    #[test]
    fn keys_become_the_keycodes_of_their_places() {
        let key = |vk: VIRTUAL_KEY| rdp_keycode(u32::from(vk), true);
        // A is at the same place in every Latin layout.
        assert_eq!(key(u16::from(b'A')), Some(38));
        assert_eq!(key(VK_RETURN), Some(36));
        assert_eq!(key(VK_UP), Some(111));
        // The same keycode that Send Ctrl+Alt+Del uses.
        assert_eq!(key(VK_DELETE), Some(119));
        assert_eq!(key(VK_F12), Some(96));
        assert_eq!(key(VK_PAUSE), Some(127));
        assert_eq!(rdp_keycode(0x1_0000, true), None);
    }

    #[test]
    fn modifiers_keep_their_side() {
        // Nothing is held while the tests run: the left ones.
        assert_eq!(rdp_keycode(u32::from(VK_SHIFT), true), Some(50));
        assert_eq!(rdp_keycode(u32::from(VK_SHIFT), false), Some(50));
        assert_eq!(rdp_keycode(u32::from(VK_CONTROL), true), Some(37));
        assert_eq!(rdp_keycode(u32::from(VK_MENU), true), Some(64));
        assert_eq!(rdp_keycode(u32::from(VK_RMENU), true), Some(108));
        assert_eq!(rdp_keycode(u32::from(VK_RCONTROL), true), Some(105));
        // Remembered for the release.
        SIDES.with(|sides| sides[2].set(VK_RMENU));
        assert_eq!(rdp_keycode(u32::from(VK_MENU), false), Some(108));
    }

    #[test]
    fn scancodes_map_to_evdev() {
        assert_eq!(evdev(0x01), Some(1));
        assert_eq!(evdev(0x56), Some(86));
        assert_eq!(evdev(0xE048), Some(103));
        assert_eq!(evdev(0xE01D), Some(97));
        assert_eq!(evdev(0x00), None);
        assert_eq!(evdev(0x59), None);
        assert_eq!(evdev(0xE0FF), None);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! What a key sends to the program in a terminal, as xterm does. Text goes
//! through the input method instead; this is for the keys that are no text,
//! and for characters with Ctrl or Alt.

use gtk::gdk;

/// Modifiers as xterm counts them: 1, plus 1 for Shift, 2 for Alt, 4 for Ctrl.
fn modifiers(shift: bool, alt: bool, ctrl: bool) -> u8 {
    1 + u8::from(shift) + 2 * u8::from(alt) + 4 * u8::from(ctrl)
}

/// The bytes for a key, or `None` if the terminal leaves it alone: text for
/// the input method, or a shortcut of the window (Ctrl+Shift with a letter).
/// `app_cursor`: the program asked for the cursor keys of applications.
pub fn encode(key: gdk::Key, state: gdk::ModifierType, app_cursor: bool) -> Option<Vec<u8>> {
    let shift = state.contains(gdk::ModifierType::SHIFT_MASK);
    let alt = state.contains(gdk::ModifierType::ALT_MASK);
    let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
    let m = modifiers(shift, alt, ctrl);
    let cursor = |end: char| {
        if m > 1 {
            format!("\x1b[1;{m}{end}")
        } else if app_cursor {
            format!("\x1bO{end}")
        } else {
            format!("\x1b[{end}")
        }
    };
    let tilde = |number: u8| {
        if m > 1 {
            format!("\x1b[{number};{m}~")
        } else {
            format!("\x1b[{number}~")
        }
    };
    let function = |end: char| {
        if m > 1 {
            format!("\x1b[1;{m}{end}")
        } else {
            format!("\x1bO{end}")
        }
    };
    // Alt puts an Escape before what the key sends.
    let with_alt = |bytes: &[u8]| {
        let mut out = Vec::with_capacity(bytes.len() + 1);
        if alt {
            out.push(0x1b);
        }
        out.extend_from_slice(bytes);
        out
    };
    use gdk::Key;
    let text = match key {
        Key::Up | Key::KP_Up => cursor('A'),
        Key::Down | Key::KP_Down => cursor('B'),
        Key::Right | Key::KP_Right => cursor('C'),
        Key::Left | Key::KP_Left => cursor('D'),
        Key::Home | Key::KP_Home => cursor('H'),
        Key::End | Key::KP_End => cursor('F'),
        Key::Insert | Key::KP_Insert => tilde(2),
        Key::Delete | Key::KP_Delete => tilde(3),
        Key::Page_Up | Key::KP_Page_Up => tilde(5),
        Key::Page_Down | Key::KP_Page_Down => tilde(6),
        Key::F1 => function('P'),
        Key::F2 => function('Q'),
        Key::F3 => function('R'),
        Key::F4 => function('S'),
        Key::F5 => tilde(15),
        Key::F6 => tilde(17),
        Key::F7 => tilde(18),
        Key::F8 => tilde(19),
        Key::F9 => tilde(20),
        Key::F10 => tilde(21),
        Key::F11 => tilde(23),
        Key::F12 => tilde(24),
        Key::BackSpace => return Some(with_alt(if ctrl { b"\x08" } else { b"\x7f" })),
        Key::ISO_Left_Tab => "\x1b[Z".to_owned(),
        Key::Tab if shift => "\x1b[Z".to_owned(),
        Key::Tab => return Some(with_alt(b"\t")),
        Key::Return | Key::KP_Enter => return Some(with_alt(b"\r")),
        Key::Escape => return Some(with_alt(b"\x1b")),
        _ => return character(key.to_unicode()?, shift, alt, ctrl),
    };
    Some(text.into_bytes())
}

/// A character with Ctrl or Alt; plain text is the input method's.
fn character(c: char, shift: bool, alt: bool, ctrl: bool) -> Option<Vec<u8>> {
    let mut utf8 = [0; 4];
    let text = c.encode_utf8(&mut utf8).as_bytes();
    // AltGr arrives as Ctrl+Alt on Windows: the character it makes is text.
    if ctrl && alt {
        return (!c.is_control()).then(|| text.to_vec());
    }
    if ctrl {
        if shift && c.is_ascii_alphabetic() {
            return None;
        }
        let byte = match c {
            'a'..='z' | 'A'..='Z' => c as u8 & 0x1f,
            ' ' | '@' | '2' => 0,
            '[' | '3' => 0x1b,
            '\\' | '4' => 0x1c,
            ']' | '5' => 0x1d,
            '^' | '6' => 0x1e,
            '_' | '-' | '7' => 0x1f,
            '?' | '8' => 0x7f,
            _ => return None,
        };
        return Some(vec![byte]);
    }
    if alt {
        let mut out = vec![0x1b];
        out.extend_from_slice(text);
        return Some(out);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use gdk::{Key, ModifierType as M};

    fn sent(key: Key, state: M) -> Option<String> {
        encode(key, state, false).map(|b| String::from_utf8(b).expect("utf8"))
    }

    #[test]
    fn keys_send_what_xterm_sends() {
        let none = M::empty();
        assert_eq!(sent(Key::Up, none).as_deref(), Some("\x1b[A"));
        assert_eq!(encode(Key::Up, none, true).as_deref(), Some(&b"\x1bOA"[..]));
        assert_eq!(
            sent(Key::Left, M::CONTROL_MASK).as_deref(),
            Some("\x1b[1;5D")
        );
        assert_eq!(sent(Key::Delete, none).as_deref(), Some("\x1b[3~"));
        assert_eq!(
            sent(Key::Page_Up, M::SHIFT_MASK).as_deref(),
            Some("\x1b[5;2~")
        );
        assert_eq!(sent(Key::F1, none).as_deref(), Some("\x1bOP"));
        assert_eq!(sent(Key::F5, none).as_deref(), Some("\x1b[15~"));
        assert_eq!(sent(Key::F12, M::ALT_MASK).as_deref(), Some("\x1b[24;3~"));
        assert_eq!(sent(Key::BackSpace, none).as_deref(), Some("\x7f"));
        assert_eq!(
            sent(Key::BackSpace, M::ALT_MASK).as_deref(),
            Some("\x1b\x7f")
        );
        assert_eq!(sent(Key::Return, none).as_deref(), Some("\r"));
        assert_eq!(sent(Key::Tab, M::SHIFT_MASK).as_deref(), Some("\x1b[Z"));
        assert_eq!(sent(Key::Escape, none).as_deref(), Some("\x1b"));
    }

    #[test]
    fn characters_with_ctrl_and_alt() {
        assert_eq!(sent(Key::c, M::CONTROL_MASK).as_deref(), Some("\x03"));
        assert_eq!(
            sent(Key::bracketleft, M::CONTROL_MASK).as_deref(),
            Some("\x1b")
        );
        assert_eq!(sent(Key::space, M::CONTROL_MASK).as_deref(), Some("\0"));
        assert_eq!(sent(Key::x, M::ALT_MASK).as_deref(), Some("\x1bx"));
        // Text is the input method's; Ctrl+Shift with a letter the window's.
        assert_eq!(sent(Key::a, M::empty()), None);
        assert_eq!(sent(Key::adiaeresis, M::SHIFT_MASK), None);
        assert_eq!(sent(Key::C, M::CONTROL_MASK | M::SHIFT_MASK), None);
        // AltGr on a German keyboard.
        let altgr = M::CONTROL_MASK | M::ALT_MASK;
        assert_eq!(sent(Key::at, altgr).as_deref(), Some("@"));
        assert_eq!(sent(Key::braceleft, altgr).as_deref(), Some("{"));
    }
}

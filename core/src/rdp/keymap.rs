// SPDX-License-Identifier: GPL-3.0-or-later
//! Keyboard details: the Windows layout that matches the local one.

/// Windows keyboard layout for the name GDK gives the current layout, or for
/// the locale (such as "de_DE.UTF-8") if the name is unknown.
pub fn windows_layout(name: &str, locale: &str) -> u32 {
    // Longer names first: "German (Switzerland)" also starts with "German".
    const NAMES: &[(&str, u32)] = &[
        ("German (Switzerland", 0x0807),
        ("German (Austria", 0x0c07),
        ("German", 0x0407),
        ("English (UK", 0x0809),
        ("English (Dvorak", 0x0001_0409),
        ("English", 0x0409),
        ("French (Switzerland", 0x100c),
        ("French (Canada", 0x0c0c),
        ("French", 0x040c),
        ("Spanish (Latin American", 0x080a),
        ("Spanish", 0x040a),
        ("Italian", 0x0410),
        ("Portuguese (Brazil", 0x0416),
        ("Portuguese", 0x0816),
        ("Dutch", 0x0413),
        ("Belgian", 0x080c),
        ("Danish", 0x0406),
        ("Swedish", 0x041d),
        ("Norwegian", 0x0414),
        ("Finnish", 0x040b),
        ("Polish", 0x0415),
        ("Czech", 0x0405),
        ("Hungarian", 0x040e),
        ("Turkish", 0x041f),
        ("Russian", 0x0419),
    ];
    const LOCALES: &[(&str, u32)] = &[
        ("de_CH", 0x0807),
        ("de_AT", 0x0c07),
        ("de", 0x0407),
        ("en_GB", 0x0809),
        ("fr_CH", 0x100c),
        ("fr", 0x040c),
        ("es", 0x040a),
        ("it", 0x0410),
        ("nl", 0x0413),
        ("pl", 0x0415),
    ];
    let find = |list: &[(&str, u32)], text: &str| {
        let found = list.iter().find(|(prefix, _)| text.starts_with(prefix));
        found.map(|(_, layout)| *layout)
    };
    find(NAMES, name)
        .or_else(|| find(LOCALES, locale))
        .unwrap_or(0x0409)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        assert_eq!(windows_layout("German (no dead keys)", ""), 0x0407);
        assert_eq!(windows_layout("German (Switzerland)", ""), 0x0807);
        assert_eq!(windows_layout("English (US)", "de_DE.UTF-8"), 0x0409);
        assert_eq!(windows_layout("", "de_DE.UTF-8"), 0x0407);
        assert_eq!(windows_layout("Klingon", "C"), 0x0409);
    }
}

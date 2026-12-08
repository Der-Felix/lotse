// SPDX-License-Identifier: GPL-3.0-or-later
//! The colors of a terminal on Windows: those of the look, and those that
//! programs set themselves.

use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};
use gtk::gdk;

use crate::terminal::Look;

/// The colors of xterm, for a look without 16 colors of its own.
const XTERM: [Rgb; 16] = [
    rgb(0x00, 0x00, 0x00),
    rgb(0xcd, 0x00, 0x00),
    rgb(0x00, 0xcd, 0x00),
    rgb(0xcd, 0xcd, 0x00),
    rgb(0x00, 0x00, 0xee),
    rgb(0xcd, 0x00, 0xcd),
    rgb(0x00, 0xcd, 0xcd),
    rgb(0xe5, 0xe5, 0xe5),
    rgb(0x7f, 0x7f, 0x7f),
    rgb(0xff, 0x00, 0x00),
    rgb(0x00, 0xff, 0x00),
    rgb(0xff, 0xff, 0x00),
    rgb(0x5c, 0x5c, 0xff),
    rgb(0xff, 0x00, 0xff),
    rgb(0x00, 0xff, 0xff),
    rgb(0xff, 0xff, 0xff),
];

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

/// The color of a text in CSS.
fn parse(text: &str) -> Option<Rgb> {
    let color = gdk::RGBA::parse(text).ok()?;
    let byte = |part: f32| (part.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(rgb(
        byte(color.red()),
        byte(color.green()),
        byte(color.blue()),
    ))
}

/// Two thirds of the brightness, for faint text.
pub fn dim(color: Rgb) -> Rgb {
    let part = |c: u8| (u16::from(c) * 2 / 3) as u8;
    rgb(part(color.r), part(color.g), part(color.b))
}

pub fn rgba(color: Rgb) -> gdk::RGBA {
    gdk::RGBA::new(
        f32::from(color.r) / 255.0,
        f32::from(color.g) / 255.0,
        f32::from(color.b) / 255.0,
        1.0,
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub foreground: Rgb,
    pub background: Rgb,
    colors: [Rgb; 16],
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            foreground: XTERM[7],
            background: XTERM[0],
            colors: XTERM,
        }
    }
}

impl Palette {
    pub fn of(look: &Look) -> Self {
        let mut palette = Self::default();
        let colors: Vec<Rgb> = look.palette.iter().filter_map(|c| parse(c)).collect();
        if let Ok(colors) = <[Rgb; 16]>::try_from(colors) {
            palette.colors = colors;
        }
        if let Some(color) = parse(&look.foreground) {
            palette.foreground = color;
        }
        if let Some(color) = parse(&look.background) {
            palette.background = color;
        }
        palette
    }

    /// The color with this number, as the terminal numbers them: 256 colors,
    /// then the named ones from the foreground on. What a program has set
    /// comes first.
    pub fn number(&self, set: &Colors, index: usize) -> Rgb {
        if let Some(color) = set[index.min(NamedColor::DimForeground as usize)] {
            return color;
        }
        match index {
            0..16 => self.colors[index],
            16..232 => {
                let i = index - 16;
                let level = |n: usize| if n == 0 { 0 } else { (55 + 40 * n) as u8 };
                rgb(level(i / 36), level(i / 6 % 6), level(i % 6))
            }
            232..256 => {
                let gray = (8 + 10 * (index - 232)) as u8;
                rgb(gray, gray, gray)
            }
            _ => match index {
                i if i == NamedColor::Background as usize => self.background,
                i if (NamedColor::DimBlack as usize..=NamedColor::DimWhite as usize)
                    .contains(&i) =>
                {
                    dim(self.colors[i - NamedColor::DimBlack as usize])
                }
                i if i == NamedColor::DimForeground as usize => dim(self.foreground),
                // Foreground, cursor, bright foreground.
                _ => self.foreground,
            },
        }
    }

    pub fn resolve(&self, set: &Colors, color: Color) -> Rgb {
        match color {
            Color::Spec(rgb) => rgb,
            Color::Named(named) => self.number(set, named as usize),
            Color::Indexed(index) => self.number(set, usize::from(index)),
        }
    }
}

/// Bold text in one of the first eight colors is shown in the bright one.
pub fn brighter(color: Color) -> Color {
    match color {
        Color::Named(named) if (named as usize) < 8 => Color::Named(named.to_bright()),
        Color::Indexed(index) if index < 8 => Color::Indexed(index + 8),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_of_the_look_and_of_programs() {
        let look = Look {
            font: "Monospace 11".to_owned(),
            foreground: "#ffffff".to_owned(),
            background: "rgb(1,2,3)".to_owned(),
            palette: (0..16).map(|i| format!("#0000{i:02x}")).collect(),
        };
        let palette = Palette::of(&look);
        let set = Colors::default();
        assert_eq!(palette.background, rgb(1, 2, 3));
        assert_eq!(palette.number(&set, 5), rgb(0, 0, 5));
        assert_eq!(
            palette.resolve(&set, Color::Named(NamedColor::Foreground)),
            rgb(255, 255, 255)
        );
        assert_eq!(palette.number(&set, 16), rgb(0, 0, 0));
        assert_eq!(palette.number(&set, 231), rgb(255, 255, 255));
        assert_eq!(palette.number(&set, 196), rgb(255, 0, 0));
        assert_eq!(palette.number(&set, 232), rgb(8, 8, 8));
        assert_eq!(
            palette.resolve(&set, Color::Named(NamedColor::DimForeground)),
            rgb(170, 170, 170)
        );
        let mut set = Colors::default();
        set[5] = Some(rgb(9, 9, 9));
        assert_eq!(palette.number(&set, 5), rgb(9, 9, 9));
        // A look without 16 colors keeps those of xterm.
        let short = Palette::of(&Look {
            palette: Vec::new(),
            ..look
        });
        assert_eq!(short.number(&Colors::default(), 1), XTERM[1]);
        assert_eq!(
            brighter(Color::Named(NamedColor::Red)),
            Color::Named(NamedColor::BrightRed)
        );
        assert_eq!(brighter(Color::Indexed(3)), Color::Indexed(11));
    }
}

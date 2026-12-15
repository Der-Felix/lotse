// SPDX-License-Identifier: GPL-3.0-or-later
//! The user's own colors for the terminals: one TOML file each in
//! ~/.config/lotse/themes/, named by the file without ".toml".
//!
//! ```toml
//! name = "My colors"        # shown in the lists; the file name if missing
//! foreground = "#d8dee9"
//! background = "#2e3440"
//! palette = ["#3b4252", "#bf616a", ...]   # the 16 colors of the terminal
//! ```

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::document::{self, Lines, Problem, Step};
use crate::i18n::gettext;
use crate::settings::TerminalColors;

/// More files than this are not read.
const MAX_FILES: usize = 100;
/// Longest name of a file and of a scheme.
pub const MAX_NAME: usize = 64;

/// Colors of one scheme, as "#rrggbb" or "#rgb".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Colors {
    pub foreground: String,
    pub background: String,
    /// Always 16.
    pub palette: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnScheme {
    /// The name of the file without ".toml"; settings name it so.
    pub id: String,
    /// What the lists show.
    pub title: String,
    pub colors: Colors,
}

pub fn folder(config_dir: &Path) -> PathBuf {
    config_dir.join("lotse/themes")
}

/// A name that a file of an own scheme can have: letters, digits, "-" and
/// "_", as the names of the built-in ones.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_NAME
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// A color as "#rgb" or "#rrggbb"; nothing else, so that every program that
/// gets it reads it the same.
pub fn valid_color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|hex| matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

/// The own schemes, by name, and what is wrong with the files that are not
/// used. A missing folder is none. Blocking.
pub fn load(config_dir: &Path) -> (Vec<OwnScheme>, Vec<String>) {
    let dir = folder(config_dir);
    let Ok(entries) = fs::read_dir(&dir) else {
        return (Vec::new(), Vec::new());
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    paths.sort();
    let mut schemes = Vec::new();
    let mut problems = Vec::new();
    if paths.len() > MAX_FILES {
        let text = gettext("only the first {count} files are read");
        let text = text.replace("{count}", &MAX_FILES.to_string());
        problems.push(Problem::new(&dir, None, text).to_string());
        paths.truncate(MAX_FILES);
    }
    for path in paths {
        match read(&path) {
            Ok(scheme) => schemes.push(scheme),
            Err(problem) => problems.push(problem.to_string()),
        }
    }
    (schemes, problems)
}

fn read(path: &Path) -> Result<OwnScheme, Problem> {
    let id = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_owned();
    if !valid_id(&id) {
        let text = gettext(
            "the name of the file may have only letters, digits, \"-\" and \"_\", at most {count}",
        );
        return Err(Problem::new(
            path,
            None,
            text.replace("{count}", &MAX_NAME.to_string()),
        ));
    }
    if TerminalColors::BUILT_IN.iter().any(|c| c.name() == id) {
        let text = gettext("a scheme of Lotse has this name; give the file another one");
        return Err(Problem::new(path, None, text));
    }
    let Some(text) = document::read(path)? else {
        return Err(Problem::new(path, None, gettext("the file is gone")));
    };
    let table = document::parse(path, &text)?;
    parse(&id, path, &text, &table)
}

fn parse(id: &str, path: &Path, text: &str, table: &toml::Table) -> Result<OwnScheme, Problem> {
    let lines = Lines::new(text);
    let wrong = |steps: &[Step], text: String| Problem::new(path, lines.line(steps), text);
    let color = |key: &'static str| -> Result<String, Problem> {
        match table.get(key).and_then(|v| v.as_str()) {
            Some(value) if valid_color(value) => Ok(value.to_owned()),
            _ => {
                let text = gettext("\"{key}\" must be a color such as \"#2e3440\"");
                Err(wrong(&[Step::Key(key)], text.replace("{key}", key)))
            }
        }
    };
    let foreground = color("foreground")?;
    let background = color("background")?;
    let list = table.get("palette").and_then(|v| v.as_array());
    let count_wrong = || {
        wrong(
            &[Step::Key("palette")],
            gettext("\"palette\" must be a list of 16 colors such as \"#2e3440\""),
        )
    };
    let list = list
        .filter(|list| list.len() == 16)
        .ok_or_else(count_wrong)?;
    let mut palette = Vec::with_capacity(16);
    for (index, value) in list.iter().enumerate() {
        match value.as_str() {
            Some(value) if valid_color(value) => palette.push(value.to_owned()),
            _ => {
                let text =
                    gettext("color {number} of \"palette\" is not a color such as \"#2e3440\"");
                let steps = [Step::Key("palette"), Step::At(index)];
                return Err(wrong(&steps, text.replace("{number}", &index.to_string())));
            }
        }
    }
    let title = match table.get("name") {
        None => id.to_owned(),
        Some(value) => match value.as_str() {
            Some(name)
                if !name.trim().is_empty()
                    && name.len() <= MAX_NAME
                    && !name.contains(char::is_control) =>
            {
                name.trim().to_owned()
            }
            _ => {
                let text = gettext("\"name\" must be a text of at most {count} characters");
                let text = text.replace("{count}", &MAX_NAME.to_string());
                return Err(wrong(&[Step::Key("name")], text));
            }
        },
    };
    Ok(OwnScheme {
        id: id.to_owned(),
        title,
        colors: Colors {
            foreground,
            background,
            palette,
        },
    })
}

/// The text of a file for these colors, to change.
pub fn text_of(title: &str, colors: &Colors) -> String {
    let quoted = |text: &str| toml_edit::Value::from(text).to_string();
    let row = |colors: &[String]| {
        let colors: Vec<String> = colors.iter().map(|c| quoted(c)).collect();
        format!("  {},\n", colors.join(", "))
    };
    let (normal, bright) = colors.palette.split_at(colors.palette.len().min(8));
    format!(
        "# Colors of the terminals for Lotse. Change them and choose the\n\
         # scheme in the settings; Refresh (Ctrl+Shift+R) reads it again.\n\
         name = {}\n\
         foreground = {}\n\
         background = {}\n\
         # Black, red, green, yellow, blue, magenta, cyan, white; then the\n\
         # same bright.\n\
         palette = [\n{}{}]\n",
        quoted(title),
        quoted(&colors.foreground),
        quoted(&colors.background),
        row(normal),
        row(bright),
    )
}

/// Writes these colors into a new file of the folder, named after `base`
/// ("nord-own", then "nord-own-2" and so on), and returns its path; an
/// existing file is never written over. Blocking.
pub fn write_copy(
    config_dir: &Path,
    base: &str,
    title: &str,
    colors: &Colors,
) -> io::Result<PathBuf> {
    let dir = folder(config_dir);
    crate::files::create_private_dirs(&dir)?;
    let base: String = base.chars().filter(|c| valid_id(&c.to_string())).collect();
    let base = format!("{}-own", if base.is_empty() { "colors" } else { &base });
    let text = text_of(title, colors);
    for number in 1..=MAX_FILES {
        let id = match number {
            1 => base.clone(),
            n => format!("{base}-{n}"),
        };
        if !valid_id(&id) {
            break;
        }
        let path = dir.join(format!("{id}.toml"));
        let mut file = match crate::files::create_new(&path, crate::files::Access::PRIVATE) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        };
        let written = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_all());
        if let Err(err) = written {
            let _ = fs::remove_file(&path);
            return Err(err);
        }
        return Ok(path);
    }
    Err(io::Error::other(gettext("no free name for the file")))
}

/// Whether there is a usable file for this own scheme. Blocking.
pub fn exists(config_dir: &Path, id: &str) -> bool {
    valid_id(id) && read(&folder(config_dir).join(format!("{id}.toml"))).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORDISH: &str = r##"name = "Nordish"
foreground = "#d8dee9"
background = "#2e3440"
palette = [
  "#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0",
  "#4c566a", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#8fbcbb", "#eceff4",
]
"##;

    #[test]
    fn colors_are_only_hex() {
        assert!(valid_color("#abc") && valid_color("#A0b1C2"));
        for wrong in ["abc", "#abcd", "#ggg", "red", "#", "", "#a0b1c2;x"] {
            assert!(!valid_color(wrong), "{wrong}");
        }
        assert!(valid_id("my-colors_2") && !valid_id("my colors") && !valid_id(""));
        assert!(!valid_id(&"x".repeat(MAX_NAME + 1)));
    }

    #[test]
    fn own_schemes_are_read_with_their_problems() {
        let dir = crate::testdir::TestDir::new("themes");
        assert_eq!(load(&dir), (Vec::new(), Vec::new()));
        let themes = folder(&dir);
        fs::create_dir_all(&themes).expect("folder");
        fs::write(themes.join("nordish.toml"), NORDISH).expect("write");
        fs::write(
            themes.join("plain.toml"),
            NORDISH.replace("name = \"Nordish\"\n", ""),
        )
        .expect("write");
        // Wrong in the third color of the list, on its line.
        let bad = NORDISH.replace(
            "\"#a3be8c\", \"#ebcb8b\", \"#81a1c1\", \"#b48ead\", \"#8fbcbb\"",
            "\"#a3be8c\", \"yellow\", \"#81a1c1\", \"#b48ead\", \"#8fbcbb\"",
        );
        fs::write(themes.join("bad.toml"), &bad).expect("write");
        fs::write(themes.join("nord.toml"), NORDISH).expect("write");
        fs::write(
            themes.join("short.toml"),
            "foreground = \"#fff\"\nbackground = \"#000\"\npalette = [\"#000\"]\n",
        )
        .expect("write");
        fs::write(themes.join("notes.txt"), "not a scheme").expect("write");
        let (schemes, problems) = load(&dir);
        let ids: Vec<(&str, &str)> = schemes
            .iter()
            .map(|s| (s.id.as_str(), s.title.as_str()))
            .collect();
        assert_eq!(ids, [("nordish", "Nordish"), ("plain", "plain")]);
        assert_eq!(schemes[0].colors.palette.len(), 16);
        assert_eq!(schemes[0].colors.background, "#2e3440");
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(
            problems[0].contains("bad.toml:6:") && problems[0].contains("color 11"),
            "{problems:?}"
        );
        assert!(
            problems[1].contains("nord.toml") && problems[1].contains("another"),
            "{problems:?}"
        );
        assert!(
            problems[2].contains("short.toml:3:") && problems[2].contains("16"),
            "{problems:?}"
        );
        assert!(exists(&dir, "nordish") && !exists(&dir, "bad") && !exists(&dir, "missing"));
    }

    #[test]
    fn a_copy_is_a_new_file_that_reads_the_same() {
        let dir = crate::testdir::TestDir::new("themes-copy");
        let colors = Colors {
            foreground: "#d8dee9".into(),
            background: "#2e3440".into(),
            palette: (0..16).map(|i| format!("#0000{i:02x}")).collect(),
        };
        let first = write_copy(&dir, "nord", "Nord \"mine\"", &colors).expect("copy");
        let second = write_copy(&dir, "nord", "Nord", &colors).expect("copy");
        assert!(first.ends_with("themes/nord-own.toml"), "{first:?}");
        assert!(second.ends_with("themes/nord-own-2.toml"), "{second:?}");
        let (schemes, problems) = load(&dir);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(schemes.len(), 2);
        let first = schemes.iter().find(|s| s.id == "nord-own").expect("first");
        assert_eq!(first.title, "Nord \"mine\"");
        assert_eq!(first.colors, colors);
        // A name that cannot be one of a file is left out.
        let odd = write_copy(&dir, "a b/c", "x", &colors).expect("copy");
        assert!(odd.ends_with("themes/abc-own.toml"), "{odd:?}");
    }
}

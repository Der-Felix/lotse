// SPDX-License-Identifier: GPL-3.0-or-later
//! Configuration files that stay the user's own: Lotse changes single values
//! and leaves comments, order and formatting as they are. A file that cannot
//! be parsed is reported with its line and never written.

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use toml_edit::{Document, DocumentMut, Item, Table, Value};

use crate::files::{self, Access};
use crate::i18n::gettext;
use crate::ssh_config;

/// What is wrong with a file, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub file: PathBuf,
    /// Counted from one.
    pub line: Option<usize>,
    pub text: String,
}

impl Problem {
    pub fn new(file: &Path, line: Option<usize>, text: impl Into<String>) -> Self {
        Self {
            file: file.to_owned(),
            line,
            text: text.into(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: {}", self.file.display(), self.text),
            None => write!(f, "{}: {}", self.file.display(), self.text),
        }
    }
}

/// The line of a position in a text, counted from one.
pub fn line_at(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

/// Reads a file. `None` if there is none. Blocking.
pub fn read(path: &Path) -> Result<Option<String>, Problem> {
    // A dangling symbolic link is an unreadable file, not a missing one.
    if matches!(fs::symlink_metadata(path), Err(err) if err.kind() == io::ErrorKind::NotFound) {
        return Ok(None);
    }
    let bytes = ssh_config::read_regular_bytes(path).map_err(|e| Problem::new(path, None, e))?;
    // Not read with replacement characters: saving would write those back.
    String::from_utf8(bytes).map(Some).map_err(|err| {
        let good = err.utf8_error().valid_up_to();
        let line = err.as_bytes()[..good]
            .iter()
            .filter(|b| **b == b'\n')
            .count()
            + 1;
        Problem::new(path, Some(line), gettext("the file is not valid UTF-8"))
    })
}

/// Parses a file for reading its values. The error names the line.
pub fn parse(path: &Path, text: &str) -> Result<toml::Table, Problem> {
    text.parse::<toml::Table>().map_err(|err| {
        let line = err.span().map(|span| line_at(text, span.start));
        Problem::new(path, line, err.message())
    })
}

/// A step on the way to a value: a key of a table or a place in a list.
#[derive(Debug, Clone, Copy)]
pub enum Step<'a> {
    Key(&'a str),
    At(usize),
}

/// Finds the lines of keys and values of a file that was parsed.
pub struct Lines {
    text: String,
    document: Option<Document<String>>,
}

enum Place<'a> {
    Item(&'a Item),
    Table(&'a Table),
    Value(&'a Value),
}

impl Lines {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            document: Document::parse(text.to_owned()).ok(),
        }
    }

    /// The line of what the steps lead to: of the key for a key, of the entry
    /// for a place in a list. `None` if it is not there.
    pub fn line(&self, steps: &[Step]) -> Option<usize> {
        let document = self.document.as_ref()?;
        let mut place = Place::Table(document.as_table());
        let mut found = None;
        for step in steps {
            let (next, span) = match (*step, place) {
                (Step::Key(key), Place::Table(table)) => {
                    let (name, item) = table.get_key_value(key)?;
                    (Place::Item(item), name.span())
                }
                (Step::Key(key), Place::Item(Item::Table(table))) => {
                    let (name, item) = table.get_key_value(key)?;
                    (Place::Item(item), name.span())
                }
                (Step::Key(key), Place::Item(Item::Value(Value::InlineTable(table))))
                | (Step::Key(key), Place::Value(Value::InlineTable(table))) => {
                    let (name, value) = table.get_key_value(key)?;
                    (Place::Item(value), name.span())
                }
                (Step::At(index), Place::Item(Item::ArrayOfTables(list))) => {
                    let table = list.get(index)?;
                    (Place::Table(table), table.span())
                }
                (Step::At(index), Place::Item(Item::Value(Value::Array(list))))
                | (Step::At(index), Place::Value(Value::Array(list))) => {
                    let value = list.get(index)?;
                    (Place::Value(value), value.span())
                }
                _ => return None,
            };
            place = next;
            found = span.map(|span| line_at(&self.text, span.start));
        }
        found
    }
}

/// How a file was written, apart from what TOML says: kept when it is saved.
struct Style {
    bom: bool,
    crlf: bool,
    open_end: bool,
}

const BOM: &str = "\u{feff}";

impl Style {
    fn of(text: &str) -> Self {
        Self {
            bom: text.starts_with(BOM),
            crlf: text.contains("\r\n") && !text.replace("\r\n", "").contains('\n'),
            open_end: !text.is_empty() && !text.ends_with('\n'),
        }
    }

    fn apply(&self, text: &str) -> String {
        let mut text = text.to_owned();
        if self.open_end && text.ends_with('\n') {
            text.pop();
        }
        if self.crlf {
            text = text.replace("\r\n", "\n").replace('\n', "\r\n");
        }
        if self.bom {
            text.insert_str(0, BOM);
        }
        text
    }
}

/// Changes a file in place: reads it as it is now, lets `edit` change values,
/// and replaces it. Everything `edit` does not touch stays byte for byte. A
/// file that cannot be parsed is reported and left alone; a missing one starts
/// with `header`. Nothing is written if nothing changed. Returns the new text.
/// Blocking.
pub fn update(
    path: &Path,
    private: bool,
    header: &str,
    edit: impl FnOnce(&mut DocumentMut) -> Result<(), String>,
) -> Result<String, Problem> {
    // One at a time in this process, so that no change is lost.
    static WRITING: Mutex<()> = Mutex::new(());
    let _guard = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let old = read(path)?;
    let start = old.clone().unwrap_or_default();
    let style = Style::of(&start);
    let plain = start.strip_prefix(BOM).unwrap_or(&start);
    let mut document: DocumentMut = plain.parse().map_err(|err: toml_edit::TomlError| {
        let line = err.span().map(|span| line_at(plain, span.start));
        Problem::new(path, line, err.message())
    })?;
    edit(&mut document).map_err(|text| Problem::new(path, None, text))?;
    // The header of a new file comes first; as a part of the document it would
    // end up behind the values.
    let head = if old.is_none() { header } else { "" };
    let new = style.apply(&format!("{head}{document}"));
    if old.as_deref() == Some(new.as_str()) {
        return Ok(new);
    }
    write(path, private, &new).map_err(|err| Problem::new(path, None, err.to_string()))?;
    Ok(new)
}

/// Replaces a file by a new one that is complete before it gets the name.
fn write(path: &Path, private: bool, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // A link stays a link: the file it leads to is replaced.
    let target = fs::canonicalize(path);
    let path = target.as_deref().unwrap_or(path);
    // An existing file keeps who may read it.
    let access = match fs::metadata(path) {
        Ok(meta) if !private => Some(Access::of(&meta)),
        _ => None,
    };
    let mut temporary = path.as_os_str().to_owned();
    // A name of this process, so that two of them do not share it.
    temporary.push(format!(".new.{}", std::process::id()));
    let temporary = PathBuf::from(temporary);
    match fs::remove_file(&temporary) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
        _ => {}
    }
    let written = (|| {
        let mut file = files::create_new(&temporary, access.unwrap_or(Access::PRIVATE))?;
        if let Some(access) = access {
            files::set_access(&file, access)?;
        }
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// Sets a value of a table. A value that is there keeps its place and the
/// comment behind it.
pub fn set(table: &mut Table, key: &str, value: impl Into<Value>) {
    let mut value = value.into();
    match table.get_mut(key).and_then(Item::as_value_mut) {
        // What says the same already stays as it is written.
        Some(old) if same(old, &value) => {}
        Some(old) => {
            *value.decor_mut() = old.decor().clone();
            *old = value;
        }
        None => {
            table.insert(key, Item::Value(value));
        }
    }
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(a), Value::String(b)) => a.value() == b.value(),
        (Value::Integer(a), Value::Integer(b)) => a.value() == b.value(),
        (Value::Boolean(a), Value::Boolean(b)) => a.value() == b.value(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A directory that goes away with the test.
    struct Temp(PathBuf);

    impl Temp {
        fn join(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn dir(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("lotse-doc-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("dir");
        Temp(dir)
    }

    const TEXT: &str = "# Mine.\n\n  color = \"red\"   # as I like it\nsize=3\n\n[other]\n# stays\nx = [1,\n     2]\n";

    #[test]
    fn a_change_leaves_everything_else_byte_for_byte() {
        let temp = dir("keep");
        let file = temp.join("a.toml");
        fs::write(&file, TEXT).expect("write");
        let edit = |document: &mut DocumentMut| {
            set(document.as_table_mut(), "color", "blue");
            set(document.as_table_mut(), "new", true);
            Ok(())
        };
        update(&file, false, "", edit).expect("update");
        let text = fs::read_to_string(&file).expect("read");
        let expected = TEXT
            .replace("\"red\"", "\"blue\"")
            .replace("size=3\n", "size=3\nnew = true\n");
        assert_eq!(text, expected);
        // Nothing to change: not even written.
        let before = fs::metadata(&file).expect("meta").modified().expect("time");
        std::thread::sleep(std::time::Duration::from_millis(20));
        update(&file, false, "", |_| Ok(())).expect("update");
        let after = fs::metadata(&file).expect("meta").modified().expect("time");
        assert_eq!(before, after);
        // The same value in another notation stays as it is written.
        fs::write(&file, "a = 'x'\nb = 0x10\n").expect("write");
        let edit = |document: &mut DocumentMut| {
            set(document.as_table_mut(), "a", "x");
            set(document.as_table_mut(), "b", 16);
            Ok(())
        };
        update(&file, false, "", edit).expect("update");
        assert_eq!(
            fs::read_to_string(&file).expect("read"),
            "a = 'x'\nb = 0x10\n"
        );
        // Nothing but the file is left.
        assert_eq!(fs::read_dir(&temp.0).expect("dir").count(), 1);
    }

    #[test]
    fn line_ends_a_mark_and_an_open_end_are_kept() {
        let temp = dir("style");
        let file = temp.join("a.toml");
        let text = "\u{feff}a = 1\r\n# note\r\nb = 2";
        fs::write(&file, text).expect("write");
        let edit = |document: &mut DocumentMut| {
            set(document.as_table_mut(), "a", 7);
            Ok(())
        };
        update(&file, false, "", edit).expect("update");
        let new = fs::read_to_string(&file).expect("read");
        assert_eq!(new, text.replace("a = 1", "a = 7"));
    }

    #[test]
    fn a_broken_file_is_reported_with_its_line_and_left_alone() {
        let temp = dir("broken");
        let file = temp.join("a.toml");
        let text = "a = 1\n# fine\nb = = 2\n";
        fs::write(&file, text).expect("write");
        let problem = update(&file, false, "", |_| panic!("not edited")).expect_err("broken");
        assert_eq!(problem.line, Some(3));
        assert_eq!(problem.file, file);
        let shown = problem.to_string();
        assert!(
            shown.starts_with(&format!("{}:3: ", file.display())),
            "{shown}"
        );
        assert_eq!(fs::read_to_string(&file).expect("read"), text);
        assert_eq!(fs::read_dir(&temp.0).expect("dir").count(), 1);
        // Bytes that are no text: not read as something else and written back.
        let latin = b"a = 1\n# B\xfcro\nb = 2\n";
        fs::write(&file, latin).expect("write");
        let problem = update(&file, false, "", |_| panic!("not edited")).expect_err("bytes");
        assert_eq!(problem.line, Some(2));
        assert_eq!(read(&file).expect_err("bytes").line, Some(2));
        assert_eq!(fs::read(&file).expect("read"), latin);
        // Reading says the same.
        let problem = parse(&file, text).expect_err("broken");
        assert_eq!(problem.line, Some(3));
        // An edit that gives up changes nothing either.
        fs::write(&file, "a = 1\n").expect("write");
        let refused = update(&file, false, "", |document| {
            set(document.as_table_mut(), "a", 2);
            Err("no".into())
        });
        assert_eq!(refused.expect_err("refused").text, "no");
        assert_eq!(fs::read_to_string(&file).expect("read"), "a = 1\n");
    }

    #[test]
    fn a_missing_file_starts_with_the_header() {
        let temp = dir("new");
        let file = temp.join("sub/a.toml");
        let edit = |document: &mut DocumentMut| {
            set(document.as_table_mut(), "a", 1);
            Ok(())
        };
        update(&file, true, "# Header.\n", edit).expect("update");
        assert_eq!(
            fs::read_to_string(&file).expect("read"),
            "# Header.\na = 1\n"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |file: &Path| fs::metadata(file).expect("meta").permissions().mode() & 0o777;
            assert_eq!(mode(&file), 0o600);
            // A file that others may read stays that way, unless it is private.
            let open = file.with_file_name("b.toml");
            fs::write(&open, "a = 0\n").expect("write");
            fs::set_permissions(&open, fs::Permissions::from_mode(0o644)).expect("mode");
            update(&open, false, "", edit).expect("update");
            assert_eq!(mode(&open), 0o644);
            update(&open, true, "", |d| {
                set(d.as_table_mut(), "a", 2);
                Ok(())
            })
            .expect("update");
            assert_eq!(mode(&open), 0o600);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_stays_a_link() {
        let temp = dir("link");
        let (real, link) = (temp.join("real.toml"), temp.join("link.toml"));
        fs::write(&real, "# there\na = 1\n").expect("write");
        std::os::unix::fs::symlink("real.toml", &link).expect("link");
        let edit = |document: &mut DocumentMut| {
            set(document.as_table_mut(), "a", 2);
            Ok(())
        };
        update(&link, false, "", edit).expect("update");
        assert!(fs::symlink_metadata(&link).expect("meta").is_symlink());
        assert_eq!(fs::read_to_string(&real).expect("read"), "# there\na = 2\n");
        assert_eq!(fs::read_dir(&temp.0).expect("dir").count(), 2);
        // A link to nowhere is not a missing file.
        let dangling = temp.join("dangling.toml");
        std::os::unix::fs::symlink("gone.toml", &dangling).expect("link");
        assert!(update(&dangling, false, "", edit).is_err());
        assert!(!temp.join("gone.toml").exists());
    }

    #[test]
    fn lines_of_keys_and_entries_are_found() {
        let text = "a = 1\n\n[[t]]\nx = 1\n\n[[t]]\n# why\nx = { y = 2 }\nlist = [\n  'p',\n  'q',\n]\n[u]\nv = 3\n";
        let lines = Lines::new(text);
        use Step::{At, Key};
        assert_eq!(lines.line(&[Key("a")]), Some(1));
        assert_eq!(lines.line(&[Key("t"), At(0)]), Some(3));
        assert_eq!(lines.line(&[Key("t"), At(1)]), Some(6));
        assert_eq!(lines.line(&[Key("t"), At(1), Key("x")]), Some(8));
        assert_eq!(lines.line(&[Key("t"), At(1), Key("x"), Key("y")]), Some(8));
        assert_eq!(lines.line(&[Key("t"), At(1), Key("list"), At(1)]), Some(11));
        assert_eq!(lines.line(&[Key("u"), Key("v")]), Some(14));
        assert_eq!(lines.line(&[Key("t"), At(2)]), None);
        assert_eq!(lines.line(&[Key("missing")]), None);
        assert_eq!(lines.line(&[Key("a"), Key("b")]), None);
        assert_eq!(Lines::new("a = = 1").line(&[Key("a")]), None);
        assert_eq!(line_at("a\nb", 99), 2);
    }
}

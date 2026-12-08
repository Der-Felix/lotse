// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders of the session tree that the user collapsed, so that they stay
//! so after a restart (GitHub issue 11): each by the names that lead to it,
//! in `folds.toml` of Lotse's state folder (`$XDG_STATE_HOME/lotse`). It is
//! not configuration: without the file every folder is open. Names of
//! folders only, nothing secret.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::document;
use crate::sessions::MAX_DEPTH;

/// So many are kept; a tree has fewer folders.
pub const MAX: usize = 10_000;
/// Longer names are none of ours.
const MAX_NAME: usize = 1024;
const COLLAPSED: &str = "collapsed";
const HEADER: &str =
    "# The folders of the session tree that are collapsed. Lotse writes this file.\n";

/// A folder, by its name and those of the folders around it, the outermost
/// first.
pub type Folder = Vec<String>;

pub fn file(state_dir: &Path) -> PathBuf {
    state_dir.join("folds.toml")
}

/// A path that can be one of a folder.
fn plausible(path: &[String]) -> bool {
    !path.is_empty()
        && path.len() <= MAX_DEPTH
        && path
            .iter()
            .all(|name| !name.is_empty() && name.len() <= MAX_NAME)
}

/// The folders of a file's text; what is not understood is left out.
pub fn parse(text: &str) -> BTreeSet<Folder> {
    let Ok(table) = text.parse::<toml::Table>() else {
        return BTreeSet::new();
    };
    let Some(list) = table.get(COLLAPSED).and_then(|v| v.as_array()) else {
        return BTreeSet::new();
    };
    let mut folders = BTreeSet::new();
    for entry in list.iter().filter_map(|v| v.as_array()) {
        let names: Option<Folder> = entry
            .iter()
            .map(|name| name.as_str().map(str::to_owned))
            .collect();
        if let Some(names) = names.filter(|names| plausible(names)) {
            if folders.len() < MAX {
                folders.insert(names);
            }
        }
    }
    folders
}

/// The folders as they are in the file; none if there is none or it cannot
/// be read. Blocking.
pub fn read(state_dir: &Path) -> BTreeSet<Folder> {
    match document::read(&file(state_dir)) {
        Ok(Some(text)) => parse(&text),
        _ => BTreeSet::new(),
    }
}

/// Writes the folders, in place of those in the file. Blocking.
pub fn write(state_dir: &Path, folders: &BTreeSet<Folder>) -> Result<(), String> {
    document::update(&file(state_dir), true, HEADER, |document| {
        let mut array = toml_edit::Array::new();
        for names in folders.iter().filter(|names| plausible(names)).take(MAX) {
            let mut path = toml_edit::Array::new();
            for name in names {
                path.push(name.as_str());
            }
            array.push(path);
        }
        // Each folder in a line of its own.
        for value in array.iter_mut() {
            value.decor_mut().set_prefix("\n    ");
        }
        array.set_trailing_comma(true);
        array.set_trailing("\n");
        document.remove(COLLAPSED);
        document::set(document.as_table_mut(), COLLAPSED, array);
        Ok(())
    })
    .map(|_| ())
    .map_err(|problem| problem.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(names: &[&str]) -> Folder {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn folders_are_written_and_read_again() {
        let dir = crate::testdir::TestDir::new("folds-write");
        let state = dir.join("lotse");
        assert!(read(&state).is_empty());
        let folders: BTreeSet<Folder> = [
            path(&["Office"]),
            path(&["Office", "Floor/1"]),
            path(&["a \"b\" 'c'"]),
        ]
        .into();
        write(&state, &folders).expect("write");
        assert_eq!(read(&state), folders);
        let text = std::fs::read_to_string(file(&state)).expect("text");
        assert!(text.starts_with("# The folders"), "{text}");
        assert!(text.contains("\n    [\"Office\", \"Floor/1\"],"), "{text}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(file(&state))
                .expect("file")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        // Fewer, and none at all.
        let one: BTreeSet<Folder> = [path(&["Office"])].into();
        write(&state, &one).expect("write");
        assert_eq!(read(&state), one);
        write(&state, &BTreeSet::new()).expect("write");
        assert!(read(&state).is_empty());
    }

    #[test]
    fn what_is_not_understood_is_left_out() {
        assert!(parse("collapsed = 'Office'").is_empty());
        assert!(parse("not toml [").is_empty());
        let deep = vec!["x"; MAX_DEPTH + 1];
        let text = format!("collapsed = [['a'], 'b', [], ['c', 1], [''], {deep:?}, ['d', 'e']]");
        let expected: BTreeSet<Folder> = [path(&["a"]), path(&["d", "e"])].into();
        assert_eq!(parse(&text), expected);
        let dir = crate::testdir::TestDir::new("folds-broken");
        std::fs::write(file(&dir), "collapsed = 'broken'\nother = 1\n").expect("write");
        let one: BTreeSet<Folder> = [path(&["x"])].into();
        write(&dir, &one).expect("write");
        let text = std::fs::read_to_string(file(&dir)).expect("text");
        assert!(text.contains("other = 1"), "{text}");
        assert_eq!(read(&dir), one);
    }
}

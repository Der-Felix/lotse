// SPDX-License-Identifier: GPL-3.0-or-later
//! The sessions that were opened last, for the start page: their keys (see
//! `sessions::Host::key`), newest first, in `recent.toml` of Lotse's state
//! folder (`$XDG_STATE_HOME/lotse`). It is not configuration: without the file
//! the list is only empty. Names of sessions only, nothing secret.

use std::path::{Path, PathBuf};

use crate::document;

/// So many are kept.
pub const MAX: usize = 12;
/// Longer keys are none of ours.
const MAX_KEY: usize = 1024;
const SESSIONS: &str = "sessions";
const HEADER: &str =
    "# The sessions that Lotse opened last, newest first. Lotse writes this file.\n";

pub fn file(state_dir: &Path) -> PathBuf {
    state_dir.join("recent.toml")
}

/// A key that can be one of a session.
fn plausible(key: &str) -> bool {
    !key.is_empty() && key.len() <= MAX_KEY && !key.contains(char::is_control)
}

/// The keys of a file's text; what is not understood is left out.
pub fn parse(text: &str) -> Vec<String> {
    let Ok(table) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let Some(list) = table.get(SESSIONS).and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut keys: Vec<String> = Vec::new();
    for key in list.iter().filter_map(|v| v.as_str()) {
        if plausible(key) && !keys.iter().any(|k| k == key) && keys.len() < MAX {
            keys.push(key.to_owned());
        }
    }
    keys
}

/// The list with `key` in front, once.
pub fn with(keys: &[String], key: &str) -> Vec<String> {
    let mut new = vec![key.to_owned()];
    new.extend(keys.iter().filter(|k| *k != key).cloned());
    new.truncate(MAX);
    new
}

/// The list as it is in the file; empty if there is none or it cannot be
/// read. Blocking.
pub fn read(state_dir: &Path) -> Vec<String> {
    match document::read(&file(state_dir)) {
        Ok(Some(text)) => parse(&text),
        _ => Vec::new(),
    }
}

/// Puts `key` in front and returns the new list. Blocking.
pub fn add(state_dir: &Path, key: &str) -> Result<Vec<String>, String> {
    if !plausible(key) {
        return Err("not a session".into());
    }
    let mut keys = Vec::new();
    document::update(&file(state_dir), true, HEADER, |document| {
        let old = parse(&document.to_string());
        keys = with(&old, key);
        let mut array = toml_edit::Array::new();
        for key in &keys {
            array.push(key.as_str());
        }
        // A file that is not understood is started again.
        if !matches!(document.get(SESSIONS), Some(item) if item.is_array()) {
            document.remove(SESSIONS);
        }
        document::set(document.as_table_mut(), SESSIONS, array);
        Ok(())
    })
    .map_err(|problem| problem.to_string())?;
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lotse-recent-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        dir
    }

    #[test]
    fn the_newest_comes_first_once_and_the_list_is_short() {
        let dir = fresh("order");
        let state = dir.join("lotse");
        assert!(read(&state).is_empty());
        assert_eq!(add(&state, "web1").expect("add"), ["web1"]);
        assert_eq!(
            add(&state, "rdp:Desk PC").expect("add"),
            ["rdp:Desk PC", "web1"]
        );
        assert_eq!(add(&state, "web1").expect("add"), ["web1", "rdp:Desk PC"]);
        assert_eq!(read(&state), ["web1", "rdp:Desk PC"]);
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(file(&state))
            .expect("file")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        let text = std::fs::read_to_string(file(&state)).expect("text");
        assert!(text.starts_with("# The sessions"), "{text}");
        for n in 0..20 {
            add(&state, &format!("host{n}")).expect("add");
        }
        let keys = read(&state);
        assert_eq!(keys.len(), MAX);
        assert_eq!(keys[0], "host19");
        assert_eq!(keys[MAX - 1], "host8");
        assert!(add(&state, "").is_err());
        assert!(add(&state, "a\nb").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_is_not_understood_is_left_out() {
        assert!(parse("sessions = 'web1'").is_empty());
        assert!(parse("not toml [").is_empty());
        assert_eq!(
            parse("sessions = ['a', 1, '', 'a', \"b\\u0007\", 'c']"),
            ["a", "c"]
        );
        let dir = fresh("broken");
        std::fs::write(file(&dir), "sessions = 'broken'\nother = 1\n").expect("write");
        assert_eq!(add(&dir, "x").expect("add"), ["x"]);
        let text = std::fs::read_to_string(file(&dir)).expect("text");
        assert!(text.contains("other = 1"), "{text}");
        assert_eq!(read(&dir), ["x"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

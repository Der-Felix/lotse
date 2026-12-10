// SPDX-License-Identifier: GPL-3.0-or-later
//! The version that ran last, so that a newer one can say once what is new
//! (a note after an update, as phones show it): `version.toml` of Lotse's
//! state folder (`$XDG_STATE_HOME/lotse`). It is not configuration: without
//! the file the note is shown once more, or never on a first start.

use std::path::{Path, PathBuf};

use crate::document;

const LAST: &str = "last-version";
const HEADER: &str =
    "# The version of Lotse that ran last, for its note of what is new. Lotse writes this file.\n";

pub fn file(state_dir: &Path) -> PathBuf {
    state_dir.join("version.toml")
}

/// A version as "1.7.0", by its numbers; `None` for anything else.
pub fn numbers(version: &str) -> Option<(u32, u32, u32)> {
    let mut parts = version
        .trim()
        .split('.')
        .map(|part| part.parse::<u32>().ok());
    let found = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(found)
}

/// The version that ran last, as the file says; `None` without a file or a
/// version in it. Blocking.
pub fn read(state_dir: &Path) -> Option<String> {
    let text = document::read(&file(state_dir)).ok()??;
    let table = text.parse::<toml::Table>().ok()?;
    let last = table.get(LAST)?.as_str()?;
    numbers(last).map(|_| last.to_owned())
}

/// Notes the version that runs now. Blocking.
pub fn write(state_dir: &Path, version: &str) -> Result<(), String> {
    document::update(&file(state_dir), false, HEADER, |document| {
        document::set(document.as_table_mut(), LAST, version);
        Ok(())
    })
    .map(|_| ())
    .map_err(|problem| problem.to_string())
}

/// Whether Lotse ran here before: its settings, its sessions, or what it
/// keeps in its state folder are there. Versions before 1.7.0 kept no
/// version, so this tells an update from a first start. Blocking.
pub fn used_before(config_dir: &Path, state_dir: &Path) -> bool {
    let own = config_dir.join("lotse");
    [
        own.join("settings.toml"),
        own.join("sessions.toml"),
        own.join("sessions.d"),
        own.join("rdp.d"),
        crate::recent::file(state_dir),
        crate::folds::file(state_dir),
    ]
    .iter()
    .any(|path| path.exists())
}

/// The versions with news to show at this start, oldest first: those of
/// `with_news` after the one that ran last, up to `current`. None at a
/// first start, after the same version or after a newer one.
pub fn due<'a>(
    with_news: &[&'a str],
    last: Option<&str>,
    used_before: bool,
    current: &str,
) -> Vec<&'a str> {
    let Some(now) = numbers(current) else {
        return Vec::new();
    };
    let since = match last.and_then(numbers) {
        Some(last) => last,
        // Before 1.7.0 no version was noted: one that ran before is older.
        None if used_before => (0, 0, 0),
        None => return Vec::new(),
    };
    let mut versions: Vec<(&str, (u32, u32, u32))> = with_news
        .iter()
        .filter_map(|version| numbers(version).map(|n| (*version, n)))
        .filter(|(_, n)| *n > since && *n <= now)
        .collect();
    versions.sort_by_key(|(_, n)| *n);
    versions.into_iter().map(|(version, _)| version).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn versions_are_read_by_their_numbers() {
        assert_eq!(numbers("1.7.0"), Some((1, 7, 0)));
        assert_eq!(numbers(" 1.10.2\n"), Some((1, 10, 2)));
        for wrong in ["", "1.7", "1.7.0.1", "1.7.x", "v1.7.0", "1..0"] {
            assert_eq!(numbers(wrong), None, "{wrong}");
        }
    }

    /// News once after an update, also from a version that noted none;
    /// none at a first start, again or after a downgrade.
    #[test]
    fn news_are_due_after_an_update_only() {
        let known = ["1.8.0", "1.7.0"];
        assert_eq!(due(&known, None, false, "1.7.0"), Vec::<&str>::new());
        assert_eq!(due(&known, None, true, "1.7.0"), ["1.7.0"]);
        assert_eq!(due(&known, Some("1.6.0"), false, "1.7.0"), ["1.7.0"]);
        assert_eq!(
            due(&known, Some("1.7.0"), true, "1.7.0"),
            Vec::<&str>::new()
        );
        assert_eq!(
            due(&known, Some("1.7.0"), true, "1.7.1"),
            Vec::<&str>::new()
        );
        assert_eq!(
            due(&known, Some("1.6.0"), true, "1.8.0"),
            ["1.7.0", "1.8.0"]
        );
        assert_eq!(
            due(&known, Some("1.9.0"), true, "1.8.0"),
            Vec::<&str>::new()
        );
        // What is not a version counts as none.
        assert_eq!(due(&known, Some("old"), true, "1.7.0"), ["1.7.0"]);
        assert_eq!(due(&known, Some("1.6.0"), true, "dev"), Vec::<&str>::new());
    }

    #[test]
    fn the_last_version_is_written_and_read_again() {
        let dir = crate::testdir::TestDir::new("news");
        let state = dir.join("state/lotse");
        let config = dir.join("config");
        assert_eq!(read(&state), None);
        assert!(!used_before(&config, &state));
        write(&state, "1.7.0").expect("write");
        let text = fs::read_to_string(file(&state)).expect("read");
        assert_eq!(text, format!("{HEADER}last-version = \"1.7.0\"\n"));
        assert_eq!(read(&state).as_deref(), Some("1.7.0"));
        write(&state, "1.8.0").expect("write");
        assert_eq!(read(&state).as_deref(), Some("1.8.0"));
        fs::write(file(&state), "last-version = 3\n").expect("write");
        assert_eq!(read(&state), None);
        // Settings or sessions of an earlier run.
        fs::create_dir_all(config.join("lotse")).expect("dir");
        fs::write(config.join("lotse/settings.toml"), "").expect("write");
        assert!(used_before(&config, &state));
    }
}

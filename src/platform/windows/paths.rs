// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders of the user, as Windows has them. Variables of the XDG
//! standard, which tests set, come first.

use std::path::PathBuf;

use gtk::glib;
use lotse_core::platform::Paths;

pub struct SystemPaths;

/// An absolute path from a variable of the environment.
fn from_env(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
}

/// The folder that the program file is in, and the one above it: an
/// installation keeps `bin` and `share` side by side.
fn installed(below: &str) -> PathBuf {
    let program = std::env::current_exe().unwrap_or_default();
    let bin = program.parent().map(PathBuf::from).unwrap_or_default();
    bin.parent().unwrap_or(&bin).join(below)
}

impl Paths for SystemPaths {
    fn home(&self) -> PathBuf {
        glib::home_dir()
    }

    /// Roaming: settings follow the user to other computers of a domain.
    fn config(&self) -> PathBuf {
        from_env("XDG_CONFIG_HOME")
            .or_else(|| from_env("APPDATA"))
            .unwrap_or_else(|| self.home().join("AppData/Roaming"))
    }

    fn cache(&self) -> PathBuf {
        from_env("XDG_CACHE_HOME").unwrap_or_else(std::env::temp_dir)
    }

    /// Local: what belongs to this computer.
    fn state(&self) -> PathBuf {
        from_env("XDG_STATE_HOME")
            .or_else(|| from_env("LOCALAPPDATA"))
            .unwrap_or_else(|| self.home().join("AppData/Local"))
    }

    /// Windows has no such folder; connections are not shared there.
    fn runtime(&self) -> Option<PathBuf> {
        None
    }

    fn locale(&self) -> PathBuf {
        from_env("LOTSE_LOCALEDIR").unwrap_or_else(|| installed("share/locale"))
    }

    fn docs(&self) -> PathBuf {
        from_env("LOTSE_DOCDIR").unwrap_or_else(|| installed("share/doc/lotse/html"))
    }

    /// Windows does not let anybody replace the file of a running program.
    fn own_program(&self) -> PathBuf {
        std::env::current_exe().unwrap_or_else(|_| "lotse.exe".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_absolute_and_runtime_is_missing() {
        let paths = SystemPaths;
        for dir in [paths.config(), paths.cache(), paths.state(), paths.locale()] {
            assert!(dir.is_absolute(), "{}", dir.display());
        }
        assert_eq!(paths.runtime(), None);
        assert!(paths.own_program().is_absolute());
    }
}

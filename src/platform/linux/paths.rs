// SPDX-License-Identifier: GPL-3.0-or-later
//! XDG directories.

use std::path::PathBuf;

use gtk::glib;
use lotse_core::platform::Paths;

pub struct LinuxPaths;

/// The name that every system gives its paths.
pub use LinuxPaths as SystemPaths;

impl Paths for LinuxPaths {
    fn home(&self) -> PathBuf {
        glib::home_dir()
    }

    fn config(&self) -> PathBuf {
        glib::user_config_dir()
    }

    fn cache(&self) -> PathBuf {
        glib::user_cache_dir()
    }

    fn state(&self) -> PathBuf {
        // Not from glib, whose crate has it only for newer versions.
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .unwrap_or_else(|| self.home().join(".local/state"))
    }

    fn runtime(&self) -> Option<PathBuf> {
        // Not from glib, which falls back to the cache directory.
        std::env::var_os("XDG_RUNTIME_DIR")
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
    }

    fn locale(&self) -> PathBuf {
        std::env::var("LOTSE_LOCALEDIR")
            .unwrap_or_else(|_| {
                option_env!("LOTSE_LOCALEDIR")
                    .unwrap_or("/usr/share/locale")
                    .to_owned()
            })
            .into()
    }

    fn docs(&self) -> PathBuf {
        std::env::var("LOTSE_DOCDIR")
            .unwrap_or_else(|_| {
                option_env!("LOTSE_DOCDIR")
                    .unwrap_or("/usr/share/doc/lotse/html")
                    .to_owned()
            })
            .into()
    }

    fn own_program(&self) -> PathBuf {
        "/proc/self/exe".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run with: scripts/ui-test.sh, which sets a throwaway environment.
    #[test]
    #[ignore = "needs the environment of scripts/ui-test.sh"]
    fn paths_follow_the_environment() {
        let home = PathBuf::from(std::env::var_os("HOME").expect("HOME"));
        assert_eq!(LinuxPaths.home(), home);
        assert_eq!(LinuxPaths.config(), home.join(".config"));
        assert_eq!(LinuxPaths.cache(), home.join(".cache"));
        assert_eq!(LinuxPaths.state(), home.join(".local/state"));
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        assert!(runtime.is_some());
        assert_eq!(LinuxPaths.runtime(), runtime);
        let locale = std::env::var_os("LOTSE_LOCALEDIR").map(PathBuf::from);
        assert_eq!(Some(LinuxPaths.locale()), locale);
        // Not the path of the file, which an update may replace.
        assert_eq!(LinuxPaths.own_program(), PathBuf::from("/proc/self/exe"));
        // SAFETY: the test runs alone in its process.
        unsafe { std::env::set_var("XDG_RUNTIME_DIR", "") };
        assert_eq!(LinuxPaths.runtime(), None);
        // SAFETY: as above.
        unsafe { std::env::remove_var("XDG_RUNTIME_DIR") };
        assert_eq!(LinuxPaths.runtime(), None);
    }
}

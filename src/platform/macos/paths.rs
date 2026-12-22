// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders of Lotse, the same as on Linux: `~/.config/lotse` and so on, as
//! the documentation names them, not `~/Library`.

use std::path::PathBuf;

use gtk::glib;
use lotse_core::platform::Paths;

pub struct SystemPaths;

impl SystemPaths {
    /// A folder of the app bundle (`Lotse.app/Contents/Resources/NAME`), if
    /// this program is in one.
    fn resources(name: &str) -> Option<PathBuf> {
        let program = std::env::current_exe().ok()?;
        let contents = program.parent()?.parent()?;
        Some(contents.join("Resources").join(name)).filter(|dir| dir.is_dir())
    }

    /// The variable, else the bundle, else the folder of the build.
    fn data(variable: &str, bundled: &str, built: Option<&str>, usual: &str) -> PathBuf {
        std::env::var_os(variable)
            .map(PathBuf::from)
            .or_else(|| Self::resources(bundled))
            .unwrap_or_else(|| built.unwrap_or(usual).into())
    }
}

impl Paths for SystemPaths {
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
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .unwrap_or_else(|| self.home().join(".local/state"))
    }

    /// macOS has no XDG_RUNTIME_DIR, and its own folder for temporary files
    /// (`/var/folders/...`) is too long for the path of a control socket.
    /// `/tmp` is cleared of what is some days old. So a short folder of the
    /// user; what an ended run left there goes at the next start.
    fn runtime(&self) -> Option<PathBuf> {
        std::env::var_os("XDG_RUNTIME_DIR")
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
            .or_else(|| Some(self.home().join(".cache/run")))
    }

    fn locale(&self) -> PathBuf {
        let built = option_env!("LOTSE_LOCALEDIR");
        Self::data(
            "LOTSE_LOCALEDIR",
            "locale",
            built,
            "/usr/local/share/locale",
        )
    }

    fn docs(&self) -> PathBuf {
        let built = option_env!("LOTSE_DOCDIR");
        Self::data(
            "LOTSE_DOCDIR",
            "doc",
            built,
            "/usr/local/share/doc/lotse/html",
        )
    }

    fn own_program(&self) -> PathBuf {
        std::env::current_exe().unwrap_or_else(|_| "lotse".into())
    }
}

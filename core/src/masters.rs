// SPDX-License-Identifier: GPL-3.0-or-later
//! Which tabs use which shared ssh connection ("master"), by its control path.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// What became known about a tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    Path(PathBuf),
    /// It shares no connection.
    NotShared,
    /// It could not be found out: the tab may use any.
    Unclear,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tab {
    /// Opening, or its path is not known yet.
    Unknown {
        open: bool,
    },
    /// Will not become known.
    Unclear,
    Uses(PathBuf),
    /// Its process ended and the tab stays, to start again: it holds its
    /// master no longer (GitHub issue 5).
    Idle(PathBuf),
}

#[derive(Debug, Default)]
pub struct Masters {
    next: u64,
    tabs: BTreeMap<u64, Tab>,
    /// No tab is left; waiting until it is certain that none is about to come.
    ended: BTreeSet<PathBuf>,
}

impl Masters {
    /// A tab that is about to open.
    pub fn add(&mut self) -> u64 {
        self.next += 1;
        self.tabs.insert(self.next, Tab::Unknown { open: true });
        self.next
    }

    /// A tab that gave up before its path was known (`Found::NotShared`)
    /// tries again: from here on no master ends that it might use. A tab
    /// that is still known stays as it is.
    pub fn again(&mut self, id: u64) {
        self.tabs.entry(id).or_insert(Tab::Unknown { open: true });
    }

    /// Returns the masters to end now.
    pub fn resolved(&mut self, id: u64, found: Found) -> Vec<PathBuf> {
        match (self.tabs.remove(&id), found) {
            (Some(Tab::Unknown { open: true }), Found::Path(path)) => {
                self.tabs.insert(id, Tab::Uses(path));
            }
            (Some(Tab::Unknown { open: true }), Found::Unclear) => {
                self.tabs.insert(id, Tab::Unclear);
            }
            (Some(Tab::Unknown { open: false }), Found::Path(path)) => {
                self.ended.insert(path);
            }
            _ => {}
        }
        self.due()
    }

    /// A tab was closed. Returns the masters to end now.
    pub fn closed(&mut self, id: u64) -> Vec<PathBuf> {
        match self.tabs.remove(&id) {
            Some(Tab::Uses(path)) => {
                self.ended.insert(path);
            }
            Some(Tab::Unknown { .. }) => {
                self.tabs.insert(id, Tab::Unknown { open: false });
            }
            // An idle tab let go of its master when its process ended.
            Some(Tab::Unclear | Tab::Idle(_)) | None => {}
        }
        self.due()
    }

    /// The process of a tab ended; the tab stays and may start it again.
    /// Returns the masters to end now: a master without a running process
    /// in any tab ends, so that the next login is a whole one again.
    pub fn idle(&mut self, id: u64) -> Vec<PathBuf> {
        if let Some(tab) = self.tabs.get_mut(&id) {
            if let Tab::Uses(path) = tab {
                let path = path.clone();
                self.ended.insert(path.clone());
                *tab = Tab::Idle(path);
            }
        }
        self.due()
    }

    /// An idle tab starts its process again, with the same control path:
    /// from here on its master does not end, or the next one it starts.
    pub fn resumed(&mut self, id: u64) {
        if let Some(tab) = self.tabs.get_mut(&id) {
            if let Tab::Idle(path) = tab {
                *tab = Tab::Uses(path.clone());
            }
        }
    }

    /// All tabs are gone.
    pub fn clear(&mut self) {
        self.tabs.clear();
        self.ended.clear();
    }

    /// All that are known.
    pub fn all(&self) -> Vec<PathBuf> {
        let used = self.tabs.values().filter_map(|tab| match tab {
            Tab::Uses(path) => Some(path.clone()),
            Tab::Unknown { .. } | Tab::Unclear | Tab::Idle(_) => None,
        });
        let all: BTreeSet<_> = used.chain(self.ended.iter().cloned()).collect();
        all.into_iter().collect()
    }

    /// The master of an open tab, once it is known.
    pub fn path(&self, id: u64) -> Option<&PathBuf> {
        match self.tabs.get(&id) {
            Some(Tab::Uses(path)) => Some(path),
            _ => None,
        }
    }

    /// Whether the path of some open tab is not known.
    pub fn is_waiting(&self) -> bool {
        let unknown = |tab: &Tab| matches!(tab, Tab::Unknown { open: true } | Tab::Unclear);
        self.tabs.values().any(unknown)
    }

    fn due(&mut self) -> Vec<PathBuf> {
        // Such a tab may be using any of them.
        if self.is_waiting() {
            return Vec::new();
        }
        let tabs = &self.tabs;
        let ended = std::mem::take(&mut self.ended);
        ended
            .into_iter()
            .filter(|path| {
                !tabs
                    .values()
                    .any(|t| matches!(t, Tab::Uses(p) if p == path))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> Found {
        Found::Path(PathBuf::from(name))
    }

    #[test]
    fn a_master_ends_with_its_last_tab() {
        let mut masters = Masters::default();
        let (a, b, c) = (masters.add(), masters.add(), masters.add());
        for (tab, name) in [(a, "/x"), (b, "/x"), (c, "/y")] {
            assert!(masters.resolved(tab, path(name)).is_empty());
        }
        assert_eq!(masters.all(), [PathBuf::from("/x"), "/y".into()]);
        assert!(masters.closed(a).is_empty());
        assert_eq!(masters.closed(c), [PathBuf::from("/y")]);
        assert_eq!(masters.closed(b), [PathBuf::from("/x")]);
        assert!(masters.closed(b).is_empty() && masters.all().is_empty());
    }

    #[test]
    fn a_master_ends_when_no_tab_runs_on_it() {
        let mut masters = Masters::default();
        let (a, b) = (masters.add(), masters.add());
        for tab in [a, b] {
            assert!(masters.resolved(tab, path("/x")).is_empty());
        }
        // The process of one tab ended: the other one still runs on it.
        assert!(masters.idle(a).is_empty());
        assert_eq!(masters.path(a), None);
        assert_eq!(masters.idle(b), [PathBuf::from("/x")]);
        assert!(masters.all().is_empty());
        // Started again: the next master of the same path is held, and
        // closing an idle tab ends nothing that was let go of already.
        masters.resumed(a);
        assert_eq!(masters.path(a), Some(&PathBuf::from("/x")));
        assert!(masters.closed(b).is_empty());
        assert_eq!(masters.all(), [PathBuf::from("/x")]);
        assert_eq!(masters.idle(a), [PathBuf::from("/x")]);
        // Resumed twice, and a tab that is not known.
        masters.resumed(a);
        masters.resumed(a);
        masters.resumed(99);
        assert_eq!(masters.closed(a), [PathBuf::from("/x")]);
        assert!(masters.idle(a).is_empty() && masters.all().is_empty());
    }

    #[test]
    fn an_idle_tab_ends_nothing_while_another_is_not_known() {
        let mut masters = Masters::default();
        let a = masters.add();
        assert!(masters.resolved(a, path("/x")).is_empty());
        let b = masters.add();
        // b might be using /x.
        assert!(masters.idle(a).is_empty());
        assert_eq!(masters.resolved(b, path("/y")), [PathBuf::from("/x")]);
    }

    #[test]
    fn a_tab_that_is_still_opening_holds_everything_back() {
        let mut masters = Masters::default();
        let a = masters.add();
        masters.resolved(a, path("/x"));
        let b = masters.add();
        assert!(masters.closed(a).is_empty());
        assert_eq!(masters.all(), [PathBuf::from("/x")]);
        // It turns out to use the same one.
        assert!(masters.resolved(b, path("/x")).is_empty());
        assert_eq!(masters.closed(b), [PathBuf::from("/x")]);
        // Or none at all.
        let a = masters.add();
        masters.resolved(a, path("/x"));
        let b = masters.add();
        assert!(masters.closed(a).is_empty());
        assert_eq!(masters.resolved(b, Found::NotShared), [PathBuf::from("/x")]);
    }

    #[test]
    fn a_tab_that_gave_up_holds_nothing_back_until_it_tries_again() {
        let mut masters = Masters::default();
        let a = masters.add();
        masters.resolved(a, path("/x"));
        let b = masters.add();
        // b gave up before it knew its connection: a may end its master.
        assert!(masters.resolved(b, Found::NotShared).is_empty());
        let c = masters.add();
        masters.resolved(c, path("/y"));
        masters.again(b);
        // b tries again: nothing ends while it is unknown.
        assert!(masters.closed(c).is_empty());
        assert_eq!(masters.resolved(b, path("/x")), [PathBuf::from("/y")]);
        // Again on a known tab changes nothing.
        masters.again(b);
        assert!(masters.closed(a).is_empty());
        assert_eq!(masters.closed(b), [PathBuf::from("/x")]);
    }

    #[test]
    fn a_tab_closed_before_its_path_was_known() {
        let mut masters = Masters::default();
        let a = masters.add();
        assert!(masters.closed(a).is_empty());
        assert_eq!(masters.resolved(a, path("/x")), [PathBuf::from("/x")]);
        let (a, b) = (masters.add(), masters.add());
        masters.resolved(b, path("/x"));
        masters.closed(a);
        assert!(masters.resolved(a, path("/x")).is_empty());
        assert_eq!(masters.closed(b), [PathBuf::from("/x")]);
    }

    /// Asking ssh can fail. Then nothing ends that the tab could be using.
    #[test]
    fn a_tab_that_stays_unclear_holds_everything_back() {
        let mut masters = Masters::default();
        let (a, b) = (masters.add(), masters.add());
        masters.resolved(a, path("/x"));
        assert!(masters.resolved(b, Found::Unclear).is_empty());
        assert!(masters.closed(a).is_empty() && masters.is_waiting());
        assert_eq!(masters.closed(b), [PathBuf::from("/x")]);
        // Closed first.
        let (a, b) = (masters.add(), masters.add());
        masters.resolved(a, path("/x"));
        masters.closed(b);
        assert!(masters.resolved(b, Found::Unclear).is_empty());
        assert_eq!(masters.closed(a), [PathBuf::from("/x")]);
    }

    #[test]
    fn nothing_is_left_after_clearing() {
        let mut masters = Masters::default();
        let (a, b) = (masters.add(), masters.add());
        masters.resolved(a, path("/x"));
        masters.clear();
        assert!(masters.resolved(b, path("/y")).is_empty());
        assert!(masters.closed(b).is_empty() && masters.all().is_empty());
    }

    #[test]
    fn the_path_of_a_tab_is_known_while_it_is_open() {
        let mut masters = Masters::default();
        let (a, b, c) = (masters.add(), masters.add(), masters.add());
        assert_eq!(masters.path(a), None);
        masters.resolved(a, path("/x"));
        masters.resolved(b, Found::Unclear);
        masters.resolved(c, Found::NotShared);
        assert_eq!(masters.path(a), Some(&PathBuf::from("/x")));
        assert_eq!((masters.path(b), masters.path(c)), (None, None));
        masters.closed(a);
        assert_eq!(masters.path(a), None);
    }
}

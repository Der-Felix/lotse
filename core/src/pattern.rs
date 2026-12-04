// SPDX-License-Identifier: GPL-3.0-or-later
//! Shell-style patterns as used by ssh_config for Host lines and Include paths.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// Matches `*` and `?`, and with `classes` also `[...]` sets.
pub fn matches(pattern: &str, text: &str, classes: bool) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    // Iterative with one backtracking point, so the cost stays bounded.
    let (mut p, mut t) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        let step = match pattern.get(p) {
            Some('*') => {
                star = Some((p, t));
                p += 1;
                continue;
            }
            Some('?') => Some(p + 1),
            Some('[') if classes => match set(&pattern, p, text[t]) {
                Some((end, true)) => Some(end),
                Some((_, false)) => None,
                // An unterminated set is an ordinary character.
                None => (text[t] == '[').then_some(p + 1),
            },
            Some(&c) if c == text[t] => Some(p + 1),
            _ => None,
        };
        match (step, star) {
            (Some(next), _) => {
                p = next;
                t += 1;
            }
            (None, Some((star_p, star_t))) => {
                star = Some((star_p, star_t + 1));
                p = star_p + 1;
                t = star_t + 1;
            }
            (None, None) => return false,
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

/// Evaluates the set starting at `start`; returns its end and the result.
fn set(pattern: &[char], start: usize, c: char) -> Option<(usize, bool)> {
    let mut i = start + 1;
    let negate = matches!(pattern.get(i), Some('!' | '^'));
    if negate {
        i += 1;
    }
    let first = i;
    let mut found = false;
    loop {
        let low = *pattern.get(i)?;
        if low == ']' && i > first {
            return Some((i + 1, found != negate));
        }
        match (pattern.get(i + 1), pattern.get(i + 2)) {
            (Some('-'), Some(&high)) if high != ']' => {
                found |= (low..=high).contains(&c);
                i += 3;
            }
            _ => {
                found |= low == c;
                i += 1;
            }
        }
    }
}

/// Expands wildcards in an absolute path roughly like glob(7): sorted by
/// bytes, leading dots only match explicitly. Character classes such as
/// `[[:alpha:]]` and backslash escapes are not supported. Each examined directory
/// entry is taken from `budget`; nothing more is read once it is used up.
pub fn expand(path: &Path, budget: &mut usize) -> Vec<PathBuf> {
    let mut found = vec![PathBuf::new()];
    for component in path.components() {
        let name = match component {
            Component::Normal(name) => name,
            other => {
                for p in &mut found {
                    p.push(other.as_os_str());
                }
                continue;
            }
        };
        let pattern = match name.to_str() {
            Some(text) if text.contains(['*', '?', '[']) => text,
            _ => {
                for p in &mut found {
                    p.push(name);
                }
                continue;
            }
        };
        let mut next = Vec::new();
        for dir in found {
            if *budget == 0 {
                break;
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.filter_map(Result::ok) {
                if *budget == 0 {
                    break;
                }
                *budget -= 1;
                let file_name = entry.file_name();
                // Names that are not UTF-8 cannot match a textual pattern.
                let Some(name) = file_name.to_str() else {
                    continue;
                };
                if name.starts_with('.') && !pattern.starts_with('.') {
                    continue;
                }
                if matches(pattern, name, true) {
                    next.push(dir.join(name));
                }
            }
        }
        next.sort();
        found = next;
    }
    found.retain(|p| p.exists());
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcards() {
        assert!(matches("*.conf", "10-a.conf", true));
        assert!(!matches("*.conf", "10-a.conf.bak", true));
        assert!(matches("a?c*", "abc", true));
        assert!(matches("[0-9]x", "7x", true));
        assert!(!matches("[!0-9]x", "7x", true));
        assert!(matches("[ab", "[ab", true));
        assert!(!matches("", "a", true));
        // Must finish quickly in spite of many stars.
        assert!(!matches(&"*a".repeat(200), &"a".repeat(199), false));
    }

    #[test]
    fn host_patterns_know_no_sets() {
        assert!(!matches("[a]", "a", false));
        assert!(matches("[a]", "[a]", false));
    }
}

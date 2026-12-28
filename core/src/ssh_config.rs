// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only parser for ~/.ssh/config, limited to what the session tree needs:
//! host aliases and a few descriptive options. Connection settings are always
//! resolved by ssh itself.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::files;
use crate::i18n::gettext;
use crate::pattern;

/// Include depth limit, the same value OpenSSH uses.
const MAX_DEPTH: usize = 16;
const MAX_FILE_SIZE: u64 = 1024 * 1024;
/// Limits for one load, so that Include fan-out stays bounded.
pub const MAX_FILES: usize = 2000;
const MAX_GLOB_ENTRIES: usize = 10_000;
const MAX_PROBLEMS: usize = 50;

/// A concrete (non-wildcard) alias from a `Host` line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SshHost {
    pub alias: String,
    /// The name as the user typed it, of a session of Lotse whose name is
    /// not one word (GitHub issue 59); empty where the alias is the name.
    pub title: String,
    /// Further names of the same `Host` line that first came up there, as
    /// in `Host db.example.org db`: one session, shown by its first name
    /// (GitHub issue 4).
    pub also: Vec<String>,
    pub hostname: Option<String>,
    pub user: Option<String>,
    pub port: Option<String>,
}

impl SshHost {
    /// The name that Lotse shows.
    pub fn shown(&self) -> &str {
        if self.title.is_empty() {
            &self.alias
        } else {
            &self.title
        }
    }

    /// Every name of the session, the alias first.
    pub fn names(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.alias).chain(&self.also)
    }

    /// Whether `name` is one of its names.
    pub fn is_named(&self, name: &str) -> bool {
        self.names().any(|n| n == name)
    }
}

/// Parse result. Problems are reported instead of failing the whole parse.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SshConfig {
    pub hosts: Vec<SshHost>,
    pub problems: Vec<String>,
}

/// Parses `ssh_dir`/config. A missing file yields an empty result. `home` is
/// used to expand `~` in Include paths.
pub fn load(ssh_dir: &Path, home: &Path) -> SshConfig {
    let mut parser = Parser {
        ssh_dir,
        home,
        config: SshConfig::default(),
        index: HashMap::new(),
        stack: Vec::new(),
        files: 0,
        glob_budget: MAX_GLOB_ENTRIES,
    };
    let main = ssh_dir.join("config");
    match main.try_exists() {
        Ok(false) => {}
        Ok(true) => parser.file(&main, &Scope::default()),
        Err(err) => parser.problem(&main, &err.to_string()),
    }
    parser.config
}

/// The conditions under which a line takes effect.
#[derive(Clone, Default)]
struct Scope {
    /// Host pattern lists that must all match: enclosing Include levels, then
    /// the current Host line.
    patterns: Vec<Vec<String>>,
    /// Inside a Match block, whose condition is not evaluated.
    matched: bool,
    /// Hosts that options here are assigned to.
    hosts: Vec<usize>,
}

/// Whether ssh would reach a place inside the pattern lists `outer` for `alias`.
fn admits(matched: bool, outer: &[Vec<String>], alias: &str) -> bool {
    !matched && outer.iter().all(|list| list_matches(list, alias))
}

/// Host line semantics: some pattern matches and no negated one does.
fn list_matches(list: &[String], alias: &str) -> bool {
    let hit = |p: &str| pattern::matches(p, alias, false);
    list.iter().any(|p| !p.starts_with('!') && hit(p))
        && !list.iter().any(|p| p.strip_prefix('!').is_some_and(hit))
}

struct Parser<'a> {
    ssh_dir: &'a Path,
    home: &'a Path,
    config: SshConfig,
    index: HashMap<String, usize>,
    stack: Vec<PathBuf>,
    files: usize,
    glob_budget: usize,
}

impl Parser<'_> {
    fn problem(&mut self, path: &Path, message: &str) {
        if self.config.problems.len() < MAX_PROBLEMS {
            self.config
                .problems
                .push(printable(&format!("{}: {message}", path.display())));
        }
    }

    fn file(&mut self, path: &Path, outer: &Scope) {
        if self.stack.len() >= MAX_DEPTH {
            self.problem(path, &gettext("too many nested Include levels"));
            return;
        }
        if self.files >= MAX_FILES {
            self.problem(path, &gettext("too many included files"));
            return;
        }
        self.files += 1;
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        if self.stack.contains(&canonical) {
            self.problem(path, &gettext("the file includes itself"));
            return;
        }
        let text = match read_regular(path) {
            Ok(text) => text,
            Err(err) => return self.problem(path, &err),
        };
        self.stack.push(canonical);
        let mut scope = outer.clone();
        for line in text.lines() {
            match split_line(line) {
                Ok(Some((keyword, args))) => {
                    self.directive(path, &keyword, &args, outer, &mut scope);
                }
                Ok(None) => {}
                Err(()) => {
                    self.problem(path, &gettext("unterminated quote"));
                    // Later options must not land on the previous host.
                    scope.hosts.clear();
                }
            }
        }
        self.stack.pop();
    }

    fn directive(
        &mut self,
        path: &Path,
        keyword: &str,
        args: &[String],
        outer: &Scope,
        scope: &mut Scope,
    ) {
        match keyword {
            "host" => {
                *scope = outer.clone();
                scope.patterns.push(args.to_vec());
                scope.hosts = self.add_hosts(args, scope);
            }
            "match" => {
                *scope = outer.clone();
                // `Match all` is the usual way back to the outer scope.
                let all = args.len() == 1 && args[0].eq_ignore_ascii_case("all");
                scope.matched |= !all;
                scope.hosts.clear();
            }
            "include" => {
                for pattern in args {
                    for file in self.include_paths(path, pattern) {
                        // ssh skips directories that a wildcard matched.
                        if file.is_dir() {
                            continue;
                        }
                        // The file inherits this scope; its own Host lines end
                        // with it.
                        self.file(&file, scope);
                    }
                }
            }
            "hostname" | "user" | "port" => {
                let Some(value) = args.first().filter(|v| is_clean(v)) else {
                    return;
                };
                for &i in &scope.hosts {
                    let host = &mut self.config.hosts[i];
                    let slot = match keyword {
                        "hostname" => &mut host.hostname,
                        "user" => &mut host.user,
                        _ => &mut host.port,
                    };
                    // ssh uses the first value it finds.
                    slot.get_or_insert_with(|| value.clone());
                }
            }
            _ => {}
        }
    }

    fn add_hosts(&mut self, patterns: &[String], scope: &Scope) -> Vec<usize> {
        let mut indices = Vec::new();
        // The session of the first name that is new in this line.
        let mut first_new: Option<usize> = None;
        let negated: Vec<&str> = patterns
            .iter()
            .filter_map(|p| p.strip_prefix('!'))
            .collect();
        let outer = &scope.patterns[..scope.patterns.len().saturating_sub(1)];
        for alias in patterns {
            // Names starting with "-" could be mistaken for ssh options.
            if alias.is_empty()
                || alias.contains(['*', '?', '!'])
                || alias.starts_with('-')
                || alias.contains(char::is_whitespace)
                || !is_clean(alias)
                // ssh would split these into user and host, or parse a URL.
                || alias.contains('@')
                || alias.starts_with("ssh://")
                || alias.contains(char::REPLACEMENT_CHARACTER)
                || negated.iter().any(|p| pattern::matches(p, alias, false))
                || !admits(scope.matched, outer, alias)
            {
                continue;
            }
            if let Some(&known) = self.index.get(alias) {
                // A further name alone: its options are not those of the
                // session, which ssh reaches by the first name.
                let first = &self.config.hosts[known].alias;
                let reached = first == alias
                    || (list_matches(patterns, first) && admits(scope.matched, outer, first));
                if reached && !indices.contains(&known) {
                    indices.push(known);
                }
                continue;
            }
            // Further new names join the first new one; names known from an
            // earlier line keep their own session.
            if let Some(index) = first_new {
                self.config.hosts[index].also.push(alias.clone());
                self.index.insert(alias.clone(), index);
                continue;
            }
            let index = self.config.hosts.len();
            self.config.hosts.push(SshHost {
                alias: alias.clone(),
                ..SshHost::default()
            });
            self.index.insert(alias.clone(), index);
            first_new = Some(index);
            indices.push(index);
        }
        indices
    }

    fn include_paths(&mut self, from: &Path, pattern: &str) -> Vec<PathBuf> {
        if self.files >= MAX_FILES || self.glob_budget == 0 {
            return Vec::new();
        }
        let path = match pattern.strip_prefix("~/") {
            Some(rest) => self.home.join(rest),
            None if pattern.starts_with('~') => {
                let text = gettext("unsupported Include path {path}").replace("{path}", pattern);
                self.problem(from, &text);
                return Vec::new();
            }
            // Relative paths in a user configuration are relative to ~/.ssh.
            None => self.ssh_dir.join(pattern),
        };
        let paths = pattern::expand(&path, &mut self.glob_budget);
        if self.glob_budget == 0 {
            self.problem(from, &gettext("too many files to search for Include"));
        }
        paths
    }
}

fn is_clean(text: &str) -> bool {
    !text.chars().any(char::is_control)
}

/// Replaces control characters, so that a string is safe to show in GTK.
pub fn printable(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() && c != '\n' {
                '\u{fffd}'
            } else {
                c
            }
        })
        .collect()
}

/// Reads a regular file of limited size, so that a FIFO or device in an
/// Include cannot block or exhaust memory.
pub fn read_regular(path: &Path) -> Result<String, String> {
    read_regular_bytes(path).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

/// The same, as the bytes that are in the file.
pub fn read_regular_bytes(path: &Path) -> Result<Vec<u8>, String> {
    // Non-blocking open: a FIFO must not stall the load before the type check.
    let file = files::open_without_blocking(path).map_err(|e| e.to_string())?;
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err(gettext("not a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE_SIZE {
        return Err(gettext("the file is too large"));
    }
    Ok(bytes)
}

pub(crate) type Line = Option<(String, Vec<String>)>;

/// Splits a line into a lower-case keyword and its arguments, following the
/// ssh_config rules: optional `=`, single and double quotes, backslash escapes
/// and `#` comments. Unterminated quotes are an error, as in ssh.
pub(crate) fn split_line(line: &str) -> Result<Line, ()> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let (keyword, rest) = match line.strip_prefix('"') {
        Some(inner) => inner.split_once('"').ok_or(())?,
        None => {
            let end = line
                .find(|c: char| c.is_whitespace() || c == '=')
                .unwrap_or(line.len());
            line.split_at(end)
        }
    };
    let keyword = keyword.to_ascii_lowercase();
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest);

    let mut args = Vec::new();
    let mut current: Option<String> = None;
    let mut quote: Option<char> = None;
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let next = chars.peek().copied();
                let escaped = match next {
                    Some('"' | '\'' | '\\') => next,
                    Some(' ') if quote.is_none() => next,
                    _ => None,
                };
                if escaped.is_some() {
                    chars.next();
                }
                current
                    .get_or_insert_default()
                    .push(escaped.unwrap_or('\\'));
            }
            '"' | '\'' if quote == Some(c) => quote = None,
            '"' | '\'' if quote.is_none() => {
                quote = Some(c);
                current.get_or_insert_default();
            }
            ' ' | '\t' if quote.is_none() => args.extend(current.take()),
            '#' if quote.is_none() && current.is_none() => break,
            c => current.get_or_insert_default().push(c),
        }
    }
    if quote.is_some() {
        return Err(());
    }
    args.extend(current);
    Ok(Some((keyword, args)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> SshConfig {
        let home = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures")
            .join(name);
        load(&home.join(".ssh"), &home)
    }

    fn aliases(config: &SshConfig) -> Vec<&str> {
        config.hosts.iter().map(|h| h.alias.as_str()).collect()
    }

    #[test]
    fn basic_file() {
        let config = fixture("basic");
        assert_eq!(aliases(&config), ["web1", "db1", "quoted", "eq"]);
        assert_eq!(config.problems, Vec::<String>::new());
        let web = &config.hosts[0];
        assert_eq!(web.hostname.as_deref(), Some("192.0.2.10"));
        assert_eq!(web.user.as_deref(), Some("admin"));
        assert_eq!(web.port.as_deref(), Some("2222"));
        // Both names of one Host line are one session; the pattern is none.
        assert_eq!(config.hosts[1].also, ["db2"]);
        assert!(config.hosts[1].user.is_some());
        assert_eq!(config.hosts[3].hostname.as_deref(), Some("192.0.2.30"));
        // The Match block at the end changes no host.
        assert_eq!(config.hosts[3].user, None);
    }

    #[test]
    fn names_of_one_host_line_are_one_session() {
        let dir = crate::testdir::TestDir::new("names");
        let text = "Host a.example.org a\n  User one\n\
                    Host b a.example.org c\n  HostName 192.0.2.2\n\
                    Host d d e\n\
                    Host e\n  Port 2200\n";
        std::fs::write(dir.join("config"), text).expect("write");
        let config = load(&dir, &dir);
        let shown: Vec<(&str, Vec<&str>)> = config
            .hosts
            .iter()
            .map(|h| {
                (
                    h.alias.as_str(),
                    h.also.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        // A name known from an earlier line keeps its session; the new ones
        // of a line join the first new one.
        assert_eq!(
            shown,
            [
                ("a.example.org", vec!["a"]),
                ("b", vec!["c"]),
                ("d", vec!["e"]),
            ]
        );
        // The options of a line reach every session that it names.
        let a = &config.hosts[0];
        assert_eq!(
            (a.user.as_deref(), a.hostname.as_deref()),
            (Some("one"), Some("192.0.2.2"))
        );
        assert_eq!(config.hosts[1].hostname.as_deref(), Some("192.0.2.2"));
        // A block of a further name alone: `ssh d` does not reach it.
        assert_eq!(config.hosts[2].port, None);
    }

    #[test]
    fn repeated_blocks_merge_and_negation_is_respected() {
        let config = fixture("merge");
        assert_eq!(aliases(&config), ["a", "sq", "kept", "viaall"]);
        assert_eq!(config.hosts[0].hostname.as_deref(), Some("192.0.2.1"));
        assert_eq!(config.hosts[0].user.as_deref(), Some("late"));
    }

    #[test]
    fn includes() {
        let config = fixture("include");
        // "nested" is listed under Host main only if "main" matches it: ssh
        // would never reach that block for `ssh nested`.
        assert_eq!(aliases(&config), ["alpha", "beta", "home-host", "main"]);
        assert_eq!(config.problems, Vec::<String>::new());
        let main = &config.hosts[3];
        // From the top of the included file, then from after the Include.
        assert_eq!(main.hostname.as_deref(), Some("192.0.2.99"));
        assert_eq!(main.user.as_deref(), Some("root"));
        assert_eq!(main.port, None);
    }

    #[test]
    fn include_loop_is_reported() {
        let config = fixture("loop");
        assert_eq!(aliases(&config), ["first"]);
        assert_eq!(config.problems.len(), 1);
        assert!(config.problems[0].contains("includes itself"));
    }

    #[test]
    fn hostile_names_are_skipped() {
        assert_eq!(aliases(&fixture("hostile")), ["good"]);
    }

    #[test]
    fn include_fan_out_is_bounded() {
        let dir = crate::testdir::TestDir::new("fan");
        let mut text = String::new();
        for i in 0..30 {
            text.push_str(&format!("Include f{i}\n"));
            let next = (0..30).fold(String::new(), |s, j| {
                s + &format!(
                    "Include f{j}
"
                )
            });
            std::fs::write(dir.join(format!("f{i}")), next).expect("write");
        }
        std::fs::write(dir.join("config"), text).expect("write");
        let config = load(&dir, &dir);
        assert!(config.problems.len() <= MAX_PROBLEMS);
        assert!(
            config
                .problems
                .iter()
                .any(|p| p.contains("includes itself") || p.contains("too many"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn strange_file_names_do_not_panic() {
        use std::os::unix::ffi::OsStrExt;
        let dir = crate::testdir::TestDir::new("name");
        let odd = std::ffi::OsStr::from_bytes(b"x\xff.conf");
        match std::fs::write(dir.join(odd), "Host odd\n") {
            Ok(()) => {}
            // APFS of macOS takes only names in UTF-8 and refuses this one;
            // the rest of the test still runs there.
            Err(_) if cfg!(target_os = "macos") => {}
            Err(err) => panic!("write: {err}"),
        }
        std::fs::write(dir.join("y.conf"), "Host y\nHostName a\0b\n").expect("write");
        std::fs::write(dir.join("config"), "Include *.conf\n").expect("write");
        let config = load(&dir, &dir);
        assert_eq!(aliases(&config), ["y"]);
        assert_eq!(config.hosts[0].hostname, None);
    }

    #[test]
    fn missing_configuration_is_empty() {
        assert_eq!(fixture("does-not-exist"), SshConfig::default());
    }

    #[cfg(unix)]
    #[test]
    fn special_files_are_refused() {
        assert!(read_regular(Path::new("/dev/zero")).is_err());
        let dir = crate::testdir::TestDir::new("fifo");
        let fifo = dir.join("fifo");
        let c_path = std::ffi::CString::new(fifo.to_string_lossy().as_bytes()).expect("path");
        // SAFETY: valid NUL-terminated path.
        assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0);
        let result = read_regular(&fifo);
        std::fs::remove_file(&fifo).expect("cleanup");
        assert!(result.is_err());
    }

    #[test]
    fn line_splitting() {
        let some = |k: &str, a: &[&str]| {
            Ok(Some((
                k.to_owned(),
                a.iter().map(|s| s.to_string()).collect(),
            )))
        };
        assert_eq!(split_line("  # comment"), Ok(None));
        assert_eq!(
            split_line("Host = a \"b c\" 'd e' # trailing"),
            some("host", &["a", "b c", "d e"])
        );
        assert_eq!(split_line("Port=22"), some("port", &["22"]));
        assert_eq!(split_line("\"Host\" q"), some("host", &["q"]));
        assert_eq!(split_line(r"Host a\ b"), some("host", &["a b"]));
        assert_eq!(split_line("Host \"open"), Err(()));
    }
}

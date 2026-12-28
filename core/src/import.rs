// SPDX-License-Identifier: GPL-3.0-or-later
//! What an import brings, from MobaXterm or from a file that Lotse exported,
//! and how it is written: into the same plain files as a session of the
//! dialog, through `store::save`. A name that is taken is skipped, renamed
//! or replaced, as the user chooses for each session; skipping is the
//! default. Nothing is written into ~/.ssh/config beyond the Include line
//! that every SSH session of Lotse needs.

use std::path::{Path, PathBuf};

use crate::extras::Icon;
use crate::i18n::gettext;
use crate::manage::{self, Target};
use crate::plain;
use crate::rdp::profile::{self, same_name};
use crate::sessions::{self, Node};
use crate::ssh_config;
use crate::store::{self, Field, Include, Kind, NewSession, Outcome};
use crate::tunnels::{self, Change, Saved};

/// A session that can be imported.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Candidate {
    /// Its line in the file, for the report.
    pub line: Option<usize>,
    pub session: NewSession,
    /// Tunnels kept for an SSH session; the name of the session in them is
    /// the one it gets.
    pub tunnels: Vec<Saved>,
    /// What the user should know: renamed, left out.
    pub notes: Vec<String>,
    /// What the file says about its jump hosts or SSH gateway, as notes;
    /// they go when the import changes them.
    pub way_notes: Vec<String>,
    /// Why the jump hosts or the SSH gateway of the file cannot be used:
    /// then the session has none, and is imported only where the import
    /// removes or replaces them.
    pub way_problem: Option<String>,
}

/// What an import does with the jump hosts of SSH sessions and the SSH
/// gateways of RDP and VNC sessions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Way {
    /// As the file says.
    #[default]
    AsInFile,
    /// None, for every session.
    Remove,
    /// These stations, in their order, for every session.
    Replace(Vec<String>),
}

impl Candidate {
    /// Whether the session has jump hosts or a gateway, or could have them.
    pub fn has_way(&self) -> bool {
        matches!(self.session.kind, Kind::Ssh | Kind::Rdp | Kind::Vnc)
    }

    /// Whether it can be imported with this way.
    pub fn usable_with(&self, way: &Way) -> bool {
        self.way_problem.is_none() || *way != Way::AsInFile
    }

    /// The candidate with the way applied; its notes say what it got. A
    /// session with a ProxyCommand keeps it, and no jump host is added.
    pub fn with_way(&self, way: &Way) -> Candidate {
        let mut candidate = self.clone();
        if !self.has_way() || *way == Way::AsInFile {
            candidate.notes.extend(self.way_notes.iter().cloned());
            return candidate;
        }
        let stations = match way {
            Way::Replace(stations) => stations.clone(),
            _ => Vec::new(),
        };
        let session = &mut candidate.session;
        if session.kind == Kind::Ssh {
            if !session.ssh.proxy_command.is_empty() {
                candidate
                    .notes
                    .push(gettext("Keeps its ProxyCommand; no jump host is added."));
                session.ssh.jump.clear();
                return candidate;
            }
            session.ssh.jump = crate::chain::join(&stations);
        } else {
            session.gateway = stations.clone();
        }
        candidate.notes.push(if stations.is_empty() {
            gettext("Without jump hosts or SSH gateway.")
        } else {
            gettext("Through: {stations}").replace("{stations}", &crate::chain::arrows(&stations))
        });
        candidate
    }
}

/// A folder that the file names, with its symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub path: Vec<String>,
    pub icon: Option<Icon>,
}

/// A line that was left out, or a note about one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark {
    pub line: usize,
    pub text: String,
}

/// What a file holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    pub sessions: Vec<Candidate>,
    pub folders: Vec<Folder>,
    /// Lines that were left out, and why.
    pub skipped: Vec<Remark>,
    /// Lines that were read with a change.
    pub notes: Vec<Remark>,
}

impl Parsed {
    pub(crate) fn skip(&mut self, line: usize, text: String) {
        self.skipped.push(Remark { line, text });
    }

    pub(crate) fn note(&mut self, line: usize, text: String) {
        self.notes.push(Remark { line, text });
    }
}

/// The name of a field, for a message.
pub fn field_name(field: Option<Field>) -> String {
    match field {
        None => String::new(),
        Some(Field::Name) => gettext("Name"),
        Some(Field::Host) => gettext("Host"),
        Some(Field::Port) => gettext("Port"),
        Some(Field::User) => gettext("User"),
        Some(Field::Domain) => gettext("Domain"),
        Some(Field::Folder) => gettext("Folder"),
        Some(Field::KeyFile) => gettext("Key file"),
        Some(Field::Jump) | Some(Field::JumpWithProxy) => gettext("Jump host"),
        Some(Field::Command) => gettext("Command"),
        Some(Field::Keepalive) => gettext("Keepalive"),
        Some(Field::Device) => gettext("Device"),
        Some(Field::TerminalFont) => gettext("Terminal font"),
        Some(Field::RecordTo) => gettext("Record into folder"),
        Some(Field::Gateway) => gettext("SSH gateway"),
        Some(Field::Comment) => gettext("Comment"),
    }
}

/// What to do with a session whose name is taken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    Skip,
    Rename,
    Replace,
}

/// The names that are taken, as `store::save` checks them.
struct Taken {
    /// SSH hosts, by their alias; whether Lotse made each.
    ssh: Vec<(String, bool)>,
    /// RDP profiles: name and file name.
    rdp: Vec<(String, String)>,
    /// Other sessions: name and file name.
    plain: Vec<(String, String)>,
}

impl Taken {
    fn load(home: &Path, config_dir: &Path) -> Self {
        let hosts = ssh_config::load(&home.join(".ssh"), home).hosts;
        let ssh = hosts
            .into_iter()
            .map(|h| {
                let own = manage::is_own(home, &h.alias);
                (h.alias, own)
            })
            .collect();
        let (profiles, _) = profile::load_all(config_dir);
        let (plains, _) = plain::load_all(config_dir);
        Self {
            ssh,
            rdp: profiles.into_iter().map(|p| (p.name, p.id)).collect(),
            plain: plains.into_iter().map(|p| (p.name, p.id)).collect(),
        }
    }

    /// The sessions that have the name, as `store::save` would find them.
    /// `Err` for one that Lotse may not replace.
    fn holders(&self, kind: Kind, name: &str) -> Vec<Result<Target, ()>> {
        let same = |(n, id): &&(String, String)| same_name(n, name) || same_name(id, name);
        let mut found = Vec::new();
        if kind == Kind::Ssh {
            for (alias, own) in self.ssh.iter().filter(|(alias, _)| alias == name) {
                found.push(if *own {
                    Ok(Target::Ssh(alias.clone()))
                } else {
                    Err(())
                });
            }
        }
        found.extend(
            self.rdp
                .iter()
                .filter(same)
                .map(|(_, id)| Ok(Target::Rdp(id.clone()))),
        );
        found.extend(
            self.plain
                .iter()
                .filter(same)
                .map(|(_, id)| Ok(Target::Plain(id.clone()))),
        );
        found
    }

    fn is_taken(&self, kind: Kind, name: &str) -> bool {
        !self.holders(kind, name).is_empty()
    }

    /// Marks a name as taken by a session of this import.
    fn take(&mut self, kind: Kind, name: &str) {
        match kind {
            Kind::Ssh => self.ssh.push((name.to_owned(), true)),
            Kind::Rdp => self.rdp.push((name.to_owned(), String::new())),
            _ => self.plain.push((name.to_owned(), String::new())),
        }
    }
}

/// For each session: whether its name is taken, by a session that exists or
/// by one before it in the list.
pub fn conflicts(home: &Path, config_dir: &Path, sessions: &[NewSession]) -> Vec<bool> {
    let mut taken = Taken::load(home, config_dir);
    sessions
        .iter()
        .map(|session| {
            let conflict = taken.is_taken(session.kind, &session.name);
            taken.take(session.kind, &session.name);
            conflict
        })
        .collect()
}

/// A free name like this one: "name-2" for SSH, "name (2)" for the rest.
fn free_name(taken: &Taken, kind: Kind, name: &str) -> Option<String> {
    (2..1000)
        .map(|number| match kind {
            Kind::Ssh => format!("{name}-{number}"),
            _ => format!("{name} ({number})"),
        })
        .find(|candidate| !taken.is_taken(kind, candidate))
}

/// The Include line that SSH sessions need, if it is missing; the user is
/// asked before anything is written.
pub fn include_needed(home: &Path, sessions: &[NewSession]) -> Result<Option<Include>, String> {
    if !sessions.iter().any(|s| s.kind == Kind::Ssh) {
        return Ok(None);
    }
    store::include_needed(home)
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// The names under which sessions were written.
    pub written: Vec<String>,
    /// Old and new name.
    pub renamed: Vec<(String, String)>,
    pub replaced: Vec<String>,
    /// Name and reason.
    pub skipped: Vec<(String, String)>,
    pub folders: Vec<String>,
    /// Name of a written session and a note about it.
    pub notes: Vec<(String, String)>,
    /// Copy of ~/.ssh/config from before the Include line.
    pub backup: Option<PathBuf>,
}

/// Writes the sessions as chosen, and the folders that they or the file
/// name. A session that cannot be written is named in the report; the
/// others are written all the same. Blocking.
pub fn apply(
    home: &Path,
    config_dir: &Path,
    picks: &[(Candidate, Choice)],
    folders: &[Folder],
    include: Option<&Include>,
) -> Report {
    let mut report = Report::default();
    let mut taken = Taken::load(home, config_dir);
    // SSH sessions first: a desktop of the file may name one as its gateway.
    let mut order: Vec<(usize, &(Candidate, Choice))> = picks.iter().enumerate().collect();
    order.sort_by_key(|(_, (c, _))| c.session.kind != Kind::Ssh);
    // The report follows the file.
    let mut written: Vec<(usize, String)> = Vec::new();
    let mut skipped: Vec<(usize, (String, String))> = Vec::new();
    let mut renamed: Vec<(usize, (String, String))> = Vec::new();
    let mut replaced: Vec<(usize, String)> = Vec::new();
    let mut notes_of: Vec<(usize, (String, String))> = Vec::new();
    // SSH sessions of the file: the name under which each was written, or
    // none if the one that existed was kept.
    let mut written_as: Vec<(String, Option<String>)> = Vec::new();
    for (index, (candidate, choice)) in order {
        let mut session = candidate.session.clone();
        let mut notes = candidate.notes.clone();
        follow_gateway(&mut session, &mut notes, &written_as);
        let name = session.name.clone();
        // The report names it as Lotse shows it.
        let shown = session.shown_name().to_owned();
        let holders = taken.holders(session.kind, &name);
        let mut replacing = None;
        match (holders.as_slice(), choice) {
            ([], _) => {}
            (_, Choice::Skip) => {
                let text = gettext("A session of this name exists already.");
                skipped.push((index, (shown, text)));
                if session.kind == Kind::Ssh {
                    written_as.push((name, None));
                }
                continue;
            }
            (_, Choice::Rename) => match free_name(&taken, session.kind, &name) {
                Some(new) => {
                    // The name shown gets the same number.
                    if let Some(number) =
                        new.rsplit('-').next().filter(|_| !session.title.is_empty())
                    {
                        session.title = format!("{} ({number})", session.title);
                    }
                    let old = std::mem::replace(&mut session.name, new);
                    for note in &mut notes {
                        if *note == crate::mobaxterm::alias_note(&old) {
                            *note = crate::mobaxterm::alias_note(&session.name);
                        }
                    }
                    let new = session.shown_name().to_owned();
                    renamed.push((index, (shown.clone(), new)));
                }
                None => {
                    let text = gettext("No free name was found.");
                    skipped.push((index, (shown, text)));
                    continue;
                }
            },
            ([Err(())], Choice::Replace) => {
                let text =
                    gettext("This session is in ~/.ssh/config, which Lotse does not change.");
                skipped.push((index, (shown, text)));
                continue;
            }
            ([Ok(target)], Choice::Replace) => replacing = Some(target.clone()),
            (_, Choice::Replace) => {
                // Deleting one would not free the name.
                let text = gettext("More than one session has this name.");
                skipped.push((index, (shown, text)));
                continue;
            }
        }
        // The files that replacing touches are kept as they are, so that
        // they can be put back whole if the new session cannot be written.
        let mut old = None;
        if let Some(target) = &replacing {
            // Nothing is deleted for a session that cannot be written.
            if let Some(field) = session.problem() {
                let text = gettext("The value of \"{field}\" cannot be used.");
                skipped.push((
                    index,
                    (shown, text.replace("{field}", &field_name(Some(field)))),
                ));
                continue;
            }
            let snapshot = match Snapshot::take(&manage::files_of(home, config_dir, target)) {
                Ok(snapshot) => snapshot,
                Err(reason) => {
                    skipped.push((index, (shown, reason)));
                    continue;
                }
            };
            if let Err(reason) = manage::delete(home, config_dir, target) {
                snapshot.put_back();
                skipped.push((index, (shown, reason)));
                continue;
            }
            old = Some(snapshot);
        }
        match save(home, config_dir, &session, &candidate.tunnels, include) {
            Ok((backup, note)) => {
                report.backup = report.backup.take().or(backup);
                taken.take(session.kind, &session.name);
                if old.is_some() {
                    replaced.push((index, shown));
                }
                if session.kind == Kind::Ssh {
                    written_as.push((name, Some(session.name.clone())));
                }
                let name = session.shown_name();
                notes_of.extend(
                    notes
                        .into_iter()
                        .chain(note)
                        .map(|n| (index, (name.to_owned(), n))),
                );
                written.push((index, name.to_owned()));
            }
            Err(reason) => {
                let mut reason = reason;
                if let Some(snapshot) = old {
                    if !snapshot.put_back() {
                        let text = gettext("{reason} The old session could not be put back.");
                        reason = text.replace("{reason}", &reason);
                    }
                }
                skipped.push((index, (shown, reason)));
            }
        }
    }
    fn in_order<T>(mut list: Vec<(usize, T)>) -> Vec<T> {
        list.sort_by_key(|(index, _)| *index);
        list.into_iter().map(|(_, item)| item).collect()
    }
    report.written = in_order(written);
    report.skipped = in_order(skipped);
    report.renamed = in_order(renamed);
    report.replaced = in_order(replaced);
    report.notes = in_order(notes_of);
    let tree = sessions::load(home, config_dir);
    for folder in folders {
        if !exists(&tree.folders, &folder.path)
            && manage::create_folder(home, config_dir, &folder.path).is_ok()
        {
            report.folders.push(folder.path.join("/"));
        }
        // A folder that has a symbol keeps it.
        if folder.icon.is_some() && !tree.folder_icons.contains_key(&folder.path) {
            let _ = manage::set_folder_icon(home, config_dir, &folder.path, folder.icon);
        }
    }
    report
}

/// Files as they were, to be written back unchanged.
/// The bytes and the mode of a file; none if there was no file.
type Kept = Option<(Vec<u8>, std::fs::Permissions)>;

struct Snapshot(Vec<(PathBuf, Kept)>);

impl Snapshot {
    /// Only a file that is not there counts as none; one that cannot be
    /// read is an error, so that putting back never removes it.
    fn take(paths: &[PathBuf]) -> Result<Self, String> {
        let mut kept = Vec::new();
        for path in paths {
            let read = std::fs::read(path)
                .and_then(|bytes| Ok((bytes, std::fs::metadata(path)?.permissions())));
            match read {
                Ok(file) => kept.push((path.clone(), Some(file))),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    kept.push((path.clone(), None))
                }
                Err(err) => {
                    let text = gettext("{file} cannot be read: {reason}");
                    return Err(text
                        .replace("{file}", &path.display().to_string())
                        .replace("{reason}", &err.to_string()));
                }
            }
        }
        Ok(Self(kept))
    }

    /// Whether every file is as it was.
    fn put_back(&self) -> bool {
        let mut whole = true;
        for (path, kept) in &self.0 {
            let done = match kept {
                Some((bytes, access)) => std::fs::write(path, bytes)
                    .and_then(|()| std::fs::set_permissions(path, access.clone()))
                    .is_ok(),
                None => match std::fs::remove_file(path) {
                    Err(err) => err.kind() == std::io::ErrorKind::NotFound,
                    Ok(()) => true,
                },
            };
            whole &= done;
        }
        whole
    }
}

/// Writes one session with its kept tunnels: the copy of ~/.ssh/config if
/// the Include line was added, and a note if the tunnels were not kept.
fn save(
    home: &Path,
    config_dir: &Path,
    session: &NewSession,
    kept: &[Saved],
    include: Option<&Include>,
) -> Result<(Option<PathBuf>, Option<String>), String> {
    let saved = match store::save(home, config_dir, session, include)? {
        Outcome::Saved(saved) => saved,
        Outcome::Confirm(_) => {
            return Err(gettext(
                "~/.ssh/config needs the Include line of Lotse first.",
            ));
        }
    };
    if !kept.is_empty() {
        let changes: Vec<Change> = kept
            .iter()
            .map(|saved| {
                Change::put(Saved {
                    session: session.name.clone(),
                    ..saved.clone()
                })
            })
            .collect();
        // The session is there; only its tunnels are missing.
        if let Err(reason) = tunnels::change(config_dir, &changes) {
            let text = gettext("Its tunnels were not kept: {reason}");
            return Ok((saved.backup, Some(text.replace("{reason}", &reason))));
        }
    }
    Ok((saved.backup, None))
}

/// A desktop whose gateway passes SSH sessions of the same file: each
/// station renamed with its session, and a note where the session that
/// existed is used instead.
fn follow_gateway(
    session: &mut NewSession,
    notes: &mut Vec<String>,
    written_as: &[(String, Option<String>)],
) {
    if !matches!(session.kind, Kind::Rdp | Kind::Vnc) {
        return;
    }
    for station in &mut session.gateway {
        let alias = station.clone();
        match written_as.iter().find(|(name, _)| *name == alias) {
            Some((_, Some(new))) if *new != alias => {
                *station = new.clone();
                let text = gettext("Its SSH gateway now passes the session {name}.");
                notes.push(text.replace("{name}", new));
            }
            Some((_, None)) => {
                let text =
                    gettext("Its SSH gateway passes {name}, the session that was there before.");
                notes.push(text.replace("{name}", &alias));
            }
            _ => {}
        }
    }
}

/// The folders of the file that come along with the chosen sessions: those
/// that hold one of them (for their symbol), and those that hold no session
/// of the file at all (empty on purpose).
pub fn folders_for(parsed: &Parsed, chosen: &[bool]) -> Vec<Folder> {
    let below = |session: &NewSession, path: &[String]| {
        let names: Vec<&str> = session
            .folder
            .split('/')
            .filter(|n| !n.is_empty())
            .collect();
        names.len() >= path.len() && names.iter().zip(path).all(|(a, b)| *a == b)
    };
    parsed
        .folders
        .iter()
        .filter(|folder| {
            let mut holds = parsed
                .sessions
                .iter()
                .zip(chosen.iter().chain(std::iter::repeat(&false)));
            let empty = !parsed
                .sessions
                .iter()
                .any(|c| below(&c.session, &folder.path));
            empty || holds.any(|(c, chosen)| *chosen && below(&c.session, &folder.path))
        })
        .cloned()
        .collect()
}

fn exists(nodes: &[Node], path: &[String]) -> bool {
    let Some((first, rest)) = path.split_first() else {
        return true;
    };
    nodes.iter().any(|node| {
        matches!(node, Node::Folder { name, children, .. } if name == first && exists(children, rest))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exchange;
    use crate::extras::Extras;
    use crate::plain::Serial;
    use crate::store::SshOptions;
    use crate::tunnels::{Kind as TunnelKind, Tunnel};
    use std::fs;

    const SAMPLE: &[u8] = include_bytes!("../../tests/fixtures/mobaxterm/sample.mxtsessions");

    /// An empty profile: a home folder without ~/.ssh/config.
    struct Profile(crate::testdir::TestDir);

    impl Profile {
        fn new(name: &str) -> Self {
            let home = crate::testdir::TestDir::new(&format!("import-{name}"));
            Self(home)
        }

        fn config(&self) -> PathBuf {
            self.0.join(".config")
        }

        fn import(&self, parsed: &Parsed, choice: Choice) -> Report {
            let sessions: Vec<NewSession> =
                parsed.sessions.iter().map(|c| c.session.clone()).collect();
            let include = include_needed(&self.0, &sessions).expect("include");
            let picks: Vec<(Candidate, Choice)> = parsed
                .sessions
                .iter()
                .map(|c| (c.clone(), choice))
                .collect();
            let chosen = vec![true; picks.len()];
            let folders = folders_for(parsed, &chosen);
            apply(&self.0, &self.config(), &picks, &folders, include.as_ref())
        }

        fn read(&self, target: &Target) -> NewSession {
            manage::read(&self.0, &self.config(), target).expect("read")
        }
    }

    /// The page of HTML: its links are those of MobaXterm's own page, the
    /// file of Lotse on it gives the sessions without loss and wins over
    /// the links (decision 294).
    #[test]
    fn the_page_holds_the_links_of_mobaxterm_and_the_file_of_lotse() {
        let profile = Profile::new("page");
        let parsed = crate::mobaxterm::parse(SAMPLE);
        profile.import(&parsed, Choice::Skip);
        let (entries, _) = exchange::entries(&profile.0, &profile.config());
        let targets: Vec<Target> = entries.into_iter().map(|e| e.target).collect();
        assert_eq!(targets.len(), 3);
        let folders = vec![vec!["DMZ".to_owned()]];
        let page = exchange::export_page(&profile.0, &profile.config(), &targets, &folders, true);
        assert!(page.left_out.is_empty(), "{:?}", page.left_out);
        assert_eq!(page.links, 3);
        let theirs = String::from_utf8(
            include_bytes!("../../tests/fixtures/mobaxterm/sample.html").to_vec(),
        )
        .expect("ascii");
        let links = |text: &str| -> Vec<String> {
            let mut found: Vec<String> = text
                .split(['\'', '"'])
                .filter(|part| part.starts_with("mobaxterm:"))
                .map(str::to_owned)
                .collect();
            found.sort();
            found
        };
        assert_eq!(links(&page.text), links(&theirs));
        // The file on the page is the file of Lotse for the same sessions.
        let file = exchange::export(&profile.0, &profile.config(), &targets, &folders);
        let data = crate::page::data(&page.text).expect("data").expect("whole");
        assert_eq!(data.file, file.text);
        let from_page = exchange::parse_page(page.text.as_bytes()).expect("page");
        let from_file = exchange::parse(&file.text).expect("file");
        let sessions = |parsed: &Parsed| -> Vec<NewSession> {
            parsed.sessions.iter().map(|c| c.session.clone()).collect()
        };
        // Three sessions, not three more from the links.
        assert_eq!(sessions(&from_page), sessions(&from_file));
        assert_eq!(from_page.folders, from_file.folders);
        assert_eq!(from_page.notes.len(), 1, "{:?}", from_page.notes);
        // The lines named are those of the page.
        let line = from_page.sessions[0].line.expect("line");
        let at = page.text.lines().nth(line - 1).expect("line of the page");
        assert_eq!(at, "[[session]]", "{line}");
        // A comment that reads like the id of the file is read back whole.
        let mut odd = profile.read(&targets[0]);
        odd.extras.comment = "see id=lotse-sessions".into();
        manage::update(&profile.0, &profile.config(), &targets[0], &odd).expect("update");
        let odd_page =
            exchange::export_page(&profile.0, &profile.config(), &targets, &folders, true);
        let read = exchange::parse_page(odd_page.text.as_bytes()).expect("page");
        assert_eq!(read.sessions.len(), 3);
        assert!(
            read.sessions
                .iter()
                .any(|c| c.session.extras.comment == "see id=lotse-sessions")
        );
        // A broken file names its line on the page.
        let broken = page
            .text
            .replace("lotse-sessions = 1", "lotse-sessions = 1 1");
        let at = broken
            .lines()
            .position(|l| l.contains("lotse-sessions = 1 1"))
            .expect("line")
            + 1;
        let error = exchange::parse_page(broken.as_bytes()).expect_err("broken");
        assert!(error.contains(&format!("line {at}")), "{at}: {error}");
        // Without links, none; MobaXterm's page itself is read as before.
        let plain = exchange::export_page(&profile.0, &profile.config(), &targets, &folders, false);
        assert!(!plain.text.contains("mobaxterm:") && plain.links == 0);
        let read = exchange::parse_page(theirs.as_bytes()).expect("theirs");
        assert_eq!(read.sessions.len(), 3);
    }

    #[test]
    fn the_sample_of_mobaxterm_is_imported_into_an_empty_profile() {
        let profile = Profile::new("sample");
        let parsed = crate::mobaxterm::parse(SAMPLE);
        let report = profile.import(&parsed, Choice::Skip);
        assert_eq!(
            report.written,
            ["GiteaPublic", "RDS Host", "NextcloudDMZ"],
            "{report:?}"
        );
        assert!(report.skipped.is_empty(), "{report:?}");
        // ~/.ssh/config got the Include line and nothing else.
        let config = fs::read_to_string(profile.0.join(".ssh/config")).expect("config");
        assert_eq!(config.trim(), store::INCLUDE.trim());

        let gitea = profile.read(&Target::Ssh("GiteaPublic".into()));
        assert_eq!(gitea.host, "git.example.org");
        assert_eq!(gitea.user, "alice");
        assert_eq!(
            gitea.ssh.jump,
            "alice@jump.example.org:22,alice@jump-dmz.example.org:22,alice-wan@jump-wan.example.org:22"
        );
        assert_eq!(gitea.extras.comment, "Gitea Server");
        let cloud = profile.read(&Target::Ssh("NextcloudDMZ".into()));
        assert_eq!(cloud.folder, "DMZ");
        assert_eq!(cloud.ssh.command, "apache2 -v");
        assert_eq!(
            cloud.ssh.jump,
            "alice@jump.example.org:22,alice-dmz@jump-dmz.example.org:22"
        );
        let (entries, folders) = exchange::entries(&profile.0, &profile.config());
        assert_eq!(folders, [vec!["DMZ".to_owned()]]);
        let rds = entries.iter().find(|e| e.name == "RDS Host").expect("rds");
        let rds = profile.read(&rds.target);
        assert_eq!(
            (rds.host.as_str(), rds.port.as_str()),
            ("rds.example.org", "3389")
        );
        // "DOMAIN\user" is how profiles keep a domain.
        assert_eq!(
            (rds.domain.as_str(), rds.user.as_str()),
            (".", "Administrator")
        );
        assert_eq!(rds.gateway, ["alice@jump.example.org:22"]);
        assert_eq!(rds.extras.comment, "RDS Intern");
    }

    #[test]
    fn names_that_are_taken_are_skipped_renamed_or_replaced() {
        let profile = Profile::new("conflicts");
        let parsed = crate::mobaxterm::parse(SAMPLE);
        profile.import(&parsed, Choice::Skip);
        let sessions: Vec<NewSession> = parsed.sessions.iter().map(|c| c.session.clone()).collect();
        assert_eq!(
            conflicts(&profile.0, &profile.config(), &sessions),
            [true, true, true]
        );
        // Twice in one file: the second is a conflict as well.
        let twice = [sessions[0].clone(), sessions[0].clone()];
        let other = Profile::new("twice");
        assert_eq!(conflicts(&other.0, &other.config(), &twice), [false, true]);

        let report = profile.import(&parsed, Choice::Skip);
        assert!(report.written.is_empty());
        assert_eq!(report.skipped.len(), 3);

        let report = profile.import(&parsed, Choice::Rename);
        assert_eq!(
            report.written,
            ["GiteaPublic-2", "RDS Host (2)", "NextcloudDMZ-2"],
            "{report:?}"
        );
        let renamed = profile.read(&Target::Ssh("GiteaPublic-2".into()));
        assert_eq!(renamed.host, "git.example.org");

        // Replaced with a changed command.
        let mut changed = parsed.clone();
        changed.sessions[2].session.ssh.command = "uptime".into();
        let report = profile.import(&changed, Choice::Replace);
        assert_eq!(
            report.replaced,
            ["GiteaPublic", "RDS Host", "NextcloudDMZ"],
            "{report:?}"
        );
        assert_eq!(
            profile
                .read(&Target::Ssh("NextcloudDMZ".into()))
                .ssh
                .command,
            "uptime"
        );
        // A host of ~/.ssh/config itself is never replaced.
        let config = profile.0.join(".ssh/config");
        let mut text = fs::read_to_string(&config).expect("config");
        text += "\nHost mine\n    HostName m.example.org\n";
        fs::write(&config, &text).expect("write");
        let mut mine = parsed.clone();
        mine.sessions.truncate(1);
        mine.sessions[0].session.name = "mine".into();
        let report = profile.import(&mine, Choice::Replace);
        assert!(
            report.written.is_empty() && report.skipped.len() == 1,
            "{report:?}"
        );
        assert_eq!(fs::read_to_string(&config).expect("config"), text);
    }

    /// Sessions of every kind with what can be set for them.
    fn everything() -> Vec<(NewSession, Vec<Saved>)> {
        let tunnel = |kind, listen, target: Option<(&str, u16)>| Tunnel {
            kind,
            listen,
            target: target.map(|(h, p)| (h.to_owned(), p)),
            bind_all: false,
        };
        let extras = Extras {
            icon: Some(Icon::Database),
            follow_folder: true,
            server_load: None,
            terminal_font: "Hack 12".into(),
            terminal_colors: Some(crate::settings::TerminalColors::Light),
            record_to: "~/logs".into(),
            comment: "Haupt-Datenbank, Büro 2".into(),
            mobaxterm_icon: None,
        };
        let ssh = NewSession {
            kind: Kind::Ssh,
            name: "db1".into(),
            host: "db1.example.org".into(),
            port: "2222".into(),
            user: "me".into(),
            folder: "Prod/Data".into(),
            favorite: true,
            ssh: SshOptions {
                jump: "a@j1.example.org:22,j2.example.org".into(),
                x11: true,
                agent: true,
                command: "tmux attach".into(),
                keepalive: "30".into(),
                forwards: vec![tunnel(TunnelKind::Local, 5432, Some(("localhost", 5432)))],
                compression: true,
                ..SshOptions::default()
            },
            extras,
            ..NewSession::default()
        };
        // With all that Lotse keeps of a tunnel.
        let kept = vec![
            Saved {
                auto: true,
                ..Saved::new("db1", tunnel(TunnelKind::Dynamic, 1080, None))
            },
            Saved {
                name: "Web of the office".into(),
                on_start: true,
                ..Saved::new(
                    "db1",
                    tunnel(TunnelKind::Remote, 9000, Some(("127.0.0.1", 9000))).with_bind_all(true),
                )
            },
        ];
        let rdp = NewSession {
            kind: Kind::Rdp,
            name: "Office PC".into(),
            host: "pc17.example.org".into(),
            port: "3390".into(),
            user: "me".into(),
            domain: "EXAMPLE".into(),
            folder: "Prod".into(),
            clipboard: crate::rdp::proto::ClipMode::FromServer,
            decode: crate::rdp::proto::Decode::Cpu,
            gateway: vec!["db1".into()],
            extras: Extras {
                icon: Some(Icon::Windows),
                comment: "Zimmer 4".into(),
                ..Extras::default()
            },
            ..NewSession::default()
        };
        let plain = |kind: Kind, name: &str| NewSession {
            kind,
            name: name.into(),
            host: format!("{}.example.org", name.to_lowercase()),
            ..NewSession::default()
        };
        let vnc = NewSession {
            port: "5901".into(),
            gateway: vec!["bob@jump.example.org:2200".into()],
            ..plain(Kind::Vnc, "Screen")
        };
        let ftp = NewSession {
            user: "anna".into(),
            ..plain(Kind::Ftps, "Files")
        };
        let sftp = NewSession {
            user: "anna".into(),
            port: "2022".into(),
            ..plain(Kind::Sftp, "Share")
        };
        let telnet = NewSession {
            extras: Extras {
                terminal_colors: Some(crate::settings::TerminalColors::SolarizedDark),
                ..Extras::default()
            },
            ..plain(Kind::Telnet, "Switch")
        };
        let serial = NewSession {
            kind: Kind::Serial,
            name: "Console".into(),
            favorite: true,
            serial: Serial {
                device: "/dev/ttyUSB0".into(),
                baud: 9600,
                parity: crate::plain::Parity::Even,
                ..Serial::default()
            },
            ..NewSession::default()
        };
        vec![
            (ssh, kept),
            (rdp, Vec::new()),
            (vnc, Vec::new()),
            (ftp, Vec::new()),
            (sftp, Vec::new()),
            (telnet, Vec::new()),
            (serial, Vec::new()),
        ]
    }

    #[test]
    fn export_then_import_into_an_empty_profile_gives_the_same_sessions() {
        let first = Profile::new("export");
        let mut candidates = Vec::new();
        for (session, tunnels) in everything() {
            assert_eq!(session.problem(), None, "{}", session.name);
            candidates.push(Candidate {
                session,
                tunnels,
                ..Candidate::default()
            });
        }
        let parsed = Parsed {
            sessions: candidates,
            folders: vec![Folder {
                path: vec!["Prod".into()],
                icon: Some(Icon::Star),
            }],
            ..Parsed::default()
        };
        let report = first.import(&parsed, Choice::Skip);
        assert_eq!(report.written.len(), 7, "{report:?}");
        manage::create_folder(&first.0, &first.config(), &["Empty".to_owned()]).expect("folder");

        let (entries, folders) = exchange::entries(&first.0, &first.config());
        assert_eq!(entries.len(), 7);
        let targets: Vec<Target> = entries.iter().map(|e| e.target.clone()).collect();
        let exported = exchange::export(&first.0, &first.config(), &targets, &folders);
        let (text, left_out) = (exported.text, exported.left_out);
        assert!(exported.changed.is_empty(), "{:?}", exported.changed);
        assert!(left_out.is_empty(), "{left_out:?}");
        assert!(text.starts_with("# Sessions of Lotse."), "{text}");

        let second = Profile::new("import");
        let parsed = exchange::parse(&text).expect("parse");
        assert!(parsed.skipped.is_empty(), "{:?}", parsed.skipped);
        let report = second.import(&parsed, Choice::Skip);
        assert_eq!(report.written.len(), 7, "{report:?}");

        let (again, folders_again) = exchange::entries(&second.0, &second.config());
        assert_eq!(folders_again, folders);
        let names = |entries: &[exchange::Entry]| {
            let mut names: Vec<(String, Kind, String)> = entries
                .iter()
                .map(|e| (e.name.clone(), e.kind, e.folder.clone()))
                .collect();
            names.sort_by(|a, b| a.0.cmp(&b.0));
            names
        };
        assert_eq!(names(&again), names(&entries));
        for entry in &entries {
            let found = again.iter().find(|e| e.name == entry.name).expect("entry");
            assert_eq!(
                second.read(&found.target),
                first.read(&entry.target),
                "{}",
                entry.name
            );
        }
        let tree = |p: &Profile| sessions::load(&p.0, &p.config()).folder_icons;
        assert_eq!(tree(&second), tree(&first));
        let kept = |p: &Profile| {
            let mut kept = tunnels::load(&p.config()).expect("tunnels");
            kept.sort_by(|a, b| (&a.session, &a.tunnel).cmp(&(&b.session, &b.tunnel)));
            kept
        };
        assert_eq!(kept(&second), kept(&first));
        assert_eq!(kept(&first).len(), 2);
    }

    /// Simple hosts of ~/.ssh/config are exported in both formats; others
    /// are named. Imported, they become sessions of Lotse, and no host is
    /// written into ~/.ssh/config (decision 293).
    #[test]
    fn hosts_of_the_ssh_configuration_are_exported_and_become_sessions_of_lotse() {
        let first = Profile::new("config-out");
        let config = "Host plain\n    HostName p.example.org\n    User bob\n    Port 2200\n    ProxyJump carol@j.example.org:2222\n\nHost twice\n    HostName t.example.org\n    User one\n    User two\n\nHost a b\n    User many\n\nHost *\n    ServerAliveInterval 30\n";
        fs::create_dir_all(first.0.join(".ssh")).expect("dir");
        fs::write(first.0.join(".ssh/config"), config).expect("config");
        let (entries, _) = exchange::entries(&first.0, &first.config());
        let entry = |name: &str| entries.iter().find(|e| e.name == name).expect(name);
        assert!(entry("plain").config && entry("plain").problem.is_none());
        assert!(entry("twice").config && entry("twice").problem.is_none());
        assert!(entry("a").problem.is_some());
        let targets: Vec<Target> = ["plain", "twice", "a"]
            .iter()
            .map(|n| Target::Ssh((*n).into()))
            .collect();
        let exported = exchange::export(&first.0, &first.config(), &targets, &[]);
        let left: Vec<&str> = exported.left_out.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(left, ["a"]);
        let changed: Vec<&str> = exported.changed.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(changed, ["plain", "twice", "twice"]);
        // What `Host *` adds for the host goes not along, and is said.
        assert!(
            exported.changed[0]
                .1
                .starts_with("without serveraliveinterval, which ")
                && exported.changed[0].1.ends_with("config:16 sets for it"),
            "{:?}",
            exported.changed
        );
        assert!(
            exported.text.contains("name = \"plain\""),
            "{}",
            exported.text
        );
        let mobaxterm = exchange::export_mobaxterm(&first.0, &first.config(), &targets, &[]);
        let text = String::from_utf8(mobaxterm.bytes).expect("ascii");
        assert!(
            text.contains(
                "\r\nplain= #109#0%p.example.org%2200%bob%%-1%0%%j.example.org%2222%carol%0%-1%0%%%"
            ),
            "{text}"
        );
        let left: Vec<&str> = mobaxterm.left_out.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(left, ["a"]);
        assert_eq!(
            fs::read_to_string(first.0.join(".ssh/config")).expect("read"),
            config
        );

        let second = Profile::new("config-in");
        let parsed = exchange::parse(&exported.text).expect("parse");
        let report = second.import(&parsed, Choice::Skip);
        assert_eq!(report.written, ["plain", "twice"]);
        assert!(manage::is_own(&second.0, "plain"));
        let plain = second.read(&Target::Ssh("plain".into()));
        assert_eq!(
            (plain.host.as_str(), plain.port.as_str()),
            ("p.example.org", "2200")
        );
        assert_eq!(plain.ssh.jump, "carol@j.example.org:2222");
        let main = fs::read_to_string(second.0.join(".ssh/config")).unwrap_or_default();
        assert!(
            !main.contains("Host plain") && !main.contains("p.example.org"),
            "{main}"
        );
    }

    #[test]
    fn no_password_and_no_key_is_exported() {
        let profile = Profile::new("secrets");
        let session = NewSession {
            kind: Kind::Ssh,
            name: "keyed".into(),
            host: "k.example.org".into(),
            ssh: SshOptions {
                key_file: "~/.ssh/id_keyed".into(),
                ..SshOptions::default()
            },
            ..NewSession::default()
        };
        let parsed = Parsed {
            sessions: vec![Candidate {
                session,
                ..Candidate::default()
            }],
            ..Parsed::default()
        };
        profile.import(&parsed, Choice::Skip);
        assert_eq!(
            profile.read(&Target::Ssh("keyed".into())).ssh.key_file,
            "~/.ssh/id_keyed"
        );
        let exported = exchange::export(
            &profile.0,
            &profile.config(),
            &[Target::Ssh("keyed".into())],
            &[],
        );
        let text = exported.text;
        let changed = [("keyed".to_owned(), "without its key file".to_owned())];
        assert_eq!(exported.changed, changed);
        // Beyond the comment at its head.
        let body: String = text.lines().filter(|l| !l.starts_with('#')).collect();
        assert!(body.contains("k.example.org"), "{text}");
        assert!(
            !body.contains("id_keyed") && !body.to_lowercase().contains("password"),
            "{text}"
        );
        assert!(text.contains("No passwords and no keys"));
    }

    #[test]
    fn exported_files_are_checked() {
        assert!(exchange::parse("name = 'x'\n").is_err());
        assert!(exchange::parse("lotse-sessions = 2\n").is_err());
        assert!(exchange::parse("not toml [").is_err());
        let text = "lotse-sessions = 1\n\n[[session]]\ntype = \"ssh\"\nname = \"ok\"\nhost = \"a.example.org\"\n\n[[session]]\ntype = \"x2go\"\nname = \"other\"\n\n[[session]]\ntype = \"rdp\"\nname = \"bad\"\nhost = \"-oProxyCommand=x\"\n";
        let parsed = exchange::parse(text).expect("parse");
        let names: Vec<&str> = parsed
            .sessions
            .iter()
            .map(|c| c.session.name.as_str())
            .collect();
        assert_eq!(names, ["ok"]);
        assert_eq!(parsed.sessions[0].line, Some(3));
        let lines: Vec<usize> = parsed.skipped.iter().map(|s| s.line).collect();
        assert_eq!(lines, [8, 12]);
        assert!(parsed.skipped[0].text.contains("x2go"));
    }

    #[test]
    fn gateways_of_exported_files_before_1_3_are_read() {
        let desk = |keys: &str| {
            format!(
                "lotse-sessions = 1\n\n[[session]]\ntype = \"vnc\"\nname = \"d\"\nhost = \"d.example.org\"\n{keys}"
            )
        };
        for (keys, stations) in [
            (
                "gateway-host = \"jump.example.org\"\ngateway-port = 2200\ngateway-user = \"bob\"\n",
                vec!["bob@jump.example.org:2200"],
            ),
            ("gateway = \"bastion\"\n", vec!["bastion"]),
            (
                "gateway = [\"bastion\", \"inner:22\"]\n",
                vec!["bastion", "inner:22"],
            ),
        ] {
            let parsed = exchange::parse(&desk(keys)).expect("parse");
            assert_eq!(parsed.sessions[0].session.gateway, stations, "{keys}");
        }
        // Both forms at once: the session is skipped with its line.
        let parsed =
            exchange::parse(&desk("gateway = \"a\"\ngateway-host = \"b\"\n")).expect("parse");
        assert!(parsed.sessions.is_empty());
        assert_eq!(parsed.skipped.len(), 1);
    }

    #[test]
    fn the_server_load_of_a_session_is_exchanged() {
        let text = |extra: &str| {
            format!(
                "lotse-sessions = 1\n\n[[session]]\ntype = \"ssh\"\nname = \"s\"\nhost = \"a.example.org\"\n{extra}\n[[session]]\ntype = \"telnet\"\nname = \"t\"\nhost = \"b.example.org\"\n{extra}"
            )
        };
        for (extra, load) in [
            ("server-load = true\n", Some(true)),
            ("server-load = false\n", Some(false)),
            ("", None),
        ] {
            let parsed = exchange::parse(&text(extra)).expect("parse");
            let loads: Vec<Option<bool>> = parsed
                .sessions
                .iter()
                .map(|c| c.session.extras.server_load)
                .collect();
            // Only for SSH.
            assert_eq!(loads, [load, None], "{extra}");
        }
        // A value of the wrong kind leaves the session out, as for every key,
        // and says so.
        let parsed = exchange::parse(&text("server-load = 'yes'\n")).expect("parse");
        let names: Vec<&str> = parsed
            .sessions
            .iter()
            .map(|c| c.session.name.as_str())
            .collect();
        assert!(!names.contains(&"s"), "{names:?}");
        assert!(
            parsed
                .skipped
                .iter()
                .any(|s| s.text.contains("server-load")),
            "{:?}",
            parsed.skipped.iter().map(|s| &s.text).collect::<Vec<_>>()
        );
    }

    #[test]
    fn replacing_never_loses_a_session() {
        let profile = Profile::new("replace");
        let parsed = crate::mobaxterm::parse(SAMPLE);
        profile.import(&parsed, Choice::Skip);
        // An RDP profile with the name of an SSH session: deleting the SSH
        // session would not free the name.
        let rdp = NewSession {
            kind: Kind::Rdp,
            name: "GiteaPublic".into(),
            host: "pc.example.org".into(),
            ..NewSession::default()
        };
        assert!(matches!(
            store::save(&profile.0, &profile.config(), &rdp, None),
            Ok(Outcome::Saved(_))
        ));
        let mut one = parsed.clone();
        one.sessions.truncate(1);
        let report = profile.import(&one, Choice::Replace);
        assert!(
            report.written.is_empty() && report.replaced.is_empty(),
            "{report:?}"
        );
        assert_eq!(report.skipped.len(), 1);
        assert!(report.skipped[0].1.contains("More than one"), "{report:?}");
        assert_eq!(
            profile.read(&Target::Ssh("GiteaPublic".into())).host,
            "git.example.org"
        );
    }

    /// A name of several words (GitHub issue 59) comes along, also into a
    /// file of Lotse, and gets the number of its alias.
    #[test]
    fn a_name_of_several_words_comes_along() {
        let profile = Profile::new("title");
        let mut session = NewSession {
            kind: Kind::Ssh,
            host: "w.example.org".into(),
            ..NewSession::default()
        };
        session.set_name("Web Server");
        let parsed = Parsed {
            sessions: vec![Candidate {
                session,
                notes: vec![crate::mobaxterm::alias_note("Web-Server")],
                ..Candidate::default()
            }],
            ..Parsed::default()
        };
        let report = profile.import(&parsed, Choice::Skip);
        assert_eq!(report.written, ["Web Server"], "{report:?}");
        assert!(report.notes[0].1.contains(" Web-Server:"), "{report:?}");
        let report = profile.import(&parsed, Choice::Rename);
        let renamed = ("Web Server".to_owned(), "Web Server (2)".to_owned());
        assert_eq!(report.renamed, [renamed], "{report:?}");
        assert!(report.notes[0].1.contains(" Web-Server-2:"), "{report:?}");
        let target = Target::Ssh("Web-Server-2".into());
        assert_eq!(profile.read(&target).title, "Web Server (2)");
        let (h, c) = (&profile.0, profile.config());
        let file = exchange::export(h, &c, &[target], &[]);
        assert!(
            file.text.contains("title = \"Web Server (2)\""),
            "{}",
            file.text
        );
        let back = exchange::parse(&file.text).expect("file");
        let session = &back.sessions[0].session;
        assert_eq!(
            (session.name.as_str(), session.title.as_str()),
            ("Web-Server-2", "Web Server (2)")
        );
    }

    #[test]
    fn a_desktop_follows_its_renamed_gateway() {
        let profile = Profile::new("follow");
        let gateway = NewSession {
            kind: Kind::Ssh,
            name: "bastion".into(),
            host: "b.example.org".into(),
            ..NewSession::default()
        };
        let desk = NewSession {
            kind: Kind::Rdp,
            name: "Desk".into(),
            host: "d.example.org".into(),
            gateway: vec!["bastion".into()],
            ..NewSession::default()
        };
        // The desktop comes first in the file.
        let parsed = Parsed {
            sessions: [desk, gateway]
                .into_iter()
                .map(|session| Candidate {
                    session,
                    ..Candidate::default()
                })
                .collect(),
            ..Parsed::default()
        };
        profile.import(&parsed, Choice::Skip);
        let report = profile.import(&parsed, Choice::Rename);
        assert_eq!(report.written, ["Desk (2)", "bastion-2"], "{report:?}");
        let (entries, _) = exchange::entries(&profile.0, &profile.config());
        let desk = entries.iter().find(|e| e.name == "Desk (2)").expect("desk");
        assert_eq!(profile.read(&desk.target).gateway[0], "bastion-2");
        assert!(
            report
                .notes
                .iter()
                .any(|(n, t)| n == "Desk (2)" && t.contains("bastion-2")),
            "{report:?}"
        );
        // Skipped: the desktop uses the bastion that was there, and says so.
        let mut only = parsed.clone();
        only.sessions[0].session.name = "Desk 3".into();
        let report = profile.import(&only, Choice::Skip);
        assert_eq!(report.written, ["Desk 3"], "{report:?}");
        assert!(
            report
                .notes
                .iter()
                .any(|(_, t)| t.contains("was there before")),
            "{report:?}"
        );
    }

    #[test]
    fn values_of_the_wrong_type_and_risky_settings() {
        let session = |extra: &str| {
            format!(
                "lotse-sessions = 1\n\n[[session]] # one\ntype = \"ssh\"\nname = \"s\"\nhost = \"a.example.org\"\n{extra}"
            )
        };
        for extra in [
            "port = \"2222\"\n",
            "keepalive = \"30\"\n",
            "agent = \"yes\"\n",
            "icon = \"cat\"\n",
            "comment = 5\n",
        ] {
            let parsed = exchange::parse(&session(extra)).expect("parse");
            assert!(parsed.sessions.is_empty(), "{extra}");
            assert_eq!(parsed.skipped[0].line, 3, "{extra}");
        }
        let serial = "lotse-sessions = 1\n[[session]]\ntype = \"serial\"\nname = \"c\"\ndevice = \"/dev/ttyS0\"\nbaud = \"9600\"\n";
        assert!(exchange::parse(serial).expect("parse").sessions.is_empty());
        let risky = session(
            "agent = true\nx11 = true\ncommand = \"rm -rf ~\"\nrecord-to = \"/tmp/x\"\n\n[[session.forward]]\nkind = \"remote\"\nlisten = 2222\nhost = \"localhost\"\nport = 22\n",
        );
        let parsed = exchange::parse(&risky).expect("parse");
        let notes = parsed.sessions[0].notes.join("\n");
        for said in [
            "SSH agent",
            "X11",
            "rm -rf ~",
            "remote 2222 → localhost:22",
            "/tmp/x",
        ] {
            assert!(notes.contains(said), "{said}: {notes}");
        }
        let broken = exchange::parse("lotse-sessions = 1\n\n[[session]]\nname = \"x\n");
        assert_eq!(
            broken.err().as_deref(),
            Some("The file cannot be read at line 4.")
        );
    }

    #[test]
    #[cfg(unix)]
    fn an_export_replaces_a_file_whole() {
        let profile = Profile::new("write");
        let file = profile.0.join("out.toml");
        fs::write(&file, "old").expect("write");
        exchange::write(&file, b"new").expect("export");
        assert_eq!(fs::read_to_string(&file).expect("read"), "new");
        let names: Vec<_> = fs::read_dir(&profile.0)
            .expect("dir")
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(names, ["out.toml"]);
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&file).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    #[cfg(unix)]
    fn a_failed_replace_puts_the_files_back_whole() {
        use std::os::unix::fs::PermissionsExt;
        let profile = Profile::new("put-back");
        let parsed = crate::mobaxterm::parse(SAMPLE);
        profile.import(&parsed, Choice::Skip);
        let target = Target::Ssh("GiteaPublic".into());
        let files = manage::files_of(&profile.0, &profile.config(), &target);
        // A line that reading and saving again would drop, and a kept tunnel.
        let own = &files[0];
        let text = fs::read_to_string(own).expect("own");
        let text = text.replace("Host GiteaPublic", "# by hand\nHost GiteaPublic");
        fs::write(own, &text).expect("write");
        fs::set_permissions(own, fs::Permissions::from_mode(0o640)).expect("mode");
        let tunnels = &files[2];
        let _ = fs::remove_file(tunnels);
        fs::write(&files[1], "favorites = ['GiteaPublic']\n").expect("tree");
        let snapshot = Snapshot::take(&files).expect("snapshot");
        let tree = fs::read(&files[1]).expect("tree");
        // What a delete and a failed save leave behind.
        manage::delete(&profile.0, &profile.config(), &target).expect("delete");
        fs::write(
            tunnels,
            "[[tunnel]]\nsession = 'x'\nkind = 'dynamic'\nlisten = 1\n",
        )
        .expect("t");
        fs::write(&files[1], "broken").expect("tree");
        assert!(snapshot.put_back());
        assert_eq!(fs::read_to_string(own).expect("own"), text);
        let mode = fs::metadata(own).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode, 0o640);
        assert_eq!(fs::read(&files[1]).expect("tree"), tree);
        // It was not there before, so it is not there after.
        assert!(!tunnels.exists());
        assert_eq!(profile.read(&target).host, "git.example.org");
    }

    #[test]
    #[cfg(unix)]
    fn a_file_that_cannot_be_read_is_never_removed() {
        use std::os::unix::fs::PermissionsExt;
        let profile = Profile::new("unreadable");
        let parsed = crate::mobaxterm::parse(SAMPLE);
        profile.import(&parsed, Choice::Skip);
        let tree = profile.config().join("lotse/sessions.toml");
        fs::write(&tree, "favorites = ['GiteaPublic']\n").expect("tree");
        fs::set_permissions(&tree, fs::Permissions::from_mode(0o000)).expect("mode");
        // Running as root reads it all the same; then there is nothing to show.
        let readable = fs::read(&tree).is_ok();
        let mut one = parsed.clone();
        one.sessions.truncate(1);
        let report = profile.import(&one, Choice::Replace);
        fs::set_permissions(&tree, fs::Permissions::from_mode(0o600)).expect("mode");
        if !readable {
            assert!(report.written.is_empty(), "{report:?}");
            assert!(tree.exists());
            assert_eq!(
                fs::read_to_string(&tree).expect("tree"),
                "favorites = ['GiteaPublic']\n"
            );
            assert_eq!(
                profile.read(&Target::Ssh("GiteaPublic".into())).host,
                "git.example.org"
            );
        }
    }
}

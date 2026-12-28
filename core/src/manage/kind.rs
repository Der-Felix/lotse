// SPDX-License-Identifier: GPL-3.0-or-later
//! A session of Lotse becomes one of another kind: SSH and RDP, both ways
//! (GitHub issue 56). The new file is written before the old one goes, so
//! that no failure takes the session away.

use std::fs;
use std::path::Path;

use super::{
    Names, Target, check_followers, own_text, profile_file, profile_of, read, refer,
    refer_jump_host, to_write, tunnel_count,
};
use crate::chain;
use crate::document;
use crate::i18n::gettext;
use crate::rdp::profile::{DEFAULT_PORT, SIGN_OUT};
use crate::rdp::proto::{ClipMode, Decode};
use crate::ssh_file;
use crate::store::{self, Include, Kind, NewSession, Outcome, Saved};
use crate::tunnels;

/// Keys of a profile that the dialog shows; what else is in the file was
/// written by hand.
const PROFILE_KEYS: [&str; 12] = [
    "name",
    "host",
    "port",
    "user",
    "domain",
    "folder",
    "favorite",
    "clipboard",
    "decode",
    SIGN_OUT,
    crate::extras::ICON,
    crate::extras::MOBAXTERM_ICON,
];

/// Whether a session of Lotse can become one of this kind.
pub fn can_become(target: &Target, kind: Kind) -> bool {
    matches!(target, Target::Ssh(_) | Target::Rdp(_)) && matches!(kind, Kind::Ssh | Kind::Rdp)
}

/// Stores the session as one of the other kind and removes the old file. Its
/// places in sessions.toml follow; its tunnels go, an RDP session has none.
/// Like `store::save` it may ask for the Include line first; then nothing
/// has been written.
pub fn change_kind(
    home: &Path,
    config_dir: &Path,
    target: &Target,
    session: &NewSession,
    confirmed: Option<&Include>,
) -> Result<Outcome, String> {
    if session.problem().is_some() {
        return Err(gettext("The input is not valid."));
    }
    let _guard = store::lock();
    let wanted = session.favorite;
    let session = &to_write(home, config_dir, target, session);
    let port = session.port().flatten();
    check_followers(config_dir, true)?;
    let (old, names, outcome, new) = match (target, session.kind) {
        (Target::Ssh(alias), Kind::Rdp) => {
            let (path, text) = own_text(home, alias)?;
            if ssh_file::has_more_blocks(&text, alias)? {
                return Err(gettext(
                    "The file of this session holds further hosts, so its kind cannot be changed.",
                ));
            }
            let saved = store::save_rdp(config_dir, session, port.unwrap_or(DEFAULT_PORT))?;
            let new = format!("rdp:{}", session.name.trim());
            (path, Names::ssh(alias), Outcome::Saved(saved), new)
        }
        (Target::Rdp(id), Kind::Ssh) => {
            let (found, _) = profile_of(config_dir, id)?;
            // Before there is an SSH session of this name.
            let names = Names::rdp(home, &found, true);
            let outcome = store::save_ssh(home, config_dir, session, port, confirmed, Some(id))?;
            let path = profile_file(config_dir, id);
            (path, names, outcome, session.name.clone())
        }
        _ => {
            return Err(gettext(
                "This session cannot become one of the chosen kind.",
            ));
        }
    };
    let saved = match outcome {
        Outcome::Saved(saved) => saved,
        confirm => return Ok(confirm),
    };
    if let Err(err) = fs::remove_file(&old) {
        // One session, not two: the old one stays.
        let _ = fs::remove_file(&saved.file);
        return Err(err.to_string());
    }
    // The session is changed. What fails from here on is said, but it is no
    // failure of the change: each step is tried.
    let mut steps = Vec::new();
    if let Target::Ssh(alias) = target {
        steps.push(tunnels::follow(config_dir, alias, None));
        steps.push(refer_jump_host(config_dir, alias, None));
    }
    if !wanted {
        steps.push(refer(config_dir, &names, None, true, false));
    }
    steps.push(refer(config_dir, &names, Some(&new), true, true));
    if session.kind == Kind::Ssh && session.jump_host {
        steps.push(super::mark_jump_host(config_dir, &session.name, true));
    }
    let failed = steps.into_iter().find_map(Result::err);
    let warning = failed.map(|reason| {
        gettext("The session was changed, but its tunnels or its places in the tree could not follow: {reason}")
            .replace("{reason}", &reason)
    });
    Ok(Outcome::Saved(Saved { warning, ..saved }))
}

/// What the session has now and loses as one of the kind of `after`, one
/// line each, for the question before.
pub fn lost_with_kind(
    home: &Path,
    config_dir: &Path,
    target: &Target,
    after: &NewSession,
) -> Result<Vec<String>, String> {
    let before = read(home, config_dir, target)?;
    let mut lost = Vec::new();
    let mut value = |name: String, value: &str| {
        if !value.is_empty() {
            lost.push(format!("{name}: {value}"));
        }
    };
    // The port belongs to the service: it does not go along.
    let usual = match before.kind {
        Kind::Rdp => DEFAULT_PORT.to_string(),
        _ => "22".to_owned(),
    };
    if before.port != usual && before.port != after.port {
        value(gettext("Port"), &before.port);
    }
    let by_hand = match target {
        Target::Ssh(alias) => {
            let count = |count: usize| match count {
                0 => String::new(),
                count => count.to_string(),
            };
            value(
                gettext("Saved tunnels"),
                &count(tunnel_count(config_dir, alias)),
            );
            value(
                gettext("Forwardings of the ssh configuration"),
                &count(before.ssh.forwards.len()),
            );
            if after.gateway.is_empty() {
                value(gettext("Jump hosts"), &before.ssh.jump);
            }
            value(gettext("Key file"), &before.ssh.key_file);
            value(gettext("Command at login"), &before.ssh.command);
            value(gettext("Keepalive"), &before.ssh.keepalive);
            value(gettext("Recording"), &before.extras.record_to);
            let own_look =
                !before.extras.terminal_font.is_empty() || before.extras.terminal_colors.is_some();
            for (name, on) in [
                (gettext("Forward X11"), before.ssh.x11),
                (gettext("Forward the agent"), before.ssh.agent),
                (gettext("Compression"), before.ssh.compression),
                (
                    gettext("Follow terminal folder"),
                    before.extras.follow_folder,
                ),
                (gettext("Server load"), before.extras.server_load.is_some()),
                (gettext("Font or colors of the terminal"), own_look),
            ] {
                if on {
                    lost.push(name);
                }
            }
            let through = super::jump_references(home, config_dir, alias);
            if !through.is_empty() {
                lost.push(
                    gettext("The way of the sessions that go through it: {sessions}")
                        .replace("{sessions}", &through.join(", ")),
                );
            } else if before.jump_host {
                lost.push(gettext("Its place among the jump hosts"));
            }
            let (_, text) = own_text(home, alias)?;
            ssh_file::by_hand(&text, alias)?
        }
        Target::Rdp(id) => {
            value(gettext("Domain"), &before.domain);
            if after.ssh.jump.is_empty() {
                value(gettext("SSH gateway"), &chain::join(&before.gateway));
            }
            for (name, on) in [
                (
                    gettext("Clipboard"),
                    before.clipboard != ClipMode::default(),
                ),
                (gettext("Decoding"), before.decode != Decode::default()),
                (
                    gettext("Sign out when disconnecting"),
                    before.sign_out.is_some(),
                ),
            ] {
                if on {
                    lost.push(name);
                }
            }
            let text = document::read(&profile_file(config_dir, id));
            let text = text.map_err(|problem| problem.to_string())?;
            profile_by_hand(&text.unwrap_or_default())
        }
        Target::Plain(_) => Vec::new(),
    };
    let by_hand = by_hand.into_iter();
    lost.extend(by_hand.map(|line| format!("{}: {line}", gettext("Written by hand"))));
    Ok(lost)
}

/// The lines of a profile that the dialog does not know: other keys and
/// tables with all that is in them, and comments, also behind a value.
fn profile_by_hand(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut add = |text: &str| {
        let own = text.lines().map(str::trim);
        let own = own.filter(|line| !line.is_empty() && *line != ssh_file::HEADER);
        lines.extend(own.map(str::to_owned));
    };
    let Ok(mut document) = text.parse::<toml_edit::DocumentMut>() else {
        add(text);
        return lines;
    };
    let known: Vec<String> = document
        .iter()
        .map(|(key, _)| key.to_owned())
        .filter(|key| {
            let key = key.as_str();
            PROFILE_KEYS.contains(&key)
                || key == crate::extras::COMMENT
                || crate::gateway::KEYS.contains(&key)
        })
        .collect();
    // What is left once the known values are taken out, with the comments
    // that stood around them.
    for key in known {
        let Some((key, item)) = document.as_table_mut().remove_entry(&key) else {
            continue;
        };
        let text = |decor: Option<&toml_edit::RawString>| {
            decor
                .and_then(|raw| raw.as_str())
                .unwrap_or_default()
                .to_owned()
        };
        add(&text(key.leaf_decor().prefix()));
        let Some(value) = item.as_value() else {
            add(&item.to_string());
            continue;
        };
        if let Some(list) = value.as_array() {
            // A station holds no "#".
            for line in list.to_string().lines().filter(|line| line.contains('#')) {
                add(line);
            }
        }
        add(&text(value.decor().suffix()));
    }
    add(&document.to_string());
    lines
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::{duplicate, read};
    use super::*;
    use crate::sessions;

    struct Home(crate::testdir::TestDir);

    const WEB: &str = "# Managed by Lotse.\n# lotse-folder: Prod/Web\n# lotse-comment: the shop\n# mine\nHost web1\n    HostName web1.example.org\n    User me\n    Compression yes\n    ProxyJump bastion\n    IPQoS throughput\n    LocalForward localhost:8080 db:5432\n";
    const OFFICE: &str = "# my pc\nname = 'Büro PC'\nhost = 'pc17.example.org'\nuser = 'me'\ndomain = 'CORP'\nfolder = 'Prod/Desk'\nkeyboard-layout = 1031\ngateway = ['bastion']\n";
    const TREE: &str = "favorites = ['web1', 'rdp:Büro PC']\njump-hosts = ['web1']\n\n[[folder]]\nname = 'Prod'\nhosts = ['web1', 'office']\n";
    const TUNNELS: &str = "[[tunnel]]\nsession = 'web1'\nkind = 'dynamic'\nlisten = 1080\n\n[[tunnel]]\nsession = 'other'\nkind = 'dynamic'\nlisten = 1081\n";

    impl Home {
        fn new(name: &str) -> Self {
            let this = Self(crate::testdir::TestDir::new(&format!("kind-{name}")));
            fs::create_dir_all(this.0.join(".ssh/lotse_config.d")).expect("dir");
            fs::create_dir_all(this.config().join("lotse/rdp.d")).expect("dir");
            for (path, text) in [
                (
                    this.0.join(".ssh/config"),
                    "Include lotse_config.d/*.conf\n",
                ),
                (this.ssh("web1"), WEB),
                (this.rdp("office"), OFFICE),
                (this.config().join("lotse/sessions.toml"), TREE),
                (this.config().join("lotse/tunnels.toml"), TUNNELS),
            ] {
                fs::write(path, text).expect("write");
            }
            this
        }

        fn config(&self) -> PathBuf {
            self.0.join(".config")
        }

        fn ssh(&self, alias: &str) -> PathBuf {
            self.0.join(format!(".ssh/lotse_config.d/{alias}.conf"))
        }

        fn rdp(&self, id: &str) -> PathBuf {
            profile_file(&self.config(), id)
        }

        fn text(&self, name: &str) -> String {
            fs::read_to_string(self.config().join("lotse").join(name)).expect("read")
        }

        fn favorites(&self) -> Vec<String> {
            let tree = sessions::load(&self.0, &self.config());
            assert_eq!(tree.problems, Vec::<String>::new());
            tree.favorites.iter().map(|h| h.name().to_owned()).collect()
        }
    }

    /// What the dialog makes of it: the way goes along, the rest that the
    /// new kind does not have does not.
    fn as_kind(session: &NewSession, kind: Kind) -> NewSession {
        let mut new = NewSession {
            kind,
            name: session.name.clone(),
            host: session.host.clone(),
            user: session.user.clone(),
            folder: session.folder.clone(),
            favorite: session.favorite,
            ..NewSession::default()
        };
        new.extras.comment = session.extras.comment.clone();
        match kind {
            Kind::Rdp => new.gateway = chain::split(&session.ssh.jump),
            _ => new.ssh.jump = chain::join(&session.gateway),
        }
        new
    }

    #[test]
    fn an_ssh_session_becomes_an_rdp_session() {
        let home = Home::new("to-rdp");
        let (h, c) = (&home.0, &home.config());
        let web = Target::Ssh("web1".into());
        let new = as_kind(&read(h, c, &web).expect("read"), Kind::Rdp);
        // Shown before: what falls away, but not the way, which goes along.
        assert_eq!(
            lost_with_kind(h, c, &web, &new).expect("lost"),
            [
                "Saved tunnels: 1",
                "Forwardings of the ssh configuration: 1",
                "Compression",
                "Its place among the jump hosts",
                "Written by hand: # mine",
                "Written by hand: IPQoS throughput",
            ]
        );
        change_kind(h, c, &web, &new, None).expect("change");
        assert!(!home.ssh("web1").exists());
        let now = read(h, c, &Target::Rdp("web1".into())).expect("rdp");
        assert_eq!(
            (now.name.as_str(), now.host.as_str(), now.user.as_str()),
            ("web1", "web1.example.org", "me")
        );
        assert_eq!(
            (now.port.as_str(), now.folder.as_str()),
            ("3389", "Prod/Web")
        );
        assert_eq!(now.extras.comment, "the shop");
        assert_eq!(now.gateway, ["bastion"]);
        // Its places follow, its tunnel and its mark go, others stay.
        assert_eq!(home.favorites(), ["web1", "Büro PC"]);
        let tree = home.text("sessions.toml");
        assert!(tree.contains("hosts = [\"rdp:web1\", 'office']"), "{tree}");
        assert!(tree.contains("jump-hosts = []"), "{tree}");
        let tunnels = home.text("tunnels.toml");
        assert!(!tunnels.contains("web1") && tunnels.contains("other"));
    }

    #[test]
    fn an_rdp_session_becomes_an_ssh_session() {
        let home = Home::new("to-ssh");
        let (h, c) = (&home.0, &home.config());
        let office = Target::Rdp("office".into());
        let mut new = as_kind(&read(h, c, &office).expect("read"), Kind::Ssh);
        assert_eq!(
            lost_with_kind(h, c, &office, &new).expect("lost"),
            [
                "Domain: CORP",
                "Written by hand: # my pc",
                "Written by hand: keyboard-layout = 1031",
            ]
        );
        // The name has a space: refused, nothing written.
        assert!(change_kind(h, c, &office, &new, None).is_err());
        assert_eq!(fs::read_to_string(home.rdp("office")).expect("rdp"), OFFICE);
        // ssh gets one word, Lotse shows the name (GitHub issue 59).
        new.set_name(&read(h, c, &office).expect("read").name);
        assert_eq!(new.name, "Buero-PC");
        assert_ne!(new.title, new.name);
        let title = new.title.clone();
        change_kind(h, c, &office, &new, None).expect("change");
        assert!(!home.rdp("office").exists());
        let now = read(h, c, &Target::Ssh("Buero-PC".into())).expect("ssh");
        assert_eq!(
            (now.host.as_str(), &now.title),
            ("pc17.example.org", &title)
        );
        assert_eq!((now.port.as_str(), now.ssh.jump.as_str()), ("", "bastion"));
        assert_eq!(home.favorites(), ["web1", title.as_str()]);
        let tree = home.text("sessions.toml");
        assert!(tree.contains("hosts = ['web1', \"Buero-PC\"]"), "{tree}");
    }

    /// The same name in the other kind, and there and back again.
    #[test]
    fn the_name_can_stay_and_the_way_back_is_open() {
        let home = Home::new("back");
        let (h, c) = (&home.0, &home.config());
        let ssh = Target::Ssh("web1".into());
        let rdp = Target::Rdp("web1".into());
        let first = read(h, c, &ssh).expect("read");
        change_kind(h, c, &ssh, &as_kind(&first, Kind::Rdp), None).expect("there");
        let there = read(h, c, &rdp).expect("rdp");
        // No longer a favorite: neither under the old name nor the new one.
        let mut back = as_kind(&there, Kind::Ssh);
        // Nothing of what Lotse writes itself counts as written by hand.
        assert!(lost_with_kind(h, c, &rdp, &back).expect("lost").is_empty());
        back.favorite = false;
        change_kind(h, c, &rdp, &back, None).expect("back");
        let now = read(h, c, &ssh).expect("ssh");
        let lost = lost_with_kind(h, c, &ssh, &as_kind(&now, Kind::Rdp));
        assert!(lost.expect("lost").is_empty());
        assert_eq!((now.host, now.ssh.jump), (first.host, first.ssh.jump));
        assert!(!now.favorite);
        assert_eq!(home.favorites(), ["Büro PC"]);
        assert!(home.text("sessions.toml").contains("hosts = [\"web1\","));
    }

    /// Every line that the other kind does not take along is named.
    #[test]
    fn all_that_was_written_by_hand_is_named() {
        let home = Home::new("by-hand");
        let (h, c) = (&home.0, &home.config());
        let web = Target::Ssh("web1".into());
        let text = "# Managed by Lotse.\nServerAliveInterval 30\nHost web1\n    HostName web1.example.org\n    Port 2222\n    IdentityFile ~/.ssh/one\n    IdentityFile ~/.ssh/two\n    ForwardAgent /run/agent\n    Compression no\n    RequestTTY force\n    # last\n";
        fs::write(home.ssh("web1"), text).expect("write");
        let new = as_kind(&read(h, c, &web).expect("read"), Kind::Rdp);
        let lost = lost_with_kind(h, c, &web, &new).expect("lost");
        let by_hand = |lost: &[String]| -> Vec<String> {
            let lines = lost
                .iter()
                .filter_map(|l| l.strip_prefix("Written by hand: "));
            lines.map(str::to_owned).collect()
        };
        assert_eq!(
            by_hand(&lost),
            [
                "ServerAliveInterval 30",
                "IdentityFile ~/.ssh/two",
                "ForwardAgent /run/agent",
                "Compression no",
                "RequestTTY force",
                "# last",
            ]
        );
        assert!(lost.contains(&"Port: 2222".to_owned()), "{lost:?}");
        assert!(lost.contains(&"Key file: ~/.ssh/one".to_owned()));

        let office = Target::Rdp("office".into());
        let text = "# Managed by Lotse.\n# mine\nname = 'Office'  # shown\nhost = 'pc17.example.org' # old address\nport = 3390\ngateway = [\n  'bastion', # first\n]\nnotes = [\n  'one',\n]\n\n[extra]\nfoo = 1\n# end\n";
        fs::write(home.rdp("office"), text).expect("write");
        let new = as_kind(&read(h, c, &office).expect("read"), Kind::Ssh);
        let lost = lost_with_kind(h, c, &office, &new).expect("lost");
        assert_eq!(
            by_hand(&lost),
            [
                "# mine",
                "# shown",
                "# old address",
                "'bastion', # first",
                "notes = [",
                "'one',",
                "]",
                "[extra]",
                "foo = 1",
                "# end",
            ]
        );
        assert!(lost.contains(&"Port: 3390".to_owned()), "{lost:?}");
    }

    /// Where sessions.toml cannot be written any more, the session is
    /// changed all the same, and that is said.
    #[test]
    #[cfg(unix)]
    fn what_cannot_follow_is_a_warning() {
        let home = Home::new("warning");
        let (h, c) = (&home.0, &home.config());
        let web = Target::Ssh("web1".into());
        let new = as_kind(&read(h, c, &web).expect("read"), Kind::Rdp);
        // New files cannot be made beside it: the folder is read-only.
        let folder = c.join("lotse");
        let mode = |mode: u32| {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).expect("mode");
        };
        mode(0o500);
        let probe = fs::write(folder.join("probe"), "").is_ok();
        let outcome = change_kind(h, c, &web, &new, None);
        mode(0o700);
        if probe {
            return; // root: nothing is read-only
        }
        let Ok(Outcome::Saved(saved)) = outcome else {
            panic!("{outcome:?}");
        };
        assert!(saved.warning.is_some());
        assert!(home.rdp("web1").exists() && !home.ssh("web1").exists());
    }

    /// Nothing is lost where the session cannot change.
    #[test]
    fn a_refused_change_leaves_everything() {
        let home = Home::new("refused");
        let (h, c) = (&home.0, &home.config());
        let web = Target::Ssh("web1".into());
        let mut new = as_kind(&read(h, c, &web).expect("read"), Kind::Rdp);
        // A name that is taken.
        new.name = "büro pc".into();
        assert!(change_kind(h, c, &web, &new, None).is_err());
        // Neither a kind of its own files nor the same kind.
        new.name = "web1".into();
        for kind in [Kind::Ssh, Kind::Telnet] {
            let other = NewSession {
                kind,
                user: String::new(),
                ..as_kind(&new, kind)
            };
            assert!(change_kind(h, c, &web, &other, None).is_err(), "{kind:?}");
            assert_eq!(can_become(&web, kind), kind == Kind::Ssh);
        }
        // A tunnels.toml that cannot be read.
        fs::write(c.join("lotse/tunnels.toml"), "[[tunnel").expect("write");
        assert!(change_kind(h, c, &web, &new, None).is_err());
        fs::write(c.join("lotse/tunnels.toml"), TUNNELS).expect("write");
        // A second host in the file.
        let two = format!("{WEB}\nHost web2\n    HostName web2.example.org\n");
        fs::write(home.ssh("web1"), &two).expect("write");
        assert!(change_kind(h, c, &web, &new, None).is_err());
        assert_eq!(fs::read_to_string(home.ssh("web1")).expect("ssh"), two);
        assert!(!home.rdp("web1").exists());
        assert_eq!(home.text("sessions.toml"), TREE);
        assert_eq!(home.text("tunnels.toml"), TUNNELS);
        // The sessions that go through it are named.
        fs::write(home.ssh("web1"), WEB).expect("write");
        let copy = duplicate(h, c, &web).expect("copy");
        let file = home.ssh(&copy);
        let text = fs::read_to_string(&file).expect("copy");
        fs::write(&file, text.replace("ProxyJump bastion", "ProxyJump web1")).expect("write");
        let lost = lost_with_kind(h, c, &web, &new).expect("lost");
        let way = format!("The way of the sessions that go through it: {copy}");
        assert!(lost.contains(&way), "{lost:?}");
    }
}

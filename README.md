# Lotse

Lotse is a native remote client: SSH terminal tabs driven by the system OpenSSH
client, an SFTP browser on the same connection, port forwardings ("tunnels"),
RDP tabs using FreeRDP, and tabs for VNC, telnet, serial lines, files over SFTP,
FTP and FTPS. Sessions are kept in a tree in the sidebar. The
operating concept follows MobaXterm.

At present Lotse runs on Linux and is developed and tested on Debian 13
(trixie). macOS and Windows are targets, but not ported; see docs/PORTING.md.
Version 1.2.1 is built as a package, but has not been published.
docs/FEATURES.md compares Lotse with MobaXterm.

License: GPL-3.0-or-later.

Further documents: docs/ARCHITECTURE.md (how it is built), docs/PACKAGING.md
(package, release, repository, CI), docs/PORTING.md (macOS and Windows),
CHANGELOG.md, and the manual page `lotse(1)`.

## How far it is tested

Nearly everything was tested under Xvfb against servers on 127.0.0.1: a private
sshd, `freerdp-shadow-cli3` and an own RDP test server. Not tested: a Wayland
session, real SSH servers, and a Windows RDP server beyond its certificate
question. STATUS.md lists this per feature. The section "Known limits" below
names the most important points.

## Install

### The Debian package

There is no public repository and no released package yet. Build the package
yourself (see docs/PACKAGING.md), then install it:

    sudo apt install ./lotse_1.2.1-1_amd64.deb

The package depends on `openssh-client`. Installing the package was not tested
on the development host.

### Build from source (Debian 13)

Build dependencies:

    rustc cargo meson ninja-build pkgconf gettext
    libgtk-4-dev libadwaita-1-dev libvte-2.91-gtk4-dev
    libsecret-1-dev freerdp3-dev libwinpr3-dev libvncserver-dev
    libgio-2.0-dev-bin desktop-file-utils appstream

To see Lotse's colored symbols, also when run from the tree, GTK needs the
SVG loader of `librsvg2-common` (the package depends on it).

Lotse builds with the Rust of Debian 13 (rustc 1.85). Run it from the tree:

    cargo run

Or build and install with Meson:

    meson setup builddir
    meson compile -C builddir
    meson install -C builddir

The Debian package needs vendored crates (`scripts/vendor.sh`, then
`dpkg-buildpackage -us -uc -b`). docs/PACKAGING.md has the details, also for
arm64, releases and an APT repository.

### Checks

    cargo fmt --check
    cargo clippy -- -D warnings
    cargo test
    # the core uses no function of one system; needs libstd-rust-dev-wasm32
    cargo check -p lotse-core --target wasm32-unknown-unknown
    scripts/smoke-test.sh        # needs xvfb and dbus
    scripts/ui-test.sh           # UI tests, same requirements, openssh-server,
                                 # openssh-sftp-server and breeze-icon-theme
                                 # (the symbols are tried with Breeze too)

### Translations

The user interface is English with a German translation (`po/de.po`).
`po/update-po.sh` refreshes `po/lotse.pot` and all translations. `cargo run`
finds no installed catalog; set `LOTSE_LOCALEDIR` to a directory with compiled
catalogs to see a translation.

## First start

Lotse is a single instance: starting it again raises the existing window. It
takes no host or file arguments.

The window opens with one local terminal tab. The sidebar shows the session
tree. Without any favorites or folders it is empty and offers a button that
lists the hosts of `~/.ssh/config`. The same switch is in "Settings": "Show
hosts from ~/.ssh/config".

At the start Lotse creates only its directory for control sockets,
`$XDG_RUNTIME_DIR/lotse/`, with a lock file. It writes other files only when
you change a setting, create a session, accept an RDP certificate, keep a
tunnel, or drag files out of the SFTP browser.

## The window

From top to bottom: the title bar with the window buttons, the toolbar, the
sidebar next to the tabs, and a status bar.

The toolbar has one button per function, each with a colored symbol and its
text: **Session** (the dialog for a new session), **Tools**, **View**,
**Split**, **MultiExec**, **Tunneling**, **Settings** and, at the right,
**Help** (keyboard shortcuts, about Lotse). Split and MultiExec stay pressed
while two tabs are shown or while input goes to several terminals; pressed
again, they end it. "View" sets the sidebar, the size of the toolbar (large
symbols above the text, or compact beside it; `toolbar` in settings.toml),
how the view is split and the color scheme.

### Sidebar and session tree

At the left edge of the window is a rail of vertical tabs: **Sessions**,
**Tools** and **Sftp**. The double arrow above them collapses and expands the
sidebar (also Ctrl+Shift+B); a tab chosen while it is collapsed opens it.
"Sftp" is there only while the selected tab is a connected SSH session (see
"The SFTP browser"). "Tools" lists the tools of Lotse, each a row with its
symbol: ping and port check of the selected session, opening all sessions of
the selected folder, the symbol of a folder, tunnels, a new SSH key, find
and record in the terminal, MultiExec, import and export.

The session view has the quick-connect field on top (see "Quick connect"),
then a filter field and these parts:

- **Favorites**: the hosts named in `favorites` in
  `~/.config/lotse/sessions.toml`, and sessions that are marked as favorite
  themselves.
- **User sessions**, the top node of the tree: the folders of
  `sessions.toml`, nested to any depth, with the number of hosts in each. Sessions created in Lotse and RDP profiles name their
  own folder. A session without any place is listed below the folders.
- **SSH configuration**: all hosts of `~/.ssh/config`, read-only. This section
  is off by default (Settings).

Each row shows the symbol of its kind (SSH, SFTP, FTP, RDP, VNC, telnet or a
serial line), the name, and a green dot while a tab to that host is connected.
A session can have a symbol of its own instead (Linux, Windows, database,
web, network, container, star: "Bookmark" in its dialog); folders are shown
in the colors of the icon theme and can get one of these symbols too
("Tools", "Symbol of the Selected Folder…"). The symbols are Lotse's own
drawings; an overview is in `docs/design/icons-sheet.png`. A double click or
Enter opens the host in a new tab. The filter matches names and host names.

The tree is read when the window opens. "Refresh" in Settings or
Ctrl+Shift+R reads the files again. Problems in the files are shown as one
line below the tree, with a tooltip.

A click with the right mouse button on a row, or the menu key, opens its menu:

- On a session: "Edit…", "Duplicate", "Move to Folder…" and "Delete…". Editing
  opens the dialog with what the session file says; what you added to the file
  by hand stays. Hosts that come from `~/.ssh/config` can only be moved, since
  Lotse never changes that file; moving lists them in `sessions.toml`.
- On a folder: "New Session Here…", "New Folder…", "Rename Folder…" and
  "Delete Folder…". Deleting a folder deletes no session: they move one folder
  up.
- On the free area: a new session or folder at the top.

Deleting asks first. A stored RDP password is not removed with its profile: it
belongs to host and user, and another profile may use it. Remove it with the
password manager of your desktop.

`sessions.toml` holds folders and favorites. You can write it by hand; the
menu of the tree changes it and keeps your comments:

    favorites = ["web1", "rds1"]

    [[folder]]
    name = "Databases"
    hosts = ["db1", "db2"]

    [[folder.folder]]
    name = "Test"
    hosts = ["db-test"]

A name in it means an SSH alias first, then an RDP profile (by file name or
by its `name`). `rdp:NAME` always means the profile.

### Quick connect

The entry above the session tree (Ctrl+Shift+L, which opens the sidebar and
its view Sessions if needed) accepts:

- `host`, `user@host`, `user@host:port`, also with `ssh://` in front. An IPv6
  address with a port needs brackets: `[2001:db8::1]:2222`. `host` may be an
  alias from `~/.ssh/config`.
- `rdp://host`, `rdp://user@host:port`, `rdp://DOMAIN\user@host`.
- `rdp://NAME`, where NAME is an RDP profile (see "RDP").
- `telnet://host` or `telnet://host:port` (see "Telnet and serial lines").
- `serial:/dev/ttyUSB0` or `serial:/dev/ttyUSB0:115200`: 8 data bits, no
  parity, one stop bit, no flow control. Other settings need a stored session.
- `sftp://host`, `sftp://user@host:port`: a tab with the files only.
- `ftps://user@host:port` and `ftp://user@host:port` (see "FTP and FTPS").
- `vnc://host` or `vnc://host:port`, port 5900 by default (see "VNC").

Input with a leading `-`, spaces, slashes or shell metacharacters is refused,
because such values could reach a shell through a `ProxyCommand`. This also
refuses `DOMAIN\user` for SSH; such a login needs a `Host` entry with `User`.

While you type, a list suggests SSH aliases and RDP profiles. Up and Down
select, Enter takes the suggestion, Escape closes the list.

### Opening a session from the command line

    lotse --connect NAME

opens the session NAME in a tab, as the session tree names it: an SSH alias,
the name of an RDP profile or of another session, or its kind and file name,
such as `rdp:office` or `telnet:switch` (the same names as in
`sessions.toml`). If Lotse runs already, the session opens in its window. An
unknown name is reported on standard error, and the exit status is 1.

### Tools

The "Tools" menu of the toolbar works on what is selected in the session tree.
The same helpers are at the end of the menu of a row: "Ping" and "Check Port"
for a session (greyed out for a serial line), "Open All Sessions" for a folder.

- **Ping the Selected Session**: four pings to the host of the session, with
  the number of answers and the average time. For SSH sessions the host is
  what `ssh -G` says, so aliases and `HostName` apply; `ProxyJump` does not
  (the ping goes straight to the host).
- **Check the Port of the Selected Session**: opens a TCP connection to the
  port of the session and closes it again at once; nothing is sent. Open,
  closed (refused) or no answer within 5 seconds.
- **Open All Sessions of the Selected Folder**: every session of the folder
  and of its folders, each once, in the order of the tree. From 11 sessions
  on, Lotse asks first.
- **Generate SSH Key…**: makes a key pair with `ssh-keygen` (Ed25519, RSA
  4096 or ECDSA 521), by default in the first free `~/.ssh/id_TYPE`,
  `id_TYPE_2`, ... An existing file is never replaced. The passphrase goes to
  `ssh-keygen` through a pipe (Lotse is its askpass program), never in an
  argument, a file or the environment; a key that was to have a passphrase
  but opens without one is deleted again. The dialog then shows the public
  key to copy.

### Tabs

Each tab has the symbol of its kind, a title and a close button. The "+" after
the last tab opens a local terminal (the program in `$SHELL`).

The first tab, with a house, is the start page: a quick connect field, the
buttons "New session" and "Local terminal", and the sessions opened last from
the tree or the start page as tiles (kept in
`~/.local/state/lotse/recent.toml`). It is shown when the last tab closes; a
tab that is chosen or opened leaves it.

The title of a tab is the target for SSH, the profile name for RDP and "Local"
for a local shell; a title set by the shell appears only as a tooltip.

A local tab closes when its shell ends. SSH and RDP tabs stay open after the
end and show why, so that the last output or the error can be read. Both then
offer "Connect again", which starts the session again in the same tab.

A terminal tab whose output changes while another tab is shown has its title
in bold and in the accent color until it is selected.

### Terminal

The "Tools" menu of the toolbar has entries for the terminal tab that is
shown; the colors and the font are under "Settings".

- **Find…** (Ctrl+Shift+F) opens a bar below the terminal. It looks for the
  text as typed, upper and lower case counting as the same, in everything the
  terminal still holds (10,000 lines). Enter and "Earlier" go towards older
  output, "Later" towards newer; Escape closes the bar.
- **Record the Output / Stop** writes what the terminal shows from then on
  into a file that you choose, as plain text without colors, until you stop it,
  close the tab or end Lotse. A bar above the terminal names the file while it
  is written. An existing file is replaced, as the file chooser asks, and
  keeps its permissions; a new one can be read by you alone. What the
  recording does not do:
  - Lines are written once they are complete, a moment after they appeared.
    What you type at a password prompt does not appear unless the program
    shows it.
  - The screen of a full-screen program (an editor, `less`, `top`) is not
    recorded; the recording goes on when the program ends. If you stop the
    recording while such a program runs, its screen can be at the end of the
    file.
  - The terminal does not say whether a full-screen program is running. While
    it holds less than one screen of output (a new tab, or after `clear`,
    which erases the earlier output), Lotse can only tell by a line it
    remembers. When that line is gone, it waits: the lines are written once
    more than a screen of output is there, or when the recording stops. What
    is erased or leaves the screen in a burst before that is not recorded:
    the line of the `clear` command itself, lines between two `clear`
    commands with little output in between, and all but the last screen of a
    long output right after `clear`. The file then says "[Lotse: output may
    be missing here]". A recording begun on an empty terminal starts writing
    in the same way.
  - A recording that is started inside a full-screen program goes on, when
    the program ends, with the screen that comes back, which shows what was
    there before; the file has the same note.
  - A line that a program changes after it was complete (a progress display
    that goes up again) is recorded as it first was.
  - If more is written at once than the terminal keeps, the file says
    "[Lotse: output is missing here]". Changing the width of the window while a lot is
    written can lose the lines of that moment.
- **Terminal Colors and Font…** (in "Settings") has four color sets (Dark,
  Light, Solarized dark, Solarized light) and the font. Both apply to all
  terminals at once.

- **MultiExec: Send Input to Several Terminals…** asks which terminal tabs
  take part; at least two. From then on, what you type or paste in one of
  them goes to all of them, at once. While it is on,
  - an orange band above the tabs says so, with the number and the names of
    the terminals, and has the "Stop MultiExec" button;
  - every terminal that takes part has an orange frame and a bar that says
    so, and its tab is orange.

  It ends with "Stop MultiExec", when one of the terminals that take part is
  closed or its session ends, and with the window. It is never stored and
  never on after a start. A tab that is opened later does not take part.
  Typing in a terminal that does not take part stays there. Limits:
  - Not passed on: what you do with the mouse in a program, and text that is
    dragged into a terminal.
  - Keys are passed on as the first terminal sends them. A program that has
    switched its terminal to another keyboard mode (some full-screen
    programs do, for the arrow keys) may read them differently.
  - Text from an input method (dead keys such as `^` and the accents,
    compose, Chinese, Japanese or Korean input) is passed on when it reaches
    the terminal that has the keyboard. This was tested only with stand-ins;
    compare the terminals once before you rely on it.

Pasting text with a line break into a terminal asks first and shows the
first lines, because a shell runs every complete line at once. This holds for
Ctrl+Shift+V, Shift+Insert, Ctrl+Shift+Insert and the middle mouse button.
The middle mouse button always pastes; programs that use the mouse themselves
(tmux, mc) do not get that click. With MultiExec on, the question says to how
many terminals the text goes.

Tabs can be dragged onto another tab to take its place.

### Split view

"Split" shows a second tab beside the selected one, and pressed again goes back
to a single view. "View" chooses how: "Side by side", "One above the other",
or "Single view"; the button then turns on the way chosen last. There are two
panes, not more.

- The tab in the second pane stays a tab in the strip, where it is marked. Its
  session is not touched.
- The selected tab is never in both panes. Selecting the tab of the second pane
  swaps the two.
- With only one tab open, splitting opens a local terminal in the second pane.
- RDP tabs never go into the second pane, and RDP fullscreen ends the split.
- The status bar, copy, paste, SFTP, Tunnel and "close tab" follow the pane
  that the keyboard was in last. Ctrl+Shift+O moves the keyboard to the other
  pane.
- The split is not stored; a new window starts with a single view.

### Keyboard shortcuts

All shortcuts use Ctrl+Shift, so that the other keys stay with the programs in
the terminal. "Help", "Keyboard Shortcuts" lists those of the window in the
program; the keys of the tab strip and of the terminal below are only here.

| Keys | Action |
|---|---|
| Ctrl+Shift+T | New local terminal tab |
| Ctrl+Shift+W | Close the tab |
| Ctrl+Shift+C / Ctrl+Shift+V | Copy / paste in a terminal tab |
| Ctrl+Shift+F | Find in the output of a terminal tab |
| Ctrl+Shift+Page Down / Page Up | Next / previous tab |
| Ctrl+Shift+L | Go to the quick connect entry |
| Ctrl+Shift+O | Go to the other pane of the split view |
| Ctrl+Shift+F6 | Put the keyboard on the tab strip |
| Ctrl+Shift+B | Show or hide the sidebar |
| Ctrl+Shift+R | Refresh: read sessions, profiles, settings and saved tunnels again |

On the tab strip (after Ctrl+Shift+F6):

| Keys | Action |
|---|---|
| Left, Right, Home, End | Walk along the tabs |
| Enter or Space | Select the tab and go into it |
| Escape | Go back into the selected tab |
| Delete | Close the tab |
| Ctrl+Shift+Left, Right, Home, End | Move the tab itself |

There is no shortcut for the tab Sftp, the tunnel dialog or the "New session"
dialog.

### Settings

The "Settings" menu has the window buttons ("As the system", or "Always
minimize, maximize, close" for desktops such as GNOME that show "close"
alone), "Show hosts from ~/.ssh/config", "Sidebar follows the tab" (see "The
SFTP browser"), the colors and the font of the terminals, and "Refresh". The
color scheme of the window (Dark, Follow system, Light; dark is the default)
and the size of the toolbar are in the "View" menu. All of them are stored in
`~/.config/lotse/settings.toml`. A settings file that cannot be read is
reported and never overwritten.

## SSH sessions

An SSH tab runs the system `ssh` in a terminal. `~/.ssh/config` and everything
it configures (keys, agents, jump hosts, host key checks) apply unchanged.
Passwords and passphrases are asked for by ssh itself in the terminal; Lotse
does not see or store them. Lotse adds only the options for connection sharing
described below.

### Where sessions come from

- **`~/.ssh/config`** and the files it includes. Lotse reads them only to list
  hosts: every concrete alias of a `Host` line becomes a host. Patterns,
  negations and names starting with `-` create no entries. `Match` conditions
  are not evaluated, so hosts behind them are not listed. How a connection is
  made is always decided by ssh, not by Lotse's reading.
- **`~/.ssh/lotse_config.d/NAME.conf`**: sessions created with "New session".
  Each is an ordinary ssh configuration file with one `Host` block. Folder and
  favorite are comments in it (`# lotse-folder: Office/Floor 1`,
  `# lotse-favorite: yes`). The name is the ssh alias, so it is one word of
  letters, digits, dots, dashes and underscores. A new session never
  overwrites an existing file. The dialog also sets key file, jump host, X11
  and agent forwarding, a command at login, keepalive and port forwardings;
  they are stored as the ssh options of the same meaning (`docs/FORMATS.md`).

### The "New session" dialog

"Session" in the toolbar (or "New Session Here…" in the tree) opens the
dialog at once. A row of tiles at the top chooses the
kind: SSH, SFTP, FTP (with a switch for FTPS, on by default), RDP, VNC,
Telnet or Serial. Below are the basic settings of that kind: host, port and
user, or device and line settings. The rest is in tabs, shown only for the
kinds that need them:

- **Advanced**: key file, keepalive, command at login, X11 and agent
  forwarding, compression, and whether the file browser follows the terminal folder from
  the start (SSH); clipboard and decoding (RDP).
- **Terminal** (SSH, telnet, serial): a font and colors for this session
  instead of those of the settings, and a folder: every tab of the session is
  then recorded into a new file there (`lotse-SESSION-DATE-TIME.log`), as
  "Record Output" does by hand. Empty, the default, means no recording. A
  recording holds what is typed and shown as plain text.
- **Network** (SSH): jump host and port forwardings. A `ProxyCommand` that
  you wrote into the file by hand is shown there, marked "set by hand", and
  kept as it is; the dialog sets no jump host next to it. HTTP and SOCKS
  proxies are planned for later.
- **Bookmark**: name, folder in the tree, a symbol and favorite.

"OK" saves, "Cancel" closes. Editing a session opens the same dialog; the kind
cannot be changed there. Where these values are stored is described in
`docs/FORMATS.md`.

### The one change to ~/.ssh/config

For ssh to read the files in `~/.ssh/lotse_config.d/`, `~/.ssh/config` needs
one line at its top:

    Include lotse_config.d/*.conf

When the first SSH session is saved and the line is missing, Lotse asks
("Change the SSH Configuration?"). The dialog shows the line, the file and the
path of the backup. Cancel is the default. Only after "Add Line":

- the old file is copied to `~/.ssh/.config.lotse-backup-N`,
- the line is put at the top; the rest stays byte for byte, a symbolic link
  stays a link, and the mode is kept.

Lotse changes nothing else in that file, and never without this question. It
does not touch a file that is read-only, hard-linked, not yours, or that
changed after the question was shown; it then asks again or reports the reason.
An existing Include of that directory is left alone. If `~/.ssh/config` does
not exist, it is created with this line and there is no backup.

### Shared connections

The first tab to a host opens a shared connection (OpenSSH `ControlMaster`)
with a control socket in `$XDG_RUNTIME_DIR/lotse/`. Further tabs to the same
host, the SFTP browser and the tunnels use that connection and need no second
login.

- Lotse ends a shared connection with its last tab, at the end of the program
  (also on SIGINT, SIGTERM and SIGHUP), and at the next start after a crash.
  `ControlPersist=10` is the safety net.
- If another Lotse instance of the same user is running (for example in a
  second login session), neither of them ends connections; the last one to end
  cleans up.
- Without `XDG_RUNTIME_DIR`, or if the socket path is unusable, the tab still
  opens, a message says that the connection is not shared, and SFTP and tunnels
  are not available for that tab.
- The dot in the tree and in the status bar shows whether the shared connection
  answers (`ssh -O check`, asked every 2 seconds). Where that cannot be asked,
  it shows that the ssh process is running.
- For an SSH tab the status bar shows fields, each on a ground of its own:
  the dot with host and port and the user as `ssh -G` reads them from your
  configuration, how long the connection stands, and how many tunnels run on
  it (named in the tooltip); then the state of the ControlMaster. None of it
  is asked from the server.
- Before ssh starts, the terminal of an SSH tab shows a short notice of Lotse,
  framed with "#": target, user, whether the file browser is there, whether
  the connection is shared, and the jump hosts (`ProxyJump`), all as `ssh -G`
  reads them. It is shown again when the session starts again in the tab,
  and it is part of a recording of the tab.
  `connection-notice = false` in `settings.toml` switches it off. Lotse
  writes it into the terminal only; it is not sent to the server.
- The load of the server (CPU, memory, network, how full / is) can be shown
  as further fields. It is off by default; switch it on under Settings,
  "Server Load in the Status Bar" (`server-load = true`), or for one session
  in its dialog (tab Advanced: as in the settings, on, off). Every 5 seconds,
  while the tab is the one worked in and its connection stands, Lotse runs
  `env LC_ALL=C df -P /; head -n 1 /proc/stat; cat /proc/meminfo /proc/net/dev`
  over the shared connection: no second login, nothing is changed on the
  server. CPU and network are counted between two answers, so they appear
  after the second. The network counts all interfaces but loopback and the
  virtual ones of containers, bridges, virtual machines and tunnels; bonds
  and VLANs may still count twice. A server without /proc (BSD, for example)
  shows only how full / is; one that answers nothing Lotse understands
  shows "Server load not available" and is not asked again over that
  connection; one without a POSIX shell (Windows) is asked every 80 seconds
  and shows nothing. Note that each question starts your login shell on the server
  with its start files (.bashrc and the like), and that a command forced by
  the server (`ForceCommand`, `command=` in authorized_keys) or a session
  recording there sees every question; failed or slow questions are asked
  less often, up to every 80 seconds.

## The SFTP browser

The files of an SSH tab are in the tab **Sftp** of the rail, which is there
only while the tab that is worked in is a connected SSH session; for every
other tab and on the start page it is not shown at all. The sidebar follows
the tab that is worked in:

- When an SSH tab is connected, the tab Sftp appears, is chosen by itself and
  shows the files of that host. Every SSH tab has its own browser with its
  own folder.
- When another tab is selected, the sidebar follows: the files of a connected
  SSH tab, "Sessions" (or "Tools", if chosen last) for every other tab (local
  terminal, RDP, VNC, telnet, serial, and SFTP or FTP tabs, which show their
  files in the tab). An SSH tab that is not connected yet has no tab Sftp
  until its connection stands.
- In a split view the sidebar follows the half that is worked in.
- If you choose "Sessions" or "Tools" by hand, this tab keeps away from its
  files (showing the one of the two chosen last). Choosing "Sftp" by hand
  lets it follow again.
- A hidden sidebar (Ctrl+Shift+B) is not shown by this.
- Switch it off with "Sidebar follows the tab" in the
  settings menu, or `sftp_sidebar_auto = false` in `settings.toml`. Then the
  tab Sftp still appears, but only a click on it shows the files.

The browser speaks SFTP over the shared connection of the tab
(`ssh -S socket -s sftp` in effect). It needs no second login, and it needs
that shared connection.

Its toolbar has small colored symbols, each with a tooltip: parent folder,
download the selection, upload, read the folder again, new folder, new file,
delete the selection, home folder (where the session started), and hidden
files. Then a path field with a button
that goes there, the list with name, size and date, and below it the "Follow
terminal folder" check box. "New folder" asks for a name in a small popup; the
new folder is made in the folder that is shown and selected; "New file" makes
an empty file the same way. Neither overwrites anything that exists.

A right click on a row selects it and opens a menu: Download, Rename…,
Permissions…, Delete…, New File… and New Folder…. The Delete key deletes, F2
renames. Every change on the server asks first:

- Delete names how many entries and which (the first five, then how many
  more), and says that the server has no trash. A folder with content asks
  a second time and says how many entries it holds.
- A symbolic link is deleted as a link; what it points to stays. Deleting a
  folder never follows a link inside it.
- ".." and the folder that is shown cannot be deleted.
- Rename refuses a name that exists.
- Permissions shows read, write and run for owner, group and others;
  set-user-ID, set-group-ID and sticky bits stay as they are. Links have no
  permissions of their own and are left out. Where the server does not
  tell the permissions (FTP without them), they cannot be changed here.

A click on a column header sorts; folders always come first. A double click enters a folder. A symbolic
link is entered if the server says that it leads to a folder. In the sidebar
the first row is "..", which goes up; it is never part of a selection.

### Opening a file

A double click on a file in the sidebar downloads it and opens it with the
program of the desktop for its type:

- It goes into a folder of the tab below `~/.cache/lotse/open/` (mode 0700),
  each file 0600 and never executable, also where it is executable on the
  server. Text opens in its editor; for programs, installers, packages, shell
  scripts and launchers, the desktop asks for the program: the file is
  opened, never run. A link opens the file it leads to.
- When the program changes the file, Lotse asks whether to write it back to
  the server, and says so if the file on the server changed since it was
  opened. Without "Upload" nothing is uploaded. Writing back replaces the
  file through a temporary file like every upload.
- The folder and its files are removed when the tab closes and when Lotse
  ends; what a crash left is removed at the next start.

### Follow the terminal folder

With the "Follow terminal folder" check box on, the browser shows the folder
that the shell in the terminal is in. The check box works at once; for a
session of Lotse it is stored in its file (`# lotse-follow-folder: yes`), for
other tabs it holds for the tab. The button next to it, "Go to the folder of the
terminal", does that once.

This works only if the remote shell reports its folder with the OSC 7 escape
sequence. Many shells do not by default. If nothing is reported, the button
shows a hint with one line for `~/.bashrc` on the server and a button that
copies it:

    PROMPT_COMMAND+=('printf "\033]7;file://%s%s\033\\" "$HOSTNAME" "$PWD"')

The line needs bash 5.1 or newer. Lotse never sends it to the terminal and
never changes files on the server. There is no ready line for zsh or fish. A
folder with `%` in its name is refused or misread with this line.

The reported folder is a claim of whatever runs in the terminal. It only
chooses which folder of the already open connection is shown.

### Upload and download

- **Download**: select entries, press the download button and choose a target
  folder. Whole folders are copied with their content.
- **Upload**: the upload button offers "Files…" and "Folder…"; they go into the
  folder that is shown.
- **Drag and drop**: files dropped from a file manager onto the list are
  uploaded. Rows dragged out of the list are downloaded into
  `~/.cache/lotse/drag/` first and offered to the target from there; such
  folders are removed at a start of Lotse once they are a day old. Drag and
  drop with a real pointer and a real file manager was not tested.
- **Transfer panel**: below the list. One transfer runs at a time per tab;
  others wait. The panel shows the name, progress, speed, the number waiting,
  a cancel button, and how the last transfer ended.
- Before an existing file is replaced, Lotse asks: Keep, Replace or Cancel,
  optionally for all other files. Existing folders are merged without a
  question.
- The time of the last change is kept in both directions. Permissions are not
  copied from this computer; a file that replaces one on the server takes
  the permissions of the old one, and its owner where the server allows it
  (otherwise the result says so).
- A download is written to a hidden file `.NAME.lotse-part-…` in the target
  folder and renamed when it is complete. Cancelling removes it.
- An upload that replaces a file is written to a hidden file
  `.NAME.lotse-…` in the same folder on the server, readable for its owner
  only while it fills (where the old permissions are known), and renamed onto the file when it is complete: with
  `posix-rename@openssh.com` where the server offers it, else by moving the
  old file aside first; FTP uses RNFR/RNTO. If the transfer breaks off or is
  cancelled before, the old file stays as it was and the hidden file is
  removed; if that fails, the result names it. Once the rename has begun it
  is finished even if the transfer is cancelled.
- Where the folder on the server takes no new file, it does not let the file
  be replaced (a sticky folder), or the file there is a symbolic link, Lotse
  asks once per transfer whether to overwrite the file in place, and says
  that a broken-off transfer then leaves it incomplete. Without a yes nothing
  is uploaded. An FTP server that follows links in its listing does not show
  them as links.

### Limits of the SFTP browser

- No renaming or deleting of remote files and no new files. The browser lists,
  uploads and downloads, makes folders, and writes back a file that was opened
  by double click, after asking.
- Symbolic links, devices and sockets inside a folder are never followed or
  copied; they are counted and reported. A link that you select by itself is
  followed once.
- Names of the server that cannot be one plain file name here (such as `..` or
  names with `/`) are left out and counted.
- A transfer is limited to 200 000 entries and a depth of 64 folders. A
  directory with more than 500 000 entries is not listed.
- A running listing cannot be cancelled; a transfer can.
- Only OpenSSH's SFTP server was tested.

## Tunnels

"Tunneling" opens the port forwardings of the SSH tab that is worked in. They run
on the shared connection (`ssh -O forward`, `ssh -O cancel`) and belong to the
connection, not to the tab: they end with its last tab.

The dialog has a form for a new tunnel and a list of the tunnels of this
connection. Three kinds:

| Kind | Meaning |
|---|---|
| Local port to a host behind the server | a port of this computer leads to `host:port` as seen from the server (`ssh -L`) |
| Port of the server to a host on this side | a port of the server leads to `host:port` as seen from this computer (`ssh -R`) |
| SOCKS proxy through the server | a port of this computer is a SOCKS proxy (`ssh -D`) |

- **Loopback only.** There is no field for a bind address. Local ports and
  SOCKS proxies listen on the loopback address of this computer. For a port on
  the server, Lotse asks for the loopback address as well, but the server
  decides: with `GatewayPorts yes` in its configuration it listens on all
  addresses.
- The port is 1 to 65535. The target is `host:port` with a plain host name, an
  IPv4 address, or an IPv6 address in brackets.
- Each tunnel in the list has a Start or Stop button and two switches:
  - **Keep for this session** stores the tunnel for the session's alias.
  - **Start with every connection of this session** is off by default and has
    to be turned on per tunnel. Such a tunnel is started once when the
    connection first answers. A failure is shown as a message and not repeated.
    A connection that was silent for some seconds and answers again counts as
    a new one: its automatic tunnels are started again.
    A tunnel that you stopped by hand stays stopped.
- The list shows what this Lotse process started. Forwardings from your own ssh
  configuration are not shown.

Kept tunnels are in `~/.config/lotse/tunnels.toml`:

    [[tunnel]]
    session = "web1"
    kind = "local"        # "local", "remote" or "dynamic"
    listen = 8080
    host = "localhost"    # not for "dynamic"
    port = 80
    auto = true           # only if it starts by itself

Lotse rewrites this file as a whole when you change something in the dialog:
comments and invalid entries in it are lost then. A file that is no valid TOML
is reported in the dialog and never overwritten.

## Telnet and serial lines

A telnet or serial tab is a terminal like the others: search, recording,
MultiExec and the offer to connect again work there too. Lotse itself is the
program in that terminal (`lotse --telnet HOST PORT`, `lotse --serial ...`);
no other client is needed.

- **Telnet is not encrypted.** Everything typed, passwords too, goes over the
  network as it is. The first line of the tab says so. Lotse agrees to the
  server echoing, to "suppress go ahead" and tells its terminal type when it is
  asked; it refuses every other option. Without echo from the server the line
  is typed locally and sent with Enter; Ctrl+C and Ctrl+D are then part of
  the line, not an interrupt or the end.
- **Serial lines** are set with `stty`: speed, data bits, parity, stop bits and
  flow control, without waiting for a carrier. You need the right to open the
  device; on Debian that is membership in the group `dialout`. A line that the
  driver cannot set as asked is refused with the reason from stty.
- Not there: sending a break, file transfer over the line (XMODEM and the
  like), logging in with a stored password.

## SFTP tabs

"SFTP" in the dialog, or `sftp://` in quick connect, opens a tab with only the
files of a host, in two columns (see "Two columns"). ssh
logs in first in a small terminal in the tab, so that a password or a host key
question can be answered there; once the shared connection answers, the tab
shows the files. If the connection ends, the terminal is shown again with the
offer to connect again. Without shared connections (see "Shared connections")
an SFTP tab cannot show files.

### Two columns

SFTP and FTP tabs show two columns: this computer on the left, the server on
the right. Each column has its own path field, toolbar (parent folder, home,
read again, new folder, hidden files) and sorting by name, size or date.

- **Moving files:** select files or folders and press the arrow between the
  columns ("Upload the selection to the server" points right, "Download the
  selection to this computer" points left), drag them from one column into
  the other, or double-click a file. Everything goes into the folder that the
  other column shows. Files of the file manager can also be dropped on the
  server's column; the left column takes drops from the server's column only.
- **Transfers** are listed at the bottom, one row each: file, direction,
  progress, speed and a button that cancels that transfer (a waiting one is
  just taken out of the queue). The list folds away with its heading, which
  shows how many transfers run or wait.
- **The divider** between the columns can be moved; where it was left is kept
  in `settings.toml` (`files-divider`) for every files tab.
- The sidebar shows the sessions for these tabs, not a second browser.

## FTP and FTPS

An FTP tab shows the files of an FTP server in two columns, as an SFTP tab
does (see "Two columns"), with upload and download in the queue of the
transfers.

- **FTPS** encrypts commands and data (AUTH TLS on the usual port 21; the
  older implicit FTPS on port 990 is not supported). Lotse never falls back to
  FTP if the server does not offer TLS. A certificate that the system trusts
  is taken; for one that it does not trust, such as a self-signed one, Lotse
  shows the fingerprint and asks, like for RDP. Accepted certificates are kept
  in `~/.config/lotse/ftp_known_hosts.toml`.
- **FTP without encryption** sends the password and every file readable over
  the network. Lotse asks each time a tab connects, and "Cancel" is the
  default; the further logins of that tab (for transfers, or after the server
  dropped the connection) use that answer.
- **Passwords** are asked for in a dialog and kept only if you switch on "Save
  in the keyring", in the password store of the system. Without a user the
  login is "anonymous".
- **Passive mode only.** The data connections go to the address of the
  server, whatever address the server names. Up to three connections are
  used at the same time, so that browsing goes on during a transfer; a server
  that allows fewer gets them one after the other.
- Names from the server are treated as hostile, as with SFTP: names with a
  slash, `..` or a line break are not shown, and no name reaches a command
  line in a way that could end it.
- Not there: active mode, implicit FTPS, resuming a broken transfer, servers
  whose listings have neither MLSD nor the usual Unix form of LIST.

## VNC

A VNC tab shows the desktop of a VNC server, through libvncclient, in the
same kind of tab as RDP: a worker process of its own for each connection,
the image scaled to the tab, fullscreen, and the bar above the image.

- **Not encrypted.** VNC sends the image and every key in the clear; the
  status bar says so. Use it on a network you trust; otherwise, **until VNC
  over TLS comes (planned after 1.0), lead it through an SSH tunnel** (see
  "Tunnels"):
  1. Open an SSH tab to the VNC server and press "Tunneling". Choose the type
     "Local port to a host behind the server", put a free local port, for
     example 5901, into "Port to listen on" and `127.0.0.1:5901` into "Leads
     to (host:port)" (the port of the VNC server on that machine; display
     `:1` is port 5901), then press "Start tunnel".
  2. Open `vnc://127.0.0.1:5901` in Lotse. The way over the network now runs
     inside SSH; the status bar still says "not encrypted", as it sees only
     the part from Lotse to the tunnel on this computer.
  3. Keep the SSH tab open: the tunnel ends with the last tab of that
     connection, and the VNC tab loses its server. To have the tunnel each
     time, switch on "Keep for this session" and "Start with every connection
     of this session" for it.
  4. Best let the VNC server listen on `127.0.0.1` only (TigerVNC:
     `-localhost`), so that it cannot be reached without the tunnel.
- **Password only.** Lotse asks for the password of the server (classic VNC
  authentication) and keeps it in the password store of the system if you
  switch on "Save in the keyring". The password itself does not cross the
  network; the server sends a challenge. Servers that offer only TLS
  ("VeNCrypt") or logins with a user name are refused with a message.
  TigerVNC in its default setting offers TLS and the VNC password; Lotse
  takes the password, without TLS.
- **The size follows the tab** if the server supports changing its size
  (TigerVNC does); otherwise the image is scaled.
- **Keys** go to the server as what they mean (keysyms), in the layout of
  this computer. Shortcuts such as Alt+Tab follow the "System shortcuts"
  button of the bar, as for RDP.
- **Clipboard:** text in both directions. TigerVNC and other servers with the
  extended clipboard get Unicode; older servers get Latin-1, and characters
  beyond it become "?". The server's text reaches the local clipboard as soon
  as it offers it; your text goes to the server when it changes while the
  image is in use.
- Not there: pictures in the clipboard, file transfer, the server's own
  cursor shape, view-only mode, listening for servers that connect back.
  Tested only against TigerVNC 1.15 on 127.0.0.1.

## Import and export

- **From MobaXterm:** Tools, "Import from MobaXterm…" (or the start page)
  reads a `.mxtsessions` file or `MobaXterm.ini`. SSH and RDP sessions are
  taken over with name, folder, host, port, user, command at the start,
  comment, the jump hosts as ProxyJump in the same order, and the SSH
  gateway of an RDP session. Other types and lines that cannot be read are
  left out and named with their line. Passwords, keys and host keys are
  never imported.
- **Between computers:** Tools, "Export Sessions…" writes the chosen
  sessions and folders, with their tunnels and settings, into one readable
  file; "Import Sessions…" reads it again. No passwords and no keys are in
  it, not even the name of a key file.
- Before anything is written, a preview lists the sessions with check boxes;
  a name that exists already is skipped unless you choose to rename or
  replace it. See docs/FORMATS.md, "Import from MobaXterm" and "Exported
  sessions".
- Not there yet: export into the format of MobaXterm.

## Desktops behind an SSH gateway

An RDP profile or a VNC session can name an SSH gateway in its file
(`gateway = "bastion"` for an SSH session, or `gateway-host`, `gateway-port`
and `gateway-user`; see docs/FORMATS.md). The tab then logs in to the gateway
first, in a small terminal of its own that asks for a password or a new host
key where ssh needs one, and keeps that shared connection. Lotse forwards a
port that the system finds free on 127.0.0.1 to the desktop and connects
there. An SSH session as gateway brings its jump hosts (ProxyJump) along.

- The certificate of an RDP server is checked and kept for the name of the
  desktop, not for 127.0.0.1, so a stored fingerprint stays that of the
  server. A server that sends the client on to another host is refused, as
  that host would be reached past the gateway.
- What failed is said: the gateway cannot be reached, it refused the login,
  or it cannot reach the desktop.
- Closing the tab ends the forwarding; the connection to the gateway ends
  when no other tab uses it.
- Through a gateway the password of the desktop is asked for each time and
  not kept in the password store: the same address behind two gateways can
  be two different desktops.
- The "New session" dialog does not show the gateway yet; it keeps one that
  the file names.

## RDP

An RDP tab shows the desktop of a server through FreeRDP 3. Each connection
runs in a worker process of its own, so a crash there ends one tab only.

- **NLA only.** Lotse connects with Network Level Authentication or not at
  all. TLS-only and classic RDP security are off, so that a password never goes
  to a server that has not been checked.
- **The size follows the tab** if the server supports that; otherwise the image
  is scaled.
- **Redirections** (RDS farms): every redirection asks for certificate and
  password again, also back to the same host. Farms that insist on RDSTLS will
  not work. This was tested against the own test server only.

### Profiles

A profile is one TOML file in `~/.config/lotse/rdp.d/`. The file name without
`.toml` identifies it. "New session" writes such files; the menu of the tree
edits, copies and deletes them, and you can do so by hand. They hold no
passwords. These keys are read:

| Key | Type | Meaning |
|---|---|---|
| `host` | string | Required. Host name or address. |
| `port` | integer | 1 to 65535. Default 3389. |
| `user` | string | Optional. `DOMAIN\user` is accepted if `domain` is not set. |
| `domain` | string | Optional. |
| `name` | string | Name in the tree and of the tab. Default: the file name. |
| `folder` | string | Place in the tree, such as `"Office/Floor 1"`. |
| `favorite` | boolean | Also list it under Favorites. |
| `keyboard-layout` | integer | Windows keyboard layout, such as `0x0407`. Default: derived from the local layout, then from the locale, then US. |
| `clipboard` | string | `"both"` (default), `"from-server"` or `"off"`. See below. |
| `decode` | string | `"auto"` (default), `"gpu"` or `"cpu"`. See below. |

Example:

    name = "Desk PC"
    host = "192.0.2.41"
    user = "admin"
    folder = "Office/Floor 1"
    favorite = true
    clipboard = "from-server"

Text values are limited to 511 bytes. A file with a missing or invalid `host`,
an invalid `port`, or a wrong `clipboard` or `decode` value is an error: the
profile is not used and the problem is shown below the tree. Unknown keys are
ignored. At most 1000 profiles are read. A profile is read again when it is
opened, so a change counts for the next tab.

`rdp://NAME` in quick connect opens the profile with that file name or `name`.
Upper and lower case do not matter; an exact spelling comes first.

### Certificates

Lotse does not use FreeRDP's certificate store. On the first connection to a
host and port it shows the certificate (issued to, issued by, SHA-256
fingerprint) and asks:

- "Trust and Connect" stores the fingerprint in
  `~/.config/lotse/rdp_known_hosts.toml` as `"host:port" = "fingerprint"`.
- "Connect Once" connects and stores nothing.
- Cancel ends the connection.

If the certificate later differs from the stored one, a warning shows both
fingerprints. A store that cannot be read is an error, never "first use".
Compare the fingerprint with the server through another channel before you
trust it.

### Passwords

The login dialog asks for user, domain and password. With "Save in the
keyring" the password is stored in the Secret Service (for example GNOME
Keyring) through libsecret, never in a file. It is stored only after a login
worked, used only for the profile's own host, and once per connection. After a
refused login Lotse asks again and never retries by itself. User names and
passwords are limited to 511 bytes.

### The bar above the image

| Button | Effect |
|---|---|
| Fullscreen | Shows the window in fullscreen. The bar stays visible, so there is always a way back. Changing the tab or the end of the session ends it as well. |
| Send Ctrl+Alt+Del | Sends that key combination to the server. |
| Scaling: fit / off | Fit scales the image to the tab. Off shows it 1:1, centered, without scroll bars; a larger image is cut off. |
| System shortcuts: on / off | On sends shortcuts such as Alt+Tab or Super to the server while the image has the focus. On is the default. The desktop may ask once for permission. |
| Disconnect | Ends the session. |

Lotse's own Ctrl+Shift shortcuts always stay local. The status bar shows the
target, "RDP · NLA", the resolution, the clipboard setting and the decoding
path. Shortcut inhibition was not tested under Wayland.

### RDP and the clipboard

**While the RDP image has the focus, the server can read text and pictures in
your clipboard,** also without you pasting anything there: the protocol lets the
server ask for them at any time. That includes a password or a screenshot you
have copied elsewhere and that is still in the clipboard when you click into the
image. Without the focus, Lotse gives out nothing. Other contents, such as
files, are never given out.

Pictures go both ways as plain pixels (the CF_DIB format of Windows, up to 64
MiB of pixels, which is 4096 by 4096, and at most 16384 pixels a side);
transparency is laid over white on the way to the server. A picture of the
server is taken apart in the worker process and offered here as PNG. Text is
limited to 16 MiB.

Each profile in `~/.config/lotse/rdp.d/` can restrict this, also in the "New
session" dialog:

    clipboard = "both"          # default
    clipboard = "from-server"   # what is copied there can be pasted here,
                                # nothing of yours goes to the server
    clipboard = "off"           # the clipboard channel is not opened

Any other value is an error, and the profile cannot be opened; `rdp://NAME` is
refused as well if NAME may mean such a profile. Misspelt keys are not noticed
(`clipbord` is ignored), nor is `clipboard` below a `[table]` line, so check the
status bar, which shows what applies. Upper and lower case do not matter in NAME
or in host names; an exact spelling comes first. A file that cannot be read, or
whose `name` is not a quoted word, is only recognised by its file name. A change
counts for tabs opened after it; reconnecting in an open tab keeps the old
setting.

A typed address takes over the strictest clipboard setting of all profiles with
the same host and port. Only the plain form `rdp://NAME` (without user; port
3389 counts as none) that names a profile uses that profile's own setting,
unless NAME is also the host of that profile. Host names are compared as text
and IP addresses by value (not short forms such as `127.1`): a profile that
names the same machine differently does not count, nor does a file too broken to
tell its host.

### RDP decoding

    decode = "auto"   # default: graphics hardware where FreeRDP can use it
    decode = "gpu"
    decode = "cpu"

The image is always painted in memory. FreeRDP can only decode H.264 with the
graphics hardware (VA-API), and only if it was built for that; the FreeRDP of
Debian 13 is not. There, all three settings decode on the CPU exactly as before,
and the status bar says "CPU decoding", with "(GPU not available)" if the
profile asks for the GPU. With a FreeRDP that can, "auto" and "gpu" ask the
server for H.264 and the status bar says "GPU decoding (H.264)"; FreeRDP then
falls back to the CPU by itself if the device cannot be opened and does not
report that; an error while decoding ends the connection. This path has never
run and is untested: set `decode = "cpu"` if it gives trouble.

## Files and directories

`~/.config` and `~/.cache` stand for `XDG_CONFIG_HOME` and `XDG_CACHE_HOME`.
All configuration is plain text (TOML or ssh configuration); there is no
database.

| Path | Read | Written | Content |
|---|---|---|---|
| `~/.ssh/config` and its includes | yes | once, see above | SSH hosts for the tree. One Include line is added after your consent. |
| `~/.ssh/.config.lotse-backup-N` | no | once | Copy of `~/.ssh/config` before that change. |
| `~/.ssh/lotse_config.d/*.conf` | through the Include | yes | SSH sessions created in Lotse. Editing changes the lines of the dialog's options only. |
| `~/.config/lotse/sessions.toml` | yes | yes | Favorites and folders of the tree. |
| `~/.config/lotse/settings.toml` | yes | yes | Color scheme, "show ssh hosts". |
| `~/.config/lotse/rdp.d/*.toml` | yes | yes | RDP profiles. No passwords. |
| `~/.config/lotse/rdp_known_hosts.toml` | yes | yes | Fingerprints of accepted RDP certificates. |
| `~/.config/lotse/tunnels.toml` | yes | yes, as a whole | Tunnels kept for sessions. |
| `~/.cache/lotse/drag/` | yes | yes | Files dragged out of the SFTP browser, removed after a day. |
| `$XDG_RUNTIME_DIR/lotse/` | yes | yes | Control sockets of shared SSH connections and a lock file. |
| `~/.config/lotse/sessions.d/*.toml` | yes | yes | Telnet, serial, SFTP, FTP, FTPS and VNC sessions. No passwords. |
| `~/.config/lotse/ftp_known_hosts.toml` | yes | yes | Fingerprints of accepted FTPS certificates. |
| Secret Service | yes | yes | RDP, FTP and VNC passwords, if you chose to save them. |

Environment variables: `LOTSE_LOCALEDIR` (translation catalogs), `SHELL` (the
program of a local tab), `XDG_RUNTIME_DIR`, `XDG_CONFIG_HOME`,
`XDG_CACHE_HOME`. FreeRDP's `WLOG_*` variables are removed for the worker on
purpose, because they could make it log secrets.

## Known limits

- **Linux only.** There is no macOS or Windows build.
- **Test coverage.** See "How far it is tested". In particular not tested: a
  Wayland session, real SSH servers with `ProxyJump` or `Match exec`, a Windows
  RDP server (keyboard, clipboard, pictures, redirection), a slow or lossy
  network, SFTP servers other than OpenSSH.
- **GPU decoding** has never run (see "RDP decoding").
- Sessions and folders are managed from the menu of the session tree; hosts
  that come from `~/.ssh/config` can only be moved there, not changed.
- The files are not watched; use "Refresh" after changing them by hand. All
  files and their formats are described in `docs/FORMATS.md`.
- The status bar shows no latency.
- In an RDP tab a finger can click but not drag.
- VNC is not encrypted and knows only password logins (see "VNC").
- Error texts from FreeRDP, libvncclient and the RDP and VNC workers are
  English.
- The OSC 7 hint exists for bash only.
- `tunnels.toml`: hand edits made while Lotse runs are lost with the next
  change in the dialog.
- Downloads: someone who can write to the target folder at the same time can
  swap a folder for a link between the check and the use. If Lotse is killed, a
  `.lotse-part` file can stay behind.
- A shared connection whose login completes while the program ends is left to
  `ControlPersist`.
- No X11 forwarding server, no Flatpak, no remote file editing. These are
  non-goals.

## License

GPL-3.0-or-later. See LICENSE.

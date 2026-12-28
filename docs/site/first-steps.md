<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# First steps

## Starting Lotse

Lotse is a single instance: starting it again raises the existing window. It
takes no host or file arguments; a session of the tree is opened with
`lotse --connect NAME` (see [below](#opening-a-session-from-the-command-line)).

The window opens with one local terminal tab. The sidebar shows the session
tree. Without any favorites or folders it is empty and offers the next
steps: **New session**, **Import from MobaXterm…** and a button that lists
the hosts of `~/.ssh/config`. The same switch is in the settings, page
SSH: "Show hosts from ~/.ssh/config".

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
**Help** (this documentation with F1, keyboard shortcuts, what is new,
about Lotse). After an update, Lotse says once what is new in the version.
Split stays pressed while the selected tab is split; pressed again, it adds
a pane, up to four, and with four it goes back to a single view. MultiExec
stays pressed while input goes to several terminals; pressed again, it ends
it. "View" sets the
sidebar, whether its vertical tabs and the quick-connect field are shown
(`show-rail` and `show-quick-connect` in settings.toml) and how the view is
split; its last entry opens the appearance in the settings. **Settings**
(Ctrl+Comma) opens the [settings window](#settings).

Every dialog begins with a sentence about what it is for and has a **?** in
its header that opens its page of this documentation; a question has the
word **Documentation** below it instead. A setting whose meaning is not
plain has an **i** after it: a click (or Enter) shows a sentence or two
about it. The documentation opens in the browser, from the pages installed
with the package (`/usr/share/doc/lotse/html`), else from the website.

### Sidebar and session tree

At the left edge of the window is a rail of vertical tabs: **Sessions**,
**Tools** and **Sftp**. The double arrow above them collapses and expands the
sidebar (also Ctrl+Shift+B); a tab chosen while it is collapsed opens it.
"Sftp" is there only while the selected tab is a connected SSH session (see
"The SFTP browser"). "Tools" lists the tools of Lotse, each a row with its
symbol: ping of the selected session, the check of ports, opening all sessions of
the selected folder, the symbol of a folder, tunnels, a new SSH key, find
and record in the terminal, MultiExec, import and export.

The session view has the quick-connect field on top (see [Quick connect](#quick-connect)),
then a filter field and these parts:

- **Favorites**: the hosts named in `favorites` in
  `~/.config/lotse/sessions.toml`, and sessions that are marked as favorite
  themselves.
- **User sessions**, the top node of the tree: the folders of
  `sessions.toml`, nested to any depth, in the order of their names, with
  the number of hosts in each. Sessions created in Lotse and RDP profiles name their
  own folder. A session without any place is listed below the folders.
  The two buttons beside the filter open and close all folders. Lotse
  remembers which folders are closed, also after a restart.
- **SSH configuration**: the hosts of `~/.ssh/config` that are not under
  "User sessions" already. This section is off by default (settings, page
  SSH).

Each row shows the symbol of its kind (SSH, SFTP, FTP, RDP, VNC, telnet or a
serial line), the name, and a green dot while a tab to that host is connected.
A session can have a symbol of its own instead (Linux, Windows, database,
web, network, container, star: "Bookmark" in its dialog); folders are shown
in the colors of the icon theme and can get one of these symbols too
("Tools", "Symbol of the Selected Folder…"). The symbols are Lotse's own
drawings; an overview is in [the overview of the symbols](https://github.com/Der-Felix/lotse/blob/main/docs/design/icons-sheet.png). A double click or
Enter opens the host in a new tab. The filter matches names, host names,
users, ports and the comments of the sessions.
Ctrl+F goes to it while the keyboard is not in a tab, and letters typed in
the tree go into it.

The tree is read when the window opens. "Read Sessions and Settings Again"
in Tools or Ctrl+Shift+R reads the files again. Problems in the files are shown as one
line below the tree, with a tooltip.

Ctrl and a click add a row to the selection, Shift and a click select all
rows up to it. The menu of a row in a selection of several sessions acts on
all of them: "Open N Sessions", "Move to Folder…", "Delete…" (not for
hosts of `~/.ssh/config`, which are deleted one by one) and "Change Jump
Hosts…". With folders in the selection it acts on them and on the sessions in
them; "Move to Folder…" moves the selected sessions only. Enter opens every
selected session, and the key Delete asks to delete what is selected,
several folders as well, or folders and sessions together, with one
question. Ctrl+A selects every session and folder, and the arrow keys pass
over the headings.

A click with the right mouse button on a row, or the menu key, opens its menu:

- On a session: "Edit…", "Duplicate", "Move to Folder…" and "Delete…".
  Ctrl+C and then Ctrl+V copy the selected sessions as "Duplicate" does. Editing
  opens the dialog with what the session file says; what you added to the file
  by hand stays. Hosts that come from `~/.ssh/config` can be edited and deleted
  where their block is simple (see
  [editing hosts of ~/.ssh/config](session-types.md#editing-hosts-of-sshconfig));
  moving lists them in `sessions.toml`.
- On a folder: "New Session Here…", "New Folder…", "Rename Folder…" and
  "Delete Folder…". Deleting a folder moves its sessions one folder up. A
  box in the question, off at first, deletes Lotse's own sessions in it as
  well; hosts of `~/.ssh/config` are never deleted with a folder, they move
  up.
- On the free area: a new session or folder at the top.
- "Change Jump Hosts…" on a folder, a selection or the free area (then for
  all sessions) removes the jump hosts of the SSH sessions and the SSH
  gateways of the RDP and VNC sessions there, or replaces them with stations
  you enter. Hosts of `~/.ssh/config` are left as they are and named; change
  them in their own dialog.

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
its view Sessions if needed; while "Quick Connect Field" in "View" is off,
the field of the start page) accepts:

- `host`, `user@host`, `user@host:port`, also with `ssh://` in front. An IPv6
  address with a port needs brackets: `[2001:db8::1]:2222`. `host` may be an
  alias from `~/.ssh/config`.
- `rdp://host`, `rdp://user@host:port`, `rdp://DOMAIN\user@host`.
- `rdp://NAME`, where NAME is an RDP profile (see [RDP](session-types.md#rdp)).
- `telnet://host` or `telnet://host:port` (see [Telnet and serial lines](session-types.md#telnet-and-serial-lines)).
- `serial:/dev/ttyUSB0` or `serial:/dev/ttyUSB0:115200`: 8 data bits, no
  parity, one stop bit, no flow control. Other settings need a stored session.
- `sftp://host`, `sftp://user@host:port`: a tab with the files only.
- `ftps://user@host:port` and `ftp://user@host:port` (see [FTP and FTPS](session-types.md#ftp-and-ftps)).
- `vnc://host` or `vnc://host:port`, port 5900 by default (see [VNC](session-types.md#vnc)).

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
The same helpers are at the end of the menu of a row: "Ping" and "Check Ports…"
for a session (greyed out for a serial line), "Open All Sessions" for a folder.

- **Ping the Selected Session**: four pings to the host of the session, with
  the number of answers and the average time. For SSH sessions the host is
  what `ssh -G` says, so aliases and `HostName` apply; `ProxyJump` does not
  (the ping goes straight to the host).
- **Check Ports…**: whether ports of a computer answer; see
  [checking ports](#checking-ports).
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

### Checking ports

"Check Ports…", in "Tools" and in the menu of a session, shows which ports
of a computer answer. For a session it checks the port of the session at
once; without one, the fields are empty, for a computer that has no session
yet.

- **Host**: a name or an address. For an SSH session it is what `ssh -G`
  says, so aliases and `HostName` apply.
- **Ports**: single ports and ranges, such as `22, 80, 8000-8100`. "Usual
  Ports" fills in about fifty ports of common services: SSH, telnet, HTTP
  and HTTPS, RDP, VNC, SMB, mail, databases and others.

Each port gets a TCP connection that is closed again at once; nothing is
sent. A port is open, closed (the host refused) or gives no answer, which
often means a firewall. Up to 16 ports are all listed, of more only the open
ones, each with the service that usually runs there: the number alone
proves nothing. A port has 5 seconds to answer, or 3 when there are more
than 16; 64 are tried at a time. "Stop" ends the check, and so does closing
the window.

The connections go straight from this computer, not through jump hosts or
an SSH gateway. UDP is not checked. A check of many ports can set off an
alarm of a firewall or a monitoring system: check only computers that you
may.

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

A right click on a tab, or the menu key on it, opens its menu. "Bookmark This
Session…" opens the dialog of a new session with what the tab connects to, for
a connection opened by quick connect; the name is the host until you change
it. For a tab of a session in the tree the entry is "Edit Session…". "Close
Tab" closes it.

A local tab closes when its shell ends. SSH and RDP tabs stay open after the
end and show why, so that the last output or the error can be read. Both then
offer "Connect again", which starts the session again in the same tab.
"Close tabs when their session ends" in the settings (page General) closes them instead
after a regular end, such as `exit` or logging off; after an error, a lost
connection or a failed start they stay.

A terminal tab whose output changes while another tab is shown has its title
in bold and in the accent color until it is selected.

### Terminal

The "Tools" menu of the toolbar has entries for the terminal tab that is
shown; the colors and the font are in the settings, page Terminal.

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
- **MultiExec** sends what you type to several terminals at once; see
  [MultiExec](multiexec.md).


Pasting text with a line break into a terminal asks first and shows the
first lines, because a shell runs every complete line at once. This holds for
Ctrl+Shift+V, Shift+Insert, Ctrl+Shift+Insert and the middle mouse button.
The middle mouse button always pastes; programs that use the mouse themselves
(tmux, mc) do not get that click. With MultiExec on, the question says to how
many terminals the text goes.

Tabs can be dragged onto another tab to take its place.

### Split view

![An SSH tab split into three panes: the terminal, an SFTP tab and a local terminal](../design/after/6-split.png)

"Split" splits the selected tab: a second tab goes into a pane beside it.
Pressed again, it adds one more pane, up to four; with four, it goes back to
a single view. The arrow beside "Split", and "View", choose how: "Side by
side", "One above the other", or
"Single view", which ends the split of the selected tab; the button then
turns on the way chosen last. Two panes stand side by side or one above the
other; three are one large pane with two beside it the other way; four are
two rows of two. The dividers can be dragged.

- A split tab is one tab in the strip. It shows the name of the pane that is
  worked in and how many panes more, such as "+2"; its tooltip names all of
  them. The tabs in the other panes leave the strip while they are there;
  their sessions are not touched.
- Each tab has its own split: selecting another tab shows that one, and the
  split comes back with its tab.
- Each pane has a line with its name, "Move to Own Tab", which puts it back in
  the strip as a tab of its own, and a close button for that pane alone. The
  close button of the tab in the strip closes all its panes.
- The tab after the selected one goes into the new pane, if it is not split
  itself or an RDP tab; else a new local terminal.
- "Same session side by side" and "Same session one above the other" in the
  same menus (Ctrl+Alt+Shift+E and Ctrl+Alt+Shift+D) open the session of the tab
  that has the keyboard once more, in a new pane of the same tab. This works
  for SSH, telnet and local terminals. An SSH session goes over the shared
  connection where there is one, so without a new login; on Windows it logs
  in again.
- RDP tabs never go into a pane beside another tab, and RDP fullscreen ends
  the split.
- The status bar, copy, paste, SFTP, Tunnel and "close tab" (Ctrl+Shift+W) follow
  the pane that the keyboard was in last. Ctrl+Shift+O moves the keyboard to
  the next pane, round; Ctrl+Shift with an arrow key moves it to the pane at
  that side. Where there is none, the key goes to the program in the
  terminal.
- The split is not stored; a new window starts with a single view.


### Settings

![The settings, page Appearance, with the looks](../design/after/7-settings-appearance.png)

**Settings** in the toolbar, or Ctrl+Comma, opens the settings window. It
has a page for each area and a search field over all of them. Every change
applies at once; there is nothing to confirm. All of it is stored in
`~/.config/lotse/settings.toml`, which stays plain text, with its comments,
to change by hand as well. A settings file that cannot be read is reported
and never overwritten.

- **General**: the window buttons ("As the system", or "Always minimize,
  maximize, close" for desktops such as GNOME that show "close" alone),
  "Close tabs when their session ends", "What's new after an update"
  (`whats-new = false` switches off the note; Help, "What's New" still has
  it), and "Sign out when disconnecting" for RDP tabs (see [signing
  out](session-types.md#signing-out-when-disconnecting)).
- **Appearance**: the looks at the top set the color scheme of the window,
  the accent color and the colors of the terminals in one click: Lotse
  dark (the default), Lotse light, As the system, Solarized dark and light,
  Dracula, Nord, Gruvbox dark and light, One Dark and Tango. Below them each
  of these can be set on its own, and then no look counts as chosen: the
  color scheme (Dark, Follow system, Light), the accent color (Lotse's own,
  that of the desktop, or blue, teal, green, yellow, orange, red, pink,
  purple, slate; `accent-color` in settings.toml), the size of the text (90
  to 150 percent; the terminals keep their own font), the toolbar (large
  symbols above the text, or compact beside it), the vertical tabs of the
  sidebar and the quick-connect field.
- **Terminal**: the colors of the terminals, with a small picture of them:
  Dark, Light, Solarized dark and light, Dracula, Nord, Gruvbox dark and
  light, One Dark, Tango dark and light, and [your own](#own-colors-of-the-terminals);
  the font; the connection notice and the load of the server in SSH tabs.
  A session can have its own colors and font in its dialog.
- **SSH**: "Show hosts from ~/.ssh/config", "Edit hosts of ~/.ssh/config",
  "Include line in ~/.ssh/config" (see [the one change to
  ~/.ssh/config](session-types.md#the-one-change-to-sshconfig)) and "Sidebar
  follows the tab" (see [the file browser](file-browser.md)).
- **Keyboard Shortcuts**: other keys for the shortcuts of the window; see
  [keyboard shortcuts](shortcuts.md#changing-the-shortcuts).

![The settings, page Terminal, with a picture of the colors](../design/after/7-settings-terminal.png)

#### Own colors of the terminals

Each file in `~/.config/lotse/themes/` is a scheme of its own, named by the
file without `.toml` (letters, digits, `-` and `_`). "Copy to Own File…" on
the page Terminal writes the colors chosen there into a new file and opens
it; change it, then "Read Sessions and Settings Again" (Ctrl+Shift+R)
reads it, and the list offers it.

```toml
name = "My colors"        # shown in the lists; the file name if missing
foreground = "#d8dee9"
background = "#2e3440"
# Black, red, green, yellow, blue, magenta, cyan, white; then the same bright.
palette = [
  "#3b4252", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#88c0d0", "#e5e9f0",
  "#4c566a", "#bf616a", "#a3be8c", "#ebcb8b", "#81a1c1", "#b48ead", "#8fbcbb", "#eceff4",
]
```

Colors are written as `#rrggbb` or `#rgb`. A file with a mistake is not
used; Lotse names the file and the line. A name that a scheme of Lotse has
is refused. Settings and sessions that name a scheme whose file is gone
show the dark colors until it is there again.


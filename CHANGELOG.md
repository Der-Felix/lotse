<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Changelog

All notable changes to Lotse are documented in this file. The format is based
on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

The versions up to 1.2.1 were built as packages before the source was
published; none of them was uploaded.

## [1.11.1] - 2026-12-29

### Fixed
- A menu of the toolbar gives the keyboard back to the terminal. It stayed
  on the button: after a choice in the menu at "Split" or in "View", neither
  typing nor Ctrl+Shift with an arrow key reached the panes until a click
  into one. Those keys now also work while the toolbar has the keyboard
  (GitHub issue 42).
- The title bar shows the icon of Lotse instead of a general one, and the
  window tells X11 its icon, which desktops such as KDE show in the task
  bar (GitHub issue 60).

## [1.11.0] - 2026-12-28

### Added
- "Check Ports…" in "Tools" and in the menu of a session checks any ports
  and ranges of any computer, or about fifty usual ones, without nmap
  (GitHub issues 57 and 58). For a session it checks the port of the session
  at once, as "Check Port" did.
- A session of Lotse can change between SSH and RDP: the tiles of its dialog
  can be chosen. Its places in the tree follow, jump hosts become the SSH
  gateway and the other way round, and a question lists what the new kind
  does not have (GitHub issue 56).
- "Sign out when disconnecting" for all RDP sessions, in the settings, page
  "General"; a session can say otherwise (GitHub issue 45).
- An arrow beside "Split" with all ways to split, also with the same
  session. Ctrl+Shift with an arrow key goes to the pane at that side
  (GitHub issue 42).
- The name of an SSH session can have spaces and any other characters. ssh
  knows such a session by one word made of the name, which the tree shows in
  the tooltip: `ssh Web-Server-1` for "Web Server 1" (GitHub issue 59).

### Changed
- The icon of Lotse is the compass alone (GitHub issue 60).
- The settings, and "Move to Folder…" while nothing was typed, close with a
  click beside them (GitHub issue 54).
- "Keyboard Shortcuts…" in "Help" opens the page of the settings where they
  are changed; the window that only listed them is gone (GitHub issue 55).
- An RDP session that says nothing about signing out follows the settings,
  where it is off at first, as before.
- Sessions from MobaXterm keep names of several words.

### Fixed
- The menu of the session tree acts on all that is selected when folders are
  among it: "Delete…" deleted only the folder under the pointer (GitHub
  issue 62). It also opens the sessions in them and changes their jump
  hosts.
- A question that asks for a text, such as "New Folder…", has the keyboard in
  its field at once (GitHub issue 61).

## [1.10.1] - 2026-12-22

### Fixed
- The list of folders below the field of a folder closes when something else
  is clicked, also a free area of the dialog (GitHub issue 53). The same for
  the suggestions of the quick connect.

## [1.10.0] - 2026-12-18

### Added
- The field of the folder in the dialog of a session, and in "Move to
  Folder…", offers the folders that exist: typing shows those that
  contain the text, the arrow at the end of the field or the down arrow
  shows all of them, and a picked folder offers the folders in it
  (GitHub issue 52). A new folder can still be typed.
- Sessions are dragged onto a folder of the tree to move them there; with
  several selected, all of them go (GitHub issue 51). A drop on a session
  puts them into its folder, a drop on "User sessions" to the top.
- Files copied in a file manager are pasted on an RDP server, for example in
  its Explorer, folders with what is in them (GitHub issue 50). As with
  text, the server gets them only when it pastes while its image has the
  focus, and can read them only until something else is copied. Not yet in
  Lotse for Windows.

## [1.9.0] - 2026-12-15

### Added
- A settings window in the middle, opened with "Settings" in the toolbar
  or Ctrl+Comma: the pages General, Appearance, Terminal, SSH and Keyboard
  Shortcuts, with a search over all of them. Every change applies at once
  and stays in settings.toml.
- Looks that set the color scheme of the window, the accent color and the
  colors of the terminals in one click: Lotse dark and light, As the
  system, Solarized, Dracula, Nord, Gruvbox, One Dark and Tango.
- An accent color: Lotse's own, that of the desktop, or one of nine
  (`accent-color` in settings.toml).
- Terminal colors Dracula, Nord, Gruvbox dark and light, One Dark, Tango
  dark and light, and own schemes as TOML files in
  `~/.config/lotse/themes/`; "Copy to Own File…" starts one from the
  colors chosen.
- Keyboard shortcuts are changed in the settings: a click on a row and
  the new keys; keys of another shortcut are refused, and a changed row
  goes back to its default with one click.
- The note of what is new after an update can be switched off
  (`whats-new = false`).

### Changed
- The Settings menu is gone. View keeps the sidebar and the split, and
  "Refresh" is in Tools as "Read Sessions and Settings Again".
- The dialog for the colors and the font of the terminals is the page
  Terminal of the settings.
- Monokai, planned among the new terminal colors, is left out: the license
  of its colors is not clear.

## [1.8.1] - 2026-12-14

### Changed
- A split is one tab with up to four panes (GitHub issue 42): the tabs in
  its panes leave the strip, the tab shows the name of the pane worked in
  and how many more, and each tab keeps its own split. "Split" adds a pane
  up to four; three panes are one large and two beside it, four are two
  rows of two. Each pane has "Move to Own Tab" and a close button; the
  close button of the tab closes all its panes. Ctrl+Shift+O goes round
  the panes, and Next and Previous tab go past those in panes.

### Fixed
- A UI test of the two columns read a copied file before it was whole.

## [1.8.0] - 2026-12-14

Version 1.7.1 was prepared but never released; its changes are part of
1.8.0.

### Added
- Ctrl+C and Ctrl+V in the session tree copy the selected sessions, as
  "Duplicate" does (GitHub issue 44).
- MultiExec: "Only Here" in its band sends what is typed to one terminal
  for a while, and "All open terminals" in its dialog ticks them all
  (GitHub issue 47).
- RDP sessions can sign out on the server when "Disconnect" is clicked:
  "Sign out when disconnecting" in the session dialog (GitHub issue 45).
- A right click on a tab, or the menu key, opens its menu: "Bookmark This
  Session…" saves a connection opened by quick connect as a session, "Edit
  Session…" edits the session of the tree, and "Close Tab" (GitHub issue
  46).
- An RDP tab shows the files of its computer over SSH in the sidebar:
  "Connect over SSH" logs in with the host and user of the session, port 22
  (GitHub issue 48).
- "Open in Two Columns" in the files of the sidebar opens them in a tab of
  their own, this computer on the left. The left column of a files tab can
  show the server of another tab instead; files go from one to the other
  through this computer (GitHub issue 49).
- "Same session side by side" and "Same session one above the other" in
  "View" (Ctrl+Alt+Shift+E and Ctrl+Alt+Shift+D) open the session of the tab
  once more in the second pane of the split view: SSH, telnet and local
  terminals; SSH over the shared connection (GitHub issue 42).

### Changed
- MultiExec always shows its terminals side by side; the button "All at
  Once" is gone, and the end of a split brings the tiles back (GitHub
  issue 47).

### Fixed
- An RDP session that the user logs off or disconnects on the server ends
  regularly: with "Close Tabs When Their Session Ends" its tab closes, else
  it says that the connection has ended (GitHub issue 29).
- After saving a session the session tree no longer flashes at the top
  before it is back where it was scrolled to (GitHub issue 31).
- The "?" of a dialog and Help, Documentation open the pages installed with
  Lotse also under GNOME, whose desktop portal refuses file addresses
  (GitHub issue 38).
- F2 on an SSH session opens its dialog on the Bookmark tab with the name
  selected, and Escape closes it, also when the session has network
  options (GitHub issue 39).
- The filter of the session tree finds RDP sessions by their comment too
  (GitHub issue 40).
- Enter in the filter opens the session it found, if it found exactly one
  (GitHub issue 41).
- In the question before a paste of several lines, Enter pastes; Escape
  still cancels (GitHub issue 43).

## [1.7.0] - 2026-12-10

### Added
- After an update, the window says once what is new in the version; Help,
  What's New shows it again. The version that ran last is kept in
  `version.toml` of the state folder.
- A text size for the window: View, Text size (90 to 150 percent), stored
  as `text-size` in `settings.toml`. The terminals keep their own font.
- F2 in the session tree renames the selected folder, or opens "Edit" of
  the selected session with the keyboard on its name (GitHub issue 36).
- "Keyboard Shortcuts" shows the name of each shortcut for `[shortcuts]`
  in `settings.toml`, and its button "Change in settings.toml…" opens the
  file with every shortcut in it as a comment, by its name and with its
  keys (GitHub issue 33).

### Changed
- Windows: fields with text of fixed width (quick connect, the path of the
  file browser, addresses on the start page) and the terminals take
  Cascadia Mono, or Consolas where it is missing, instead of Courier New.
  A font chosen for the terminals stays.
- The questions of RDP, VNC and FTP connections (certificate, login,
  connecting without encryption) have the "?" at the top right, as the
  other dialogs, instead of a "Documentation" link in their text (GitHub
  issue 35).

### Fixed
- The filter of the session tree keeps its room above when the
  quick-connect field is hidden, and the room above and between the two
  fields is the same (GitHub issue 32).
- The filter of the session tree also finds sessions by their user, port
  and the comment written for them (GitHub issue 37).
- The first arrow key from the filter into the session tree selects the
  row it goes to, not only frames it; so does an arrow that passes over a
  heading (GitHub issue 34).

## [1.6.0] - 2026-12-10

### Added
- Windows: a setup program, `lotse-VERSION-windows-x86_64-setup.exe`, and a
  zip, `lotse-VERSION-windows-x86_64.zip`, in the release, both in the
  signed `SHA256SUMS`. The setup installs for the own user without
  administrator rights, with an entry in the Start menu, and its
  uninstaller removes only what it installed. `lotse.exe` has the icon of
  Lotse and its version.

### Security
- Windows: opening a file of a server by double click no longer gives
  scripts such as `.cmd`, `.js` or `.vbs` to their program, which would
  run them. Only documents (text, PDF, pictures, sound and video) open
  with their program; for any other type Lotse asks, and opens the file as
  text in Notepad or shows it in its folder. The file browser of the
  sidebar, where a double click opens a file, is not offered on Windows
  yet, so this could not happen in 1.5.2.
- Windows: the terminal starts `ssh` by its full path from `PATH`, never
  from the folder of Lotse or its current folder.
- Windows: files of a server whose names Windows takes as a device (`NUL`,
  `COM1`, `aux.txt`, …) or would change (a dot or space at the end) are not
  downloaded or opened.

### Fixed
- The CI on GitHub installs every package that the tests need
  (`python3-pyftpdlib`, `socat`, TigerVNC, `fonts-noto-core`, `iputils-ping`
  and the locale `de_DE.UTF-8`); without them it failed since 1.4.0. A test of the core no
  longer fails on macOS, whose file system refuses a file name that is not
  UTF-8.
- The check whether the local port of a tunnel is free waits a little
  longer for a process that is just starting and holds the port for a
  moment, instead of saying "in use already" on a busy machine.

## [1.5.2] - 2026-12-09

1.5.1 was prepared but not released; its changes are part of this
version.

### Added
- Ctrl+F goes to the filter of the session tree while the keyboard is not
  in a tab; in a terminal, RDP or VNC tab the key stays with the program
  there. Letters typed in the tree go into the filter (issue #16).
- Deleting a folder can delete the sessions in it as well, with a box in
  the question that is off at first. Hosts of `~/.ssh/config` still only
  move one folder up (issue #17).
- "View" can hide the vertical tabs of the sidebar and the quick-connect
  field (`show-rail`, `show-quick-connect` in settings.toml); both are shown
  by default (issues #19, #21).
- Ctrl+Shift+E and Ctrl+Shift+D split the view side by side and one above
  the other (issue #24).
- The keys of the shortcuts can be changed in `[shortcuts]` of
  settings.toml, for example `new-tab = "<Ctrl>t"`; "Keyboard Shortcuts"
  shows the keys in use (issue #20).
- MultiExec shows its terminals side by side, all at once; "All at Once"
  in its band goes back to one tab at a time (issue #25).
- The MultiExec dialog has the "?" of the help at the top right, as the
  other dialogs with a header do (issue #23).
- "Close Tabs When Their Session Ends" in the settings menu
  (`close-ended-tabs` in settings.toml, off by default) closes SSH, telnet,
  serial and RDP tabs after a regular end; after an error, a lost
  connection or a failed start the tab stays with what it says (issue #29).
- "Offered as jump host" in the session dialog puts an SSH session first
  in the lists of jump hosts and SSH gateways (`jump-hosts` in
  sessions.toml; issue #30).
- A code map of the source: docs/graph/GRAPH_REPORT.md and an interactive
  graph on the website, made with graphify for every release.
- The README shows how to install Lotse from the APT repository.
- SSH sessions without a change of ~/.ssh/config: "Only in Lotse" in the
  question about the Include line keeps the file as it is, and every ssh
  of Lotse reads its own ~/.config/lotse/ssh_config instead (issue #9).

### Changed
- MultiExec is marked more quietly: a plain band above the tabs with an
  orange edge, a thin orange line around each of its terminals and the
  orange edge of their tabs; the bar inside each terminal is gone
  (issue #25).

### Fixed
- The key Delete on several selected folders deleted only the first; it
  now asks once and deletes all of them, also together with selected
  sessions (issue #18).
- Ctrl+A no longer selects the headings of the session tree, and the arrow
  keys pass over them, also when coming from the filter (issues #21, #22).
- The title bar showed two icons on Windows (and on KDE Plasma): the window
  icon of the desktop's button layout is left out, Lotse's own stays
  (issue #26).
- The import and export dialogs have room below the header bar and at the
  end of their content (issue #27).
- A click in the session tree brings the keyboard there also on a heading,
  below the rows and for the menu of a row; before, keys such as Delete or
  F2 could still go to the terminal (issue #28).
- The second pane of a split view no longer has a line of its own beside
  the one of the divider.
- After saving a session the session tree stays where it was scrolled to
  instead of jumping to the top (issue #31).
- An SFTP tab now and then showed "Process ended" instead of the files:
  the connection that ssh leaves in the background could be ended by the
  hangup of the login terminal.
- Windows: the RDP channel waited a little less than asked for.

## [1.5.0] - 2026-12-08

### Added
- A preview of Windows: the source builds and runs on Windows with MSYS2
  (UCRT64), see docs/PACKAGING.md. There is no download for Windows yet.
  There, each tab, file browser and tunnel logs in by itself, as OpenSSH
  for Windows shares no connections.
- Several sessions can be selected in the tree with Ctrl and Shift; their
  menu opens, moves or deletes all of them. Enter opens the selected
  sessions, the key Delete asks to delete them. More than ten are opened
  only after a question, as with a folder; moving starts from the folder
  the sessions share.
- Two buttons beside the filter of the session tree open and close all
  folders. Closed folders stay closed after a restart (in
  `~/.local/state/lotse/folds.toml`).
- A click with the middle mouse button on a tab closes it.
- Import: the jump hosts and SSH gateways of all sessions can be kept as in
  the file, removed, or replaced by stations entered in the preview. A
  session whose jump hosts cannot be used is shown with the reason and can
  be imported with removed or replaced ones.
- "Change Jump Hosts…" in the menu of a folder, of several selected
  sessions and of the free area (all sessions) removes or replaces the jump
  hosts and SSH gateways of those sessions at once.

### Changed
- Export to MobaXterm: an RDP session whose SSH gateway has several
  stations is written with all of them, as MobaXterm writes such a line,
  instead of being left out.
- Import from MobaXterm or a file: sessions whose name is taken are listed
  first, with their choice to skip, rename or replace. Where the file holds
  several kinds of sessions, a check box for each kind takes or leaves all
  of its sessions, for example to import only RDP.
- The reports at the end of an import or export can be selected and
  copied, and scroll where they are long.
- Folders in the session tree are in the order of their names, at every
  depth, with numbers by their value ("Rack 2" before "Rack 10"). New
  folders were added at the end before.

### Fixed
- The section "SSH configuration" lists only the hosts that "User sessions"
  does not hold already: no session made or imported in Lotse, and no host
  in a folder.
- Import from MobaXterm: sessions whose jump hosts or SSH gateway log in
  as a user of a domain (`me@corp.example`, `CORP\me`) are imported
  instead of left out, and such users can be typed for jump hosts and SSH
  sessions. A command at the start that ssh would not take is left out
  instead of the whole session.
- Session dialog, tab "Network": the labels "SSH gateway, in order" and
  "Jump hosts, in order" and their "i" are level with the line of fields
  beside them (GitHub issue 15).

## [1.4.2] - 2026-12-07

### Added
- "Log In as Another User…" in the menu of an SSH session opens it once
  with a user typed there; the session itself stays as it is.

### Changed
- A shared SSH connection ends once no tab runs a session on it, not only
  when the last tab is closed. Connecting again in a tab whose session
  ended logs in anew, with the message that the server shows before the
  login.
- The names of one `Host` line of the SSH configuration, such as
  `Host db.example.org db`, are one entry in the tree, with the further
  names beside the first. Filter, quick connect and sessions.toml still
  know every name.

## [1.4.1] - 2026-12-07

### Changed
- The session dialog is as high as the tab in front needs, without an empty
  area below its fields.
- A click beside a dialog closes it. A dialog with input stays open once
  something in it was changed; questions stay until answered.

### Fixed
- Import from MobaXterm: sessions with `;  logout` before their settings are
  no longer left out as unreadable.
- A failed login to an SSH gateway names the reason again when it took long
  enough for its terminal to be shown, instead of ending after "failed:".

## [1.4.0] - 2026-12-04

Tunnels without a terminal tab, help in the program, and guides.

### Added
- Tunnel management: "Tunneling" lists all saved tunnels with their state,
  to start, stop, edit and delete, and starts them with Lotse if wanted. A
  new tunnel is made in a dialog with a drawing of its way for each kind
  (local, remote, SOCKS), the option of ssh to copy and how to use it. The
  tab "Network" of the session dialog lists the tunnels of the session.
- Tunnels run without a terminal tab, over the shared connection of their
  session, and end with Lotse. Lotse asks for passwords, passphrases and
  unknown host keys itself, one question at a time, and names the session
  and the station.
- Tunnels may listen on all addresses (`bind-all`), have a name, and start
  with Lotse (`on-start`); notes for ports below 1024 and ports in use, with
  the program that holds them.
- Help in the program: "Documentation" (F1) first in the menu "Help"; every
  dialog has a sentence about what it is for and a "?" for its page of the
  documentation; settings such as jump hosts, the agent, X11, the gateway,
  the shared connection, following the terminal folder, listening on all
  addresses and recording have an "i" with a short explanation; empty
  lists say what to do next.
- The package installs the documentation pages in
  `/usr/share/doc/lotse/html`; building it needs `python3-markdown`.
- Documentation: ten guides with pictures (the first SSH session, jump
  hosts, RDP behind an SSH gateway, a database over a local tunnel, a SOCKS
  proxy for the browser, editing a file of the server, MultiExec, moving
  from MobaXterm, passing sessions on, editing hosts of `~/.ssh/config`),
  and the pages "Troubleshooting" and "Security". The page about tunnels
  describes the new tunnels, with the drawing of each kind. A shorter
  README.

### Changed
- Forwardings in the ssh file of a session are shown in the tab "Network"
  with a note, and can be turned into tunnels of Lotse; new ones are made as
  tunnels of Lotse only.
- The tunnel dialog of an SSH tab is replaced by the overview.
- The note in the session dialog for VNC recommends the SSH gateway (tab
  "Network") instead of an SSH tunnel.
- Every file of the source names its license (`GPL-3.0-or-later`) in an
  SPDX line, or in `REUSE.toml` where it cannot carry one.

### Fixed
- A tunnel started right after its port was typed in the editor could fail
  with "Port … is in use already.": the two checks of the port met.
- A login to an SSH gateway that worked could be reported as failed, with
  an empty reason, when the computer was busy: the hangup of its terminal
  ended the connection that ssh had just put into the background.

## [1.3.0] - 2026-12-03

Jump hosts in order, hosts of `~/.ssh/config` edited in place, and
MobaXterm in both directions.

### Added

- Several jump hosts as an ordered list in the tab "Network" of the session
  dialog: a host with port and user, or an SSH session of the tree; add,
  remove, move up and down. Stored as `ProxyJump` with commas; a chain
  written by hand is read the same way.
- The SSH gateway of RDP and VNC is the same list, set in the tab "Network"
  (`gateway = [...]` in the file; the form before is still read). The
  forwarding to the desktop goes over the whole way.
- The way is shown in order in the notice of an SSH tab, in the login
  terminal of a gateway and in the status bar; when it breaks, the message
  names the station.
- The MobaXterm import takes an RDP gateway of several stations over.
- Hosts of `~/.ssh/config` can be edited and deleted from the menu of the
  session tree, where their block is simple: one name, no pattern, not in a
  Match block, in `~/.ssh/config` or a file of yours below `~/.ssh`. Only the
  options changed in the dialog are written, each in its own line; comments,
  indents, order and everything else stay byte for byte. Every write is shown
  before and after and asked for; a copy is made first, once per run, and the
  last five copies are kept. Other blocks and options that Lotse cannot show
  are shown read-only with the reason. Switched off with
  `edit_ssh_config = false` in settings.toml or in Settings.
- Symbol, comment, terminal look and recording folder of hosts of
  `~/.ssh/config`, kept in `sessions.toml` (`[ssh-host.NAME]`).
- Export into a `.mxtsessions` file of MobaXterm (format choice in the
  export dialog), SSH and RDP with host, port, user, command, jump hosts,
  gateway, symbol and comment. A report after the export names what was
  left out or not taken along.
- The import from MobaXterm also reads a page of HTML with `mobaxterm:`
  links, such as the one MobaXterm exports, without running its script.
- The symbol number of MobaXterm is kept from an import for an export back.
- Export as a page of HTML: folders and sessions for a browser, links that
  start SSH and RDP sessions in MobaXterm (check box "Insert links for
  MobaXterm"), and the sessions of Lotse in it, which both imports read
  again without loss.
- Simple hosts of `~/.ssh/config` go into the export (check box "Include
  hosts of ~/.ssh/config", on by default) and become sessions of Lotse when
  imported.

### Fixed

- A shared connection over jump hosts ended with the first tab that used it,
  and took the other tabs, the file browser and the tunnels along; the
  login of a gateway over jump hosts did not stay at all. (Jump hosts that
  are not plain `[user@]host[:port]`, such as `ssh://` addresses, are left
  to ssh and keep the old behaviour.)

## [1.2.1] - 2026-12-03

Correction round after a test under KDE Plasma with Breeze.

### Fixed

- Every symbol that Lotse names is its own drawing, compiled into the
  program, and no longer depends on the icon theme of the desktop (those
  that GTK draws itself, such as the window buttons, stay GTK's). Under KDE Plasma with
  Breeze the rows of the file browser had no symbols and "Tunneling" showed
  the picture for a missing symbol.
- The button beside "Follow terminal folder" has its own symbol and the
  tooltip "Go to the folder of the terminal now, once".

### Changed

- The file browser shows colored symbols for folders, file types and links
  (a link with a small arrow). The theme's symbols of folders and files are
  taken only where the theme draws them in colors.
- The tools of the file browser are 16 pixels, evenly spaced; locked ones
  are visibly dimmed.
- Sizes are shown in steps of 1024 as "4 B", "2.2 K", "35 M", "2.1 G".

## [1.2.0] - 2026-12-02

Layout round: the window is laid out after the model
of MobaXterm, with Lotse's own colors, fonts and symbols.

### Changed

- A title bar of its own (window buttons as the desktop places them, app
  icon and name) above a toolbar with Session, Tools, View, Split,
  MultiExec, Tunneling, Settings and Help: symbols of 32 pixels in Lotse's
  colors above their text, or compact with 16 pixels beside it
  (`toolbar = "large" | "compact"` in `settings.toml`, also in "View").
  Split and MultiExec show their state.
- A rail at the left window edge with a double arrow that collapses and
  expands the sidebar, and the vertical tabs Sessions, Tools and Sftp. Sftp
  is there only while the selected tab is a connected SSH session, and is
  chosen when the connection stands unless `sftp_sidebar_auto` is off.
- Quick connect sits above the session tree; the row across the window is
  gone. The tree has "User sessions" as its top node.
- The file browser of the sidebar: small colored tool buttons, a path field
  with a "Go" button, ".." as the first row, and "Follow terminal folder" as
  a check box below the list, stored per session of Lotse.
- An upload that replaces a file on the server (SFTP and FTP) writes a
  hidden file next to it and renames it onto the old name only when it is
  complete; a cancelled or broken-off upload leaves the old file as it was.
  Where that is not possible, Lotse asks once before overwriting in place.
- The active tab has a 3 pixel accent stripe; the start tab stays first.
- The status bar of SSH and SFTP tabs shows host, user, connection time and
  tunnels as fields of their own.
- The session dialog has a fixed size of 860 x 640 pixels: tiles for the
  kind, a framed block with the basic settings, and tabs with their fields
  in two columns. Without a host "OK" cannot be pressed.
- German texts say "Sitzung" and "Sie" throughout.

### Added

- "Help" lists the keyboard shortcuts and shows "About Lotse".
- The tab Tools of the sidebar lists the tools.
- A double click on a file in the sidebar downloads it into a private cache
  folder and opens it with the program of the desktop, without running it;
  when it is changed, Lotse asks before writing it back to the server.
- Delete, new file, new folder, rename and permissions on the server, from
  the toolbar of the file browser, a menu on the right mouse button and the
  keys Delete and F2. Each asks first; deleting says that the server has no
  trash and asks again for folders with content.
- Before SSH connects, a notice framed with "#" in the terminal: target,
  user, file browser, shared connection and jump hosts as `ssh -G` reports
  them. `connection-notice = false` or the settings menu switches it off.
- The load of the server in the status bar of SSH tabs (CPU, memory,
  network, how full / is), read every 5 seconds over the shared connection
  without changing anything on the server. Off by default; switched on with
  `server-load = true`, the settings menu or per session.

## [1.1.0] - 2026-12-02

Design round: no new protocols, only the surface.

### Changed

- The sidebar follows the tab: it shows the files of an SSH tab once that is
  connected, and the sessions for every other tab. "Sessions" chosen by hand
  stays for its tab. Setting `sftp_sidebar_auto` (also in the settings menu)
  switches this off. The SFTP button of the toolbar is gone.
- The toolbar of the file browser has tooltips, clearer symbols, a home
  button and "New folder"; "Follow terminal folder" is a toggle button.
- SFTP and FTP tabs show two columns, this computer and the server, with
  arrow buttons, drag and drop and double click between them, and a list of
  the transfers at the bottom that can be folded away, with progress, speed
  and a cancel button per transfer. The divider is kept in `settings.toml`.
- The "New session" dialog has a row of tiles for the kind instead of a
  drop-down, the basic settings below, and tabs Advanced, Terminal, Network
  and Bookmark that show only where the kind needs them. "OK" and "Cancel"
  sit at the bottom. The same dialog edits a session.

### Added

- Per session: a symbol for the tree, a terminal font and colors, a folder
  that every tab of the session is recorded into, and for SSH that the file
  browser follows the terminal folder from the start. Stored in the session's
  own file (docs/FORMATS.md).
- Import from MobaXterm (.mxtsessions, MobaXterm.ini): SSH with jump hosts
  and RDP with SSH gateway, with a preview and a choice for names that are
  taken; never passwords or keys.
- Export and import of sessions, folders and tunnels in one readable file.
- A comment for each session, shown in the tooltip of the tree.
- RDP and VNC through an SSH gateway (an SSH session or a host): a forwarding
  from a free local port over the shared connection, the RDP certificate
  kept for the real desktop, failures of the gateway told apart.
- A start page as the fixed first tab: quick connect, "New session", "Local
  terminal", and the sessions opened last as tiles.
- The status bar of SSH tabs shows the state of the ControlMaster, host,
  port and user from the configuration, the time connected and the tunnels.
- Lists share one row height and one hover and selection color, the
  keyboard focus is framed, and empty lists (a folder, the tunnels, the
  tree, recent sessions) show a symbol and a sentence.
- Lotse's own colored symbols for the kinds of sessions in the tree, the tabs
  and the session dialog, instead of text badges; a symbol of one's own per
  session and per folder (Linux, Windows, database, web, network, container,
  star). Folders in the tree and the file browser in the colors of the icon
  theme, files with the symbol of their type. The toolbar shows symbol and
  text on every button, all of one size.
- SSH sessions: a switch for compression. A `ProxyCommand` written into the
  session file by hand is shown in the dialog and kept as it is.

## [1.0.0] - 2026-12-02

Lotse runs on Linux and was developed on Debian 13. Most of it was tested only
under Xvfb against test servers on 127.0.0.1; STATUS.md says what was not
tested.

### Added

#### Window

- GTK 4 window with a toolbar, a quick connect row, a sidebar, tabs and a
  status bar. Dark by default, with "follow system" and light as settings.
- Session tree in the sidebar with favorites and nested folders from
  `~/.config/lotse/sessions.toml`, a filter, and optionally all hosts of
  `~/.ssh/config`. A dot marks hosts with a connected tab.
- Quick connect for `user@host:port`, `ssh://` and `rdp://` addresses, with
  suggestions from the known hosts and profiles.
- Tabs with protocol badges. Tabs can be reached and moved by keyboard and
  reordered by dragging.
- Split view: a second tab beside the selected one, side by side or one above
  the other.
- Keyboard shortcuts, all with Ctrl+Shift, so that other keys stay with the
  programs in the terminal.
- "New session" dialog for SSH and RDP sessions, with the SSH options key
  file, jump host, X11 and agent forwarding, command at login, keepalive and
  port forwardings.
- Menu of the session tree: edit, duplicate, move and delete sessions; create,
  rename and delete folders.
- Configuration files keep their comments, order and formatting when Lotse
  writes them; errors are reported with file and line (docs/FORMATS.md).
- Setting for the window buttons; buttons show a symbol and a text.
- German translation.

#### Terminal

- Search in the output of a terminal tab.
- Recording of the output of a tab into a file.
- A question before text with line breaks is pasted.
- Color sets and font of the terminals as settings.
- "Connect again" in an SSH tab whose session has ended.
- A mark on tabs with new output.
- MultiExec: typing and pasting go to several chosen terminals, with a band
  and marks while it is on.

#### SSH

- SSH tabs that run the system `ssh` in a terminal, so that `~/.ssh/config`
  applies unchanged. Local shell tabs.
- Connection sharing (OpenSSH ControlMaster) with control sockets in
  `$XDG_RUNTIME_DIR/lotse`: further tabs, SFTP and tunnels need no second
  login.
- Shared connections end with their last tab, with the program (also on
  SIGINT, SIGTERM and SIGHUP), and at the next start after a crash.
- SSH sessions created in Lotse are files in `~/.ssh/lotse_config.d/`.
  `~/.ssh/config` is extended by one Include line, only after a confirmation
  dialog that shows the line and the path of the backup.

#### SFTP

- SFTP browser in the sidebar for the SSH tab that is worked in, on the shared
  connection of that tab. List with name, size and date, sorting, hidden
  files, path field.
- "Follow terminal folder" through the OSC 7 sequence of the remote shell, a
  button to go there once, and a hint with a line for bash if the shell reports
  nothing.
- Upload and download of files and whole folders, with a queue, progress,
  speed and cancel. Drag and drop from and to a file manager. A question
  before a file is replaced. Modification times are kept.
- Limits against a server that misleads: names must be plain, links inside
  folders are not followed, sizes and depth are bounded, downloads go to a
  hidden part file first.

#### Tunnels

- Local, remote and dynamic (SOCKS) port forwardings on the shared connection
  of a running SSH session, started and stopped in a dialog.
- Tunnels listen on the loopback address only.
- Tunnels can be kept for a session in `~/.config/lotse/tunnels.toml` and, with
  a switch per tunnel that is off by default, started with every connection.

#### Telnet, serial and SFTP

- Telnet and serial sessions as terminal tabs, run by Lotse itself; serial
  lines with speed, data bits, parity, stop bits and flow control.
- SFTP tabs that show only the files of a host.
- All three in the "New session" dialog, in quick connect (`telnet://`,
  `serial:`, `sftp://`) and as files in `~/.config/lotse/sessions.d/`.

#### FTP and FTPS

- FTP and FTPS (AUTH TLS) tabs with the file browser of SFTP and its
  transfer queue; a warning before every FTP connection without encryption,
  passwords only in the password store, unknown certificates accepted by
  fingerprint.

#### VNC

- VNC tabs through libvncclient, each connection in a worker process of its
  own: image, keyboard as keysyms, mouse and wheel, the server's size follows
  the tab, clipboard text both ways, the password from the password store.
  `vnc://host:port` in quick connect and "VNC" in the "New session" dialog.
  Not encrypted: only the VNC password or no login, without TLS (TLS is
  planned after 1.0); the README tells how to use it through an SSH tunnel.

#### Tools

- `lotse --connect NAME` opens a session by its name, also in the running
  program; an unknown name ends with status 1.
- A "Tools" menu: ping and port check for the selected session, all
  sessions of the selected folder, and a dialog that makes an SSH key with
  ssh-keygen, with the passphrase handed over through a pipe. Ping, port
  check and "open all" are also in the menus of the rows of the session
  tree.

#### RDP

- RDP tabs with FreeRDP 3, each connection in a worker process of its own. A
  crash of a worker ends one tab.
- Network Level Authentication only; TLS-only and classic RDP security are off.
- Server certificates by trust on first use, stored in
  `~/.config/lotse/rdp_known_hosts.toml`, with a warning when a certificate has
  changed.
- Passwords in the Secret Service through libsecret, on request, never in a
  file.
- Keyboard, mouse and wheel input, a keyboard layout derived from the local
  one, dynamic resolution that follows the tab, scaling, fullscreen, "Send
  Ctrl+Alt+Del" and forwarding of system shortcuts.
- Clipboard for text and pictures in both directions, only while the image has
  the focus, with a setting per profile: `both`, `from-server` or `off`.
- Profiles as TOML files in `~/.config/lotse/rdp.d/`, shown in the session
  tree. Typed `rdp://` addresses take over the strictest clipboard setting of
  the profiles for the same host and port.
- Redirections (RDS farms) go through the certificate check and a new login
  every time.
- Decoding setting per profile: `auto`, `gpu` or `cpu`. Hardware decoding
  needs a FreeRDP built with VA-API, which Debian 13 does not have; that path
  has never run.

#### Packaging and delivery

- Debian package for trixie, built offline with vendored crates; manual page,
  desktop file, AppStream metainfo and icon.
- `scripts/release.sh` (package, SHA256SUMS, detached signature) and
  `scripts/apt-repo.sh` (reprepro repository with a DEB822 `.sources` file).
  Signing and reprepro have not run yet.
- CI definition for Linux (full build and tests), macOS and Windows (core
  crate only). It has not run yet.
- Documentation of the arm64 build and of what stands against building with
  the crates packaged in Debian forky and sid (docs/PACKAGING.md).

#### Structure

- A core crate without GTK (`lotse-core`), checked for wasm32 to keep it free
  of system-specific calls.
- Platform code (paths, password store, ssh, terminal, RDP transport, signals,
  translations) behind interfaces in `src/platform`, as preparation for macOS
  and Windows. Neither system is ported; docs/PORTING.md has the research and
  the plan.

### Security

- `~/.ssh/config` is never changed without consent, and then by one line, with
  a backup.
- An RDP password is given to NLA only, never to a server that has not been
  checked, and is not reused after a redirection.
- The RDP worker cannot shrink the shared pixel buffers (sealed memfds created
  by the main process), cannot be attached with ptrace and leaves no core dump.
  A worker that breaks the protocol is ended.
- While an RDP image has the focus, the server can read text and pictures in
  the local clipboard without anything being pasted. Profiles can restrict
  this; see README.md.

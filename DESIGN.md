<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Lotse UI design

Target look: dark, dense, MobaXterm-like. (The mockups of the design round stay
in the private archive.)
Pictures of the program as it is, drawn by the UI test
sshd_screenshots_for_design through scripts/screenshots.sh: docs/design/before/
(before the layout round, under Xvfb), docs/design/after/ (after it), and
docs/design/gnome/ and docs/design/plasma/ once they are taken in a real
session. The pictures show example data (user "admin",
server01.example.com, /home/admin, /srv/files; the notice in the terminal
is written again with them, and "workstation" in the local terminals of
the split) instead of the login name, the throwaway
folders and 127.0.0.1; the dialogs show example values (web1.example.com,
~/.ssh/id_example, *.example.org). Port 3391 is that of the test server.

## Principles
- Dark is the default color scheme (AdwStyleManager force dark); a setting
  switches to "follow system" or "light". The terminal is always dark.
- Dense: control height 26-28 px, row height 26 px (23 px in the session
  tree), base font 12.5 px. Fields and lists of choices look the same
  everywhere, dialogs included: input ground, input border, 28 px high
  with the border.
  libadwaita's accent (check boxes, switches, suggested buttons, focus) is
  replaced by Lotse's accent, its dialog ground by the window ground.
- Headings of lists and areas: 11 px, bold, secondary text, 0.6 px letter
  spacing, not in capitals.
- Lists (session tree, files, transfers, suggestions) share one row: 26 px,
  padding 0 6 px, radius 4 px, hover #262a32, selection #2b3340. Whatever
  has the keyboard shows a 2 px accent frame (`:focus-visible`).
- An empty list shows a symbol and one sentence, never a blank area; the
  sentence says what the next step is, and where there is one, its button
  is there (the empty session tree: "New session", "Import from
  MobaXterm...", "Show hosts from ~/.ssh/config").
- A dialog begins with one sentence about what it is for (`dialog-intro`,
  text color) and has a "?" as the last flat button of its header, which
  opens its page of the documentation; a question (AlertDialog) has no
  header and shows the word "Documentation" as a flat button below its
  content instead. A setting whose meaning is not plain has an "i" after it
  (`info-button`): a flat button with a popover of one or two sentences,
  which the keyboard reaches as well, unlike a tooltip.
- Use the system UI font and the system monospace font. Do not bundle fonts.
- All styling in one GtkCssProvider stylesheet (data/style.css), no inline colors in Rust.

## Colors
- Window ground #1b1e24, panels (toolbar, sidebar, status bar) #20242b
- Terminal and tab content background #0f1115, input background #14161b
- Borders #2c313a, input borders #343a45
- Text #d7dae0, secondary text #9aa3b2, hover #262a32, selected row #2b3340
- Accent #4fb3d9 (primary button, active tab stripe), user-configurable later
- Kinds of sessions have Lotse's own colored symbols (data/icons/lotse,
  overview in docs/design/icons-sheet.png) instead of text badges: SSH
  #1f7fa8, SFTP #178a8a with a lock, FTP #b7791f (FTPS the same with a
  lock), RDP #c2611f, VNC #7c4dbf, Telnet #5b6573, Serial #3b8f52. Each has a simplified 16 px drawing where
  the large one would blur.
- Danger #e06c75 (light #c23b45) for failed states and errors in notes,
  warning #e5c07b (light #8a5a00) for notes that do not block
- Connected indicator #5fd38a; folders and files use the colored symbols
  of the icon theme where it draws them in colors at 16 px (Adwaita), and
  Lotse's own colored folder and page otherwise (Breeze draws them in one
  color, no theme at all)
- Symbols (src/icons.rs): every symbol of the interface is Lotse's own,
  compiled into the program; none depends on the icon theme of the
  desktop. Small controls are one-colored (`-symbolic`) and follow the
  text color; the toolbar, the kinds of session, the toolbar of the file
  browser, folders and files are drawn in several colors that read on the
  dark and on the light ground (docs/design/icons-sheet.png shows both, at
  16, 24 and 48 px). Only the symbols that GTK and libadwaita draw
  themselves (window buttons, the arrow of a drop-down, switches, the
  pencil of an entry row) come from the theme, with their own spares
- Terminal palette: foreground #cfd4dc, green #7fd88f, blue #7fb4f0

## Layout, top to bottom
The arrangement follows what admins know from MobaXterm; colors, fonts and
symbols are Lotse's own. No symbol, picture or text is taken from
MobaXterm.
1. Title bar (about 32 px): the window buttons where the desktop puts them
   (GtkWindowControls at both ends follow `gtk-decoration-layout`: GNOME
   `appmenu:close` puts close at the right, KDE Plasma with Breeze
   `icon:minimize,maximize,close` all three at the right), app icon and
   name. The setting "Window buttons: Always minimize, maximize, close"
   stays.
2. Toolbar. Large (default, `toolbar = "large"` in settings.toml): about
   62 px, one button per function with a 32 px colored symbol above its
   text, all of the same width: Session, Tools, View, Split, MultiExec,
   Tunneling, Settings at the left, Help at the right end. Compact
   (`toolbar = "compact"`): the same buttons with a 16 px symbol beside the
   text, about 36 px. "Servers" is left out: Lotse runs no local servers.
   A function that does not exist gets no button.
   - Session opens the dialog for a new session.
   - Split and MultiExec are toggle buttons; pressed (accent ground) while
     two tabs are shown / while input goes to several terminals.
   - Tools, View, Settings and Help open menus. Tools: the tools for the
     selected session or folder, find and record in the terminal, SSH key,
     import and export. View: sidebar, toolbar size, how the view is split,
     color scheme. Settings: window buttons, hosts from ~/.ssh/config,
     sidebar follows the tab, terminal colors and font, server load,
     connection notice, refresh. Help: keyboard shortcuts, about Lotse.
   - Symbols in several colors, the same in both schemes: Session a blue
     screen with a prompt, Tools a wrench and a red screwdriver, View four
     teal tiles, Split a purple window of two panes, MultiExec an orange
     keyboard, Tunneling a green and a blue arrow, Settings a grey gear,
     Help a blue "i". A locked button shows its symbol at half strength.
3. MultiExec band while MultiExec runs.
4. Body: the rail of vertical tabs at the left window edge (about 30 px),
   the sidebar (250-290 px, resizable via GtkPaned) and the tab area. There
   is no quick-connect row across the window any more: the field sits above
   the session tree.
5. Status bar (about 24 px). For SSH tabs a row of fields, each set off
   with its own ground and rounded corners: connection dot and host, user,
   connection time, tunnels; then, if switched on, the load of the server
   (CPU, memory, network, disk of /); SFTP tabs show the same fields. After
   the fields, as plain text, the kind and the way of the connection
   ("SSH · shared connection"). Other tabs: connection dot and user@host
   and the details of their kind as before. Right side: number
   of open sessions. The server load is asked over the shared connection
   every 5 seconds, reads only /proc and `df -P /`, and is off by default:
   `server-load = true` in settings.toml switches it on, and a session can
   say yes or no for itself (`# lotse-server-load:`).

## Sidebar
- Rail: at the top a double arrow that collapses and expands the sidebar
  (tooltip "Hide sidebar" / "Show sidebar"; Ctrl+Shift+B), below it the
  vertical tabs with a symbol and text turned to read from bottom to top:
  Sessions, Tools, Sftp. The chosen tab has the panel color and an accent
  stripe at the side of the sidebar. Choosing a tab while the sidebar is
  collapsed expands it.
- The tab Sftp exists only while the active tab is a connected SSH session.
  For every other tab and on the start page it is not there, not even
  greyed out. When an SSH tab connects, it appears and is chosen (unless
  `sftp_sidebar_auto` is off); "Sessions" chosen by hand stays for that tab.
- Sessions: quick-connect field (monospace, Enter connects; suggestions from
  ~/.ssh/config hosts), filter field with two buttons of a symbol alone
  beside it (tooltips "Expand All Folders", "Collapse All Folders"), then
  the tree: section "Favorites"
  (a heading, not in capitals; only if there are any), then the node "User sessions" with the folders and
  sessions, then, if switched on, "SSH configuration". Folders nest to any
  depth, with expander arrows, the colored folder of the icon theme, the
  symbol chosen for the folder if any, name and count. Each session: symbol
  of its kind (or the one chosen for it), name, green dot when connected.
  Rows are compact: 23 px. A host may appear in Favorites and in a folder.
  Folders are sorted by name. Which ones are collapsed is kept across a
  restart, in the state folder (folds.toml), not in the configuration.
- Hosts from ~/.ssh/config are NOT shown by default. A setting "Show hosts
  from ~/.ssh/config" adds a read-only section at the bottom.
- Tools: a list of the existing tools, each a row with symbol and text:
  ping and check the port of the selected session, open all sessions of the
  selected folder, symbol of the selected folder, tunnels, generate SSH key,
  find in the terminal, record the terminal, import from MobaXterm, import
  and export sessions. A row runs the tool at once.
- Sftp (file browser of the SSH tab): a row of colored symbol buttons of
  16 px, each 24 px wide with 2 px between them, with tooltips: up,
  download, upload, refresh, new folder, new file, delete, then home and
  hidden files. A locked button shows its symbol grey and faint, its shape
  still to be seen. Below it the path field with a button to go there.
  Then the list with name, size and date: ".." first (goes up), folders
  with a colored folder, files with the colored symbol of their type (Gio
  guesses it from the name; nothing is read), a link as a file of its name
  with a small arrow on the lower left of its symbol. Size: empty for
  folders, files right-aligned in steps of 1024 with digits of one width
  ("4 B", "2.2 K", "35 M", "2.1 G"; one decimal below 10). Below the list
  a check box "Follow terminal folder" and a button with a terminal and
  its folder that goes there once ("Go to the folder of the terminal now,
  once"); the check box works at
  once and is stored for the session (`# lotse-follow-folder:`). A double
  click on a folder opens it, on a file downloads it into Lotse's cache
  folder and opens it with the program of the desktop; drag and drop both
  ways stays. Transfer progress at the bottom.
- Opening a file by double click: the cache folder of the tab is
  ~/.cache/lotse/open/<id> with mode 0700, each opened file 0600 and never
  executable; one such folder per tab, removed with its files when the tab
  closes and when Lotse ends. The file is only opened with the program of
  the desktop, never run, also where it is executable on the server; for a
  type that a program might run (programs, installers, packages, shell
  scripts, launchers), the desktop asks for the program; other text opens
  in its editor. On Windows only documents of a fixed list (text, PDF,
  pictures, sound, video) open with their program; for every other type
  Lotse asks and opens the file as text in Notepad or shows it in its
  folder, never with its program (decision 378). When the local
  program changes the file, Lotse asks whether to write it back to the
  server (and says so if the file changed on the server meanwhile);
  nothing is uploaded without that yes. The upload replaces the file
  through a temporary file like every upload (decision 278).
- Changes on the server (decision 281), each only after a question:
  - Right click on a row: selects it (unless it is selected already) and
    opens a menu: Download, Rename…, Permissions…, Delete…, then
    New File…, New Folder…. Keys: Delete deletes, F2 renames.
  - Delete always asks, naming the count and the names (the first five
    and "and N more") and that there is no trash on the server. Folders
    with content ask a second time, naming how many entries they hold.
    A link is deleted as a link, never what it points to; deleting a
    folder follows no link. ".." and the folder shown are never deletable.
  - New file and new folder never overwrite what exists; rename refuses a
    name that is taken.
  - Permissions: a small grid of check boxes (read, write, run for owner,
    group and others); set-user-ID, set-group-ID and sticky stay. Not for
    links.
  - The Files tab of this computer gets none of this.

## Tabs
- Tabs sit left-aligned and do not expand to full width.
- The first tab is fixed and shows only a house symbol; it is the start
  page and no page of the tab view.
- Each session tab: symbol of its kind, title, close button. The active tab
  stands out: content background, full text color, 3 px accent stripe on
  top, slightly taller. Inactive tabs are dimmed. Not bold: bold text would
  widen the tab and move the tabs after it at every change.
- "+" button after the last tab.
- The start page shows quick connect, the buttons "New session" and
  "Local terminal", and the sessions opened last as tiles (symbol at 32
  px, name, target). Choosing any other tab leaves it; with no tab left it
  is shown. Lotse still starts with a local terminal.
- When an SSH session connects, its terminal first shows a short notice of
  Lotse, framed with "#" only: target, user, whether the file browser is
  on, whether a shared connection is used, jump hosts. Settings:
  `connection-notice = false` in settings.toml switches it off.

## SFTP and FTP tabs
- Two columns in a GtkPaned: left "This computer", right "Server", each with
  a heading (symbol and text), its own toolbar, path field and sortable list.
- Between them, on the server's side of the divider: two round arrow buttons
  on the panel ground (go-next: upload the selection; go-previous:
  download it). Drag and drop
  between the columns and a double click on a file do the same.
- At the bottom an expander "Transfers", "Transfers (n)" while there are
  any, with one row per transfer: icon and direction, file name, progress
  bar, speed, cancel button. Empty: a small symbol and one sentence in one
  line, so that the lists keep their room.
- The divider position is stored (`files-divider`, default 420 px).
- The sidebar shows "Sessions" for these tabs.

## Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session")
- Fixed, generous width (860 px). The height is that of what is shown: the
  block of the tab in front ends after its fields, so the dialog grows and
  shrinks with tab and kind. The block of basic settings has the same
  height for every kind (that of the serial line), and what a kind says
  about itself stands beside its heading, so the rows above the tabs keep
  their places within the dialog.
- Top: one row of equal tiles, 48 px symbol above its text: SSH, SFTP, FTP,
  RDP, VNC, Telnet, Serial. The chosen tile is clearly backed with the
  accent. FTP has a switch "Encrypted (FTPS)", on by default. Editing keeps
  the kind: the tiles are insensitive.
- One sentence beside the heading of the basic settings where a kind is not
  encrypted (VNC, FTP without FTPS, telnet).
- A framed block with a heading per kind, for example "Basic SSH settings":
  host, a check box "Specify user" with its field, and port, all in one
  line (domain for RDP in the same line; device and line settings for a
  serial line).
- Below it the tabs, each with symbol and text: Advanced (key file,
  keepalive, command, X11, agent, compression, follow terminal folder,
  server load; clipboard and decoding for RDP), Terminal (font, colors,
  record into folder, one sentence that recordings are plain text),
  Network (jump host, a hand-written ProxyCommand as a row that cannot be
  changed, port forwardings), Bookmark (name, folder, comment, symbol,
  favorite). Fields in two columns, the label right-aligned before its
  field, the same spacing everywhere (12 px between label and field and
  between fields, 8 px between lines), no empty areas; the labels of all
  tabs share one width and so do their fields, so both columns of every
  tab begin at the same place. What a switch means stays visible as a small note below it.
  Buttons that choose a path are joined to their field. Buttons at the
  bottom and the tabs are 28 px high, buttons in the forms 26 px. Tabs a
  kind does not need are hidden, not greyed out. Bookmark is in front for
  a new session, since the name is needed; editing opens the first tab
  that holds something set.
- Bottom, centered: "OK" and "Cancel", each with symbol and text.
- Without a host "OK" is insensitive and the host field is marked.

## Click beside a dialog
- It closes the dialog, as Escape does: keyboard shortcuts, about, terminal
  settings and the list of tunnels always; the session dialog, the tunnel
  editor, import and export only while nothing was changed by hand.
- Questions (alert dialogs) are only answered by their buttons or Escape.

## Import and export
- Import: a file is chosen first, then a dialog shows one row per session:
  check box, name in bold, below it "type · host · folder" and notes in a
  small font. A taken name shows "Name taken" and a drop-down (Skip,
  Rename, Replace). Lines that were left out are listed in an expander under
  the list. Header: "Cancel" left, "Import" right (suggested). The end is a
  report in an alert.
- Export: the same kind of dialog with folders and sessions as check boxes,
  indented by depth; a folder checks what lies below it. Above the list:
  the format ("Lotse (TOML)", "HTML", "MobaXterm (.mxtsessions)"), "Include
  hosts of ~/.ssh/config" and "Insert links for MobaXterm" (usable for HTML
  only). Hosts of ~/.ssh/config that are not a simple block are dimmed and
  cannot be checked. "Export…" asks for the file; where something was left
  out or changed, a report in an alert follows, the number left out first.
- The exported page of HTML has the colors of the window (ground, text,
  secondary text, accent for links) and the colors of the kinds as small
  labels; no script, the style inline.
- Start page: a heading "Bring sessions along" with "Import from MobaXterm…"
  and "Import Sessions…" below the recent sessions.

## RDP tab
- Slim bar above the remote image: Fullscreen, Send Ctrl+Alt+Del, Scaling,
  System shortcuts on/off, Disconnect at the right edge.
- Status bar shows: user@host, "RDP · NLA", resolution, clipboard mode,
  decoding path (CPU or GPU), latency.

## Session tree file (~/.config/lotse/sessions.toml)
- Folders with nested folders and host references.
- Favorites as a separate list of host references.
- A host reference is an ssh config alias or an RDP profile name.

## Tunnels (1.4.0)

- "Tunneling" opens the overview of all saved tunnels: one row each with a
  dot for its state (connected green running, accent starting, secondary
  text stopped, danger failed), its name or else its way, the kind and the
  way in one line below, the reason under it when it failed; "Start with
  Lotse" as a check box, then Start/Stop, Edit and Delete as flat buttons
  with symbol and text. Empty, the list explains what a tunnel is and
  offers "New Tunnel...". A sentence at the top says what the dialog does.
- "New Tunnel": the kinds Local (-L), Remote (-R) and Dynamic/SOCKS (-D)
  as three tiles like the kinds of session; below them the drawing of the
  way on the panel ground: the stations as cards on the window ground with
  their symbol (this computer, server, target), name and port in monospace,
  the jump hosts in secondary text in the card of the server; between them
  arrows drawn in the accent, with a caption in secondary text (SSH, from
  the server, ...). A SOCKS proxy has two stations and a last arrow to "Any
  host". Then one sentence what the kind is for, with an example, and the
  fields in the order of the drawing; notes under a field in secondary
  text, warning or danger. The option of ssh in monospace with "Copy", and
  one sentence how the tunnel is used.
- The tab "Network" of the session dialog lists the tunnels of the session
  the same way, with "Start when connecting" as its check box; forwardings
  in the ssh file of the session below with a note and "Turn into a Tunnel
  of Lotse".
- Questions of ssh for a tunnel (askpass) come as an alert: session and
  station in the body, the text of ssh as plain selectable text, a password
  field, or for an unknown host the fingerprint in monospace with "No" as
  the default.

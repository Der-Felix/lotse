<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Configuration files

Lotse keeps its configuration in plain text files that you can read and change
by hand. This page describes each of them. The rules are the same for all:

- **Your text stays yours.** When Lotse saves, it changes the value in question
  and leaves comments, the order of the entries, empty lines and line ends as
  they are. A value that already says the same keeps its notation; one that
  Lotse changes is written in double quotes. A file that did not need a change
  is not written at all. A file that is a symbolic link stays one: the file it
  leads to is changed.
- **A file with a mistake is never overwritten.** Lotse says what is wrong as
  `FILE:LINE: message` and leaves the file alone until you have repaired it.
  That includes a file that is not UTF-8.
  Where a single value or entry is wrong, the rest of the file is still used
  and the problem is shown: for sessions and profiles under "Configuration
  problems" in the sidebar, for settings as a message in the window, for
  tunnels when the tunnel dialog opens.
- **Changes made outside are taken over** at the start and with "Refresh"
  (Ctrl+Shift+R, or the menu at the top right). A change made in the program
  is applied to the file as it is at that moment, so a hand edit made in
  between is not lost.
- New files are written whole and then renamed, so that a crash leaves either
  the old or the new file.

All files are TOML (https://toml.io), except the ssh configuration files.
Unknown keys are ignored and kept. Lotse reads files of up to 1 MiB; names,
hosts and the like may have up to 511 bytes.

## Overview

`~/.config`, `~/.cache` and `~/.local/state` stand for `XDG_CONFIG_HOME`,
`XDG_CACHE_HOME` and `XDG_STATE_HOME`.
All configuration is plain text (TOML or ssh configuration); there is no
database.

| Path | Read | Written | Content |
|---|---|---|---|
| `~/.ssh/config` and its includes | yes | once | SSH hosts for the tree. One Include line is added after your consent, unless you answer "Only in Lotse". |
| `~/.ssh/.config.lotse-backup-N` | no | once | Copy of `~/.ssh/config` before that change. |
| `~/.ssh/lotse_config.d/*.conf` | through the Include or `ssh_config` | yes | SSH sessions created in Lotse. Editing changes the lines of the dialog's options only. |
| `~/.config/lotse/sessions.toml` | yes | yes | Favorites and folders of the tree. |
| `~/.config/lotse/settings.toml` | yes | yes | Settings of the window and of the terminals. |
| `~/.config/lotse/ssh_config` | by ssh | yes | Only with `ssh_config_include = false`: what every ssh of Lotse reads (`ssh -F`). Changes are overwritten. |
| `~/.config/lotse/rdp.d/*.toml` | yes | yes | RDP profiles. No passwords. |
| `~/.config/lotse/rdp_known_hosts.toml` | yes | yes | Fingerprints of accepted RDP certificates. |
| `~/.config/lotse/tunnels.toml` | yes | yes, as a whole | Tunnels kept for sessions. |
| `~/.config/lotse/themes/*.toml` | yes | new files only | Own color schemes of the terminal. |
| `~/.cache/lotse/drag/` | yes | yes | Files dragged out of the SFTP browser, removed after a day. |
| `~/.cache/lotse/open/` | yes | yes | Files opened from the file browser, removed with their tab. |
| `~/.local/state/lotse/recent.toml` | yes | yes | The sessions opened last, for the start page. |
| `~/.local/state/lotse/version.toml` | yes | yes | The version that ran last, for the note of what is new after an update. |
| `$XDG_RUNTIME_DIR/lotse/` | yes | yes | Control sockets of shared SSH connections and a lock file. |
| `~/.config/lotse/sessions.d/*.toml` | yes | yes | Telnet, serial, SFTP, FTP, FTPS and VNC sessions. No passwords. |
| `~/.config/lotse/ftp_known_hosts.toml` | yes | yes | Fingerprints of accepted FTPS certificates. |
| Secret Service | yes | yes | RDP, FTP and VNC passwords, if you chose to save them. |

Environment variables: `LOTSE_LOCALEDIR` (translation catalogs), `SHELL` (the
program of a local tab), `XDG_RUNTIME_DIR`, `XDG_CONFIG_HOME`,
`XDG_CACHE_HOME`, `XDG_STATE_HOME`. FreeRDP's `WLOG_*` variables are removed for the worker on
purpose, because they could make it log secrets.

## ~/.config/lotse/settings.toml

    # Settings of Lotse.
    color-scheme = "dark"      # "dark" (default), "system" or "light"
    show-ssh-hosts = false     # also list hosts from ~/.ssh/config that
                               # are in no folder
    window-buttons = "system"  # "system" (default): what the desktop says;
                               # "all": always minimize, maximize, close
    terminal-colors = "dark"   # "dark" (default), "light", "solarized-dark",
                               # "solarized-light", "dracula", "nord",
                               # "gruvbox-dark", "gruvbox-light",
                               # "one-dark", "tango-dark", "tango-light",
                               # or the name of an own scheme (below)
    terminal-font = "Monospace 11"  # a font and its size, as the font
                               # chooser writes it
    sftp_sidebar_auto = true   # true (default): the sidebar shows the files
                               # of a connected SSH tab and the sessions for
                               # other tabs; false: the tab Sftp appears, but
                               # only a click on it shows the files.
                               # With underscores, as the user named it:
                               # "sftp-sidebar-auto" is not read.
    files-divider = 420        # where the divider of the two columns of
                               # SFTP and FTP tabs was left, in pixels from
                               # the left; written once it was moved
    toolbar = "large"          # "large" (default): symbols of 32 pixels
                               # above their text; "compact": 16 pixels
                               # beside it. One word, as the user named it
    text-size = 100            # the text of the window in percent of its
                               # size in the stylesheet, 75 to 200; the
                               # settings offer 90, 100, 110, 125 and 150.
                               # The terminals have their own font.
                               # Written once it was changed
    connection-notice = true   # true (default): an SSH tab first shows a
                               # notice framed with "#": target, user,
                               # file browser, shared connection, jump
                               # hosts; false: no notice
    server-load = false        # false (default); true: SSH tabs show the
                               # load of their server (CPU, memory,
                               # network, disk of /), read every 5 seconds
                               # over the shared connection from /proc and
                               # df. A session can say yes or no for itself
    edit_ssh_config = true     # true (default): simple hosts of
                               # ~/.ssh/config can be edited and deleted
                               # in the dialog; false: they are shown
                               # read-only. With underscores, as the user
                               # named it
    ssh_config_include = true  # true (default): Lotse asks once to add
                               # its Include line to ~/.ssh/config;
                               # false ("Only in Lotse" in that
                               # question): ~/.ssh/config stays as it
                               # is, and every ssh of Lotse reads
                               # ~/.config/lotse/ssh_config (ssh -F).
                               # Named like edit_ssh_config
    show-rail = true           # true (default): the vertical tabs
                               # Sessions, Tools and Sftp at the left;
                               # false: hidden, the sidebar follows the
                               # tab ("Sidebar follows the tab")
    show-quick-connect = true  # true (default): the quick-connect field
                               # above the session tree; false: hidden,
                               # Ctrl+Shift+L goes to that of the start
                               # page
    close-ended-tabs = false   # false (default): SSH, telnet, serial and
                               # RDP tabs stay after their session ends;
                               # true: they close after a regular end
                               # (ssh: any exit but 255; telnet, serial:
                               # 0; RDP: ended without an error). Written
                               # once it was turned on
    rdp-sign-out = false       # false (default): "Disconnect" of an RDP
                               # tab only disconnects; true: it signs out
                               # on the server first. A session can say yes
                               # or no for itself. Written once it was
                               # turned on
    accent-color = "lotse"     # "lotse" (default): Lotse's own accent;
                               # "system": that of the desktop; or "blue",
                               # "teal", "green", "yellow", "orange", "red",
                               # "pink", "purple", "slate". Written once it
                               # was changed
    whats-new = true           # true (default): after an update a note of
                               # what is new; false: none (Help, What's New
                               # still has it). Written once it was changed

    [shortcuts]                # other keys for shortcuts of the window,
    new-tab = "<Ctrl>t"        # by name (see the page on keyboard
    split-vertical = ""        # shortcuts); "" for none. The settings
                               # window writes the keys it is given and
                               # keeps the comments of the table

A value that is not understood counts as its default and is reported with its
line.

## ~/.config/lotse/themes/NAME.toml

An own color scheme of the terminal, named by the file without `.toml`
(letters, digits, `-` and `_`, up to 64; not the name of a built-in
scheme). Settings and sessions name it as `terminal-colors = "NAME"`.
"Copy to Own File…" in the settings writes a new one, never over an
existing file. Read at the start and with Ctrl+Shift+R; at most 100 files.

    name = "My colors"        # shown in the lists; the file name if missing
    foreground = "#d8dee9"    # "#rrggbb" or "#rgb"
    background = "#2e3440"
    palette = [               # 16 colors: black, red, green, yellow, blue,
      "#3b4252", "#bf616a",   # magenta, cyan, white, then the same bright
      ...
    ]

A file with a mistake is reported with its line and not used. A scheme
whose file is gone stays named in the settings and sessions; the terminals
show the dark colors until it is there again.

## ~/.config/lotse/sessions.toml

Puts hosts into folders and marks favorites. A host is the alias of a `Host`
block of your ssh configuration, or the name of an RDP profile. If both exist
under one name, the ssh host is meant; `rdp:NAME` means the profile.
The names of one `Host` line, as in `Host db.example.org db`, are one
session in the tree, shown by the first name; any of them
means it here, and it is listed once in a folder.

    favorites = ["web1", "rdp:Office PC"]

    # SSH sessions shown first in the lists of jump hosts and SSH gateways
    # (since 1.5.2).
    jump-hosts = ["bastion", "inner"]

    [[folder]]
    name = "Production"
    hosts = ["web1", "web2"]

    # A folder inside "Production", with a symbol (since 1.1).
    [[folder.folder]]
    name = "Databases"
    hosts = ["db1"]
    icon = "database"

    [[folder]]
    name = "Lab"
    hosts = ["lab-router"]

A name that matches no host, a folder without a name, or a list that is not a
list is reported with its line; the rest of the file is used. `jump-hosts`
takes only SSH sessions; "Offered as jump host" in the "New session" dialog
adds a session there or takes it out, and the entry follows a renamed
session and goes with a deleted one. Sessions made in
the "New session" dialog carry their folder themselves (see below) and need no
entry here.

`icon` is one of the symbols below; one that is not understood counts as none,
without a message.

Hosts of `~/.ssh/config` keep their symbol, comment and terminal look here,
never in that file (since 1.3):

    [ssh-host.web1]
    icon = "web"
    comment = "Front end"
    terminal-font = "Hack 12"
    terminal-colors = "solarized-dark"
    record-to = "~/recordings"

A name that is no host of the configuration is reported with its line. An
entry under a further name of a `Host` line counts for its session while
there is none under the first name; Lotse writes it under the first name. A
session made in Lotse says these things in its own file; an entry here for
it is ignored.

Lotse writes this file when you make, rename or delete a folder in the tree,
when you choose a symbol for a folder ("Tools", "Symbol of the Selected
Folder…"; a folder that exists only through the place of a session is then
written here as well),
when you move a host of `~/.ssh/config` into a folder, when you change the
folder, favorite mark, symbol or look of such a host in its dialog, and when a
session that is named here is renamed or deleted. Folders have to be written as `[[folder]]`
tables as above; a list in one line (`folder = [{ ... }]`) is read, but cannot
be changed by the program, which says so.

## ~/.config/lotse/rdp.d/NAME.toml

One file per RDP session. The file name without `.toml` identifies the profile.

    name = "Office PC"            # shown in the tree; default: the file name
    host = "pc17.example.org"     # required
    port = 3389                   # default 3389
    user = "me"                   # optional; "DOMAIN\\me" is understood too
    domain = "EXAMPLE"            # optional
    folder = "Office/Floor 1"     # place in the tree, folders divided by "/"
    favorite = true               # default false
    keyboard-layout = 0x0407      # Windows layout; default: the local one
    clipboard = "both"            # "both" (default), "from-server" or "off"
    decode = "auto"               # "auto" (default), "gpu" or "cpu"
    sign-out = true               # "Disconnect" signs out first; false: never; without
                                  # it as rdp-sign-out of settings.toml (since 1.11,
                                  # before false)
    icon = "windows"              # symbol in the tree, see "Symbols" below
    gateway = ["bastion"]         # optional SSH gateway, see below
    comment = "Room 4"            # optional note, one line (since 1.1)

A profile with a wrong `host`, `port`, `clipboard` or `decode`, or with a text
that is too long, cannot be opened, so that it never connects with other
settings than you meant; the problem is listed with file and line. A `favorite`
or `keyboard-layout` that is not understood counts as its default without a
message. At most 1000 profiles are read. No password
is ever stored here: passwords are in the password store of the system.

The "New session" dialog creates such a file and never overwrites one. Editing a
profile in the program changes its keys in place; comments and keys that Lotse
does not know stay.

### SSH gateway (RDP and VNC)

An RDP profile or a VNC session may be reached through an SSH gateway: a
way of one or more stations, in the order they are passed (since 1.3.0).

    gateway = ["bastion", "alice@jump.example.org:2222", "inner"]

Each station is `host`, `user@host`, `host:port` or `user@host:port`
(an IPv6 address in brackets), or the alias of an SSH session. The last
station reaches the desktop; the ones before it are its jump hosts, as
`ssh -J` passes them. A word that is no SSH session is a host to ssh, as
with `ssh -J`: ssh looks it up in its configuration, then as a name. A
session as the only station brings its own `ProxyJump` along; as the
first of several, its own `ProxyJump` leads to it, as with `ssh -J`.

The form before 1.3.0 is still read and written anew in the form above
when the session is saved: `gateway = "bastion"` (one SSH session), or
`gateway-host`, `gateway-port` (optional) and `gateway-user` (optional) for
one host. `gateway` and `gateway-host` exclude each other.

A wrong value makes the session unusable, with file and line, as for
`host`. On connecting, Lotse logs in over the way with the system ssh in a
terminal inside the tab, which shows the stations in order first and asks
for a password or a host key where a station needs one; it shares that
connection (ControlMaster), starts `ssh -O forward -L
127.0.0.1:PORT:HOST:PORT` on a port that the system finds free, and
connects the worker there. On Linux Lotse builds the way as a
`ProxyCommand` of nested `ssh -W` (decision 290): the stations behind the
shared connection ignore SIGHUP and write their messages to the terminal,
so that the way survives the end of the tab that began it and an error
names the station where it broke. The certificate of an RDP server is checked and stored for
`host` and `port` of the profile, not for 127.0.0.1; a server that
redirects the client to another host is refused. The forwarding ends with
the tab; the shared connection ends when no tab needs it any more. While it
stands, the local port is open to every user of this computer, as with any
`ssh -L`. Renaming or deleting an SSH session does not change the files
that name it. Through a gateway no password is taken from or saved in the
password store (decision 259). The "New session" dialog sets the stations
in its tab "Network".

## ~/.config/lotse/sessions.d/NAME.toml

One file per telnet, serial, SFTP, FTP, FTPS or VNC session. The file name without `.toml`
identifies the session; `type` says which kind it is.

    # A switch with telnet
    type = "telnet"
    name = "Core switch"          # shown in the tree; default: the file name
    host = "10.0.0.2"             # required
    port = 23                     # default 23
    folder = "Network"            # place in the tree, folders divided by "/"
    favorite = false              # default false

    # A serial console
    type = "serial"
    name = "Console"
    device = "/dev/ttyUSB0"       # required: a path from the root
    baud = 115200                 # default 9600; 300 to 4000000, the usual steps
    data-bits = 8                 # 5 to 8, default 8
    parity = "none"               # "none" (default), "even" or "odd"
    stop-bits = 1                 # 1 (default) or 2
    flow = "none"                 # "none" (default), "hardware" (RTS/CTS)
                                  # or "software" (XON/XOFF)

    # Files over SFTP, in a tab without a terminal
    type = "sftp"
    name = "Backups"
    host = "files.example.org"    # an alias of ~/.ssh/config works as well
    user = "me"                   # optional
    port = 22                     # optional; default: what ssh says

    # Files over FTP with TLS ("ftp" for FTP without encryption)
    type = "ftps"
    name = "Web space"
    host = "ftp.example.org"      # required
    port = 21                     # default 21, for both
    user = "me@example.org"       # optional; empty means "anonymous"

    # A desktop over VNC (not encrypted)
    type = "vnc"
    name = "Lab screen"
    host = "192.0.2.5"            # required
    port = 5900                   # default 5900
    gateway = ["bastion"]         # optional, as for RDP profiles above

Every kind may also have these keys (since 1.1); none is required:

    icon = "network"              # symbol in the tree, see "Symbols" below
    # telnet and serial only: the terminal of the session
    terminal-font = "Monospace 13"   # default: the font of settings.toml
    terminal-colors = "light"     # a scheme as in settings.toml, built in
                                  # or own; default: settings.toml
    record-to = "~/recordings"    # every tab of the session is recorded into
                                  # a new file in this folder
    comment = "Rack 3"            # a note of yours, one line of at most 500
                                  # characters; shown in the tooltip of the tree

A value of these keys that Lotse does not understand counts as not set,
without a message: they change only how the session looks, never where it
connects. `record-to` is a path from the root or from the home folder (`~/`);
the folder is created for you alone (mode 0700) if it is missing, and the file
is named `lotse-SESSION-YYYYmmdd-HHMMSS.log` after the name of the session,
with `-2`, `-3` and so on behind it for further tabs that start in the same
second. An existing file is never overwritten. Without `record-to` (the
default) nothing is recorded. A recording holds what is typed and shown in
the terminal as plain text; it starts a moment after the tab opens, so the
very first output may be missing.

A file with a wrong or missing `type`, `host`, `device`, number or word cannot
be opened; the problem is listed with file and line, and Lotse does not write
to that file. At most 2000 files are read. No password is stored here: an SFTP
session logs in like ssh does, with keys, the agent or a password typed into
the login terminal; the password of an FTP or VNC server is asked for and,
if you say so, kept in the password store of the system.

In sessions.toml such a session is named by its name or file name, or always
by its kind and file name, such as `"telnet:core-switch"`; therefore a name
that begins like that (`telnet:`, `serial:`, `sftp:`, `rdp:`, `ftp:`, `ftps:`, `vnc:`)
is refused by the dialog. A name that an SSH
host or an RDP profile has as well means that one.

The "New session" dialog creates such a file and never overwrites one. Editing
in the program changes its keys in place; comments and keys that Lotse does
not know stay.

## ~/.config/lotse/tunnels.toml

Tunnels that are kept for an SSH session. "Tunneling" lists them all, the tab
"Network" of the session dialog those of one session.

    # Reach the database of the server on local port 5432.
    [[tunnel]]
    session = "web1"          # alias of the SSH session
    name = "Database"         # optional; without it the way is its name
    kind = "local"            # "local", "remote" or "dynamic"
    listen = 5432             # port that listens (1 to 65535)
    host = "localhost"        # target, for "local" and "remote"
    port = 5432
    auto = true               # start with every connection; default false
    on-start = true           # start when Lotse starts; default false

    # A SOCKS proxy that others in the network may use as well.
    [[tunnel]]
    session = "web1"
    kind = "dynamic"
    listen = 1080
    bind-all = true           # listen on all addresses; default false

`local`: a port of this computer leads to `host:port` as seen from the server.
`remote`: a port of the server leads to `host:port` as seen from this computer.
`dynamic`: a SOCKS proxy on a port of this computer; it has no target. Tunnels
listen on the loopback address, unless `bind-all = true`: then a port of this
computer listens on all its addresses, and a port of the server on all of its
addresses if the server allows it (`GatewayPorts` in its sshd_config).

A tunnel is the same tunnel when session, kind, ports, target and `bind-all`
are the same; there is one entry for each. `name` is one line of at most 100
characters; a name that is not is left out with a note, the tunnel stays.

Tunnels run without a terminal tab, over the shared connection of their
session: the one of a tab if there is one, else one that Lotse makes for them
and keeps while one of them runs, also after the last tab of the session has
closed. They end with Lotse. Tunnels with `auto = true` start with every
connection of a tab of the session and end with it, as before; those with
`on-start = true` start one after the other when Lotse starts.

At most 1000 tunnels are read. They have to be written as `[[tunnel]]` tables as
above; a list in one line (`tunnel = [{ ... }]`) is read, but the program cannot
change it and says so.

`auto`, `on-start` and `bind-all` are on only with a plain `true`. An entry
that is not valid is left out, reported with its line, and stays in the file.
A change in the program rewrites only the keys that change, in their places,
with the comments behind them. When the last tunnel is forgotten, comments at
the top of the file stay; a comment directly above an entry belongs to it and
goes with it.

## ~/.config/lotse/rdp_known_hosts.toml

Certificates of RDP servers that you accepted, as SHA-256 fingerprints. Only
you can read the file.

    "pc17.example.org:3389" = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"

Remove a line to be asked again at the next connection. Upper and lower case of
the host do not matter. An entry that is not a fingerprint counts as a changed
certificate, never as an unknown host.

## ~/.config/lotse/ftp_known_hosts.toml

Certificates of FTPS servers that the system does not trust and that you
accepted, as SHA-256 fingerprints, in the same form as rdp_known_hosts.toml:

    "ftp.example.org:21" = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"

A certificate that the system trusts is not written here.

## ~/.ssh/config: hosts edited in the dialog

Since 1.3 the dialog edits and deletes a host of `~/.ssh/config` where its
block is simple: `Host NAME` with one name and no pattern (`*`, `?`, `!`), not
inside a `Match` block or a file that a `Host` or `Match` line includes, no
`Include` inside it, in `~/.ssh/config` itself or in a file below `~/.ssh` that
it includes and that is yours (not one of `lotse_config.d`). Other blocks are
shown read-only, with the reason.

- Only the options changed in the dialog are written: `HostName`, `User`,
  `Port`, `IdentityFile`, `ProxyJump`, `ForwardX11`, `ForwardAgent`,
  `Compression`, `ServerAliveInterval`, `RemoteCommand` and the forwardings.
  A changed value replaces the value in its line; indent, spelling of the key
  (`User=admin`), quotes and a comment at the end of the line stay. An emptied
  value removes its line. A new option goes below the last option of the
  block. Everything else stays byte for byte, line ends included.
- An option set twice in the block, or written in a way that the dialog
  cannot show, is shown as written and never changed.
- No value with a line break or a control character is written. A value with
  a space is written in quotes; `%` tokens and `~` stay as typed.
- Every write is shown first, the lines before and after, with a warning
  where an earlier block (such as `Host *`) sets the same option, which ssh
  would then use, and where a later `Host` line names the host again. A copy
  is made before the first write of a run, beside the
  file: `.config.lotse-backup-YYYY-MM-DD-hhmmss` (with `-2` and so on where
  that name is taken). Lotse keeps the last five copies of each file and
  removes older ones with exactly this name; nothing else.
- The file is written as a new file and renamed over the old one, with its
  mode; a symbolic link stays and its target is written. If the file changed
  after it was read, nothing is written: it is read again and the question
  comes again.
- Deleting removes the block from its `Host` line to its last option;
  comments above and below stay. The question names the sessions that go
  through the host as a jump host or gateway. Its entries in `sessions.toml`
  go as well; its saved tunnels in `tunnels.toml` go only if you tick the
  box for that in the question. If no copy can be made, nothing is written.
- `edit_ssh_config = false` in settings.toml switches all of this off.

## ~/.config/lotse/ssh_config

Only with `ssh_config_include = false` in settings.toml, that is after "Only
in Lotse" in the question about the Include line. `~/.ssh/config` then stays
as it is, and Lotse starts every ssh with `-F ~/.config/lotse/ssh_config`:
tabs, file browser, tunnels, `ssh -G` and the stations of jump hosts. Lotse
writes the file, and writes it anew if it was changed:

    Include ~/.ssh/lotse_config.d/*.conf
    Include ~/.ssh/config
    Include "/etc/ssh/ssh_config"

The order is that of the Include line at the top of `~/.ssh/config`: the
sessions of Lotse, your own configuration, then the one of the system, which
ssh does not read by itself once it is given a file. On Windows the last line
names `%PROGRAMDATA%\ssh\ssh_config`. If the path of the file has a space, Lotse
gives ssh its short name there (such as `PROGRA~1` for `Program Files`), because
OpenSSH for Windows hands the path on to the ssh of a jump host without
quotes. ssh outside of Lotse, also in a local
terminal of Lotse, does not know the sessions of Lotse then. With
`ssh_config_include = true`, or without the line, Lotse asks for the Include
line again.

## ~/.ssh/lotse_config.d/ALIAS.conf

SSH sessions made in the "New session" dialog: ordinary ssh configuration, one
file per session, read by ssh itself through the one `Include` line that Lotse
adds to the top of `~/.ssh/config` after asking, or without that line through
`~/.config/lotse/ssh_config` (below). Two comment lines tell Lotse
where the session belongs in the tree:

    # Managed by Lotse.
    # lotse-folder: Office/Floor 1
    # lotse-favorite: yes
    Host web1
        HostName web1.example.org
        User me
        Port 2200

Since 1.1 further comment lines above the `Host` line hold what ssh does not
know; each is optional, and the values are those of the keys of sessions.d
above:

    # lotse-name: Web Server 1          since 1.11: the name that Lotse shows,
                                        where it is not one word; the alias
                                        of the `Host` line and the name of
                                        the file are made of it
    # lotse-icon: linux
    # lotse-follow-folder: yes          the file browser follows the terminal
                                        (also set by its check box)
    # lotse-server-load: yes            "yes" or "no": the load of the server
                                        in the status bar, whatever the
                                        settings say; without the line, as
                                        the settings say
    # lotse-terminal-font: Monospace 13
    # lotse-terminal-colors: solarized-dark
    # lotse-record-to: ~/recordings
    # lotse-comment: Rack 3, room 2

The dialog knows these options; all of them are ordinary ssh configuration:

    Host web1
        HostName web1.example.org
        User me
        Port 2200
        # key file and jump host
        IdentityFile ~/.ssh/id_web
        ProxyJump me@bastion
        ForwardX11 yes
        ForwardAgent yes
        Compression yes
        # keepalive in seconds
        ServerAliveInterval 30
        # command at login; RequestTTY is added with it
        RemoteCommand tmux attach
        RequestTTY yes
        LocalForward localhost:8080 db:5432
        RemoteForward localhost:9000 localhost:22
        DynamicForward localhost:1080

You can add any other ssh option by hand. When you edit the session in the
program, only the lines of the options above are changed, and only those whose
value is different; everything else stays, with its comments. Details:

- Write a value with spaces in double quotes; single quotes and `\ ` are
  understood by ssh, but not shown right in the dialog.
- The jump host is `[user@]host[:port]`, several divided by commas, an IPv6
  address in brackets.
- Put comments on lines of their own. Behind a value Lotse ignores them, but
  ssh makes them a part of a `RemoteCommand`.
- A percent sign in the command is written as `%%`, because ssh would read it
  as a token; a token that you wrote by hand (`%h`) stays one until you change
  the command in the dialog. In `IdentityFile` tokens such as `%d` keep their
  meaning.
- The key file may not contain quotes or backslashes, and the quotes of a
  command must be closed: ssh refuses a file with such a line, and with it
  every host.
- The comments `# lotse-folder:`, `# lotse-favorite: yes` and the other
  `# lotse-` lines count only above the `Host` line. One that Lotse does not
  understand counts as not set.
- Deleting a session in the program deletes its file. If the file holds further
  `Host` blocks, Lotse refuses and leaves that to you.
- A forwarding is shown in the dialog only if it is written as above, with
  `localhost:` in front. Others (another address, a socket) stay in the file
  and are not touched.
- If an option is there several times, the first one is shown and changed, as
  it is the one that counts for ssh.
- A `ProxyCommand` that you wrote by hand is shown in the dialog (tab
  "Network") but cannot be changed there, and saving leaves its line as it
  is. The dialog does not set a jump host next to it.
- Lotse edits a file only if its first block is `Host ALIAS` with exactly this
  one name. Further blocks below it are never looked at.
- Renaming a session renames the file; its saved tunnels and its entries in
  sessions.toml follow. Deleting it deletes the file and its saved tunnels.

## Symbols

The symbol of a session (`icon` and `# lotse-icon:`) or of a folder (`icon` in
sessions.toml) is one of a small set that comes with Lotse: `linux`,
`windows`, `database`, `web`, `network`, `container`, `star`. In the tree the
symbol of a session takes the place of the symbol of its kind (the tooltip
still names the kind, and its tabs show the kind); a folder shows its symbol
behind the folder. The drawings are Lotse's own (data/icons/lotse,
GPL-3.0-or-later), compiled into the program.

## Import from MobaXterm

Lotse reads a `.mxtsessions` file, `MobaXterm.ini` or a page of HTML with
links of MobaXterm (Tools, "Import from MobaXterm…", or the start page).
Only what is known for sure is read:

- Sections `[Bookmarks]`, `[Bookmarks_1]` and so on. `SubRep=` is the
  folder (empty: the top level; folders below it divided by backslashes).
  `ImgNum=` is the symbol of the folder; no Lotse symbol is known to
  match one, so folders get none.
- Every other line of such a section is a session:
  `Name= #symbol#fields#terminal#number#comment#-1`, the fields divided by
  `%`. Field 0 is the type: `0` SSH, `4` RDP. Other types are left out.
  Some lines have `;  logout` between `=` and the first `#`; it is skipped.
  A line with any other text there is left out.
- SSH: field 1 host, 2 port, 3 user, 7 command at the start, 8/9/10 the jump
  hosts with their ports and users, several divided by `__PIPE__`. They
  become `ProxyJump` in the same order, `user@host:port` each.
  A user of a domain (`me@corp.example`, `CORP\me`) is kept as it is.
  A command at the start that ssh would not take is left out, with a note.
  Jump hosts or a gateway that cannot be used leave the session without
  them, unchecked in the preview, until they are removed or replaced there.
- RDP: field 1 host, 2 port, 3 user, 13/14/15 the SSH gateway with ports
  and users, several stations divided by `__PIPE__`. They become `gateway`
  of the profile in the same order, `user@host:port` each. A user like `.\Administrator` is kept as
  it is written; the profile reads it as domain `.` and user
  `Administrator`.
- The symbol number of a session is not shown: no match is known, so each
  session gets the symbol of its kind. Where it is not the default (SSH 109,
  RDP 91) it is kept for an export back: `# lotse-mobaxterm-icon: N` in the
  file of an SSH host, `mobaxterm-icon = N` in an RDP profile and in
  exported files.
- A page of HTML (a file that starts with `<`): no script on it is run.
  The calls `d.add(number, parent, 'name', 'mobaxterm:...')` of the page
  that MobaXterm exports give the sessions and, through the parent numbers,
  their folders. Without them, every link whose address starts with
  `mobaxterm:` is a session in no folder. A link is `mobaxterm:` and the line `Name= #...`
  with every byte but letters and digits written as `%XX`, Windows-1252.
- The text is Windows-1252, the lines end with CRLF or LF; a file that
  starts with a UTF-8 byte order mark is read as UTF-8.

Passwords, keys and host keys are never read, whatever else the file holds:
other sections of `MobaXterm.ini` are skipped unread. A line that cannot be
read, a cut-off line and a session of another type are left out and named
with their number in the preview and the report; the rest is imported. An
SSH name that is not one word (spaces, umlauts) is kept as the name shown;
its alias is made of it (`RDS Host` gives `RDS-Host`, `ü` gives `ue`), which
the preview says.

## Export to MobaXterm

The export dialog offers the format "MobaXterm (.mxtsessions)". SSH and RDP
sessions are written; each line is made from a fixed line of MobaXterm, in
which only host, port, user (RDP `domain\user`), command at the start, the
jump hosts (fields 8 to 10, `__PIPE__` between stations), the SSH gateway of
RDP (fields 13 to 15, field 18 with one empty key file for each station), the symbol number and the comment are set. Sessions in no
folder go to `[Bookmarks]`, each folder gets `[Bookmarks_N]` with
`SubRep=A\B`. The file is Windows-1252 with CRLF.

Left out and named in the report: other kinds, values with `%`, `#`, `__PIPE__` or a line break, a name with `=`,
and characters that Windows-1252 has not. Not taken along and named: key
file, ProxyCommand, forwardings, X11, agent, compression, keepalive,
terminal look and recording. A session without comment is written as
`#0# #-1`; that MobaXterm reads this is assumed, not tested.

## Exported page of HTML

The format "HTML" of the export writes one page, by default
`lotse-sessions.html`, without script and without any file besides it: a
nested list of the folders and sessions (kind, name, where it goes,
comment). While "Insert links for MobaXterm" is checked, every SSH and RDP
session is a link to `mobaxterm:` and its line, as on MobaXterm's own page;
a click starts the session in MobaXterm, with its command at the start.
The page carries `<meta name="generator" content="Lotse VERSION">` and the
exported file of Lotse (below) for the same sessions, escaped, in
`<pre id="lotse-sessions" hidden>`. Both imports read such a page: the file
of Lotse on it, not its links. A page without it is read as a page of
MobaXterm.

## Exported sessions

Tools, "Export Sessions…" writes the chosen sessions and folders into one
TOML file, by default `lotse-sessions.toml`, for you alone (mode 0600). Tools
or the start page, "Import Sessions…", reads it with the same preview as an
import from MobaXterm. It holds no password and no key, not even the name of
a key file (`IdentityFile`), which belongs to the computer it was made on. A
hand-written `ProxyCommand` is not exported either. Hosts of ~/.ssh/config
go along while "Include hosts of ~/.ssh/config" is checked, as far as their
block is simple (one name, no pattern, not in a Match block); options of
theirs that Lotse cannot show stay behind and are named. Imported, they
become sessions of Lotse in `~/.ssh/lotse_config.d/`; an import never writes
a host into ~/.ssh/config.

    # Sessions of Lotse. No passwords and no keys are in this file.
    lotse-sessions = 1                # format version; required

    [[folder]]                        # also folders without sessions
    path = "Prod"                     # folders divided by "/"
    icon = "star"                     # optional, see "Symbols"

    [[session]]
    type = "ssh"                      # ssh, rdp, vnc, telnet, serial, sftp,
                                      # ftp or ftps
    name = "Main-DB"                  # of an SSH session its alias
    title = "Main DB"                 # SSH only, since 1.11: the name shown,
                                      # where it is not one word
    folder = "Prod/Data"
    favorite = true
    host = "db1.example.org"
    port = 2222
    user = "me"
    jump = "a@j1.example.org:22,j2.example.org"
    command = "tmux attach"
    x11 = true
    agent = true
    compression = true
    keepalive = 30
    icon = "database"                 # and terminal-font, terminal-colors,
    comment = "Main database"         # record-to, follow-folder as above
    server-load = true                # true or false; missing: as the
                                      # settings say (SSH only)

    [[session.forward]]               # forwardings of the session itself
    kind = "local"                    # "local", "remote" or "dynamic"
    listen = 5432
    host = "localhost"
    port = 5432

    [[session.tunnel]]                # tunnels kept in tunnels.toml
    name = "Proxy"                    # optional, as there
    kind = "dynamic"
    listen = 1080
    start = true                      # starts with every connection
    on-start = true                   # starts with Lotse; default false
    bind-all = true                   # on all addresses; default false

A `[[session.forward]]` has neither `name` nor `on-start` nor `bind-all`; one
that has is a tunnel that cannot be kept.

An RDP session has `domain`, `clipboard`, `decode` and the gateway keys of
its profile, a VNC session the gateway keys, a serial line `device`, `baud`,
`data-bits`, `parity`, `stop-bits` and `flow` instead of host and port. The
values follow the same rules as in the files above; a session with a value
that cannot be used is left out and named with the line of its
`[[session]]`; so is a value of the wrong type, such as `port = "2222"`
instead of `port = 2222`, and, unlike in the session files, a symbol or
terminal colors that this Lotse does not know (decision 267). Tunnels that
cannot be kept do not keep the session out; the report says so. A file
with another `lotse-sessions` than 1, or one that is no valid TOML (the line is named), is refused. The preview names
what a session would do beyond connecting: jump hosts, a command at the
start, agent and X11 forwarding, forwardings and kept tunnels, and a folder
that its tabs are recorded into. The file is written beside the chosen one
first and then put in its place, so an old file stays whole until the new
one is.

## Import: names that are taken

The preview has one row for each session: a check box (all checked), name,
type, host, folder and notes. Where a session of that name exists, or one
before it in the file has it, the row offers "Skip" (the default), "Rename"
(`name-2` for SSH, `name (2)` for the rest) or "Replace" (the old session is
deleted first; if the new one cannot be written, its file, sessions.toml
and tunnels.toml are written back exactly as they were; a host of
~/.ssh/config itself is never replaced, nor a name that more than one
session has). A desktop whose gateway is an SSH session of the same file
follows it when that is renamed; where the session that was there is kept,
the report says that the desktop uses it. A folder that has a symbol keeps
it. Sessions
are written into the same files as from the "New session" dialog; for SSH
sessions ~/.ssh/config gets the Include line after the usual question, and
nothing else, or stays as it is after "Only in Lotse"; if you cancel the
question, nothing is imported. The report names
what was imported, renamed, replaced and left out, the notes of each
session, and the lines of the file that were left out or changed.

## Files that are not configuration

- `~/.cache/lotse/`: downloads for drag and drop, removed after a day.
- `$XDG_STATE_HOME/lotse/recent.toml` (else `~/.local/state/lotse/`): the
  sessions opened last from the tree or the start page, newest first, at most
  12, as `sessions = ["web1", "rdp:Office PC"]` (the keys of the tree).
  Lotse writes it, mode 0600; without it the start page shows no tiles.
  Sessions that are gone stay in the file but are not shown.
- `$XDG_STATE_HOME/lotse/version.toml`: the version of Lotse that ran last,
  as `last-version = "1.7.0"`. A newer version says once what is new since
  then. Without the file, a start after an earlier version (its settings,
  sessions or state are there) counts as an update, any other as the first.
- `$XDG_RUNTIME_DIR/lotse/`: control sockets of the shared ssh connections and
  a lock file.

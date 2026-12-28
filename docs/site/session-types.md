<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Session types

Lotse opens eight kinds of sessions, each in a tab of its own: SSH, SFTP,
FTP and FTPS, RDP, VNC, telnet and serial lines, and the local terminal. The
"Session" button of the toolbar opens the dialog for a new one; quick
connect opens one without storing it (see [First steps](first-steps.md#quick-connect)).

![The dialog for a new SSH session](../design/after/4-dialog-ssh.png)

## SSH sessions

An SSH tab runs the system `ssh` in a terminal. `~/.ssh/config` and everything
it configures (keys, agents, jump hosts, host key checks) apply unchanged.
Passwords and passphrases are asked for by ssh itself in the terminal; Lotse
does not see or store them. Lotse adds only the options for connection sharing
described below.

### Where sessions come from

- **`~/.ssh/config`** and the files it includes. Lotse reads them to list
  hosts (and changes a simple host block only when you edit or delete it in
  the session dialog): every concrete alias of a `Host` line becomes a host. Patterns,
  negations and names starting with `-` create no entries. `Match` conditions
  are not evaluated, so hosts behind them are not listed. How a connection is
  made is always decided by ssh, not by Lotse's reading.
- **`~/.ssh/lotse_config.d/NAME.conf`**: sessions created with "New session".
  Each is an ordinary ssh configuration file with one `Host` block. Folder and
  favorite are comments in it (`# lotse-folder: Office/Floor 1`,
  `# lotse-favorite: yes`). The name is the ssh alias. Where it is not one
  word of letters, digits, dots, dashes and underscores, the alias is made of
  it and the name is a comment too: "Web Server 1" is `ssh Web-Server-1` in a
  terminal (`# lotse-name: Web Server 1`). The tooltip in the tree says the
  alias; quick connect, jump hosts and tunnels list it. A new session never
  overwrites an existing file. The dialog also sets key file, jump host, X11
  and agent forwarding, a command at login, keepalive and port forwardings;
  they are stored as the ssh options of the same meaning ([the configuration files](configuration.md)).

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
  "Record the Output" does by hand. Empty, the default, means no recording. A
  recording holds what is typed and shown as plain text.
- **Network**: for SSH the jump hosts in order and the tunnels of the
  session (see [tunnels and jump hosts](tunnels.md)); for RDP and VNC the
  SSH gateway in order. A `ProxyCommand` that you wrote into the file by
  hand is shown there, marked "set by hand", and kept as it is; the dialog
  sets no jump host next to it. HTTP and SOCKS proxies for reaching the
  server are not offered.
- **Bookmark**: name, folder in the tree, a symbol and favorite.

"OK" saves, "Cancel" closes. Editing a session opens the same dialog. Where
these values are stored is described in
[the configuration files](configuration.md).

### Changing between SSH and RDP

The tiles **SSH** and **RDP** of the dialog change a session of Lotse into
the other kind. Name, host, user, folder, favorite, symbol and comment stay,
and so do its places in `sessions.toml`. The jump hosts become the SSH
gateway and the other way round. The port becomes the usual one of the new
kind, unless you type another. ssh knows "Office PC" as `Office-PC` then.

What the other kind does not have is removed: saved tunnels, port
forwardings, the key file and the command of an SSH session, the domain and
the clipboard setting of an RDP session, and lines that you wrote into the
file by hand. A question lists what the session has of these, and which
sessions go through it as a jump host, before anything is written; without
any there is no question. The new file is written before the old one is
removed.

Hosts of `~/.ssh/config` stay SSH, and the other kinds cannot be changed: a
new session is as quick there.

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

Apart from the hosts you edit or delete yourself (below), Lotse changes
nothing else in that file, and never without this question. It
does not touch a file that is read-only, hard-linked, not yours, or that
changed after the question was shown; it then asks again or reports the reason.
An existing Include of that directory is left alone. If `~/.ssh/config` does
not exist, it is created with this line and there is no backup.

"Only in Lotse" leaves `~/.ssh/config` as it is. Lotse then keeps a
configuration of its own, `~/.config/lotse/ssh_config`, which includes its
sessions, your `~/.ssh/config` and the configuration of the system, and starts
every ssh with it (`ssh -F`). The sessions work in Lotse as before; ssh outside
of Lotse does not know them, nor do scp, rsync or other programs. The choice
is kept in settings.toml (`ssh_config_include = false`); set it to `true` to
be asked again.

### Editing hosts of ~/.ssh/config

"Edit…" on a host of `~/.ssh/config` opens the session dialog with what its
block says. A simple block (`Host NAME`: one name, no pattern, not inside
`Match`, in `~/.ssh/config` or a file of yours below `~/.ssh`) can be
changed; others are shown read-only, and a note at the top says why. The name
cannot be changed here. Symbol, comment, terminal look and folder are kept in
`sessions.toml`, not in `~/.ssh/config`.

- Only the options you changed are written, each in its own line: indent,
  spelling and a comment at the end of the line stay, and so does everything
  else in the file. Saving without a change writes nothing.
- An option that is set twice or written in a way that the dialog cannot show
  is shown as it is and cannot be changed.
- Before every write Lotse shows the lines before and after ("Change the SSH
  Configuration?"), with a warning where an earlier block such as `Host *`
  sets the same option. The first write of a run makes a copy beside the
  file (`.config.lotse-backup-DATE`); the last five copies are kept.
- If the file was changed by something else after the dialog read it, nothing
  is written: Lotse reads it again, shows it with your changes and asks again.
- "Delete…" removes the block, after a question that shows its lines and
  names the sessions that use the host as a jump host or gateway. Comments
  above and below it stay. Its saved tunnels are removed only if you tick
  the box for them in that question.
- If no copy of the file can be made, nothing is written.
- "Edit hosts of ~/.ssh/config" in the settings, page SSH (`edit_ssh_config` in
  settings.toml) switches this off; the dialog then only shows the values.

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
  as further fields. It is off by default; switch it on in the settings,
  page Terminal, "Server load in the status bar" (`server-load = true`), or for one session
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


## SFTP tabs

"SFTP" in the dialog, or `sftp://` in quick connect, opens a tab with only the
files of a host, in two columns (see [Two columns](session-types.md#two-columns)). ssh
logs in first in a small terminal in the tab, so that a password or a host key
question can be answered there; once the shared connection answers, the tab
shows the files. If the connection ends, the terminal is shown again with the
offer to connect again. Without shared connections (see [Shared connections](session-types.md#shared-connections))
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
- **Another server on the left:** in an SFTP tab, and in a tab opened with
  "Open in Two Columns", the heading of the left column is a menu: "This
  computer", or the server of another tab that is connected (SSH, SFTP, or
  an RDP tab whose files were opened over SSH). Then the arrows copy from one
  server to the other. Lotse downloads the selection into a folder of its
  cache and uploads it from there; both steps are in the list of transfers,
  and the folder goes afterwards. Nothing goes from server to server
  directly.
- The sidebar shows the sessions for these tabs, not a second browser.

The browser in the sidebar of an SSH tab, or of an RDP tab whose files go
over SSH, has a button "Open in Two Columns" at the end of its path field: it
opens the same files in a tab of their own, in two columns, over the same
connection. Closing that tab leaves the session as it is.


## FTP and FTPS

An FTP tab shows the files of an FTP server in two columns, as an SFTP tab
does (see [Two columns](session-types.md#two-columns)), with upload and download in the queue of the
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


## VNC

A VNC tab shows the desktop of a VNC server, through libvncclient, in the
same kind of tab as RDP: a worker process of its own for each connection,
the image scaled to the tab, fullscreen, and the bar above the image.

- **Not encrypted.** VNC sends the image and every key in the clear; the
  status bar says so. Use it on a network you trust; otherwise, **until VNC
  over TLS comes (planned), lead it through an SSH gateway**: in the tab
  **Network** of the session dialog, add the SSH server under **SSH
  gateway, in order**, and give as **Host** the address of the VNC server
  as that server reaches it (`127.0.0.1` for a VNC server on the gateway
  itself). The way over the network then runs inside SSH; the status bar
  still says "not encrypted", as it sees only the part from Lotse to the
  forwarded port on this computer. See [desktops behind an SSH
  gateway](tunnels.md#desktops-behind-an-ssh-gateway).
  Best let the VNC server listen on `127.0.0.1` only (TigerVNC:
  `-localhost`), so that it cannot be reached without SSH.
- **Password only.** Lotse asks for the password of the server (classic VNC
  authentication) and keeps it in the password store of the system if you
  switch on "Save in the keyring" (not through an SSH gateway: there it is
  asked each time). The password itself does not cross the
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
| `sign-out` | boolean | Whether "Disconnect" signs out on the server first; without it as the settings say. See below. |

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
| Disconnect | Ends the connection. The session itself goes on running on the server, as after closing the window of the Remote Desktop client of Windows, unless "Sign out when disconnecting" is on (see below). |

Lotse's own Ctrl+Shift shortcuts always stay local. The status bar shows the
target, "RDP · NLA", the resolution, the clipboard setting and the decoding
path. Shortcut inhibition was not tested under Wayland.

### Signing out when disconnecting

RDP has no way for the client to sign out of a session: a disconnected
session goes on running on the server. "Sign out when disconnecting" in the
settings (Ctrl+Comma), page "General", changes what "Disconnect" does in
every RDP tab (`rdp-sign-out = true` in `settings.toml`; off at first). A
session can say otherwise: the same list in the "Advanced" tab of its dialog
has "As in the settings", "On" and "Off" (`sign-out` in its file). Lotse
then

1. presses Windows+R in the session, which opens "Run",
2. types `logoff` there, as Unicode characters, so that the keyboard layout
   of the server does not matter, and presses Enter,
3. waits up to 15 seconds for the server to end the session; that is a
   regular end, as when you sign out yourself.

If the server has not ended it by then (where "Run" is turned off by a
policy, for example), Lotse disconnects and says that the session may still
run on the server. A second click on "Disconnect" while it waits disconnects
at once. Closing the tab or the window only disconnects.

**Unlock a locked session first:** on the lock screen `logoff` and Enter go
into the password field, which counts as a failed sign-in. On the server,
the policy "Set time limit for disconnected sessions" ends sessions that
stay disconnected, without any client.

### RDP and the clipboard

**While the RDP image has the focus, the server can read text and pictures in
your clipboard,** also without you pasting anything there: the protocol lets the
server ask for them at any time. That includes a password or a screenshot you
have copied elsewhere and that is still in the clipboard when you click into the
image. Without the focus, Lotse gives out nothing.

**Files** copied in a file manager are pasted on the server, for example with
Ctrl+V in the Explorer there (on Linux and other Unix systems; not yet in
Lotse for Windows). The server gets the list of the files, folders with all
the files in them, when it pastes while the image has the focus; Lotse never
reads them before. It can then read those files, and only those, until
something else is copied here, with or without the focus. Only files with a
path on this computer are given; files that a file manager shows from another
server without such a path are left out. Files of the RDP server cannot be
pasted here.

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


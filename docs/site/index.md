<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Lotse

Lotse is a remote client for Linux administrators: SSH terminals, a file
browser on the same connection, tunnels, and remote desktops over RDP and
VNC, in one window with tabs and a tree of sessions. Its way of working
follows MobaXterm; it is a native GTK 4 program, free software under the
GPL (GPL-3.0-or-later).

![Lotse with the session tree and the start page](../design/after/1-start.png)

![An SSH tab with the file browser in the sidebar](../design/after/2-ssh-sftp.png)

## What it does

- **SSH** with the system's OpenSSH: `~/.ssh/config`, keys, agents and jump
  hosts work as on the command line. Several jump hosts in order, shown on
  the way and named when one fails. Further tabs, the file browser and the
  tunnels of a host share one login (ControlMaster).
- **Hosts of `~/.ssh/config`** edited and deleted in the session dialog
  where their block is simple: only the changed options are written, after
  a question with the lines before and after, and a copy is made first.
- **A file browser** beside the terminal, over SFTP on the same connection,
  that can follow the folder of the shell. Upload, download, drag and drop,
  rename, delete and permissions, each change on the server after a
  question; uploads replace files through a temporary file.
- **SFTP and FTP/FTPS tabs** with this computer and the server in two
  columns and a list of transfers.
- **Tunnels**: local and remote port forwardings and SOCKS proxies on the
  shared connection, kept per session and started with it if you like.
- **RDP** through FreeRDP 3 with NLA, a size that follows the tab, text and
  pictures in the clipboard, and certificates checked on first use. Each
  connection runs in a worker process of its own.
- **VNC, telnet and serial lines**, and local terminals.
- **MultiExec**: typing into several terminals at once.
- **A session tree** with folders and favorites, quick connect with
  suggestions, and a start page with the sessions opened last.
- **MobaXterm in both directions**: import from its session file or its
  page of HTML, export into a `.mxtsessions` file or a page of HTML with
  links for MobaXterm; see [Import and export](import.md).
- **Plain text configuration**: TOML files and ssh configuration that you
  can read and change by hand. Passwords only in the system's password
  store, never in a file.

## Where to go from here

- [Installation](installation.md): the APT repository, a single package,
  or a build from source.
- [First steps](first-steps.md): the window, quick connect, tabs and the
  terminal.
- [Guides](guides.md): ten tasks from start to end, from the first SSH
  session to a database over a tunnel and moving from MobaXterm.
- [Session types](session-types.md): SSH, SFTP, FTP, RDP, VNC, telnet and
  serial lines.
- [Troubleshooting](troubleshooting.md) and [Security](security.md): what
  to look at when something fails, and what Lotse keeps where.
- [Known limits](limits.md): what Lotse does not do, and what is not tested.

Lotse runs on Linux; it is built and tested on Debian 13 (trixie) on
amd64. Windows is a preview ([installation](installation.md#windows-preview));
macOS is planned, not ported. The source is at
[github.com/Der-Felix/lotse](https://github.com/Der-Felix/lotse); bugs go
to its [issues](https://github.com/Der-Felix/lotse/issues).

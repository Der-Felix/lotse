<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Lotse and MobaXterm

MobaXterm is the model for how Lotse is used: sessions in a tree on the left,
tabs on the right, a file browser next to the SSH terminal. This page compares
the two by feature. The MobaXterm side is described from its public feature
list and documentation as generally known, not from a test of a current
version; details may differ between its editions.

Four classes for Lotse:

- **There**: in Lotse 1.4, with the limits named in docs/site/limits.md.
- **Later**: worth having and possible within the rules of the project
  (CLAUDE.md); not built yet. [ROADMAP.md](../ROADMAP.md) lists them.
- **Not needed on Linux**: MobaXterm brings it because Windows lacks it, or
  Linux has it already.
- **Not planned**: excluded by the rules of the project or obsolete; it would
  need your decision.

## Sessions and connections

| Feature | MobaXterm | Lotse |
|---|---|---|
| SSH terminal | yes | **There**: the system `ssh` in a VTE terminal, shared connection (ControlMaster) for further tabs, SFTP and tunnels |
| Sessions from `~/.ssh/config` | no (own session store) | **There**: hosts of `~/.ssh/config` in the tree; own sessions in `~/.ssh/lotse_config.d/` |
| Editing hosts of `~/.ssh/config` | no | **There** (since 1.3): simple blocks, only the changed options, after a question with the lines before and after, with a copy of the file |
| Jump hosts, SSH gateway | yes | **There**: RDP and VNC through an SSH gateway (since 1.1); several jump hosts and gateway stations in order (since 1.3) |
| Telnet | yes | **There** |
| Serial lines | yes | **There**: device, speed, data bits, parity, stop bits, flow control |
| RDP | yes | **There**: FreeRDP 3, NLA only, certificate on first use, size follows the tab, text and picture clipboard, local files pasted on the server (since 1.10) |
| VNC | yes | **There**: libvncclient, password logins only, text clipboard; not encrypted; through an SSH gateway (since 1.1); TLS **Later** |
| SFTP as a session of its own | yes | **There**: files-only tab |
| FTP and FTPS | yes | **There**: AUTH TLS, passive mode; warning before FTP without encryption |
| Rlogin, Rsh | yes | **Not planned**: obsolete; devices that still need an unencrypted login mostly speak telnet, which Lotse has |
| Mosh | yes | **Later**: as a terminal tab that runs the system `mosh`, as SSH tabs run `ssh` |
| XDMCP | yes | **Not planned**: needs an X server inside the program, a non-goal |
| AWS S3, WSL, "Shell" with Cygwin | yes | **Not needed**: WSL and Cygwin are Windows; S3 is not a remote login |
| Browser session (web page in a tab) | yes | **Not needed**: the system has a browser |
| Quick connect | yes | **There**: `user@host`, `ssh://`, `rdp://`, `telnet://`, `serial:`, `sftp://`, `ftp://`, `ftps://`, `vnc://` |
| Open a session from the command line | yes | **There**: `lotse --connect NAME` |
| Import of MobaXterm sessions | (MobaXterm can export its sessions to a file) | **There**: from a `.mxtsessions` file or `MobaXterm.ini` (since 1.1) or a page of HTML with links of MobaXterm (since 1.3); SSH and RDP sessions, without passwords |
| Export of sessions | yes (to a file) | **There**: Lotse's own TOML (since 1.1), a page of HTML with links for MobaXterm or a `.mxtsessions` file (since 1.3) |
| Session folders, favorites | yes | **There**: `sessions.toml`, nested folders |
| Session settings per session (font, colors) | yes | **There** (since 1.1): font, colors, symbol and automatic recording per session |

## Terminal

| Feature | MobaXterm | Lotse |
|---|---|---|
| Tabs, split view | yes (2 or 4 panes) | **There**: up to four panes in one tab, also the session of a tab once more beside it |
| MultiExec (type into several terminals) | yes | **There**: only into the terminals chosen, marked, never stored |
| Search in the output | yes | **There** |
| Recording of a session to a file | yes (logs) | **There**: per tab, or every tab of a session into its folder (since 1.1) |
| Question before pasting several lines | partly | **There** |
| Color schemes of the terminal | yes | **There**: eleven built in (since 1.9 also Dracula, Nord, Gruvbox, One Dark, Tango) and own ones as TOML files |
| Settings window, keyboard shortcuts changed in it | yes | **There** (since 1.9): pages for each area with a search; looks for window and terminals in one click |
| Syntax highlighting of the output | yes | **Later** |
| Macros (recorded keystrokes) | yes | **Later** |
| Local terminal | yes (Cygwin bash) | **There**: the user's `$SHELL` |
| Unix tools, package manager (MobApt) | yes | **Not needed**: the system has them |

## Files

| Feature | MobaXterm | Lotse |
|---|---|---|
| SFTP browser next to the SSH terminal | yes | **There**: on the shared connection, no second login; the sidebar turns to it by itself when the tab is connected |
| Follow the terminal folder | yes | **There**: through OSC 7 with shell integration, and a sync button |
| Up- and download, drag and drop | yes | **There**: with a queue; drag and drop with the file manager not checked on a real desktop |
| Edit a remote file | yes | **There** (since 1.2): opened with the program of the desktop from a private copy, written back only after a question |
| Create a remote folder | yes | **There**: "New folder" in the browser's toolbar (since 1.1) |
| Change permissions, rename, delete remote files | yes | **There** (since 1.2): each after a question; replacing goes through a temporary file |

## Network tools

| Feature | MobaXterm | Lotse |
|---|---|---|
| SSH tunnels (local, remote, dynamic) | yes (MobaSSHTunnel) | **There** (overview since 1.4): all saved tunnels in one list, without a terminal tab; start with Lotse or with the session |
| SSH key generator | yes (MobaKeyGen) | **There**: a dialog for `ssh-keygen` |
| Ping, port scanner | yes (network tools) | **There**: from the menu of a session in the tree, or the Tools menu; since 1.11 any ports of any host, the usual ones with a click |
| Network scanner, Wake-on-LAN | yes | **Not needed**: nmap and wakeonlan are in Debian |
| Built-in servers (TFTP, FTP, HTTP, SSH, NFS, VNC, cron) | yes | **Not needed**: Debian has these servers |

## Graphics and system

| Feature | MobaXterm | Lotse |
|---|---|---|
| X11 server for forwarded programs | yes | **Not needed**: Linux has one (Xwayland or Xorg); `ssh -X` is a session option |
| Password manager for sessions | yes (master password) | **There**: the password store of the system through the Secret Service (GNOME Keyring tested; KWallet not checked); never in a file |
| Portable edition, plugins | yes | **Not planned**: Lotse is a Debian package; no plugin system |
| Text editor (MobaTextEditor) | yes | **Not needed**: the system has editors |
| Dark mode | yes | **There**: dark by default, light or "follow system" |
| Translations of the program | not checked | **There**: German; others **later** through po/ |
| macOS, Windows | Windows only | **Later**: docs/PORTING.md |
| License | proprietary, free Home edition | GPL-3.0-or-later |

<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Known limits

## How far it is tested

Nearly everything was tested under Xvfb against servers on 127.0.0.1: a private
sshd, `freerdp-shadow-cli3` and an own RDP test server. Not tested: the full
window test in a Wayland session (a test by hand under KDE Plasma on
Wayland was done and found the faults that 1.2.1 corrects; GNOME on Wayland
was not tried), real SSH servers, and a Windows RDP server beyond its certificate
question.
[STATUS.md](https://github.com/Der-Felix/lotse/blob/main/STATUS.md) lists
this per feature. The list below names the most important points.

## Limits


- **Linux first.** Windows is a preview, tried on Windows Server 2025 only
  ([installation](installation.md#windows-preview)); macOS is not ported
  yet (see [the plan](https://github.com/Der-Felix/lotse/blob/main/docs/PORTING.md)).
- **Debian 13 (trixie) on amd64** is the system Lotse is built and tested
  on. Other distributions, other Debian releases and arm64 are not tested.
- **Test coverage.** See "How far it is tested" above. In particular not tested: a
  full window test in a Wayland session, installing the package from the
  repository, real SSH servers with `ProxyJump` or `Match exec`, a Windows
  RDP server (keyboard, clipboard, pictures, redirection), a slow or lossy
  network, SFTP servers other than OpenSSH.
- **GPU decoding** has never run (see [RDP decoding](session-types.md#rdp-decoding)).
- Sessions and folders are managed from the menu of the session tree. Hosts
  from `~/.ssh/config` can be edited only where their block is simple (one
  name, no pattern, not in `Match`); renaming them is not possible.
- The files are not watched; use "Read Sessions and Settings Again" (Ctrl+Shift+R) after changing them by hand. All
  files and their formats are described in [the configuration files](configuration.md).
- The status bar shows no latency.
- In an RDP tab a finger can click but not drag.
- VNC is not encrypted and knows only password logins (see [VNC](session-types.md#vnc)).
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
- No X11 forwarding server, no Flatpak, no editing of remote files in place. These are
  non-goals.

<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# The file browser

The files of an SSH tab are in the tab **Sftp** of the rail, which is there
only while the tab that is worked in is a connected SSH session or an RDP
session ([the files of an RDP tab](#the-files-of-an-rdp-tab)); for every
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
- In a split tab the sidebar follows the pane that is worked in.
- If you choose "Sessions" or "Tools" by hand, this tab keeps away from its
  files (showing the one of the two chosen last). Choosing "Sftp" by hand
  lets it follow again.
- A hidden sidebar (Ctrl+Shift+B) is not shown by this.
- Switch it off with "Sidebar follows the tab" in the settings (page SSH),
  or `sftp_sidebar_auto = false` in `settings.toml`. Then the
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

## The files of an RDP tab

An RDP tab has the tab Sftp as well, for the files of the same computer over
SSH. It is not chosen by itself: a click on it shows "Connect over SSH", with
the host and the user of the RDP session, port 22. The button logs in, and
asks for a password or passphrase in a dialog if ssh needs one; then the
browser works as for an SSH tab. The domain of the RDP session goes into the
name as `DOMAIN\user`, and a gateway of the RDP session is the way there as
well (`ssh -J`).

On Linux and macOS the login is a shared connection: an SSH tab to the same
computer that is open already is used without a second login, and one opened
afterwards uses this one. On Windows every login stands by itself.

The computer needs an SSH server. Windows has one as an optional feature:

1. Settings, System, Optional features, "View features", search for
   "OpenSSH Server", install it.
2. In "Services", set "OpenSSH SSH Server" to start automatically, and start
   it. In PowerShell as administrator the same is
   `Start-Service sshd` and `Set-Service -Name sshd -StartupType Automatic`.
3. The installation opens port 22 in the Windows firewall for it.

A Linux desktop with xrdp has an SSH server in the package `openssh-server`.

## Opening a file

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

## Follow the terminal folder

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

## Upload and download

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

## Limits of the SFTP browser

- No editing in place: a file is opened as a copy on this computer and
  written back only after asking (see "Opening a file").
- Symbolic links, devices and sockets inside a folder are never followed or
  copied; they are counted and reported. A link that you select by itself is
  followed once.
- Names of the server that cannot be one plain file name here (such as `..` or
  names with `/`) are left out and counted.
- A transfer is limited to 200 000 entries and a depth of 64 folders. A
  directory with more than 500 000 entries is not listed.
- A running listing cannot be cancelled; a transfer can.
- Only OpenSSH's SFTP server was tested.

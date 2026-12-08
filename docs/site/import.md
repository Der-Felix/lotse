<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Import from MobaXterm

![The import of MobaXterm sessions](../design/after/5-import.png)

## Import and export

- **From MobaXterm:** Tools, "Import from MobaXterm…" (or the start page)
  reads a `.mxtsessions` file, `MobaXterm.ini` or a page of HTML with
  links of MobaXterm. SSH and RDP sessions are
  taken over with name, folder, host, port, user, command at the start,
  comment, the jump hosts as ProxyJump in the same order, and the SSH
  gateway of an RDP session. Other types and lines that cannot be read are
  left out and named with their line. Passwords, keys and host keys are
  never imported.
- **Between computers:** Tools, "Export Sessions…" writes the chosen
  sessions and folders, with their tunnels and settings, into one readable
  file; "Import Sessions…" reads it again. No passwords and no keys are in
  it, not even the name of a key file. Simple hosts of `~/.ssh/config` go
  along while "Include hosts of ~/.ssh/config" is checked; on the other
  computer they become sessions of Lotse.
- **As a page:** choose "HTML" as the format. The page lists folders and
  sessions for a browser, with links that start a session in MobaXterm
  (switch them off with "Insert links for MobaXterm"); it also holds the
  sessions of Lotse, which "Import Sessions…" reads again without loss.
- **To MobaXterm:** choose "MobaXterm (.mxtsessions)" as the format in the
  export dialog. SSH and RDP sessions are written with host, port, user,
  command, jump hosts, gateway, symbol and comment. What MobaXterm cannot
  take is left out or named in a report after the export.
- Before anything is written, a preview lists the sessions with check boxes;
  a name that exists already is skipped unless you choose to rename or
  replace it. These sessions are listed first. Where the file holds
  sessions of several kinds, a check box for each kind (such as SSH or RDP)
  takes or leaves all sessions of that kind.
- "Jump hosts and SSH gateways" in the preview keeps them as in the file,
  removes them from all sessions, or replaces them in all sessions with
  stations you enter (host, port, user, in their order). A session whose
  jump hosts Lotse cannot use is shown unchecked with the reason; it can be
  imported once they are removed or replaced. See [the configuration files](configuration.md#import-from-mobaxterm).


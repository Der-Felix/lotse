<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Security

What Lotse keeps, where, and what it does not do.

## Passwords and keys

- Passwords of RDP, VNC and FTP are kept only in the password store of the
  system (the Secret Service, for example GNOME Keyring), and only if you
  tick "Save in the keyring". No file of Lotse holds a password.
- SSH logins are done by the `ssh` of the system with your keys and your
  agent. Lotse reads no private key. A passphrase or password that ssh asks
  for in a terminal goes to ssh directly; for a tunnel, which has no
  terminal, Lotse asks in a dialog and passes the answer to ssh over a
  socket that only processes of yours started by Lotse can use. After
  "Cancel" nothing is sent.
- A new SSH key (Tools, "Generate SSH Key…") gets its passphrase through a
  pipe, never in an argument, a file or the environment.
- The import from MobaXterm and the export of sessions carry no passwords,
  no keys and no host keys, not even the name of a key file.

## Servers you have not seen before

- Host keys of SSH servers are checked by ssh, with your `known_hosts`.
- The certificate of an RDP server, and that of an FTPS server that the
  system does not trust, is shown with its fingerprint the first time and
  kept only when you choose "Trust and Connect". A certificate that changed later is
  shown with the old and the new fingerprint, and connecting is not the
  default answer.
- An RDP server that sends the client on to another host behind an SSH
  gateway is refused, as that host would be reached past the gateway.

## Your files

- `~/.ssh/config`, and a file of yours below `~/.ssh` that it includes,
  is changed only after a question that shows the lines: once to add the
  `Include` line for the sessions of Lotse, and when you edit or delete a
  simple host block yourself. Before the first change of a file in a run
  of Lotse a copy of it is made beside it (when there is a file to copy).
  Everything else in it stays byte for byte. "Edit hosts of
  ~/.ssh/config" in the settings (page SSH) switches the editing off.
- A file that you open from the server is downloaded into a folder below
  `~/.cache/lotse/open/` that only you can read, never executable, and
  removed when the tab closes. It is written back to the server only after
  you answer "Upload".
- Every change on a server (upload, delete, rename, new folder) asks first
  and goes through a temporary file where that is possible.
- A recording of a terminal (tab "Terminal" of a session, or "Record the
  Output") is plain text with everything shown, passwords that a program
  echoes included. Keep the folder where only you can read it.

## Connections

- Telnet, FTP without TLS and VNC are not encrypted: everything typed,
  passwords too, can be read on the network.
- Tunnels listen on the loopback address unless you tick "Listen on all
  addresses"; then other computers of the network reach them as well.
- Forwarding the agent lets the server use your keys while you are
  connected; only for servers that you trust.
- Each RDP and VNC connection runs in a process of its own, so that a
  failing connection cannot take the window with it.
- MultiExec sends what you type to every chosen terminal at once, without
  another question; the orange band shows while it is on.

## The documentation

These pages load nothing from other servers: no fonts, scripts or
counters. Installed with the package they are read from
`/usr/share/doc/lotse/html`.

## Reporting a weakness

Report a problem that touches security without details first, and ask in
an [issue](https://github.com/Der-Felix/lotse/issues) for a private way to
send them (see [contributing](contributing.md#reporting-a-bug)).

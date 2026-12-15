<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Troubleshooting

What to look at first when something does not work. Most messages of Lotse
name the cause and, for a way over several hosts, the station where it
broke, as far as the messages of ssh tell it.

## An SSH tab ends at once

- Read what ssh wrote in the terminal: Lotse starts the `ssh` of the
  system, and its messages are the first source. Lotse adds a line below
  them when it can tell more, for example "The way through SSH broke at
  station 2 of 3 (inner): it refused the login."
- The same host in a terminal of its own, `ssh -v NAME`, shows the same
  problem with more detail. `ssh -G NAME` prints the options that ssh uses
  for it, after `Include`, `Match` and `Host *`.
- A session of Lotse is a host of ssh in `~/.ssh/lotse_config.d/`. If ssh
  in a terminal does not know it, the line
  `Include lotse_config.d/*.conf` is missing at the top of `~/.ssh/config`
  (see [the one change to ~/.ssh/config](session-types.md#the-one-change-to-sshconfig)).
  After "Only in Lotse" that is so on purpose:
  `ssh -F ~/.config/lotse/ssh_config NAME` reaches it as Lotse does.
- A changed host key is refused by ssh, not by Lotse. Check the new key
  with the administrator of the server before you remove the old one with
  the command that ssh names in its warning. ssh keeps the key under the
  host name it connects to (`[HOST]:PORT` for a port other than 22), not
  under the name of the session: `ssh -G NAME` shows `hostname` and
  `port`, and `ssh-keygen -R HOST` or `ssh-keygen -R '[HOST]:PORT'`
  removes it.

## The file browser stays empty

- The file browser and the tunnels run over the shared connection of the
  tab (ControlMaster of ssh). Where there is none, the browser says so
  ("SFTP needs the shared connection of this tab.").
- The server needs SFTP (`Subsystem sftp` in its sshd_config).
- "Follow terminal folder" needs a shell on the server that reports its
  folder (OSC 7). The button next to the check box shows a line for
  `~/.bashrc` when nothing is reported; see [follow the terminal
  folder](file-browser.md#follow-the-terminal-folder).

## A tunnel does not start

- The reason is shown under the tunnel in the overview (**Tunneling**).
- A port that another program holds already cannot be used. For a port of
  this computer the editor names that program where the system tells it;
  a port on the server is not checked before the start. Below 1024 only
  the administrator may listen on this computer, and only root on the
  server.
- With **Listen on all addresses**, a port on the server listens on all
  its addresses only if its sshd allows it (`GatewayPorts`); otherwise it
  listens on the loopback address of the server.
- If ssh needs a password or a passphrase for the tunnel, Lotse asks in a
  dialog. After "Cancel" no password is sent and the tunnel does not
  start.

## RDP

- **The Certificate Has Changed**: Lotse compares it with the fingerprint
  you accepted before. Connect only if you know why it changed, for example
  a renewed certificate of the server.
- A login that the server refuses is asked for again; Lotse never retries
  by itself. A Windows account may need its domain: in the field for it, or
  written as `DOMAIN\user`.
- Through an SSH gateway, the tab logs in to the gateway first, in a small
  terminal of its own. If that fails, the message names the station, as
  far as the messages of ssh tell it.

## The settings or a session file are not read

Lotse reads its files at the start and with "Read Sessions and Settings Again" (Ctrl+Shift+R); it
does not watch them. Where a problem is shown depends on the file:

- the files of the sessions: in the session tree ("Configuration problems",
  with the reason in its tooltip);
- `settings.toml`: in a message at the bottom of the window for a few
  seconds; a file that cannot be read at all is not changed by Lotse;
- `tunnels.toml`: in the overview of the tunnels.

The files and their formats are in [the configuration files](configuration.md).

## The documentation does not open

F1 and the "?" of a dialog open these pages with the browser of the
desktop: the pages installed with the package if they are there, else the
website. If no program opens them, Lotse shows the address to copy.

## Reporting a problem

If none of this helps, see [reporting a bug](contributing.md#reporting-a-bug):
the version from "About Lotse", the system, and what happened, without
host names, addresses or passwords.

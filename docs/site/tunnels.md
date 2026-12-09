<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Tunnels and jump hosts

## Tunnels

A tunnel leads a port through an SSH session: a port of this computer to a
host behind the server, a port of the server to a host on this side, or a
SOCKS proxy for the browser. Tunnels are kept for an SSH session and run
without a terminal tab, over the shared connection of their session. They
end with Lotse. Windows shares no connections: there each tunnel logs in by
itself, and Lotse asks in a dialog what ssh asks (a password or a
passphrase).

**Tunneling** in the toolbar opens the overview of all saved tunnels: one
row each with a dot for its state (green running, blue starting, grey
stopped, red failed, with the reason below), its name or else its way, and
**Start with Lotse**, **Start** or **Stop**, **Edit** and **Delete**.
**New Tunnel…** opens the editor. Deleting asks first.

![The overview of the tunnels](pictures/guide-tunnels.png)

### The three kinds

The editor shows the way of a tunnel as a drawing, the same in the dark
and the light color scheme:

| Kind | Way |
|---|---|
| **Local (-L)**: reach a service behind the server as if it ran on this computer. | ![Local: this computer, the SSH server, the target](pictures/tunnel-local-dark.png) ![The same in light](pictures/tunnel-local-light.png) |
| **Remote (-R)**: let the server reach a service on this side. | ![Remote: the SSH server, this computer, the target](pictures/tunnel-remote-dark.png) ![The same in light](pictures/tunnel-remote-light.png) |
| **Dynamic/SOCKS (-D)**: use the server as a SOCKS proxy; the browser reaches every host that the server reaches. | ![SOCKS: this computer, the SSH server, any host](pictures/tunnel-socks-dark.png) ![The same in light](pictures/tunnel-socks-light.png) |

### A new tunnel

The editor asks, in the order of the drawing, for the port that listens
(**Local port**, or **Port on the server** for a remote tunnel), the **SSH
session**, and for local and remote tunnels the **Target host** and
**Target port**: as the server reaches them for a local tunnel, as this
computer reaches them for a remote one. A **Name** is optional; without
it the way is its name. Then:

- **Listen on all addresses**: off, the port listens on the loopback
  address only, so only programs of that computer reach it. On, other
  computers of the network reach it too; for a port on the server, its
  sshd has to allow that (`GatewayPorts`).
- **Start with Lotse**: started every time Lotse starts, one after the
  other.
- **Start with every connection of the session**: started when a tab of
  the session connects, and ended with that connection.

Below the fields the editor shows the option of ssh for the same tunnel
(**Copy** puts it on the clipboard) and how to use it, for example "Open
http://localhost:8080 in the browser". A port below 1024 gets a note, and
so does a port of this computer that another program holds already, with
the name of that program where the system tells it. A tunnel that is
saved already is refused, and so is a port that is not a number from 1 to
65535.

### How tunnels run

- A tunnel uses the shared connection of a tab of its session if there is
  one; else Lotse makes one for its tunnels and keeps it while one of them
  runs, also after the last tab of the session closed.
- If ssh needs a password, a passphrase or the answer to a new host key,
  Lotse asks for it in a dialog that names the session and the station,
  one question at a time. The answer goes to ssh only. After "Cancel" no
  password is sent.
- The tab **Network** of the session dialog lists the tunnels of that
  session the same way, with **Start when connecting** as its check box.
  Forwardings that are written in the ssh file of the session
  (`LocalForward` and the like) are shown there with a note, and **Turn
  into a Tunnel of Lotse** makes saved tunnels of them; new ones are always
  made as tunnels of Lotse.
- Saved tunnels are in `~/.config/lotse/tunnels.toml` (see [the
  configuration files](configuration.md)). Lotse writes the file as a
  whole; one that is not valid TOML is reported and never overwritten.

## Jump hosts

SSH sessions reach hosts behind a jump host the way OpenSSH does it, with
`ProxyJump`:

- In `~/.ssh/config`, a `ProxyJump` line of a host applies to its tab, its
  file browser and its tunnels, as for `ssh` on the command line. Lotse
  reads it to show it and passes the same stations in the same order (see
  below).
- In the "New session" dialog, the tab **Network** holds the jump hosts of
  a session of Lotse as a list in the order they are passed. Each station
  is a host with an optional port and user, or an SSH session chosen from
  the tree; the buttons of a row move it up or down or remove it. What the
  line to add one holds when you press OK counts as added. The list is
  stored as `ProxyJump` with commas in the session's file (see [the
  configuration files](configuration.md)); a chain written by hand is read
  into the list the same way.
- An SSH session with **Offered as jump host** (tab **Bookmark** of its
  dialog) comes first in the lists of jump hosts and SSH gateways, before
  the other sessions. The mark is kept in `sessions.toml`, also for hosts of
  `~/.ssh/config`, whose file stays as it is.
- The import from MobaXterm takes the jump hosts of a session over, in the
  same order (see [Import from MobaXterm](import.md)).
- Before ssh starts, the notice in the terminal names the jump hosts in
  their order as `ssh -G` reads them, and the status bar shows the way,
  `bastion → inner → host`.
- When the way breaks, a line below what ssh said names the station:
  "The way through SSH broke at station 2 of 3 (inner): it refused the
  login." Lotse tells it from the messages of the stations, which it can
  count only where the stations after the first log at INFO or more (the
  default of ssh); otherwise it says that it cannot tell.
- The way stays when the tab that began the shared connection is closed:
  Lotse passes the jump hosts as a `ProxyCommand` that ignores SIGHUP, so
  that the other tabs, the file browser and the tunnels on that connection
  go on. Not for a jump host that Lotse cannot take as a station (written as
  an `ssh://` address, for example): such a way is left to ssh as it is
  written, and ends with the first tab as before.
- A `ProxyCommand` that you wrote by hand is kept and shown, marked "set by
  hand"; the dialog sets no jump host next to it.

Ping and the port check of the "Tools" menu go straight to the host, not
through the jump host.

## Desktops behind an SSH gateway

An RDP profile or a VNC session can go through an SSH gateway: the same
kind of list as the jump hosts, set in the tab **Network** of the "New
session" dialog (in the file `gateway = ["bastion", "inner"]`; see [the
configuration files](configuration.md)). The last station reaches the
desktop, the ones before it lead to it. The tab logs in over the whole way
first, in a small terminal of its own that shows the stations in order and
asks for a password or a new host key where a station needs one, and keeps
that shared connection. Lotse forwards a port that the system finds free on
127.0.0.1 to the desktop and connects there; the status bar shows "Through
bastion → inner". An SSH session as the only station brings its own jump
hosts (ProxyJump) along.

- The certificate of an RDP server is checked and kept for the name of the
  desktop, not for 127.0.0.1, so a stored fingerprint stays that of the
  server. A server that sends the client on to another host is refused, as
  that host would be reached past the gateway.
- What failed is said, with the station where the way broke as far as the
  messages of ssh tell it: it cannot be reached, it refused the login, it
  may not or cannot reach the next station or the desktop.
- Closing the tab ends the forwarding; the connection to the gateway ends
  when no other tab uses it.
- Through a gateway the password of the desktop is asked for each time and
  not kept in the password store: the same address behind two gateways can
  be two different desktops.


# Tunnels and jump hosts

## Tunnels

"Tunneling" opens the port forwardings of the SSH tab that is worked in. They run
on the shared connection (`ssh -O forward`, `ssh -O cancel`) and belong to the
connection, not to the tab: they end with its last tab.

The dialog has a form for a new tunnel and a list of the tunnels of this
connection. Three kinds:

| Kind | Meaning |
|---|---|
| Local port to a host behind the server | a port of this computer leads to `host:port` as seen from the server (`ssh -L`) |
| Port of the server to a host on this side | a port of the server leads to `host:port` as seen from this computer (`ssh -R`) |
| SOCKS proxy through the server | a port of this computer is a SOCKS proxy (`ssh -D`) |

- **Loopback only.** There is no field for a bind address. Local ports and
  SOCKS proxies listen on the loopback address of this computer. For a port on
  the server, Lotse asks for the loopback address as well, but the server
  decides: with `GatewayPorts yes` in its configuration it listens on all
  addresses.
- The port is 1 to 65535. The target is `host:port` with a plain host name, an
  IPv4 address, or an IPv6 address in brackets.
- Each tunnel in the list has a Start or Stop button and two switches:
  - **Keep for this session** stores the tunnel for the session's alias.
  - **Start with every connection of this session** is off by default and has
    to be turned on per tunnel. Such a tunnel is started once when the
    connection first answers. A failure is shown as a message and not repeated.
    A connection that was silent for some seconds and answers again counts as
    a new one: its automatic tunnels are started again.
    A tunnel that you stopped by hand stays stopped.
- The list shows what this Lotse process started. Forwardings from your own ssh
  configuration are not shown.

Kept tunnels are in `~/.config/lotse/tunnels.toml`:

    [[tunnel]]
    session = "web1"
    kind = "local"        # "local", "remote" or "dynamic"
    listen = 8080
    host = "localhost"    # not for "dynamic"
    port = 80
    auto = true           # only if it starts by itself

Lotse rewrites this file as a whole when you change something in the dialog:
comments and invalid entries in it are lost then. A file that is no valid TOML
is reported in the dialog and never overwritten.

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
- What failed is said, with the station where the way broke: it cannot be
  reached, it refused the login, it may not or cannot reach the next
  station or the desktop.
- Closing the tab ends the forwarding; the connection to the gateway ends
  when no other tab uses it.
- Through a gateway the password of the desktop is asked for each time and
  not kept in the password store: the same address behind two gateways can
  be two different desktops.


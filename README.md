<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Lotse

Lotse is a remote client for Linux administrators: SSH terminals, a file
browser on the same connection, tunnels, and remote desktops over RDP and
VNC, in one window with tabs and a tree of sessions. Its way of working
follows MobaXterm; it is a native GTK 4 program and free software.

![An SSH tab with the file browser in the sidebar](docs/design/after/2-ssh-sftp.png)

| | | |
|---|---|---|
| ![A tab split into three panes](docs/design/after/6-split.png) | ![The settings with the looks](docs/design/after/7-settings-appearance.png) | ![The session dialog for SSH](docs/design/after/4-dialog-ssh.png) |
| A tab split into up to four panes | Looks for the window and the terminals | Sessions with all their options |

**Documentation:** https://der-felix.github.io/lotse/, with
[guides](https://der-felix.github.io/lotse/guides.html) from the first SSH
session to a database over a tunnel. Installed with the package, F1 opens
the same pages from `/usr/share/doc/lotse/html`.

## Features

- **SSH** with the system's OpenSSH: `~/.ssh/config`, keys, agents and jump
  hosts work as on the command line; tabs, file browser and tunnels of a
  host share one login.
- **A file browser** beside the terminal, over SFTP, that can follow the
  folder of the shell; every change on the server after a question.
- **Tunnels** (local, remote, SOCKS) kept per session, running without a
  terminal tab.
- **RDP** through FreeRDP 3 with NLA, also behind an SSH gateway; **VNC,
  telnet, serial lines, SFTP and FTP/FTPS** tabs, and local terminals.
- **Tabs split into up to four panes**, **MultiExec** to type into several
  terminals at once, a **session tree** with folders and favorites, and
  **MobaXterm in both directions** (import and export).
- **A settings window** (Ctrl+Comma) with looks that set the window and the
  terminals in one click, accent colors, terminal color schemes such as
  Solarized, Dracula, Nord, Gruvbox, One Dark and Tango, your own schemes
  as files, and keyboard shortcuts to change.
- **Plain text configuration**: TOML and ssh configuration. Passwords only
  in the system's password store, never in a file.

[Lotse and MobaXterm, feature by feature](docs/FEATURES.md); what is planned:
[ROADMAP.md](ROADMAP.md).

## Install

**Supported: Debian 13 (trixie) on amd64**, where Lotse is built and
tested. From the signed APT repository:

    sudo install -d -m 0755 /etc/apt/keyrings
    sudo curl -fsSL -o /etc/apt/keyrings/lotse-archive-keyring.asc \
        https://der-felix.github.io/lotse/apt/lotse-archive-keyring.asc
    printf '%s\n' 'Types: deb' \
        'URIs: https://der-felix.github.io/lotse/apt' \
        'Suites: trixie' 'Components: main' 'Architectures: amd64' \
        'Signed-By: /etc/apt/keyrings/lotse-archive-keyring.asc' |
        sudo tee /etc/apt/sources.list.d/lotse.sources
    sudo apt update && sudo apt install lotse

How to check the key's fingerprint, and single packages with their
signatures: [Installation](https://der-felix.github.io/lotse/installation.html).
What is not tested is in [Known limits](https://der-felix.github.io/lotse/limits.html).

From source, with the Rust of Debian 13 (rustc 1.85, no rustup):

    sudo apt install rustc cargo meson ninja-build pkgconf gettext \
        libgtk-4-dev libadwaita-1-dev libvte-2.91-gtk4-dev \
        libsecret-1-dev freerdp3-dev libwinpr3-dev libvncserver-dev \
        libgio-2.0-dev-bin desktop-file-utils appstream librsvg2-common \
        python3-markdown
    git clone https://github.com/Der-Felix/lotse.git
    cd lotse
    cargo run

Windows: a preview, tested on Windows Server 2025 so far, as a setup
program and a zip with every release
([installation](https://der-felix.github.io/lotse/installation.html)), or
built from the source with MSYS2 ([docs/PACKAGING.md](docs/PACKAGING.md)).
On Windows, Lotse uses the OpenSSH of Windows, without shared connections:
the tab, the file browser and the tunnels of a host each log in by
themselves.
macOS is planned, not ported ([docs/PORTING.md](docs/PORTING.md)).

## Code map

[docs/graph/GRAPH_REPORT.md](docs/graph/GRAPH_REPORT.md) is a map of the
source: its parts, the most connected types and functions, and how they
hang together. [The interactive graph](https://der-felix.github.io/lotse/graph.html)
shows the same on the website. Both are made with
[graphify](https://github.com/Graphify-Labs/graphify) from the syntax tree
of the last release (`scripts/code-map.sh`), without a language model.

## Bugs and contributing

Report bugs at https://github.com/Der-Felix/lotse/issues; leave out host
names, addresses and anything else you would not publish.
An issue of yours was closed and is not solved? A comment that begins with
`/reopen` opens it again.
[Contributing](https://der-felix.github.io/lotse/contributing.html) has the
checks a change must pass. How it is built: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md);
the configuration files: [docs/FORMATS.md](docs/FORMATS.md); why:
[DECISIONS.md](DECISIONS.md); what was tested: [STATUS.md](STATUS.md);
changes: [CHANGELOG.md](CHANGELOG.md); and the manual page `lotse(1)`.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

# Lotse

Lotse is a remote client for Linux administrators: SSH terminals, a file
browser on the same connection, tunnels, and remote desktops over RDP and
VNC, in one window with tabs and a tree of sessions. Its way of working
follows MobaXterm; it is a native GTK 4 program and free software.

![Lotse with the session tree and the start page](docs/design/after/1-start.png)

![An SSH tab with the file browser in the sidebar](docs/design/after/2-ssh-sftp.png)

**Documentation:** https://der-felix.github.io/lotse/

## Features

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
  links for MobaXterm; between computers, an export of Lotse's own.
- **Plain text configuration**: TOML files and ssh configuration that you
  can read and change by hand. Passwords only in the system's password
  store, never in a file.

## Install

**Supported: Debian 13 (trixie) on amd64.** Lotse is built and tested
there; its automated tests run under Xvfb against servers on 127.0.0.1.
Not tested: other Debian releases, Ubuntu and other distributions, arm64,
installing the package from the repository, the full window test in a
Wayland session (only a test by hand under KDE Plasma was done), real SSH
servers with `ProxyJump` or `Match exec`, a Windows RDP server beyond its
certificate question, a slow or lossy network, and SFTP servers other than
OpenSSH (see [Known limits](https://der-felix.github.io/lotse/limits.html)).

The repository and the releases below start with the first public release;
until it is out, build from source.

### From the APT repository

    sudo install -d -m 0755 /etc/apt/keyrings
    sudo curl -fsSL -o /etc/apt/keyrings/lotse-archive-keyring.asc \
        https://der-felix.github.io/lotse/apt/lotse-archive-keyring.asc
    gpg --show-keys /etc/apt/keyrings/lotse-archive-keyring.asc

Compare the fingerprint with the one in the release notes, then add the
source as `/etc/apt/sources.list.d/lotse.sources` (for example with
`sudo tee /etc/apt/sources.list.d/lotse.sources`):

    Types: deb
    URIs: https://der-felix.github.io/lotse/apt
    Suites: trixie
    Components: main
    Architectures: amd64
    Signed-By: /etc/apt/keyrings/lotse-archive-keyring.asc

and install:

    sudo apt update
    sudo apt install lotse

### A single package

Each [release on GitHub](https://github.com/Der-Felix/lotse/releases) has
the `.deb`, its debug symbols, `SHA256SUMS` and its signature
`SHA256SUMS.asc`, made with the key of the repository:

    gpg --dearmor < /etc/apt/keyrings/lotse-archive-keyring.asc > lotse-key.gpg
    gpgv --keyring ./lotse-key.gpg SHA256SUMS.asc SHA256SUMS
    sha256sum -c --ignore-missing SHA256SUMS
    sudo apt install ./lotse_1.3.0-1_amd64.deb

A package installed this way gets no updates through apt.

### From source

On Debian 13, with the Rust of Debian (rustc 1.85, no rustup):

    sudo apt install rustc cargo meson ninja-build pkgconf gettext \
        libgtk-4-dev libadwaita-1-dev libvte-2.91-gtk4-dev \
        libsecret-1-dev freerdp3-dev libwinpr3-dev libvncserver-dev \
        libgio-2.0-dev-bin desktop-file-utils appstream librsvg2-common \
        python3-markdown
    git clone https://github.com/Der-Felix/lotse.git
    cd lotse
    cargo run

Meson builds and installs it (`meson setup builddir`, `meson compile -C
builddir`, `meson install -C builddir`); the Debian package is described in
[docs/PACKAGING.md](docs/PACKAGING.md).

## Platforms

| System | State |
|---|---|
| Linux | Done. Debian 13 (trixie) on amd64 is supported. |
| macOS | Planned, not ported ([docs/PORTING.md](docs/PORTING.md)). |
| Windows | Planned, not ported ([docs/PORTING.md](docs/PORTING.md)). |

## Bugs and contributing

Report bugs at https://github.com/Der-Felix/lotse/issues, with the version
of Lotse, the system and the desktop, and what happened; leave out host
names, addresses and anything else you would not publish.
[Contributing](https://der-felix.github.io/lotse/contributing.html) has the
checks a change must pass and the rules of the project.

Further documents: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (how it is
built), [docs/FORMATS.md](docs/FORMATS.md) (the configuration files),
[docs/FEATURES.md](docs/FEATURES.md) (Lotse and MobaXterm, feature by
feature), [DECISIONS.md](DECISIONS.md) (why), [STATUS.md](STATUS.md) (what
was tested, step by step), [CHANGELOG.md](CHANGELOG.md), and the manual page
`lotse(1)`.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

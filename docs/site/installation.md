<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Installation

## What is supported

**Debian 13 (trixie) on amd64** is the system Lotse is built for and tested
on. The packages are built there, with the Rust, GTK 4, libadwaita, VTE and
FreeRDP of Debian 13. The package depends on `openssh-client`; installing it
from the repository has not been tested yet.

The APT repository and the releases on GitHub start with the first public
release; until it is out, build from source.

Not tested: other Debian releases, Ubuntu and other distributions, arm64
(the source builds there in principle; see
[the notes on packaging](https://github.com/Der-Felix/lotse/blob/main/docs/PACKAGING.md)).
The automated tests run under Xvfb against servers on 127.0.0.1; see
[Known limits](limits.md) for what they do not cover.

## From the APT repository

The repository gets every release and keeps the older ones. It is signed;
apt checks the signature with the key that you put into
`/etc/apt/keyrings/` and that is named for this repository only.

1. Fetch the key:

        sudo install -d -m 0755 /etc/apt/keyrings
        sudo curl -fsSL -o /etc/apt/keyrings/lotse-archive-keyring.asc \
            https://der-felix.github.io/lotse/apt/lotse-archive-keyring.asc

    (`sudo apt install curl gpg` first if they are missing.) Show its
    fingerprint and compare it with the one in the release notes on GitHub:

        gpg --show-keys /etc/apt/keyrings/lotse-archive-keyring.asc

2. Add the source, with `Signed-By` naming that key, as the file
   `/etc/apt/sources.list.d/lotse.sources`:

        printf '%s\n' 'Types: deb' \
            'URIs: https://der-felix.github.io/lotse/apt' \
            'Suites: trixie' 'Components: main' 'Architectures: amd64' \
            'Signed-By: /etc/apt/keyrings/lotse-archive-keyring.asc' |
            sudo tee /etc/apt/sources.list.d/lotse.sources

    Or as one line in `/etc/apt/sources.list.d/lotse.list`:

        deb [arch=amd64 signed-by=/etc/apt/keyrings/lotse-archive-keyring.asc] https://der-felix.github.io/lotse/apt trixie main

3. Install:

        sudo apt update
        sudo apt install lotse

Updates then come with the other updates of the system.

## A single package from GitHub

Every [release on GitHub](https://github.com/Der-Felix/lotse/releases) has
the package `lotse_VERSION-1_amd64.deb`, its debug symbols
(`lotse-dbgsym_VERSION-1_amd64.deb`), `SHA256SUMS` and its signature
`SHA256SUMS.asc`, made with the key of the repository. Download the
package, `SHA256SUMS` and `SHA256SUMS.asc` into one folder, fetch the key as
in step 1 above, check and install:

    gpg --dearmor < /etc/apt/keyrings/lotse-archive-keyring.asc > lotse-key.gpg
    gpgv --keyring ./lotse-key.gpg SHA256SUMS.asc SHA256SUMS
    sha256sum -c --ignore-missing SHA256SUMS
    sudo apt install ./lotse_1.5.0-1_amd64.deb

A package installed this way is not updated by apt; use the repository for
that.

## Build from source

Build dependencies (Debian 13):

    sudo apt install rustc cargo meson ninja-build pkgconf gettext \
        libgtk-4-dev libadwaita-1-dev libvte-2.91-gtk4-dev \
        libsecret-1-dev freerdp3-dev libwinpr3-dev libvncserver-dev \
        libgio-2.0-dev-bin desktop-file-utils appstream python3-markdown

Lotse builds with the Rust of Debian 13 (rustc 1.85); rustup is not needed.
To see Lotse's colored symbols, also when run from the tree, GTK needs the
SVG loader of `librsvg2-common` (the package depends on it).

Run it from the tree:

    git clone https://github.com/Der-Felix/lotse.git
    cd lotse
    cargo run

Or build and install with Meson:

    meson setup builddir
    meson compile -C builddir
    sudo meson install -C builddir

The Debian package is built with vendored crates: `scripts/vendor.sh`, then
`dpkg-buildpackage -us -uc -b`.
[PACKAGING.md](https://github.com/Der-Felix/lotse/blob/main/docs/PACKAGING.md)
has the details.

## Removing it

    sudo apt remove lotse

Your sessions and settings stay in `~/.config/lotse/` and
`~/.ssh/lotse_config.d/`, the line that Lotse added to `~/.ssh/config` (after
asking) stays there, and saved passwords stay in the password store of the
desktop. Remove them by hand if you no longer want them; see
[the configuration files](configuration.md).

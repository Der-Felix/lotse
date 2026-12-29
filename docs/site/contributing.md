<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Contributing

## Reporting a bug

Open an [issue on GitHub](https://github.com/Der-Felix/lotse/issues) and
say:

- the version of Lotse (Help, About Lotse) and how it was installed;
- the system and the desktop (for example Debian 13, GNOME on Wayland);
- what you did, what you expected, and what happened instead; a screenshot
  helps for anything you see;
- for a connection, the kind of server (OpenSSH version, Windows version
  for RDP, the VNC or FTP server).

Leave out host names, addresses, user names and anything from your
configuration files that you would not publish; `example.org` and
`192.0.2.1` are fine stand-ins. Never post a password, a private key or the
content of the password store.

A problem that touches security (a password reaching a file or a log, a
server being able to read what it should not) is better reported without
details first; ask in an issue for a private way to send them.

## Building and testing

See [Installation](installation.md#build-from-source) for the build
dependencies. Before a change is sent, these must pass:

    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo build
    cargo test --workspace

The core uses no function of one system, so it must also build for
WebAssembly (needs `libstd-rust-dev-wasm32`):

    cargo check -p lotse-core --target wasm32-unknown-unknown

The tests of the window run under Xvfb against a private sshd on 127.0.0.1
with throwaway keys; they never touch `~/.ssh` or connect to another host:

    scripts/smoke-test.sh
    scripts/ui-test.sh

They need `xvfb`, `dbus`, `openssh-server`, `openssh-sftp-server`,
`procps` and `breeze-icon-theme` (the symbols are checked with Adwaita,
Breeze and without any icon theme). Some also need `python3-pyftpdlib`,
`socat`, `tigervnc-standalone-server`, `tigervnc-tools`, `iputils-ping`,
`gnome-keyring`, for the RDP test servers `winpr3-utils`,
`freerdp3-shadow-x11`, `x11-xserver-utils` and `xdotool`, and the locale
`de_DE.UTF-8`. Two measure the layout in pixels and need a font as on a
desktop (`fonts-noto-core`): with DejaVu alone the session dialog is wider.
Without a graphics card, set `GSK_RENDERER=cairo`, or the test with 50 000
files exceeds its limit while GTK draws with OpenGL in software. Each test
may open 1024 files, as a
program of a desktop session. Each test gets a folder of its own in `/tmp`
(`/tmp/lotse-ui.*`) as `TMPDIR`; the script removes it when the test
passed, and everything else when it ends, also after Ctrl+C. After a
failure only the folder of the failed test stays, with its HOME and its
output, and the message names it.

The unit tests (`cargo test`) do the same with their folders,
`/tmp/lotse-unit-PID-N-NAME` (`lotse_core::testdir::TestDir`): a test
that passes removes its folder; one that fails keeps it, with a file
`KEPT` in it, and names it in its output. Folders that a run broken off
left behind (Ctrl+C) are removed by the next run: those of this user
whose process is gone and that have no `KEPT`. A new unit test that needs
a folder takes a `TestDir`.

The pictures of these pages are taken the same way, with example names:
`scripts/screenshots.sh guides` writes those of the guides and the
drawings of the tunnels into `docs/site/pictures/`. A change of the program
that one of them shows takes them again. The names in bold in the guides
must be texts of the program; a unit test checks them against
`po/lotse.pot`.

## Rules for changes

- Code, comments, commit messages and the texts of the interface are in
  English; texts of the interface go through gettext.
- Only crates that build with the Rust of Debian 13 (1.85), preferably ones
  that Debian packages. A new dependency is named and argued for in the
  pull request.
- The main thread of GTK never waits for the network or the disk.
- Secrets only in the password store of the system, never in a file, a log
  or a command line.
- `~/.ssh/config` is not changed, apart from the one Include line after a
  question ("Only in Lotse" declines it: then every ssh of Lotse gets
  `-F ~/.config/lotse/ssh_config`) and the edit or delete of a simple host block that the user does
  in the session dialog (only the changed options, after a question, with a
  copy first).
- Every change on a server asks first.
- Small commits; say in the pull request what you could not test.

[DECISIONS.md](https://github.com/Der-Felix/lotse/blob/main/DECISIONS.md)
explains why things are as they are,
[ARCHITECTURE.md](https://github.com/Der-Felix/lotse/blob/main/docs/ARCHITECTURE.md)
how the program is built.

## Translations

The interface is English with a German translation (`po/de.po`).
`po/update-po.sh` refreshes `po/lotse.pot` and all translations. A new
language is a new `po/LANG.po` and a line in `po/LINGUAS`. `cargo run` finds
no installed catalog; set `LOTSE_LOCALEDIR` to a directory with compiled
catalogs to see a translation.

## License

Lotse is free software under the GNU General Public License, version 3 or
later, `GPL-3.0-or-later`
([LICENSE](https://github.com/Der-Felix/lotse/blob/main/LICENSE)).
Contributions are accepted under the same license.

Every file of Lotse names its license in its first lines, as a comment:
`SPDX-License-Identifier: GPL-3.0-or-later`. Files that cannot carry a
comment (pictures, test data) are named in
[REUSE.toml](https://github.com/Der-Felix/lotse/blob/main/REUSE.toml)
instead. `scripts/check-public.sh` stops on a file that has neither.

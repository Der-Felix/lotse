<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Roadmap

What is planned for Lotse, roughly in order. There are no dates, and the
order may change: fixes for open issues come first, and no version is
released while an issue it could fix is open. Wishes are welcome as
[issues](https://github.com/Der-Felix/lotse/issues).

What Lotse has today, compared with MobaXterm, is in
[docs/FEATURES.md](docs/FEATURES.md); what it does not do yet, in
[the known limits](docs/site/limits.md).

## Next: 1.8, a preferences window

The settings move from the menus into one window in the middle, with a
tab for each area, opened with the Settings button and Ctrl+Comma. The
details may still change.

- **General**: what the window does at the start, and the note of what is
  new after an update (it can be turned off).
- **Appearance**: presets that set the look in one step, and each setting
  on its own as well: light or dark, accent colour, text size, size of the
  toolbar, sidebar and quick connect.
- **Terminal**: more colour schemes (such as Dracula, Nord, Gruvbox,
  One Dark, Tango), own schemes as TOML files in `~/.config/lotse/themes/`,
  the font, the notices of the terminal.
- **SSH**: the settings that `settings.toml` has for SSH today, such as
  whether Lotse may edit hosts in `~/.ssh/config`.
- **Keyboard shortcuts**: changed in the window, not only in
  `settings.toml`.

Everything stays in `settings.toml`, as plain text.

Also planned for 1.8: a split view inside a single tab, with up to four
panes, in place of a second tab shown beside the first ([GitHub issue
42](https://github.com/Der-Felix/lotse/issues/42)).

## Later

Worth having and possible within the rules of the project; not scheduled.

- **Mosh** as a kind of session: a terminal tab that runs the system
  `mosh`, as SSH tabs run `ssh`.
- **VNC over TLS**; today VNC is unencrypted unless it goes through an SSH
  gateway.
- **An HTTP or SOCKS proxy for SSH sessions** in the session dialog; today
  only a `ProxyCommand` written by hand.
- **Syntax highlighting** of the terminal output.
- **Macros**: recorded keystrokes, played back in one or several tabs.
- **More translations**; German is there, others through `po/`.

## Platforms and distribution

- **Windows**: out of preview after tests on Windows 10 and 11 (so far
  Windows Server 2025 only), and in the Microsoft Store (MSIX) besides the
  setup and the zip on GitHub.
- **macOS**: a port as described in [docs/PORTING.md](docs/PORTING.md),
  then a `.dmg` on GitHub and the App Store.
- **Debian**: an ITP and the way into Debian main
  ([docs/PACKAGING.md](docs/PACKAGING.md)); until then the APT repository
  on GitHub.

## Still to be checked

Built, but not yet tried where it matters:

- GPU decoding of RDP on real hardware.
- A Windows RDP server beyond its certificate question: keyboard,
  clipboard, pictures, redirection.
- A full window test in a GNOME and a KDE Plasma session on Wayland.

## Not planned

Features that the rules of the project exclude (an X server, XDMCP, rlogin,
a plugin system, a portable edition and others) are listed with their
reasons in [docs/FEATURES.md](docs/FEATURES.md).

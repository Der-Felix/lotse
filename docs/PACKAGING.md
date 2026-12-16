<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Packaging and delivery

State: 2026-12-01. What was run and what was not is said in each section.

## Package for trixie (vendored crates)

trixie does not have the crates in the versions that Lotse needs (see the table
below), so the package carries them in `vendor/`. That directory is not in git.

    scripts/vendor.sh              # once per checkout and after each Cargo.lock change; needs network
    dpkg-buildpackage -us -uc -b   # results land in the parent directory
    lintian ../lotse_*.changes

- `scripts/vendor.sh` runs `cargo vendor --locked --versioned-dirs` and then
  `scripts/vendor-finish.py`, which regenerates `debian/copyright`. Commit that file.
  `debian/rules` refuses to build if `vendor/.Cargo.lock` differs from `Cargo.lock`.
- The build is offline: `debian/rules` writes a cargo configuration into
  `debian/cargo_home` that replaces crates.io by `vendor/`.
- Build dependencies are in `debian/control`; in addition `dpkg-dev`, `fakeroot`,
  `python3` (vendoring) and `lintian`.
- `DEB_BUILD_OPTIONS=nocheck` skips the tests, `parallel=N` limits cargo.

### Library dependencies

The release build uses thin LTO (`CARGO_PROFILE_RELEASE_LTO=thin` in `debian/rules`).
The reason is not speed. The gtk-rs crates link libgdk_pixbuf-2.0 and libcairo-gobject,
and Lotse calls nothing in them. `-Wl,--as-needed` does not help (rustc passes it
anyway): the linker decides whether a library is needed before it drops unused
sections, and the unused wrapper functions still refer to those libraries at that
point. With LTO they are gone before the linker runs, so the two `NEEDED` entries and
with them the dependencies on libgdk-pixbuf-2.0-0 and libcairo-gobject2 disappear.
Both were measured on 2026-12-01; the build took the same time with and without it.

## arm64

Nothing here was run: there is no arm64 machine and no qemu-user on the development
host. The package is `Architecture: any` and has no code that is specific to amd64.

1. Native, on an arm64 machine with trixie: exactly the steps above. This is the
   way to prefer. `vendor/` can be copied from another machine; it has no
   architecture.
2. Emulated, on amd64: a trixie arm64 chroot run through qemu-user, for example with
   sbuild (`sbuild --arch=arm64 -d trixie`, chroot made with mmdebstrap). Needs the
   packages `qemu-user-static` (or `qemu-user` and `qemu-user-binfmt`), `sbuild` and
   `mmdebstrap`; the first is not installed here. sbuild builds from a source
   package, and `debian/source/format` is `3.0 (quilt)`: that needs an orig tarball
   which contains `vendor/`, and how that tarball is made is not settled yet
   (simplest for a first try: run `dpkg-buildpackage -us -uc -b` by hand inside the
   arm64 chroot on a copy of the tree). rustc under emulation is slow; expect a
   multiple of the native build time. The UI tests are not part of the package build,
   the unit tests are and run emulated.
3. Cross build (`dpkg-buildpackage -a arm64`): not supported at present. What stands
   against it:
   - `meson.build` calls `cargo build` without `--target` and copies the binary
     from `cargo/release/`. A cross build needs `--target aarch64-unknown-linux-gnu`,
     reads from `cargo/aarch64-unknown-linux-gnu/release/`, and needs the linker set
     (`CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc`).
   - `debian/rules` puts the hardening flags into `RUSTFLAGS`. Without `--target`
     they also apply to build scripts, with it only to the target; that part would
     become simpler, but has to be checked.
   - `build.rs` compiles the C shim itself and stops in a cross build unless `CC`,
     `AR` and `PKG_CONFIG` are set (on purpose, so that no object for the wrong
     architecture is made). They would have to be `aarch64-linux-gnu-gcc`,
     `aarch64-linux-gnu-ar` and `aarch64-linux-gnu-pkg-config`.
   - The gtk-rs `-sys` crates find their libraries through the `system-deps` and
     `pkg-config` crates, which refuse to cross-compile unless they are given the
     pkg-config of the target (or `PKG_CONFIG_ALLOW_CROSS=1` and the right
     `PKG_CONFIG_LIBDIR`).
   - All `-dev` build dependencies have to be installed as `:arm64` next to
     `crossbuild-essential-arm64` and `libstd-rust-dev:arm64`. Whether the whole
     GTK, FreeRDP and VTE set is co-installable with the amd64 one was not checked.
   - `cargo test` in `override_dh_auto_test` cannot run arm64 binaries; a cross
     build needs `nocheck`.

`scripts/apt-repo.sh` already declares `Architectures: amd64 arm64` for a new
repository.

## Building against system crates in forky/sid

Checked on 2026-12-01 with `cargo tree --depth 1`, `apt-cache policy` on the trixie
development host, and `rmadison` for testing (forky) and unstable (sid). Only the
direct dependencies were checked.

| Crate | Cargo.toml | Cargo.lock | trixie | forky | sid | Fits in sid |
|---|---|---|---|---|---|---|
| gtk4 | 0.10, `v4_18` | 0.10.3 | 0.9.6-2 | 0.11.5-1 | 0.11.5-1 | no |
| libadwaita | 0.8, `v1_7` | 0.8.1 | 0.7.2-1 | 0.9.2-3 | 0.9.2-3 | no |
| vte4 | 0.9, `v0_78` | 0.9.0 | not packaged | 0.10.0-1 | 0.10.0-1 | no |
| russh-sftp | 4.0.0 | 4.0.0 | not packaged | 2.1.1-1 | 2.1.1-1 | no |
| tokio | 1.43 | 1.54.1 | 1.43.1-1 | 1.54.1-1 | 1.54.1-1 | yes |
| libc | 0.2 | 0.2.191 | 0.2.169-1 | 0.2.186-1 | 0.2.186-1 | yes, with another lock |
| toml | 1.1 | 1.2.3 | 0.8.19-1 | 1.1.6-1 | 1.2.1-1 | yes, with another lock |

rustc is 1.85.1 in trixie and 1.99.1 in forky and sid.

What stands against it:

1. gtk4, libadwaita and vte4: Debian has moved one minor version past the ones in
   `Cargo.toml` (0.x minors are incompatible for cargo). Lotse would have to move to
   gtk4 0.11, libadwaita 0.9 and vte4 0.10. docs/PORTING.md notes that gtk4 0.11.5
   needs rustc 1.92 (not checked again today), so that source no longer builds on
   trixie with rustc 1.85. One `Cargo.toml` cannot serve both: either a branch or a
   Debian patch for forky/sid, or trixie stops being a target for new versions.
2. russh-sftp: Debian has 2.1.1, Lotse uses 4.0.0 with the feature `raw-string`.
   Either Debian's package is updated (a request to the Rust team), or Lotse is
   ported back to the 2.x interface; whether 2.1.1 can do what Lotse needs
   (`raw-string`, no default features) was not checked.
3. `Cargo.lock` cannot be used as it is: a build against system crates takes the
   versions of the archive (libc 0.2.186 instead of 0.2.191, toml 1.2.1 instead of 1.2.3 and so on) and is done
   without the lock file. The transitive crates (110 packages in `Cargo.lock`,
   among them target-only ones such as windows-sys) were not compared one by one.
4. Feature packages: Debian ships crate features as separate `librust-*+feature-dev`
   packages. That `v4_18`, `v1_7` and `v0_78` exist as such was not checked.
5. `debian/rules` and `debian/control` would need a second variant: build
   dependencies on `librust-*-dev`, cargo pointed at `/usr/share/cargo/registry`
   (dh-cargo or dh-rust), no `vendor/`, no vendor paragraphs in `debian/copyright`,
   and `Static-Built-Using` computed from the crates. The workspace with the member
   `core` needs a tool that can handle workspaces (see docs/PORTING.md on dh-rust).

To check before starting: `rmadison -s unstable librust-<crate>-dev` for every name in
`Cargo.lock`, the feature packages named in 4, and the minimum rustc of the gtk-rs
versions in sid.

## Release

A release is made by the workflow `.gitea/workflows/release.yml` when a tag
`v*` is pushed to the private Gitea, or by hand with `scripts/release.sh`;
both do the same. docs/RELEASING.md has the steps, the secrets and the
signing key. In short:

    scripts/release.sh -u - WORK_DIR          # dry run, signs and publishes nothing
    scripts/release.sh KEY_FPR WORK_DIR       # signed, stops before publishing
    scripts/release.sh -P KEY_FPR WORK_DIR    # signed and published on GitHub

It builds the package from the commit of the tag, runs lintian and the
tests, checks the APT repository published on gh-pages
(`scripts/check-pool.py`), adds the package to it and signs it
(`scripts/apt-repo.sh`), builds the site (`scripts/build-site.py`) and
prepares the GitHub Release: the .deb, the -dbgsym package, `SHA256SUMS`
and `SHA256SUMS.asc`. To check a download:

    gpg --dearmor < lotse-archive-keyring.asc > lotse-key.gpg
    gpgv --keyring ./lotse-key.gpg SHA256SUMS.asc SHA256SUMS
    sha256sum -c --ignore-missing SHA256SUMS

The signing key is the maintainer's. No script creates a key, and no private
key belongs in the repository; the public key is
`packaging/lotse-archive-keyring.asc`, and every signing step stops if the
secret key at hand is not that key.

## APT repository

    scripts/apt-repo.sh [-c trixie] [-u] REPO_DIR KEY_FILE KEY_FPR [DEB...]

The repository is made with apt-ftparchive (apt-utils) and holds no state
of its own: `dists/trixie/` is made anew each time from every package in
`pool/`, so the packages of earlier releases stay as long as they stay in
the pool, and a package that is there already is never replaced. Release
lists SHA256 only; InRelease and Release.gpg are signed with the key of
KEY_FILE and checked with it alone (`scripts/check-pool.py`). REPO_DIR also
gets `lotse-archive-keyring.asc` and `lotse.sources`:

    Types: deb
    URIs: https://der-felix.github.io/lotse/apt
    Suites: trixie
    Components: main
    Architectures: amd64
    Signed-By: /etc/apt/keyrings/lotse-archive-keyring.asc

On GitHub Pages the repository is below `/apt/`, next to the site.
`scripts/check-pool-test.py` builds a repository from two test packages
with `-u`, lets apt read it (as a simulation, without root), and checks that
changes are found, a swapped package first.

## Documentation site

The site on GitHub Pages (https://der-felix.github.io/lotse/) is built from
the Markdown pages in `docs/site/` (their order in `docs/site/pages.txt`;
the page of the configuration files is `docs/FORMATS.md`):

    scripts/build-site.py OUT_DIR

Build tool: `python3-markdown` of Debian trixie (3.7), nothing else. Since
1.4.0 it is a build dependency (`debian/control`): the meson target `html`
builds the same pages into `/usr/share/doc/lotse/html` of the package
(without the `.nojekyll` of GitHub Pages), which Lotse opens with F1 and the
"?" of its dialogs; without them it opens the website. The script
stops on raw HTML in a page, on a link to a page, heading or file that does
not exist, and on a picture that is not a file of the repository. The site
loads no fonts, scripts or files from other servers.

## Windows

Lotse for Windows is built with Rust 1.85.1 for `x86_64-pc-windows-gnu` and
the GTK stack of MSYS2 UCRT64 (the packages of the Windows job in the CI).
`lotse.exe` is a program of the Windows subsystem (no console window); the
small console program `lotse-line.exe` (`line/`, Windows only) runs telnet
and serial sessions in their terminal and must lie next to it (DECISIONS
341).

    scripts\windows-bundle.ps1 [-Out DIR] [-Docs DIR] [-Installer]

builds the release and lays out `lotse-VERSION-windows-x86_64\` with `bin\`
(both programs and every DLL of MSYS2 that they and the image loaders load,
as `ldd` lists them, and `gdbus.exe`, the session bus through which a
second start reaches the first), `lib\gdk-pixbuf-2.0\` (the image
loaders), `lib\ossl-modules\` (the providers of OpenSSL; NTLM needs MD4 of
the legacy one), `share\`
(the settings schemas of GTK, the Adwaita icons, the translations of Lotse,
GTK, libadwaita and GLib, the licenses of the MSYS2 packages and a list of
their versions in `share\doc\lotse\third-party.txt`) and makes a zip of it:
the download for GitHub. `-Docs` takes the pages that `scripts/build-site.py`
built; without them F1 opens the website. Windows has its own OpenSSH
(`ssh.exe`, an optional feature that Windows 10 1803 and later install by
default); the bundle has none. `lotse.exe` carries the icon of Lotse and its
version: `build.rs` draws the icon from the application symbol with
`rsvg-convert` and links it in with `windres`, both of MSYS2.

`-Installer` also makes `lotse-VERSION-windows-x86_64-setup.exe` from the
same folder with NSIS (`makensis` of the MSYS2 package
`mingw-w64-ucrt-x86_64-nsis`; the script is `packaging\windows\lotse.nsi`).
The setup installs for the user who runs it, without administrator rights,
into `%LOCALAPPDATA%\Programs\Lotse`, with an entry in the Start menu and
under the installed apps. Its uninstaller removes the files that the setup
put there, by a list made from the bundle, and the folders that are empty
after that; never a folder with all in it, and not the settings. A setup of
a later version first runs the uninstaller of the earlier one, so that no
file of it stays behind. The bundle names the commit it was built from in
`share\doc\lotse\source.txt`, which `scripts/release.sh -W` checks.

`-Msix -IdentityName NAME -Publisher CN=... -PublisherName NAME` also lays
out and packs an MSIX for the Microsoft Store with `makeappx` of the Windows
SDK, from `packaging\windows\AppxManifest.xml.in`, unsigned (the Store
signs). The identity comes from Partner Center. The manifest turns off the
redirection of writes to `%APPDATA%` (`unvirtualizedResources`, a restricted
capability that the Store asks a reason for), so that the settings are the
same as with the zip.

Not yet: a signature for code (Authenticode) on the programs and the
setup, so SmartScreen warns before their first start.

## CI

`.github/workflows/ci.yml`: Linux in a `debian:trixie` container with the rustc of
Debian (fmt, clippy, build, tests, UI tests, wasm32 check of the core, vendoring,
package build, lintian), macOS with rustup pinned to 1.85 and only
`cargo check` and `cargo test` for `lotse-core`, Windows with rustup pinned to
1.85.1 and MSYS2 UCRT64 (fmt, clippy, build and tests of the whole workspace).
It has not run yet: the work happens in a private Gitea, and the public
repository on GitHub is new. Unknown in particular: whether the UI tests pass
in a container (Xvfb, gnome-keyring, sshd as an ordinary user), and whether
the core builds and passes its tests on macOS. The Windows job is marked
`continue-on-error` until it has passed once.

## Open questions for the maintainer

1. `Maintainer:` in `debian/control` and `debian/changelog`, the authors in
   `Cargo.toml` and the update contact in the metainfo carry the public name
   "Felix Möschen" and an address that receives mail (DECISIONS 413; until
   2026-12-16 the GitHub noreply address, which receives none). The address
   is set in one place, `packaging/identity`, and written into those files
   by `scripts/apply-identity.sh`; `scripts/check-public.sh -r` refuses the
   placeholder `NOREPLY-ID` of the first releases.
2. Homepage, source, bug tracker and VCS: https://github.com/Der-Felix/lotse.
   No screenshots in the metainfo yet.
3. ITP: the first entry of `debian/changelog` (0.1.0-1) should close the ITP
   bug (`Closes: #NNNNNN`) once it is filed (milestone 3). lintian warned
   `initial-upload-closes-no-bugs` for 0.1.0-1; since 1.0.0-1 sits on top it
   no longer does, but the upload to Debian would still be the first one, so
   the changelog will have to be collapsed into one entry with the Closes.
4. Signing key: the maintainer makes it and puts its public part into
   `packaging/lotse-archive-keyring.asc` (docs/RELEASING.md). The repository
   is published at https://der-felix.github.io/lotse/apt.
5. forky/sid: which of the ways in "Building against system crates" is wanted.

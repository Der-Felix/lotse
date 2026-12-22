<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Working on the macOS port

State: 2026-12-22. Step 1 builds and runs on a Mac (macOS 27.3, Apple
Silicon); what was tried and what was not is under "Tried on a Mac" below. The
user has not tried it yet, so step 1 is not done. This page is the work order for whoever continues on a Mac. The research behind it is in
[PORTING.md](PORTING.md), the decision is 418 in
[DECISIONS.md](../DECISIONS.md). What is marked (to check) is an expectation,
not a finding.

## Goal

A `.dmg` for Apple Silicon on GitHub, in three steps. After each one the user
tries the result on the Mac. Nothing is published before step 3 is done.

1. **Lotse starts on the Mac**: window, session tree, SSH terminal, SFTP,
   tunnels, passwords in the keychain. RDP and VNC are hidden.
2. **RDP and VNC**: messages between Lotse and the worker, shared memory,
   keyboard, clipboard, full screen.
3. **The package**: app bundle with its libraries, symbol, signature,
   notarization, `.dmg`. Needs an Apple developer account; the user signs in
   and types secrets, nobody else.

The App Store is not a goal of these steps: its sandbox is in the way of
starting the `ssh` of the system and of reading `~/.ssh`, and the GPL is
regarded as hard to combine with its terms.

## Rules

- Work on the branch `macos`. `main` stays ready for a release. No push
  without asking the user.
- Everything in `CLAUDE.md` holds, also on the Mac: no change of the user's
  `~/.ssh`, no secrets in plain text, the main thread never blocks.
- Linux and Windows must not change their behaviour. What macOS shares with
  Linux is moved, not copied, where that keeps the Linux code readable.
- Tests never touch the real home of the user: set `HOME` and the
  configuration to a throwaway folder, as `scripts/ui-test.sh` does.
- Build folders are below `~/.cache/lotse-nightly`, never in `/tmp`.

## Setting up

macOS 15 or newer on Apple Silicon: Homebrew has the packages for nothing
older. The user installs, in the terminal of the Mac:

```sh
brew install rustup pkgconf gtk4 libadwaita vte3 adwaita-icon-theme librsvg gettext freerdp libvncserver
```

`rustup` from Homebrew is not in the `PATH` by itself. Rust is pinned:

```sh
export PATH="$(brew --prefix rustup)/bin:$PATH"
rustup toolchain install 1.85.1 --profile minimal --component clippy --component rustfmt
export RUSTUP_TOOLCHAIN=1.85.1
export CARGO_TARGET_DIR="$HOME/.cache/lotse-nightly/target-macos"
cargo test --locked -p lotse-core
```

If Homebrew's own `rust` is installed as well, its `cargo` comes first without
the first line, and it is not 1.85.

Homebrew's versions are newer than Debian's (on 2026-12-22: GTK 4.24.2,
libadwaita 1.10.0, VTE 0.84.3, FreeRDP 3.35.0). The feature flags in
`Cargo.toml` stay as they are.

## Step 1 in detail

First build and start it:

```sh
cargo build --locked && "$CARGO_TARGET_DIR/debug/lotse"
```

Look at the terminal before anything else. If typing, Escape, resizing or
drawing are bad under GTK's macOS backend, tell the user first; everything else
rests on it.

What is written, and what to check of it:

| Place | What it does | To check on the Mac |
|---|---|---|
| `src/platform/unix/` | terminal (VTE), ssh, signals, telnet and serial, translations: shared with Linux | all of it |
| `macos/paths.rs` | the folders of Linux (`~/.config/lotse` and so on); help and translations from `Lotse.app/Contents/Resources` if there; control sockets in `~/.cache/run/lotse` | a user name longer than about 20 characters makes the path of the sockets too long (103 bytes); connections are not shared then |
| `macos/keyring.rs` | generic passwords in the keychain, named `Lotse FTP host:21` | `LOTSE_TEST_KEYRING=1 cargo test keychain -- --ignored` writes an entry for a host that does not exist and deletes it |
| `macos/process.rs` | SIGHUP ignored through `sh` and `trap` (tried with a real ssh on Linux), parents and arguments of processes, who listens on a port (`lsof`) | its unit tests; a tunnel with a password (askpass finds the login through the parents) |
| the lock in `unix/ssh.rs` | `F_OFD_SETLK`, which the libc crate has for macOS as well | that two running Lotse see each other |
| `macos/viewers.rs`, `src/opened.rs` | files that might run are never given to their program: as text (`open -t`) or in the Finder (`open -R`) | both; that a `.command` file asks |
| `macos/rdp.rs` | a stub: nothing works, the tiles are hidden, a stored RDP or VNC session says that it does not work yet | |
| `build.rs`, `csrc/vnc.c` | libintl is linked; `memset_s` instead of `explicit_bzero` | that the C files compile with clang |
| Shortcuts | Ctrl, as on Linux | GTK does not turn them into Cmd; ask the user which they want before changing any |

`scripts/ui-test.sh` needs Xvfb and does not run on macOS. Its tests of the
window cannot run there in another way either: AppKit wants the main thread,
and the test harness of Rust 1.85 gives each test a thread of its own, also
with `--test-threads=1`. They would need a harness of their own.

### Tried on a Mac

On 2026-12-22 with a throwaway `HOME` and a local `sshd`, in the window unless
said otherwise:

- `cargo fmt --check`, clippy, the build and the unit tests (88 and 270) pass;
  so does the test of the keychain, and those ignored tests that need no
  window (transfers in both directions, SFTP, ssh-keygen, translations).
- Terminal: typing with umlauts and the euro sign, Escape and drawing in vim,
  a larger window, long output.
- A key without and one with a passphrase; a second tab and the SFTP browser
  do not ask again; a local tunnel that asks for the passphrase in a dialog
  and carries data.
- No `ssh` is left after closing the window and after SIGTERM; one that is
  left after `kill -9` goes at the next start.
- The dark and the light scheme, German.

Three faults were found and corrected (decision 420): every terminal ended at
once when Lotse was started with a very high limit of open files; the first
output of a terminal was lost; a free port could be called taken.

Not tried: a login with a password, a real server, a password kept through
the window (FTP), copy and paste, a real German keyboard with its Option key,
scrolling with the trackpad, two running Lotse, files opened from the SFTP
browser, telnet and serial lines, and whether Linux still passes.

Done when, on the Mac:

- `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo build` and the
  unit tests pass, and the same still passes on Linux;
- a session with a password and one with a key open a terminal; a second tab
  and the SFTP browser do not ask again; a transfer in both directions and a
  local tunnel work;
- a password is kept in the keychain and found after a restart;
- after closing Lotse no `ssh` of its own is left;
- the user has tried it: typing with a German keyboard, copy and paste,
  scrolling, dark and light, a Retina display.

Then the steps of the CI job `macos` that build the whole program lose their
`continue-on-error`, and this page and `STATUS.md` say what was tested and what
was not.

## Step 2, known so far

- No `SOCK_SEQPACKET` for local sockets: a stream with a length in front of
  each message and a buffer for partial ones. This can be written and tested on
  Linux.
- No memfd and no seals: `shm_open` and at once `shm_unlink`, sized once by
  the main process; the receiver checks the size. Memory of the worker for the
  clipboard has to be created by the main process.
- No `PR_SET_PDEATHSIG`: `kqueue` with `NOTE_EXIT` on the parent, besides the
  end of the socket.
- `inhibit_system_shortcuts` does nothing in the macOS backend of GTK 4.18.6;
  newer versions were not checked.

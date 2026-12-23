<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Working on the macOS port

State: 2026-12-23. Step 1 builds and runs on a Mac (macOS 27.3, Apple
Silicon); what was tried and what was not is under "Tried on a Mac" below. The
user has not tried it yet, so step 1 is not done. RDP and VNC of step 2 work
against test servers, RDP also with a real Windows server; what is missing is
under "Step 2". This page is the work order for whoever continues on a Mac. The research behind it is in
[PORTING.md](PORTING.md), the decision is 418 in
[DECISIONS.md](../DECISIONS.md). What is marked (to check) is an expectation,
not a finding.

## Goal

A `.dmg` for Apple Silicon on GitHub, in three steps. After each one the user
tries the result on the Mac. Nothing is published before step 3 is done.

1. **Lotse starts on the Mac**: window, session tree, SSH terminal, SFTP,
   tunnels, passwords in the keychain.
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

Then the steps of the CI job `macos` that check the whole program lose their
`continue-on-error`, and this page and `STATUS.md` say what was tested and what
was not.

## Step 2

What is written (decision 421):

| Place | What it does |
|---|---|
| `macos/ipc.rs` | messages with descriptors over a stream socket, each sent whole or not at all |
| `macos/shm.rs` | shared memory without a name, whose size macOS fixes itself |
| `macos/rdp.rs` | the worker; it ends with Lotse through a kqueue, writes no core dump and refuses debuggers |
| `macos/keys.rs` | keycodes, Caps Lock and the layout of the keyboard. Command is the Windows key, Option is Alt, the right Option AltGr |
| `csrc/shim.c` | winpr closes the descriptor of an event on macOS, so it gets a copy |

The tests of the RDP tab need a window and cannot run on macOS. In their
place a test plays the main process against a real server: certificate,
login, image, keys, mouse, a long text of the clipboard, a new size, the end,
and that no descriptors pile up:

```sh
D="$HOME/.cache/lotse-nightly/rdptest"; mkdir -p "$D/home"
cc -std=gnu17 scripts/rdp-test-server.c -o "$D/server" $(pkg-config --cflags --libs freerdp3 freerdp-server3 winpr3)
openssl req -x509 -newkey rsa:2048 -nodes -subj /CN=lotse-test -days 2 -keyout "$D/key.pem" -out "$D/cert.pem"
{ winpr-hash -u lotsetest -p throwaway -f sam; echo; } > "$D/sam"
HOME="$D/home" "$D/server" 3390 "$D/cert.pem" "$D/key.pem" "$D/sam" > "$D/server.log" 2>&1 &
cargo build --locked
LOTSE_TEST_WORKER="$CARGO_TARGET_DIR/debug/lotse" LOTSE_TEST_RDP_LOG="$D/server.log" \
    cargo test --locked -p lotse a_session_with_a_real_server -- --ignored
```

On 2026-12-23 this passed, and a worker showed the image of a small VNC
server (libvncserver) after a login with a password, and sent it a key and the
pointer. On the same day the user opened an RDP session to a real Windows
server in the window: NLA, the image at 4556 x 2442 on a Retina display with a
dynamic size, decoded by the CPU; the keys of a German keyboard and connecting
again work.

Not tried: a VNC session in the window, the clipboard of
macOS in both directions, pictures and files in it, full screen, scrolling with the trackpad, sleep and wake.

Known gaps:

- `inhibit_system_shortcuts` does nothing in the macOS backend of GTK 4.18.6;
  newer versions were not checked. Cmd+Tab and the like stay with macOS.
- A program that another thread starts just while a worker is started could
  inherit the socket (macOS has no `SOCK_CLOEXEC`).

## Step 3, begun

`scripts/macos-app.sh [-s] [-m] [-i IDENTITY] [-d DOCS] PROGRAM DIR` makes
`Lotse.app` with the symbol and the translations. `-s` puts the libraries of
Homebrew into it (`scripts/macos-libraries.py`), `-m` makes a `.dmg` as well:

```sh
RUSTFLAGS="--remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$PWD=/lotse" cargo build --locked --release
scripts/macos-app.sh -s -m "$CARGO_TARGET_DIR/release/lotse" "$HOME/.cache/lotse-nightly/package"
```

Without RUSTFLAGS the program names the home folder of who built it in
hundreds of places, and `-s` refuses it. The entries for a debugger name it as
well; the script takes them out.

How the Finder shows the disk image is in `scripts/macos-window.py` (size,
places) and `packaging/macos/background.svg`. The picture is found by the name
of the volume, so it can be missing while another image named Lotse is open.

The symbol is that of the other systems on a light plate, in the shape that
macOS gives all symbols. Started from the Finder Lotse has no `LANG`, and sets
it itself (`macos/locale.rs`), as the Terminal of macOS does. The libraries
have paths of Homebrew built in; `macos/bundle.rs` points them to the bundle:
schemas and symbols, translations, and the legacy provider of OpenSSL, without
which NTLM and so every RDP login fails.

Tried on 2026-12-23 with a sandbox that denies `/opt/homebrew`: the window with
symbols and German texts, a shell in the terminal (which inherits nothing of
the bundle), an RDP session with NLA against the test server, and a start from
the disk image. Not tried: another Mac.

**The oldest macOS.** Homebrew builds its libraries for the macOS of the Mac
that has them. The bundle made on macOS 27.3 needs 27.2; the script finds the
number and writes it into `Info.plist`. For older ones the CI makes the bundle
on macOS 15 (job "macOS (Homebrew, .dmg)"), the oldest that both GitHub and
Homebrew offer, with the documentation in it. The same job runs clippy and the
tests before; newer versions of macOS are only tried by hand. The `.dmg` is
the artifact `lotse-macos` of the run. `scripts/macos-check.sh APP` starts a
bundle with Homebrew denied; the CI does that as well. The first one, of
2026-12-23, needs macOS 15.0 and was tried on macOS 27.3: start, and an RDP
session with NLA.

Missing: the signature with a "Developer ID Application" certificate (`-i`,
not tried), notarization, and the sources of the libraries for a release. With
the hardened runtime, which notarization asks for, try the search in the
terminal: PCRE2 compiles its patterns to machine code, which may need an
entitlement.

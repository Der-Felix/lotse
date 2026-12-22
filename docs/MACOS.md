<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Working on the macOS port

State: 2026-12-22. Nothing of Lotse's user interface has been built or run on
macOS yet; only `lotse-core` is built and tested there, by the CI. This page is
the work order for whoever continues on a Mac. The research behind it is in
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

Homebrew's versions are newer than Debian's (on 2026-12-22: GTK 4.24.2,
libadwaita 1.10.0, VTE 0.84.3, FreeRDP 3.35.0). The feature flags in
`Cargo.toml` stay as they are.

## Step 1 in detail

Start with a small trial before the long work: a window with a VTE terminal
that runs a shell. If typing, Escape, resizing or drawing are bad under GTK's
macOS backend, tell the user first; everything else rests on it.

| Place | Today | For macOS |
|---|---|---|
| `src/platform/mod.rs` | `compile_error!` for other systems | `mod macos`, used as `system` |
| `Cargo.toml` | `vte4` for Linux only | also for macOS; `security-framework` 3.7 for macOS only |
| `build.rs` | libsecret for Linux only | already right; whether `csrc/vnc.c` compiles: see `explicit_bzero` below |
| `platform/linux/terminal.rs` | VTE | expected to be shared as it is (to check) |
| `platform/linux/paths.rs` | XDG, `/proc/self/exe` | configuration stays in `~/.config/lotse`, as documented; `own_program` from `std::env::current_exe`; `runtime` a private folder with a short path, since the path of a socket holds at most 104 bytes |
| `platform/linux/keyring.rs` | libsecret | keychain, generic passwords; wipe the buffers, hosts without regard to ASCII case, nothing longer than `MAX_SHORT` |
| `platform/linux/ssh.rs` | `F_OFD_SETLK`, `SOCK_CLOEXEC`, `SOCK_NONBLOCK`, `env --ignore-signal=HUP` | macOS has none of them for sure: another lock that keeps the old one if changing fails, `fcntl` after `socket`, another way to ignore SIGHUP; ControlMaster is expected to work (to check) |
| `src/askpass.rs` | `/proc/PID/stat` and `cmdline` | `proc_pidinfo` and `sysctl` (`KERN_PROCARGS2`) of libc |
| `src/forwards.rs`, `src/helpers.rs` | `/proc/net/tcp`, `/proc/PID/stat`, `/proc/self/exe` for ssh-keygen; output of `ping` | find what fails and give it a macOS form or leave the check out with a note |
| `platform/linux/signals.rs`, `i18n.rs`, `line.rs` | Unix | expected to be shared (to check); serial devices are `/dev/cu.*` |
| `platform/linux/rdp.rs`, `ipc.rs`, `shm.rs` | memfd, `SOCK_SEQPACKET`, `prctl` | step 2; in step 1 a stub that returns errors, and the window hides RDP and VNC |
| Tests | `/usr/lib/openssh/sftp-server` | `/usr/libexec/sftp-server` |
| Shortcuts | Ctrl | GTK does not turn them into Cmd; ask the user which they want before changing any |

`csrc/vnc.c` wipes the password with `explicit_bzero`, which macOS lacks;
`memset_s` is there instead.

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

Then the CI job `macos` builds the whole program instead of the core only,
and this page and `STATUS.md` say what was tested and what was not.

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

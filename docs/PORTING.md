<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Porting Lotse to macOS and Windows

State: 2026-11-30, research only. Nothing was built or run on macOS or Windows.

Decided on 2026-11-30, after this research: rustup is allowed in the CI for macOS and
Windows, and only there, pinned to Rust 1.85. "No russh" holds for Linux and macOS and
is open for Windows; SFTP is limited to up and download everywhere. A second login for
SFTP on Windows is acceptable in principle. Statements below that CLAUDE.md forbids
rustup, or that list these two points as open, predate that.

Section 11, "Planned crate structure", was added on 2026-12-01. It is a plan with
notes on the code, not research.

The work on macOS and its state are in [MACOS.md](MACOS.md) since 2026-12-22.

## How to read this

Evidence:
- [tested here]: a command that was run on Debian 13, or source text that was
  fetched and read.
- [documented: URL]: a page says so. Most were read through a summarizing tool.
- [in the tree: path]: section 11 only. The source of this project says so.

Not evidence:
- [unverified: search hit, URL]: only a search result snippet. Check it first.
- [CONJECTURE]: inference, not verified.
- [JUDGEMENT]: an estimate.
- [PLAN]: section 11 only. A proposal; nothing of it exists.

Statements without a tag, including the mapping table in section 4 and the main
findings, summarize tagged ones in the sections and are no stronger than those.
"The project" is Lotse. Debian data: trixie index and forky/sid package lists
of 2026-11-30; crate versions from crates.io of that day.

## Checked a second time, independently

- `cargo check` fails with E0463 (no std) for x86_64-pc-windows-gnu,
  x86_64-apple-darwin and aarch64-apple-darwin. [tested here]
- trixie has libstd-rust-dev-wasm32 1.85.1. A check for wasm32-unknown-unknown
  knows neither std::os::unix nor libc's POSIX functions, so it can prove that
  a crate is free of them. It proves nothing about Windows or macOS code.
  [tested here: the package unpacked outside the system. toml passes; of our
  GTK-free files, exactly store, ssh_config, ssh and known fail, at std::os::unix]
- dh-rust 0.0.11, dh-cargo 32 and debcargo 2.7.8 are in trixie. [tested here]
- trixie has librust-gtk4-dev 0.9.6 and librust-toml-dev 0.8.19; Cargo.toml
  needs 0.10 and 1.1. [tested here]

## Main findings
1. Debian 13 has no Rust std for Windows or Apple targets. `cargo check` fails for all three targets, so section 8 has no pure-Debian answer, short of rebuilding Debian's rustc (untried).
2. VTE is packaged with GTK4 for macOS. I found no Windows code in it, so Windows probably needs an own terminal widget [CONJECTURE].
3. Windows OpenSSH has no multiplexing. SSH features that reuse an authenticated master must change there.
4. macOS has no AF_UNIX SOCK_SEQPACKET. In current xnu source, a POSIX shm object can be sized only once.
5. On macOS GTK 4.18.6, `inhibit_system_shortcuts` is a no-op. On Windows it does not hook Alt-Tab or Win.
6. Debian main does not package windows-sys or security-framework in trixie, forky or sid.

## Crate table

"Built" means `cargo check` on x86_64-linux with rustc 1.85.1. It does not compile Windows or macOS code paths.

| Crate | Newest with MSRV <= 1.85 (newest overall) | License | trixie / forky / sid | Built | PTY included |
|---|---|---|---|---|---|
| alacritty_terminal | 0.26.0, MSRV 1.85.0 | Apache-2.0 | 0.25.0-2 / 0.26.0-1 / 0.26.0-1 | yes | yes: Unix and ConPTY modules |
| vt100 | 0.18.1, MSRV 1.85 | MIT | 0.15.2-4 / 0.16.2-1 / 0.16.2-1 | yes | not seen in deps; parser and screen |
| vte (parser; not the widget) | 0.15.0, MSRV 1.62.1 | Apache-2.0 OR MIT | 0.15.0 in all | yes, as a dependency | no |
| portable-pty | 0.9.0, none declared | MIT | none / 0.9.0-1 / 0.9.0-1 | yes | is the PTY layer: `unix.rs`, `win/conpty.rs` |
| termwiz | 0.23.3, none declared | MIT | none / 0.23.3+ds-1 / same | only with psm pinned to 0.1.26 | not checked |
| wezterm-term | 404 on crates.io | - | none | not tested | - |
| avt | 0.18.0, MSRV 1.82 (0.21.0 needs 1.86) | Apache-2.0 | none / 0.18.0 / 0.18.0 | not tested | not checked |
| libghostty-vt | none (0.2.2 needs 1.90) | MIT OR Apache-2.0 | not looked up | not tested | not checked |
| rio-backend | 0.5.32, none declared | MIT | not looked up | not tested | not checked |
| keyring | 3.6.3, MSRV 1.75 (4.2.0 needs 1.88) | MIT OR Apache-2.0 | none / 3.6.3-3 / 3.6.3-3 | yes | - |
| keyring-core | 1.1.0, MSRV 1.85 | same | none in all | yes | - |
| apple-native-keyring-store | 1.0.3, MSRV 1.85 | same | none in all | yes | - |
| windows-native-keyring-store | 0.5.1, MSRV 1.85 (1.1.0 needs 1.88) | same | none in all | yes | - |
| security-framework | 3.7.0, MSRV 1.85 | same | none in all | yes | - |
| windows-sys | 0.61.2, MSRV 1.71 | same | none in all | yes | - |
| windows | 0.62.2, MSRV 1.82 | same | none in all | not tested | - |
| winapi | 0.3.9 in Debian; crates.io not queried | not queried | 0.3.9-1+b3 / none / none | as a dependency only | - |
| libc | 0.2.191, MSRV 1.65 | same | 0.2.169-1 / 0.2.186-1 / 0.2.186-1 | as a dependency | - |
| nix | 0.32.0, MSRV 1.69 | MIT | 0.29.0 / 0.30.1 / 0.30.1 | older versions as dependencies | - |
| rustix | 1.1.6, MSRV 1.65 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0.38.37 / 1.1.6 / 1.1.6 | as a dependency | - |
| interprocess | 2.4.11, MSRV 1.75 (published today) | 0BSD OR Apache-2.0 | 1.2.1 / 2.4.4 / 2.4.8 | yes | - |
| memmap2 | 0.9.12, MSRV 1.65 | MIT OR Apache-2.0 | 0.9.5 / 0.9.12 / 0.9.12 | not tested | - |

- The libghostty-vt-sys 0.2.2 README says it fetches and builds Ghostty through Zig by default. `build.rs` pins a Ghostty commit and handles Windows and Darwin names. Debian forky and sid only showed `zig-wasm-bootstrap` in my filter, so it does not fit CLAUDE.md. [tested here]
- **Feature flags:** CLAUDE.md caps GTK crates at gtk4 v4_18, libadwaita v1_7 and vte4 v0_80. It names no limits for the other crates. Cargo.toml is below the cap with vte4 `v0_78`. [tested here]

## 1. VTE with GTK4
**macOS**
- Homebrew `vte3` is 0.84.1 revision 6, built with `-Dgtk3=true -Dgtk4=true`. Bottles exist for arm64 macOS (golden_gate, tahoe, sequoia) and Linux. No Intel macOS bottle is listed. The formula has no patches, and its test compiles against `vte-2.91-gtk4`. [documented: https://formulae.brew.sh/api/formula/vte3.json] [documented: https://raw.githubusercontent.com/Homebrew/homebrew-core/HEAD/Formula/v/vte3.rb]
- The formula requires a C++23 library with `std::out_ptr`. It uses Homebrew LLVM when clang build version is <= 1699. [documented: same formula]
- MacPorts has 0.82.3 revision 5, default variants +gtk3 +gtk4, and falls back to 0.76.6 on macOS 21 (Darwin) or earlier. It patches F_DUPFD_CLOEXEC. [documented: https://raw.githubusercontent.com/macports/macports-ports/master/gnome/vte/Portfile]
- Upstream `meson.build` (0.85.0 on master) has a Darwin branch and no Windows or Cygwin branch. [documented: https://raw.githubusercontent.com/GNOME/vte/master/meson.build]
- Debian's 0.80.1 source has the same Darwin branch ("See issue #2592"). In `src`, `__APPLE__` occurs only in `missing.cc`, and the systemd dependency is Linux-only. [tested here]
- Relevant options on master: `gtk4` on, `_systemd` on, `sixel` off, `app` on. `_b_symbolic_functions` is on by default but Homebrew turns it off. [documented: https://raw.githubusercontent.com/GNOME/vte/master/meson_options.txt]
- Missing on macOS: systemd scopes. Other missing features are unknown. [CONJECTURE from source]
- Runtime quality under GTK4's macOS backend is unproven. The bottle test is a compile-and-run check of a small C program, not a terminal session. [CONJECTURE]
- Search hits name VTE #2758 (partial rendering, GL queue) and an Escape-key report on macOS. Their state is unknown. [unverified: search hit, https://gitlab.gnome.org/GNOME/vte/-/issues/2758]

**Windows**
- MSYS2 has no `mingw-w64-vte` page under that name (HTTP 404). Other names were not tried. [tested here]
- VTE issue #1236 is an old offer to upstream an internal Windows port. The linked bugzilla 369310 says that port bypassed the PTY and used `vte_terminal_feed()`. I could not read maintainers' replies. [unverified: search hit, https://gitlab.gnome.org/GNOME/vte/-/issues/1236]
- VTE's 0.80.1 PTY code uses `posix_openpt`, `setsid` and `TIOCSCTTY`, and the `src` grep found no `G_OS_WIN32` or `_WIN32`. [tested here]
- VTE on Windows therefore means a fork. [CONJECTURE]

## 2. Terminal on Windows
- ConPTY (`CreatePseudoConsole`) needs Windows 10 1809 or Server 2019. Streams are UTF-8 with VT sequences, and the handles are restricted to synchronous I/O, so reading needs a thread or a relay. [documented: https://learn.microsoft.com/en-us/windows/console/createpseudoconsole]
- A console session still exists behind a pseudoconsole. [documented: https://learn.microsoft.com/en-us/windows/console/pseudoconsoles]
- Passthrough mode, mouse input and sixel are discussed in microsoft/terminal #1173, #1985 and #381. Current state not verified. [unverified: search hit, https://www.github.com/microsoft/terminal/issues/1985]
- alacritty_terminal 0.26 tries to load `conpty.dll`, falls back to the system API, and contains a `tty/windows` module. [tested here: crate source]
- For Windows it resolves to polling, windows-sys 0.59/0.61 and windows-targets. For macOS it resolves to polling, rustix and rustix-openpty. [tested here: `cargo tree --target`]
- portable-pty 0.9 pulls winapi 0.3.9 on Windows. Debian dropped that crate from forky and sid. [tested here]
- I found no maintained GTK4 terminal widget without VTE. iced_term and egui_term are for other toolkits. [unverified: search hit, https://lib.rs/crates/iced_term]. Absence is not proven.
- **Rendering:** an own `gtk::Widget` with `snapshot()`, a Pango layout or glyph cache per row, GskTextNode, and color nodes for backgrounds and cursor. Selection, clipboard, scrollback view, hyperlinks, IME preedit, accessibility, wide characters and font fallback are own work. [CONJECTURE]
- **Best candidate:** alacritty_terminal, because it has emulation, scrollback and PTY on all three systems and is in Debian. Trixie has only 0.25, whose ABI I did not test. vt100 is smaller. [CONJECTURE]
- Keeping VTE on Linux and the own widget on Windows leaves two terminal paths to maintain. [CONJECTURE]

## 3. OpenSSH
**Windows**
- Issue #405 (ControlPath) is open since 2016-11-13, labeled "0 - Backlog". A contributor wrote on 2016-11-16: "ControlMaster is not supported on Windows yet." [documented: https://github.com/PowerShell/Win32-OpenSSH/issues/405]
- PR openssh-portable#863, opened 2026-07-14 and rebased 2026-09-28, adds multiplexing through named pipes. It is open. The author says it was written entirely by Claude and does not expect a merge without proper review. My reading of the page was truncated. [documented: https://github.com/PowerShell/openssh-portable/pull/863]
- On branch `latestw_all`, `no-ops.c` defines stubs for `muxclient`, `muxserver_listen` and other mux functions. `w32_bind`, `w32_listen` and `w32_accept` refuse AF_UNIX with "Unix domain server sockets are not supported". [tested here: https://github.com/PowerShell/openssh-portable/tree/latestw_all/contrib/win32/win32compat]
- I read only the stub signatures, not their bodies. If `muxclient` returns "no master", `ssh -S path -s sftp` opens a new authenticated connection instead of failing. [CONJECTURE]
- Plain `ssh host -s sftp` over stdin/stdout should remain usable as a transport, at the price of a second login. [CONJECTURE]
- **Agent:** AF_UNIX SOCK_STREAM sockets map to `CreateFileW` on a pipe. [tested here] The default pipe is `\\.\pipe\openssh-ssh-agent`. [unverified: search hit, https://github.com/PowerShell/Win32-OpenSSH/issues/1136] The service was disabled by default after a Windows 10 update. [unverified: search hit, https://github.com/PowerShell/Win32-OpenSSH/issues/1133]
- **Askpass:** in `readpass.c`, askpass is allowed if DISPLAY or WAYLAND_DISPLAY is set, or with `SSH_ASKPASS_REQUIRE=force`. `prefer` alone does not enable it. [tested here: branch latestw_all]
- **ProxyJump** has a Windows branch that quotes the executable and lacks the `access()` fallback. [tested here: `ssh.c`] ProxyCommand was not tested.
- **`ssh -G`:** I found nothing about restrictions and did not test it.
- **Config:** `%userprofile%\.ssh\config` and `%programdata%\ssh\ssh_config`. [documented: https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh-server-configuration]
- **Permissions:** Windows code checks ACLs, not mode bits, and ends with "Bad owner or permissions on %s" if the check fails. The comment allows write access for the Administrators group, LOCALSYSTEM and the owner. [tested here: `readconf.c` and `w32-sshfileperm.c`]
- The project's 0600/0700 logic has no direct equivalent; new files would need an explicit ACL. [CONJECTURE]
- **Shipped version:** Microsoft's page gives install states but no versions. It lists Windows 10 1809+ as "not installed, optional feature". [documented: https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh-overview] A Server Insiders thread reports 9.5p1 in-box. [unverified: search hit, https://techcommunity.microsoft.com/discussions/windowsserverinsiders/b26063---questions-on-ssh-optional-feature/4065212] The Windows 10/11 version is undetermined.
- The newest standalone release is 10.4.0.0p1-Preview, 2026-10-20, "non-production ready". [documented: https://api.github.com/repos/PowerShell/Win32-OpenSSH/releases/latest]

**macOS**
- Apple's published source (main) says OpenSSH_10.0p2; newest listed tag OpenSSH-354.120.2. [documented: https://raw.githubusercontent.com/apple-oss-distributions/OpenSSH/main/openssh/version.h]
- A third-party article reports 10.3p1 on macOS 26.6.2, which disagrees with that source. [unverified: search hit, https://www.issoh.co.jp/md/tech/10191] The version must be read at run time.
- Apple's `mux.c` has no `__APPLE__` conditional. [documented: https://raw.githubusercontent.com/apple-oss-distributions/OpenSSH/main/openssh/mux.c] Multiplexing therefore probably works. [CONJECTURE]
- The control path is now `/run/user/...` style in the tests. macOS has no such directory, and socket path length is limited, so a short private directory is needed. [CONJECTURE]

## 4. RDP transport

| Linux piece | macOS | Windows |
|---|---|---|
| memfd + F_SEAL_SHRINK | `shm_open` + immediate `shm_unlink` | `CreateFileMappingW(INVALID_HANDLE_VALUE, ...)`, unnamed |
| SCM_RIGHTS | available | `DuplicateHandle` or inheritance |
| SOCK_SEQPACKET socketpair | not available; stream + length framing | named pipe, message mode |
| PR_SET_PDEATHSIG | kqueue NOTE_EXIT in the worker, plus EOF | job with KILL_ON_JOB_CLOSE |
| PR_SET_DUMPABLE | candidates: PT_DENY_ATTACH, hardened runtime | candidates: process DACL, WER exclusion |
| /proc/self/exe | `std::env::current_exe()` | `std::env::current_exe()` |

**macOS**
- The xnu `uipc_proto.c` lists only SOCK_STREAM and SOCK_DGRAM for the local domain. `uipc_usrreq.c` lists "SEQPACKET, RDM" under TODO. [tested here: protosw read] [documented: https://raw.githubusercontent.com/apple-oss-distributions/xnu/main/bsd/kern/uipc_usrreq.c]
- SOCK_DGRAM is a poor substitute: the default maximum datagram is 2 KiB (`unpdg_sendspace`, "really max datagram size") with 4 KiB receive space. The project's MAX_MESSAGE is 64 KiB. [tested here]
- SOCK_STREAM with a length prefix is the safer choice; ancillary data must then be tied to a frame. [CONJECTURE]
- `pshm_truncate` contains "We only allow one ftruncate() per lifetime of the shm object" and returns EINVAL otherwise. [tested here: https://raw.githubusercontent.com/apple-oss-distributions/xnu/main/bsd/kern/posix_shm.c]
- If the parent creates and sizes the object, a worker holding the fd should not be able to shrink it, so SIGBUS by truncation is ruled out in that code. This is current main, not checked per macOS release, and it is an implementation detail rather than a documented contract. [CONJECTURE]
- shm fds are sendable: `fg_sendable` lists DTYPE_PSXSHM. [tested here: `kern_descrip.c`]
- The kernel rounds the mapping to page size, while `st_size` is the requested length. The receiver must check size itself, because there is no seal to query. [tested here for the first part]
- NOTE_EXIT is in EVFILT_PROC. [documented: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/kqueue.2.html] Races (parent already gone) need a `getppid()` check after registration. [CONJECTURE]
- Mach ports are an alternative for passing memory, with more code. Not researched further.

**Windows**
- A pagefile-backed section has a size fixed at creation, and it is zero-initialized. The docs describe no resize call, so there is no shrink to defend against. They say committed pages of a SEC_RESERVE section "cannot be freed or decommitted". [documented: https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-createfilemappingw] That no undocumented call shrinks it is [CONJECTURE].
- The worker can still corrupt pixel contents; the same is true on Linux without F_SEAL_WRITE. [CONJECTURE]
- Sections are shared by inheritance, `DuplicateHandle` or name. Unnamed plus inheritance or duplication avoids name squatting. [documented: same page for the mechanisms]
- Message mode keeps boundaries, and a short read returns ERROR_MORE_DATA. Microsoft says PIPE_NOWAIT exists for LAN Manager compatibility and advises overlapped I/O. [documented: https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-type-read-and-wait-modes]
- Named pipes need an explicit DACL, a random name and FILE_FLAG_FIRST_PIPE_INSTANCE. [CONJECTURE]
- JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE terminates all processes "when the last handle to the job is closed". The job handle must not be inherited by the worker. [documented: https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information; second sentence conjecture]

**Crates:** windows-sys 0.61.2 for all of this; libc for macOS. interprocess 2.4.11 covers local sockets and pipes but not sections or jobs [CONJECTURE]. Versions and Debian state are in the table.

**GdkMemoryTexture**
- `gdk_memory_texture_new` in 4.18.6 takes a GBytes, refs it and checks its size. I saw no fd or mmap use in `gdkmemorytexture*.c`. [tested here]
- `GdkMemoryTextureBuilder` exists since 4.16 and takes GBytes. [documented: https://docs.gtk.org/gdk4/class.MemoryTextureBuilder.html]
- The GBytes can wrap a mapping on both systems, with a free function that unmaps. The immutability rule (do not write into a buffer GTK still holds) is unchanged. [CONJECTURE]

## 5. Password stores
- Windows CREDENTIALW: blob limit is 5*512 = 2560 bytes. For generic credentials the target name limit is 32767 characters and the user name limit 513. [documented: https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw]
- keyring 3.6.3 stores passwords as UTF-16, so 1280 code units fit. It returns an error above the limit. [tested here: crate source]
- Persistence choices include LOCAL_MACHINE and ENTERPRISE (roaming). LOCAL_MACHINE avoids roaming copies. [documented: same page; recommendation conjecture]
- macOS: I found no documented size limit. A community thread says no hard limit. [unverified: search hit, https://github.com/square/Valet/issues/246; iOS context]
- Unsigned or ad-hoc-signed macOS builds may prompt on each rebuild because keychain ACLs are tied to code identity. [CONJECTURE]
- **Choice:** the project uses libsecret through C. Calling security-framework (macOS) and windows-sys Win32_Security_Credentials (Windows) directly is thinner than keyring. keyring is the only one of these in Debian, and only in forky/sid. [CONJECTURE; versions tested here]

## 6. FreeRDP 3

| Source | Version | Notes |
|---|---|---|
| Homebrew | 3.33.1_1 | bottles arm64 macOS (3 releases) and Linux; no Intel macOS bottle listed; X11 on, SDL3 client |
| MSYS2 | 3.33.1-2 | ucrt64, clang64, clangarm64; three local patches |
| vcpkg | 3.32.2 | client is a feature; SDL, Wayland and Windows client off |
| Debian trixie / forky / sid | 3.15.0+dfsg-2.1+deb13u3 / 3.33.1+dfsg-3 / same | reference |

[documented: https://formulae.brew.sh/api/formula/freerdp.json, https://packages.msys2.org/base/mingw-w64-freerdp, https://raw.githubusercontent.com/microsoft/vcpkg/master/ports/freerdp/vcpkg.json]

- MSYS2 sets WITH_CHANNELS, WITH_CLIENT_CHANNELS and WITH_CLIENT_INTERFACE on. [documented: https://raw.githubusercontent.com/msys2/MINGW-packages/master/mingw-w64-freerdp/PKGBUILD]
- In the 3.15 source, cliprdr and disp default to ON, WITH_CLIENT_COMMON is ON, and neither channel's client CMake file mentions X11 or Apple. [tested here: Debian orig tarball, from which client/Mac and client/Windows are removed]
- So the client library with cliprdr, disp and NLA should be present in all three packages. I did not inspect any built binary. [CONJECTURE]
- MSYS2 and Homebrew are newer than 3.15, so API and behavior differences are possible. The C shim would be compiled against 3.33. [CONJECTURE]
- Homebrew's macOS build links X11 libraries and recommends XQuartz in its caveats. Whether libfreerdp-client itself needs X11 is undetermined. [documented: https://raw.githubusercontent.com/Homebrew/homebrew-core/HEAD/Formula/f/freerdp.rb]
- `WITH_NATIVE_SSPI` is an option in winpr. Which SSPI the Windows packages use, and so how NLA behaves, is undetermined. [tested here: option exists]

## 7. GTK4/libadwaita on both systems

| Source | GTK4 | libadwaita |
|---|---|---|
| This system | 4.18.6 | 1.7.6 |
| Homebrew | 4.24.2 | 1.10.0 (arm64 macOS and Linux bottles) |
| MSYS2 | 4.24.2 | 1.10.0-2 |
| vcpkg | 4.24.2 (not arm64 Windows) | not checked |
| gvsbuild 2026.10.0 (2026-10-26) | 4.24.1 | updated, version not stated |
| Debian forky/sid | 4.24.1 | 1.10.0 |

[documented: https://formulae.brew.sh/api/formula/gtk4.json, https://packages.msys2.org/base/mingw-w64-gtk4, https://raw.githubusercontent.com/microsoft/vcpkg/master/ports/gtk/vcpkg.json, https://api.github.com/repos/wingtk/gvsbuild/releases/latest; Debian tested here]

- **macOS shipping:** GTK's page recommends jhbuild with the gtk-osx modulesets and gtk-mac-bundler, which rewrites install names into the bundle. [documented: https://www.gtk.org/docs/installations/macos] Whether it handles libadwaita is undetermined.
- **Notarization** needs a Developer ID certificate, hardened runtime and a secure timestamp. [unverified: search hit, https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution] Cost not verified.
- **Windows shipping:** GTK's page covers MSYS2 and gvsbuild, `glib-compile-schemas` and an installer generator. It also says source must be provided on request for GNU-licensed parts. [documented: https://www.gtk.org/docs/installations/windows]
- User reports collect DLLs with `ldd` and need gdk-pixbuf loaders, librsvg, and the Adwaita and hicolor icons. [unverified: search hit, https://geopjr.dev/blog/compiling-crystal-gtk4-apps-for-windows]
- Debian can build NSIS installers (`nsis` 3.11-1), MSI (`msitools` 0.106+repack-1) and Authenticode signatures (`osslsigncode` 2.9-2). None is installed. [tested here] MSIX is undetermined.
- The compiled-in LOTSE_LOCALEDIR and data paths are absolute, so relocatable bundles need paths relative to the executable. [CONJECTURE from meson.build]
- **System shortcuts:** macOS 4.18.6 sets no `inhibit_system_shortcuts` in its toplevel interface and inherits the empty default. Windows takes a keyboard seat grab and has "TODO: install a WH_KEYBOARD_LL hook to take alt-tab/win etc." Fullscreen RDP needs native code on both. [tested here] I could not check 4.24.
- **Clipboard, macOS 4.18.6:** `provideDataForType` is implemented, so delayed content exists. From the code I read, the write is async and flagged `done`; that it iterates the main context until then is [CONJECTURE]. A slow remote clipboard would then run in a nested loop. The Windows side runs WM_RENDERFORMAT on a clipboard thread and waits up to 29 s. [documented: https://raw.githubusercontent.com/GNOME/gtk/4.18.6/gdk/win32/gdkclipdrop-win32.c]
- That fits the project's lazy clipboard, but macOS deadlocks and re-entrancy need a test. [CONJECTURE]
- **IME:** both have GTK input contexts (`gtkimcontextquartz`, `gtkimcontextime`). [tested here: files exist] GTK #6041 reports popovers losing focus to IME windows. [unverified: search hit, https://gitlab.gnome.org/GNOME/gtk/-/issues/6041, state unknown]
- **Menus/shortcuts:** GTK #6559 reports shortcut keys not working on macOS (state unknown). GTK4 does not map shortcuts to native keybindings there, per a 2022 post. [unverified: search hit, https://gaphor.org/2022/12/10/gtk4-macos-keybindings/]
- **HiDPI and window decorations:** no reliable source found. The macOS backend has a `decorated` setter, but how it combines with client-side decorations is untested.

## 8. Checking from Debian 13 without rustup
- `libstd-rust-dev-windows` is not in trixie, forky or sid amd64. It exists as a binary only in bullseye (1.48) and bookworm (1.63). [tested here]
- The 1.85 source still lists it for amd64 and i386, behind build profile `pkg.rustc.windows`. The changelog says "build: make windows libstd build opt-in" (1.85.0~beta.9). [tested here]
- Installed std at that time: x86_64-unknown-linux-gnu only (wasm32 was added later). `cargo check` for x86_64-pc-windows-gnu, x86_64-apple-darwin and aarch64-apple-darwin fails with E0463 "can't find crate for `std`", and no_std fails for Windows on `core`. The compiler knows all three targets; only the libraries are missing. [tested here]
- **Windows options**
  - Rebuild rustc from Debian source with that profile. It needs `gcc-mingw-w64-x86-64-posix` (14.2.0-19+27+b1) and a full rustc build. Not tried; cost undetermined.
  - CI with a toolchain that ships the std. That leaves the Debian-only rule.
  - `RUSTC_BOOTSTRAP=1` with `-Z build-std` and Debian's `rust-src` (1.85.1, available, not installed). This enables nightly features on stable, so it conflicts with "no nightly" in spirit. I did not try it; it needs the user's decision.
- With a Windows std present, `cargo check` needs no linker and no mingw for pure-Rust crates. Build scripts that compile C need a cross compiler. [CONJECTURE, standard behavior]
- `cargo test --no-run` links, so it needs `gcc-mingw-w64-x86-64-posix` plus `mingw-w64` (12.0.0-5). [CONJECTURE on necessity; versions tested here]
- wine 10.0~repack-6 and wine64 are in trixie and not installed. Pure-Rust tests could plausibly run there, but wine is weak evidence for ConPTY, job objects and named-pipe security. [CONJECTURE]
- **Apple:** no Debian std found for either target (the package listing shows only native, wasm32, bpf and "web" variants). Real alternatives are CI on a Mac or a Mac. Cross-linking would also need Apple's SDK, whose license must be checked first. [tested here for the package list; rest conjecture]
- `x86_64-pc-windows-gnu`, `aarch64-apple-darwin` and `x86_64-apple-darwin` are Tier 1 with host tools in 1.85. [documented: https://doc.rust-lang.org/1.85.0/rustc/platform-support.html]
- rustup 1.27.1 is packaged in trixie, but CLAUDE.md forbids it. trixie-backports has rustc 1.97.1. I did not check whether it ships a Windows std. [tested here]

## 9. Standard library 1.85 and target-specific crates
- `std::io::pipe` is unresolved in 1.85.1; the compiler suggests `std::pipe`. It is stable since 1.87. [tested here] [documented: https://blog.rust-lang.org/2025/05/15/Rust-1.87.0/]
- `std::os::windows` covers OwnedHandle, AsRawHandle, `CommandExt::creation_flags` and `OpenOptionsExt`. It has no sections, jobs, named pipes with ACLs, ConPTY or credentials. Those need windows-sys. [CONJECTURE, not compiled]
- Passing handle lists to a child needs `STARTUPINFOEX`. Whether `CommandExt::raw_attribute` is stable in 1.85 is undetermined, so a direct `CreateProcessW` may be needed. [CONJECTURE]
- `UnixStream::pair` covers the macOS stream socket. SCM_RIGHTS, shm, kqueue and `getppid` need libc. [CONJECTURE]
- Target-specific dependencies: `cfg(windows)` windows-sys, `cfg(target_os = "macos")` libc and security-framework, `cfg(unix)` libc. Only libc is in Debian; a crate with the others in the manifest must be patched in Debian or handled as below.
- Code compiled only for Windows gives no coverage on a Debian host, and clippy does not see it either. [CONJECTURE]

## 10. Workspace and Debian packaging
- A two-crate path workspace builds and `cargo install --path app` works on 1.85.1. [tested here]
- `cargo package` for the app fails without a version on the path dependency ("all dependencies must have a version specified when packaging"). [tested here]
- The current meson + `cargo vendor` + `--locked` path needs no registry crate for the core. `scripts/vendor.sh`, `custom_target` paths, `POTFILES.in` and the test call need review after a split. [tested here that these files exist; impact conjecture]
- The Debian GNOME wiki says debcargo does not yet support workspaces and recommends building applications against `librust-*-dev` with `Cargo.lock` removed. [documented: https://wiki.debian.org/Gnome/Rust_Packaging]
- Debian's Rust policy asks library packages to satisfy target-specific dependencies, "including Windows". [documented: https://wiki.debian.org/Teams/RustPackaging/Policy]
- dh-rust is a dh-cargo fork that adds workspace support. [unverified: search hit, https://metadata.ftp-master.debian.org/changelogs/main/d/dh-rust/dh-rust_0.1.0_README.Debian] trixie has 0.0.11 [tested here]; whether that version supports workspaces was not checked.
- Packaging the core as an internal module of one source package avoids separate NEW uploads. windows-sys and security-framework as target-only dependencies are fine with `cargo vendor` in trixie, but are the main obstacle for sid builds against system crates. [CONJECTURE]
- **Existing mismatch, independent of the port:** Cargo.toml uses gtk4 0.10 and libadwaita 0.8. trixie has 0.9.6 and 0.7.2; sid has 0.11.5 and 0.9.2. vte4 0.9 is used; sid has 0.10.0. The stated plan to build forky/sid against system crates does not work with these versions. gtk4 0.11.5 requires rustc 1.92, so it cannot build with 1.85. [tested here]
- toml: the project asks for 1.1, which 1.2.1 in sid and 1.1.6 in forky satisfy; trixie has 0.8.19. [tested here]

## 11. Planned crate structure

Added on 2026-12-01, after the platform code was put behind interfaces (step 11).
Nothing in this section was built or run on macOS or Windows. What exists is
marked [in the tree: path] and was read in the source on that day. Everything
else is [PLAN] and rests on the findings and conjectures of sections 1 to 10.

### 11.1 What exists

- Two crates in one workspace: `lotse-core` (`core/`, no GTK) and `lotse` (the
  program). [in the tree: Cargo.toml]
- `lotse-core` is checked for wasm32-unknown-unknown, so it calls no function
  of one system outside `core/src/files/`. [in the tree: core/src/lib.rs]
- `src/platform/mod.rs` selects `src/platform/linux` by `cfg` and is a
  `compile_error!` on every other system. [in the tree: src/platform/mod.rs]
- `core/src/files/mod.rs` has an implementation for Unix (`unix.rs`), a stub
  for wasm (`none.rs`) and a `compile_error!` for everything else.
  [in the tree: core/src/files/mod.rs] So `lotse-core` should compile on macOS
  [CONJECTURE: never compiled there] and cannot compile on Windows today. The Windows job in
  `.github/workflows/ci.yml` runs `cargo check -p lotse-core` and will stop at
  that line until `files` has a Windows implementation. [CONJECTURE: the CI has
  never run]
- `core/src/files/unix.rs` is used on every Unix but has only run on Linux.
  [in the tree: STATUS.md, step 11b]

The interfaces, as they are [in the tree]:

| Interface | Defined in | Members |
|---|---|---|
| trait `Paths` | core/src/platform.rs | `home`, `config`, `cache`, `runtime`, `locale`, `docs`, `own_program` |
| trait `Passwords`, struct `Account` | core/src/platform.rs | `lookup`, `store` |
| trait `Launcher` | core/src/ssh.rs | `sharing`, `prepare`, `command`, `start_up`, `control_path`, `end`, `shut_down`, `check_command`, `sftp_command`, `tunnel_command` |
| trait `Terminal` | src/terminal.rs | `spawn`, `feed`, `size`, `title`, `directory`, `copy`, `paste`, `grab_focus`, `connect_title_changed`, `connect_directory_changed`, `connect_ended` |
| functions | src/platform/mod.rs | `paths()`, `passwords()`, `ssh()`, `create_terminal()`, `local_shell()`, `bind_translations()`, `watch_end_signals()` |
| types, chosen by `cfg`, no trait | src/platform/rdp.rs | `Handle` (`create`, `write_blob`, `read_blob`, `read_image`, `try_clone`, `map`), `Mapping` (`new`, `as_ptr`, `len`), `Channel` (`pair`, `send`, `receive`, `wait`, `has_input`, `wait_handle`, `watch_readable`, `watch_writable`), `Worker` (`spawn`, `from_child`, `watch`, `exited`, `kill`), `WaitHandle`, `enter_worker()`; shared enums `Interest`, `Ending`, `EnterError`, struct `Received` |
| functions, chosen by `cfg` | core/src/files/mod.rs | `Access`, `open_without_blocking`, `create_new`, `set_access`, `create_private_dir`, `is_private`, `is_replaceable` |

The Linux implementations are in `src/platform/linux/` and, shared with macOS,
`src/platform/unix/`: `paths.rs`,
`keyring.rs` (with `csrc/keyring.c`), `ssh.rs`, `terminal.rs`, `i18n.rs`,
`signals.rs`, `rdp.rs`, `ipc.rs`, `shm.rs`. [in the tree]

### 11.2 What stays shared

[PLAN]

- **`lotse-core`** as it is: parsers, session tree, settings, ssh command
  lines, tunnels, RDP messages, DIB, profiles, certificate store. Only
  `core/src/files/` grows a `windows.rs`.
- **The GTK user interface** in `lotse`: `window.rs`, `sidebar.rs`,
  `tabstrip.rs`, `split.rs`, `suggest.rs`, `new_session.rs`, `sftp_browser.rs`,
  `transfer_panel.rs`, `tunnel_dialog.rs`, `theme.rs`, and `rdp/tab.rs`,
  `rdp/view.rs`, `rdp/dialogs.rs`, `rdp/clipboard.rs`. GTK4 stays the user
  interface on all three systems (CLAUDE.md).
- **SFTP**: `sftp/` and `transfers.rs` on tokio and russh-sftp. They need only
  a command whose input and output speak SFTP, which `Launcher::sftp_command`
  gives.
- **RDP logic**: `rdp/session.rs`, `rdp/worker.rs`, `rdp/remote.rs`,
  `rdp/surface.rs`, `rdp/ffi.rs` and `csrc/shim.c`. They use the transport only
  through `src/platform/rdp.rs`. The shim has one system-specific place,
  `channel_event`, which is an `#error` for `_WIN32` today.
  [in the tree: csrc/shim.c]
- **The rules** that CLAUDE.md keeps for all systems: the main thread never
  blocks on I/O, one worker process per RDP connection, secrets only in the
  password store of the system, certificates by TOFU, configuration in TOML,
  SFTP only up and download.

### 11.3 What `platform/macos` and `platform/windows` have to provide

[PLAN], with the section that it rests on. "As Linux" means that the Linux file
is expected to work unchanged or with small changes; that is a [CONJECTURE]
until it has been compiled there.

| Interface | `platform/macos` | `platform/windows` |
|---|---|---|
| `Paths` | Home, `~/Library/Application Support` or the XDG directories of glib (to decide), cache likewise. `runtime()`: there is no `XDG_RUNTIME_DIR`; a short private directory is needed because of the socket path limit (section 3). `own_program()`: `std::env::current_exe()` (section 4). `locale()` and `docs()`: relative to the bundle (section 7). | Known folders through glib. `runtime()`: `None` as long as connections are not shared. `own_program()`: `std::env::current_exe()`. `locale()` and `docs()`: relative to the executable. |
| `Passwords` | Keychain through security-framework (section 5). Same rules: wipe buffers, ASCII case for hosts, ignore passwords longer than `MAX_SHORT`. | Credential Manager through windows-sys, generic credentials; blob limit 2560 bytes (section 5). |
| `Launcher` | As Linux: OpenSSH with ControlMaster (section 3, multiplexing probably works). The control directory comes from `Paths::runtime`. The lock uses `F_OFD_SETLK`, which is Linux-only: macOS needs another lock that keeps the old one if changing fails, for example `flock` on two files. [CONJECTURE] | **Open.** Windows OpenSSH has no ControlMaster (section 3). `sharing()` returns an error, `prepare` is never called, and `command` ignores the directory; the trait was written for that. [in the tree: core/src/ssh.rs] Then `control_path`, `check_command`, `sftp_command` and `tunnel_command` return `None`, and with the code as it is, the dot shows the process, and SFTP and tunnels are not available. See 11.4. |
| `Terminal`, `create_terminal`, `local_shell` | As Linux: VTE with GTK4 from Homebrew or MacPorts (section 1). Runtime quality is unproven. | An own GTK widget on a terminal emulation crate with ConPTY (section 2; candidate alacritty_terminal). It has to deliver OSC 7 for `directory()` and the title. `local_shell`: `%COMSPEC%` or PowerShell instead of `$SHELL`. The largest single piece of work. |
| `bind_translations` | As Linux if libintl is in the bundle; glib's lookup is used already. [CONJECTURE] | The same with the libintl of the GTK build; no `setlocale(LC_ALL, "")` semantics to rely on. [CONJECTURE] |
| `watch_end_signals` | As Linux (`g_unix_signal_add`). | No Unix signals. Console control events (`SetConsoleCtrlHandler`) and the end of the session (`WM_ENDSESSION`), passed to the main thread. [CONJECTURE] |
| `rdp::Handle`, `Mapping` | `shm_open` with immediate `shm_unlink`, sized once by the main process; no seals, so the receiver checks the size itself (section 4). Memory that the worker creates (clipboard blobs) cannot be checked for seals: the main process should create it. [in the tree: STATUS.md, step 11e] | Unnamed pagefile-backed section (`CreateFileMappingW`), passed by `DuplicateHandle` or inheritance (section 4). |
| `rdp::Channel` | `socketpair(AF_UNIX, SOCK_STREAM)` with a length prefix and an own buffer for partial messages; descriptors with `SCM_RIGHTS`, tied to their frame (section 4). No `SOCK_CLOEXEC` on `socketpair`: descriptors that no other process inherits cannot be made without a race. [in the tree: STATUS.md, step 11e] `watch_*` with `g_unix_fd_add` as on Linux. | A named pipe in message mode with a random name, an explicit DACL and `FILE_FLAG_FIRST_PIPE_INSTANCE`, overlapped I/O (section 4). Handles are sent as numbers in the message after `DuplicateHandle` into the other process. `watch_*` need a GLib source on an event handle. `WaitHandle` is then a `HANDLE`, and `channel_event` in the shim uses it directly. |
| `rdp::Worker`, `enter_worker` | `Worker`: as Linux (pid, GLib child watch, `kill`). `enter_worker`: kqueue `NOTE_EXIT` on the parent plus a `getppid()` check instead of `PR_SET_PDEATHSIG`; the end of the stream stays the second signal. The equivalent of `PR_SET_DUMPABLE` is undetermined (section 4). | `Worker`: a process handle, a job with `KILL_ON_JOB_CLOSE` whose handle the worker does not inherit, `TerminateProcess`. `Ending::Crashed { signal: None }` exists for this. [in the tree: src/platform/rdp.rs] `enter_worker`: take the pipe handle; protection against debuggers and dumps undetermined (section 4). |
| `line_main` (telnet and serial in the terminal, step 26) | As Linux: `stty` exists, telnet needs nothing else; serial devices are `/dev/cu.*`. `O_NOCTTY` and `O_NONBLOCK` exist. [CONJECTURE] | **Done** (`src/platform/windows/line.rs`): serial lines through `SetCommState` on `COMx`, the terminal mode of the console through `SetConsoleMode`. Lotse is a program of the Windows subsystem, which gets no pseudo console, so the terminal starts the console program `lotse-line.exe`, which starts Lotse and lends it its console (DECISIONS 341). |
| Tools of step 28: `askpass_main`, `ping`, `ssh -G`, `ssh-keygen` | As Linux: ssh-keygen honours `SSH_ASKPASS_REQUIRE=force`, `/dev/stdin` exists. The ping of macOS has other options (`-t` for the time) and another summary line ("round-trip min/avg/max/stddev"), so `ping_arguments` and `ping_summary` need a variant. [CONJECTURE] | **Open.** The ssh-keygen of Win32-OpenSSH reads `SSH_ASKPASS` as well, but there is no `/dev/stdin`: the helper would read the handle of its standard input. `ping` of Windows has `-n`, `-w` and a German or English summary depending on the system language. |
| `files` (core) | `unix.rs`, as Linux. | New `windows.rs`: private files and directories by ACL instead of mode bits, `is_private` and `is_replaceable` by owner and ACL (section 3, "Permissions"). Opening without blocking has no direct equivalent; the caller's check for a regular file has to be enough. [CONJECTURE] |

Build: `build.rs` compiles `csrc/keyring.c` and links libsecret for Linux only.
[in the tree: build.rs] The other password stores are reached from Rust, so
there is no C file for them. [PLAN] `vte4` is a dependency for Linux only
[in the tree: Cargo.toml]; macOS needs it as well. [PLAN]

### 11.4 The open question for Windows: ssh without ControlMaster

[DECIDED 2026-12-07] Option 1: OpenSSH only, each part logs in by itself
(DECISIONS 317). OpenSSH for Windows 9.5 accepts `ControlMaster=no` and
`ControlPath=none`. Stage 1 of the port is on the branch windows-port: the
app builds and shows its window; terminal, SFTP, tunnels, RDP and VNC follow
in stages 2 to 4, the Credential Manager and the MSIX package in stage 5.

The question as it stood before:

Without a shared connection, three features have nothing to run on: the SFTP
browser, tunnels added to a running session, and the dot that asks the
connection. The options:

1. **OpenSSH only, second login.** SFTP starts a plain `ssh host -s sftp` and
   logs in again (section 3; accepted in principle on 2026-11-30). That ssh
   needs a way to ask for a password or passphrase, because it has no terminal:
   an askpass program, which on Windows needs `SSH_ASKPASS_REQUIRE=force`
   (section 3). Tunnels can only be given at the start of a session (`-L`,
   `-R`, `-D` on the command line of the tab), not added later. The
   `Launcher` trait would need a second `sftp_command` that takes a `Target`
   instead of a control path.
2. **russh on Windows only.** One connection in the process carries the
   terminal channel, SFTP and forwardings. It needs its own handling of
   `~/.ssh/config`, host keys, agents, jump hosts and key formats, which
   OpenSSH does for Lotse today, and it adds cryptography to the
   dependencies. The terminal would then be fed from a channel, not from a
   PTY.
3. **Wait for upstream.** Multiplexing for Windows OpenSSH is an open pull
   request (section 3). Nothing can be planned on it.

Whether `ssh` on Windows accepts `ControlMaster=no` and `ControlPath=none`,
which `command` passes when nothing is shared, has to be checked there.
[in the tree: STATUS.md, step 11c]

### 11.5 More crates?

[PLAN] and [JUDGEMENT]. Proposed: **no further crates for now.** The port adds
`src/platform/macos/` and `src/platform/windows/` beside
`src/platform/linux/`, and `core/src/files/windows.rs`.

- **No `lotse-platform` crate.** The platform layer is not free of GTK:
  `create_terminal` returns a `gtk::Widget`, the `watch` functions of `Channel`
  return GLib sources, `Worker` is watched by a GLib child watch, and `Paths`
  uses glib on Linux.
  [in the tree: src/platform/linux] A separate crate would depend on gtk4 as
  well and would only move the `cfg` lines. It would also be one more
  workspace member for the Debian tools, which handle workspaces poorly
  (section 10).
- **No `lotse-rdp-worker` crate or binary.** CLAUDE.md fixes the worker as the
  same binary (`lotse --rdp-worker`). Starting "this very program"
  (`Paths::own_program`) is what keeps an update from mixing versions
  (decision 51); a second binary would have to be found, versioned, bundled and
  signed on each system. What a separate binary would gain: a worker that does
  not link GTK. That is worth a measurement first, not a split now.
- **When to reconsider.** If the target-only dependencies (windows-sys,
  security-framework) stand in the way of a Debian build against system crates
  (sections 9 and 10), they can move into small crates of their own
  (`lotse-platform-windows`, `lotse-platform-macos`) that the Debian build
  leaves out. Whether cargo then resolves without them in Debian was not
  tried. [CONJECTURE]

Order of work, each step checkable on Linux first [PLAN]:

1. Move the remaining Unix calls behind the interfaces (11.6).
2. `core/src/files/windows.rs`, so that the Windows CI job can check the core.
3. `platform/macos`: paths, keychain, channel on a stream socket, shm, worker
   supervision. The stream channel with its buffer can be written and tested on
   Linux.
4. Windows, after the decision of 11.4: RDP only first is possible, because RDP
   needs neither the terminal widget nor ssh.

### 11.6 Known gaps in the code

Found by reading the tree on 2026-12-01. [in the tree] for what the code does;
what the other systems need is [CONJECTURE] unless a section above says more.

- **Process reaping relies on SIGCHLD or pidfd.** The worker and a terminal
  process whose tab was closed early are reaped by a GLib child watch
  (`src/platform/linux/rdp.rs`, `Worker::watch`;
  `src/platform/unix/terminal.rs`, `reap`), and VTE reaps the others. The
  helpers on the tokio runtime (`src/io.rs`, `src/sftp/client.rs`) are reaped
  by tokio, which on Linux uses a pidfd or SIGCHLD; the code takes care never
  to drop a running child, so that tokio's own SIGCHLD handling for orphans is
  not needed (decision 103). On macOS both GLib and tokio depend on SIGCHLD
  and have to coexist. Windows has neither: a process is a handle that is
  waited for and closed, `Worker` holds a pid and calls `kill`, and
  `src/platform/unix/ssh.rs` (`wait_all`) kills a process group by a negative
  pid.
- **`is_plain_name` is not enough for Windows file names.** It refuses the
  empty name, `.`, `..`, `/` and NUL (`core/src/remote.rs`). `local_name` for
  systems that are not Unix also refuses names that are not UTF-8 and names
  with a backslash or a colon. Still missing for Windows: reserved device names
  (`CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT1` to `LPT9`, also with an
  extension), names that end in a dot or a space, the characters
  `< > " | ? *` and control characters. Two names of the server that differ
  only in case are one file on Windows and, by default, on macOS; a download
  would write one over the other. `part_name` relies on a leading dot to hide
  the part file and on a limit of 255 bytes.
- **`O_NOFOLLOW` and a directory mode are used outside `src/platform`**
  (decision 125):
  - `src/transfers.rs`, `put`: `custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)`
    when a file of a folder is opened for an upload.
  - `src/sftp_browser.rs`, `drag_folder`: `tokio::fs::DirBuilder` with
    `.mode(0o700)` for the folder of a drag.
- **Found in addition:**
  - `process_group(0)` on `tokio::process::Command`, which exists on Unix only:
    `src/io.rs` (`succeeds`, `answer`) and `src/sftp/client.rs`
    (`Client::connect`).
  - `src/sftp_browser.rs` (`drag_base`) and `src/forwards.rs` ask glib for the
    cache and configuration directories directly instead of
    `platform::paths()`.
  - `core/src/remote.rs` has its own `cfg(unix)` branch (`local_name`), outside
    `core/src/files/`.
  - `src/rdp/session.rs` removes `WLOG_*` from the worker's environment; that
    is portable, but the list of FreeRDP's log settings on Windows was not
    checked.
  - Jump hosts (decision 290, step 47): core writes `-J`; the Linux launcher
    (`src/platform/unix/ssh.rs`, `outliving`) turns it into a ProxyCommand
    with `env --ignore-signal=HUP` (GNU coreutils 8.31 or later), `2>/dev/tty`
    and `SHELL=/bin/sh`. The cause (the proxy dies with the process group of
    the terminal) is Unix and likely the same on macOS, whose `env` has no
    such option; Windows has neither SIGHUP nor /dev/tty. The macOS and
    Windows launchers need their own answer or keep `-J` with the fault.
  - The tests of both crates use Unix functions throughout (symbolic links,
    modes, `/usr/lib/openssh/sftp-server`). The core tests that the macOS and
    Windows CI jobs run will need `cfg` guards.

## Effort and risk

**Summary (no new evidence; partly rests on conjectures above)**
- macOS keeps VTE, probably ssh with multiplexing, and FreeRDP and GTK from packages. What must be rebuilt is the seqpacket channel, shm, parent-death handling, secrets, shortcut inhibition and bundling.
- Windows also needs a terminal widget, a replacement for multiplexing, ACL-based permissions, ConPTY, pipes, jobs and an installer.
- No compile check with Debian packages alone exists for either target, short of rebuilding rustc.

**Judgement** (rough, one developer who knows the code; not calibrated)

| | macOS | Windows |
|---|---|---|
| Platform layer (IPC, shm, worker life cycle) | 2-3 weeks | 3-5 weeks |
| Secrets | days | days |
| Terminal | days to 1 week for testing | 4-8 weeks for a solid widget |
| SSH behavior | about 1 week | 2-4 weeks, with a design decision |
| RDP shortcuts and clipboard | 1-2 weeks | 1-2 weeks |
| Packaging and signing | 2-3 weeks | 2-3 weeks |
| Risk | medium: GTK4/VTE runtime quality, no Debian checks, needs a Mac | high: own terminal, no multiplexing, no Debian checks |

- A sensible first step is a GTK-free core crate with a transport trait, tested on Linux, because it has value even if a port stops. [JUDGEMENT]
- Decisions the user should make: whether Windows SFTP may log in a second time, whether the Debian-only toolchain rule may be relaxed for CI, and whether RDP-only on Windows is acceptable first.

## Could not be determined
- Any runtime behavior on macOS or Windows: VTE under GTK4, IME, HiDPI, decorations, clipboard re-entrancy, `ssh -S` or `-G` on Windows.
- The state of GTK issues 2614, 3923, 5261, 6041, 6559 and 4063, MR 5206, and VTE 1236 and 2758 (HTTP 406).
- The OpenSSH version in each Windows 10/11 and macOS release, and whether in-box Windows versions match the branch I read.
- Whether GTK 4.24 still has the two shortcut gaps.
- The contents of the packaged FreeRDP binaries, including X11 linkage on macOS and SSPI choice on Windows.
- Per-release xnu behavior for shm truncation, and how Windows treats the 'no shrink' assumption beyond the documented API.
- Keychain entry size limits, signing costs, MSIX, and whether gtk-mac-bundler handles libadwaita.
- libghostty-vt's Zig version. Compile status on real Windows or Apple targets of every crate above.
- Whether the rustc 1.97.1 backport or dh-rust changes the picture for Debian.
- macOS menus and the equivalent of PR_SET_DUMPABLE.

Since step 22 the alias of an SSH session is a file name that the user can
change (rename). On Windows the device names (`con`, `nul`, `com1` and so on)
must be refused as aliases.

## Note from step 29 (VNC)

`csrc/vnc.c` wipes the password buffer with `explicit_bzero`, which glibc and
the BSDs have but macOS does not (there: `memset_s`). libvncclient itself is
available on macOS (Homebrew) and Windows (vcpkg); neither was tried.

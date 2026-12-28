<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Architecture

State: 2026-12-15, version 1.9.0. This describes what is in the tree on
Linux; the Windows port (a preview, decisions 317 to 342) is in
docs/PORTING.md and docs/PACKAGING.md, as is macOS. Decisions and
their reasons are in DECISIONS.md, cited here as "decision N". What was tested
is in STATUS.md.

## Processes

    lotse (main process, GTK)
      |-- ssh ...                     one per SSH tab, in the PTY of a VTE terminal
      |     `-- ssh master            goes to the background, one per connection
      |-- ssh -O check|forward|cancel|exit   short helpers on a control socket
      |-- ssh -S socket -s sftp       one per SFTP browser, speaks SFTP on stdio
      |-- lotse --rdp-worker          one per RDP or VNC connection
      |-- lotse --telnet / --serial   one per telnet or serial tab, in a VTE terminal
      |-- ping, ssh -G                short helpers (Tools menu, row menus)
      |-- ssh-keygen                  the key dialog
      |     `-- lotse (LOTSE_ASKPASS) hands the passphrase from a pipe to ssh-keygen
      `-- $SHELL                      one per local tab

**Main process.** The only process with GTK. It owns the window, all
configuration files, the password store and the certificate store. Entry:
`src/main.rs`.

**RDP worker.** The same binary, started with `--rdp-worker` as the first
argument (`src/rdp/mod.rs`, `WORKER_ARG`; entry `src/rdp/worker.rs`). One per
connection, so a crash in FreeRDP or libvncclient ends one tab. A VNC
connection is the same worker, started with the message `ConnectVnc` instead
of `Connect` (`src/rdp/vnc.rs`, C layer `csrc/vnc.c`). The program is
`/proc/self/exe`, so an update of the package while Lotse runs cannot mix
versions (decision 51). The worker has no GTK main loop, reads no configuration
and has no access to the password store. It gets everything in messages.

**ssh processes.** A tab runs the system `ssh` with
`ControlMaster=auto`, `ControlPath="$XDG_RUNTIME_DIR/lotse/%C"` and
`ControlPersist=10` (`core/src/ssh.rs`, `command`). The first ssh to a host
becomes the master and moves to the background; later tabs to the same host
reuse it. Lotse adds no other options (decision 36). Which master a tab uses is
found with `ssh -G` (`src/platform/linux/ssh.rs`, `control_path`) and tracked in
`core/src/masters.rs` and `src/ssh_masters.rs`. Masters are ended with
`ssh -O exit` when no tab runs on them any more (their last tab closes, or
its session ends and the tab stays, decision 315), at the end of the program
and at the next start after a crash (decisions 93 to 96). A lock file in the control
directory, with open file description locks, tells whether another instance is
running; only an instance that is alone ends masters.

**Helpers on the shared connection.** `ssh -O check` (the dot),
`ssh -O forward` and `ssh -O cancel` (tunnels), and `ssh -s sftp` all get
`-F none`, `ControlMaster=no`, `BatchMode=yes` and `ProxyCommand=false`
(`core/src/ssh.rs`, `through`). Such an ssh cannot connect by itself: without
the shared connection it runs `false` and ends (decision 101).

**SFTP.** `russh-sftp` speaks the protocol over the standard input and output
of `ssh -o ControlPath=... -T -s -- lotse sftp` (`core/src/ssh.rs`,
`sftp_command`; `src/sftp/client.rs`). There is no ssh implementation and no
cryptography in Lotse; "no russh" holds.

## Crates

A workspace with two crates (`Cargo.toml`, `default-members` covers both).

| Crate | Path | Content |
|---|---|---|
| `lotse` | `.` (`src/`, `csrc/`, `build.rs`) | The program: GTK user interface, platform layer, SFTP, RDP worker, C shim. |
| `lotse-core` | `core/` | Everything without GTK: parsers, session tree, settings, command lines, RDP messages. |

`lotse-core` depends on `toml` and, on Unix, `libc`. It is checked for
`wasm32-unknown-unknown`, which has neither `std::os::unix` nor POSIX
functions: the check proves that the crate uses no function of one system
that is not behind a `cfg` (`core/src/files/`, and one `cfg(unix)` function in
`core/src/remote.rs`). It proves nothing about Windows or macOS. The tests
of the core use Unix functions and are not covered by that check.

Dependencies of `lotse`: `gtk4` 0.10 (`v4_18`), `libadwaita` 0.8 (`v1_7`),
`vte4` 0.9 (`v0_78`, Linux only), `russh-sftp` 4.0, `tokio`, `libc`. `build.rs`
uses only std; it calls `pkg-config`, `cc` and `ar` to build `csrc/` into a
static library and links FreeRDP 3, libvncclient and libsecret.

### Modules of lotse-core (`core/src/`)

| Module | Purpose |
|---|---|
| `askpass.rs` | Questions of ssh for connections without a terminal: their kind, the text as it may be shown, the request over the socket, the station they are about (decision 295). |
| `chain.rs` | A way through SSH: the stations of ProxyJump in order, parsed and written as ssh takes them (decision 290). |
| `command.rs` | `Command`: argv and title of what runs in a terminal tab. |
| `directory.rs` | Strict parser for the folder a shell claims with OSC 7. |
| `exchange.rs` | The export in its three formats (the TOML file of Lotse, the page of HTML, MobaXterm's file) and reading the file of Lotse back, also from a page (decisions 293, 294). |
| `extras.rs` | What a session says about itself beyond its connection: symbol, terminal look, recording folder, following the terminal folder, server load. |
| `gateway.rs` | The SSH gateway of an RDP or VNC session: what it is and the ssh command of its forwarding. |
| `import.rs` | What an import brings (from MobaXterm or an exported file) and how it is written through `store::save`. |
| `mobaxterm.rs` | Sessions of MobaXterm from `.mxtsessions`, `MobaXterm.ini` or its page of HTML, only what is known for sure; the `.mxtsessions` export and the `mobaxterm:` links (decision 293). |
| `page.rs` | The exported page of HTML: escaping, the list, the file of Lotse in it and finding it again (decision 294). |
| `recent.rs` | The sessions opened last, for the start page (`recent.toml` in the state folder). |
| `server_load.rs` | The load of a server for the status bar: the reading command, parsing of `/proc` and `df`, CPU, memory, network and disk. |
| `document.rs` | Configuration files that stay the user's: single values changed, comments and order kept, errors with file and line. |
| `ftp.rs` | The FTP protocol as text: replies, PASV and EPSV, MLSD and LIST listings; all of it server data. |
| `helpers.rs` | Ping and port check of a session, ssh-keygen arguments. Pure functions. |
| `manage.rs` | Editing, copying, moving and deleting sessions; folders of the tree. |
| `manage/kind.rs` | A session changes between SSH and RDP: what it loses, and the new file before the old one goes. |
| `ports.rs` | The list of ports to check, as typed, and the usual ports with their services. |
| `plain.rs` | Telnet, serial, SFTP, FTP, FTPS and VNC sessions in `sessions.d/`, and their addresses. |
| `ssh_file.rs` | The session files in `~/.ssh/lotse_config.d/`: reading and changing what the dialog shows. |
| `telnet.rs` | The telnet protocol as far as a terminal needs it. |
| `files/` | Private files, opening without blocking, ownership checks. `unix.rs` is the implementation; `none.rs` is a stub for the wasm32 check. |
| `i18n.rs` | `gettext` that the program fills in at startup; the core has no lookup of its own. |
| `masters.rs` | Which tab uses which shared connection, and which may end. Pure state. |
| `pattern.rs` | Patterns of `Host` lines and `Include` paths, with bounded expansion. |
| `platform.rs` | Traits `Paths` and `Passwords`, type `Account`: what the program provides per system. |
| `remote.rs` | Names and texts of a server: `display`, `is_plain_name`, `local_name`, `part_name`, sorting, paths. |
| `sessions.rs` | The session tree from the SSH configuration, RDP profiles and `sessions.toml`. |
| `settings.rs` | `settings.toml`. |
| `themes.rs` | Own color schemes of the terminal, TOML files in `lotse/themes/`: reading them, a copy as a new file (decision 408). |
| `presets.rs` | The looks: color scheme, accent color and terminal colors in one step (decision 406). |
| `ssh.rs` | `Target` parser, the ssh command lines, trait `Launcher`. |
| `ssh_config.rs` | Read-only parser of `~/.ssh/config` for the tree; `read_regular`. |
| `ssh_config_edit.rs` | Editing and deleting simple host blocks of `~/.ssh/config`: finding the block as ssh does, the plan of changed lines, the backup copies and the write (decisions 291, 292). |
| `store.rs` | Writing new sessions; the Include line in `~/.ssh/config` and its backup, or instead Lotse's own `ssh_config` for `ssh -F`. |
| `tunnels.rs` | `Tunnel`, its validation, ssh notation, way and use for people, the port notes and the message of a failed login; `tunnels.toml` (decision 295). |
| `rdp.rs` | The parts of RDP that need neither GTK nor FreeRDP (the modules below). |
| `rdp/dib.rs` | Reading and writing clipboard pictures (CF_DIB), every size checked. |
| `rdp/keymap.rs` | Windows keyboard layout for the local layout name or locale. |
| `rdp/known.rs` | `rdp_known_hosts.toml`: trust on first use; `write_private`. |
| `rdp/pixels.rs` | Size limits of images and blobs. |
| `rdp/profile.rs` | RDP profiles in `rdp.d/`, `rdp://` addresses, clipboard resolution. |
| `rdp/proto.rs` | Messages between main process and worker, with encoders and decoders. |
| `rdp/secret.rs` | `Secret`: a password that is never printed and wiped on drop. |

### Modules of lotse (`src/`)

| Module | Purpose |
|---|---|
| `main.rs` | Entry: worker, telnet or serial line, askpass helper, or application. |
| `window.rs` | Main window: quick connect, tabs, status bar, actions. |
| `toolbar.rs` | Title bar, toolbar (large or compact), its menus, the table of keyboard shortcuts and what keys they may have, the dialogs of "Help". |
| `preferences.rs` | The settings window: pages General, Appearance, Terminal, SSH and Keyboard Shortcuts (decisions 405 and 410). |
| `help.rs` | The documentation in the browser (installed pages, else the website), the "?" of the dialogs, the "i" of settings and the sentence at the top of a dialog. |
| `sidebar.rs` | Session tree widget. |
| `stations.rs` | The ordered list of SSH stations in the session dialog: jump hosts, the gateway of RDP and VNC (decision 290). |
| `rail.rs` | Rail of vertical tabs (Sessions, Tools, Sftp) with the double arrow, a widget that turns its child by a quarter, the list of the tab Tools. |
| `suggest.rs` | Suggestions below the quick connect entry. |
| `tabstrip.rs` | Own tab strip on top of `AdwTabView`; keyboard and drag reordering. |
| `split.rs` | Split view: a tab with up to four panes in nested `GtkPaned`s, which borrow the contents of tabs hidden from the strip. |
| `terminal.rs` | Trait `Terminal`: what the program needs from a terminal widget. |
| `theme.rs` | Stylesheet (`data/style.css`), color scheme, accent color, terminal colors (built in and own). |
| `i18n.rs` | gettext through glib; binds the domain through the platform layer. |
| `io.rs` | The tokio runtime and helpers to run commands with a time limit. |
| `ssh_masters.rs` | The shared connections of this process; start-up and shut-down. |
| `new_session.rs` | "New session" dialog, including the question about `~/.ssh/config`. |
| `tree_actions.rs` | What the menu of the session tree does: questions, and file changes off the main thread. |
| `helpers.rs` | Ping (Tools menu and row menus of the tree), and the SSH key dialog. |
| `ports.rs` | The window "Check Ports": connects to each port and closes it again. |
| `multi_exec.rs` | MultiExec: the band and the dialog; input to the chosen terminals. |
| `terminal_view.rs` | Around a terminal: connect again, search bar, recording note. |
| `terminal_log.rs` | Recording of a terminal into a file, on a thread of its own. |
| `terminal_settings.rs` | The font dialog of the terminals. |
| `icons.rs` | The names of Lotse's own symbols (compiled in from data/icons/lotse); folders and files from the icon theme where it draws them in colors, Lotse's otherwise. |
| `widgets.rs` | Buttons with symbol and text, or a symbol with a tooltip; empty states. |
| `form.rs` | A form of two columns, labels right-aligned before their fields, closing up where fields are hidden (session dialog). |
| `home.rs` | The start page behind the fixed first tab: quick connect, recent sessions as tiles, buttons. |
| `files_view.rs` | The content of an SFTP or FTP tab: two columns, the arrows between them, the transfers below. |
| `import_dialog.rs` | The preview of an import, with a choice for names that are taken. |
| `export_dialog.rs` | Choosing the folders and sessions to export, the format and the hosts of `~/.ssh/config`; the report afterwards. |
| `gateway_link.rs` | The forwarding of an RDP or VNC tab through an SSH gateway, which goes with the tab. |
| `ftp.rs` | FTP and FTPS (AUTH TLS) client for the file browser. |
| `ftp_tab.rs` | A tab with the files of an FTP or FTPS server. |
| `sftp/mod.rs` | SFTP error type. |
| `sftp/client.rs` | Connection to one server: listing, stat, open, limits. |
| `sftp/transfer.rs` | Copying a file with 16 requests in flight. |
| `sftp_browser.rs` | The SFTP browser of one SSH tab; drag and drop. |
| `remote_ops.rs` | Changes of the file browser on the server: delete (never through a link), new file, rename (never over a name that exists), permissions (special bits kept). |
| `opened.rs` | Files opened by double click: private cache folder per tab, opening without running, watching, the write-back question. |
| `transfers.rs` | Plans and runs uploads and downloads of files and folders. |
| `transfer_panel.rs` | Queue, progress, cancel and the overwrite question. |
| `forwards.rs` | Running and saved tunnels of this process, what became of each, the start with Lotse. |
| `carriers.rs` | The shared connection that carries the tunnels of a session without a tab: login with ssh -N, the holder (`ssh -O proxy`), the end with the last tunnel or with Lotse (decision 295). |
| `askpass.rs` | Lotse as SSH_ASKPASS of these logins: the helper, the socket of the user, one question at a time in a dialog. |
| `tunnel_dialog.rs` | The overview behind "Tunneling", and the same list for one session in the tab "Network". |
| `tunnel_editor.rs` | "New Tunnel" and "Edit Tunnel": the kind as tiles, the drawing of the way, the fields, the option of ssh. |
| `rdp/session.rs` | Main process side of one worker: channel, buffers, textures, clipboard requests. |
| `rdp/tab.rs` | Content of an RDP or VNC tab: bar, input, dialogs, clipboard policy, status. |
| `rdp/view.rs` | Widget that draws the remote image and maps coordinates. |
| `rdp/vnc.rs` | Worker side of a VNC connection over `csrc/vnc.c`. |
| `rdp/dialogs.rs` | Certificate and login dialogs. |
| `rdp/clipboard.rs` | The remote clipboard as a lazy local content provider. |
| `rdp/worker.rs` | Worker entry, its channel wrapper, the test pattern. |
| `rdp/remote.rs` | Worker side of a connection: drives FreeRDP through the shim. |
| `rdp/surface.rs` | Worker side of the two shared pixel buffers. |
| `rdp/ffi.rs` | Declarations for `csrc/shim.h`. |
| `platform/` | Everything that depends on the system. See below. |

## The platform layer (`src/platform/`)

The rest of the program uses only what `src/platform/mod.rs` exports. On any
system but Linux the module is a `compile_error!`.

| Export | Kind | Linux implementation |
|---|---|---|
| `paths()` | `&dyn Paths` (`core/src/platform.rs`) | `linux/paths.rs`: XDG directories, `/proc/self/exe`. |
| `passwords()` | `&dyn Passwords` (`core/src/platform.rs`) | `linux/keyring.rs` and `csrc/keyring.c`: libsecret. |
| `ssh()` | `&dyn Launcher` (`core/src/ssh.rs`) | `linux/ssh.rs`: control directory, lock, `ssh -G`, ending masters. |
| `create_terminal()`, `local_shell()` | functions, `Terminal` trait in `src/terminal.rs` | `linux/terminal.rs`: VTE. |
| `bind_translations()` | function | `linux/i18n.rs`: `setlocale`, `bindtextdomain`. |
| `watch_end_signals()` | function | `linux/signals.rs`: SIGINT, SIGTERM, SIGHUP. |
| `rdp::{Handle, Mapping, Channel, Worker, WaitHandle, enter_worker}` | types chosen by `cfg`, no trait | `linux/rdp.rs`, `linux/shm.rs`, `linux/ipc.rs`. |
| `line` | telnet and serial sessions run by Lotse itself in the terminal | `linux/line.rs`. |

`src/platform/rdp.rs` states in its module comment what each RDP type has to
promise on every system. Outside `src/platform/linux/` a few Unix calls remain;
docs/PORTING.md lists them.

## Threads and runtimes

**Rule: the GTK main thread never blocks on I/O.**

- **GTK main thread.** All widgets, all `Rc` state, the RDP channel of the main
  process, `core/src/masters.rs` state and `src/forwards.rs` state. It awaits
  results with `glib::spawn_future_local`.
- **`gio::spawn_blocking`.** Short blocking work on GLib's thread pool: loading
  settings, the session tree and RDP profiles, saving sessions, preparing the
  control directory and `ssh -G`, the certificate store, the password store,
  reading clipboard blobs and encoding PNG (`src/window.rs`, `src/sidebar.rs`,
  `src/new_session.rs`, `src/forwards.rs`, `src/rdp/tab.rs`,
  `src/rdp/session.rs`).
- **tokio runtime** (`src/io.rs`): one multi-thread runtime with two worker
  threads named `lotse-io`, created on first use (decision 103). It serves
  SFTP, transfers, `ssh -O check` and the tunnel commands. `io::run` lets the
  main thread await work on it. Child processes on the runtime are always
  waited for and never dropped while they run, because tokio would otherwise
  install a SIGCHLD handler.
- **Own threads** (`src/ssh_masters.rs`, `thread`): ending masters at start-up,
  on tab close and at shut-down, so that other blocking work cannot hold it up.
  The main thread polls a flag. `src/sftp_browser.rs` uses one thread to clear
  old drag folders.
- **Shut-down.** After the window is gone the application is held for at most
  6 s while masters end (`src/ssh_masters.rs`). After the main loop,
  `transfers::wait_idle` waits up to 2 s for cancelled downloads to remove
  their part files (`src/main.rs`).
- **Worker process.** One thread runs the loop in `src/rdp/remote.rs`. FreeRDP
  starts its own threads; see "The C shim".

## RDP: channel between main process and worker

### Transport

One `socketpair(AF_UNIX, SOCK_SEQPACKET)`, non-blocking and close-on-exec
(`src/platform/linux/ipc.rs`). The worker gets its end as standard input, moves
it to a close-on-exec descriptor, puts `/dev/null` on stdin and checks that it
really is a SOCK_SEQPACKET socket (`src/platform/linux/rdp.rs`,
`take_channel`; decision 50). File descriptors travel with a message as
`SCM_RIGHTS`, at most two per message, and are received with
`MSG_CMSG_CLOEXEC`. A truncated datagram is an error.

### Messages

`core/src/rdp/proto.rs`. One message is one datagram: a type byte followed by
little-endian fields. Every decoder rejects short, long or out-of-range input.
Limits: `MAX_MESSAGE` 64 KiB per datagram, `MAX_TEXT` 32 KiB of text in a
message, `MAX_SHORT` 511 bytes for names, passwords and certificate fields,
`MAX_RECTS` 64, image sides from 64 to 8192 pixels.

`ToWorker` (main process to worker): `Connect`, `StartTest`, `Disconnect`,
`Buffers`, `Release`, `Resize`, `Key`, `MouseMove`, `MouseButton`, `Wheel`,
`Locks`, `CertificateAnswer`, `Credentials`, `NoCredentials`,
`ClipboardOffer`, `ClipboardKinds`, `ClipboardRequest`,
`ClipboardImageRequest`, `ClipboardText`, `ClipboardData`, `ClipboardImage`,
`ClipboardFiles`.

`ToMain` (worker to main process): `Status`, `Error`, `NeedBuffers`, `Frame`,
`Dynamic`, `Decoding`, `Certificate`, `NeedCredentials`, `LogonFailed`,
`ClipboardReady`, `ClipboardOffer`, `ClipboardKinds`, `ClipboardRequest`,
`ClipboardImageRequest`, `ClipboardFilesRequest`, `ClipboardText`,
`ClipboardData`, `ClipboardImage`.

The main process reads the channel at idle priority, 32 messages at a time, so
that a flood cannot starve redraw (`src/rdp/session.rs`, `BATCH`; decision 61).
Buffers that hold a message are wiped, because a message may hold a password.

### Pixel buffers

1. The worker learns the image size and sends `NeedBuffers`.
2. The main process creates two memfds of that size and seals them against
   shrinking, growing and further seals (`src/platform/linux/shm.rs`, `create`).
   It maps both read-only and sends them with `Buffers` and a generation number
   (`src/rdp/session.rs`, `create_buffers`). More than 60 requests per second
   end the worker.
3. The worker maps them writable. `Mapping::new` refuses a descriptor that is
   too small or not sealed against shrinking, on both sides.
4. FreeRDP paints into its own image. The shim copies what changed into a
   private image of the worker; `src/rdp/surface.rs` copies changed areas from
   there into whichever shared buffer is free. Each buffer remembers which
   areas it lacks (decision 52).
5. The worker sends `Frame` with generation, buffer index and up to 64 dirty
   rectangles.

### The release handshake

A buffer named in a `Frame` is lent to GTK. `on_frame` wraps the mapping in a
`Lease`, hands it to `GdkMemoryTextureBuilder` as `GBytes`, and marks the
buffer as lent (`src/rdp/session.rs`). The worker must not write to a lent
buffer and uses the other one. When GTK drops the texture, the `Lease` is
dropped; that schedules an idle callback on the main thread, which sends
`Release { generation, index }`. The release is always deferred, never
synchronous, because GTK can drop a frame inside any call and on another
thread (decision 60).

A worker that sends a frame in a lent buffer, an invalid rectangle or any
undecodable message is killed (decision 53). Because the main process maps
read-only and the buffers cannot shrink, a worker that breaks the handshake can
change pixel values at most.

### End of a worker

The worker ends on `Disconnect`, on end of stream on the channel, or by
`SIGKILL` from `PR_SET_PDEATHSIG` when the main process dies. The main process
watches it with a GLib child watch and reports `Exited` or `Crashed` with the
signal number (`src/platform/linux/rdp.rs`). `ECONNRESET` on the channel is not
the end: what the worker sent before is still read, so its last error text is
shown (decision 62).

### Questions

Certificate and credentials are questions of the worker that block inside
FreeRDP's callbacks (`src/rdp/remote.rs`, `ask`). The main process answers
after checking the certificate store or asking the user (`src/rdp/tab.rs`,
`src/rdp/dialogs.rs`). A password travels in one `Credentials` message.

### Clipboard

Both directions are delayed: at first only the fact that there is text or a
picture is announced (`ClipboardKinds`). Data moves when the other side pastes.

- **Server to here.** The shim reports the server's formats. The tab offers a
  local content provider (`src/rdp/clipboard.rs`). When a local program
  pastes, the session sends `ClipboardRequest` or `ClipboardImageRequest`, one
  at a time, and waits at most 10 s (decision 136).
- **Here to server.** The tab announces what the local clipboard holds only
  while the image has the focus in the active window, and checks that again
  after reading (decision 84). The profile's `clipboard` mode is checked in the
  tab and enforced in the worker and the shim: `off` does not load the channel,
  `from-server` refuses offers and answers (decision 90).
- **Sizes.** Text up to 32 KiB goes in a message. Longer text, up to 16 MiB,
  and all pictures go in a memfd passed with `ClipboardData` or
  `ClipboardImage`. The receiver does not trust the sender: it accepts memory
  files only, checks the size, and reads instead of mapping
  (`src/platform/linux/shm.rs`, `read_limited`).
- **Pictures.** The protocol format is CF_DIB. A picture of the server is
  decoded in the worker (`core/src/rdp/dib.rs`) and sent as plain B, G, R, 255
  pixels; the main process checks the size again and encodes PNG off the main
  thread. A local picture is converted to CF_DIB in the main process, with
  transparency over white, and sent in a memfd. Limits: 16384 pixels a side,
  64 MiB of pixels.
- **Files, here to server only** (decision 416). The tab announces local files
  (`ClipboardKinds`). When the server pastes them, the worker asks
  (`ClipboardFilesRequest`); the tab, under the same rules as for text, reads
  the file list of the clipboard and sends the file URIs of local paths as a
  text/uri-list in a memfd (`ClipboardFiles`). The shim lets WinPR's clipboard
  turn it into FileGroupDescriptorW and answers the server's file contents
  requests from it, on FreeRDP's channel thread, until the local clipboard
  changes: then the tab sends an empty `ClipboardFiles`, also without the
  focus. Not FreeRDP's CliprdrFileContext, which mounts a FUSE file system
  in every session when FreeRDP is built with FUSE, as in Debian.

## The C shim (`csrc/shim.c`, `csrc/shim.h`)

A narrow interface between the Rust worker and libfreerdp3. `src/rdp/ffi.rs`
must match `shim.h`. `csrc/keyring.c` is separate: it wraps the two libsecret
calls and runs in the main process.

**Threads.**

- The worker's own thread calls `lotse_rdp_connect` and `lotse_rdp_poll`. The
  callbacks into Rust (`verify`, `credentials`) run on that thread, inside
  those two calls. `src/rdp/remote.rs` asserts the thread in every callback and
  ends the process if another thread calls.
- FreeRDP paints on the polling thread and on the threads of its channels, also
  with its own threads disabled, and `BeginPaint` and `EndPaint` are not always
  paired (decision 64). Therefore `end_paint` copies the changed rectangles
  from FreeRDP's image into an image of the shim.
- The display control and clipboard channels come and go on FreeRDP's threads.

**Locks.**

| Lock | Protects |
|---|---|
| `lock` | The shim's image, its size, the damage list and the `changed` event. `lotse_rdp_lock` and `lotse_rdp_unlock` take it for the worker while it copies. |
| `disp_lock` | The display control channel and the wanted size. Never taken together with `lock`. |
| `clip_lock` | The clipboard channel, its events, counters and the newest answer. |

Lock order in `end_paint`: FreeRDP's update lock, then `lock`. The header of
`shim.c` states that `lock` is never held while FreeRDP runs.

**What else the shim does.** It forces NLA (`force_nla`). Its redirect callback
undoes what FreeRDP would reuse, so that every redirection goes through the
certificate callback, NLA and a new login (decision 72). It wipes the password
in FreeRDP's settings after connecting. It asks for H.264 only if FreeRDP was
built with `WITH_VAAPI` and `/dev/dri/renderD128` can be opened; that code is
not compiled on Debian 13 (decision 138). `lotse_rdp_poll` waits for FreeRDP's
handles, the worker's channel and the `changed` event together.

## Security boundaries

**SFTP server: hostile.**

- Names stay bytes. A name of the server becomes a local name only if it is one
  plain component (`core/src/remote.rs`, `is_plain_name`, `local_name`).
- Everything shown goes through `remote::display`: no control characters, no
  direction overrides, cut at 1024 characters, as plain text and never markup.
- Limits in `src/sftp/client.rs`: 500 000 entries and 64 MiB of names per
  directory, 4096 bytes per name. Packets above 256 KiB are refused by the
  crate.
- Transfers (`src/transfers.rs`, decision 119): links, devices and sockets
  inside a folder are never followed; depth 64, 200 000 entries, 64 MiB of
  plan; local folders must be real folders; a download goes to a part file
  created with "create new" and is renamed. An upload over an existing file
  goes to a hidden file next to it on the server (created empty with
  "create new", set to 0600, then filled); `Finish`, a task that a cancel
  does not stop, gives it the old file's owner and permissions and renames
  it onto it (`posix-rename@openssh.com`, plain rename, or the old file
  moved aside first); `RemotePart` removes it when the transfer fails or is
  dropped, and names what stays as `Event::LeftBehind` (decision 278).
- Known gap: local folders are checked by path and then used by path.

**The terminal: a claim.** The OSC 7 folder comes from whatever runs in the
terminal. `core/src/directory.rs` refuses everything but an absolute path
without control characters and `..`. The claim only chooses a folder of the
open connection; its host is never used to connect. One browser runs one
request at a time, so a program cannot start listings without end.

**The RDP worker: untrusted by the main process.** It parses data from the
server. Every message is decoded strictly; violations kill the worker; pixel
memory is created and sealed by the main process and mapped read-only; blobs
are read, not mapped. Texts from the server shown in dialogs are cleaned
(`src/rdp/dialogs.rs`). The worker sets `PR_SET_DUMPABLE` to 0, because it
holds a password (decision 56).

**The RDP server: hostile until authenticated, limited afterwards.** NLA only;
certificate by trust on first use in Lotse's own store; no password reuse on
redirection; clipboard only with the focus and by profile mode; the contents
of local files only for the list it got at a paste with the focus, and only
until the local clipboard changes. CF_DIB data is parsed with every size
checked.

**Clipboard data.** See above. The user documentation
(docs/site/session-types.md) warns that a server in use can read the local
clipboard while its image has the focus.

**Command lines.** Targets with a leading `-`, whitespace or shell
metacharacters are refused (`core/src/ssh.rs`, `Target::parse_plain`), and the
host is passed after `--`. Tunnel fields are validated so that nothing but a
port and `host:port` reaches ssh (`core/src/tunnels.rs`). Values written into
ssh configuration files are checked in `core/src/store.rs`.

**Secrets.**

- RDP passwords: in the Secret Service through libsecret, schema
  `io.github.der_felix.lotse.Rdp`, with host, port, user and domain as
  attributes. Never in a file. In memory they are `Secret` values, wiped on
  drop; buffers on the way are wiped where Lotse owns them. FreeRDP's and GTK's
  copies are beyond its control (decision 67).
- SSH passwords and passphrases: never seen by Lotse; ssh asks in the terminal.
- Control sockets: in `$XDG_RUNTIME_DIR/lotse`, mode 0700, checked.
- `rdp_known_hosts.toml` and new session files are created private (0600).

## Configuration files

All plain text. Paths are relative to the configuration directory
(`~/.config`) unless stated.

| File | Module | Written by Lotse |
|---|---|---|
| `lotse/sessions.toml` | `core/src/sessions.rs` | never |
| `lotse/settings.toml` | `core/src/settings.rs` | as a whole |
| `lotse/ssh_config` | `core/src/store.rs` | as a whole, atomically; only with `ssh_config_include = false` |
| `lotse/rdp.d/*.toml` | `core/src/rdp/profile.rs`, `core/src/store.rs` | new files only |
| `lotse/rdp_known_hosts.toml` | `core/src/rdp/known.rs` | as a whole, atomically |
| `lotse/tunnels.toml` | `core/src/tunnels.rs` | as a whole |
| `lotse/themes/*.toml` | `core/src/themes.rs` | new files only, with "Copy to Own File…" |
| `~/.ssh/config` | `core/src/ssh_config.rs`, `core/src/store.rs` | one Include line, after consent, with a backup |
| `~/.ssh/lotse_config.d/*.conf` | `core/src/store.rs` | new files only |

Files are read through `ssh_config::read_regular`: regular files up to 1 MiB,
opened without blocking, so that a FIFO or device cannot hang the program. A
file that cannot be parsed is reported and never overwritten.

## Tests

- **Unit tests**: `cargo test`. They need no display and start no processes.
  The core has its own tests next to each module; fixtures are in
  `tests/fixtures/`.
- **UI tests**: tests marked `#[ignore]` in the `lotse` crate, run by
  `scripts/ui-test.sh`, one after the other, each in its own process, under
  Xvfb with a private session bus and a throwaway `HOME` and
  `XDG_RUNTIME_DIR`. The script provides:
  - a stand-in `ssh` in `PATH` that logs its arguments and never connects;
  - for tests named `sshd_*`, a private `sshd` for the calling user on
    127.0.0.1:3391 and 3392 with a key made for the run, and the real ssh with
    its own configuration;
  - for tests named `rdp_server_*`, `freerdp-shadow-cli3` in an Xvfb
    (`scripts/rdp-server.sh`), and for `rdp_control_*` and `rdp_redirect_*`
    the own server `scripts/rdp-test-server.c`, both on 127.0.0.1:3390 with NLA;
  - for tests with `keyring` in their name, a private gnome-keyring;
  - a German catalog for tests with `german` in their name.
  A test fails on any GLib critical or warning. Unit tests that start processes
  belong here as well (decision 106).
- **`scripts/smoke-test.sh`**: starts the binary under Xvfb for some seconds
  and fails on a crash, a critical or warning, or if the terminal did not start
  its shell.
- **`scripts/rdp-worker-test.py`**: checks how a worker ends: end of stream,
  death of the parent, invalid input and SIGSEGV, with core dumps allowed so
  that the worker itself has to prevent them.
- **`scripts/rdp-probe.py`**: connects a worker to a host, stops at the
  certificate question and declines it. It sends neither a user name nor a
  password.
- **Package build**: `debian/rules` runs `cargo test` in release mode.
- **CI**: `.github/workflows/ci.yml`. It has never run (docs/PACKAGING.md).

Everything ran in Xvfb (X11) against servers on 127.0.0.1. STATUS.md lists what
that leaves untested.

## Pitfalls and where the code handles them

| Pitfall (CLAUDE.md) | Where |
|---|---|
| The main process creates the memfd and seals it (`F_SEAL_SHRINK`), or a crashing worker can take the main process down with SIGBUS. | `src/platform/linux/shm.rs`: `create` seals shrink, grow and seal; `Mapping::new` refuses unsealed or small descriptors. `src/rdp/session.rs`, `create_buffers`. Blobs that the worker creates are read, never mapped (`read_limited`). |
| `PR_SET_PDEATHSIG` is tied to the creating thread: start workers from the main thread, and treat end of stream on the socket as a signal too. | `src/platform/linux/rdp.rs`: `Worker::spawn` (main thread only), `harden` sets PDEATHSIG in the worker. `src/rdp/worker.rs` and `src/rdp/remote.rs` end on `Incoming::End`. Tested by `scripts/rdp-worker-test.py`. |
| SOCK_SEQPACKET messages are limited in size: pass large data (clipboard pictures) by memfd. | `core/src/rdp/proto.rs` (`MAX_MESSAGE`, `MAX_TEXT`); `Handle::write_blob` in `src/rdp/remote.rs` (`send_text`, `send_image`) and `src/rdp/session.rs`. |
| `GdkMemoryTexture` is immutable: dirty rects through `GdkMemoryTextureBuilder` (update texture and region), no writing into buffers GTK still holds. | `src/rdp/session.rs`, `on_frame` and `Lease`; two buffers and the release handshake; `src/rdp/surface.rs` writes only to the free buffer. |
| The remote shell sends OSC 7 only with shell integration. | `src/sftp_browser.rs`: the hint with `SHELL_LINE` and the manual "Go to the folder of the terminal" button. |

Further pitfalls found on the way: Rust's SIGSEGV handler swallowed the first
external SIGSEGV in the worker, so `harden` resets SIGSEGV and SIGBUS (decision
55); a process that is being started holds copies of all descriptors until it
execs, which disturbs tests that expect an end of stream at once (decision
106); VTE does not wait for a process whose terminal went away before the start
was reported, so `src/platform/linux/terminal.rs` (`reap`) does.

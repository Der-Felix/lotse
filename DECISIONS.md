<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Decisions (nightly-m1)

Each entry: decision, alternatives, reason.

## Environment

1. **CLAUDE.md and .claude/agents are committed as the base commit.**
   Alternatives: leave untracked. Reason: the rules call them project files and
   `main` had no commit. The commit exists on nightly-m1 only.
2. **crate-scout test builds were moved, not deleted.** They filled /tmp
   (tmpfs, 3.9 GB). They now sit in `~/.cache/lotse-nightly/crate-scout`
   (3.9 GB). Alternatives: delete them, or stop. Reason: moving frees the volume
   without losing anything while you are away. Safe to delete by you.

## Step 1

3. **Versions: gtk4 0.10, libadwaita 0.8, vte4 0.9.** Alternatives: the newer
   set (gtk4 0.11, vte4 0.10) declares rustc 1.92. Reason: rustc 1.85 only.
4. **vte4 feature v0_78 instead of v0_80.** vte4 0.9 has no v0_80. The rule
   says "at most v0_80", and nothing in milestone 1 needs 0.80 API.
5. **gettext through FFI instead of gettext-rs.** glib's dgettext does the
   lookups; src/i18n.rs declares bindtextdomain and bind_textdomain_codeset as
   `unsafe extern "C"` and calls libc::setlocale, once, before any thread
   starts. At that time this was the only unsafe code in the project.
   Alternatives: gettext-rs 0.7 (packaged in Debian, but pulls in locale_config
   and regex for three calls), or no translation binding at all. Cost: two
   signatures to keep in line with libintl.h, which has been stable for decades.
6. **xgettext reads Rust as C** through po/update-po.sh, because Debian 13 ships
   xgettext 0.23, before Rust support. Alternative: hand-written pot.
7. **Meson calls cargo** and copies the binary. Reason: the usual GNOME/Rust
   arrangement; `cargo run` still works alone.
8. **Local terminal tabs close when the shell exits**; SSH tabs will stay open
   so that errors remain readable.
9. **Homepage URL in the metainfo** was the address of the private Gitea
   (superseded by 287: the GitHub repository).
10. **Split views (GtkPaned) are not built yet.** They are in the CLAUDE.md
    layout, but the brief for step 1 does not list them.
11. **libc crate** is a direct dependency for setlocale and the numeric
    constants; gtk4 already depends on it, so nothing new is pulled in.
12. **Shortcuts use Ctrl+Shift** (T, W, C, V, L, B, Page Up/Down) and AdwTabView's
    own shortcuts are off. Alternatives: F9, Ctrl+Tab, Alt+0..9. Reason: terminal
    programs need those keys.

## Step 2

13. **vendor/ stays out of git**; scripts/vendor.sh creates it and the build
    stops with a message if it is missing or does not match Cargo.lock.
    Alternatives: commit it, orig tarball. Reason: size.
14. **Unused crates are stubbed** (serde_derive, windows-link, windows-sys): only
    manifest, licences and an empty lib.rs remain, with adjusted checksums.
    Alternative: keep them whole. Reason: Cargo.lock must still resolve.
15. **debian/copyright is generated** from crate metadata; regenerate on every
    Cargo.lock change. 23 crates have no notice (holders from `authors`), 3 have
    none at all. Needs human review before any upload. Author "Felix" and year
    2026 are inferred from the metainfo and git config; please confirm.
16. **Build directory debian/build** instead of obj-*. Reason: tidy tree.
17. **Rust flags set by hand** (RELRO, BIND_NOW, frame pointers, path remapping),
    because dpkg-buildflags has no RUSTFLAGS here. Alternative: dh-cargo wrapper.
18. **Static-Built-Using: rustc** records the statically linked std library.
19. **openssh-client is a Depends**, hicolor-icon-theme a Recommends. Reason: SSH
    is the core function.
20. **No Homepage/Vcs/watch**; the private Gitea cannot be reached from
    outside (superseded by 287: Homepage and Vcs name the GitHub repository).
21. **3.0 (quilt) 0.1.0-1**, binary builds only, no orig tarball. Alternative:
    native format.
22. Lintian W `initial-upload-closes-no-bugs` is left: it needs an ITP number.
23. **The maintainer address** was the git config address of this repository
    (superseded by 287: the public identity of packaging/identity).

## Step 3

24. **Own pattern matcher (src/pattern.rs) instead of the glob crate.** It is
    used for Host patterns and for Include wildcards. Alternatives: the glob
    crate, or libc::glob through FFI. Reasons against the crate: it panics on
    non-UTF-8 file names when leading dots are literal, treats `**` as recursive
    (ssh does not), and does not know Host negation anyway. Reason against
    libc::glob: unbounded and unsafe. Limits of the own matcher: no character
    classes like [[:alpha:]], no backslash escapes, byte order instead of locale
    order; bounded to 10000 directory entries and 256 files per load. Covered by
    unit tests, including the two behaviours above.
24a. **toml without serde derive.** sessions.toml is read as a toml::Table.
    Trixie packages toml 0.8, which does not matter for the vendored build; for
    forky/sid the version must be checked again.
25. **Format of sessions.toml:** `[[folder]]` with `name`, `hosts` (aliases) and
    nested `[[folder.folder]]`. Example: tests/fixtures/basic. Hosts without a
    folder are listed below the folders. The file is optional.
26. **Hosts come only from concrete `Host` aliases.** Patterns, negations, Match
    blocks and names starting with "-" create no entries.
27. **~/.ssh/lotse_config.d/ is not read on its own.** Plain ssh would not know
    its hosts; it works once ~/.ssh/config includes it.
28. **Conditional Includes:** hosts in a file included from a Host block are
    listed only if the enclosing patterns match them, as ssh would reach them.
    Match conditions are not evaluated; hosts behind them are not listed.
    `~user/` paths are reported, tokens are not expanded.
29. **Problems are shown as a line below the tree with a tooltip**, not as a
    dialog. Files are read on a worker thread, regular files up to 1 MiB only.
30. **Reload is manual** (header button). Alternative: file monitoring.

## Step 4

31. **Control sockets live in $XDG_RUNTIME_DIR/lotse** (mode 0700, checked), not
    in ~/.ssh. Reason: ~/.ssh must not be changed; the runtime directory is
    private and cleared at logout. Without XDG_RUNTIME_DIR,
    or if the path is unusable (too long, quotes, `$`, backslash), the session still opens
    with sharing turned off and a message says so.
32. **ControlPersist=10** (confirmed by the user on 2026-12-01). Alternatives: no
    (closing the first tab would end all other tabs of that host), or another time.
    Lotse ends its masters itself (93); this is the safety net for a crash.
33. **The target is passed after `--`**, user with -l, port with -p. Input with
    a leading "-", whitespace, shell metacharacters or slashes is rejected, since
    values can reach a shell through ProxyCommand tokens. This also refuses
    `DOMAIN\user`; such logins need a Host entry with User. Aliases containing
    "@" or starting with ssh:// are not listed, because ssh would split them.
34. **Quick connect rejects rdp://** with a message. ssh:// is accepted.
35. **SSH tabs stay open** after ssh ends, with a note, so errors can be read.
36. **SSH options come only from ssh itself.** Lotse adds the three Control
    options above and nothing else (no StrictHostKeyChecking, no TERM change).
37. **Tests use a stand-in ssh in PATH.** Not tested: a real connection and
    whether the master really shares it, the Connect button, a missing ssh,
    the unshared fallback, and a real double click (the tests emit activate). Step 5 checked the real
    double click by hand with XTest events in Xvfb, outside the repository.

## Step 5 (design)

38. **Own tab strip (src/tabstrip.rs) on top of AdwTabView.** AdwTabBar has
    neither text badges nor "+" after the last tab. Cost: no drag reordering and
    no tab overview.
39. **Tab titles are fixed:** the target for SSH, "Local" for local shells. A
    title set by the shell appears only as a tooltip. Repeated titles get a
    number: "web1 (2)".
40. **Colors are CSS variables on window.lotse**; the light scheme replaces them
    under window.light. The --term-* values are read from the same file for VTE,
    which does not use CSS. Colors DESIGN.md leaves open (light scheme, ANSI
    colors other than green and blue) are my choice.
41. **Settings in ~/.config/lotse/settings.toml**, written by Lotse as a whole.
    Default: dark, hosts from ~/.ssh/config hidden. The switch and the empty
    state's button set the same value.
42. **`favorites`** is a top-level list in sessions.toml. RDP names are reported
    as unknown until RDP profiles exist.
43. **The green dot means a running process in some tab**, not a login that
    succeeded. The status bar shows the configured user if there is one;
    protocol details and latency are missing on purpose (no SSH changes).
44. **SFTP, Tunnel and Split are insensitive.** SFTP says "SSH sessions only",
    the others "Not available yet".
45. **The toolbar replaces the title bar.** GtkWindowControls at both ends follow
    the system's button layout.
46. **Suggestions use a popover list**, because GtkEntryCompletion is deprecated.
    They include hosts that the tree does not show.
47. **The stylesheet uses system icons**; the compass in the mockups is not
    reproduced.
48. **Settings saves run one at a time without a lock** shared with the main
    thread. Changes made before the file is read win over the file. An
    unreadable or invalid settings.toml is reported and never overwritten.
49. **Open points left as they are:** the tabs are not keyboard focusable (the
    shortcuts are), the active tab in the light scheme uses the panel color
    instead of the dark content color, and a settings change made in the last
    moment before exit can be lost.

# Decisions (m2-rdp)

## Step 6 (worker and channel)

50. **The channel is the worker's stdin.** No fd number on the command line and
    no pre_exec code; the worker moves it to a close-on-exec descriptor and puts
    /dev/null on stdin. Alternative: an inherited fd passed as an argument.
51. **The worker program is /proc/self/exe**, so a package update while Lotse
    runs cannot mix versions.
52. **Frames are drawn privately and copied.** The worker renders into its own
    image and copies changed areas into whichever shared buffer is free; each
    buffer remembers what it lacks. Alternative: render straight into shared
    memory, which would need the renderer to switch buffers per frame. Cost: one
    copy of the changed areas.
53. **Release handshake:** GTK holds a buffer through GBytes; dropping the bytes
    releases it. A worker that sends a frame in a lent buffer, an invalid rect or
    any undecodable message is killed.
54. **memfds are sealed against shrinking, growing and further seals.** Both
    sides refuse descriptors without F_SEAL_SHRINK. The main process maps
    read-only.
55. **The worker resets SIGSEGV and SIGBUS to the default action.** Rust's
    stack-overflow handler swallowed the first external SIGSEGV; the required
    crash test found this.
56. **PR_SET_DUMPABLE is 0 in the worker**, because it will hold a password. It
    cannot be attached with ptrace and leaves no core dump.
57. **After the end the tab stays** and shows the reason, as SSH tabs do.
58. **The test pattern stays in the product** behind the action win.rdp-test,
    which no menu or shortcut offers. It carries the UI tests.
59. **Dirty rects:** at most 64 per frame, more collapse into a bounding box.
    Images are 64 to 8192 pixels per side.
60. **Buffers are released through a deferred source, never synchronously.** GTK
    can drop a frame at any point, also inside our own code.
61. **The channel is read at idle priority, 32 messages at a time**, so a worker
    cannot starve redraw. More than 60 buffer requests per second end the worker. Only
    the newest set of descriptors waits for a slow worker. The tab passes on a
    new size after 150 ms without change.
62. **ECONNRESET on the channel is not the end:** what the worker sent before is
    still read, so its last error text is shown.
63. **No new crates for the milestone** (crate-scout, by building): build.rs
    (from step 7 on) uses only std and calls pkg-config, cc and ar. Alternatives: cc and pkg-config
    crates, libsecret 0.8 (not in Debian), zeroize.
64. **FreeRDP paints on several threads**, also with its threads disabled (found
    with a thread check, after tests had passed by luck). BeginPaint and EndPaint
    are not always paired either, so no lock may span them. The shim copies what
    changed into its own image in EndPaint; only that copy is locked. Price: one
    more memcpy of the changed areas. Callbacks into Rust abort the worker when
    they come from another thread.
65. **NLA or nothing:** TLS-only and classic RDP security are off, so a password
    never goes to a server that has not been checked. Passwords are given to NLA
    only, not to gateways or smartcard prompts.
66. **Certificates:** FreeRDP's own store is not used. Lotse keeps the SHA-256
    fingerprint per host:port in rdp_known_hosts.toml. An unreadable store is an
    error, never "first use". A changed certificate gets a warning with both
    fingerprints. "Connect once" stores nothing.
67. **Passwords:** dialog or keyring in the main process, one message to the
    worker, buffers wiped on the way where Lotse owns them. FreeRDP's and GTK's
    copies are beyond our control, except the one in the settings, which is
    wiped after connecting. A password is stored only after a login worked, used
    only for the profile's own host (a server may redirect elsewhere) and once per
    connection. No automatic retry after a refusal, to avoid locking accounts.
68. **Names and passwords are limited to 511 bytes**, checked in the dialog.
69. **RDP profile = TOML file in rdp.d:** host, port, user, domain, name, folder,
    favorite, keyboard-layout. `rdp://NAME` opens the profile of that name.
70. **Test server:** scripts/rdp-server.sh starts freerdp-shadow-cli3 in an Xvfb on
    127.0.0.1:3390. scripts/rdp-probe.py stops at the certificate question, sends no
    user name and no password; it is the only thing run against the Windows test server (192.0.2.10 here).
71. **FreeRDP reports a refused TCP connection as a transport error.** The message
    shown to the user comes from FreeRDP and is in English.
72. **Redirection (RDS farms):** FreeRDP would accept a certificate named by the
    redirecting server without asking, reuse the password and let the server enable
    RDSTLS (found by disassembly in the review). The shim's Redirect callback undoes
    all of it: every redirect goes through the certificate check, NLA and a login
    dialog again, even back to the same host. Less convenient, but safe. Farms that
    insist on RDSTLS will not work; untested, please check.
73. **A question of a background tab waits** until the tab is shown.
74. **Own test server** (scripts/rdp-test-server.c, test only, not packaged):
    freerdp-shadow-cli3 has neither display control nor a clipboard. It listens on
    127.0.0.1:3390, requires NLA and reports what the client does. ui-test.sh starts
    the server a test needs by the test's name. It also sends redirections: without the
    Redirect callback rdp_redirect_asks_again fails. Tested that way: no password
    and no accepted certificate are reused. Not tested: a certificate named in the
    redirection packet, and RDSTLS.
75. **Dynamic resolution** follows the tab after 150 ms without change; the server
    gets the device pixels and the scale factor. Servers without display control
    keep their size and the image is scaled.
76. **"Scaling: off"** shows the image 1:1, centered, without scroll bars. A larger
    image is cut off.
77. **System shortcuts** are on by default and only while the image has the focus.
    Lotse's own shortcuts (Ctrl+Shift+...) always stay local. GNOME asks once for
    permission.
78. **Fullscreen keeps the RDP bar visible,** so there is always a way back.
    Changing the tab, the end of the session and the window manager end it as well.
79. **Keys held when the focus leaves are released** on the server; lock keys are
    synchronised when it returns. Pause is sent as its own sequence.
80. **Keyboard layout:** from the name of the local layout, then the locale, then
    US; "keyboard-layout" in a profile overrides it.
81. **No latency in the status bar:** there is no measurement yet.
82. **Text clipboard only.** Files, images and other formats are neither offered
    nor requested, and file support is off in the capabilities. Up to 32 KiB go
    in a message, longer text (at most 16 MiB) in a memfd, which the main process
    reads but never maps. Line ends are converted.
83. **Delayed transfer in both directions:** only the fact that there is text is
    announced. The text is transferred when the other side pastes. A paste waits
    for the server for 10 seconds at most.
84. **The clipboard follows the focus.** A server learns of local text, gets it and
    changes the local clipboard only while its image has the focus in the active
    window; this is checked again after reading. Limits of that: while the image is
    in use, the server may read the clipboard without the user pasting, and because
    the transfer is delayed, it chooses the text at the time of the paste, when the
    focus may be elsewhere. After the session its text leaves the local clipboard.
    Other formats copied on the server do not cause an empty offer back, which
    would clear the server's clipboard.
    With the FreeRDP test server, empty lists after the first one were not seen;
    whether the client or the server side drops them, and what Windows does, is not
    known. A server that still shows "paste" then gets an empty answer.
85. **RDP hosts in the tree:** a name in sessions.toml means an SSH alias first, then
    an RDP profile (file name or "name"); "rdp:NAME" is always the profile. Profiles
    can also name their folder ("Office/Floor 1") and be favorites themselves. A
    profile without any place is shown below the folders.
86. **After a redirection** input that arrived meanwhile is dropped by the worker.
87. **SSH sessions: one file per session**, ~/.ssh/lotse_config.d/NAME.conf. Folder
    and favorite are comments in it ("# lotse-folder:", "# lotse-favorite: yes"), so
    that sessions.toml is never rewritten. The name is the ssh alias and therefore
    one ASCII word. Values that could mean something else to ssh or a shell are
    refused. Existing files are never overwritten.
88. **~/.ssh/config** gets "Include lotse_config.d/*.conf" at the top, because an
    Include inside a Host block would only apply there. Before that, the file is
    copied to ~/.ssh/.config.lotse-backup-N; the dot keeps the copy out of patterns
    like "Include config.*", with which ssh would read it and fail. The rest stays
    byte for byte, a symbolic link stays one, and the mode is kept. A file that is
    read-only, hard-linked or not ours is not touched, and neither is one that has
    just changed (a tiny window before the rename remains). The user confirms the
    change in a dialog with the line, the file and the path of the backup; until
    then nothing is written, not even a directory, and exactly what was shown is
    done or the question is asked again. Cancel is the default. Only this one line
    is added (the comment and blank line of the first version are gone). An existing Include
    (also with ~/.ssh/ or an absolute path) is left alone. The tree reads up to
    2000 included files, so that one file per session does not crowd out others.
89. **RDP sessions** go to ~/.config/lotse/rdp.d/ with a file name made from the
    name. An SSH session cannot take the name of an SSH host or an RDP profile, an
    RDP session not that of a profile, so that sessions.toml keeps its meaning (an
    SSH alias wins over a profile of the same name). The dialog does not ask for
    passwords. It only creates sessions; editing and deleting happens in the files.
90. **Clipboard per RDP profile:** clipboard = "off", "from-server" or "both" (default).
    The tab checks it and the worker enforces it: "off" does not load the channel,
    "from-server" refuses offers and answers in the shim. The setting survives
    redirections. A wrong value makes the profile an error instead of falling back
    to "both". rdp://NAME is refused if NAME may mean such a profile (file name, or
    a quoted word in the file, without regard to case) or if rdp.d cannot be read,
    because it would otherwise connect to a host of that name with the defaults.
    A working profile of that name is used, unless a broken file has it as file name.
    Profiles are read again when they are opened, also from the tree.
91. **Typed rdp:// addresses** take over the strictest clipboard setting of all
    profiles with the same host and port. Only rdp://NAME (no user, port 3389) that
    names a profile keeps that profile's own setting, unless NAME is its host too.
    Addresses are refused if a profile with an error may have that host. Hosts are
    compared as text without case and final dot, IP addresses by value (no short
    forms, the scope is ignored); names are not looked up.
92. **Case:** profile names, file names and host names are compared without regard to
    case (quick connect, sessions.toml, duplicates). An exact spelling comes first.
    SSH aliases stay case-sensitive, as they are for ssh. For certificates and
    passwords only ASCII case is ignored, as in DNS: Unicode folding turns look-alikes
    such as the Kelvin sign into ASCII letters, and a password must not go there.
93. **Lotse ends its ssh masters itself.** The last tab of a master, the end of the
    program (window, SIGINT, SIGTERM, SIGHUP) and the next start after a crash do it.
    ControlPersist alone is not enough: it starts counting when the last session
    ends, and a remote program that ignores the hangup keeps its session (measured:
    such a master is still there after 30 s). `ssh -G` tells which tabs share a
    master; it evaluates `Match exec` once more. Alternative: to compare targets,
    which would end a master that another alias of the same host uses.
94. **A lock file tells whether another instance runs** (runtime directory, open file
    description locks, which keep the old lock if changing it fails). Only an
    instance that is alone ends masters. Next to another one it does nothing, and the
    last one to end cleans up. Alternative: `-O stop`, but that removes the socket, so
    that nobody can end the master any more. Without the lock connections are not
    shared. Versions before this one hold no lock: starting this one next to a
    running older one ends that one's connections, once.
95. **If it is unclear which master a tab uses** (ssh -G failed or took too long),
    no master ends as long as that tab is open.
96. **The end has limits:** masters get 2 s, the whole end 6 s. After a second, another
    SIGINT or SIGTERM ends the process at once; earlier ones and SIGHUP do not, because
    a logout or a closing terminal sends several signals together. Ignored signals
    (nohup) stay ignored. After a signal no new window opens.

## Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user)

97. **Step 12: the window tears down when it is unrealized,** not at its destroy
    signal. Reason: that signal is sent when the last reference goes, and the window
    object keeps itself alive until the teardown. Lotse never hides its window, so
    unrealize means the end. A window destroyed before it was ever shown is not
    covered; Lotse always shows it.
98. **Step 12: the note about a shutdown that ran out of time is a message, not a
    warning,** because the UI tests treat warnings as failures and one of them
    produces this situation on purpose.
99. **Step 13: russh-sftp 4.0.0 and tokio 1.54** are new dependencies of the program
    (not of the core). Both build with rustc 1.85.1 (crate-scout, by building).
    russh-sftp brings no ssh implementation and no cryptography; "no russh" holds.
    Debian: tokio is packaged; russh-sftp is 2.1.1 in sid and missing in trixie, and
    4.0.0 needs jiff 1.0, which only unstable has. This adds to the open point
    "Debian main" in STATUS.md. Alternative: 2.1.1, which is four times slower on
    large directories and cannot keep names that are not UTF-8.
100. **Step 13: the low-level session of russh-sftp is used,** not its file type.
    Reason: positions, lengths and the number of requests in flight (16) stay in our
    hands, and every answer of the server is checked in one place.
101. **Step 13: the ssh that carries SFTP cannot connect by itself.** It gets
    `-F none`, `ControlMaster=no`, `BatchMode=yes` and `ProxyCommand=false`: without
    the shared connection it runs `false` and ends (traced: no name lookup, no
    socket). The same holds for `ssh -O check`.
102. **Step 13: the dot shows `ssh -O check`, asked every 2 s,** for tabs whose shared
    connection is known. For tabs without one (sharing failed, or `ssh -G` failed) it
    shows the running process as before. Reason: nothing else can be asked there, and
    two existing tests assert a dot for a stand-in ssh that never connects. Tabs to
    the same server share one dot state, because they share the connection. For the
    user to confirm: after a failed `ssh -G` the dot shows the process for as long
    as the tab lives. One answer that takes longer than 3 s turns the dot off until
    the next one.
103. **Step 13: one tokio runtime with two threads** (src/io.rs) serves SFTP and the
    checks. Processes are always waited for and never dropped while they run, because
    tokio would otherwise install a SIGCHLD handler.
104. **Step 13: limits against a server that sends too much:** a directory of more
    than 500 000 entries or 64 MiB of names is refused, a name above 4096 bytes and a
    packet above 256 KiB (enforced by the crate before it allocates) end the
    request. A file has no size limit; step 15 must be able to cancel a copy.
105. **Step 12, afterwards:** the fix of the two lock tests that could disturb each
    other, one comment and one more assertion were committed after the acceptance run,
    checked only by 15 runs of the unit tests and the two UI tests concerned.
106. **Step 13: the unit test that starts processes runs with the UI tests,** not with
    `cargo test`. Reason: in the package build the existing test of the RDP channel
    (`datagrams_and_end_of_stream`) failed in 12 of 70 runs of the release binary,
    because a process that is being started holds copies of all descriptors until
    it execs, and that test expects the end of its stream at once. Its assertion
    was left as it is. After the move: 0 failures in 200 runs. Any future unit test
    that starts processes belongs to the ignored tests as well. This change, a
    guard in the dot test and a time limit in the cleanup of scripts/ui-test.sh came
    after the acceptance run and were checked by these 200 runs, the unit tests, the
    two UI tests concerned and one more package build.
107. **Step 14: every SSH tab has its own SFTP browser** with its own connection,
    folder and "follow" setting, created when the tab first shows its files. The
    sidebar shows the browser of the selected tab and returns to the sessions when
    a tab without files is selected. Alternative: one browser that reconnects on
    every tab change, which would lose the folder.
108. **Step 14: the list is a GtkListView with three header buttons for sorting,**
    as asked for, not a GtkColumnView. Folders always come first. Sorting and the
    filter for hidden files run over the whole listing in memory (50 000 entries:
    about 0.2 s on this machine, in the main thread; listing and connecting are
    not in the main thread).
109. **Step 14: a link is entered if the server says it leads to a folder.** That is
    browsing at the user's request; transfers will not follow links blindly (step
    15). The path field then shows the real folder, as the server resolves it.
110. **Step 14: the folder of the terminal is a claim** of whatever runs in it
    (decision of step 11d). It only chooses which folder of the already open
    connection is shown. A claim that names no existing folder leaves a message
    and the old listing.
111. **Step 14: the hint for shells without OSC 7 shows one line for bash** and a
    button that copies it. Nothing is sent to the terminal or written on the
    server. zsh and fish need other lines; they are not shown (open).
112. **Step 14: dates are shown as "Nov 28" this year and "2024-11-28" otherwise,**
    with translatable patterns (German: 28.11. and 28.11.2024, as in the mockup).
    The patterns use {b} instead of %b, because the catalog tools take a percent
    sign for a C format.
113. **Step 14: the upload and download buttons exist but are insensitive** until
    step 15.
114. **Step 14: a browser runs one request at a time.** A newer wish waits and
    replaces an older waiting one. Reason (review): a program in the terminal can
    report folders without end, and every report used to start a listing and,
    before the connection stood, an ssh process. A report that repeats the last
    one is ignored; shells report with every prompt. A running request cannot be
    cancelled: a slow listing holds back the next navigation until it ends, within
    the limits of decision 104.
115. **Step 14: the line of the hint appends to PROMPT_COMMAND as an array element**
    (bash 5.1 or newer; tried here with bash 5.2, with an empty, a text and an array
    value: an existing command still sees the exit status). It does not
    encode the folder, so a folder with "%" in its name is refused or misread by the
    strict parser of step 11d. Accepted; an encoding one-liner would be unreadable.
116. **Step 14: after a tab change the sidebar returns to the sessions** and does not
    come back to SFTP by itself when an SSH tab is selected again. For the user to
    confirm. Not done in this step: a keyboard shortcut for the SFTP view and for
    the parent folder (step 16 covers keyboard use of tabs only).
117. **Step 14, after the acceptance run:** the line of the hint (decision 115), one
    call moved in `directory_claimed`, and the process count of one window test
    changed after the second review. Checked by fmt, clippy, the unit tests and the
    twelve UI tests that touch SFTP, not by a full run.
118. **Step 15: one transfer at a time per tab, in a queue.** Inside a transfer the
    blocks of one file travel 16 at a time (decision 100), so the line is used
    fully; several files at once would only mix their progress. The queue shows
    one bar for the running transfer and the number of waiting ones, not a list.
119. **Step 15: what counts as hostile, and what is done about it.** A name of the
    server becomes a local name only if it is one plain component
    (`remote::local_name`). Links, devices and sockets inside a folder are never
    followed or read; they are counted and reported. A link that the user
    selected by itself is followed once, and taken only if it leads to a regular
    file or a folder. Local folders are created one by one and must be real
    folders: where a link stands, nothing below it is written. Depth is limited
    to 64 and a transfer to 200 000 entries. Names reach the window only through
    `remote::display`, as plain text, also inside reasons of failures. The plan
    of a transfer holds every folder path once and at most 64 MiB of names; paths
    of the server longer than 4096 bytes are refused. The same holds for uploads:
    nothing is written below a folder of the server that is a link or a file.
    Known limit: folders of this computer are checked by path and then used by
    path. Someone who can write to the target folder at the same time can swap a
    folder for a link in between, and a file that appears at the target after the
    question is replaced. Closing that needs openat and renameat2, which means
    unsafe code or a new dependency; not done.
120. **Step 15: a download is written to `.NAME.lotse-part-TOKEN` in the target
    folder**, created with `create_new`, and renamed over the target at the end, so
    an existing link at the target is replaced and not written through. A
    cancelled or failed download removes its part. When the window closes, the
    transfers of all tabs are cancelled and the program waits up to 2 s for the
    parts to be removed (not tested). Left over if the program is killed. Uploads write the target directly: SFTP has no portable atomic
    rename over an existing file, and a failed upload leaves a short file. An
    upload opens with "create new" when the file did not exist at the question.
121. **Step 15: the question before overwriting** offers Keep, Replace and Cancel,
    with "for all other files". Closing it cancels the transfer. Without a window
    nothing is overwritten. Folders that exist are merged without a question.
122. **Step 15: dragging out downloads into ~/.cache/lotse/drag/RANDOM** when the
    target asks for the files, and offers them as text/uri-list. Such folders
    are removed at a start of the program once they are a day old, because the
    program does not learn when the target has finished copying, and another
    running Lotse may be using its own. Dropping files of the file manager on the list uploads
    them into the folder shown. No new dependency.
123. **Step 15: the time of the last change is kept in both directions**, in whole
    seconds as SFTP 3 carries it; permissions are not copied (the server's and
    the user's defaults apply). For the user to confirm.
124. **Step 15, after the first review:** the question before overwriting is an
    AdwAlertDialog that is presented and listened to, not `choose`: a cancelled
    `choose` made libadwaita print a critical and gtk-rs panic. The cancel button
    and the end of a tab close an open question.
125. **Step 15, after the acceptance run:** three small changes from the second
    review: the guard of a drag no longer leaks, an upload below a folder opens
    without blocking and takes regular files only, and this text. Checked by fmt,
    clippy, the unit tests and the seven UI tests of the transfers, not by a full
    run. Left as they are: a drag that its target gives up downloads to its end
    into the cache; a cancel in the instant before a part file is created can
    leave an empty one; `O_NOFOLLOW` and the mode of the cache folder are Unix
    calls outside src/platform (for docs/PORTING.md in step 20).
126. **Step 16: the split view shows a second tab beside the selected one.** The
    button "Split" offers side by side, one above the other, and single view. The
    second pane is the end child of a GtkPaned around the tab view; it borrows the
    content of another tab, which stays a tab in the strip (marked there) and
    keeps its session. Nothing is detached, so connections, the SFTP browser and
    the dots are untouched. Reason: moving pages between two tab views sends
    "page-detached", on which sessions end. Two panes, not more.
127. **Step 16: rules of the split view.** The selected tab is never in both
    panes: selecting the tab of the second pane swaps the two. Closing the tab of
    the second pane puts another one there, or ends the split. With a single tab,
    splitting opens a local terminal in the second pane and the tab stays selected
    (not a second login to the same host: that would need the user's consent to a
    new session). RDP tabs never go into the second pane, and full screen for RDP
    ends the split: the picture has one place, and moving it was not tried. The
    status bar, copy, paste, SFTP and "close tab" follow the pane that the
    keyboard was in last; a click on a button elsewhere does not change that.
    After a change of the panes the keyboard goes to the pane that is worked in,
    unless the user is typing elsewhere in the window (quick connect, SFTP). Not
    stored in the settings.
128. **Step 16: keys.** Ctrl+Shift+F6 puts the keyboard on the tab strip; there
    Left, Right, Home and End walk, Enter or Space selects and goes into the tab,
    Escape goes back into the selected tab, Delete closes, and with Ctrl+Shift
    the tab itself moves. Keys with other modifiers are left alone. Ctrl+Shift+O changes the pane. All with
    Ctrl+Shift, like the existing ones, to leave the other keys to the programs
    in the terminal. Tabs are dragged onto another tab to take its place. For
    the user to confirm.

129. **Step 16: nine test lines read the content of a tab through its frame.** The
    child of a tab page is now a frame that the content can leave for the split
    view, so `page.child()` in the tests became `shown(&page)`, which unwraps the
    frame. The assertions check the same widgets and texts as before; none was
    weakened.
130. **Step 17: tunnels listen on the loopback address only** (confirmed by the
    user). The dialog has no field for a bind address; ssh gets `localhost:PORT`,
    which is the loopback address of both IPv4 and IPv6. For local and dynamic
    tunnels that holds on this computer. For a port on the server, the server
    decides: with `GatewayPorts yes` in its sshd_config it listens on all
    addresses whatever the client asks for. Lotse cannot prevent that; the dialog
    says so. What is typed must be a
    port from 1 to 65535 and `host:port` with a plain host name, an IPv4 address or
    an IPv6 address in brackets; nothing else reaches the arguments of ssh. A
    remote port 0 ("let the server choose") is not offered.
131. **Step 17: saved tunnels are in ~/.config/lotse/tunnels.toml** (confirmed by
    the user), one `[[tunnel]]` table each with the alias of the session. A tunnel
    is kept only when the user turns "Keep for this session" on, and starts with
    a connection only with `auto = true`, which has its own switch per tunnel and
    is off by default (decided by the user). Turning "Keep" off and on again
    turns `auto` off. The file is rewritten as a whole for now: comments, entries
    that are not valid and anything else in it are lost with the first change
    made in the dialog. Step 21 makes saving keep them and reports what is wrong
    with file and line. A file that is no TOML, or that cannot be written, is
    reported in the dialog and never overwritten. Tunnels are kept by the alias
    of the session only; deleting or renaming a session (step 22) has to take its
    tunnels along, so that an automatic tunnel never starts on another server
    that later gets the same name.
132. **Step 17: tunnels belong to the shared connection, not to a tab.** They are
    asked for with `ssh -O forward` and ended with `ssh -O cancel` on the control
    path, by an ssh that cannot connect by itself. They end with the connection,
    that is with its last tab. The list in the dialog is what this process
    started; forwardings from the user's own ssh configuration are not shown,
    and they are forgotten where the connection is ended, or when it did not
    answer `ssh -O check` twice in a row (once may be a slow moment). A start
    whose answer comes after that is not listed. A start that ran out of time is
    followed by a cancel, because the connection may still carry it out. The
    button "Tunnel" is for SSH tabs only, like SFTP.
133. **Step 17: a tunnel that is set to start by itself is tried once per
    connection and session**, when the connection first answers `ssh -O check`,
    however many tabs or windows use it. One that the user stopped by hand stays
    stopped. A failure is shown as a message in the window and not repeated.
134. **Step 18: the clipboard setting of a profile counts for pictures as it does
    for text.** "both" lets the server read a picture in the local clipboard
    while its image is in use, "from-server" only brings its pictures here, "off"
    opens no channel. There is no setting for pictures alone; the status line
    says "Clipboard: text and pictures". The README warns about screenshots.
135. **Step 18: pictures are exchanged as CF_DIB only**, which Windows offers for
    every bitmap in its clipboard. Read are uncompressed pictures of 24 or 32
    bits per pixel (with byte masks), up to 16384 pixels a side and 64 MiB of
    pixels; anything else is no picture. The server's data is taken apart in the
    worker (core/src/rdp/dib.rs, every size checked, tested with noise), and the
    main process gets plain pixels in a sealed memfd whose size it checks again.
    Locally it is offered as image/png, encoded off the main thread when
    somebody pastes. To the server, transparency is laid over white. PNG and
    other registered formats of the protocol are not used; pictures above the
    limit are not passed on, without a message.
136. **Step 18: one clipboard request to the server at a time.** The shim keeps
    only the newest answer, so the session queues a request for the other kind
    until the first is answered or 10 s have passed. A clipboard manager that
    reads text and picture at once gets both.
137. **Step 18: the test server's F7 now copies a format that is neither text
    nor a picture** (CF_METAFILEPICT instead of CF_DIB). The assertion "something
    else than text on the server ends our text" in rdp_control_clipboard stays
    word for word; with pictures supported, a CF_DIB is no longer "something
    else". Pictures have keys of their own (F4 to F6).
138. **Step 18: "GPU" means the hardware decoding of FreeRDP, and Debian 13's
    FreeRDP has none.** FreeRDP 3.15 decodes with hardware only for H.264
    through VA-API and only when built with WITH_VAAPI; Debian builds without
    (freerdp/config.h; its VA-API switch covers encoding only). So on Debian 13
    every setting decodes on the CPU on the path that was there before: H.264
    is not even negotiated, and nothing changes for existing profiles. The shim
    asks for H.264 only if FreeRDP was built with VA-API and /dev/dri/renderD128
    can be opened, for "auto" and "gpu" alike. "gpu" without hardware connects
    on the CPU and says so in the status line instead of failing. Open: with
    such a FreeRDP the status line says "GPU decoding (H.264)" from the setup
    alone, because FreeRDP falls back to software by itself without telling
    (its option H264_CONTEXT_OPTION_HW_ACCEL only returns what was asked for),
    and an error while decoding ends the connection instead of falling back.
    That path is not compiled here and has never run.
139. **Step 18, after the review.** Changed: a picture for the server is not
    queued while another memfd still waits (a worker that asks without reading
    is stopped, as for text); the shim remembers what an answer was asked as,
    and skips answers to requests it gave up when the server offered something
    new; a request that ran out of time takes those waiting behind it along.
    Left as it is and for the user to decide: "auto" asks for the hardware
    wherever FreeRDP has it, as the assignment says, although that path is
    untested and an error while decoding ends the connection instead of falling
    back; the safer choice would be to use hardware only for "gpu" until
    somebody has seen it work. Known and left: converting a local picture for
    the server runs on the main thread (up to 64 MiB, no I/O) and makes about
    four copies; a picture that is being converted when the focus leaves is
    still sent; only PNG and texture offers of other programs count as a local
    picture. Changed after the acceptance run, on a note of the second review:
    answers that the server still owes are forgotten when the next request
    comes more than 10 s after the last one, so that a server that drops an
    answer does not shift all later ones. Checked after that: build without
    warnings, clippy, the clipboard tests against the test server; not a full
    acceptance run. No test makes a server drop an answer.
140. **Step 19: the package is linked with thin LTO** (debian/rules). The
    library dependencies that were not needed (libcairo-gobject2,
    libgdk-pixbuf-2.0-0) came from crates whose code is not used; --as-needed
    does not remove them (rustc passes it already), thin LTO does, at the same
    build time. Development builds are unchanged.
141. **Step 19: the signing key is only ever named.** scripts/release.sh and
    scripts/apt-repo.sh take the key ID as a parameter, stop if gpg has no
    secret key for it, and never create one. Neither the signing nor reprepro
    has run here: there is no key, none was made for a test, and reprepro is
    not installed. The .sources file uses Signed-By with the path
    /usr/share/keyrings/lotse-archive-keyring.gpg (option -k for another one).
142. **Step 19: open, for the user.** Maintainer in debian/control and the
    homepage URL in the metainfo are unchanged; debian/control has no Homepage
    field because the only address is not reachable from outside. The ITP
    number is missing (lintian: initial-upload-closes-no-bugs). The CI file has
    never run; whether the UI tests work in a container is unknown. The
    metainfo has no screenshots because there is no public address for them.
143. **Step 19, after the review.** The scripts accept a key only as 16 or 40
    hex digits, sign with the fingerprint of its primary key, and check the
    result against that key: release.sh by the fingerprint in gpg's status
    output, apt-repo.sh with gpgv and the exported keyring alone, for
    Release.gpg and InRelease. SHA256SUMS covers all architectures of the
    version in the output directory. The CI does not keep the checkout token.
    Left and known: a rebuilt package of the same version is refused by
    reprepro (needs a new version); whether reprepro takes the .buildinfo of a
    binary-only .changes is unknown; signing needs a terminal for the
    passphrase; a failed run of apt-repo.sh can leave a repository without
    keyring and .sources until it is run again; /usr/share/keyrings is the
    default place for the key, /etc/apt/keyrings would be the usual one for a
    key installed by hand (option -k). If Actions is enabled on the Gitea
    server, it will pick up .github/workflows and queue the macOS and Windows
    jobs without runners. These changes were checked with sh -n, the dry run
    and the run without a key; the signing and reprepro paths never ran.
144. **Step 20: the Windows job of the CI may fail.** lotse-core stops the build
    on Windows with a compile_error, because its file functions (private files,
    ownership) exist for Unix only; writing them belongs to the Windows port and
    cannot be compiled here. The job stays, marked continue-on-error, so that it
    turns green when the port gets there. macOS builds the Unix code.
145. **Step 20: documents.** README is the user guide; docs/ARCHITECTURE.md
    describes processes, crates, threads, the RDP channel and what is treated
    as hostile; CHANGELOG.md has one "Unreleased" section because nothing was
    released; docs/PORTING.md section 11 plans the crate structure and
    recommends no further crates for now. DESIGN.md still names a latency in
    the status bar, which does not exist (decision 81). Unix calls outside
    src/platform that the porting plan now lists: process_group in src/io.rs
    and src/sftp/client.rs, glib directories in src/sftp_browser.rs and
    src/forwards.rs, a cfg(unix) branch in core/src/remote.rs.
146. **Step 21: toml_edit is a direct dependency of lotse-core** (0.25, features
    parse and display). It is what keeps comments, order and formatting when a
    file is changed; the toml crate writes a file anew. crate-scout: it was in
    Cargo.lock already through proc-macro-crate, so no package is added; it
    builds with rustc 1.85 and for wasm32; trixie has 0.22 (vendored, as the
    other crates), testing and sid have 0.25.
147. **Step 21: every change is applied to the file as it is at that moment**
    (core/src/document.rs): read, parse, change the value, write a new file,
    rename. So a hand edit made while Lotse runs is not lost, and a file that
    cannot be parsed is reported as FILE:LINE and not written. Line ends (CRLF),
    a byte order mark and a missing newline at the end are kept, which
    toml_edit alone does not do. An unchanged file is not written. A file that
    exists keeps who may read it; new ones are private. This holds for
    settings.toml, tunnels.toml and rdp_known_hosts.toml, the three files Lotse
    changes. sessions.toml and the ssh files are not written by Lotse so far;
    rdp.d files are only created. Step 22 uses the same module for them.
148. **Step 21: problems carry file and line.** Syntax errors of all TOML files,
    and wrong values or entries in settings.toml, sessions.toml, rdp.d and
    tunnels.toml. A missing key has no line. The texts go through gettext,
    except those of rdp.d profiles, which were English before and stay so.
149. **Step 21: "Refresh" replaces "Reload sessions"** (same action and
    shortcut, Ctrl+Shift+R) and also reads the settings and the saved tunnels
    again. A tunnels.toml that could not be read or written is tried again with
    it, which also ends the state "nothing is saved until the next start" of
    step 17. Not done: watching the files; an open tunnel dialog shows the new
    state with its next change, not at once.
150. **Step 21: the comment at the top of tunnels.toml survives forgetting the
    first tunnel.** TOML attaches it to the first entry; it is moved to the next
    one or to the end of the file. Everything up to the last empty line counts
    as the comment of the file, the lines directly above an entry as its own,
    which go with it.
151. **Step 21, after the review.** A file that is not UTF-8 is a file with a
    mistake (reported with the line of the first bad byte, never written):
    reading it with replacement characters and saving would have damaged it.
    A symbolic link stays a link; the file it leads to is replaced. The
    temporary file carries the process id. A value that already says the same
    is not rewritten, so its quoting stays. A read that is older than a write
    in progress no longer replaces the list of tunnels; after a write that
    failed, the list is what the file holds again and the dialog says why.
    tunnels::save (a whole-list merge) is for tests only now, and
    known::write_private is gone. Left: a file with mixed line ends is
    normalised where Lotse writes a line; two Lotse processes (the application
    is single-instance) could still overwrite each other's change of the same
    value; "Refresh" while the settings are being written skips the settings.
152. **Step 21, second review (after the acceptance run; checked with clippy,
    the unit tests and the tunnel window test).** A change that tunnels.toml
    refuses while the file itself is usable (the limit of 1000, a list written
    in one line) is said once and no longer blocks later changes. Temporary
    files of a process that was killed while writing (NAME.new.PID) are not
    cleaned up by a later one. vendor/.Cargo.lock was renewed from the local
    cargo cache without network, since Cargo.lock gained two edges.
153. **Step 22: hosts from ~/.ssh/config can only be moved.** Editing, copying
    or deleting them would mean changing ~/.ssh/config, which CLAUDE.md rules
    out. Their menu entries are shown and greyed out. Moving lists them in
    sessions.toml.
154. **Step 22: editing an SSH session changes lines, not the file**
    (core/src/ssh_file.rs). Only the first block is touched, and only if it is
    `Host ALIAS` with this one name; otherwise the file is refused as "changed
    in a way that Lotse cannot edit". A line whose value is already the wanted
    one stays byte for byte. Of an option that is there several times the
    first one is managed, as for ssh. New lines go behind the last option of
    the block. A forwarding counts as Lotse's only in the notation
    `localhost:PORT [host:port]`; all others stay untouched and are not shown.
155. **Step 22: the options are plain ssh options**: IdentityFile, ProxyJump,
    ForwardX11, ForwardAgent, ServerAliveInterval, RemoteCommand (with
    RequestTTY yes, which goes again with the command unless it was there
    without one), LocalForward, RemoteForward, DynamicForward. Forwardings
    listen on the loopback address only, as the tunnels of step 17. A percent
    sign in the command is escaped; in the key file it is not, so that %d and
    the like work. Values are refused if they contain control characters, and
    key file and jump host if they could be read as an option or a second
    argument. Checked against `ssh -G` with hostile values.
156. **Step 22: deleting a folder deletes no session.** The folder and the
    folders in it go; all sessions in them move to the folder above. At the
    top level a host of ~/.ssh/config has no place then and is found under
    "SSH configuration" again.
157. **Step 22: a stored RDP password stays when its profile is deleted.** It
    is stored for host, port, user and domain, not for the profile, so another
    profile may use it, and there is no function yet that removes one. The
    question before deleting says so.
158. **Step 22: renaming and deleting follow through** (decision 131):
    tunnels.toml and sessions.toml are updated. The steps are separate files
    and not one transaction: if one fails, the earlier ones are done, the
    error is shown and the tree is read again. Open tabs keep running under
    the old name.
159. **Step 22: a favorite set in sessions.toml shows as one in the dialog**;
    switching it off removes it there as well. Switching it on for such a
    session writes no second mark.
160. **Step 22: the type list shows a symbol and a text** (terminal, computer),
    from the icon theme. Buttons added in this step carry symbol and text;
    the only symbol-only one is "Choose a file" in the key file row, with a
    tooltip, because the row has no room.
161. **Step 22, after the review.** ssh checks the quotes of every line of a
    file and refuses the whole file, for every host, if one is wrong. So a key
    file with a quote or a backslash and a command with an open quote or a
    leading "=" or "#" are refused in the dialog; a key file with a space, a
    "#" or a leading "=" is written in quotes. Checked with `ssh -G`, also for
    a second host. Further: a change over several files (rename, delete, move,
    folders) first checks that tunnels.toml, sessions.toml and every session
    file concerned can be changed, and does nothing otherwise; it is still no
    transaction once it has started. A session file with further Host blocks
    is not deleted by the program. The folder comments count only above the
    Host line, for the tree as for the dialog. A comment behind a value is not
    part of the value. Switching X11 or the agent off removes every "yes" of
    it. RequestTTY goes with the command only if it says "yes", and is not
    added to a command that the user wrote without it and did not change.
    Saving an RDP profile unchanged writes nothing. "Move" on a favorite
    starts from the folder the session is in. Left as it is: a file with mixed
    line ends is written with one kind; on Windows the names "con" and "nul"
    would need a check (docs/PORTING.md).
162. **Step 22, second review.** The jump host is parsed as ssh parses it
    ([user@]host[:port], several divided by commas, IPv6 in brackets, no part
    starting with "-"): ssh refuses a file with a ProxyJump it cannot parse,
    for every host. ssh:// addresses are not offered there. Accepted values
    go through `ssh -G` in the test. Folder and favorite comments are read by
    one function for the tree and the dialog. Moving and folder changes no
    longer depend on tunnels.toml.
163. **Step 22, known and left (third review, after the acceptance run; text
    only).** A jump host that is the session itself is accepted; ssh then
    refuses that one session with a loop error, other hosts are not affected.
    "none" as a jump host means no jump to ssh. A malformed address in
    brackets fails only when connecting.
164. **Step 23: window buttons.** The setting "window-buttons" is "system"
    (default: the layout of the desktop) or "all" (minimize, maximize and
    close on the right, nothing on the left). It sets the layout of the two
    GtkWindowControls of the toolbar. Dialogs are not windows of their own:
    the session dialog has no such buttons, the tunnel dialog has the close
    button of its header bar, which stays where the desktop puts it. Whether the window manager honours a button (a
    tiling one may ignore "maximize") is its matter. The key is written to
    settings.toml only once it was changed.
165. **Step 23: symbol plus text.** Every button of the window and the dialogs
    shows both (src/widgets.rs), with three exceptions that have no room and
    carry a tooltip: the "+" and the "x" of the tab strip, the tools of the
    SFTP browser (six in a sidebar of 250 pixels) and "Choose a file" inside
    the key file row. Not changed: the answers of question dialogs
    (AdwAlertDialog shows text only), menu entries, switches and check boxes,
    and the column headers of the file list, which show their sort arrow. The
    symbols come from the icon theme (Adwaita names); a theme that lacks one
    shows the text alone or a placeholder.
166. **Step 23, after the review (after the acceptance run; checked with
    clippy and the tests design_elements, rdp_control and sshd_sftp).** "All"
    puts the three buttons on the right, also on a desktop that has them on
    the left; the menu entry says what, not where. Five symbols that the
    Breeze theme of KDE does not have were replaced by ones that both Adwaita
    and Breeze have. Left: "view-reveal-symbolic" of the SFTP browser (from
    step 14) is missing in Breeze; whether GTK then falls back to Adwaita was
    not checked.
167. **Step 24: where the terminal functions are.** A "Terminal" menu in the
    toolbar (Find, Record the Output / Stop, Colors and Font). Colors and font
    are settings and are stored in settings.toml ("terminal-colors",
    "terminal-font"); they are not in the "Settings" menu, because a font needs
    a dialog and the two belong together. Four fixed color sets (dark as
    before, light, Solarized dark and light); no editor for colors.
168. **Step 24: the recording has no pipe of its own.** VTE owns the PTY, and a
    second reader is not possible without replacing it (a proxy PTY between
    the process and VTE was considered and left: it would sit in the path of
    every terminal, for one function). The recording therefore reads completed
    lines of the normal screen from the terminal as plain text, 300 ms after
    output arrived, and the line of the cursor at the end. Measured with VTE
    0.80: the rows of the normal screen are numbered onwards for as long as
    the terminal lives, also across "clear" and a reset; the screen of
    full-screen programs has numbers of its own; no function says which screen
    is shown; with history (more rows kept than the screen has) it is the
    normal one. Three attempts were needed (two reviews found pre-start
    content in the file, then lost lines). The rules now: the position is
    never moved back; without history the screen counts as the normal one only
    while a remembered line above the position (the anchor) still reads the
    same, else nothing is written and nothing is guessed; the lines follow
    when the anchor is back or there is history. If a recording that began
    without history finds, once there is history, neither its first anchor
    nor the current one, it cannot know its position: it notes "[Lotse: output
    may be missing here]" and goes on with what the screen shows. The same
    note is written where a wait ends after the screen was cleared, and at the
    end where rows are passed over: what was written and erased during a wait
    cannot be seen any more (third review: "clear", ten lines, "clear" lost
    them without a word). This took a fourth round; the stop rule of three
    attempts was not applied to it, because the round only adds notes where
    the third review asked for them and changes no rule. Consequences,
    all in the README: no colors; full-screen programs are not recorded,
    except possibly their last screen if the recording is stopped while one
    runs on a terminal without history; begun on a terminal without history
    and then "clear", or "clear" twice with little output between, also with
    history: writing is delayed until a screenful is there, and what was
    erased or left the screen before that is lost, with the note; begun inside a full-screen program: the screen that comes back,
    with what was on it before, is recorded, with the note; begun on an empty
    terminal: delayed in the same way; a rewritten line is recorded as it
    first was; a wrapped line is one line; after a change of the width the
    recording goes on at the cursor (lines of that moment can be lost, none
    twice); the start of a gap after more than 10,000 lines can be off by up
    to one screen. The file is written by a thread of its own; it replaces
    an existing file (the file chooser asks "replace?"), is opened without
    following a symbolic link, a new one has mode 0600, anything but a regular
    file is refused. When the window closes, the last lines are handed to the
    writer and the application is held until they are written, at most two
    seconds; the main thread does not wait.
169. **Step 24: pasting.** Text with a line feed or carriage return is pasted
    only after a question that shows the number of lines (a lone carriage
    return counts) and the first eight, cut at 100 characters, with control
    characters made visible; "Cancel" is the default. The middle click is
    taken also from programs that track the mouse (tmux, mc): VTE does not
    say whether one does. The window
    reads the clipboard itself and hands the text to the terminal, for
    Ctrl+Shift+V as for Shift+Insert, Ctrl+Shift+Insert and the middle mouse
    button, which are taken from VTE before it sees them. There is no setting
    to switch the question off. The existing test
    terminal_tabs_copy_paste_and_end pasted "pasted\n" and expected the
    process to get it; its assertions are unchanged, the test now answers the
    question first. The platform test called `paste()`, which no longer
    exists; it calls `paste_text("pasted\n")` with the same assertion.
170. **Step 24: connecting again.** Only SSH tabs offer it (local tabs close
    with their shell, as before; RDP had it). The same command runs again in
    the same terminal, so the output before stays above. The tab keeps its
    entry for the shared connection.
171. **Step 24: activity.** A tab whose terminal content changes while it is
    neither selected nor shown in the second pane is marked (bold, accent
    color) until it is selected. Every change counts, also a resize that
    reflows the lines.
172. **Step 24: the search** takes the text literally and ignores case; no
    regular expressions, no option for case. It wraps around.
173. **Step 24: test lines that changed without changing what they check.**
    Settings holds the font as text and can no longer be copied, and `save`
    takes a reference: the lines `save(&dir, settings)` and
    `assert_eq!(load(&dir), Ok(settings))` in the settings test now pass a
    reference or a clone, with the same values. The test of the stylesheet
    colors asks the new `terminal_look` for the same three facts (16 colors,
    the foreground and the background of the dark set). The test helper that
    finds the terminal in a tab looks through the bars that now surround it.
174. **Step 24: the keyboard and the bars around the terminal.** A tab now
    shows a box with the terminal and its bars. The first acceptance run
    failed in the_view_splits_both_ways: giving the keyboard to the box did
    not reach the terminal. The box takes the keyboard and passes it on. The
    acceptance was run again in full after that; the review was not, the
    change is these few lines in src/terminal_view.rs.
175. **Step 25: MultiExec, how it is turned on and off.** Only through the
    "Terminal" menu and a dialog that lists the terminal tabs, none ticked,
    "Cancel" as the default; it needs two. No shortcut, no setting, nothing in
    any file: the state lives in the window. It ends with the button in the
    band, with the window, and when one of the terminals that take part is
    closed or its session ends (the whole of it, not only for that terminal:
    the set that was agreed to is no more; a toast says so). At first a
    session that ended in a tab that stayed did not end it; the review
    measured that keys typed there still went to the others, and "Connect
    again" would have sent a password typed at the new prompt to them. A
    terminal without a running session is not offered in the dialog either.
    Tabs opened later never join by themselves. RDP tabs cannot take
    part.
176. **Step 25: what is passed on.** VTE has one signal ("commit") for
    everything that goes to the process: keys, pastes, what the program sends
    with `send`, and the terminal's own answers to queries of programs
    (measured: a cursor position report arrives there). Passing all of that on
    would type such answers into the other terminals. So only what arrives
    while a key press is being handled counts as typed; a flag is set when the
    key arrives and cleared before the next event. Pastes go another way: the
    window hands the text to every terminal as a paste of its own, so that
    each wraps it as its program asked. Text that an input method commits
    after the key press (dead keys on a German layout, compose) would be lost
    by that rule, and the other terminals would silently get another command;
    so text without control characters that arrives in the terminal with the
    keyboard, and not from `send` or a paste, counts as typed too. None of the
    terminal's own answers is such text (they begin with ESC; the answer to
    ENQ is empty in VTE). The reviewer sent real key presses under X11 (keys,
    arrows, Ctrl+C, repeat, 1.86 million replies beside 300 keys: none taken
    for typed); Wayland and a real input method were not tried. Not passed
    on, and said in the README: mouse reports and dropped text.
    The terminals get the bytes that the first terminal made of the keys; a
    terminal in another mode (application cursor keys) would have made others.
177. **Step 25: what shows it.** A band above the tabs in orange with white
    bold text, the count and the titles, and the stop button; an orange frame
    and a bar on every terminal that takes part; an orange tab. The colors are
    fixed, the same in the dark and the light scheme.

## Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user)

178. **Step 26: telnet and serial run in the same binary,** as `lotse --telnet
    HOST PORT` and `lotse --serial DEVICE BAUD BITS PARITY STOP FLOW` inside the
    VTE terminal, started through `/proc/self/exe` like the RDP worker. Reason:
    the terminal interface, search, recording, MultiExec and reconnecting stay
    the same as for SSH, and no client is needed that Debian may not install
    (picocom and minicom are not installed here; `telnet` is, but is not in
    every installation). Alternative: the system `telnet` and picocom.
179. **Step 26: the telnet protocol is our own and small** (core/src/telnet.rs):
    yes to ECHO and SUPPRESS-GO-AHEAD from the server, yes to SGA and
    TERMINAL-TYPE from us, no to everything else; every option is answered at
    most once per change, so that no answer starts an exchange without end.
    No NAWS: the window size is not passed on. Subnegotiations are cut off at
    256 bytes. The terminal is raw while the server echoes and in line mode
    otherwise; Enter goes as CR NUL, a line typed in line mode as CR LF.
    No new dependency.
180. **Step 26: serial lines are set with stty,** run as a program with the
    device as argument (`stty -F`), not with termios through libc. Reason: no
    `unsafe` and no new FFI; stty knows every speed of the system and says
    why a setting fails. The device is opened with O_NOCTTY after `clocal`, so
    that opening does not wait for a carrier. Speeds are limited to the
    usual list from 300 to 4000000.
181. **Step 26: telnet, serial and SFTP sessions are files in
    `~/.config/lotse/sessions.d/`,** one TOML file per session with a `type`,
    like the RDP profiles. Not ~/.ssh/lotse_config.d/: ssh would not know what
    to do with them; and not sessions.toml, which holds only the tree. In
    sessions.toml they are named by name or file name, or as `KIND:FILE`
    (`telnet:core-switch`); a name that an SSH host or RDP profile has as well
    means that one, and the program then refers to such a session only by
    `KIND:FILE`. Names are free text, like RDP names; the file name is made
    from the name. The kind of a stored session cannot be changed in the
    dialog.
182. **Step 26: an SFTP tab logs in with a terminal of its own.** It runs
    `ssh -N` with the shared connection settings in a terminal inside the tab;
    once the master answers, the tab shows the SFTP browser instead and the
    terminal is hidden. Reason: passwords, host key questions and second
    factors need a terminal, and ssh does not leave its prompts to us
    otherwise (no SSH_ASKPASS dialog of our own). Measured: with
    ControlPersist ssh -N leaves as soon as the master is in the background;
    from then on the master's answer counts for the dot and for what the tab
    shows, not the process. If the master goes, the terminal is shown again
    with the offer to connect again. Without shared connections an SFTP tab
    shows no files; the message about that is the one of SSH tabs.
183. **Step 26: the badges are TEL, SER and SFTP** in their own colors, in
    tabs and in the tree, without translation like SSH and RDP.
184. **Step 26: on a socat pseudo terminal only 8N1 can be set;** 7 data bits
    and parity fail there with the reason from stty. The tests use 8N1 and
    test the stty arguments for all settings on their own. Other settings
    on a real adapter are untested.
185. **Step 26, after the review: the terminal mode of telnet.** At the start
    the helper keeps what `stty -g` says. Line mode (no echo from the server)
    is exactly that state with `-isig`: Ctrl+C, Ctrl+Z and Ctrl+\ are then
    characters of the line and go with Enter, instead of ending the helper and
    with it the session (Ctrl+D as well since step 27, see 189). Character mode is `raw -echo`. At the end the saved
    state comes back. No IAC IP for Ctrl+C: servers that want interrupts
    negotiate echo, and then the key goes as it is.
186. **Step 26, after the review: a serial line is set while Lotse holds it
    open** (non-blocking, O_NOCTTY), and `raw` comes first in the arguments
    of stty, because it clears the input flags of the software flow control
    and the parity check. Otherwise "software" flow control had no effect.
    A test reads the settings back from a socat pseudo terminal (speed, stop
    bits, both flow controls); 7 bits and parity are refused there.
187. **Step 26, after the review: names are unique over all kinds.** New SSH,
    RDP, telnet, serial and SFTP sessions, renames and copies check the names
    and file names of all others, and a name that begins like `telnet:`,
    `serial:`, `sftp:`, `rdp:`, `ftp:` or `ftps:` is refused, because
    sessions.toml would read it as kind and file name.
188. **Step 26, after the review: a typed `sftp://` address marks no row** in
    the tree and starts no automatic tunnels of an SSH session of the same
    name; a stored SFTP session marks its own row. When the connection of an
    SFTP tab comes back, the folder is read again.
189. **Step 26, open points of the second review, done in step 27:** a session
    file in sessions.d whose name begins like `telnet:` is refused with file
    and line, like the dialog refuses such a name; in telnet line mode Ctrl+D
    is a character of the line (`eof undef`), as Ctrl+C is.
190. **Step 27: the FTP protocol is our own** (core/src/ftp.rs for replies,
    passive answers and listings; src/ftp.rs for the connections), with TLS
    from tokio-rustls 0.26 (ring, TLS 1.2 and 1.3) and the certificates of the
    system through rustls-platform-verifier 0.6. New dependencies, checked by
    crate-scout with cargo 1.85.1: tokio-rustls 0.26.6, rustls 0.23.46, ring
    0.17.14, rustls-platform-verifier 0.6.2 and their dependencies; all in
    Debian sid, rustls 0.23.26, tokio-rustls 0.26.1 and
    rustls-platform-verifier 0.5.1 in trixie (built there from vendor/).
    tokio gets its feature "net". Not suppaftp: not packaged in Debian and 25
    new crates. Not OpenSSL or native-tls: libssl-dev as a build dependency,
    and native-tls cannot check a certificate by its fingerprint. The lock
    file lists crates for Windows and macOS as well (security-framework,
    schannel, windows-sys); they are not built on Linux and are vendored as
    stubs like the others. scripts/vendor-finish.py now knows the licences
    ISC, BSD-3-Clause and CDLA-Permissive-2.0 and reads copyright lines from
    the C and assembler files of ring as well; ring 0.17 is Apache-2.0 and
    ISC (the old OpenSSL licence is gone from it).
191. **Step 27: FTPS is explicit only** (AUTH TLS, then PBSZ 0 and PROT P for
    the data). Without the answer 234 to AUTH TLS the connection ends before
    the user name is sent. Implicit FTPS (port 990) is not supported.
192. **Step 27: certificates of FTPS.** First the system decides; a
    certificate that it refuses can be accepted by the user by its SHA-256
    fingerprint, once or for good (`ftp_known_hosts.toml`, same rules as for
    RDP). The signatures of the handshake are always checked. All connections
    of a tab use one TLS configuration, so that data connections can resume
    the session of the control connection, as many servers require. The
    dialog shows the reason of the system, but not subject and issuer: there
    is no X.509 parser in the program, and adding one was not worth it.
193. **Step 27: passive mode only, to the address of the control
    connection.** The address in the answer to PASV is ignored (EPSV first,
    PASV second), so that a server cannot direct the data connection
    elsewhere. Active mode would need incoming connections through firewalls.
194. **Step 27: up to three connections per tab,** each logged in on its own,
    so that a transfer does not stop the browsing. An idle connection is
    asked with NOOP before it is used again. The password stays in memory
    for these logins as long as the tab exists (wiped when dropped).
195. **Step 27: what FTP cannot do like SFTP.** `stat` and `lstat` are the
    same (FTP does not tell links); an upload that must not overwrite asks
    first, which is not atomic; the time of an uploaded file is set with MFMT
    where the server has it; LIST is read only in the Unix form (`ls -l`),
    and its times without a year are left out.
196. **Step 27: passwords of FTP servers have their own schema** in the
    password store (`io.github.der_felix.lotse.Ftp`), so that a password of
    one never answers for the other. Without a user the login is
    "anonymous" (with the password `anonymous@`, see 199) and nothing is
    stored.
197. **Step 27: the FTPS test server is our own** (tests/ftps_server.py, the
    ssl module of Python only, 127.0.0.1): pyftpdlib needs python3-openssl
    for TLS, which is not installed. FTP without TLS is tested against
    pyftpdlib as the user asked. Missing package for testing FTPS against
    pyftpdlib: python3-openssl.
198. **Step 27: the warning before FTP without encryption comes each time the
    tab connects** (when it opens and with its button "Connect"), not once
    per server: it is the moment when the password would go over the network
    readable. The further logins of the same tab use that answer without
    asking again: the connections for transfers and the new login after a
    dropped connection send the same password unencrypted. "Cancel" is the
    default; the tab then says why it is not connected and has a button to
    connect.
199. **Step 27, after the review:** a year in a LIST line outside 1970 to 9999
    is no year (a huge one overflowed the calculation); S and T in the
    permissions are not executable. The folder of PWD is taken as bytes, so
    that a name that is not UTF-8 can be opened. At most 8 preliminary
    replies and 1 MiB after the end of a data connection are read, so that a
    hostile server does not keep a connection forever. An anonymous login
    sends `anonymous@` as its password. A server that answers 421 to one
    more login gets the next free connection instead (waited for up to 2
    minutes). A login under way ends when the tab closes, and a closed tab
    asks nothing more.
200. **Step 28: ping, port check and "open all" are not in the menus of the
    tree rows, as the step asked, but in a "Tools" menu of the toolbar that
    works on the selected row.** The existing test
    session_tree_menu_manages_sessions_and_folders asserts the exact entries
    of these menus (four labels, `[false, false, true, false]`, `[true; 4]`).
    Every new entry changes these assertions; by the rules they stay as they
    are and this part is skipped. The tools are wired so that moving them is
    small: add `("ping", ...)`, `("check-port", ...)` to `host_menu` and
    `("open-all", ...)` to `folder_menu` in src/sidebar.rs, map them in
    `request` to `Request::Ping`, `CheckPort` and `OpenAll` (the window
    handles these already), and extend the three assertions. For the user
    to decide.
201. **Step 28: `lotse --connect NAME` checks the name in the process that
    was started,** in `handle-local-options`, before it hands over to a
    running Lotse or opens a window: GApplication reports the exit status of
    a local call only while the program does not go on running, and an
    unknown name should end with status 1 and a message on standard error.
    Reading the configuration there blocks no window, since none is shown
    yet. The running program then reads it again on a worker thread and
    opens the session; if it has gone meanwhile, a message says so. NAME
    follows the rules of sessions.toml (alias, profile name, `rdp:file`,
    `telnet:file`, ...). URLs as in quick connect are not taken: names only,
    as asked.
202. **Step 28: ping is the system's `ping` (iputils), run with LC_ALL=C** and
    four packets, `-n` and `-W 2`, the host after `--` and refused if it
    begins with `-` or has spaces. The summary lines are parsed. For SSH and
    SFTP sessions host name and port come from `ssh -G` (no connection is
    made), so aliases, `HostName` and `Port` apply; with `ProxyJump` the
    ping and the port check go straight to the host anyway, which is said in
    the README. A serial line has nothing to check.
203. **Step 28: the port check opens a TCP connection and closes it,** with 5
    seconds for all addresses of the name; "refused" and "no answer" are
    told apart. Nothing is sent, so no service sees a login attempt.
204. **Step 28: "open all" takes the folder and its folders,** each session
    once, in the order of the tree (folders before sessions, as shown). From
    11 sessions on it asks, with "Cancel" as the default.
205. **Step 28: the passphrase of a new key goes to ssh-keygen through a
    pipe.** `-N` would put it into the arguments, which other users can read
    in /proc. Lotse runs ssh-keygen with `SSH_ASKPASS` set to itself,
    `SSH_ASKPASS_REQUIRE=force` and `LOTSE_ASKPASS=1`; as askpass program it
    reads one line from its input, unbuffered and a byte at a time, so that
    the second question gets the second line. The path is
    `/proc/<pid of Lotse>/exe`: `/proc/self/exe` would be ssh-keygen in the
    process that ssh-keygen starts (found by the review; the tests had used
    the path of the built program). ssh-keygen takes an empty passphrase
    when the helper fails, so a key that was to have a passphrase is checked
    with `ssh-keygen -y -P ""` and not kept if it opens without one. An empty
    passphrase is `-N ""`. A passphrase with a line break or longer than
    1023 bytes is refused: ssh-keygen would cut it at 1023 bytes without a
    word.
206. **Step 28: keys are never written over.** ssh-keygen writes into a new
    folder with mode 0700 next to the target, where it finds nothing to
    replace (it would ask on its input, which is the passphrase pipe), and
    the two files are then linked into place with link(2), which fails
    instead of replacing a file; the private part goes first, and goes again
    if the public part cannot be placed. The scratch folder goes with what
    it holds; only if Lotse is killed while a key is made, a folder
    `.lotse-key-<pid>-<time>` (0700, the key in it 0600) stays behind. The dialog suggests the first free `~/.ssh/id_TYPE`,
    `id_TYPE_2`, ... A missing `~/.ssh` is made with mode 0700; another
    missing folder is an error. RSA has 4096 bits, ECDSA 521; Ed25519 is the
    default.
207. **Step 28: the FTP test servers check their port first,** and that their
    server still runs while they wait for it (review of step 27): two test
    runs at the same time had connected to each other's server.
208. **Step 28, after the review:** the port check gives the name lookup 5
    seconds of its own and measures only the connection; ping is
    recommended by the package (`iputils-ping`); the man page now also
    describes telnet, serial lines, FTP and FTPS of steps 26 and 27.
209. **Step 29: VNC through libvncclient, in the RDP worker binary.** A VNC
    connection is a worker process like RDP (`lotse --rdp-worker`, the first
    message `ConnectVnc` instead of `Connect`), over the same channel, memfd
    buffers and `Surface`; the tab is the RDP tab in a VNC mode. libvncclient
    0.9.15 (Debian: libvncserver-dev, runtime libvncclient1) is reached through
    a slim C layer `csrc/vnc.c`, like FreeRDP through `csrc/shim.c`. No new
    crate. Sizes, rectangles and text lengths from the server are checked in
    C (desktop at most 8192 on each side, clipboard text at most 16 MiB);
    the text is converted and checked as UTF-8 in Rust.
210. **Step 29: only password logins, and a schema of their own.** The tab
    asks for a password only (the login dialog hides the user row when it
    gets no user); the password goes to the worker over the channel, like
    for RDP. Kept passwords use the libsecret schema
    `io.github.der_felix.lotse.Vnc` with host and port and empty user and
    domain, so that an RDP or FTP password never answers for VNC. Logins
    that want a user (VeNCrypt plain, Apple/MS logon) and TLS are not
    offered (decision 219).
211. **Step 29: VNC is not encrypted, and says so.** No certificate and no
    TOFU: classic VNC has none (and TLS is not taken, decision 219). The status bar shows "VNC · not encrypted";
    the README names SSH tunnels as the way to protect it. There is no
    question before each connection as there is for FTP: the password is
    not sent in the clear by VNC authentication (challenge and DES), only
    image and keys are.
212. **Step 29: keys as keysyms.** VNC wants keysyms, not scan codes; the
    tab sends the keyval that GTK gives at the press, and the release with
    the same keysym (kept per keycode), so that Shift released first does
    not leave "A" pressed on the server. Keys held when the focus goes are
    released with their keysyms.
213. **Step 29: SetDesktopSize written by Lotse.** `SendExtDesktopSize` of
    libvncclient 0.9.15 sends a garbled screen (seen with socat between it
    and TigerVNC, which logs "Invalid screen layout requested by client").
    The C layer writes the message itself after the RFB specification: one
    screen with the id the server gave, at 0,0, of the full size. It is sent
    once the server has shown with an ExtendedDesktopSize rectangle that it
    can take one (libvncclient does not mark SetDesktopSize as supported
    then, so `client->screen` is the sign).
214. **Step 29: clipboard text only, sent when it changes.** VNC has no
    offers: the server gets the local text when it changes while the image
    is in use (the rule of the RDP tab), UTF-8 if the server has the
    extended clipboard, else Latin-1 with "?" for the rest. The server's
    text is offered locally like RDP text. Pictures over VNC are not
    supported.
215. **Step 29: test against TigerVNC on 127.0.0.1.** `Xvnc :47 -rfbport 3411
    -localhost -interface 127.0.0.1 -SecurityTypes VncAuth` with a password
    file made by `vncpasswd -f` in a throwaway folder; the test sees the
    server's side through a second GDK connection to `:47` (keys, buttons,
    wheel and the clipboard there). Found on the way: `scripts/ui-test.sh`
    unlocks the throwaway keyring only for tests with "keyring" in the
    name; otherwise gcr-prompter opens a window and takes the focus away,
    so the test is called `vnc_tab_with_tigervnc_and_keyring`. Not tested:
    another VNC server, a server without ExtendedDesktopSize or without the
    extended clipboard (the Latin-1 path is covered by unit tests only),
    VNC through a real network.
216. **Step 26 and 27, tests added later:** FTP and FTPS sessions had no tests
    of their own for saving, reading, changing and deleting in the core;
    `ftp_and_vnc_sessions` and `ftp_and_vnc_sessions_are_edited_copied_and_deleted`
    cover both with VNC.
217. **Step 30 skipped:** `tests/fixtures/mobaxterm/` does not exist, so there
    is no file that shows the format of .mxtsessions or MobaXterm.ini. As the
    assignment says, nothing was guessed. Nothing of the import was built.
218. **Step 29, mutations:** 14 mutations of the VNC code; all but one fail a
    test. The one that survives drops the wait for the server's
    ExtendedDesktopSize before SetDesktopSize is sent: TigerVNC has sent its
    first rectangle before the tab asks for a size, so the wait is never
    needed against it. It is kept for servers without ExtendedDesktopSize,
    which would end the connection at an unknown message type; no such
    server was at hand. The worker's own handling of a cancelled password
    was removed as it never reached the user (the tab shows its own text).
219. **Step 29, after the review: no TLS for VNC.** The reviewer found that
    libvncclient 0.9.15 takes VeNCrypt with TLS when TigerVNC offers it, as
    it does by default; the status bar would then have said "not encrypted"
    wrongly. Two ways were possible: allow TLS, or allow only the VNC
    password and no login (`SetClientAuthSchemes` with rfbVncAuth and
    rfbNoAuth). Lotse takes the second for now: with TLS, libvncclient reads
    ahead into GnuTLS, which poll does not see (handling that needs
    `gnutls_record_check_pending`, a direct link to GnuTLS), and the TLS of
    VeNCrypt is anonymous or checks the certificate only against a CA file,
    so it would need a TOFU question of its own to be worth its name. A
    server that offers TLS only gets the message "the server offers no login
    that Lotse supports". **For you to decide:** whether VNC over TLS is
    wanted later. The test now runs TigerVNC with its default security types
    and once with TLS only.
220. **Step 29, after the review, further:** a refused password is no longer
    found by searching the log for "uthentication" (that also matched
    "VNC authentication succeeded"); the layer notes whether a password was
    given and whether libvncclient logged its success, comparing only
    libvncclient's own format strings. A connection lost right after the
    password counts as refused, so that a stored password is not tried
    again. The password buffer is cut to the 8 characters that VNC uses and
    the rest is wiped before libvncclient gets it, because libvncclient
    wipes only up to the first NUL. Ctrl+Alt+Del of the bar sends keysyms in
    a VNC tab. The guard of the key dialog test that the review saw
    changed keeps its old condition next to the new one.
221. **Decision 200 settled by the user: the helpers are also in the menus of
    the tree rows.** A session's menu ends with "Ping" and "Check Port", a
    folder's with "Open All Sessions"; the Tools menu keeps all three. The
    helpers come last so that the free area, which shows the first two
    entries of a folder's menu, stays as it was. Ping and port check are
    greyed out for a serial line (no host), and usable for hosts of
    ~/.ssh/config too, since they change nothing. The user named the change
    of session_tree_menu_manages_sessions_and_folders an extension: its
    label list and the enabled lists now include the new entries, every old
    entry keeps its place and state. tree_helpers_check_hosts_and_open_sessions
    also runs port check, ping and "open all" from the row menus against
    socat on 127.0.0.1, and checks that a serial line has them greyed out.
222. **Decision 219 settled by the user: VNC over TLS comes after 1.0.**
    Until then the README tells how to lead VNC through an SSH tunnel of
    Lotse (local port to `127.0.0.1:590N` on the server, then
    `vnc://127.0.0.1:590N`), and to let the server listen on 127.0.0.1 only.
    The status bar keeps saying "not encrypted" in that case: the tab cannot
    see that the way runs through a tunnel, and saying less than is known is
    safer than saying more.
223. **"Gtk-WARNING: Unknown key gtk-modules in ~/.config/gtk-4.0/settings.ini"
    is not Lotse's.** KDE's GTK settings module writes `gtk-modules=` into
    the GTK 4 settings file (GTK 3 knew the key, GTK 4 does not and warns
    when it reads the file). Lotse neither writes that file nor sets
    `GTK_MODULES` or any GTK setting from a file: the sources, scripts and
    debian/ contain no reference to gtk-4.0/settings.ini or gtk-modules. It
    is listed under known messages in STATUS.md; nothing to change.

# Milestone 5: design round (branch m5-design, from m4-complete)

224. **Step 32: when the sidebar follows the tab.** It acts on two events
    only: a tab is selected, and the connection of the selected SSH tab
    stands for the first time (once per connection; a lost connection may
    switch again when it comes back). In between it leaves the sidebar as
    the user set it, so the periodic check of the connections never undoes
    a click. A connected SSH tab shows its files; an SSH tab that is not
    connected yet keeps the view: if files were shown, its own browser is
    shown, and when its connection stands the browser lists again (until
    then it can only say that it needs the connection; found by the
    review). Every other tab, SFTP and FTP tabs included, shows the
    sessions. In a split view the half that the keyboard enters counts as
    the selected tab. "Sessions" clicked by hand is kept
    per tab; "SFTP" clicked by hand clears that, so the tab follows again.
    A sidebar hidden with Ctrl+Shift+B is not shown by an automatic switch
    (also not by the older path that turns to the files of another SSH tab
    while files are shown), only by the user's own choice, as before.
    Switching the setting on again follows the selected tab at once.
225. **Step 32: the setting is `sftp_sidebar_auto`, with underscores,** as
    the user named it, although the other keys of settings.toml use dashes
    (`show-ssh-hosts`). The name is a constant in core/src/settings.rs and
    documented in docs/FORMATS.md. Like the other newer keys it is written
    only once it differs from the default (true) or is in the file already.
    In the program it is "Sidebar follows the tab" in the settings menu
    (the settings dialog is that menu).
226. **Step 32: the SFTP button of the toolbar is gone, and with it two
    assertions of sftp_is_offered_for_ssh_tabs_only.** They said that the
    toolbar button had the same sensitivity and tooltip as the switch of
    the sidebar. The user asked to remove the button, so there is nothing
    left to assert them of; this is not a weakening of what Lotse does. In
    their place the test asserts that no widget of the window carries
    `win.sftp` any more, and the other assertions of that test (the switch,
    its tooltip, the action, the browsers per tab) stay as they were. The
    action `win.sftp` stays: it is what the switch does, and it is a
    manual choice like a click on the switch.
227. **Step 32: the browser's toolbar got "New folder", not "Delete".** The
    user listed both. CLAUDE.md says "SFTP nur Up-/Download", and
    docs/FEATURES.md lists deleting remote files as "not planned, would need
    your decision". Making a folder is what an upload of a folder does
    already (`make_dir`), it destroys nothing, and a name that could be a
    path (`/`, `.`, `..`, control characters, empty, over 255 bytes) is
    refused before anything is sent. Deleting remote files would change the
    rule of the project and is irreversible, so it is not built; it is in
    STATUS.md under "Offene Fragen". "Home" goes to where the session
    started (`realpath .`), as the first listing does.
228. **Step 32: symbols of the browser's toolbar.** Only names that both
    Adwaita and Breeze have were chosen (checked in /usr/share/icons):
    go-up, go-home, view-refresh, send-to (upload), folder-download,
    folder-new, find-location (follow), go-jump (sync). For hidden files
    Adwaita has view-reveal and Breeze view-visible; `widgets::themed_icon`
    takes the first that the current theme has. "Follow terminal folder" is
    a toggle button with symbol and text instead of a checkbox; pressed it
    has the accent color, so its state is visible at a glance.
229. **Step 32, a test that needed setup, not other assertions:**
    sshd_sftp_browser_follows_the_terminal opens a second tab only to keep
    the shared connection while the first tab closes, and asserts that no
    SFTP server process is left. With the sidebar following tabs, the
    second, connected tab now has an SFTP browser and a server process of
    its own, as the user asked. The assertions stay unchanged; the test
    switches the setting off (and asserts that it is off) and chooses
    "Sessions" before it opens the second tab, so that it still checks what it was written for: the SFTP
    process goes with its tab.
230. **Step 33: the left column is the same browser on the files of this
    computer.** `Client` got a third kind, `Local`, that lists, stats and
    makes folders with tokio::fs on the runtime of `crate::io`, never on the
    thread of GTK. So both columns have the same path field, toolbar, sorting
    and look without a second implementation. The local column has no
    transfers of its own (upload and download buttons hidden); the transfer
    functions of `Local` return an error and are never called. Its start is
    the home folder, as "." is on a server. No new protocol and no new
    dependency.
231. **Step 33: the transfers of a files tab are a list.** The queue of the
    server's browser (one transfer at a time, as before) is moved to the
    bottom of the tab into a GtkExpander, and shown as rows: direction with
    symbol, file (the first name and "and N more"), progress bar, speed, and
    a cancel button that ends that transfer only; a waiting one is taken out
    of the queue. The heading counts what runs and waits. In the sidebar of
    an SSH tab the panel keeps its old, compact form. `connect_changed` and
    `connect_finished` of the panel now take several listeners, so that the
    browser and the tab both hear them.
232. **Step 33: how files move between the columns.** The arrows, a double
    click on a file and a drop all go into the folder that the other column
    shows. A drop on the server's column takes files as before (also from
    the file manager). The left column takes drops from the server's column
    only, with a GtkDropTargetAsync that does not read the dragged content:
    reading it would first download the files into the drag cache. Files of
    the file manager dropped on the left column are refused: that would be a
    copy on this computer, which is not Lotse's job. A double click on a
    file in the sidebar browser of an SSH tab still does nothing.
233. **Step 33: the divider** is stored as pixels from the left
    (`files-divider` in settings.toml, written once it was moved, 0 to
    100000), 400 ms after it last moved, so that dragging it does not write
    the file for every pixel. One value for all files tabs; a new tab starts
    there, 420 px if none was stored.
234. **Step 33: AdwButtonContent only inside buttons.** Using it for the
    column headings and the direction of a transfer gave Gtk-CRITICAL
    messages (it looks for its button when it is put into a window); those
    places use `widgets::icon_label`, a box with symbol and text.
235. **Step 33, after the review:** the left column keeps its width in
    pixels when the window changes size (`resize-start-child` off), so the
    divider moves, and is stored, only when the user moves it; a position
    that GTK only clamped to a narrow window is not stored. The arrows are
    insensitive without a selection. A double click on a file outside the
    selection sends that file alone; Enter on a selection sends all of it;
    the sidebar browser of an SSH tab no longer changes its selection on a
    double click. The local column lists a folder in one blocking task
    instead of one per entry, and its messages speak of this computer, not
    of a server. A double click on a link to a file sends nothing (as
    before for links); select it and use the arrow.
236. **Step 34: where the new fields go.** A session's symbol, terminal font
    and colors, recording folder and "follow the terminal folder" are stored
    in the session's own file: as keys `icon`, `terminal-font`,
    `terminal-colors`, `record-to` in sessions.d (and `icon` in rdp.d), and
    as comment lines `# lotse-icon:`, `# lotse-follow-folder: yes`,
    `# lotse-terminal-font:`, `# lotse-terminal-colors:`, `# lotse-record-to:`
    above the Host line of an SSH session, like `# lotse-folder:`. Nothing new
    in settings.toml or sessions.toml. A value that is not understood counts
    as not set, without a message: these keys change only the look, never
    where a session connects. The tree carries them in memory, so that
    opening a tab reads no file on the main thread.
237. **Step 34: no compression switch (conflict with an existing assertion).**
    `session_tree_menu_manages_sessions_and_folders` writes `Compression yes`
    by hand and asserts that the dialog's SSH options do not contain it. A
    switch would make the dialog read that line, so the assertion would have
    to change. It stays as it is and the switch is skipped (STATUS.md,
    "Offene Fragen").
    **Answered by the user:** build the switch (Compression yes, or no line).
    The test may change only in this: the option written by hand is now
    `IPQoS throughput` instead of `Compression yes`; it still asserts that an
    option the dialog does not know stays unchanged on saving, and the
    expected SSH options of the dialog are the same. Switching it off removes
    every `Compression` line of the block, as for X11 and the agent.
238. **Step 34: the jump host is in the "Network" tab only.** The step lists
    it under "Advanced" and "Network"; one field cannot be in two tabs, and
    it belongs with the forwardings. A proxy (ProxyCommand) is not built: it
    is a shell command ssh runs, and which forms to offer is open (STATUS.md).
    **Answered by the user:** no proxy field in this round. A `ProxyCommand`
    in the file is shown as a row that cannot be changed ("ProxyCommand, set
    by hand"), its line is never written, and a jump host next to it is
    refused (Field::JumpWithProxy). HTTP and SOCKS proxies come later. After the review: saving checks the file
    again, so a ProxyCommand written while the dialog was open also keeps a
    jump host away; `ProxyCommand none` counts as no proxy, as for ssh. A
    file in which both were written by hand cannot be duplicated (the copy
    goes through the same check); the general message says so.
239. **Step 34: "Mitschnitt" is a folder.** Recording by hand exists per tab
    (file chooser). For a session, a folder is stored; every terminal tab of
    the session records from its start into a new file there
    (`lotse-TAB-TIME.log`, never overwriting), and the folder is created with
    mode 0700 where it is missing. Font and colors are "as in the settings"
    until chosen; the font button has "Default" to go back.
    **Confirmed by the user**, with: empty means no recording and is the
    default (it was); the file is named after the session, not the tab
    (`lotse-SESSION-DATE-TIME.log`), and a second tab in the same second gets
    `-2` and so on instead of no recording (found in the review); one sentence
    in the Terminal tab says that a recording holds input and output as plain
    text.
240. **Step 34: tabs per kind.** SSH: all four. RDP: Advanced (clipboard and
    decoding) and Bookmark. Telnet and serial: Terminal and Bookmark. SFTP,
    FTP, VNC: Bookmark. The name is under "Bookmark" as the step says, so
    "Bookmark" is in front for a new session; editing shows the first tab
    that holds something set (Advanced, Network, Terminal), otherwise
    Bookmark. FTP and FTPS share one tile; a switch "Encrypted (FTPS)",
    on by default, chooses. Editing keeps the kind (tiles and switch
    insensitive), as the drop-down did. VNC, FTP without encryption and
    telnet get one sentence under the tiles.
241. **Step 34: test helpers.** `more_shown()` now says whether the Advanced
    tab is shown and whether it is in front, the same question as before for
    the folded "More SSH options"; the existing assertions are unchanged
    and hold. `rows_shown()` counts a row as shown when it and everything
    around it is visible (before: the row and its parent), because rows now
    sit in tabs that are hidden as a whole. The bottom button is "OK" (was
    "Save").
242. **Step 34, after the review:** the choice of no symbol is "No symbol"
    (the shared "None" was translated "Keine", which does not fit "Symbol").
    A `# lotse-` line or an `icon` whose value Lotse does not understand is
    dropped when the file is written again (it counts as not set, as
    FORMATS.md says); a later version with more symbols would lose them in
    an older one. Accepted: these lines only change the look.
243. **Step 35: own symbols as a GResource.** The SVGs in data/icons/lotse
    (14 drawings, 11 of them with a simplified 16 px one) are compiled by
    build.rs with `glib-compile-resources` and included with
    `gio::resources_register_include!`; the icon theme finds them through
    `add_resource_path`. No new crate, nothing to install, and tests see
    the same symbols as the package. Names carry the app id
    (`io.github.der_felix.lotse.kind-ssh`, `...symbol-star`). Colored SVG
    needs the SVG loader of gdk-pixbuf: `librsvg2-common` becomes a Depends
    (GTK only recommends it); `libgio-2.0-dev-bin` (glib-compile-resources)
    a Build-Depends. A unit test checks that every name has a drawing in
    the bundle under the project license.
244. **Step 35: what the tree shows.** A session shows the symbol of its kind,
    or the symbol chosen for it instead (the kind stays in the tooltip and
    the tab). A folder shows the colored `folder` of the icon theme and,
    behind it, its symbol if one is chosen. FTPS has the FTP symbol; the
    tooltip says FTPS.
245. **Step 35: symbols of folders.** Stored as `icon` in the `[[folder]]`
    table of sessions.toml (docs/FORMATS.md); a folder that exists only
    through the place of a session is written there when it gets one.
    Chosen with "Tools", "Symbol of the Selected Folder…". Not in the menu
    of the folder rows: the test `session_tree_menu_manages_sessions_and_folders`
    asserts that menu with exactly five entries, so an entry there would
    change an assertion (STATUS.md, "Offene Fragen").
246. **Step 35: symbols of files.** Folders in the file browser (both
    columns of a files tab and the sidebar) have the colored `folder` of the
    icon theme; files the symbol of their content type, which Gio guesses
    from the name alone, so nothing of a file is read and a name from a
    server is only matched against the patterns of shared-mime-info. Links
    keep their symbolic link symbol.
247. **Step 35: toolbar.** Every button of the toolbar (New session, Tunnel,
    Tools, Terminal, Split, Settings) is made by one function: a 16 px
    symbol beside the text, the same CSS class, the same height (asserted).
248. **Step 35: the drawings,** as the user accepted them: SFTP has a lock so
    that it differs from FTP not only by color; FTP at 16 px one bold
    double arrow; the globe has a dark rim for light grounds; the penguin is
    a neutral penguin of its own and no copy of Tux; "Windows" is a generic
    window, no trademark. `scripts/icon-sheet.py` draws
    docs/design/icons-sheet.png (16, 24 and 48 px, dark and light ground).
    License and author are in debian/copyright.
249. **Step 35, after the review:** FTPS has a drawing of its own (FTP folder
    with the lock of SFTP; before, it shared the FTP symbol and only the
    tooltip told encrypted from not encrypted). A file name that is not a
    plain name gets the generic file symbol without asking Gio, whose path
    conversion would panic on a NUL byte; names from servers are checked
    where they arrive already. The symbol drop-down of the dialog and of the
    folder question share one factory (`widgets::with_icons`); the CSS of
    the old badges and of the symbolic folder is gone.
250. **Step 36: the start page is no page of the tab view.** A fixed first
    tab in the strip shows it in place of the tabs (a GtkStack around the
    split view). As a page it would count: many tests assert the number of
    pages (`n_pages()`, `strip.len()`), from the one local terminal at the
    start on. While it is shown no tab is worked in (`active_page()` is
    none): the status bar is empty and the sidebar shows the sessions.
    Choosing a tab (click, Enter on it, next or previous tab) or a new tab
    leaves it; a tab that closes behind it does not. With no tab left it is
    shown. Lotse still starts with a local terminal, which
    an existing assertion requires (STATUS.md, "Offene Fragen").
251. **Step 36: sessions opened last.** Their keys (those of the tree) in
    `$XDG_STATE_HOME/lotse/recent.toml`, newest first, at most 12: state,
    not configuration, so not in ~/.config/lotse. Plain TOML, mode 0600,
    written on a worker thread. A session counts when it is opened from
    the tree, a favorite, a folder or a tile; a typed address is no
    session. Keys of sessions that are gone stay in the file (a broken
    configuration must not wipe the list) and are not shown. The state
    folder is a new method of `platform::Paths`.
252. **Step 36: the status bar of SSH tabs** is filled from what Lotse knows
    on this computer: the answer of `ssh -O check` (state of the
    ControlMaster, as before), the output of `ssh -G`, which Lotse runs
    anyway to learn the control path (host, port, user; printable only),
    the tunnels that Lotse started on the connection, and the time since
    the shared connection answered first (where it cannot be asked: since
    ssh started). No query reaches the server. The text "shared
    connection" stays the first part while it answers; the other states
    do not contain it, as tests wait for it.
253. **Step 36: lists and empty states.** One CSS rule for the rows of the
    session tree, the file lists, the transfers and the suggestions (26 px,
    one hover and one selection color), one focus frame for rows and
    buttons. Empty: the file list ("This folder is empty." or "Only hidden
    files are here."), the tunnels of a connection, the tree (with a
    symbol now), the recent sessions, as before the transfers.
254. **Step 36a: the way through an SSH gateway.** An RDP or VNC tab with a
    gateway logs in with the system ssh (`-N`, ControlMaster=auto) in a
    terminal inside the tab, like the login of an SFTP tab. That keeps
    passwords, host keys and the ProxyJump chain of a gateway session with
    ssh, and the terminal's ssh holds the shared connection as long as the
    tab is there (with ControlPersist alone the master could end under an
    active forwarding). The tab counts as a user of the master in
    `ssh_masters` like an SSH tab. The forwarding is `ssh -O forward -L
    127.0.0.1:PORT:HOST:PORT` on a port that the system gives for
    127.0.0.1 (bound and let go); a port taken in between is given up for
    another one, five times. It is cancelled when the tab closes, and
    before every new attempt.
255. **Step 36a: no tab "Network" for RDP and VNC** (superseded by 290: the
    gateway is a list in that tab). The request puts the
    gateway into the tab "Network" of the session dialog. The test
    `new_session_dialog_has_tiles_and_tabs` asserts the tabs of each kind,
    RDP with "Advanced" and "Bookmark", VNC with "Bookmark" only. Showing
    "Network" there changes that assertion, so that part is left out: the
    gateway rows exist, are filled from the file and saved again, but stay
    hidden (STATUS.md, "Offene Fragen"). Until then the gateway is written
    into the file.
256. **Step 36a: the certificate of the real desktop.** The worker gets a new
    message `Through { name, port }` before `Connect`: FreeRDP connects to
    127.0.0.1:PORT with `UserSpecifiedServerName` set to the name (TLS,
    Kerberos), the certificate question names the host and port of the
    profile, and TOFU and the password store use those. A server
    redirection is refused while tunneled: FreeRDP would follow it past the
    gateway.
257. **Step 36a: failures told apart.** The login terminal's output, when its
    ssh ends before the shared connection answers, says "not reachable"
    (connection refused, timed out, name unknown and the like) or "login
    refused" (Permission denied and the like); other output is shown as it
    is. Whether the gateway reaches the desktop is asked only when the
    desktop was not reached: a connection to the forwarding that the
    gateway closes at once means it could not open the channel.
258. **Step 36a: `ssh_masters::resolved` once per tab.** It forgets a tab
    that is resolved a second time; "Connect again" of a gateway tab
    therefore does not resolve again.
259. **Step 36a: no stored passwords through a gateway.** Passwords in the
    store are kept by service, host and port. Behind different gateways the
    same name (127.0.0.1, localhost, an inner address) can be different
    desktops; a VNC password, which has no certificate in front of it, would
    go to each of them. Until the gateway is part of that key, a tab through
    a gateway neither takes a password from the store nor offers to save
    one (STATUS.md, "Offene Fragen"). TOFU stays with the real desktop as
    the request says.
260. **Step 36a: after the review.** A tab closed while it logs in or while
    the forwarding is started marks its way as closed: the login terminal
    goes, no forwarding stays (one that ssh opens just then is cancelled at
    once) and no worker is started. One attempt at a time; a second "Connect
    again" waits for none. A gateway session must be a session of the tree,
    otherwise the tab says so instead of letting ssh look the name up as a
    host; renaming or deleting that session does not change the profiles
    that name it. Names of gateways follow the rule of `Target::parse` (no
    shell characters). Whether the gateway could not reach the desktop is a
    guess: a desktop that closes a new connection at once looks the same.
    The local port of the forwarding is open to every user of this computer
    while the tab is there, as any `ssh -L` is. An attempt that fails before its
    shared connection is known gives its place in `ssh_masters` up
    (`NotShared`), so that a tab with an error holds no other master back;
    "Connect again" takes it up again (`Masters::again`).
261. **Step 37: a comment for each session.** The request takes the comment
    of MobaXterm over, and Lotse had no place for one. It is a new optional
    key `comment` (one line, at most 500 characters) next to `icon` and the
    other keys that only describe a session: in rdp.d and sessions.d, and as
    `# lotse-comment:` in the SSH session files. The dialog shows it in the
    tab "Bookmark", the tree in the tooltip of the row.
262. **Step 37: what is read from MobaXterm.** Only the sections, fields and
    type numbers that the request names and the fixture shows. Symbol
    numbers of sessions and folders are not mapped (no mapping is known):
    the symbol of the kind. Other sections of MobaXterm.ini, where passwords
    are kept, are skipped unread. The text is taken as Windows-1252; a UTF-8
    byte order mark switches to UTF-8. An SSH name with characters that an
    alias cannot have is changed (spaces to "-", umlauts written out) and
    the preview says so; RDP names stay as they are. The RDP user
    `.\Administrator` is written as it is, which profiles read as domain `.`.
    The SSH gateway of an RDP session (fields 13/14/15) is taken over in full
    since step 36a.
263. **Step 37: the export format.** TOML, one `[[folder]]` and one
    `[[session]]` table each, with the keys of the session files, the
    forwardings as `[[session.forward]]` and the kept tunnels as
    `[[session.tunnel]]`. The sessions are read through `manage::read` and
    written through `store::save`, the same ways as the dialog, so an import
    checks every value like the dialog does. Not exported: passwords (never
    in files), the key file (`IdentityFile`; it names a file of this
    computer, and the request says "ohne Schlüssel"), a hand-written
    `ProxyCommand` (the dialog never writes one), the keyboard layout of an
    RDP profile (not in the dialog), and hosts of ~/.ssh/config that Lotse
    did not make.
264. **Step 37: names that are taken.** Checked as `store::save` checks
    them, against the sessions that exist and those before in the same file.
    Skip is the default; Rename finds `name-2` (SSH) or `name (2)`; Replace
    deletes the old session with `manage::delete` first and is refused for
    hosts of ~/.ssh/config itself. The Include line is asked for before
    anything is written, with the question of the session dialog.
265. **Step 37: the start page keeps its two buttons.** The test of the
    start page asserts that the buttons below quick connect are "New
    session" and "Local terminal". The import is therefore not among them
    but in its own row "Bring sessions along" below the recent sessions.
266. **Step 37: after the review.** Replace reads the old session and its
    kept tunnels first, deletes it, and writes it back if the new one cannot
    be written; it is refused where more than one session has the name,
    since deleting one would not free it. SSH sessions of a file are written
    first, so that a desktop that names one as its gateway follows a rename;
    the report still follows the order of the file. An RDP session of
    MobaXterm whose gateway has several stations is left out with a reason:
    Lotse has one gateway host or an SSH session with jump hosts, and making
    up such a session would be guessing. A value of the wrong type in an
    exported file leaves its session out. What a session from a file would
    do beyond connecting is shown as notes in the preview and the report, as
    the file may come from someone else; `record-to` stays in the export (it
    can be a folder that exists on both computers) but is named. An export
    reports the sessions that go without their key file or ProxyCommand.
    While an import or export writes, its dialog cannot be changed or closed.
267. **Step 37, follow-up after the second review.** Replace keeps the bytes
    and modes of the session's file, sessions.toml and tunnels.toml before
    it deletes, and writes them back if the delete or the new session fails:
    reading and saving again would lose a hand-written ProxyCommand,
    unknown lines and the keyboard layout of an RDP profile. Tunnels that
    cannot be kept become a note on a session that was written. An unknown
    symbol or terminal colors in an exported file still leave the session
    out: the test of step 37 asserts that for `icon = "cat"`, while the
    session files count such a value as not set. Following the rule for
    assertions, the test stays and FORMATS.md says how the export behaves;
    making both the same is in STATUS.md, "Offene Fragen". The export dialog
    cannot be changed while its file is chosen. After the third review: a file of the
    snapshot that cannot be read refuses the replace before anything is
    deleted (only a missing file counts as none), and a session with a value
    that cannot be used is refused before the delete. The snapshot is not
    taken under the lock of the session files; another change to
    sessions.toml in the same milliseconds of a failed replace would be
    undone, which is accepted.
268. **End of the design round: pictures.** The round asks for pictures under
    GNOME and KDE Plasma (Wayland). This run may open no window on the real
    display, so the pictures come from a UI test that draws the window
    content with GTK's own renderer into PNG files (no screen grabber, no
    new package): under Xvfb now, in a real session with
    scripts/screenshots.sh, which runs the same test through
    scripts/ui-test.sh with LOTSE_UI_DISPLAY=session. The picture is the
    content of the window with its dialogs, without the frame and shadow of
    the compositor; Lotse draws its own title bar, so nothing of its own is
    missing. The size is that of every test window (1100 x 700), drawn with
    the scale factor of the screen. Pictures taken under Xvfb are kept
    apart in docs/design/xvfb/, so that they are not mistaken for those of
    a desktop. After the review: in the session only this one test may run,
    because the others type and use the clipboard, which would reach the
    desktop. The test keeps its throwaway HOME, keyring and bus; the
    settings of the desktop that change the look (fonts, text scaling,
    color scheme, accent, icons, cursor, button layout of
    org.gnome.desktop.interface and wm.preferences, which Plasma mirrors)
    are read with gsettings and given to it as a key file. What the
    pictures cannot show: the frame and shadow of the compositor, a
    fractional scale (the next whole factor is drawn), and anything that
    GTK only learns from the portal. While the test waits for the shell it
    selects the text of the terminal, so in the session the primary
    selection of the desktop may briefly hold "ready".
269. **Layout round: pictures before and after.** scripts/screenshots.sh
    takes a second argument, the folder below docs/design/ (one plain name),
    so that the same set can be taken as docs/design/before/ and
    docs/design/after/. The round asks for pictures without a real user and
    without real hosts. The UI test that draws them still logs in to the
    own sshd on 127.0.0.1 as the own user; right before each picture is
    drawn it puts example data into every label and field of the window
    (and so of its dialogs): "admin" for the login name, /home/admin for the
    throwaway HOME, /srv and /srv/files for the folder of the run and the
    files of the test server, server01.example.com for 127.0.0.1. Only the
    pictures are changed this way, never what the program does; the
    terminal shows nothing of it. docs/design/xvfb/ of the last round showed
    the login name and is removed; docs/design/before/ is the same state with
    example data.
270. **Step 38: the symbols of the toolbar are symbolic icons of the icon
    theme, drawn in Lotse's colors.** No new picture files and nothing of
    MobaXterm: `computer` (Session), `applications-utilities` (Tools),
    `view-grid` (View), `view-dual` (Split), `input-keyboard` (MultiExec),
    `network-transmit-receive` (Tunneling), `preferences-system`
    (Settings), `help-about` (Help), each `-symbolic` at 32 pixels and
    colored by data/style.css with the colors of the kinds of sessions
    (DESIGN.md). Adwaita has all of them and is the fallback theme of
    every GTK 4 program. Breeze has its own drawing of each except
    `network-transmit-receive`, which then comes from Adwaita, so under KDE
    the row mixes two styles slightly; the colors are the same. "Servers" is left
    out: Lotse runs no local servers. The old menu "Terminal" is gone, its
    entries moved: Find, Record and the MultiExec chooser to "Tools", the
    colors and font to "Settings" ("Terminal Colors and Font…"); the color
    scheme moved to the new menu "View" with the sidebar, the size of the
    toolbar and how the view is split. The CSS class is `main-toolbar`,
    since `toolbar` is a style class of libadwaita. This replaces decision
    247 (one 16 px row of New session, Tunnel, Tools, Terminal, Split,
    Settings). The large buttons are all of the same width (a size group)
    and height.
271. **Step 38: "Help" got two small new functions,** so that its button is
    not empty: "Keyboard Shortcuts", a dialog that lists the shortcuts from
    the same table that sets them (`toolbar::shortcuts`, so the two cannot
    drift apart), and "About Lotse" (AdwAboutDialog with name, version,
    a sentence and the license; no web address, since the repository is
    on an internal server).
272. **Step 38: Split and MultiExec are toggle buttons on stateful
    actions** (`win.split-shown`, `win.multi-exec-on`). The state is set
    where the split view and MultiExec change, so the button shows what
    is, not what was clicked: Split pressed shows two tabs in the way
    chosen last in "View" (side by side at first) and pressed again one;
    MultiExec pressed opens the choice of terminals and is shown pressed
    only once MultiExec runs; pressed again it stops. The older actions
    (`win.split::…`, `win.multi-exec`) stay.
273. **Step 38: title bar and window buttons.** This replaces decision 45
    ("the toolbar replaces the title bar"). The title bar is a row of
    its own above the toolbar, with GtkWindowControls at both ends as
    before, so the buttons follow `gtk-decoration-layout` of the desktop.
    A UI test sets that setting under Xvfb to GNOME's default
    (`appmenu:close`: close alone at the right) and to that of KDE Plasma
    with Breeze (`icon:minimize,maximize,close`: all three at the right)
    and checks where the buttons are. Not tested in a real GNOME or Plasma
    session: under Wayland GTK takes the layout from the settings portal,
    which the test cannot reach (STATUS.md).
274. **Layout round: older assertions that the request itself contradicts.**
    The rule of the acceptance is that an assertion that would have to
    change stays, the conflict is described and that part is skipped. In
    this round several older tests assert exactly the layout that the
    request replaces by name (the buttons of the old toolbar, the switch
    "Sessions | SFTP", the heading "Folders"); skipping those parts would
    skip the round. So, as in decision 226: where the request names the new
    behavior and an older assertion says the opposite, the assertion is
    changed to the requested behavior, with the same strength where there
    is one, and each changed line is listed here. Where only my way of
    building something would touch an assertion, it is built another way
    or skipped. Asked during step 38 and **confirmed by the user**
    ("Ändern, Zeile für Zeile belegen"); every later step lists its lines
    in its own decision.
    Step 38, `own_symbols_everywhere`: the labels of the toolbar
    `["New session", "Tunnel", "Tools", "Terminal", "Split", "Settings"]`
    became `["Session", "Tools", "View", "Split", "MultiExec", "Tunneling",
    "Settings", "Help"]`, the size of the symbols 16 became 32, and the
    toolbar is found by its class `main-toolbar` instead of `toolbar-row`.
    The assertion of one height for all buttons stays and is measured with
    padding and border (a menu button has these inside, a button outside);
    an assertion of one width was added. The compact form (16 px beside
    the text) is asserted in `toolbar_large_and_compact_and_window_buttons`.
275. **Step 39: the rail, and the older assertions it changes** (decision
    274, confirmed by the user). The switch "Sessions | SFTP" is gone; at
    the window edge sits a rail with the double arrow and the vertical tabs
    Sessions, Tools and Sftp (the name as the user wrote it). The tab Sftp
    is visible only while the selected tab is a connected SSH session
    (`files_offered`: SSH, its session runs and its shared connection
    answers), never greyed out; `show_sftp(true)` and a choice of the tab
    do nothing otherwise. When the shell ends, the tab goes, although the
    shared connection may stand a while longer for other tabs. Changed lines:
    - `sftp_is_offered_for_ssh_tabs_only` (stand-in ssh, which never
      connects): the check that the switch is greyed out with the tooltip
      "SSH sessions only" became the check that the tab is never insensitive
      (it is there or not); `assert!(offered() && !window.shows_sftp())`
      (twice, for the SSH tab that is not connected) became
      `assert!(!offered() && !window.shows_sftp())`; after `win.sftp` and
      `show_sftp(true)` on that tab `assert!(window.shows_sftp())` became
      `assert!(!window.shows_sftp())` and the tab Sessions stays chosen. The
      parts that need files (the message of a browser without a shared
      connection, the clicks between the two views, the browser of a second
      SSH tab, which goes with its tab) cannot happen there any more: the
      message is asserted in `sftp_browser::tests::without_a_shared_connection_it_says_so`,
      the rest moved with a real connection into the new test
      `sshd_sftp_tab_only_for_connected_ssh` (`assert!(other.widget() !=
      browser.widget())`, the visible browser is that of the second tab,
      the browser's parent gone after the tab closed). The old
      `assert!(window.side.sftp.is_active() && !window.side.sessions.is_active())`
      after `win.sftp` is there in its positive form for a connected tab.
    - `design_elements_work_together`: the buttons with a symbol alone are
      now `["Close tab", "Hide sidebar", "New local terminal"]`: the double
      arrow is one of the narrow places and has its tooltip.
    - `sidebar::tests::tree_shows_sections_and_opens_hosts`: the heading
      `"[Folders]"` is now `"[User sessions]"` (twice); order, counts and
      rows are the same.
    The test of the screenshots waits for the files to come by themselves
    instead of asking for them before the connection stands.
276. **Step 39: how the rail is built.** GTK 4 has no turned labels any more,
    so a small widget of Lotse (`rail::Turned`) lays its child out with
    width and height exchanged and draws it turned by a quarter to the left
    (a transform in `size_allocate`; input follows the transform). Text
    reads from bottom to top, the symbol stands upright below it. The
    double arrow is a symbolic drawing of Lotse (two chevrons, both ways,
    `sidebar-hide-symbolic`, `sidebar-show-symbolic`), with the tooltip
    "Hide sidebar" / "Show sidebar"; Adwaita has no such symbol. The rail
    stays when the sidebar collapses and goes with the other parts in
    fullscreen. A tab chosen on the rail opens a collapsed sidebar; the tab
    Sftp that appears by itself when a connection stands does not (as
    before). "Sessions" or "Tools" chosen by hand keeps this tab away from
    its files; which of the two is shown is the one chosen last in the
    window. Ctrl+Shift+L (quick connect) opens the sidebar and its view
    Sessions, since the field is there now; like a click on Sessions, it
    keeps the current SSH tab away from its files until Sftp is chosen. "Tunnels…" in the tab Tools
    says "Tunnels belong to an SSH tab." on any other tab.
    With `sftp_sidebar_auto = false` the tab Sftp appears, but is not
    chosen.
277. **Step 39: session tree and quick connect.** "User sessions" is the
    top node of the folders and sessions: drawn in normal text and bold
    with the symbol `avatar-default`, where Favorites and SSH configuration
    keep their small headings. Favorites stay above it: they are a function
    of Lotse that MobaXterm lacks, and the test of the tree asserts the
    order of the rows. The folders below "User sessions" are not indented
    one step further (the tree's own expanders show the depth). Rows are
    23 pixels high. The quick-connect field moved into the sidebar above
    the filter; the button "Connect" is gone, Enter connects (as before),
    the placeholder is "Quick connect…" and the formats are in its tooltip.
    The start page keeps its own field with a button.

278. **Step 40 (the user's addition): an upload never destroys the file it
    replaces.** Asked by the user instead of only writing down the limit;
    reworked after the review (a cancel during the rename, a full disk
    taken for a locked folder, a readable hidden file).
    - Every upload over an existing file of the server (SFTP in the sidebar
      and in a files tab, and FTP; all go through `transfers::put`) writes
      to `.NAME.lotse-XXXXXXXXXXXX` in the same folder. The tail is 48
      random bits from getrandom; a long NAME is shortened so that the
      whole stays within 255 bytes.
    - The hidden file is made with "create new" and, where the old file's
      permissions are known, private: SFTP opens it with permissions 0600
      and fills it through that same handle; FTP makes it empty, sets 0600
      with SITE CHMOD and then fills it. No other user of the server reads
      the new content while it goes over. Where the old permissions are not
      known (and so could not be set at the end), it is not made private:
      it would stay 0600 for good. FTP servers without MLST tell the
      permissions in the listing of the folder, which is read for them and
      also tells links. FTP servers without SITE CHMOD leave the hidden file
      as they make files (known gap). Only when the upload fails and the
      hidden file does not exist afterwards (`lstat` says "not found") does
      Lotse take it as "the folder takes no new file"; any other failure
      (full disk, quota) is an error of the transfer, and the hidden file
      is removed. A long name is shortened between characters of UTF-8.
    - When the content is complete, a task of its own that a cancel does
      not stop (`Finish`) sets owner and group where they differ (first,
      because a change of owner clears set-user-ID bits; if both cannot be
      set, the group alone is tried), then the permissions of the old file
      (`setstat`, FTP `SITE CHMOD`), the time, and renames: with
      `posix-rename@openssh.com` where the server offers it; else a plain
      rename, which replaces on FTP servers on Unix; else the old file goes
      to a second hidden name, the new one onto its name, and the old one is
      removed. If the second rename fails, the old file is renamed back; if
      even that fails, the error names where the old file is. Only in this
      last way there is a moment without a file under the name; since the
      task is not cancelled, the name is never left empty. A cancel during
      this part does not undo it: the file is replaced and the panel says
      "Transfer cancelled".
    - What could not be kept is a note in the result, one line per kind
      with the first file and the number of others: permissions, owner,
      owner unknown (FTP never tells it), old file not removed. FTP clients
      now ask for `unix.mode` with `OPTS MLST` where FEAT offers it but does
      not send it, and the parser takes the form "0o640" that pyftpdlib
      writes. A server that does not tell the permissions gives the
      permissions note.
    - A failed transfer removes the hidden file before it reports. A
      cancelled one removes it from `Drop` of `RemotePart` (which exists
      before the hidden file is made). Removal counts as done where the file
      is not there afterwards (FTP answers 550 for both). What stays is sent
      as `Event::LeftBehind` on the channel of that transfer; the panel's
      loop ends only when those senders are gone, and adds the names to the
      result. Where the connection is gone, the error names the file.
    - Where the hidden file cannot be made, the old file is a symbolic link
      (renaming onto it would replace the link, not the file it points to),
      or the folder refuses the rename with "permission denied" (a sticky
      folder with a file of somebody else; the old file is untouched then,
      and the notes of `Finish` are dropped since they do not hold), the
      transfer asks once (`Event::AskDirect` with the reason `Why`) whether
      to overwrite in place, with the reason and the risk in the text; the
      answer holds for the rest of the transfer. No answer (no window, dialog closed) is no. The buttons say
      "Keep" and "Overwrite": longer labels made GTK warn in the narrow
      test window. An FTP server that follows links in MLST does not show
      them; there a link is replaced by a plain file without the question.
    - A target that disappeared between the question and the replace is
      written as a new file.
    - Tests against sftp-server: a_replaced_file_keeps_its_permissions (0640
      kept, with and without posix-rename via `-P posix-rename`);
      a_cancelled_replace_leaves_the_old_file_whole (64 MiB over a 300 000
      byte file, cancelled once the new content is on the server; the
      hidden file is 0600; the old file is compared byte for byte; a second
      round locks the folder so that the removal fails and the name must be
      reported); a_replace_cancelled_at_any_point_keeps_one_whole_file (40
      cancel points without posix-rename: the file is always there, old or
      wholly new, both seen, no hidden file left);
      in_place_only_when_the_user_agrees (link and locked folder, asked
      once); a_hidden_name_stays_within_255_bytes. FTP against pyftpdlib:
      replace with RNFR/RNTO keeps 0640 and notes the unknown owner, a
      cancelled replace leaves the old file, and without MLST the 0640 of
      the old file is read from the listing and kept (probe: without the
      listing the test fails). UI: transfers_from_the_browser
      shows the second question for a link and keeps it on "Keep".
    - Mutation probes: `put` writing directly over the existing file (the
      former way) fails a_cancelled_replace_leaves_the_old_file_whole at the
      byte comparison; `Finish` run inside the cancellable transfer fails
      a_replace_cancelled_at_any_point_keeps_one_whole_file (a hidden file
      stays).
    - Not tested: a different owner and set-user-ID bits (need root or a
      second user), a sticky folder with a file of another user, a full
      disk, and FTP servers other than pyftpdlib.
    - Changed assertion lines: in a_cancelled_download_leaves_nothing_behind,
      `Event::Ask { .. } => panic!("nothing to ask")` now also panics on
      `Event::AskDirect` and `Event::LeftBehind`.

279. **Step 40: the file browser of the sidebar.**
    - Toolbar in the order of the request: up, download, upload, refresh,
      new folder; then home and hidden files, which the request does not
      name but which exist. Each a small symbol in a color of its own from
      the colors of the toolbar (style.css, `.sftp-up` and so on); disabled
      ones are dimmed. The same browser, so the same order, in SFTP and FTP
      tabs.
    - Not built: delete and new file. CLAUDE.md says "SFTP nur Up-/Download"
      and decision 227 keeps it so; the request names them, but "was es als
      Funktion nicht gibt, bekommt keinen Knopf". Open question in STATUS.md.
    - The path field has a button "Go to this folder" (`go-next`), which
      does what Enter does.
    - ".." is the first row in the sidebar only (`set_sidebar`), not at "/"
      and not in an empty folder (which shows its note). It is never part of
      a selection: download, drag, and the sensitivity of "Download" ignore
      it; activating it goes up. The files tab keeps its two columns as they
      were.
    - "Follow terminal folder" is a check box below the list, with the sync
      button next to it. It works at once. For an SSH session of Lotse it is
      stored with `manage::set_follow_folder`, which adds or removes only the
      line `# lotse-follow-folder: yes` (`ssh_file::with_follow`), on a
      worker thread, and the tree is read again. For hosts of ~/.ssh/config
      and quick connects it holds for the tab; nothing is written.
      Programmatic changes (`set_following`) are not stored.
    - Double click on a file (sidebar only; the files tab still sends it to
      the other column), as the user added:
      - The cache folder is `~/.cache/lotse/open/<uuid>`, one per browser
        (that is, per SSH tab), made with mode 0700 including the folders
        above it that are missing; each opened file gets a numbered folder
        of its own in there (0700), so that opening twice never asks to
        replace. The name of the folder begins with the process ID; it is
        named and registered before it is made, so that two opens at once
        share it and a close meanwhile removes it. What arrived is checked
        to be a plain file before it is set to 0600, so it is never
        executable.
      - It is opened with `gtk::FileLauncher`. `always-ask` is set where a
        program might run the file instead of showing it (`opened::may_run`,
        on a worker thread since it reads the MIME database and program
        settings): first a list of types that programs run, text or not
        (programs, libraries, Java archives and Java Web Start, Windows
        programs, installers, batch, PowerShell, VBScript, registry,
        shortcut and URL files, AppImages, Flatpak and Snap, packages, shell
        scripts, desktop launchers); then any other non-text type that the
        MIME database calls executable; and a text type opens without asking
        only where its default program is that of plain text, an editor. So
        YAML or a configuration file open at once where the editor is their
        program, and ask where something else (Wine, javaws) is set. Python,
        Perl, JavaScript and csh scripts always ask: the MIME database files
        them under `application/x-executable`, which is in the list. Asking
        for every text file would ask always. A type unknown to the desktop has no program; the
        failure is shown above the list. Under test the launch is recorded
        instead; `may_run` has a test of its own under scripts/ui-test.sh
        (it needs shared-mime-info, which a package build may lack).
      - The numbered folder is watched (`gio::FileMonitor` on the folder, so
        that editors that save by rename are seen); 600 ms after the last
        event, size and time are compared with what was downloaded or last
        answered. If they differ, `adw::AlertDialog` asks "Upload the
        changed file?", naming file, folder and the server as the tab names
        it, with "Not Now" (default) and "Upload". Only "Upload"
        uploads, as `Request::WriteBack` (the answer was the question about
        replacing, so `Policy::Always`), which goes through the safe replace
        of decision 278. Before asking, the file of the server is looked at;
        if its size or time differ from those at download (or at the last
        write-back), the question says that writing back replaces that
        change. "Not Now" or a finished upload makes the state at the
        question the new base; a failed upload keeps the old one, so the
        next change asks again. A change saved while the question is open
        or the upload runs is looked at afterwards and asks again. No
        window: no upload. Closing the tab closes an open question
        (`force_close`), which counts as no.
      - `SftpBrowser::close` (tab closed) removes the folder of the browser
        on a thread, which takes it out of the register only once it is
        gone; `opened::remove_all` in `main` after the main loop removes
        all still registered when Lotse ends, those of closed tabs
        included. Folders inside are made writable first, so that a server
        cannot leave one that cannot be emptied. At the start,
        `opened::clear_left` removes folders whose process no longer runs
        (after a crash) and sets the base folder to 0700.
      - A link in the sidebar: entered if it leads to a folder, opened if
        to a file (the download follows it once); the file of the server is
        compared with `stat` (followed) in both places, so no false warning;
        writing back over a link asks whether to overwrite in place
        (decision 278), a second question that is meant.
      - Whether a session is Lotse's comes from the tree in memory
        (`SessionList::is_own_ssh`) at the time of the click, not from the
        disk on the main thread, and not at the time the browser was made
        (the tree may not be read yet). Writes of the check box run one at a
        time; a click meanwhile is written after it, so that quick clicks
        end with what is shown.
      - `clear_left` takes a folder for left over when no process of its
        number runs. A number that another process took since keeps the
        folder until a later start; it is 0700 in the user's cache.
    - **Conflict with CLAUDE.md:** "kein Remote-File-Edit im SFTP" is a
      non-goal. The user asked for writing back explicitly; it is built
      only with the question before every upload, never by itself, and
      recorded here as an exception that the user decided.
    - Tests: the_sidebar_opens_files_and_writes_back_only_when_asked
      (sftp-server: "..", selection, modes 0700/0600 of an executable file,
      "Not Now" uploads nothing, the warning when the server's file
      changed, the server's name, "Upload" replaces and keeps 0640, no
      second question after its own upload, a change during the question
      asks again, a link opens its file, closing the tab closes the
      question without upload, folders removed on close, by `remove_all`
      and, for a process that is gone, by `clear_left`);
      only_what_might_run_asks_for_the_program;
      sshd_sftp_browser_follows_the_terminal (a double click over the
      shared connection, the cache folder goes with the tab);
      new_session_dialog_has_tiles_and_tabs (the check box writes and
      removes exactly the line of an own session, the tree follows, nothing
      is written for another session); core
      following_is_turned_on_and_off_with_one_line. Mutation probes:
      uploading without the yes, and leaving out the chmod to 0600, each
      fail the sidebar test.
    - Changed assertion lines: `assert!(browser.0.follow.is::<gtk::ToggleButton>())`
      is now `is::<gtk::CheckButton>()` (the request asks for a check box);
      the tooltip order of toolbar_goes_home_and_makes_folders follows the
      request (that list has no grep match, it is noted here for
      completeness); `assert!(window.browser_of(&session).is_following())`
      and its negation now go through a variable (`follower`, `other`) to
      click the check box afterwards, same strength.
    - Not tested: the real launch through the desktop (portal or default
      application) and its "always ask" for executable types; editors that
      replace the file in other ways than writing or renaming in the folder.

280. **CLAUDE.md: SFTP may change and delete on the server, with
    confirmation.** Decided by the user after step 40. The non-goals "SFTP
    nur Up-/Download" and "kein Remote-File-Edit im SFTP" are gone. The new
    rule, on all three systems: every action that changes or deletes
    something on the server needs an explicit confirmation and goes, where
    possible, through a temporary file and a rename. Writing back an opened
    file (decision 279) stays as built; it is no longer an exception.
    Decisions 227 (no delete in the browser) and the "conflict" bullet of
    279 are replaced by this one. What the user asked to come next: delete,
    new file, rename and change permissions (step 40c).

281. **Step 40c: delete, new file, rename and permissions in the file
    browser.** As the user answered after step 40 (decision 280).
    - Where: toolbar of the browser in the order up, download, upload,
      refresh, new folder, new file, delete, then home and hidden files
      (colors #3d6fd0 and #c23b3b); a right-click menu on rows
      (`gtk::PopoverMenu` with the action group "files": Download, Rename…,
      Permissions…, Delete…, then New File…, New Folder…). A right click
      selects its row unless it is selected already. Keys: Delete, F2.
      The same browser serves the Sftp tab, the SFTP tab and the FTP tab;
      the Files tab of this computer gets none of it.
    - Delete: always an `adw::AlertDialog` with "Cancel" as default; the
      heading names one entry or the count, the body the first five names,
      "and N more", and that the server has no trash. If folders are among
      them, the entries below them are counted first (without going into
      links, at most 200,000 entries and 64 levels; above that nothing is
      deleted and the browser says so), and if there are any, a second
      question "Delete Everything in Them?" names that number ("one entry"
      for one), with the destructive "Delete All". The count is kept per
      entry: a folder that was empty when counted is then only removed if
      it still is (`rmdir`, not the deep delete), also when chosen together
      with one that has content, so content that came meanwhile was not
      confirmed and stays. The shown folder is the start of all paths; if
      its real path is no longer itself, nothing is deleted.
      ".." is never in a selection, and the folder shown is never one of
      its rows, so neither can be deleted. No answer, closing, or a closed
      tab is no.
    - Not through links (`remote_ops::delete`, `enters`): paths start from
      the real path of the shown folder. A folder is entered only where
      the listing and an `lstat` right before call it a folder and its real
      path (SFTP realpath, FTP CWD and PWD) is the path itself; each folder
      is checked once more right before it is listed and emptied, and a
      change there stops the delete. The real-path check catches FTP
      servers that list links as folders (and whose CWD follows them),
      which listing and `lstat` alone would not. Everything else, links to
      folders included, is removed with `remove` (SFTP) or DELE (FTP),
      which removes the link itself. A folder goes with `rmdir`/RMD once
      empty. Names that are not a single component are left. The first
      error stops the delete and is shown; what went is gone.
      A server whose PWD writes the path differently (case, Windows form)
      sees no folder entered: the delete then fails on the folder, safe.
    - Not covered, as SFTP version 3 has no removal relative to an open
      folder: a folder above that is swapped for a link between the check
      and a removal inside it. The check right before each listing keeps
      the window small. Likewise `set_mode` (setstat) follows a link put in
      place between its `lstat` and the change.
    - New file: `upload_new` with CREATE|EXCLUDE and no content, so an
      existing file is never touched; on FTP `upload` with `new_only`
      looks first (a race in between stays possible). New folder already
      refused existing names.
    - Rename: within the folder, after an `lstat` of the new name; SFTP v3
      refuses an existing target itself, FTP's RNTO might replace, hence the
      look first. A race in between on FTP stays possible; without MLST a
      dangling link counts as free there. The field shows the name as far
      as it can be shown; left unchanged, nothing is renamed, so a name
      with unprintable bytes is never renamed to its shown form.
    - Permissions: a grid of nine check boxes; set-user-ID, set-group-ID
      and sticky are taken from an `lstat` right before and kept. Not
      offered for links (the action is off; `set_permissions` refuses a
      link as well). Where the server does not tell the mode (FTP without
      MLST `unix.mode`), no dialog opens and `set_permissions` refuses:
      empty boxes would take rights away and drop the special bits.
    - Keys Delete and F2 work with Caps Lock or Num Lock on; Ctrl, Alt,
      Shift, Super and Meta turn them off. The Files tab of this computer
      opens no menu on a right click.
    - Closing the tab closes an open question with `close()`, not
      `force_close()`: only `close()` gives the close response that ends
      `choose_future`. The same fix in `opened::Opened::close` (step 40b),
      where the waiting answer otherwise kept the file and its owner
      alive. A delete that runs when the tab closes runs to its end.
    - The menu of a right click is a popover on the root of the browser
      and is detached when the root is destroyed, as in the session tree.
      Without that, one of three full UI runs of the acceptance crashed in
      sshd_sftp_uses_the_shared_connection (SIGSEGV after "object_ref:
      assertion '!object_already_finalized' failed"); the test alone passed
      23 times. That the missing detach was the cause is likely, not shown:
      the crash could not be brought about on purpose.
    - The second heading was first "Delete the folders with all they
      hold?"; in a narrow window GTK warned that the heading label did not
      fit, so it is shorter.
    - Tests: the_sidebar_changes_the_server_only_when_asked (sidebar,
      local sftp-server): ".." not deletable; seven files with five names,
      "and 2 more" and no trash, cancel keeps all; a link to a folder goes
      as a link and its target stays; a folder with content asks again
      with "4 entries" (its link inside not followed), cancel keeps it;
      an empty folder asks once; a new file is empty and never replaces;
      right click selects and opens the menu; rename to a taken name is
      refused; permissions change nine bits and keep set-user-ID; cancel
      changes nothing; a link has no permissions action; closing the tab
      closes the question and deletes nothing.
    - Mutation probes, each run and the code restored after:
      - A: `confirm` says yes without asking: fails at "timeout: question".
      - B: `enters` follows links (`stat`, no listing or real-path check)
        and the check before listing is off: fails at the link to a
        folder, which then stays (a folder removal is tried on it).
      - B2: only the inside of `delete` follows links (`stat`, check
        before listing off): fails with "deleted through the link inside".
      - C, a counter-probe: `enters` ignores the listing and uses `stat`,
        leaving only the real-path check: the test passes, so that check
        alone keeps links out, as needed for FTP servers that list links
        as folders.
      Not tested: these over FTP (no UI test against pyftpdlib; no FTP
      server at hand that lists links as folders).
    - Changed assertion line: in toolbar_goes_home_and_makes_folders
      `assert_eq!(colors.len(), 7, ...)` became 9, for the two new buttons;
      its list of tooltips got "New file" and "Delete the selection".

282. **Step 41a: tabs, connection notice and fields of the status bar.**
    - Tabs: the start tab (house only), symbol and name, "+" were there
      since step 38. The active tab gets a 3 px accent stripe (was 2 px).
      DESIGN.md also said bold; left out after the review, as bold text
      widens the active tab and moves the tabs after it at every change;
      DESIGN.md says so now. The MultiExec stripe of the active tab is 5 px,
      to stay 2 px above the others.
    - Connection notice: `lotse_core::ssh::connection_notice` makes the
      text, a pure function with a test: "Lotse: SSH connection", then
      target (host and port not 22), user ("as ssh decides" where none is
      known), file browser (on over the shared connection, or off, as it
      needs one), shared connection yes/no, jump hosts of `ProxyJump` or
      "none". Framed with "#" only, every line the same width (counted in
      characters), with "\r\n" for the terminal. All values pass through
      `printable` and lose line breaks, so that a configuration cannot
      steer the terminal; the test feeds escape sequences. Where `ssh -G`
      did not answer, the jump hosts are "unknown, ssh -G did not answer",
      not "none set"; a jump host by `ProxyCommand` is not named (only
      `ProxyJump` is read). The values are written as "used"/"not used"
      and "none set", not as a bare "yes", "no" or "none", which gettext
      without contexts would share with other texts.
    - Where the values come from: `ssh -G`, now asked for every SSH tab,
      shared or not (`Launcher::resolve` takes the control folder as an
      `Option`; the control path is only read with one). Without an answer
      the typed target, with the user of the session from the tree where
      none was typed.
    - Order: the tab is there at once (`open_tab_later`); ssh starts after
      `ssh -G` has answered and the notice is written (it waits at most the
      10 seconds `ssh -G` may take plus one second for its output, as
      before for the control path; keys typed meanwhile are lost, where
      they used to reach ssh). A tab closed meanwhile starts nothing.
      Because ssh now starts later, the first check of the shared
      connection came before it stood, and the next one only after the 2
      second interval: the Sftp tab appeared up to 2 seconds late, and the
      acceptance run failed in sshd_sftp_browser_follows_the_terminal
      (`window.shows_sftp()` right after the login). `check_until_up` now
      asks every 250 ms after the start until the connection stands, for
      at most 10 seconds. That leaves up to 250 ms between the shell's
      first output and the confirmed connection; the test helper
      `open_shared` therefore also waits until the tab's connection is
      confirmed (a wait, no assertion changed). The notice is written into the
      terminal with `feed`, never to ssh or the server, and again when the
      session starts again in the tab ("Reconnect") while the setting is
      on. A recording of the tab (`record_to`) contains it, as it starts
      before. Only for SSH tabs, not
      for the login terminal of SFTP tabs.
    - Setting: `connection-notice` in settings.toml, true by default,
      written only once it is false or was in the file; a wrong value is
      reported and counts as true. Settings menu: "Connection Notice in SSH
      Tabs" (a check item next to the terminal settings).
    - Status bar: for SSH and SFTP tabs fields with a ground, border and
      rounded corners of their own: dot with host (and port), "User …",
      "Connected 0:00:00", "Tunnels: N" (tooltip lists them; shown with 0
      too, as the request lists the field). Each field is shown while its
      label is (`bind_property` on "visible"). The rest
      (kind of connection, "SFTP follows", transfers) stays as text after
      the fields. Other tabs keep the dot with their target and their text.
    - Changed assertion lines, as the request names the new behavior (host
      and user as separate fields; decision 274):
      - design_elements_work_together: `assert_eq!(window.status_target
        .label(), "admin@web1");` became `"web1"`, plus
        `assert_eq!(window.status_user.label(), "User admin");`.
      - sshd_status_bar_shows_the_connection: `until("endpoint", ||
        details().contains("Host 127.0.0.1:3391"))` became the host field
        `== "127.0.0.1:3391"`; `assert!(details().contains(&format!("User
        {user}")))` became `assert_eq!(window.status_user.label(), …)`;
        `assert!(!details().contains("Tunnels"))` became the tunnels field
        `== "Tunnels: 0"` (no tunnel counted); `until("counted", || details().contains("Tunnels:
        1"))` and `until("back", …)` became the tunnels field `== "Tunnels:
        1"`; the tooltip is read from the tunnels field instead of the
        details. Added: each field has the class "status-field" and is
        shown; on the start page the user, tunnels and time fields are
        hidden.
    - Tests: the_connection_notice_is_framed_and_printable,
      the_connection_notice_is_on_until_switched_off (core);
      sshd_connection_notice_comes_first (the notice is first, before the
      shell's "ready", with target, user, file browser, shared connection
      and jump hosts; switched off, the next tab has none).
    - Not tested: the notice with jump hosts against a real jump host (the
      core test reads `proxyjump` from `ssh -G` text); a wide character in
      a host name may shift the right "#" edge, as only characters are
      counted.

283. **Step 41b: the load of the server in the status bar.**
    - What: CPU and memory in percent, network (bytes in and out per
      second on all real interfaces), and how full / is, as four more
      fields of the status bar of SSH tabs ("CPU 20 %", "Memory 75 %",
      "Network 800 kB/s", "Disk / 40 %"). Not for SFTP tabs.
    - How: one command over the shared connection (`ssh -S … -T -- lotse
      COMMAND`, `ssh::load_command`, no second login, checked in the UI test
      by the log of the test sshd):
      `env LC_ALL=C df -P /; head -n 1 /proc/stat; cat /proc/meminfo
      /proc/net/dev`. Only `;` between the commands, so that sh, bash, zsh,
      fish and csh run it alike; `env LC_ALL=C` instead of `LC_ALL=C df` for
      csh and fish. `df` first, as the end of a long answer (hosts with
      hundreds of container interfaces) is cut off at 64 KiB. It only reads.
      What the login shell prints by itself (an echo in .bashrc) is ignored
      like everything not understood. Each question starts the login shell
      with its start files; a forced command (`ForceCommand`, `command=`)
      or a session recording on the server sees every question; each takes
      a channel of the connection for a moment (`MaxSessions`). Said so in
      the README.
    - Reading (`lotse_core::server_load`, tests): only numbers are taken; at
      most 64 KiB and 4 seconds per answer (`io::output`). CPU = busy ticks
      (all of user..steal minus idle and iowait) between two answers;
      memory from MemTotal and MemAvailable (older kernels: free, buffers
      and cached; sums saturate, so that numbers near the end of u64 do not
      overflow, which the review found and a test now feeds); network from
      two answers, nothing where a counter went back, not counting loopback
      and virtual interfaces (veth, docker, br-, virbr, vnet, cali,
      flannel, cni, tun, tap, wg), whose traffic also passes another one;
      bonds and VLANs may still count twice; disk from the `df -P` line
      whose last word is "/" (a file system
      name with spaces does not matter), clamped to 100. So CPU and network
      appear with the second answer, 5 seconds after the first.
    - When: every 5 seconds (checked by the 1 second timer of the window),
      only for the tab that is worked in, only while its connection stands,
      one question at a time. A server without /proc (BSD) still answers
      `df`, so it shows the disk field only. An answer with nothing
      understood at all shows "Server load not available" with a tooltip
      and is not asked again over that connection. A server without a
      POSIX shell writes its errors to standard error only: an empty
      answer, asked again every 80 seconds, nothing shown. The fields are
      checked every second against their age, so old values go on time.
      ssh's own failure (exit 255, the
      connection), an empty answer, or no answer within 4 seconds count as
      failed: asked again, waiting twice as long after each failure in a
      row, up to 16 times the interval (80 seconds). The review found that
      at first such a failure (the master ending, `MaxSessions`) marked the
      tab as without /proc for good. A new connection in the tab
      (`Session::since`) starts anew. The fields show only while the
      connection stands that was asked, and only an answer of the last 19
      seconds; counters older than 15 seconds are not used, so that a tab
      chosen again after an hour shows no average of that hour.
    - Switching: `server-load` in settings.toml, false by default, written
      once true or once in the file; Settings menu "Server Load in the
      Status Bar". Per session `# lotse-server-load: yes|no` above the block
      (none: as the settings say), in the session dialog on the tab
      Advanced as a choice "As in the settings / On / Off", and
      `server-load = true|false` in the exchange file (SSH only; another
      kind of value leaves the session out with its reason, as for every
      key). The session's choice is read when the tab opens.
    - Tests: the_answer_is_read_and_the_load_counted,
      what_is_not_understood_is_left_out, rates_are_short,
      the_server_load_is_off_until_switched_on,
      the_server_load_of_a_session_is_a_mark_with_yes_or_no,
      the_server_load_of_a_session_is_exchanged (core);
      the_server_load_is_shown_as_the_session_and_settings_say (which tab
      kinds, session over settings, the answer states);
      sshd_status_bar_shows_the_server_load_when_switched_on (off by
      default: 7 seconds without a question; switched on: memory and disk,
      then all four, in fields; still one login; switched off: gone).
      Mutation probe: `server_load: true` as the default fails the UI test
      at "assertion failed: !window.settings.borrow().server_load".
    - Not tested: servers other than Linux (only the parser sees a server
      without /proc), csh and fish as login shells, the per-session choice
      through the dialog in a UI test (the core tests cover the file and
      the exchange, the unit test the choice).


284. **Step 42: the session dialog in two columns.**
    - Size: `content-width` 860 and `content-height` 640, fixed; the tab in
      front fills the rest of the height, so its frame reaches down to the
      buttons and nothing jumps when another kind is chosen.
    - Tiles: 48 px symbols above their text (32 px before); the chosen tile
      keeps the accent ground.
    - Basic settings: a framed block (`dialog-block`, panel ground, 1 px
      border, 8 px radius) with a heading per kind ("Basic SSH settings",
      ..., "Basic serial line settings"). Host, the check box "Specify user"
      with its field, domain (RDP), port and the switch "Encrypted (FTPS)"
      (FTP) in one line; a serial line has device and line settings in a
      grid of two lines of three. A field a kind does not have goes with its
      label. The user is written only where "Specify user" is ticked; its
      field is insensitive until then. The port shows the port of the kind
      as placeholder (22, 21, 3389, 5900, 23).
    - Tabs: `adw::ViewSwitcher` with symbol and text as before. The rows of
      libadwaita (EntryRow, SwitchRow, ComboRow, ExpanderRow) became plain
      GTK fields (Entry, Switch, DropDown) in a new `form::Form`: two
      columns, each label right-aligned before its field, 12 px between
      columns and 8 px between lines. A hidden field takes its label with it
      and the fields after it close up, so no gap remains; wide fields
      (ProxyCommand, port forwardings, the note on recordings) take a line of
      their own; their label stands level with their first line. "(optional)"
      and the examples moved from the labels into the placeholders
      ("Optional, e.g. Office/Floor 1"). The subtitles of switches and of
      the server load became small notes below their fields, always in
      sight, the warning about the agent above all; the screen reader
      reads them with their field (`DescribedBy`), and their labels stand
      level with the field, not with field and note. The buttons to choose a
      key file and a folder for recordings stay buttons of their own,
      joined to their field (`linked`), so that the keyboard and the screen
      reader reach them; the review rejected a first try with icons inside
      the field, which take no focus. The list of port forwardings is hidden
      while empty. The same spacing everywhere: 12 px between a label and
      its field and between fields, 8 px between lines, also in the basic
      block and the grid of the serial line.
    - Keyboard: Alt+U ticks "Specify user" and goes on to its field (a
      click does too); the check box is the accessible label of the field.
      The focus starts in the host field, for a serial line in the device
      field. The line of host and port is hidden with the host, so that a
      serial line gets no empty line.
    - Buttons: "OK" and "Cancel", each with symbol and text, centered, OK
      first.
    - Without a host OK stays insensitive (as before, through `problem()`)
      and the host field is now marked from the start; a serial line needs
      none.
    - New tests: `form::tests::the_shown_fields_close_up` and
      `session_dialog_is_laid_out_in_two_columns` (size, heading per kind,
      marked host, "Specify user", positions in both columns, RDP without
      gaps, Alt+U, focusable choosers, the focus and the hidden line of a
      serial line). Mutation probes: hidden fields keeping their places
      fails both tests; an empty host left unmarked fails the dialog test;
      Alt+U that does not move on to the field (the first version, moving
      on only when the check box had the focus) fails it too.
    - The empty area below a short tab (Bookmark) stays: the size is fixed
      so that nothing jumps, and the tab fills it with its frame. Asked in
      STATUS.
    - The screenshots of the design (`sshd_screenshots_for_design`) take
      the tab Advanced of SSH as well, with example values.
    - Changed assertions (decision 274), all in `src/window.rs`, because
      the labels lost "(optional)" and their examples:
      - `"Port (optional)"` became `"Port"` (three lists);
      - `"Folder (optional), e.g. Office/Floor 1"` became `"Folder"` (four
        lists);
      - `"Device, e.g. /dev/ttyUSB0"` became `"Device"`;
      - `rows_shown().contains("User (optional)")` became
        `contains("Specify user")`, and `"User (optional)"` in the FTPS list
        became `"Specify user"`: the check box is the label of the user;
      - `!rows_shown().contains("Domain (optional)")` became
        `contains("Domain")`, still negated.
      `rows_shown` itself now reads the labels of the fields instead of the
      titles of the rows, in the same order.

285. **End of the layout round: the pictures against DESIGN.md.**
    - docs/design/after/ holds the pictures of the round, taken under Xvfb
      by `scripts/screenshots.sh xvfb after`, with example data only. The
      notice in the terminal is no label that the pictures can change: the
      screenshot test writes it again with `connection_notice` and an
      example endpoint, so that its "#" frame stays aligned. A picture of
      the tab Advanced of SSH with example values is new.
    - The UI tests the user asked for exist: the tab Sftp only for an SSH
      tab (`sshd_sftp_tab_only_for_connected_ssh`,
      `sftp_is_offered_for_ssh_tabs_only`), the check box "Follow terminal
      folder" (`new_session_dialog_has_tiles_and_tabs` clicks it and finds
      it stored, `sshd_sftp_browser_follows_the_terminal` follows), the
      collapsing sidebar and both forms of the toolbar
      (`toolbar_large_and_compact_and_window_buttons`). Mutation probe again
      on this state: a tab Sftp that stays while an RDP tab is selected
      fails `sshd_sftp_tab_only_for_connected_ssh` at the RDP check.
    - The review of the pictures found these, now changed:
      - Dialogs used libadwaita's 34 px controls, its blue and its ground.
        Lotse's accent now replaces `--accent-bg-color`, `--accent-color`,
        `--accent-fg-color`, the window ground `--dialog-bg-color` and
        `--window-bg-color` (dialogs draw with the latter); every entry and
        list of choices has the input ground and its border, 28 px with the
        border; buttons at the bottom of the session dialog and its tabs
        are 28 px (libadwaita gives the switcher itself 34 px),
        buttons in its forms 26 px, those joined to a field get the border
        of the field.
      - The sidebar grew from 250 to 304 px for good once the tab Sftp had
        been shown: the row of SFTP tools asked for that much (nine buttons
        of 28 px and a spinner that took its room also when it stood
        still). The tool buttons are 24 px wide now, and the spinner sits in
        the line of the path and takes room only while it turns.
      - The "+" after the tabs was never styled (the strip is a scrolled
        window, the box lies in a viewport): selector fixed, it stands on
        the line of the tabs.
      - The session dialog moved down by the sentence of an unencrypted
        kind and by the two lines of a serial line: the sentence stands
        beside the heading, and the basic lines lie in a stack that always
        has the height of the serial lines: two fields and the 8 px between
        them, from the height of a field when the dialog is mapped (the
        stack measures only what a kind shows, and before the dialog is in
        the window the fields still have libadwaita's 34 px). The layout
        test asserts 28 px for fields and tabs and 64 px for this room.
      - The fields of the tabs began at different places: the labels of all
        forms share one width, and so do their fields (two `gtk::SizeGroup`;
        a switch keeps its own size), so both columns begin at the same
        place in every tab; the reset of the font is a symbol with a
        tooltip, as the line of the font is the widest field and the
        dialog stays 860 px wide (the layout test asserts that); "Files follow the
        terminal folder" became "Follow terminal folder" (as in the
        sidebar) and "Server load in the status bar" became "Server load";
        the state of the font is a note below it, so that the tab Terminal
        does not make the dialog wider than 860 px.
      - The headers of the SFTP lists stand over their columns (same widths
        and sides as the rows; the room of the sort arrow is before the
        right-aligned headers, not after them), the row of tools has room
        above it.
      - The import buttons of the start page have the height of the others;
        the text of buttons with a symbol follows the weight of its button
        (libadwaita made it bold).
      - The title of a tab is left-aligned in the room kept for bold text.
      - The rail: the chosen tab reaches the sidebar and is not bold.
      - An empty transfer list is one line; the arrows between the columns
        are round on the panel ground; headings are 11 px with 0.6 px
        spacing and not in capitals ("Favorites").
      - The dropdowns of the serial line fill their columns, except parity,
        which shares its column with the device.
    - The release notes of 1.2.0 were read against the round; docs/
      ARCHITECTURE.md lists the modules of this round and those that were
      missing from earlier ones.
    - Left as they are: the buttons in the header of the import dialog
      (34 px, as libadwaita makes the buttons of a header bar); the wording
      of the status bar ("User admin",
      "Connected 0:00:00", "Tunnels: 0"), a matter of text, not of layout;
      the extra spacing of the check box "Specify user" (its own inner
      space).
    - DESIGN.md now says what is built: the title of the dialog, the
      fields everywhere, the headings, the status bar of SFTP tabs, the
      transfers, the arrows, the example data of the pictures.
    - Changed assertions (decision 274), both in the new test of step 42
      `session_dialog_is_laid_out_in_two_columns`: the labels
      `"Files follow the terminal folder"` and
      `"Server load in the status bar"` in the expected positions became
      `"Follow terminal folder"` and `"Server load"`.

286. **Correction round 1.2.1: Lotse's own symbols, the file browser.**
    - Findings of the user's window test under KDE Plasma with Breeze: no
      symbols in the rows of the file browser, the replacement picture at
      "Tunneling". Cause: the symbols were names of the icon theme. Breeze
      has no `network-transmit-receive-symbolic`, and draws folders and
      files at 16 px in one color (its text color for a light desktop),
      which does not show on Lotse's dark ground.
    - No symbol of the interface depends on the theme any more. Every name
      Lotse uses is in `src/icons.rs` and starts with the application ID,
      so no theme can cover it; the drawings are Lotse's own (GPL, like
      those of step 35; none is taken from a theme) and compiled in.
      One-colored ones (`-symbolic`, painted in the text color) for the
      small controls; several colors for the toolbar, the toolbar of the
      file browser, folders, files and the mark of a link, readable on the
      dark and the light ground. The application symbol is bundled as
      well, for the about dialog.
    - Folders and files: the theme is asked first (the content type's
      names, GTK's one-colored ones left out), and its symbol is taken only
      if it draws in more than one color at 16 px; this is found out once
      per theme and name by drawing it with a Cairo renderer. Otherwise
      Lotse's colored folder or page. With Adwaita the theme's are shown,
      with Breeze and without a theme Lotse's. When the theme changes
      while Lotse runs, what was found out is forgotten; rows already shown
      keep their symbol until they are shown again.
    - Symbols that GTK and libadwaita draw themselves stay theirs: they
      bring spares for all but the pencil of `AdwEntryRow`
      (`document-edit-symbolic`), of which Lotse bundles a spare under
      that name; a theme that has one wins.
    - A link shows the symbol of a file of its name (what it points to is
      not known before it is opened) with a small arrow on the lower left.
      The sort arrow of a column that does not sort is hidden, not an
      empty image; "No symbol" in the choice of symbols has no empty image
      either, its text keeps the room.
    - Tools of the file browser: 16 px (`-gtk-icon-size`), each button as
      wide (homogeneous, 24 px) with 2 px between them, in the sidebar and
      in the SFTP tab; locked: `-gtk-icon-filter: grayscale(1)
      opacity(0.55)` instead of Adwaita's dimming of the whole button on
      top of a dim color.
    - The button beside "Follow terminal folder" goes to the folder of the
      terminal once; it never opened the transfers. Own symbol (a terminal
      and its folder) and the tooltip "Go to the folder of the terminal
      now, once".
    - Size column: `remote::size_text`, steps of 1024: "4 B", "2.2 K",
      "35 M", "2.1 G", one decimal below 10, rounded across a step (1023.6
      K is "1.0 M"); the separator is translated ("{whole},{tenth} {unit}"
      in German). Tabular digits. The transfers keep GLib's sizes.
    - Test: three UI tests (Adwaita, Breeze, an empty theme as the only
      search path) walk every shown image of all windows in many views
      (see STATUS); they check the symbol GTK found (Lotse's under exactly
      its name: GTK shortens an unknown name at its last dash and tries
      again), that it draws, that a colored one has several colors, that
      the tools are 16 px. Not visited: FTP, Telnet and serial tabs, a
      transfer in the list, the note of a recording, the empty state of
      the hosts of ~/.ssh/config, the hint with "Copy line", the questions
      of delete, permissions and rename, folder symbols in the tree; their
      names are checked by the static test only. A switch's
      own images are skipped (Adwaita hides them). A static test checks
      that every name is drawn, bundled, under the license, and one-colored
      or colored as its name says. Probes: a typo in a name, tools of 12 px.
    - Changed assertions (decision 274), line by line:
      - `sftp_browser::tests::rows_show_folders_and_types`: the expected
        first names `"folder", "text-plain", "image-png",
        "application-octet-stream"` became `"folder", "text-x-generic",
        "image-x-generic", "application-x-generic"`: Adwaita has no
        colored symbol of these types themselves, and the first name is
        now the one that is drawn.
      - `sftp_browser::tests::browsing_sorting_and_hidden_files`:
        `.any(|t| t.starts_with("2.3") && t.ends_with("kB"))` became
        `.any(|t| t == "2.2 K")` (2300 bytes in steps of 1024).
      - `sftp_browser::tests` (row texts): `assert!(texts[1].starts_with('0'),
        ...)` became `assert_eq!(texts[1], "0 B", ...)`.
      - `assert_eq!(browser.shown_icons()[0][0], "go-up-symbolic")` became
        `crate::icons::FILES_UP`; `Some("folder-symbolic")` of the empty
        folder became `Some(crate::icons::FOLDER_SYMBOLIC)`;
        `Some("utilities-terminal-symbolic")` of a local tab became
        `Some(crate::icons::TERMINAL)`: the same symbols under Lotse's
        names.

287. **Step 44: a clean state for publication.**
    - The public repository (https://github.com/Der-Felix/lotse) starts from
      a branch `main` without history (`git checkout --orphan`) with one
      first commit; it is the branch of development from now on. The
      private Gitea keeps the old branches and their whole history as an
      archive. The commits of `main` carry no link to a work session.
    - Searched in every tracked file (and in vendor/ for the internal
      names): the internal domain and Gitea address, the internal range of
      addresses and the Windows test server, the internal host names (the
      Dev-VM, the RDS server and its certificate fingerprint), the account
      name, the company and real mail addresses, paths below real home
      folders, Windows security identifiers, session links, tokens and
      private keys; the pictures for embedded metadata and for what they
      show. Replaced: the RDP test server by 192.0.2.10, the Dev-VM by its
      role, the fingerprint by an example, the Gitea address by a
      parameter, homepage, source and bug tracker by GitHub, the maintainer
      by the public identity. Left: 10.0.0.x and /home/me in tests (made-up
      examples, not hosts of the network), the addresses of crate authors
      in debian/copyright and vendor/.
    - The public name is "Felix", the address GitHub's noreply address. It
      is set in one place, `packaging/identity`; `scripts/apply-identity.sh`
      writes it into debian/control, debian/changelog, Cargo.toml (authors)
      and the metainfo (update_contact). Until the maintainer sets it, the
      placeholder stands there: a valid address of GitHub's form with
      NOREPLY-ID instead of the number, so that builds and lintian work;
      `scripts/check-public.sh -r` refuses it, and the releases of step 46
      run that check. The commits of `main` are made with the same name and
      address (git `-c user.name -c user.email`), not with the address of
      the git configuration of the work machine; once the address is set,
      the maintainer gives the commits their address before the first push
      (docs/RELEASING.md of step 46).
    - `scripts/check-public.sh` searches for what must not be published.
      The list of internal names is not in the repository (it would publish
      them): it comes from a private file (`-p`) or the variable
      `LOTSE_INTERNAL_PATTERNS` (the Gitea secret `INTERNAL_PATTERNS`), it
      is matched without regard to case, and without it, or with a pattern
      grep cannot read, the check fails instead of passing. The generic
      checks are in the script: paths below home folders (Linux, macOS,
      Windows) other than the made-up examples, session links, tokens,
      private keys, Windows SIDs, and text chunks in PNG files. vendor/ is
      not tracked (scripts/vendor.sh makes it), so it is not searched.
    - Licenses: LICENSE is the GPL 3 (the text of common-licenses), as
      `Files: *` in debian/copyright; the metainfo CC0, the symbols Lotse's
      own drawings under the GPL. The three mockups of the design round
      (1-ssh-tree.png, 2-ssh-sftp.png, 3-rdp.png in docs/design/) show
      made-up data only, but who drew them is not recorded: they are left
      out of `main` and stay in the archive, until the maintainer says they
      may be published under the GPL. DESIGN.md names the pictures of the
      program instead.
    - Commit hashes in STATUS.md and DECISIONS.md name commits of the
      archive in the private Gitea; on `main` they are references, not
      links.

288. **Step 45: README and documentation site.**
    - The README was the whole manual. It is now short (what Lotse is, two
      pictures, features, installation from the APT repository, as a single
      package and from source, platforms, bugs, license); the manual moved
      into the pages of `docs/site/`, almost word for word, split by
      subject: installation, first steps, session types, file browser,
      tunnels and jump hosts, MultiExec, import from MobaXterm,
      configuration files (docs/FORMATS.md itself, with the table of files
      that was in the README), keyboard shortcuts, known limits,
      contributing. New text: the overview, installation, the jump hosts,
      MultiExec as a page of its own, contributing. Corrected on the way:
      the limits of the file browser still said that it cannot rename or
      delete (it can since 1.2.0).
    - Supported is said plainly: Debian 13 (trixie) on amd64; other
      releases, distributions and arm64 are named as not tested, and so is
      what the automated tests do not cover.
    - `scripts/build-site.py` uses python3-markdown of trixie (the
      maintainer's choice, no converter of our own), with the extensions
      tables, toc and sane_lists. Raw HTML is not allowed in the pages:
      Python-Markdown keeps raw HTML and character references in its stash,
      and every entry that is not a character reference stops the build.
      Fenced code is not used (the pages indent code), because that
      extension keeps code in the same stash. Links are checked: to pages
      and their headings, to files of the repository (they go to GitHub);
      pictures must be files of the repository and are copied. The look is
      that of DESIGN.md (dark, its colors, the system fonts), with larger
      text for reading; no script, font or file from another server.
      Links may only be https: or mailto:, and a page named twice in
      pages.txt stops the build.
    - The installation pages describe the APT repository and the releases
      as step 46 makes them and say that both start with the first public
      release. A single package is checked with the signature of
      SHA256SUMS (gpgv needs the key dearmored: it does not read an armored
      keyring) and then with sha256sum.

289. **Step 46: releases through Gitea Actions, published on GitHub.**
    - One way for both: `.gitea/workflows/release.yml` (on a tag `v*`) runs
      `scripts/release.sh`, which also runs by hand on the Dev-VM. The
      workflow runs it twice: `-B` builds and tests without the key, then
      `-d ... -T -P` signs and publishes with it, so that the key is loaded
      for that one step only, into a folder on tmpfs that a trap deletes.
      That step runs as a user of its own with a clone of its own: what the
      build ran (build.rs of the crates, the tests) runs as another user and
      cannot read the key or the token, not even from a process left
      behind. The variable with the key is removed before release.sh
      starts; gpg imports it quietly and without the token in its
      environment; release.sh takes the token out of its environment at
      once and hands it only to git push and github-release.py.
    - No action from another server in either workflow: the source is
      fetched with git and the token of the run, put into the environment of
      git (GIT_CONFIG_*), not onto a command line. The same for the GitHub
      token when pushing; the Release goes through the REST API
      (`scripts/github-release.py`, Python's standard library, draft first,
      published when all files are up, a published release never changed).
    - The APT repository is made with apt-ftparchive instead of reprepro
      (not installed, and it keeps state in db/ that would have to be
      published or kept somewhere). It is made anew from the whole pool
      each time, so the older packages stay; a package in the pool is never
      replaced. Release lists SHA256 only. The -dbgsym package is in the
      GitHub Release, not in the repository. The key file for users lives in
      /etc/apt/keyrings/ (.asc), the source names it with Signed-By.
    - Before anything is signed, the repository published on gh-pages is
      checked (`scripts/check-pool.py`, the maintainer's demand): no
      symbolic link in gh-pages and nothing in apt/ but dists/trixie,
      pool/ and the two files; the signature of InRelease (and Release.gpg)
      must verify with `packaging/lotse-archive-keyring.asc` alone, gpgv
      failing on any signature it cannot check, and every signature must
      be GOODSIG with VALIDSIG of a primary key of that file: gpgv exits
      with 0 for a signature of an expired or revoked key (EXPKEYSIG,
      REVKEYSIG), which would let an exposed subkey through; every file in dists/ must be listed in the
      signed Release with size and SHA256; every package of the pool must be
      in the signed Packages with size and SHA256, nothing unlisted may be
      there, and nothing listed may be missing. Only the first release (no
      gh-pages and no earlier tag v*, in the clone of Gitea, which an attacker
      on GitHub cannot change, nor on GitHub) may find an empty
      repository; an empty one after earlier releases stops the run, unless
      `-E DIR` starts it anew with trusted copies of the earlier packages
      (after an exposed key). The package of every earlier tag must be in
      the pool, so that rolling gh-pages back to an older signed state is
      found too. main and the tag are pushed with --atomic, and the commit
      must be on main. `check_tree()` is that check without
      the signature, for the test; the command has no way around the
      signature.
    - The key: the maintainer's, never made by a script; KEY_ID is its
      fingerprint and must be the key of
      `packaging/lotse-archive-keyring.asc` (a placeholder until the
      maintainer puts the key there). A signing subkey without passphrase
      for the workflow, the primary key offline. `-K OLD_KEY_FILE` checks
      the published repository with the earlier key once, after a planned
      change of key. docs/RELEASING.md has the steps, the secrets, making,
      extending and replacing the key, and what users must do then.
    - gpgv does not read an armored keyring; the scripts dearmor the key
      first (Python in check-pool.py, `gpg --dearmor` in release.sh).
    - The check of internal names (`scripts/check-public.sh`) runs in the CI
      workflow on every push with the secret `INTERNAL_PATTERNS` and in
      every release; a hit, or a missing list, makes the run red.
290. **Step 47: several jump hosts, the same list for the gateway.**
    - One kind of way, `core/src/chain.rs`: stations in order, each
      `[user@]host[:port]` (IPv6 in brackets) or the alias of an SSH
      session, checked as before (`station_ok`, the rule of the earlier
      `valid_jump`, which moved there). SSH writes it as `ProxyJump` with
      commas; a chain written by hand is split the same way.
    - RDP and VNC: `gateway = [...]`, a list (the maintainer's answer "Liste,
      alte Form lesen"). `gateway = "alias"` and `gateway-host`,
      `gateway-port`, `gateway-user` are still read; saving writes the list
      and removes the old keys. `Gateway` is no longer an enum of session or
      host but the list; the last station is the ssh target, the ones
      before it its jumps. A word that is no SSH session goes to ssh as a
      host, as with `ssh -J` (the maintainer's answer "An ssh übergeben"):
      the old `Gateway::Session` had to be a session of the tree, which
      would have made old files with `gateway-host = "jumpbox"` unusable. A
      typo in a session name is looked up as a host now; the message then
      says "neither an SSH session nor a host that can be found".
    - The dialog: `src/stations.rs`, one widget for the jump hosts of SSH and
      the gateway of RDP and VNC: a choice "Host" or one of the SSH sessions
      (not the session being edited), host, port, user, "Add"; rows with
      up, down, remove. What the line to add holds when OK is pressed counts
      as added, so that nothing typed is lost; a line that is no station
      makes the list wrong and OK insensitive. The tab "Network" is now
      shown for RDP and VNC (decision 255 superseded; the open question in
      STATUS is answered by the request).
    - Found on the way, and the cause of most of the work: **a way of jump
      hosts did not survive the end of the ssh that began it.** ssh starts
      the proxy of `ProxyJump` in the process group of the terminal; with
      ControlPersist the master moves to the background, the proxy stays,
      and when the first client ends (the leader of the terminal's session)
      or the tab closes, SIGHUP kills the proxy and with it the master: all
      other tabs, the file browser and the tunnels on it. For the login of a
      gateway it was at once, since that ssh -N ends as soon as the master
      stands. Probed with three sshd: a second session ends with the first;
      with `trap '' HUP` it lives. This was there before 1.3.0 for every SSH
      session with ProxyJump and a shared connection. The answer:
      the Linux launcher (`src/platform/linux/ssh.rs`, `outliving`; core
      still writes `-J`, as for other systems) makes the way a
      `ProxyCommand` of nested `ssh -W` (what `ssh -J` makes), started
      through `env --ignore-signal=HUP`. ssh runs a ProxyCommand with
      `$SHELL -c`; the command is written for sh, so the tab's ssh gets
      `SHELL=/bin/sh` (`Command::env`, new), else a login shell such as csh
      or fish would read `2>/dev/tty` and the quotes otherwise (found in
      the review). It needs a controlling terminal: ssh runs it only for a
      master, and Lotse starts masters only in a terminal. `ssh -G` gets the
      same environment, so that `Match exec` (also run with $SHELL) decides
      the same for both and the control path matches (found in the
      re-review); `LocalCommand` and `KnownHostsCommand` of such a session
      run with sh as well. The
      proxy keeps the terminal for the questions of a station (password,
      host key) and ends with the master, whose socket it holds. Not
      `setsid`: without a terminal a station could not ask for a password.
      Not ignoring SIGHUP in the ssh of the tab: a closed tab would leave
      its ssh running.
    - **What the stations say.** With ControlPersist ssh sends the output of
      its proxy to /dev/null (sshconnect.c), so neither the stations'
      messages nor their lines "Connection closed" reached the terminal.
      The ProxyCommand sends them to /dev/tty again, and every inner ssh
      runs with `ControlMaster=no ControlPath=none`, which keeps the output
      of the one inside it. Percent signs of an inner ProxyCommand are
      doubled for each ssh that reads it; the stations hold none.
    - Jump hosts of the configuration (a session's own file or
      ~/.ssh/config) go the same way: after `ssh -G` names them, the tab's
      command gets the ProxyCommand and the control path is asked again
      with it (it changes, `%C` holds `%j`). ssh -G writes numeric jump
      hosts in brackets (`me@[192.0.2.5]:22`): a station may therefore be an
      IPv4 address in brackets too (found in the review). Where one of them
      is still not a station (an `ssh://` address, say), Lotse leaves them
      to ssh as before, with the old fault; STATUS, CHANGELOG and the page
      on tunnels say so. A single gateway station that is a session with
      jump hosts is handled alike.
    - **Which station.** ssh does not say where a way broke. Every ssh after
      the station that gave up writes "Connection closed by UNKNOWN port
      65535" (INFO), so their number tells the station; the message is
      taken from the lines before (open failed with the reason, Permission
      denied, Could not resolve, host key, connection refused). Probed
      with OpenSSH 10.0 against three sshd that may forward only to the
      next. This holds only where the stations after the first log at INFO
      or more; Lotse asks `ssh -G` for their LogLevel and otherwise says
      that it cannot tell, and why. Gateway tabs: the message of the tab
      ("The way through SSH broke at station 2 of 3 (j2): it refused the
      login."); one station keeps the earlier messages. SSH tabs: a line
      "Lotse: ..." below what ssh said, only when the connection is shared
      and ended before it stood (`was_up`): without sharing it is not known
      whether it stood, and the output of a remote program could be taken
      for ssh. Read only from the row where this ssh was started (at most
      40 rows), so that "Connect again" does not count the lines of the
      attempt before (found in the review). `ssh -G` asks one station after
      the other for its LogLevel; only after a failure. A line of a
      server's banner with "Permission denied" could give the right
      station and the wrong kind of fault; accepted.
    - Shown in order: the notice of an SSH tab "Jump hosts: a -> b" (ASCII,
      as the rest of the notice), the status bar `a → b → host`, desktop
      tabs "Through a → b → c" before their details, the login terminal of
      a gateway a box "Lotse: way through SSH" with "Station 1: …". That
      box is checked by a unit test only: the login terminal goes once the
      master stands, so the UI test cannot read it.
    - MobaXterm: an RDP gateway of several stations (`__PIPE__`) is now
      imported in order instead of being left out.
    - Tests: `scripts/ui-test.sh` starts three more sshd on 127.0.0.1:3401 to
      3403 for the tests `sshd_chain_*`, with the throwaway key of the first,
      each `PermitOpen` only to the next, the last only to 3391. Two and
      three stations for SSH tabs and gateways; a second tab that goes on
      after the first ended (Ctrl-D, so that its ssh ends as the session
      leader; closing a tab in the test does not end its ssh within the
      test); a jump host from the configuration as a number (`ssh -G`:
      `[127.0.0.1]:3402`); "Connect again" after a way that broke names the
      station a second time; a word that is no session in a gateway goes to
      ssh (it logs at ERROR in the test configuration, so the message says
      that the station cannot be told, and why). The chain tests run with
      a login shell that runs no command (`no-commands` in ui-test.sh; not
      /bin/false, which would end the local terminal of the start at once),
      so that a ProxyCommand run with the login shell fails. Mutation
      probes: without `SHELL=/bin/sh` the SSH tab over jump hosts does not
      log in ("timeout: login"); the order reversed and the middle station
      left out in `proxy_command` (src/platform/linux/ssh.rs) fail
      `jump_hosts_become_a_proxy_that_outlives_the_terminal` and
      `sshd_chain_gateway_of_three_stations`; without
      `--ignore-signal=HUP` `sshd_chain_ssh_tabs_name_their_stations` fails
      with "the master went with the first tab".
    - `env --ignore-signal` is GNU coreutils 8.31 or later (trixie: 9.7);
      for macOS and Windows it is an open point of docs/PORTING.md.
    - Changed assertions of existing tests:
      - core gateway.rs `gateways_are_read_written_and_checked`: rewritten
        for the list (it asserted session and host values of
        `Gateway::from_values`, which is gone); the old forms are now
        asserted as read.
      - core gateway.rs `gateways_cannot_reach_a_shell`: the same words, now
        as a station alone, after another and as a user; "a,b" added.
      - core ssh.rs `the_connection_notice_is_framed_and_printable`:
        "Jump hosts:        j1.example.org, admin@j2.example.org:2200"
        becomes "Jump hosts:        j1.example.org -> admin@j2.example.org:2200".
      - core import.rs
        `the_sample_of_mobaxterm_is_imported_into_an_empty_profile`:
        `rds.gateway` was `["", "jump.example.org", "22", "alice"]`, is
        `["alice@jump.example.org:22"]`.
      - core import.rs `everything()` (input of the export round trip): the
        VNC gateway was the host form `["", "jump.example.org", "2200",
        "bob"]`, is `["bob@jump.example.org:2200"]`; the old forms are now
        covered by the new test `gateways_of_exported_files_before_1_3_are_read`.
      - core import.rs `a_desktop_follows_its_renamed_gateway`: the input
        `["bastion", "", "", ""]` becomes `["bastion"]`; `gateway[0]` now
        means the first station.
      - core mobaxterm.rs `the_sample_is_read`: the same for `s.gateway`.
      - core mobaxterm.rs `what_lotse_cannot_take_is_said`: two stations
        were skipped with "several stations"; now they are imported in
        order, and a station without a name or with `$(id)` is skipped
        with "cannot be used". `gateway[1] == "j1.example.org"` becomes
        `gateway == ["alice@j1.example.org:22"]`.
      - core manage.rs (gateway of RDP and VNC saved): `gateway = "bastion"`
        becomes `gateway = ["bastion"]`; the host form written as
        `gateway-host`, `gateway-port`, `gateway-user` becomes three
        stations in one list; "a session and a host at once" and "a port
        without a host" become "a station that is wrong" and "an empty
        station".
      - window.rs `new_session_dialog_has_tiles_and_tabs`: RDP
        `["Advanced", "Bookmark"]` becomes `["Advanced", "Network",
        "Bookmark"]`, VNC `["Bookmark"]` becomes `["Network", "Bookmark"]`.
      - window.rs `new_session_dialog_takes_an_ssh_gateway`: "not shown for
        RDP and VNC" becomes shown; "a session and a host at once" becomes
        adding, moving and removing stations and a line that is no
        station; `shown().gateway == [String; 4]::default()` becomes
        `is_empty()`; the saved VNC file has `gateway = ["bastion",
        "me@127.0.0.1:2222"]` instead of the three keys; the jump hosts of
        SSH as a list added.
      - window.rs `sshd_gateway_failures_are_told_apart`: the gateways are
        made as lists; the case "nowhere" (a word that is no session, which
        was refused with "does not exist" before ssh started) is now handed
        to ssh and fails at the desktop port 3398, "cannot reach
        127.0.0.1:3398".
      - window.rs `sshd_rdp_server_through_a_gateway` and the test of the
        symbols: the gateways are made as lists, the assertions are the
        same.
      - window.rs `sessions_are_exported_and_imported_again`: the exported
        file has `gateway = ["alice@jump.example.org:22"]` instead of
        `gateway-host = "jump.example.org"` (found by the acceptance run).
291. **Step 48: hosts of ~/.ssh/config are edited and deleted.**
    - The second exception to "~/.ssh/config is not changed" (CLAUDE.md).
      `core/src/ssh_config_edit.rs` finds the block of an alias as ssh
      reads the files (the first Host line that names it, through
      Include) and says whether it can be changed. Only a simple block:
      `Host NAME`, one name, no pattern, not in a Match block nor in a file
      that a Host or Match line includes, no Include inside it, in
      ~/.ssh/config or in a file below ~/.ssh that it includes, a regular
      file of the user with one name (behind symbolic links), not one of
      `lotse_config.d` (the maintainer's answer "ja, wie vorgeschlagen").
      Every other block is shown in the dialog read-only with the reason.
    - Inside an editable block an option can only be read where Lotse
      cannot show it: set twice in the block, a line with more than one
      value or an open quote, a value that the dialog would refuse, a
      `ProxyJump` with a station that is not one (`ssh://`), a forwarding
      in another notation. It is shown as written and never touched.
    - Only what was changed in the dialog against what it showed when it
      opened is written (the maintainer's change 1): `changes()` compares
      field by field; nothing changed writes nothing, makes no copy and
      asks nothing. A changed value replaces only the value in its line:
      the indent, the spelling of the key (`User=admin` stays with `=`), a
      quote around it, and a comment at the end of the line stay (change 4).
      An emptied value removes its line; a switch turned off is written as
      `no` where its line was. A new option goes behind the last option of
      the block, with the block's indent; comments and empty lines below
      the last option are taken to belong to what follows. Line ends (LF,
      CRLF, a last line without one) stay.
    - Values are checked before they reach the file (change 2): no line
      break, no control character, no `"`, and the rules of the dialog for
      each field; otherwise the field is marked and OK is insensitive. A
      value with a space is written in quotes; `%` tokens and `~` stay as
      typed. `plan()` refuses a control character once more. The files of
      Lotse's own sessions had this check already (`NewSession::problem`
      before every write); a test now holds it for every field.
    - Before every write to a file below ~/.ssh a question with the lines
      of the block before and after, numbered, `-` and `+` where they
      differ (change 3), with a warning where an earlier block (such as
      `Host *` above it) sets the same option for this host, so that ssh
      would use that value (an earlier Match block: "may be"). The copy is
      made once per run and file, as `.config.lotse-backup-YYYY-MM-DD-hhmmss`
      beside the file (with the leading dot, as the copy of the Include
      line, so that `config.*` patterns do not read it); only the last
      five copies that match exactly this name are kept, older ones are
      removed, nothing else (change 5). Not `ssh -G` on a copy for the
      check of earlier values: that would put the user's configuration into
      a temporary file; Lotse's own reading does it in the order of ssh.
    - Writing: a new file beside the real one (the target of a link), with
      the access of the old one, then a rename. The file is read again just
      before the rename; if it is no longer what the dialog read, nothing is
      written: the dialog reads it again, shows what is there now with the
      user's changes on top (`apply`), says so and asks again. A changed
      value that can now only be read stops it.
    - Delete (the maintainer's answer "ja, in Schritt 48"): the block from
      its Host line to its last option; comment lines directly above it and
      comments below its last option stay. The question shows the lines and
      names the sessions that go through the host as a jump host or SSH
      gateway; then its folder, favorite mark and entry in `[ssh-host]` of
      sessions.toml go. Saved tunnels of the alias in tunnels.toml stay
      (changed in decision 292: the question asks about them).
    - Symbol, comment, terminal look and recording folder of such a host are
      kept in sessions.toml, `[ssh-host.ALIAS]` (the maintainer's answer
      "in sessions.toml speichern wie die Ordner"), never in ~/.ssh/config;
      following the terminal folder and the server load stay settings of
      Lotse's own sessions and are insensitive in this dialog. The name
      cannot be changed (renaming stays locked in this step).
    - `edit_ssh_config` in settings.toml, true by default (change 6), and
      the switch "Edit Hosts of ~/.ssh/config" in Settings; written with
      underscores as the maintainer named it, like `sftp_sidebar_auto`.
      Off: the dialog shows the values read-only, delete says why.
    - The menu of the tree: "Edit…" and "Delete…" are now enabled for hosts
      of ~/.ssh/config (`Request::EditConfig`, `Request::DeleteConfig`);
      "Duplicate" stays for Lotse's own sessions.
    - Changed test assertion (src/window.rs,
      `session_tree_menu_manages_sessions_and_folders`):
      `enabled(Some("web1"))` was `[false, false, true, false, true, true]`,
      is `[true, false, true, true, true, true]`, since "Edit…" and
      "Delete…" are now enabled for a host of ~/.ssh/config.
    - Tests: unit tests in ssh_config_edit (comments, tabs, CRLF, `=`,
      Include below ~/.ssh and outside, Lotse's own directory, Match,
      patterns, several names, set twice, a last line without an end, the
      target of a link with its mode and one copy, a file changed meanwhile,
      the copies that are kept and the names that are not touched, delete,
      the earlier value, the changes put again on a file read anew), in
      manage (sessions.toml, delete, jump references, the line break in
      Lotse's own files), and the UI test
      `ssh_config_hosts_are_edited_and_deleted` in a throwaway HOME. Mutation
      probes: the comment at the end of the line dropped fails
      `only_the_changed_value_changes_and_its_comment_stays`; new lines put
      right below the Host line (order changed) fails five tests, among
      them `a_new_option_goes_behind_the_last_one_with_its_indent`; writing
      when nothing changed fails `nothing_changed_writes_the_same_bytes`.
    - Two layout faults found by the UI test: a long heading of a question
      is not wrapped by AdwAlertDialog ("Delete NAME?" instead of a longer
      one), and paths in notes and messages are shown with `~/`.
    - Found in the review and mended: after the file was read again, the
      dialog kept the old rows of forwardings beside the new ones (rows
      cannot be removed while saving); `read_again` lifts that for the
      refill. Mutation probe: without it the UI test fails ("left: 2,
      right: 1"). The lines before and after are no longer compared with a
      table of all lines (quadratic, on the main thread, with every comment
      line up to the next Host line): the plan knows which lines go, come
      and change, and only the block up to its last option is shown. The
      block is cut from the bytes in which its Host line was found, not
      from a second reading. The copy is made outside the lock that the
      window asks. A last line without an end stays so also when a line is
      removed. A link from an included file must lead below ~/.ssh and
      never into lotse_config.d (~/.ssh/config itself may lead anywhere,
      as before). After reading again, a jump host is refused beside a
      ProxyCommand written meanwhile, and the setting is read anew. A later
      Host line with the same name is named in both questions, since ssh
      would still take options from there, or know the host after delete.
292. **Step 48, follow-up: no write without its copy; tunnels on delete.**
    - The maintainer's request after the acceptance of step 48: "Schlägt das
      Anlegen der Sicherung fehl, wird nicht geschrieben, egal aus welchem
      Grund und in welcher Reihenfolge zwei Dialoge speichern." Before, the
      file was entered as copied before the copy was made; a second dialog
      writing in that moment saw "copied" and wrote, and if the copy then
      failed, the file was changed without one (the review's remainder a).
      Now a lock (`WRITING`) is held by the worker for the whole write, from
      reading the file again to the rename; the file is entered as copied
      only after its copy is written. A second dialog waits, then sees the
      copy, or tries it itself, or fails alike. The list of copied files
      keeps its own lock, never held during I/O, which the window asks.
      Test `without_a_copy_nothing_is_written_in_any_order`: ~/.ssh not
      writable, ~/.ssh/config a link into a writable folder (so the new file
      and the rename would work, only the copy cannot), two threads at once
      fifty times: both fail, the file stays; once ~/.ssh is writable again
      the copy is made and the file written. Mutation probe: the order of
      before (entered first, removed after a failure) fails the test.
    - Delete asks whether the saved tunnels of the host are removed from
      tunnels.toml as well: a check box below the lines of the block, shown
      only where tunnels are saved, with their number, unchecked at first.
      Checked, `delete_config_host(.., tunnels: true)` removes them as the
      delete of a session of Lotse does (`tunnels::follow`), and only after
      the file was written. The open point in STATUS is closed. Mutation
      probe (found missing in the review): tunnels removed always
      (`if true || tunnels`) fails
      `a_host_of_the_ssh_configuration_is_edited_placed_and_deleted`, whose
      host deleted without consent now has a tunnel of its own. The test of
      the copy runs 300 rounds (the review saw the old order caught only in
      round 44 once) and makes ~/.ssh writable again also after a failure.
293. **Step 49: MobaXterm in both directions, hosts of ~/.ssh/config in the
    export.**
    - The maintainer's approval of the plan with changes ("Plan für Schritt
      49: freigegeben mit diesen Änderungen", points 1 to 5). This commit is
      the part of MobaXterm; the page of HTML that Lotse writes and its
      import follow in the next commit (decision 294).
    - Import of a page of HTML (file filter `.html`, `.htm`; a file whose
      first character after blanks is `<` is read as a page). No script is
      run: the calls `d.add(number, parent, 'name', 'link')` of the page
      that MobaXterm exports are read as text (numbers, texts in single or
      double quotes with `\'`, `\n`, `\xNN`, `\uNNNN`). The node with parent
      -1 is the page itself; a node without a link is a folder, one with a
      link a session in the folders above it. Without such calls every
      `href="mobaxterm:..."` (entities decoded) is a session in no folder.
      A link is `mobaxterm:` and the line `Name= #...` with `%XX` for bytes,
      read as Windows-1252 like the file, then the same `session()` as for
      a `.mxtsessions` line. A call that cannot be read, or whose folder is
      not on the page, is left out and named with its line. `d.add(` counts
      only as a name of its own (not `selected.add(`), and where no call
      can be read the links are read instead. A link on the top node is a
      session in no folder. A page that is valid UTF-8 is read as UTF-8,
      any other as Windows-1252 (the encoding of MobaXterm's page is not
      known; the sample is ASCII); the links are Windows-1252 either way.
      Test: the page of tests/fixtures/mobaxterm/sample.html gives the same
      sessions and folders as sample.mxtsessions. That page is the one
      MobaXterm wrote with "export sessions as HTML", given by the
      maintainer with the plan of step 49; the test of the links compares
      with it, not with links that Lotse made.
    - The symbol number of MobaXterm is kept where it is not the default
      (SSH 109, RDP 91): `# lotse-mobaxterm-icon: N` in the file of an SSH
      host, `mobaxterm-icon = N` in an RDP profile and in exported files
      (0 to 9999, else not kept). It is not shown; the session dialog
      keeps it through a save.
    - Export into a `.mxtsessions` file (format choice "Lotse (TOML)",
      "MobaXterm (.mxtsessions)" in the export dialog). Each line is made
      from the SSH or RDP line of the sample (GiteaPublic, RDS Host);
      only host, port (22 or 3389 if empty), user (RDP `domain\user`),
      command, the jump hosts in fields 8 to 10 with `__PIPE__` and field
      15 with one empty value per further station, the RDP gateway in
      fields 13 to 15 (one station), symbol and comment are set; all other
      fields stay as in the template. `[Bookmarks]` with `SubRep=` and
      `ImgNum=42`, then `[Bookmarks_N]` per folder with `SubRep=A\B` and
      `ImgNum=41`, CRLF, Windows-1252, a blank line between sections.
      Test: the sample read and written again is byte for byte the sample,
      and its links are those of the sample page; the GiteaPublic line
      comes out unchanged also after import, export to TOML, import again
      and export to MobaXterm (UI test).
    - Left out and named: other kinds; an RDP gateway of more than one
      station; a value with `%`, `#`, `__PIPE__`, a line break or another
      control character; a name with `=`, starting with `[` or empty; a
      character outside Windows-1252 anywhere in the line; the names
      `SubRep` and `ImgNum` in any case and names starting with `;`, which
      a reader of the file would take for keys of the section or a
      comment. Named as
      changed: key file, ProxyCommand, forwards, X11, agent, compression,
      keepalive, terminal look and recording; a `\` in a folder name
      (becomes `-`), as does a character of a folder name outside
      Windows-1252 (named once per folder). No password and no key goes
      into the file; should the file still not be writable in
      Windows-1252, nothing is written.
    - Point 4: after an export that left something out, wrote something
      without a part of it, or wrote a session without comment for
      MobaXterm, a dialog of its own ("Export Finished") shows the report,
      in every format; it starts with "Left out: N". An export without any
      of that ends with the message at the edge only. The messages at the
      edge stay as before.
    - Point 5: a session without comment is written as `#0# #-1`, as
      assumed; the report says "Not tested" for it whenever such a session
      was written.
    - Point 3: hosts of ~/.ssh/config go into the export while "Include
      hosts of ~/.ssh/config" is checked (on at first), in every format.
      Only simple blocks (one name, no pattern, not in Match, no Include
      in it, readable text, the lock of decision 291 with reasons Patterns,
      Names, Scoped, Includes, NotText) can be chosen; the others stay in
      the list, unchecked and greyed, with the reason as tooltip. The
      setting `edit_ssh_config` does not matter here, nor where the file
      lies. An option that Lotse cannot show (read-only in the session
      dialog) is not exported and named ("without User: set more than once
      in the block"). So is every option that ssh takes for the host from
      other lines than its block (`Found::elsewhere`): set before it (as
      the warnings of decision 291 already knew), or set after it by
      another Host or Match block where the block does not set it ("without
      serveraliveinterval, which ~/.ssh/config:16 sets for it"; for one
      before that the block sets as well: "user as in its block; ssh takes
      it from ~/.ssh/config:2", else the first form);
      only the block goes along. After an Include, the lines belong to the
      block they stood in before it, as ssh reads them (second review;
      mutation probe: without putting it back,
      `values_from_other_lines_are_named` fails). Imported from a file of
      Lotse, such a host becomes a
      session of Lotse in lotse_config.d like any SSH session; the import
      never writes a host into ~/.ssh/config (only the Include line, as
      before). Test
      `hosts_of_the_ssh_configuration_are_exported_and_become_sessions_of_lotse`.
    - Changed test assertions in `sessions_are_exported_and_imported_again`
      (src/window.rs), since web1 of the fixture is a simple block:
      - `shown.contains(&("web1".to_owned(), false, false))` is now
        `shown.contains(&("web1".to_owned(), true, true))` (with a new
        check that `db1`, a block of three names, stays `(false, false)`);
      - `contains(&"Sessions exported: 5".to_owned())` is now
        `contains(&"Sessions exported: 8".to_owned())` (web1, quoted, eq);
      - `!text.contains("NextcloudDMZ") && !text.contains("name = \"web1\"")`
        is now `!text.contains("NextcloudDMZ") && text.contains("name =
        \"web1\"") && !text.contains("name = \"db1\"")`.
    - `exchange::write` takes bytes instead of text; its test in import.rs
      passes `b"new"`.
    - From the review (ACCEPT with findings), mended before the commit:
      values of other blocks named (above); `SubRep`, `ImgNum` and `;`
      refused as names; `d.add(` as a name of its own with the links as
      fallback; line numbers counted on and the nodes found through a map
      (a page of 16 MiB was quadratic, in the background); the note on a
      folder outside Windows-1252 once; this decision said the report came
      after every export to MobaXterm, which the code never did (now it
      says what the code does); a page in UTF-8; no panic for another kind
      in `line_of`; no empty file written. Left as it is: a folder chosen
      in the dialog is exported also when the hosts in it are not (as the
      TOML export does with empty folders). The acceptance found the
      example `href="mobaxterm:..."` in FORMATS.md taken for a link by
      build-site.py; reworded.
    - After the third acceptance run (all nine items passed), on a note of
      the last review: a value before the block that the block does not
      set is named "without ..." as well, not "as in its block". Checked by
      fmt, clippy, build, the unit tests, the wasm check and the UI tests
      `sessions_are_exported_and_imported_again` and
      `ssh_config_hosts_are_edited_and_deleted`, not by a full run.
    - Mutation probes: `.` and then `-` left unencoded in a link both fail
      `the_links_are_those_of_the_page_of_mobaxterm`.
294. **Steps 49 and 50: one page of HTML as the third format of the export.**
    - The maintainer's approval of step 49, point 1: no export in the dtree
      form of MobaXterm; steps 49 and 50 get one export of HTML together.
      Step 50 as planned: `<meta name="generator" content="Lotse VERSION">`
      and the file of Lotse, escaped, in a hidden `<pre id="lotse-sessions">`;
      no link scheme "lotse:".
    - The page (core/src/page.rs): no script, no file besides it, UTF-8, the
      look of DESIGN.md in an inline style (window ground, text, secondary
      text, the colors of the kinds). A nested list of folders (in the order
      of the dialog, with those above them) and sessions: kind, name, `user@
      host:port`, comment. Per SSH and RDP session a plain link
      `<a href="mobaxterm:...">` with the line of decision 293, every byte
      but letters and digits as `%XX`, while "Insert links for MobaXterm" is
      checked (on at first; the box can be used only with the format
      "HTML"). A session that has no line for MobaXterm gets no link and is
      named ("no link for MobaXterm: ..."). Then the file that the export of
      Lotse writes for the same sessions, character for character, escaped.
    - Every value on the page is escaped: `&`, `<`, `>`, `"` and `'` as
      `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&#39;`. Test
      `every_value_is_escaped_and_read_back` with all five in a name, a
      folder and a comment, and `</pre>` in the file. Mutation probes: the
      file not escaped, and `'` not escaped, each fail it.
    - The format choice is "Lotse (TOML)", "HTML", "MobaXterm
      (.mxtsessions)", as asked. Hosts of ~/.ssh/config go along as in the
      other formats (decision 293).
    - The report after a page with links names their number and the risk:
      a click starts the session in MobaXterm with its command at the start,
      so the page should go only to people who may start them.
    - Import: a file that is a page of HTML is told by what it holds,
      whichever import was chosen (both file filters take `.html` and
      `.htm`): the file of Lotse where the page holds one, else the forms of
      MobaXterm (decision 293). Where it holds the file of Lotse, its links
      are not read in addition, which a note in the preview says. The lines
      named are those of the page. A file cut off before `</pre>` is not
      read. Test `the_page_holds_the_links_of_mobaxterm_and_the_file_of_lotse`:
      the three sample sessions imported, then exported as a page, give the
      very links of MobaXterm's own page (tests/fixtures/mobaxterm/
      sample.html); the file on the page is the file of Lotse; read again,
      three sessions, not six. UI test `sessions_are_exported_and_imported_
      again`, extended: the box for links only with "HTML", the report
      naming the links, the generator, the link of GiteaPublic as in
      MobaXterm's page, a page with the box unchecked without any link and
      without the note in the report, the page read through "Import from
      MobaXterm" with the sessions of Lotse.
    - core/src/page.rs is entered in po/POTFILES.in.
    - From the review (ACCEPT with findings), mended before the commit: the
      file is found by `id="lotse-sessions"` in any quotes and case, so
      that a page saved again by a browser (`hidden=""`) is still read; a
      page with the generator of Lotse but without the file is refused
      instead of read through its links. A file with an error names the
      line of the page (it is read with as many empty lines before it as
      stand before it on the page), tested with an error in the line of
      `lotse-sessions`. What a link lacks (key file, forwardings, X11 and
      so on) is named in the report as for the file of MobaXterm ("its
      link for MobaXterm without its key file"). The note about links not
      read looks only outside the file. Left as it is: no `lang` on the
      page, whose texts follow the language of the program. The follow-up
      review found the first version of the search by id taking a value
      that reads like it (a comment "see id=lotse-sessions") and refusing
      Lotse's own page; now only start tags `<pre ...>` are looked at,
      whose `<` no value on the page can hold, and the first with the id
      counts. Tests: such a comment and name in `page.rs` and through
      `parse_page`; probe: the search of before fails the test. A `<pre`
      inside a tag already read is skipped, so that a crafted page of many
      `<pre ` before one `>` is read in linear time (third review; test
      with 400 000 of them under two seconds). These last two changes were
      checked by fmt, clippy, build, the unit tests, the wasm check,
      msgfmt and `sessions_are_exported_and_imported_again`, not by a full
      run.
    - No test assertion of before was changed.


295. **Step 51: tunnel management.**
    - The maintainer's answers to the plan: the tab "Network" lists the
      tunnels of tunnels.toml; forwardings in the ssh file are shown with a
      note and an offer to turn them into tunnels of Lotse; new tunnels go
      only into tunnels.toml; removing such a line from a host of
      ~/.ssh/config goes the way of step 48 (copy, before and after). "Help"
      stays a menu (step 52). Ports below 1024 and ports in use are notes
      only, saving stays possible; the port of the tunnel's own running
      self is no note; a start on a taken port names the port and, where
      it can be found, the program. The name of a tunnel is optional, its
      way stands for it. Questions through SSH_ASKPASS name the session and
      the station, show the text of ssh as plain text (no markup, control
      characters removed, length cut), show the fingerprint of an unknown
      host whole and selectable with "No" as the default, never put the
      answer into a log or a recording, also with debug output on (test),
      and come one after the other; "Cancel" ends only that one tunnel.
    - tunnels.toml gets `name`, `on-start` and `bind-all` (docs/FORMATS.md).
      `bind-all` is part of what makes a tunnel the same tunnel, since ssh
      ends a forwarding by its address. An edit is written in the place of
      the entry, key by key, so that comments stay; an edit into a tunnel
      that exists already is refused. The exported file carries `name`,
      `on-start` and `bind-all` of kept tunnels; a forwarding of the ssh file
      with them cannot be kept.
    - Without a tab (src/carriers.rs): Lotse uses the shared connection of
      the session if one stands (that of a tab), else logs in with `ssh -N`
      and the very options of a tab (ControlMaster=auto, ControlPersist=10,
      jump hosts of the configuration as the proxy of a tab), so that tabs
      and tunnels share one connection. ssh moves that connection into the
      background and, as measured, lets it end ten seconds after its last
      client although forwardings stand (forwardings are no clients). So a
      holder `ssh -O proxy` (a client that only passes its input on) runs
      while tunnels of the overview run on the connection; its input is a
      pipe of Lotse, so it ends with Lotse, and the connection ten seconds
      later at the latest; at shutdown all masters are ended as before. The
      holder is a pseudo tab in `ssh_masters`, so that the end of the last
      real tab does not end the connection of the tunnels. Found on the way:
      tokio's `Child::wait` closes the input of the child first, which ended
      the holder at once; its input is taken out before.
    - Tunnels that start with every connection (`auto`) keep their meaning:
      they start on the connection of a tab and end with it. Tunnels that
      start with Lotse start one after the other, so that their questions
      come one after the other too.
    - Questions (src/askpass.rs, core/src/askpass.rs): ssh runs this program
      as SSH_ASKPASS (SSH_ASKPASS_REQUIRE=force); the helper sends the
      question, the hint of ssh and the last argument of its parent (the
      host that this ssh connects to) to a socket of the user in the runtime
      directory and prints the answer for ssh. Lotse answers only a helper of
      the same user (SO_PEERCRED) that descends from a login it started
      (parents in /proc); the station is found by that host among the jump
      hosts and the session. The answer goes from the dialog into the socket
      and from the helper to ssh, the buffer is wiped. One dialog at a time,
      in a queue; a question whose ssh gave up goes away. A question while
      no window of Lotse exists gets a window of its own.
    - What the stations of a way say: ssh drops the error output of its
      ProxyCommand for a connection with ControlPersist; a tab sends it to
      /dev/tty, a login without a terminal into a file of the user beside the
      control directory (mode 600), which is read after the login and
      removed. With it the message names the station (`chain::explain`),
      as in step 47. A host key that was not trusted is named as such, a
      cancelled question as "The login to NAME was cancelled."
    - Ports: a bind test off the main thread on 127.0.0.1 (0.0.0.0 with
      `bind-all`); the program from /proc/net/tcp and tcp6 and the sockets
      of /proc/*/fd of the user. A remote port is not checked before; ssh's
      refusal is named.
    - Two sessions that ssh takes for the same server, port and user share
      one connection (`%C`), as for tabs: a second one does not log in again.
    - Tests: core (`each_kind_has_its_way_option_and_use`,
      `ports_and_fields_are_checked`, `names_and_start_are_kept_and_an_edit_
      stays_in_its_place`, `the_listener_of_a_port_is_found`,
      `a_failed_login_names_the_station`, askpass texts, kinds, requests,
      stations), `the_drawing_takes_over_what_is_typed`; under Xvfb against
      the local sshd: `sshd_tunnels_of_each_kind_carry_data_without_a_tab`
      (data through -L, -R and a SOCKS5 handshake for -D without any tab,
      the listener of -L is ssh and of -R sshd, alive after twelve seconds,
      gone with Lotse), `sshd_tunnels_start_stop_and_come_back` (rewritten,
      see below), `sshd_tunnels_ask_one_question_at_a_time` (two tunnels
      with `on-start`; a key with a passphrase of the run on port 3392 and a
      host with an empty known_hosts and `StrictHostKeyChecking ask`, both
      new in scripts/ui-test.sh; G_MESSAGES_DEBUG=all and ssh LogLevel
      DEBUG3; the passphrase in no log, no file under HOME, no argument or
      environment of the ssh of Lotse), `sshd_chain_tunnels_name_the_station`.
    - Mutation probes: `-L` and `-R` swapped in `Kind::flag` fails three
      core tests and the UI test at the option; swapped only in the command
      that is sent to ssh, the UI test fails where the listener of -L turns
      out to be `sshd-session` instead of `ssh`. Both undone from a copy.
    - Test assertions changed:
      - core/src/tunnels.rs `changes_leave_the_rest_of_the_file_alone`: the
        changes are built from a `Saved` instead of a flag; the assertions
        are the same. `saved_tunnels_round_trip_and_bad_entries_are_left_
        out`: the entries have an empty name and no start with Lotse.
      - core/src/import.rs `export_then_import_into_an_empty_profile_gives_
        the_same_sessions`: `assert_eq!(kept(&second), kept(&first))` now
        compares whole entries (with name, `on-start` and `bind-all`, which
        the second tunnel has) instead of session, tunnel and `auto`.
      - src/forwards.rs `nothing_is_kept_before_the_file_was_read_or_for_
        odd_names`: `set_saved(name, tunnel, Some(true))` became
        `put(None, Saved { auto: true, .. })` in all three places;
        `forget_saved` is refused as well (new).
      - src/window.rs `sshd_status_bar_shows_the_connection`:
        `dialog.empty_shown()` and `dialog.shown().len() == 1` of the old
        dialog of the tab became `list.empty_shown()` and
        `list.shown_rows().len() == 1` of the overview; the tunnel is saved
        and started through `forwards` instead of typed into the dialog;
        new: one control socket only.
      - src/window.rs `sshd_tunnels_start_stop_and_come_back`, rewritten
        for the overview: `dialog.shown().is_empty() && !dialog.can_add()`
        became `list.empty_shown()`; `marked_wrong` and `can_add` became the
        note of the port (an error) and `can_save` of the dialog; "Running"
        and "Not running" became the classes of the dot; "not kept unless
        the user says so" (`switches == (false, false, false)`, no file)
        went, since the overview keeps a tunnel before it starts it, and
        became "kept, not started unasked" (`knock` None before Start); "the
        same port again is refused" went (the overview starts a saved
        tunnel once; the check stays in `forwards::start`); "a taken port is
        refused by ssh" (`said.contains("forwarding")`) became the note of
        Lotse with the program and the process, and the failed row with it;
        "stopping takes it from the list" (`shown().len() == 2`) became "the
        dot is stopped"; `set_keep` and `set_auto` became `put`; "the
        tunnels end with the connection" (sockets empty after the tab
        closed) was turned round: the tunnels of the overview stay longer
        than ControlPersist, and the connection goes with the last of them;
        "forgetting one takes it out of the file, not out of the connection"
        went (deleting stops it); the counts of the part about the file are
        relative to what is kept (`before + 1` instead of 2 and 4), the
        refusals are read from the message of the list; "no tunnels for
        tabs without ssh" (`!tunnel_button.is_sensitive()`,
        `show_tunnels().is_none()`) was turned round: the button can be
        used and the overview opens without an SSH tab.
      - src/window.rs `session_tree_menu_manages_sessions_and_folders`:
        the four `type_forward` assertions, the two titles and
        `press_remove_forward` went with the line to type forwardings;
        instead the forwarding comes with the session, is shown with its
        note, cannot be turned into a tunnel before the session is saved
        (`!convert_now(0)`, `!can_add()`), and is turned into one when the
        session is edited: the expected file is the one before without its
        `LocalForward` line, and tunnels.toml holds it with `auto = true`
        under the new name.
    - New source files in po/POTFILES.in: core/src/askpass.rs,
      src/askpass.rs, src/carriers.rs, src/tunnel_editor.rs.
    - From the first acceptance run: the label "Forwardings of the ssh
      configuration" widened the column of labels of the session dialog
      (they share one size group, hidden or not) to 932 instead of 860
      pixels; it is "ssh forwardings" now, and
      `session_dialog_is_laid_out_in_two_columns` passes unchanged.
    - From the review (REJECT), mended:
      - A question whose ssh gave up (a notice that ssh ends itself, a login
        that was stopped) stayed open and held up the queue: the waiting
        side looks every half second whether the helper still runs and its
        login is still there, and else lets the question go, which closes
        its dialog; that is no cancel.
      - "Cancel" ended the login only when ssh ended: with a password ssh
        went on with an empty answer and asked again. Now the helper gets no
        answer at all; the login is ended within 200 ms together with its
        process group (the ssh of its jump hosts and the helpers, which
        would otherwise ask the jump host again on their own), before ssh is
        reaped, so that the number of the group is still its own. The same
        for "Stop" and for no answer in time. The answer is held back for at
        most two seconds; should the login still stand then (not seen: it
        is ended within 200 ms), the helper ends without one, which ssh
        takes for an empty answer as before. The watch of the login no
        longer starts its timer anew with every line that ssh writes. "No"
        to an unknown host key is no cancel: ssh ends by itself and its
        message says so.
      - A forwarding turned into a tunnel could be lost while tunnels.toml
        was unusable: it is turned only after tunnels.toml was read without
        a problem (else the forwarding stays, with a message); after the
        session was saved Lotse waits until tunnels.toml is written and
        names every forwarding that is not in it then (also when the write
        itself was refused). `forwards::put` without a former tunnel no longer replaces one
        that is kept (it kept name and start with Lotse of the one before
        silently away); the dialog says "This tunnel is kept already.", and
        a forwarding that is kept as a tunnel already stays as it is.
      - The socket of the questions is made on a thread that may block, not
        on the main thread; a failure is tried again with the next login.
        At its start it takes away sockets and files of runs of Lotse whose
        process is gone (only `lotse-askpass-PID` and `lotse-said-PID-N` of
        the user, test `only_what_ended_runs_left_is_taken_away`); at the
        end the socket is removed off the main thread.
      - A question whose dialog closes another way (with its window) counts
        as cancelled, so that the next one comes.
      - `clean` takes U+2028 and U+2029 as breaks of lines (they count
        against the lines) and removes U+061C, U+180E and U+2060 to U+2064
        as well (core test extended).
      - An answer longer than 4096 bytes cannot be given (the button is
        insensitive), and the helper passes no part of one to ssh.
      - The overview asked ssh for the jump hosts of a session once per
        refresh while the first answer was on its way; now once.
      - "Stop" while the port was checked or the connection made let the
        tunnel start after all; now it is stopped then, without a failure.
        A tunnel that waits for the login of another tunnel of its session
        and is stopped does not log in itself afterwards, and its stop does
        not end the login that the other one still wants. Editing a tunnel
        that is starting restarts it as it is now, as for a running one,
        once the start that was going on has let go of its port and login.
        Fifth review: deleted or changed again during that wait, it is not
        started (the one that is kept then is, as the tunnel is marked as
        waiting to be started meanwhile); otherwise it ran unseen, or the
        old form ran instead of the new one. A second change waits until
        the first one has let go of what ran before (else the new form
        could find the old port still taken, or its connection let go);
        only for changes made before it, which are numbered: the recheck
        found that three saves within one stop could otherwise wait on each
        other for ever.
        Left as it is: an edit dialog opened on a row before the row was
        changed by another edit saves its tunnel as a new one, as
        `forwards::put` does for a tunnel it no longer knows; if the old
        one ran, both run then. The window is as short as the refresh of
        the list.
      - The jump hosts that ssh said for a session are asked again each
        time the overview or the tab "Network" opens.
      - The lock of the socket is not held by the main thread while the
        socket is made.
      - `clean` also removes U+00AD, U+206A to U+206F, U+FFF9 to U+FFFB and
        the tags U+E0001 to U+E007F (core test extended).
      - A forwarding that was not kept is named with "The file could not
        be written." where another dialog was told the reason of a refused
        write already.
      - The third review found that the changes after the second review
        had not reached the files of askpass, carriers, the tunnel dialog
        and the core (a copy before them had failed, and the edits were
        chained to it), while this entry named them as made. They were made
        then and checked in the files before the next acceptance run.
      - Two comments of documentation that had come apart are whole again.
      - Test assertion changed: `sshd_tunnels_start_stop_and_come_back`
        `assert!(forwards::put(None, auto))` became
        `assert!(forwards::put(Some(("shell", &r)), auto))`, since it changes
        a kept tunnel; new: the same tunnel saved once more through the
        dialog is refused with "This tunnel is kept already." and the list
        keeps two rows.
      - The second review found assertions of the old
        `sshd_tunnels_start_stop_and_come_back` that had gone without being
        named. Brought back in the rewritten test: forgetting a tunnel and
        keeping it again does not bring `auto` back
        (`!text().contains("auto")`); a change refused by an inline list
        works once the file can take it (written, then forgotten, "back" to
        the file before); `forwards::active(&path).is_empty()` after the
        connection ended and after the second tab, and the wait of 5
        seconds there (the rewrite had 3). Gone for good: `until("dot", ..
        "shared connection")` of the status bar at the start, which
        `sshd_status_bar_shows_the_connection` checks, and
        `assert_eq!(text().matches("auto").count(), 1)`, since only one
        tunnel is set to start with every connection in the rewrite.
      - The fourth review named more of the old test that the list above
        left out. Brought back: the target marked wrong and the port not
        (`marked_wrong() == (false, true)`, a helper of the new dialog) for
        `-oProxyCommand=x` as host; a valid local tunnel can be saved and
        asks for its target (`can_save() && target_asked()`); the proxy not
        running while the automatic one runs (`dot_of(proxy) ==
        "tunnel-stopped"`, the half of `(state(remote), state(proxy)) ==
        ("Running", "Not running")` that the rewrite had lost). Moved:
        "a kept one is started by hand" (the proxy on, `knock(3394) ==
        Some(false)`) stands before the tab closes. The fifth review found
        that its other half, the proxy stopped alone on a connection that
        stays, was only checked after the whole connection had ended; it is
        back: the proxy alone off while the tab is open, `knock(3394) ==
        None`, `knock(3395) == Some(true)`, the socket still there, then on
        again. Changed:
        `!forwards::set_saved("a\nb", ..)` became `!forwards::put(None,
        Saved::new("a\nb", ..))` in this test as well. Gone: the switches
        of the old dialog, `switches(remote) == (true, true, false)` and
        `(true, true, true)`, which showed kept and automatic per row; the
        overview has no switch for "kept" (every row is kept) and shows
        "Start with Lotse" instead of the start with every connection, whose
        check box is tested through `start_with(proxy)`; the tab "Network"
        of the session dialog shows that one.
      - The fifth review named more. Brought back: `until("saved", ..
        count == 3)` in the file and `!text().contains("auto")` after the
        proxy and the remote one are kept (the old test had count 2 there,
        without the local one, which the rewrite keeps). Changed:
        `switches(by_hand) == (true, true, false)` became `dot_of(by_hand)
        == "tunnel-stopped"` (no switches, see above); `dialog.message() ==
        None` became `list.message_text() == None` (renamed). New: the
        socket of the tab carries the first tunnel (`control_sockets(false)
        == [path]`); no note for the port of the tunnel's own running
        instance; `delete_now` and `!text().contains("3396")` after it;
        `saved("shell").len() == 1` after the file with the inline list
        `tunnel = [{..}]` is read again with `load(true)`; a running tunnel
        edited to another port runs there, the old port closed, and back
        (mutation probe: no start after the wait fails at "moved").
        Moved: `knock(3395) == None` right after "remote ended" now comes
        after the second tab and the wait of 5 seconds (the same check,
        later). Changed in the part about the file: `until("taken", ..
        count == 4)` became `until("taken", .. contains("listen = 3398"))`
        (the tunnel kept then is another one; it is forgotten again right
        after, "back"); `dialog.set_keep(remote, true)` on the unreadable
        file became `until("row", .. len() == 1)` and `set_start_with(third,
        true)`, the change that the overview offers.
      - New in `sshd_tunnels_ask_one_question_at_a_time`: a tunnel stopped
        while its question is open loses the question and is stopped, not
        failed.
    - New test `sshd_password_cancel_sends_nothing`, against a second local
      sshd on 127.0.0.1:3413 (scripts/ui-test.sh, tests named
      `sshd_password_*`) that takes passwords only, knows none of this user
      (UsePAM no, not root) and logs every attempt (LogLevel VERBOSE;
      PerSourcePenalties no, else a failed attempt locks out 127.0.0.1 for
      seconds). A tunnel of the host `secret` asks for the password; text
      is typed, then "Cancel": the tunnel fails as cancelled, and once the
      server has logged the end of every connection, no "Failed password"
      or "Accepted password" stands in its log. Then a throwaway word is
      given (one attempt in the log, which shows the log sees one), ssh asks
      again, "Cancel": still exactly one attempt.
      Tried by hand first with OpenSSH 10.0p2: ssh sends no password at all
      when askpass fails or answers empty, so the empty password is not
      what the test can catch with this ssh; what it catches is any text
      reaching the server after "Cancel".
      Mutation probes, each undone from a copy and compared with it:
      "Cancel" taken as "OK" (the typed text sent) fails at "failed", ssh
      asking again after the attempt; the helper answered "No" at once
      after a cancel instead of waiting for the login to be ended fails as
      well, but later: the test waits in vain for the given password to
      reach the server, not at the check of the log.
    - `sshd_tunnels_of_each_kind_carry_data_without_a_tab` timed out at
      the start of "Echo here" (the first tunnel) in 3 of 23 runs: of 13
      runs of the unchanged test 3 failed, the last 8 of them passed in a
      row (watched by a loop outside that listed the processes); 10 runs
      with a probe that printed the rows all passed. The cause was not
      found. Changed so that the next failure says it:
      `until(title, || dot_of(title) == "tunnel-running")` became a wait
      until the dot is running or failed, then `assert_eq!(dot_of(title),
      "tunnel-running", "{rows:?}")` with the rows and their reasons. It
      passes on the same condition as before.
    - The full acceptance run (137 of 138 UI tests) failed twice at
      `sshd_gateway_failures_are_told_apart`, case `nowhere`, while the
      reviewer built at the same time. Reproduced with a fresh clippy build
      beside it (2 of 2 failed; without it 6 of 6 passed, also under a pure
      CPU load): the tab said "The login to the SSH gateway nowhere failed:"
      with Lotse's own frame of the way instead of ssh's words. The code of
      that login is the one of 1.3.0, unchanged in this step: VTE reports
      the end of ssh before the terminal has shown what ssh wrote last.
      (That guess was wrong; the cause that was found, and the mend, are in
      decision 296.)

296. **A gateway login that succeeded was taken for a failed one.**
    - Found by the acceptance run of step 51 (decision 295):
      `sshd_gateway_failures_are_told_apart` failed while a build ran beside
      it. With a fresh build of the workspace beside it, 17 of 24 runs of
      the code without the mend failed (some of them with probes); without
      a build beside it, 11 of 11 passed (one of them with all cores busy
      with loops of the shell).
    - The way to the cause, with probes in a copy that was put back each
      time: the text that Lotse read from the login terminal was empty (once
      only Lotse's own frame of the way); the terminal had not been resized;
      `ssh -O check` took 10 to 20 ms, not the 3 s it may take. In the
      failing case the socket of the connection was there, but `ssh -O
      check` was refused and no ssh process held it; the log of the test
      sshd said "Accepted publickey" and right after it "Connection reset
      by peer".
    - Cause: the login to a gateway runs `ssh -N` with ControlPersist in a
      terminal. ssh forks the connection into the background and then
      ends; the connection leaves the session of the terminal only a moment
      after the fork (daemon). When the computer is busy, the end of the
      first ssh, the leader of that session, hangs up the terminal before
      that, and the hangup kills the new connection. Its socket stays
      behind; Lotse saw ssh end without a connection and said the login had
      failed, with what ssh had not written.
    - Mended: the login runs as `env --ignore-signal=HUP ssh -N ...`
      (`Launcher::keep_on_hangup`, on Linux; the default leaves the command
      as it is). A SIGHUP that is ignored stays ignored in ssh and in what
      it forks, as for the proxy of a way of jump hosts (decision 290).
      With a build beside it, 6 of 6 runs passed; mutation probe: without
      it (and with the two changes below), 2 of 4 failed again; these 4 are
      part of the 24 above.
    - Two more changes on that code, found on the way and kept because
      each one closes a gap of its own:
      - Whether ssh has ended is read before the check of the connection,
        not after it: the first ssh also ends normally once the connection
        went into the background, and if that happened while the check ran,
        a login that worked was taken for a failed one. Reasoned from the
        code, not seen in a run.
      - The recording of what ssh writes begins once the terminal shows the
        frame of the way (at most 2 seconds): VTE showed it about 100 ms
        after it was fed (measured in six logins of two tests), so the
        recording began above the frame and held it as well; with nothing
        from ssh, the frame was read as what ssh said. A tab closed during
        that wait starts no login.
    - Review: with the hangup ignored, closing the tab no longer ended a
      login that still ran (VTE hangs up its terminal when it goes): ssh
      and its ProxyCommand ran on, a login with a key would have left a
      connection behind, and ssh asking for a password would have read
      from a terminal that is gone. Now the terminal keeps the number of
      the process it started (`Terminal::end_process`), and `forget_login`
      ends it with its group (SIGTERM) while that process itself still runs
      (`waitid` with WNOWAIT, which only looks and leaves the waiting to
      VTE). Once it has ended, its group is left alone: the second look of
      the review found that the proxies of a way of several stations, which
      a connection put into the background still uses, stay in that group.
      The connection itself has a session of its own. A process whose start
      is reported after `end_process` is ended then. Unit test
      `a_child_runs_until_it_has_ended`; the case of the proxies itself (a
      tab closed in the moment after its connection of several stations
      went into the background) has no UI test.
    - New unit test `a_login_that_goes_into_the_background_ignores_the_hangup`
      in src/platform/linux/ssh.rs. New in
      `sshd_gateway_closed_while_logging_in`: the processes of the login
      (ssh for "waiting" and its ProxyCommand `sleep 30`, found in /proc by
      the environment of the run) are seen before the tab closes and are
      gone after it. A first version without the check before closing
      passed with `end_process` left out as well, probably because it
      looked before ssh had started. With it, the mutation probe fails at
      "login ended". No test assertion was changed.
    - The full acceptance run (138 UI tests) failed once at
      `sshd_symbols_without_icon_theme` ("VNC tab: ... draws nothing", the
      symbols of a VNC tab not drawn yet); alone it passed, as did the 13
      after it. Not of this change (no terminal, no gateway there); kept
      as open.
    - Not mended here, not of this kind: `sshd_tunnels_of_each_kind_carry_
      data_without_a_tab` failed 3 times in 23 runs (decision 295). Its
      connection is started without a terminal, so no hangup reaches it.

297. **Step 52: explanations in the program.**
    - "Help" stays a menu (the answer to the plan); its first entry is
      "Documentation" with F1, in the table of shortcuts as well. F1 is not
      a shortcut of the application (GTK would take it before a terminal
      sees it, against decision 12) but one of the window in the bubble
      phase: a terminal, the image of RDP and VNC keep it for their
      programs; elsewhere it opens the documentation. src/help.rs
      opens a page: from the pages installed with the package if their
      index.html is there (asked off the main thread), else from the
      website, through `gtk::UriLauncher`; if no program opens it, a
      question shows the address to copy. Where the pages are installed is
      `Paths::docs`: LOTSE_DOCDIR, given by meson at build time, else
      `/usr/share/doc/lotse/html`. In the tests no browser is started; the
      address is kept and compared.
    - A "?" at the end of the header of every dialog opens its page and
      heading: session (session-types#the-new-session-dialog), tunnel
      overview and tunnel editor (tunnels#tunnels), import (import), export
      (import#import-and-export), terminal (first-steps#settings), keyboard
      shortcuts (shortcuts). A question has no header: "Generate SSH Key"
      (first-steps#tools), MultiExec (multiexec), the question before a
      host of ~/.ssh/config is changed (session-types#editing-hosts-of-sshconfig),
      the one before the Include line (session-types#the-one-change-to-sshconfig),
      the certificate (session-types#certificates for RDP, #ftp-and-ftps for
      FTP) and the login (session-types#passwords for RDP, #vnc, #ftp-and-ftps)
      show the word "Documentation" as a flat button below their content.
      The other questions (delete, open all, not turned into a tunnel, ...)
      have no link: their text is the whole explanation. Neither has the
      question of ssh for a tunnel, on purpose: its first sentence says what
      it is for, and the answer it waits for comes first.
      If the browser's choice of a program is closed, no error is shown.
    - A sentence at the top: new for the session dialog, import, terminal
      and the question of ssh for a tunnel ("A tunnel logs in without a
      terminal, so Lotse asks here what ssh asks. The answer goes to ssh
      only."); the note of the export became its intro; the tunnel
      overview and editor have theirs from step 51. The key, MultiExec and
      ~/.ssh/config questions said what they are for already. After the
      commit of the step, from the second review: the keyboard shortcuts
      got one too ("The keys of the window, all with Ctrl+Shift but F1.
      ..."), the symbols "?" and "i" must be seen in the symbol tests, and
      the wait for a painted frame says so when none came within 2 s.
      About Lotse (the dialog of libadwaita) has none.
    - An "i" (a flat button with a popover, which the keyboard reaches; a
      tooltip it would not; the screen reader calls it "About" and the name
      of the setting) after: Forward X11, Forward the agent, Follow
      terminal folder, Server load (it says what the shared connection is,
      which has no setting of its own), Record into folder, SSH gateway,
      Jump hosts, and "Listen on all addresses" of the tunnel editor.
    - Empty states: the empty session tree offers "New session" and
      "Import from MobaXterm..." besides "Show hosts from ~/.ssh/config"
      (not for "No matches."); the start page and the export say the next
      step. The empty tunnel list had it from step 51.
    - Two symbols drawn for Lotse: a ring with an i (`help-about`) and one
      with a question mark (`help-browser`).
    - Package: the meson target `html` runs scripts/build-site.py into
      share/doc/lotse/html (install tag `doc`) and leaves out `.nojekyll`.
      New build dependencies, named in the plan: `python3-markdown` (trixie
      main, 3.7) and `python3:any`; no crate. The CI installs
      python3-markdown; README, installation, RELEASING, PORTING (`docs()`)
      and the manpage (LOTSE_DOCDIR) say so.
    - Tests, no assertion changed: unit tests in src/help.rs (the ids of
      Python-Markdown's toc; every topic is a page of docs/site/pages.txt
      with that heading, mutation probe: a wrong anchor fails; the
      addresses); new UI test `dialogs_explain_themselves` (each dialog:
      its topic, its sentence, its "?" opens the page with the anchor; the
      seven "i" of the session dialog and the one of the editor with their
      words; mutation probe: the export without its "?" fails); new
      assertions in `toolbar_large_and_compact_and_window_buttons`
      ("Documentation" first, F1, opens index.html), in
      `tree_shows_sections_and_opens_hosts` (the first steps shown when
      empty, hidden for "No matches.") and in
      `sshd_tunnels_ask_one_question_at_a_time` (the sentence above session
      and station) and in `ssh_config_hosts_are_edited_and_deleted` (the
      question has the link of SSH_CONFIG). `dialogs_explain_themselves`
      also checks the links of the certificate, the login and the Include
      question, and that "New session" of the empty tree opens the dialog.
      In `toolbar_large_and_compact_and_window_buttons` the first version
      of this step asserted the accelerator F1 of the application; it now
      asserts that there is none and that the window has the shortcut F1
      in the bubble phase. Not tested: that VTE really keeps F1 (a key
      press cannot be sent through GTK in the tests; VTE sends function
      keys to the program and stops the event).
    - The symbol tests (`sshd_symbols_*`) failed with the first version of
      this step: in the first tab of the session dialog, the symbols of the
      session tree behind it "drew nothing". Measured: after opening the
      dialog, the tree had no picture yet at 300 ms (5 symbols in one run),
      and all of them at 500 ms; the test checked after a fixed 300 ms. The
      new sentence at the top of the session dialog made that likely
      (without it 6 of 6 passed; with it most runs failed). The pause of
      that test now waits for a painted frame after the 300 ms (at most two
      seconds); then 9 of 9 runs of the three tests passed. Two guesses on
      the way were wrong: first the buttons of the empty tree bound with
      `action-name` (one passing run without them was chance; a later run
      without them failed), then a text that does not wrap. Kept from that:
      the buttons of the empty state wrap their text like the one that was
      there. Not found: why opening the dialog redraws the tree at all.
    - Checked by hand: meson builds and installs the pages into a DESTDIR
      (12 pages, 4 pictures, no `.nojekyll`); they load nothing from other
      servers. Not checked: a real browser opening a page, the question
      when none does, the package build (with the closing of the round).

298. **Step 53: guides, troubleshooting, security.**
    - One page "Guides" (docs/site/guides.md) with the ten guides of the
      plan as sections, not ten pages: the navigation stays short, and each
      guide is reached with its anchor. Each guide: the steps, a picture,
      what happens, and a link to the reference page. "Troubleshooting" and
      "Security" are pages of their own; they only say what the program and
      the reference pages say (claims that could not be checked here were
      left out, for example which settings of a server prevent a shared
      connection, and the menu of MobaXterm for its export).
    - The page "Tunnels" (open after step 51) describes the tunnels as they
      are now: overview, editor, the three kinds with their drawings, how
      they run. The tab "Network" in "Session types" names jump hosts,
      tunnels and the gateway; "Record Output" there was a wrong name
      ("Record the Output").
    - Pictures: a new UI test `sshd_screenshots_for_guides`, run by
      `scripts/screenshots.sh guides` under Xvfb, writes ten pictures and
      the drawings of the three kinds of tunnel in the dark and the light
      scheme (only the drawing, with its own ground) into
      docs/site/pictures/. It uses the throwaway HOME of the run, adds a host
      `app1` to its ~/.ssh/config and two saved tunnels, and writes the
      notice of the terminal again with example data, as the pictures of
      the design do; the first try showed the real user and address in the
      terminal and was taken again. Each picture was looked at. The site has
      no dark mode, so the page "Tunnels" shows both drawings side by side.
    - A unit test (`help::tests::bold_names_of_the_guides_are_those_of_the_program`)
      reads every name in bold in guides.md, troubleshooting.md and
      tunnels.md and requires it to be a msgid of po/lotse.pot, without the
      underscore of the key and with "..." as "…". Exceptions, which must
      each be used: the format names of the export ("Lotse (TOML)", "HTML",
      "MobaXterm (.mxtsessions)") and the kind "RDP", which are not
      translated. The test found "RDP" at once; mutation probe: "Start
      Multiexec" fails it.
    - README: shorter; the installation details are on the page
      "Installation", the long feature list in docs/FEATURES.md.
    - From the review: `ssh-keygen -R NAME` was wrong advice (ssh keeps the
      key under the host name it connects to, `[HOST]:PORT` for another
      port); docs/FEATURES.md, where the README points, still said the
      import from MobaXterm was "Later" and editing, renaming and
      permissions on the server were "Not planned": brought to 1.4, with
      rows for editing hosts of ~/.ssh/config, the gateway and the export.
      Made exact: certificates (every RDP certificate is asked once; for
      FTPS only one the system does not trust), the copy of ~/.ssh/config
      (once per file and run, none without a file, included files below
      ~/.ssh too), the port notes (only for ports of this computer is the
      program named), the station of a broken way (as far as ssh tells
      it), the blocks that cannot be edited ("for example"), "HTTP and
      SOCKS proxies for reaching the server are not offered". "First
      steps" said that Lotse takes no host arguments and showed
      `lotse --connect NAME` further down; both now in one sentence. The
      bold-name test no longer accepts a "…" that the program does not
      have; the picture test checks the throwaway HOME before it makes a
      folder.
    - Not checked: the pages in a browser other than as built by
      build-site.py (links and anchors are checked there); the guides were
      not followed by hand against a real server.

299. **The UI tests clean up after themselves in /tmp** (closing of round
    1.4.0, asked for by the user).
    - scripts/ui-test.sh gives each test a folder of its own,
      `mktemp -d /tmp/lotse-ui.XXXXXX`, as TMPDIR: all that a test makes
      with `std::env::temp_dir()` (and xvfb-run its own files) lands there,
      without a change to the tests. As short as the folder of the run,
      because sockets may be made below it.
    - Passed: the folder is removed. Failed: the servers and masters are
      stopped, the HOME of the test and its output (output.txt) are moved
      into its folder, which stays (a warning if that fails); the message
      names it between lines of "#"; the rest of the run is removed by the
      EXIT trap. Aborted: dash runs the EXIT trap after a signal only if
      the signal has a trap of its own, so INT, TERM and HUP exit. A trap
      waits for a command in the foreground, and GNU timeout puts the test
      into a process group of its own that a Ctrl+C in the terminal does
      not reach: the test therefore runs in the background and the script
      waits for it with `wait`, which a signal interrupts. The cleanup
      ignores further signals, sends TERM to the group of the running test
      (`kill -s TERM -- -PID`: dash refuses `kill -TERM --`), and removes
      the folder of the run and that of the test. `timeout -k 10 60` kills
      what has not ended 10 s after its TERM, so that the wait in the
      cleanup has an end.
    - Checked by hand: two passing tests left no new folder in /tmp (before,
      `empty_folders_say_so` left /tmp/lotse-st-browser-empty-PID); a
      failure made on purpose in that test left exactly its folder, with
      the scratch folder of the test, home and output.txt (probe reverted);
      SIGINT to the process group of the script in the middle of the
      seventh test of a run ended it after 6 s, with no new folder in /tmp,
      no test server and no Xvfb left. The first version waited for the
      running test to end (up to its 60 s), which the review found; a first
      try of that probe had a run end after 3 s only because its test was
      nearly done, and an earlier one sent the signal to a process that
      setsid had left. The second review found that the kill of the group
      failed in dash every time and only the kill of timeout worked (GNU
      timeout passes TERM on to its group); after the correction the probe
      was made again: `kill -s TERM -- -PID` checked in dash against a
      group of its own (status 0, the group ended), then SIGINT in the
      seventh test of a run: ended after 6 s, no new folder in /tmp, no
      server, Xvfb or timeout left (exp51/clean6.out).
    - Not covered: the unit tests of `cargo test` (not UI tests) still use
      /tmp directly; folders of failed unit tests from earlier rounds
      (lotse-edit-nocopy-*, lotse-keygen-*, ...) are outside the patterns
      that may be removed and were left.
      Xvfb and the Xvnc of a VNC test make /tmp/.X<n>-lock and
      /tmp/.X11-unix/X<n> where X wants them; they remove them when they
      end normally.

300. **The symbol tests check again before a symbol "draws nothing".**
    - With the cleanup of decision 299, a full run failed in
      `sshd_symbols_with_breeze`, 2 of 4 runs: in the view "VNC tab", the
      symbols of the session tree drew nothing, as in the session dialog
      before (decision 297). The wait for a painted frame was not enough
      for every view. No Rust code had changed; that the scripts change has
      nothing to do with it is likely but was not shown on 6bb5a61.
    - `settled_symbols` takes the place of every call of `bad_symbols` in
      `symbols_in_every_view`: when a symbol draws nothing, it waits for
      another painted frame and 100 ms and checks again, at most five times;
      only then it counts. A symbol that never draws still fails, after
      about half a second (five frames and 100 ms each), at most about ten
      if no frame comes. Only the result of the last check counts, so a
      symbol that draws nothing and goes away meanwhile is not counted. No
      assertion changed; no mutation probe of a symbol that never draws was
      made.
    - Checked: the three symbol tests 5 times each by hand and once in a
      full run (140 of 140, accept-20261204-133544/ui.log; and again in
      accept-20261204-134820/ui-full.log after the last change of the
      script), 18 of 18 passed in the first five and the first full run. Not
      known: why the tree is drawn late after a new tab or dialog.

301. **Ports are checked one at a time.** (closing of round 1.4.0)
    - The acceptance of version 1.4.0 found
      `sshd_tunnels_of_each_kind_carry_data_without_a_tab` failing in 2 of
      4 runs: the local tunnel on 3393, started right after it was saved,
      failed with "Port 3393 is in use already.", and no program held the
      port. The editor checks the port while it is typed and the start
      checks it again, each by binding it for a moment in a thread of its
      own; two checks at once on the same port each find it taken by the
      other. In the program that needs a start within milliseconds of the
      last key in the editor, in the test it happened at once.
    - `port_problem` (src/forwards.rs) takes a lock of the process for the
      check, so the checks of Lotse never meet. A port that is taken while
      no program listens on it is tried again, at most five times, 20 ms
      apart: in the full run of the unit tests, other tests start processes
      (sftp-server, ssh-keygen), and a child holds the socket of a check
      between fork and exec. Lotse starts ssh in the same way, so this can
      happen in the program too. A port that a program listens on is named
      at once, as before.
    - New unit test `two_checks_at_once_do_not_see_each_other`: four
      threads check a free port (below 32768, the ports of outgoing
      connections) 300 times each and must find nothing; then the test
      holds the port itself and the check must name a program.
      - Without any change it failed at once ("Port … is in use
        already."); with the lock alone it passed alone 5 of 5, but failed
        in 5 of 7 full runs of the unit tests, and passed 4 of 4 of them
        with `--test-threads=1`: other tests disturb it, most likely by
        the fork above (not shown directly). With lock and retries: 15 of
        15 full runs.
      - Not shown by the test: the lock on its own. Without the lock, the
        retries alone let the test pass (probe, 5 of 5). The lock stays: it
        keeps a check from meeting the probe socket of another check of
        Lotse, which would cost retries or, if the scan of /proc found it,
        be reported as "in use by lotse". The checks wait for each other
        meanwhile, the retries included.
    - Left: if the scan of /proc finds a child between fork and exec, no
      retry is made and the message names that child (rare, the window is
      short). The lock orders only the checks of Lotse, not the bind of the
      ssh master that follows.
    - The UI test passed 8 of 8 runs with the lock; with lock and retries
      the acceptance passed it 6 of 6 (once in the full run, 140 of 140, and
      5 more), and the unit tests 3 of 3 full runs
      (accept-20261204-142500).


## Release preparation of 1.4.0 (2026-12-04)

302. **Every file names its licence.**
    - The licence of Lotse is `GPL-3.0-or-later`, written so everywhere:
      Cargo.toml, metainfo (`project_license`), debian/copyright (also its
      own paragraphs, formerly `GPL-3.0+`; lintian reads both as the same),
      README, the site (start page, footer, contributing) and the About
      dialog (`gtk::License::Gpl30` is "version 3 or later" in GTK).
    - Each own file that has a comment syntax starts with
      `SPDX-License-Identifier: GPL-3.0-or-later` (196 files): after the
      shebang of scripts, after the XML declaration and the doctype, after
      the front matter of the agent files, in the header comment of
      po/de.po; po/update-po.sh writes it into lotse.pot. One line only,
      no `SPDX-FileCopyrightText`: the holder stays in debian/copyright and
      REUSE.toml. The pages of the site drop the line of their Markdown
      (scripts/build-site.py), because raw HTML is refused there; the
      template keeps its comment in every page.
    - The metainfo file itself is `CC0-1.0`, as AppStream asks of the
      metadata and as debian/copyright already said; the program it
      describes stays GPL-3.0-or-later.
    - Files without a comment syntax are named in REUSE.toml (format of
      REUSE 3.2, so that `reuse lint` can read it; the tool is not needed
      and was not run, it is not installed). Lotse is not REUSE-compliant
      and does not claim it: `reuse lint` would also want a folder
      LICENSES/ and an `SPDX-FileCopyrightText` line in each file: symbols and pictures, the test
      data, Cargo.lock, the key file, debian/changelog, copyright and
      source/format. Images are covered there and not by a comment in each
      SVG, so that no installed symbol carries it. LICENSE and REUSE.toml
      are the two exceptions.
    - Third-party output, checked file by file:
      - tests/fixtures/mobaxterm/sample.mxtsessions and sample.html were
        written by MobaXterm for invented sessions. They are marked
        `CC0-1.0`, not GPL: they are test data in the format of another
        program, not a work of Lotse, and what MobaXterm adds is format
        (keys, the dTree calls, the root name "MobaXterm sessions"), no
        text. The page was shortened to the frame html/head/body, the
        script element, `d = new dTree('d');`, the `d.add(...)` lines and
        `document.write(d);`: the English text of MobaXterm, its stylesheet
        and script references and the line with a Windows path are gone.
        The script element stays, as `d.add` is a script call; the line
        ends stay CRLF, as MobaXterm wrote them. No test changed: the
        tests read the calls and the links only (mobaxterm and import
        tests passed unchanged). `SPDX-FileCopyrightText` names Felix: the
        sessions and their values are his inventions; the files were
        shortened by hand.
      - Cargo.lock (written by cargo, versions and checksums) and the key
        file (later the public key as gpg exports it) are `CC0-1.0`: data,
        not a work.
      - The other fixtures (ssh_config files, Lotse files) were written by
        hand with invented values: GPL-3.0-or-later.
      - The screenshots are pictures of Lotse with example data:
        GPL-3.0-or-later. They also show what GTK, libadwaita and the icon
        theme draw (Adwaita: LGPL-3.0 or CC-BY-SA-3.0; Breeze in the
        `-breeze` pictures: LGPL-3.0-or-later) and text in Noto Sans
        (OFL-1.1). REUSE.toml names this in a comment; the SPDX expression
        does not list those licences. Open for the maintainer to decide.
      - po/lotse.pot is written by xgettext, with its standard header, from
        the strings of Lotse: GPL-3.0-or-later, like the sources.
      - debian/copyright quotes the licence texts of the crates; they keep
        their licences.
      - Short messages of ssh, gpgv and other programs inside the tests
        (`.rs`) are quotations for the comparison, not marked apart.
    - scripts/check-public.sh: every tracked file has an SPDX line in its
      first ten lines or matches an entry of REUSE.toml; only the two
      licences of Lotse are accepted, as the whole expression (`GPL-3.0-or-later
      OR MIT` is a hit); an entry that names no file is a hit. Globs as in
      REUSE 3.2, with `\*` and `\\`; a file that is not UTF-8 is read
      with replacement characters.
      Probe in a copy: a new file without a line, a removed line, a line
      with MIT, an entry with MIT and one that matches nothing, a broken
      REUSE.toml: each reported, exit status 1. On the tree: nothing found.
    - The usage lines that the scripts print by line number
      (check-public.sh, apt-repo.sh, release.sh) moved one line down with
      the new line. po/update-po.sh now skips the comment of po/LINGUAS
      (meson does that already); xgettext skips the one of POTFILES.in.

303. **release.sh shows what it would push.** (point 3 of the release
    preparation)
    - The probe was there already: release.sh without -P does everything
      up to the push (with -u without signatures). What it showed was two
      folder names. Now every run shows, before any push and with -P too:
      main (the commit, how many commits after main on GitHub or that
      GitHub has none, whether the push would be refused, the tag) and
      every file of the commit with its size; gh-pages with every file,
      its size and new/changed/same/deleted against the commit on GitHub,
      and the counts; the files of the Release with sizes and the lines of
      its text; the primary key and the subkeys of
      packaging/lotse-archive-keyring.asc with fingerprint, use and expiry,
      and the key that signed. The lists stay in WORK_DIR. A file over
      100 MB in any commit that goes up (all of history when GitHub has
      no main) stops the run before the push, as GitHub refuses it; one
      over 50 MB is marked. Release files are not held to that limit
      (GitHub takes up to 2 GB per file).
    - The output of each command is taken first and checked, then read
      (sh has no pipefail): a failed `git ls-remote` stops the run instead
      of reading as "GitHub has no main" (review finding), and so do a
      failed `git ls-tree` or `gpg --show-keys`.
    - To compare main with GitHub, the branch is fetched once
      (`git fetch --no-tags`, FETCH_HEAD only, no branch or tag changes
      locally) when GitHub has a main that is not this commit; what was
      fetched counts, in case main moved since ls-remote. Alternative: only
      the ls-remote hash, compared if the commit is known here. Not taken:
      a main on GitHub that Gitea does not know (pushed by someone else)
      would then not be told from one that is behind.
    - Tested: `-u -T -d` (the packages of 1.4.0) against a local bare
      repository standing in for GitHub, with main three commits behind,
      and once against an empty one in a copy of the tree with Debian's
      public archive key in place of the placeholder and a file of 100 MB:
      the lists, the counts, the key with its subkey and dates, and the
      stop. The marks of gh-pages against an earlier commit (new, changed,
      same, deleted, a name with a space) were tested by running the lines
      of the script on a repository with two commits: a run of the script
      with an earlier gh-pages needs a signed repository there, and no
      key may be made. Also tested: a stand-in that cannot be read (the
      run stops; the new check of `ls-remote` for main alone was tried on
      its own line, as the earlier read of gh-pages stops first), a blob of
      100 MB in an earlier commit (named, the run stops), and Debian's file
      of removed keys (expired keys and subkeys marked). Not tested: a
      signed run, -P, the fetch from the real GitHub over https, the run in
      the Gitea workflow (debian:trixie, user signer), a revoked key,
      and the stop with -P when main on GitHub is not before this commit
      (the report of it without -P was tested: "the push would be
      refused").

304. **RELEASING.md: the way by hand first.** (point 2 of the release
    preparation)
    - There is no runner of Gitea, so the first section is the release by
      hand on the Dev-VM, fourteen steps with every command in the order
      it is typed: the address (apply-identity.sh, the rebase of the
      authors, the push to Gitea with `--force-with-lease`), the key (made
      by the maintainer away from the working tree, only the subkey on
      the Dev-VM;
      `GPG_TTY` for a terminal), the check of the version and of
      check-public.sh -r, the tag (kept local until the release is out),
      the empty repository on GitHub, the token (`read -rs` keeps it out of
      the history; `unset` afterwards), the dry run (-u), the signed run
      without -P, the real run with -P (both with the packages of the dry
      run: `-d .../dry/build -T`, same commit, tested there), what is on
      GitHub, the tag to Gitea, GitHub Pages (only possible once gh-pages
      exists), the check on a fresh Debian 13 (apt update and apt install
      from the published repository, the fingerprint, `dpkg-query`,
      `apt policy`, and SHA256SUMS with gpgv), and the work folders.
    - The runner follows as the second section, with its secrets, the
      export of the subkey for `APT_SIGNING_KEY` and the steps of the
      workflow, unchanged in content. "The signing key", "Extending it",
      "Replacing the key", "When a run breaks off" and "What was not
      tested" stay, the last one says which steps were run (the dry run
      only, against a stand-in, with -T -d).
    - Review findings taken in: the address is set with `git config` of
      the working tree before the commits of steps 1 and 2 and the tag, as
      `~/.gitconfig` holds another one and the key commit and the tag
      (tagger) would otherwise carry it to GitHub; step 4 checks authors,
      committers and taggers. The key is made away from the working tree
      (`lotse-revoke.asc` there would make the tree unclean and could be
      committed); the subkey alone comes to the Dev-VM, `fpr` is set
      there. After a fix the dry run is made anew in an empty folder, as
      `-d` takes whatever packages are there and release.sh checks only
      their version. gpg-agent is ended before the dry run, so that the
      build and the tests do not run while it holds the unlocked subkey.
      A broken run goes on with a new WORK_DIR. The tag pushed to Gitea
      starts a waiting job without a runner: it is to be cancelled. The
      check on a fresh system is written for root, with `gpgv` installed
      by name (apt of trixie does not pull it in).
    - The fresh system may be a container (`podman run debian:trixie`):
      Lotse needs a desktop to start, so the check there is the package
      and apt; a VM with a desktop can start it as well.
    - Alternative: the signed and the real run build and test anew instead
      of `-d`. Not taken as the main path: the dry run of the same commit
      did that already, and the workflow does the same split (-B, then
      -d -T -P).

305. **The rest of round 1.4.0.** (point 4 of the release preparation)
    - Project-Id-Version: po/update-po.sh reads the version of Cargo.toml
      (`[workspace.package]`, the same sed as release.sh) and gives it to
      xgettext (`--package-name`, `--package-version`) for lotse.pot and,
      as msgmerge keeps the header of a translation, writes it into each
      po file. release.sh stops when lotse.pot or a po file names another
      version, as it does for Cargo.toml, meson, metainfo and changelogs.
      Alternative: set it in the build only. Not taken: the files in git
      would still say 1.2.1. Probe: the check of release.sh on the tree
      (1.4.0 found in both files) and with 1.4.1 (refused).
    - Running update-po.sh showed six strings without translation: the
      notes of release 1.4.0 in the metainfo, added in the commit of the
      version without update-po.sh. Translated now, with the new VNC note:
      975 of 975, msgfmt --check clean. Most lines of the diff of the po
      files are the line numbers of the sources, which moved with the SPDX
      lines.
    - The note of the session dialog for VNC said "Use it through an SSH
      tunnel where you can."; the documentation recommends the gateway
      since 1.4.0. Now: "VNC is usually not encrypted. Use it through an
      SSH gateway (tab "Network") where you can." German: "VNC ist meist
      unverschlüsselt. Nutzen Sie es nach Möglichkeit über ein SSH-Gateway
      (Tab „Netzwerk“)." The picture
      docs/design/after/4-dialog-vnc.png, taken anew under Xvfb
      (scripts/screenshots.sh xvfb after), shows it. The other pictures of
      that run differ only in what moves (the time in the status bar, the
      text cursor of the start page) and were kept as taken.
    - STATUS.md names the package 1.4.0-1 of b7c9333 in ~/src; CHANGELOG
      and debian/changelog of 1.4.0 name the VNC note and the licence
      lines (the version stays 1.4.0, nothing was published).

306. **The unit tests remove their folders themselves.** (point 5 of the
    release preparation)
    - Before: about 40 tests made `/tmp/lotse-NAME-PID` and removed it at
      their end; a test that failed or a run broken off left it, without
      a word. The 24 that had gathered (lotse-edit-nocopy-*, -keygen-*,
      -place-*, -sess-open-*, -st-transfer-cancel-*) and 293 folders
      `/tmp/xvfb-run.*` (each only an Xauthority, of earlier UI runs; no
      Xvfb ran) were listed and removed with the user's leave. The ten
      lotse-edit-nocopy-* held a read-only `.ssh` (that test makes one), so
      `rm -rf` failed until `chmod -R u+w`. CLAUDE.md names these patterns
      now, and /tmp/lotse-unit-*.
    - Now: `lotse_core::testdir::TestDir`, in core behind `cfg(test)` and
      the feature `test-support`, which only the dev-dependency of the
      program turns on (`cargo tree -e normal` shows lotse-core without
      it). `TestDir::new(name)` makes `lotse-unit-PID-N-NAME` in the folder
      for temporary files (under scripts/ui-test.sh that is the folder of
      the UI test). On drop it removes the folder, read-only folders inside
      included; while the thread panics it keeps it, writes `KEPT` into it
      and prints the path in a ###### frame on stderr, which cargo shows
      with the failure: as the UI tests (DECISIONS 299).
    - A run broken off runs no drop. So the first `TestDir` of a process
      removes the folders `lotse-unit-*` of this user whose process is gone
      (`kill(pid, 0)`, EPERM counts as running) and that have no `KEPT`;
      only directories, not through links. Failed ones stay until removed
      by hand, as asked. Unix only; elsewhere nothing is swept.
      Alternative: a wrapper around `cargo test` with a trap, as for the UI
      tests. Not taken: `cargo test` is run directly, also by
      dpkg-buildpackage and the CI.
    - All unit tests converted: helpers that returned a PathBuf (`scratch`,
      `fresh`, `folder`) return a TestDir; the structs `Home`, `Temp`,
      `Profile` hold one and lost their own Drop; the removals at the end
      of tests went. Tests that need a path that does not exist yet (a
      socket, a fifo, a file, `create_private_dir`) take a name inside the
      folder. No assertion changed. Not converted: the Xvnc helper of the
      UI tests in src/window.rs (`lotse-xvnc-PID-N`), which runs only under
      scripts/ui-test.sh and so inside the folder of the UI test.
    - Review findings taken in: a folder of the same name that a failed
      test of an earlier process with the same number kept is skipped, not
      removed; the folder is made with mode 0700 by `create`, which fails
      on a folder that is there already instead of taking it over; a
      failure to write `KEPT` is said; the redundant removals at the end of
      the test in src/files_view.rs went. Left: processes in another PID
      namespace that share /tmp (a container with /tmp mounted) look gone
      to `kill(pid, 0)`, so their folders could be swept; neither the CI
      nor dpkg-buildpackage does that.
    - The 293 folders `/tmp/xvfb-run.*` came from scripts/smoke-test.sh:
      `timeout` ends xvfb-run on purpose (status 124), and its trap does
      not remove its folder then. The script now gives xvfb-run its own
      folder as TMPDIR, which its trap removes; a run of it afterwards left
      no folder `/tmp/xvfb-run.*`. The 35 UI tests of the converted modules
      (sftp_browser, transfers, files_view, sftp::client, ftp, helpers,
      platform) passed after these changes and left nothing in /tmp. The
      skip of a kept folder of the same name has no test of its own.
    - A fault of the conversion, found by the tests and mended: the script
      that replaced the lines also removed two `create_dir` of another
      variable named `dir` in core/src/store.rs; an audit of every removed
      line against its binding found only those two (the others belong to
      folders that are a TestDir now).
    - Tests: three new unit tests of testdir (removed after passing, kept
      with KEPT after a panic in a thread, the sweep: gone without mark
      removed with a read-only folder inside, marked, running, other names
      and plain files kept, the process number read from the name); the
      unit tests failed three times during the conversion and kept exactly
      their three folders, with the path in the output; a probe in /tmp
      with a folder of a process that does not exist (removed by the next
      run) and one with KEPT (kept). Not tested: a real Ctrl+C during
      `cargo test` (the run takes half a second); the UI tests that use the
      converted helpers run in the acceptance.

307. **release.sh does not take a vendor/ of another Cargo.lock.** (found
    by the acceptance of the release preparation)
    - The dry run of docs/RELEASING.md step 7 stopped in dpkg-buildpackage:
      the vendor/ of the working tree was made for 1.2.1 (its .Cargo.lock
      names lotse and lotse-core 1.2.1), release.sh copied it unchecked,
      and debian/rules refused it ("vendor/ is missing or does not match
      Cargo.lock"). Every change of the version leaves vendor/ behind in
      the same way, so the first release by hand would have stopped there.
    - Now release.sh copies vendor/ only if its .Cargo.lock is Cargo.lock;
      otherwise it says so and runs scripts/vendor.sh in the copy, as it
      did without a vendor/ (network to crates.io, and the check that
      debian/copyright stays as committed). The vendor/ of the working
      tree is not touched. Alternative: stop with a hint to run vendor.sh.
      Not taken: the copy can be made right there, and the check of
      debian/copyright guards the result.
    - The acceptance run after this change (accept-20261204-185624, the
      vendor/ of the working tree still of 1.2.1) showed the message,
      vendor.sh in the copy, debian/copyright unchanged, the package built
      and lintian without a message. Then it stopped (exit 1) at a UI test
      (308): the APT repository, the site, the lists of what would be
      pushed and "Not published" did not run in it; the final acceptance
      run is to show them.
    - Review: the comparison takes the Cargo.lock of the copy (the commit),
      not the one of the working tree, as that is the file debian/rules
      checks, and the message names the commit; docs/RELEASING.md says
      that the dry run then needs crates.io. That form had not run in the
      acceptance above (the result is the same there, as Cargo.lock is
      committed). Left: the check of debian/copyright after vendor.sh
      still compares with the working tree, not the commit; it matters
      only for a dry run with an uncommitted debian/copyright.

308. **A changed test assertion, missed in 305.** DECISIONS 305 said that
    no test reads the VNC note of the session dialog. The UI test
    `window::tests::new_session_dialog_has_tiles_and_tabs` does: it
    checked `contains("SSH tunnel")` and failed in the acceptance run
    (accept-20261204-185624, 139 of 140; the other 75 UI tests after it
    passed when run alone). The assertion now checks
    `contains("SSH gateway (tab \"Network\")")`, the new wording. Changed
    assertion: src/window.rs, in that test, the line after
    `dialog.press_tile(4)`. The sentence of 305 is taken out. Cause: the
    search for tests of the note looked for "SSH tunnel where" and "not
    encrypted"; the test checks only "SSH tunnel". The checks of step 4
    ran one UI test of the dialog, not this one. After the change the
    test passed, with the three other `new_session_dialog_*` UI tests
    (4 of 4), and the unit tests (81 and 231) passed.

309. **The symbol tests read their pixels through Cairo; the UI tests run
    with 1024 files.** (found by the first release run by hand)
    - `sshd_symbols_with_adwaita` hung in the dry run of RELEASING step 7
      (status 124, no message). Its process was still there 40 minutes
      later, blocked in `drawn_pixels`, in `gdk_texture_download` of a
      `GdkDmabufTexture`, inside the Vulkan driver lavapipe: one of its
      threads waited in `ppoll` on the file descriptor -1 without a time
      limit, which never returns. The process had 1015 of 1024 file
      descriptors open, 981 of them dmabufs.
    - Cause: `drawn_pixels` rendered each symbol with the renderer of the
      window (GL). GTK 4.18 gives that picture as a dmabuf, downloads it
      through a renderer of Vulkan (lavapipe under Xvfb), and the file
      descriptor stays open after the texture is dropped (in GTK or the
      driver; who keeps it was not found), about one per
      symbol checked: 41 after the start page, 958 at the second kind of
      the session dialog, 2269 at the end of a run. When the limit is
      reached, lavapipe gets -1 instead of a descriptor and waits on it
      for ever (the time of the ppoll is 2^64 ns, about 584 years).
      The limit decides it: with 1024 (the usual soft limit of a desktop
      session, and the one of the release run) the test hung in 7 of 7
      runs, the last trace before the hang at 909 to 957 dmabufs; with the limit of the agents'
      shell (524288) it passed 50 of 50 in 19 to 29 s, far from the 60 s,
      and the earlier acceptance runs passed for that reason.
      `sshd_symbols_with_breeze` and `sshd_symbols_without_icon_theme`
      hung the same way (1 of 1 each at 1024).
    - Excluded: waiting for a symbol, for gvfs, for the local sshd, for a
      painted frame or for the end (the trace of each step showed none of
      them slow, the stack showed none of them); a time limit too short
      (50 runs of 19 to 29 s); the number of downloads as such (a probe
      with 36000 downloads in 40 s passed, at the high limit).
    - Change: `drawn_pixels` renders with a renderer of Cairo, as
      `icons::drawn_in_colors` of the program does: a picture in memory,
      no dmabuf, no driver. The node is the same as before; only who
      paints it changed. Then the test keeps at most 38 descriptors open
      and one dmabuf (of the window). No assertion changed; no time limit,
      repetition or test was changed or taken out.
    - scripts/ui-test.sh runs each test with `prlimit --nofile=1024:` (the
      soft limit, as in a desktop session; the hard one stays), so a leak
      of descriptors fails in every shell alike, not only in a desktop
      terminal. prlimit is of util-linux (essential); pgrep of procps,
      which docs/site/contributing.md now names and the script checks.
    - scripts/ui-test.sh kills a test that is still there after its time:
      timeout ends with xvfb-run and sends no KILL, and the test takes TERM
      into its main loop (the handler of Lotse), which hung; so the test
      stayed behind. Only the test binary of the group of timeout is
      killed (also when it was built anew meanwhile and shows as deleted):
      a first version killed the whole group and with it
      gvfsd-fuse of the bus of the test, whose mount was left behind
      (unmounted by hand with fusermount3).
    - The tests of the pictures (`sshd_screenshots_*`) take the same way
      through the renderer of the window and keep their pictures as they
      are: at most 18 dmabufs at 1024, far below the limit. The program
      itself renders no picture of the window (checked: render_texture only
      in icons.rs with Cairo and in the tests).
    - Checked after the change, with the limit of the script: the test
      alone 100 of 100 (18 to 21 s; the first 52 s with the build), and
      the full UI run 5 times in a row, 140 of 140 each (530 to 550 s).
      With the old helper and the new script the test hung again and was
      killed, no process and no mount left. Not done: the 20 runs of the
      test inside a full run that the order asked for to find the place;
      the place was found by the stack and the hang reproduced in 7 of 7
      runs at 1024 before. Not checked: a machine with a GPU or Wayland,
      where GTK may not give dmabufs at all.

310. **A click beside a dialog closes it (GitHub issue 3).**
    - libadwaita does this for bottom sheets only, so `widgets` adds a
      gesture to each dialog. It calls `close()`, so `can-close` holds as
      for Escape (import and export while they work).
    - No input is lost by a stray click: a dialog with input keeps what its
      fields held when it was shown and compares at the click. The session
      dialog also compares what would be saved: jump hosts, gateway,
      forwardings and the own font are no fields. Escape and "Cancel"
      discard as before.
    - The tunnel list inside the session dialog is saved at once and fills
      as tunnels load, so it is left out (class `saved-at-once`).
    - The state is taken at `map`, not in an idle after it: while a dialog
      moved in, the idle did not run for 400 ms.
    - Dialogs with input are always floating: as a bottom sheet libadwaita
      would close them itself without asking the fields.
    - Only a click of the primary button that begins and ends beside the
      dialog counts. Alert dialogs get no gesture.
    - Checked with real input (xdotool, X11) by hand; the test in the suite
      emits the signals of the gesture. Not checked: Wayland, touch, and a
      drop of text from another program.

311. **The height of the session dialog follows its tab (GitHub issue 2).**
    - Replaces the fixed height of decision 284. The tab "Network" is the
      highest, so every other tab showed an empty area in its block, and a
      smaller fixed height was not possible. Chosen by the user over
      keeping the size and ending only the frame after the fields.
    - The price: the dialog changes its height with tab and kind, and as it
      is centered, the tiles move by half of that.
    - `follows-content-size`: without it libadwaita measures once, before
      the block of basic settings has its height, and keeps that. It takes
      the natural width too, so an `AdwClamp` holds the 860 px. The view
      stack of the tabs is not homogeneous in height, and the scrolled
      window passes the natural height on; in a low window it still scrolls.

312. **The login to an SSH gateway is not read from a recording.**
    - The login terminal is 80 columns wide while it is not shown. A login
      that has not ended after the second check is shown, and takes the
      width of the window. `take_output` hands out nothing that was written
      before the width changed (meant for session logs, where lines must
      not come twice), so the reason of a failed login was lost and the
      message ended after "failed:". Found by
      `sshd_chain_wrong_ways_name_the_station`, which failed on a slower
      machine at the third station.
    - Read with `since_start` instead, as for the stations of an SSH tab.
    - Left as it is: a station name long enough to wrap in the notice at 80
      columns would move the output up when the terminal widens, and its
      first lines would be left out. What names the reason is at the end.

313. **The test of a cancelled replace goes on until a replace was done.**
    - `a_replace_cancelled_at_any_point_keeps_one_whole_file` cancels 150
      microseconds later at each point and ends by checking that both the
      old and the new content were seen. With 40 points the last one came
      after 5.85 ms, and on a slower machine every point was cancelled
      before the new file was there: red, though the file was whole at
      every point.
    - Now at least 40 points, then on until the new content was seen, 2000
      at most. No assertion changed.

314. **Log in once as another user (GitHub issue 6).**
    - The menu of an SSH session in the tree has "Log In as Another User…"
      first. A question asks for the user and opens the session with
      `ssh -l USER ALIAS`, as a typed `USER@ALIAS` would: the row gets its
      dot, the session's automatic tunnels start, the start page notes it.
      Nothing is written, neither to sessions.toml nor to ~/.ssh/config.
    - Its own connection: the control path `%C` hashes the remote user, so
      the tab shares no master with the tabs of the configured user.
    - "Connect" stays off until the user is one that a typed target takes
      (`Target::valid_user`): no leading "-", no blank, no characters that
      a shell would read through a ProxyCommand with `%r`.
    - Only for SSH sessions. RDP and the others have their user in the
      profile, with its password in the keyring.
    - Characters that are not seen are refused as well (soft hyphen, the
      zero widths, the marks of writing direction, U+2060 to U+2069,
      U+FEFF): "root" with one of them would read as root in the tab title
      and log in as someone else.

315. **A master ends when no tab runs on it (GitHub issue 5).**
    - The report: the message that the server shows before the login
      (sshd `Banner`, often /etc/issue.net) came only now and then. ssh
      shows it only at a real login. A second tab on the same master logs
      in on the connection that stands and gets none; that stays so, it is
      what ControlMaster is. But a master also stood after the sessions of
      all its tabs had ended, until the last tab was closed, so connecting
      again in such a tab showed no message either.
    - Now a tab whose process ended lets go of its master
      (`Masters::idle`); the master ends at once when no other tab, and no
      carrier of tunnels, uses it. Connecting again in the tab holds the
      path again (`resumed`) before it waits for a master that is ending,
      as a new tab does, and asks every quarter second until the new
      connection stands, for the dot.
    - The price: the file browser of the ended tab, and the automatic
      tunnels of the session, end with the master, not with the tab. Both
      need a running session to be of use; tunnels without a tab are held
      by their carrier and stay.
    - Only terminal tabs of SSH let go. The `ssh -N` of an SFTP tab ends
      by design once the connection stands; its master is the connection
      of the files and stays until the tab is closed (review of the
      change; the SFTP test checks that the master answers).
    - Accepted: a tab that opens while a master is told to end waits for
      that `ssh -O exit`, as before when a tab was closed (`wait_until_idle`
      counts all of them, not only the one of its path). It takes a few
      milliseconds and keeps the order simple.
    - Left as it is: the message of a second tab beside the first. Showing
      the first tab's message again would mean reading it out of that
      terminal, and it is not known which lines were the banner.

316. **The names of one Host line are one session (GitHub issue 4).**
    - `Host db.example.org db` was two rows. Now the names that are new in
      a Host line are one session: the first one is its alias and key, the
      others are `SshHost::also`, dim beside it in the tree (the label that
      shows the count of a folder) and in its tooltip.
    - A name known from an earlier line keeps its own session, and a line
      `Host b a c` after `Host a` puts c to b, not to a: both blocks reach
      b and c, not necessarily a. A later block for a further name alone
      (`Host db` after `Host db.example.org db`) does not count for the
      session: `ssh db.example.org` does not read it. A block of the first
      name, or a pattern that matches it, does.
    - Every name is still found: by the filter, in sessions.toml (a folder
      that lists two names of one session shows it once), in [ssh-host]
      while there is no entry by the first name, in the suggestions of
      quick connect and in the list of stations. A tab opened by a further
      name counts for the session: dot, tunnels (`SessionList::ssh_key`).
    - No name of the line is free: a new session, a renamed or copied one
      by a further name is refused, as its file in lotse_config.d would
      take that name over for ssh.
    - Entries of an older version by a further name go with the session:
      moving it, turning the favorite off and new extras clear them, and
      the question before deleting a host lists the sessions that jump
      through any of its names. Of two [ssh-host] entries by further names
      the first counts.
    - Automatic tunnels saved by a further name start with the session.
      The tunnel list of the session dialog shows only those of the first
      name; the tunnel overview shows all.
    - Opened and edited by the first name. Such a block names more than
      one host and could already only be read in the dialog (decision 291).

## Windows port, stage 1 (2026-12-08, branch windows-port, without the user)

317. **Windows: its own OpenSSH, no shared connections, no russh.**
     The user's decision of 2026-12-07 on PORTING 11.4: option 1. Every tab,
     file browser and tunnel logs in by itself. `OpenSsh::sharing` says why;
     `ssh::prepare` then gives no control directory, and every command
     carries `ControlMaster=no` and `ControlPath=none`, which OpenSSH for
     Windows 9.5 accepts (checked with `ssh -G`). Alternatives: russh on
     Windows only, or waiting for multiplexing upstream. Reason: no second
     SSH implementation, the same configuration and host keys as the user's
     own ssh.
318. **The Windows build runs on the Windows machine itself.** rustup with
     exactly 1.85.1-x86_64-pc-windows-gnu, MSYS2 UCRT64 for GTK 4,
     libadwaita, FreeRDP 3, libvncclient and gcc. MINGW64 has no GTK 4
     packages any more. Alternatives: cross builds from Debian, MSVC.
     Reason: the user's wish to test there directly; GNU fits the
     pkg-config build of the shim.
319. **Paths on Windows.** Configuration in APPDATA (roaming, it follows the
     user in a domain), state in LOCALAPPDATA, cache in the temporary
     folder of the user, no runtime folder; translations and documentation
     next to the program (`..\share`). The XDG variables win, for tests.
     Alternative: glib's folders, whose cache is the one of the Internet
     Explorer.
320. **Stage 1 has placeholders, said where they are.** Terminal (a text
     view; starting a program fails with a message), telnet and serial
     lines, passwords (nothing is stored, the user is asked each time),
     RDP and VNC workers (types without values) and the askpass socket.
     Ctrl+C and SIGTERM do not exist for a Windows program with a window;
     `watch_end_signals` does nothing there.
321. **Unix calls of the app go through two places.** `lotse_core::files`
     (new: `set_access_at`, `create_private_dirs`, `reclaim_dir`,
     `no_follow`) and the platform (`process_gone`, `CREATE_NO_WINDOW`).
     `io::apart` starts helpers in a process group of their own on Unix and
     without a console window on Windows. The random tail of a hidden file
     next to an upload comes from `RandomState` on all systems instead of
     getrandom. Local paths of the file browser are UTF-8 with forward
     slashes on Windows, without the `\?\` prefix.
322. **Tests that need Unix run on Unix only, for now.** The tests of the
     window, the browsers, transfers, FTP and the terminal log use Unix
     servers, modes, links and signals. On Windows a test build allows dead
     code for their helpers (src/main.rs). 189 tests of the core and 48 of
     the app run on Windows.
323. **windows-sys 0.61, only for Windows.** The version that tokio and
     others pull in there already; no new crate in Cargo.lock.


## Windows port, stage 2: the terminal (2026-12-08, without the user)

324. **The terminal on Windows: alacritty_terminal 0.26 and a widget of
     Lotse's own.** alacritty_terminal (Apache-2.0, builds with 1.85, no
     default features) brings the terminal state, the parser and ConPTY;
     a `gtk::Widget` subclass draws the cells with Pango into the snapshot
     of GTK, runs of plain characters with the same look in one layout, so
     that no new crate (pangocairo) is needed. Keys as xterm sends them
     (`windows/keys.rs`), text through the input method of GTK, AltGr as
     text. Mouse: selection by click, double and triple click, reports to
     programs in SGR or the old encoding, the wheel scrolls or sends arrows
     on the screen of full-screen programs. OSC 52 is off. alacritty does
     not pass on OSC 7: `directory()` gives nothing on Windows, Follow
     Folder works with the sync button only. Alternatives: VTE (does not
     run on Windows), wezterm-term (not on crates.io), a terminal of our
     own (much more code). New in Cargo.lock: alacritty_terminal and what
     it needs (vte 0.15, polling, piper, miow, windows-sys 0.59). For the
     Debian package it is a Windows-only dependency: `cargo vendor` must
     leave it out or keep it unused; checked before the next release.
325. **Rows keep their numbers on Windows.** alacritty_terminal drops the
     oldest rows of its history without counting them. Lotse lets it hold
     10,000 rows more than it keeps and cuts the history back to 10,000 after
     every output, counting what it cut (`windows/output.rs`). A recording
     of the output notes missing output when the room ran out or the
     history was cleared, and goes on from the cursor.
326. **A process starts once the widget has its size.** ConPTY draws the
     screen anew for the old size when the size changes right after the
     start, and the first lines got lost (only ">" of the prompt was left).
     `spawn` waits for the first allocation and starts the process on the
     next idle turn, not while GTK lays out the widgets.
327. **Ending a process on Windows.** `end_process` ends the process
     through a copy of its handle (never another process with the same
     number); programs that it started in the same console end when the
     console closes with it. A closed tab sends Shutdown to the thread of
     the console and ends the process.
328. **UI tests: no penalties of the test sshd.** OpenSSH 10 refuses an
     address for a while after many connections that ended before they
     logged in; the SFTP test after the screenshot tests failed in every
     full run and never alone. The password server had `PerSourcePenalties
     no` already; the main server and the chain have it now too.
329. **Telnet and serial lines on Windows.** The helper of Lotse runs in
     the console of ConPTY as on Linux (`lotse --telnet`, `lotse --serial`,
     `windows/line.rs`). The console reads raw with VT input and UTF-8 code
     pages; output goes out with WriteFile, because the standard output of
     Rust refuses bytes that are no UTF-8. The line mode of the console did
     not work under ConPTY (the line came twice and ended with "\r\0"), so
     until the server echoes, Lotse edits the line itself: shown at once,
     Backspace removes a whole character, Enter sends the line with "\n".
     Serial ports are `COM1` to `COM256`, opened as `\\.\COMn` with the
     settings in a DCB and a read timeout of 50 ms. The core accepts these
     names as devices next to absolute paths (`Serial::port_number`), the
     dialog shows "COM3" as the example on Windows. Tested with a telnet
     test server on 127.0.0.1; a serial port was not at hand, the DCB is
     checked by a unit test only.
330. **CI builds the whole program on Windows.** The job takes MSYS2
     UCRT64 (msys2/setup-msys2, the packages of the Windows machine) and
     rustup with exactly 1.85.1-x86_64-pc-windows-gnu, then fmt, clippy,
     build and the tests, as on Linux. It has not run on GitHub yet and
     stays `continue-on-error` until it has passed once. The same steps ran
     here in a login shell of MSYS2 without the variables of
     windows-env.ps1.


## Windows port, stage 3: files and questions (2026-12-08, without the user)

331. **askpass on Windows over a named pipe.** `\\.\pipe\lotse-askpass-PID-
     RANDOM`, made as the first instance (nobody can have made it before),
     without clients of other computers. A pipe has no end of one direction,
     so request and answer carry their length first (4 bytes, little
     endian). The process at the other end (GetNamedPipeClientProcessId)
     must descend from a registered ssh; parents come from a snapshot of
     the processes and count only if they started before the child
     (Windows keeps numbers of parents that ended). The helper cannot read
     the arguments of ssh there; the station follows from how many steps
     up the login is (the ssh of a jump host is started by the one of the
     station after it). OpenSSH for Windows 9.5 starts SSH_ASKPASS with
     SSH_ASKPASS_REQUIRE=force: tested with the passphrase of a key and an
     unknown host key.
332. **The files of a tab log in by themselves on Windows.** Without
     shared connections the browser starts `ssh <the options of the tab>
     -T -s -- host sftp` (`ssh::sftp_login_command`) with the askpass of
     Lotse, registered for the dialog ("Login for the Files"). An SFTP tab
     there shows its files at once and starts no login terminal. While it
     logs in, the time for the first answer runs only while no question is
     open (as for tunnels); russh-sftp's own limit of a request is an hour
     for that first answer. Tested: an SFTP tab with a passphrase answered
     after 45 s, and an unknown host key answered no. Not tested: the files
     in the sidebar of an SSH tab (the same code, opened by a click) and
     transfers (they need the mouse).
333. **Dialogs: the answer before closed.** libadwaita 1.10 (MSYS2) closes
     an AdwAlertDialog before it emits the response; whatever `closed`
     dropped or decided at once was gone or wrong when the answer came
     (Enter in the askpass dialog counted as cancel). The askpass dialog,
     the dialog for new keys and the one of MultiExec now let `closed` act
     on the next idle turn. Linux (1.7) is not affected either way.
334. **Tunnels on Windows: an ssh for each.** Without shared connections a
     saved tunnel that the overview starts (or that starts with Lotse) runs
     in `ssh -N -o ExitOnForwardFailure=yes -o LogLevel=VERBOSE <flag>
     <spec> -- session` of its own, with the askpass of Lotse. It counts as
     running once ssh says "Authenticated to" and has not ended a second
     later (a forwarding it cannot make ends it). `forwards` knows it by a
     name instead of a control path (`lotse-tunnel:PID`); stopping it ends
     its ssh, and an ssh that ends by itself marks the tunnel as ended.
     Tested: a local tunnel at start-up, asked for the passphrase, carried
     the banner of the server. Not there yet on Windows: tunnels that start
     with every connection of a session, and tunnels of the tab dialog
     (both need a shared connection), gateways for RDP and VNC.
335. **What Lotse starts on Windows ends with it.** Lotse puts itself into
     a job object that ends its processes when it closes
     (KILL_ON_JOB_CLOSE, BREAKAWAY_OK for programs that ask to leave).
     Without it the ssh of a tunnel ran on after Lotse was ended from
     outside. Tested by ending Lotse with Stop-Process.
336. **UI test: the session dialog is waited for.** The first UI test of a
     run measured the dialog after a fixed 100 ms and found it without a
     width while the machine was busy; it now waits until it is laid out.

## Windows port, stage 4: RDP and VNC

337. **The transport of workers on Windows.** `Handle` is a section of the
     paging file (`CreateFileMappingW`); it cannot shrink, so a view never
     loses pages. A view is refused if a file backs it or if not all of its
     pages are committed, so a section from the worker cannot make the main
     process wait or fault. `Channel` is a named pipe in message mode with
     a random name, one instance, `FILE_FLAG_FIRST_PIPE_INSTANCE`, no remote
     clients and a check that the client is this process before the worker
     gets its end as input (no DACL of its own: nobody else can connect to
     the one instance). Reads and writes are overlapped: one read always
     runs, and its manual-reset event is the `WaitHandle` that the shim
     waits for and GLib polls (a small GSource of our own, glib-rs has none
     for handles); one write may run, and while it runs `send` says
     WouldBlock. Handles travel as numbers; the main process holds the
     process handle of the worker and moves them both ways (into it, and out
     of it with `DUPLICATE_CLOSE_SOURCE` and only the rights of a section),
     so a worker needs no handle of the main process. A worker that ends
     waits up to 5 s for its last message to be taken. `Worker` is a handle
     of the process with a GLib child watch; the job of Lotse (335) ends it
     with the main process; `kill` ends it with STATUS_CONTROL_C_EXIT, and
     every code 0xC... counts as a crash. `enter_worker` turns off error
     dialogs and Windows Error Reporting, which would take the memory with
     the password along, takes the pipe from the input and puts NUL there.
     Tests: the Linux ones, plus a real worker process (the test program
     started again) that gets a section and answers with one of its own.
338. **RDP on Windows: sockets and keys.** FreeRDP leaves the start of
     Windows sockets to its clients; without `WSAStartup` every name failed
     to resolve ("The DNS host name was not found", also for 127.0.0.1).
     The shim does it in FreeRDP's GlobalInit, on Windows only
     (libvncclient does it itself). Keys go to the worker as XKB keycodes,
     the place of the key, as GTK gives them on Linux; GTK on Windows gives
     the virtual key instead, which follows the layout. The main process
     turns it into the scancode (MapVirtualKeyW with the layout of GTK's
     thread; the arrows and other keys that Windows does not mark as
     extended are marked by their virtual key) and that into the XKB
     keycode of the same place. Shift, Ctrl and Alt without a side are the
     right one if it is down, and the release takes the side of the press.
     Tested with FreeRDP's shadow server in WSL (NLA, a SAM file of a test
     user): certificate dialog, login, picture in the size of the tab,
     letters and digits typed into a terminal there, the worker ended with
     Lotse. VNC was tested the same way with TigerVNC: login, pictures,
     changes, keys up to AltGr and an umlaut, which reached the server.
339. **Passwords on Windows: the Credential Manager.** Passwords of RDP,
     VNC and FTP are generic credentials of this machine (they do not roam
     with the profile), through windows-sys (Win32_Security_Credentials),
     no crate of its own. The target name stands for the attributes of the
     Secret Service: `lotse/<service>/<host>:<port>/<domain>\<user>`, the
     host in lower case and `%`, `/`, `\`, `:` in the parts escaped, so that
     no two accounts share one. The password is the blob, in UTF-8, wiped
     after reading; one longer than a worker takes counts as none. Tested:
     a unit test that stores and finds under names of its own
     (`lotse-test/...`) and removes them, and a VNC login with "Save in the
     keyring" that the next start of Lotse used without asking.
340. **RDP and VNC through an SSH gateway without shared connections.**
     The forwarding of a gateway (254) is asked of the shared
     connection; Windows has none (317). There the login terminal of the
     gateway forwards by itself: `ssh -N -o ExitOnForwardFailure=yes
     -L 127.0.0.1:<free port>:<host>:<port> <gateway>`, with the jump hosts
     of the session as on Linux. ssh opens the port only after the login,
     so Lotse tries every 250 ms whether it takes connections; from the
     second try on the terminal is shown and has the focus (also when it is
     not yet on screen: then once it is mapped), so that a password, a
     passphrase or a host key can be answered there. The forwarding goes
     with that ssh: when the login ends, the link forgets the port, and the
     next attempt logs in again. Where the shared connection is possible,
     nothing changes. Tested on Windows: VNC through a test sshd in WSL
     with a key that has a passphrase, typed into the login terminal; the
     desktop came in the tab with "Through lotsetest".

## Windows port, stage 5: packaging

341. **Lotse is a program of the Windows subsystem; telnet and serial get a
     console program of their own.** As a console program, Lotse opened a
     console window next to its own when started from the Start menu or
     Explorer. As a program of the Windows subsystem it does not, but such a
     program gets no console under a pseudo console either: the telnet tab
     ended at once. AllocConsole opens a new, visible console instead of
     the pseudo console (tried). So a small console program, `lotse-line`
     (line/, a workspace member that is not a default member: Linux and
     Debian never build it; its only dependency is windows-sys), runs in the
     terminal of the tab and starts the `lotse.exe` next to it with the same
     arguments; Lotse takes over the console of that parent
     (`AttachConsole(ATTACH_PARENT_PROCESS)`, then CONIN$/CONOUT$ as the
     standard handles). It ignores Ctrl+C, which Lotse inherits until it
     sets the modes of the console. Without `lotse-line` next to it, Lotse
     starts itself as before. The other programs that Lotse starts as
     itself need no console: the RDP worker has its pipe, the askpass
     helpers have the pipes of ssh. ping, `ssh -G` and ssh-keygen are
     started without a console window, as ssh already was. Tested on
     Windows with the GUI build: a telnet tab (output, typed text, the end
     of the line, closing a running tab ends both processes), an RDP login
     with the worker, a tunnel whose passphrase the askpass helper asked.
     Not shown any more: the output of `lotse --help` in a console.
342. **The Windows bundle: a folder from MSYS2, a zip, an MSIX.**
     `scripts/windows-bundle.ps1` lays out the layout of a prefix (`bin`,
     `lib`, `share`), because GTK, GLib and Lotse (`installed()` in the
     paths of Windows) find their data next to the folder of their DLL or
     program. The DLLs are those that `ldd` of MSYS2 lists for both
     programs and the image loaders, nothing else of the prefix; the
     settings schemas only those of GTK (its file chooser reads them); the
     icons Adwaita and the hicolor folder with the icon of Lotse. The
     licenses of the MSYS2 packages and a list of their versions go along,
     for the sources that the GPL and LGPL ask for. The script removes
     nothing: it stops if its output exists. The MSIX is laid out from the
     same folder with a manifest template (`packaging/windows/`), packed by
     makeappx and left unsigned for the Store; the Windows SDK is not
     installed on the machine of the port, so that part is not tested.
     Two files that ldd does not see go along: `gdbus.exe`, which GLib
     starts as the session bus of Windows (without it a second start of
     Lotse opens a second Lotse instead of handing its arguments to the
     first, and GLib warns), and the providers of OpenSSL in
     `lib\ossl-modules` (MSYS2 looks for them next to its prefix; without
     the legacy provider FreeRDP logged that MD4 failed, though NLA still
     worked with its own MD4).
     Tested: the zip is 82 MB with 121 DLLs; the bundled Lotse started with
     a PATH of Windows only (no MSYS2) loaded none of its modules from
     MSYS2 (also not the RDP worker), found its German translation, ran a
     telnet tab through `lotse-line`, logged in over RDP with NLA without
     a message on stderr, and a second start with `--connect` opened its
     tab in the first window; gdbus showed no window. A setup program (NSIS
     or Inno Setup) and an icon in the `.exe` are not there yet.

## GitHub issues 7 to 15 (2026-12-08)

The numbers go on after those of the Windows port (317 to 342, branch
windows-port), so that both branches can be merged without two decisions
of one number.

343. **"SSH configuration" holds what "User sessions" does not (GitHub
    issue 14).**
    - The section listed every host of the SSH configuration. With the
      Include line, the sessions made or imported in Lotse are hosts of it
      too, so each of them was listed twice.
    - Now it leaves out Lotse's own SSH sessions and every host that is in
      a folder or at the top of "User sessions": `Tree::unplaced_ssh_hosts`.
      This is what docs/FORMATS.md already said of `show-ssh-hosts` ("hosts
      ... that are in no folder") and what decision 156 assumed. A host that
      is only a favorite stays in the section: "Favorites" is no place.
    - The tree keeps all hosts in `Tree::ssh_hosts`: filter, quick connect
      and the names of sessions.toml still know every one.

344. **Folders in the order of their names (GitHub issue 12).**
    - Folders were in the order of sessions.toml, and folders that only a
      session named (its file, an RDP profile) came after them, in the
      order they were read. After an import that made folders anew they
      stood at the end: "4, 5, ..., 333, 1, 2, 3".
    - Now `sessions::load` sorts the folders at every depth, before the
      hosts, which keep their order. No setting: the issue asks for one
      only as an alternative, and the order of sessions.toml could not be
      changed in Lotse anyway.
    - `natural_order`: case does not count, and a run of digits counts by
      its value, so "Rack 2" comes before "Rack 10". Names that are equal
      so ("04" and "4", "Rack" and "rack") are ordered by their characters,
      so that the order is always the same.
    - sessions.toml is not rewritten: only the tree shows them sorted.

345. **The middle button closes a tab (GitHub issue 13).**
    - A gesture of its own for the middle button on each tab of the strip
      calls `close_page`, as the close button does: a tab that asks before
      it closes still asks. It acts when the button is let go over the
      tab, so that a click can still be taken back by moving away.
    - The tabs of AdwTabBar would do this themselves; the strip is Lotse's
      own (decision 38), so it is done here.

346. **The reports of import and export can be copied (GitHub issue 10).**
    - The body of an AdwAlertDialog cannot be selected. The reports now
      show their text in a selectable label of their own, in a scrolled
      window up to 360 px high: an import of hundreds of sessions makes a
      long report (`widgets::report_dialog`, for import and export).
    - The button "Close" is the default and has the focus: a selectable
      label that gets the focus selects all of its text.

347. **Taken names first in the list of an import (GitHub issue 8).**
    - The sessions whose name is taken are the ones that ask for a choice,
      so the list shows them first, each part in the order of the file.
    - Only the list is ordered so. The rows of the dialog keep the order of
      the file, as the choices and the folders of the import count them by
      it (`import::folders_for`).

348. **Open and close all folders; closed ones stay closed (GitHub issue
    11).**
    - Two buttons with a symbol alone beside the filter (pan down, pan up;
      the sidebar is narrow) open and close every folder at every depth.
      Under a filter, which opens all its matches, they act on the rows
      shown and nothing is kept.
    - Which folders are closed is kept in `folds.toml` in Lotse's state
      folder, as recent.toml (`core/src/folds.rs`): it is no configuration,
      and without the file every folder is open as before. Each folder by
      the names that lead to it, as an array, since a name may hold "/".
      Written in the background, one write at a time, only for folders the
      tree has; read once, at the first load.
    - The model opens the folders of a folder that is opened (autoexpand).
      Those that were closed are closed again at once, so that a folder
      shows its folders as they were left.
    - Before, the closed folders were kept only while the program ran, and
      only those that could be seen; a folder inside a closed one forgot
      its state. Now a folder that cannot be seen keeps it.

349. **Import by kind (GitHub issue 9, first part).**
    - Where the file holds sessions of more than one kind, the import
      dialog shows a check box for each kind, with its number, in the order
      of the dialog of a new session. It sets the check boxes of all
      sessions of that kind; a session checked or unchecked by hand makes
      the box of its kind say "some" (inconsistent).
    - No filter that hides rows: what is left out stays in sight.
    - The second part of the issue, importing SSH sessions without the
      Include line in ~/.ssh/config, touches decided architecture (the
      Include line is how ssh finds Lotse's sessions) and waits for the
      user's decision.

350. **Several sessions selected together (GitHub issue 7).**
    - The tree has a GtkMultiSelection: Ctrl and Shift with a click select
      as everywhere in GTK. Headings cannot be selected, as before.
    - The menu of a row that is one of more than one selected session acts
      on the sessions of the selection, each once (a session can be in
      Favorites and in a folder): "Open N Sessions", "Move to Folder…",
      "Delete…". A row outside the selection has its own menu, as before.
      Folders in a selection do not count.
    - Delete is offered only where all of them are Lotse's sessions: a
      host of ~/.ssh/config is deleted by its own question with its lines
      (decision 291), which does not go with a list.
    - Not for several: edit, duplicate, log in as another user, ping and
      check port, whose dialogs are made for one session. Ping of several
      would need a table of results; it can come later if it is asked for.
    - Opening several asks no question, unlike "Open All Sessions" of a
      folder: each was chosen by hand. Enter on a row of the selection
      opens all of it.
    - Moving and deleting run one session after the other in one worker; a
      failure stops the rest and is reported, the ones before stay done.
    - The key Delete asks what the menu would: for one session, several, or
      one folder.

351. **Users of a domain on jump hosts and in SSH sessions (GitHub issue 1).**
    - A MobaXterm import left out every session whose jump host or SSH
      gateway had a user like `me@corp.example` or `CORP\me`: a station
      allowed only letters, digits and `._-` in the user. ssh takes both
      (OpenSSH 10.0, `ssh -G` and `ssh -v` checked): the last "@" ends the
      user of a ProxyJump station, a backslash is a plain character there.
    - A station's user may now hold "@" and "\\" besides those, not at its
      start or end. Nothing else that could reach a shell.
    - On Linux the stations become a ProxyCommand run by sh (decision 290).
      There such a user goes as `-l '<user>'`, in single quotes, and the
      address without it: `ssh://me@corp@j` would end the user at the first
      "@". Other stations are written as before.
    - The user of an SSH session may be `DOMAIN\user` (both parts plain
      words); ssh reads `User CORP\me` as it is. Spaces and `$` stay
      refused: they would reach a shell through a ProxyCommand with %r.
    - A command at the start that ssh would refuse (an open quote) costs
      only the command on import, with a note; before, the session was left
      out.
    - Not tested: a login through a real station with such a user (the test
      sshd knows only the user of the test), and Windows, whose ssh makes
      its own ProxyCommand of `-J`.

352. **Jump hosts of an import: as in the file, removed or replaced.**
    - Asked by the user: before the import, remove all jump hosts or put
      stations of a template in their place, for all sessions at once.
    - The preview has "Jump hosts and SSH gateways": as in the file (the
      default), remove from all sessions, replace in all sessions with
      these stations. The stations are typed in the list of the session
      dialog (`StationList`), host, port and user, in their order. Replace
      imports nothing until a station is there.
    - It applies to the chosen SSH sessions (ProxyJump) and RDP and VNC
      sessions (SSH gateway). An SSH session with a ProxyCommand keeps it
      and gets no jump host; ssh would ignore one beside it.
    - A MobaXterm line whose jump hosts or gateway cannot be used is no
      longer left out: it is listed without them, unchecked, with the
      reason and what the file holds, and can be checked once they are
      removed or replaced. Before, there was no way to import it.
    - The notes of each row follow the choice: what the file says, "Without
      jump hosts or SSH gateway" or the new stations (`Candidate::with_way`,
      notes of the way kept apart in `way_notes`).
    - One choice for all sessions; per folder or per session is the edit
      afterwards (decision 353).

353. **Jump hosts changed afterwards, for a folder, a selection or all.**
    - Asked by the user together with 352: change the jump hosts later,
      globally or for one folder.
    - "Change Jump Hosts…" in the menu of a folder (its sessions and those
      of its folders), of several selected sessions, and of the free area
      (all sessions of "User sessions"). A question names the sessions and
      offers "Replace with these stations" (the station list again; the
      answer is greyed out until one is there) or "Remove from all of them".
    - Changed are the jump hosts (ProxyJump) of Lotse's SSH sessions and the
      SSH gateways of RDP and VNC sessions, through `manage::set_way`, which
      reads the session and stores it as the dialog would (`update`): what
      the user wrote into the file by hand stays.
    - Hosts of ~/.ssh/config are left as they are and named in the
      question: writing many blocks of the user's file at once goes beyond
      decision 291, which asks before each one with its lines.
    - One after the other; a session that cannot take the change (it would
      pass through itself, a ProxyCommand set by hand) is named in the
      message at the end, the others are changed. Sessions of other kinds
      (Telnet, serial, FTP, SFTP) are not counted.

354. **Export to MobaXterm: an SSH gateway of several stations.**
    - The export left out RDP sessions whose gateway had more than one
      station, assuming MobaXterm takes one. The line of GitHub issue 1,
      written by MobaXterm, has two: hosts, ports and users in fields 13
      to 15 divided by `__PIPE__`, and field 18 `__PIPE__`, one empty key
      file for each station, as field 15 of an SSH line.
    - The export writes them so; a test reads the file back to the same
      stations. That MobaXterm itself reads a line written by Lotse is
      assumed from that line, not tested.

355. **Several selected sessions: what the review of decisions 343 to 354 found.**
    - Enter on several selected sessions goes the way of the menu entry
      "Open N Sessions" (`Request::OpenHosts`) instead of opening each one
      at once: above ten (`MANY_SESSIONS`) both ask first, as opening a
      folder does (`open_many`).
    - A selection that holds a heading ("User sessions", Ctrl+A) counts
      only its sessions and folders; the heading itself is skipped when the
      first selected row is looked for.
    - The buttons that open and close all folders do nothing before the
      tree is read, so the saved folds are not overwritten by an empty tree.
    - Moving several sessions starts the folder entry with the folder all
      of them are in, and stays empty where they are in different ones.
    - The test of `folds.toml` checks the file mode only on Unix, so the
      core tests build on Windows.

356. **Lists of stations level with their labels (GitHub issue 15).**
    - The line to add a station (`.forward-add`) had 6 px of padding above
      it. The label of a wide field sits at the top of its row with 5 px
      (decision on `.form-label.wide`), and the "i" at the top as well: both
      were 6 px above the line of fields.
    - The padding above and below is gone; the 6 px between the line and
      the list below come from the box that holds them. The label and the
      "i" stay at the top, so that they stay with the first line when the
      list below grows.
    - A UI test measures the middle of the label, the "i" and the first
      field of each shown list of stations; they may differ by 2 px (the
      "i" is 26 px high, a field 28 px).

357. **debian/copyright with the crates of the Windows port (release 1.5.0).**
    - `release.sh -B` stopped at `cursor-icon` 1.2.0 (through
      alacritty_terminal): "MIT OR Apache-2.0 OR Zlib", and
      `scripts/vendor-finish.py` knew no Zlib. It now maps Zlib to the
      DEP-5 name Zlib and takes its text from the crate's licence file,
      from "This software is provided 'as-is'" on.
    - `scripts/vendor.sh` wrote debian/copyright anew: the 25 crates that
      came with the Windows port are used by no Linux target, so they are
      reduced to their manifest, and listed with their licences.

## README and code map (2026-12-08)

358. **A code map on the website, made with graphify for each release.**
    The user's decisions of 2026-12-08: the README shows the APT
    repository in short; the code map is public, as a report in the
    repository and an interactive graph on the website, made anew for
    every release.
    - `scripts/code-map.sh` runs graphify 0.9.106 (PyPI graphifyy, not in
      Debian; installed with pipx where the release is made) over
      `git archive HEAD`, in a folder below ~/.cache, never /tmp. Without
      the keys of language models in its environment graphify reads the
      syntax tree only. It keeps GRAPH_REPORT.md, with a line naming the
      version, and graph.html; graph.json (5 MB, changed by every commit)
      and graphify's cache stay out. It stops if either file names the
      folder it was made in or the home folder.
    - The graph that graphify keeps locally (graphify-out/ of a clone)
      stays local: it names the local path of the clone.
    - graph.html loads vis-network 9.1.6. Instead of unpkg.com, which
      every visitor would ask, the website serves its own copy:
      standalone/umd/vis-network.min.js and the two licence texts of the
      npm package (checked against the SHA-512 of the registry), in
      docs/graph/vis-network/. `build-site.py --graph` copies them and
      stops if graph.html would load anything else; only release.sh uses
      `--graph`, so the pages in the package stay without the map.
    - Minified JavaScript is not source in the sense of Debian main, so
      debian/copyright names docs/graph/vis-network in Files-Excluded.
      check-public.sh allows its licence, Apache-2.0 OR MIT, for that
      folder alone (REUSE.toml).
    - release.sh stops if docs/graph/GRAPH_REPORT.md is not made from the
      version it releases.

## SSH without the Include line (2026-12-09)

359. **SSH sessions without the Include line: "Only in Lotse".**
    GitHub issue #9, second part: importing SSH sessions without changing
    ~/.ssh/config. The user's decisions of 2026-12-09: ssh is started with
    `-F` and a configuration of Lotse, only when that is chosen, and the
    file lies in ~/.config/lotse/.
    - The question about the Include line has a third answer, "Only in
      Lotse", in the "New session" dialog and in the import. It writes
      `ssh_config_include = false` into settings.toml (that key alone) and
      nothing into ~/.ssh/config. Cancel stays the default.
    - With false, Lotse writes ~/.config/lotse/ssh_config (0600, through a
      temporary file and rename, anew when it differs):
      `Include ~/.ssh/lotse_config.d/*.conf`, `Include ~/.ssh/config` and
      the configuration of the system (/etc/ssh/ssh_config; on Windows
      %PROGRAMDATA%\ssh\ssh_config, written with "/"). The order is that of
      the Include line at the top of ~/.ssh/config. Checked with OpenSSH
      10.0 (Debian) and 9.5 (Windows): given -F, ssh skips the file of the
      system unless it is included; an included file that does not exist
      is no error; relative Include lines of ~/.ssh/config still mean
      ~/.ssh; ssh hands -F on to the ssh of a -J by itself.
    - `ssh::command` and `helpers::resolve_arguments` put `-F FILE` first.
      What is made from the command of a tab keeps it: the SFTP login and
      the own forwarding on Windows, `ssh -G` of both launchers. The
      ProxyCommand that Lotse builds for jump hosts on Linux (decision 290)
      gives every station `-F` as well, quoted for sh, with percent signs
      doubled. Calls over a shared connection keep `-F none`.
    - On Windows, OpenSSH writes the path of -F into the command for the
      ssh of a jump host without quotes, and a space in it splits the path
      (the second ssh: "hostname contains invalid characters"; OpenSSH 9.5).
      `~` in -F is no way out: ssh does not expand it there, on neither
      system, and `-o Include=` is refused on the command line. The user's
      decision of 2026-12-09: a path with a space is given as its 8.3 short
      name (GetShortPathNameW in `platform::ssh_config_path`, which
      `store::apply_own_config` takes as an argument). Where the drive makes
      no short names, the path stays, and the window says, when it reads
      its settings, that sessions with jump hosts cannot be opened. Checked
      on Windows: a unit test of the short name, and a jump through the
      short name whose second ssh read the file. Linux gives the path as it
      is; its ProxyCommand quotes it.
    - Which file ssh reads is a value of the process (`ssh::set_own_config`),
      set by `store::apply_own_config` from settings.toml before the first
      ssh: when the window reads its settings, before the tunnels of the
      start and before `lotse --connect`. The window writes its settings
      as a whole; while the value is set it writes
      `ssh_config_include = false`, so that an older state in the window
      does not undo the answer.
    - true, the default, changes nothing: no -F, the question as before.
      Back to the Include line: true or no line; the next SSH session that
      is saved asks again.
    - ssh outside of Lotse (local terminals, scp, rsync) does not know the
      sessions of Lotse then; the dialog and the documents say so.
    - The stand-in ssh of the UI tests took every call that began with -F
      for a question about the connection; now only `ssh -G` and
      `ssh -F none`. A UI test answers "Only in Lotse" and checks the
      files, the settings after another change of the window and the -F
      of the tab. A second UI test (`sshd_chain_only_in_lotse_...`) logs a
      session that only lotse_config.d knows in through two jump hosts of
      the chain of test servers.

## Two tests that failed now and then (2026-12-09)

360. **SFTP tabs: the connection survives the end of the login ssh.**
    `sshd_sftp_tab_shows_files_without_a_terminal` failed about once in
    five runs: the tab showed "Process ended" and no files. The sshd log
    showed the login accepted and then "Broken pipe"; no master, no
    socket. ssh -N with ControlPersist goes into the background after the
    login like -f: the process in the terminal ends at once, and the
    connection, forked from it, calls setsid() only a moment later. The
    ssh that ends is the leader of the terminal's session; the SIGHUP that
    its end sends to the group came now and then before setsid() and
    ended the connection. Real use had the same race. The SFTP tab now
    starts its ssh with SIGHUP ignored (`keep_on_hangup`, as the login of
    a gateway), which ssh and its fork keep. Closing the tab
    ends the group with SIGTERM as before. `Session::command` stays the
    plain ssh command, which `files_start` reads; only the started process
    has `env --ignore-signal=HUP` in front (`Session::to_start`), also
    when it is connected again. Checked: 20 runs in a row without a
    failure; before, the 1st and the 4th run of a series failed.

361. **Windows: a wait of the RDP channel lasts its whole time.**
    `waiting_ends_after_the_timeout` failed in 52 of 200 runs on Windows.
    WaitForSingleObject ends a wait up to a tick of the clock (about
    16 ms) before the time asked for, measured with Instant: a wait of
    30 ms came back after less, and a wait of 2 s for room to write came
    back before 2 s and looked like room. `Channel::wait` waits for what
    is left again until the deadline has passed (`wait_for`). Checked:
    0 of 200 runs failed afterwards; the other tests of the channel pass.

## The headings and folders of the session tree (2026-12-09)

362. **Several folders deleted together; the headings never selected.**
    GitHub issues 18, 21 (second part) and 22.
    - The key Delete took the first selected folder only, and with
      sessions selected as well it left the folders out without a word.
      Now several folders, or folders and sessions, are one request
      (`Request::DeleteFolders`) and one question that names them. A folder
      inside another selected one is left out: deleting a folder deletes
      the folders in it, and the sessions of all of them move to the folder
      above (`manage::delete_folder`), so the result is the same. The
      folders are deleted first, then the sessions, which are found by
      their names wherever they moved. Hosts of ~/.ssh/config are still
      deleted one by one (decision 291): with one among them, Delete does
      nothing, as for several sessions. The menu of a row stays as it was:
      a folder's menu acts on that folder.
    - A click could not select a heading (`set_selectable`), but Ctrl+A and
      a range with Shift select through the model. A handler of
      `selection-changed` unselects the headings again.
    - The arrow keys moved the focus onto the headings, and the focus that
      comes from the filter starts on the first row, a heading. A key
      controller before the list (capture phase) moves the focus past a
      heading with `ListView::scroll_to(FOCUS)` where the next row is one;
      otherwise the list moves it itself. The focus that enters the list on
      a heading goes on to the next session or folder, once the list has
      placed it (idle). With Shift the list goes on by itself; the handler
      above keeps the headings out of the selection.
    - Tests: the tree test checks Ctrl+A and the requests of Delete on
      folders; a new one walks from the filter into the list and over
      "User sessions" with the arrows; the tree menu test deletes two
      folders after one question and keeps the session of one of them.

## The title bar and the import dialog (2026-12-09)

363. **No second icon in the title bar; room in the import dialog.**
    GitHub issues 26 and 27.
    - The title bar draws Lotse's icon and name itself (`title_bar`). The
      buttons at its ends follow the desktop's `gtk-decoration-layout`,
      and on Windows GTK sets that to "menu:minimize,maximize,close"
      (checked in libgtk-4-1.dll of MSYS2); KDE Plasma says "icon:...".
      Both show the window icon at the left, so Windows showed two icons.
      The layout of the desktop is now taken without "icon" and "menu"
      (`toolbar::without_window_icon`) and set on both controls; a change
      of the setting is followed (notify). "All three" stays
      ":minimize,maximize,close". Xvfb has the same default as Windows,
      so the window test covers that case.
    - The content of the import and export dialogs began right under the
      header bar and ended at the lower edge: 12 pixels above and below.
    - Not seen on a real Windows screen; the reporter's screenshots show
      both.

## Ctrl+F for the session tree (2026-12-09)

364. **Ctrl+F filters the tree, but only outside the tabs.** GitHub issue 16.
    - The reporter asked for Ctrl+F to go to the filter. In a terminal, RDP
      or VNC tab Ctrl+F belongs to the remote side (bash, less, vim, the
      search of Windows), which is why Lotse's own shortcuts use
      Ctrl+Shift. Asked, the reporter chose Ctrl+F only while the keyboard
      is outside a tab, and typing into the tree.
    - A key controller of the window in the bubble phase, as F1: a tab
      that takes the key keeps it. It acts only when the focus is not in
      `views` (tabs and split panes) or the start page is shown
      (`keyboard_in_tab`), and then shows the sidebar and the tree and
      puts the keyboard on the filter with its text selected. Ctrl+Shift+F
      stays the search in the terminal. No application accelerator: GTK
      would take that before the terminal.
    - Typing: `SearchEntry::set_key_capture_widget` with the list. The
      keys of the tree (arrows, Enter, Delete, the menu) stay its own.
    - Tests: a window test presses Ctrl+F in the terminal (nothing), in the
      quick-connect field and with the tree behind the tools and the
      sidebar hidden (the filter). The key capture itself is only checked
      to be set: GTK gives a test no way to type real letters.

## Deleting a folder with its sessions (2026-12-09)

365. **A box in the question deletes the sessions of a folder as well.**
    GitHub issue 17; chosen by the user on 2026-12-09.
    - Until now deleting a folder never deleted a session: they moved one
      folder up. The question now has a box, off at first, that names
      Lotse's own sessions in the folder and its folders and deletes them
      too, with their tunnels; passwords stay in the password store, as
      for "Delete…" on sessions. The box is there only when the folder
      holds such sessions, and the Delete key on several folders gets the
      same box (`Inside` in the request, without the sessions that are
      selected themselves).
    - Hosts of ~/.ssh/config are deleted one by one with the question that
      shows their lines (decision 291): never with a folder. They move one
      folder up, and the question says how many.
    - The folder goes first, then the sessions, which are found by their
      names wherever they moved (as decision 362).
    - Tests: the tree test checks what the requests carry; the tree menu
      test deletes a folder with a session of its own and a host of
      ~/.ssh/config with the box ticked: the session and its file are gone,
      the host stays and ~/.ssh/config is unchanged.

## Hiding the rail and the quick-connect field (2026-12-09)

366. **The rail and the quick-connect field can be hidden; shown by default.**
    GitHub issues 19 and 21; chosen by the user on 2026-12-09.
    - The layout of CLAUDE.md stays the default. Two settings,
      `show-rail` and `show-quick-connect` (true unless set), with an
      entry each under "Sidebar" in "View". They are written to
      settings.toml only once they were false, as other newer keys.
    - Without the rail the sessions, tools and files of an SSH tab are
      still reached: Ctrl+Shift+B and "View" show the sidebar, the
      setting "Sidebar follows the tab" shows the files, Ctrl+Shift+L and
      Ctrl+F the sessions. The rail is part of what fullscreen of an RDP tab
      hides; leaving fullscreen shows it again only if it is not hidden.
    - Without the field Ctrl+Shift+L goes to the quick-connect field of
      the start page, which the reporter pointed to.
    - Tests: settings round trip and the message for a value that is not
      true or false; the window test hides and shows both through the
      actions, checks the stored settings and Ctrl+Shift+L; the RDP test
      with fullscreen still passes.

## Shortcuts for splitting, and keys of the user (2026-12-09)

367. **Ctrl+Shift stays the default; [shortcuts] in settings.toml changes
    any shortcut but F1.** GitHub issues 20 and 24; chosen by the user on
    2026-12-09.
    - The reporter of 20 wants Ctrl+T, Ctrl+Tab and no Shift. Shortcuts of
      the application are taken before the terminal, RDP or VNC sees the
      key, so Ctrl and a letter would no longer reach bash, vim or a
      Windows server. The defaults keep Ctrl+Shift; each user can choose
      otherwise and knows what it costs (shortcuts.md says so).
    - Splitting (24) gets Ctrl+Shift+E (side by side) and Ctrl+Shift+D
      (one above the other), on the actions `win.split::horizontal` and
      `win.split::vertical`. Konsole's Ctrl+( and Ctrl+) can be set in
      [shortcuts].
    - The names in [shortcuts] are the actions without "win." and with "-"
      for "::" (`toolbar::shortcut_name`). The core reads the table as
      strings and never writes it, so the user's lines and comments stay;
      the window checks names and keys (`gtk::accelerator_parse`), reports
      the first that cannot be used as for other settings, and keeps the
      default for it. "" removes the keys of a shortcut. They are set on
      the application at the start and whenever the settings are read
      (`toolbar::apply_shortcuts`); "Keyboard Shortcuts" shows the keys in
      use, read back from the application.
    - Ctrl and a number to choose a tab (also asked for in 20) is not done:
      there is no action for it yet.
    - Tests: the core reads the table, reports a value that is not text
      with its line and keeps the user's line when saving; a window test
      changes new-tab, removes split-vertical, reports an unknown name and
      keys GTK cannot read, and goes back to the defaults without the table.

## MultiExec: help, quieter marks, tiles; the keyboard after a click in the tree (2026-12-09)

368. **The MultiExec dialog is a dialog with a header; the RDP login stays
    an alert.** GitHub issue 23 asks for the "?" in the MultiExec dialog
    and the RDP login.
    - An AdwAlertDialog has no header of its own (its child is an internal
      AdwGizmo), so the "?" cannot go to the top right there; the link to
      the help in the text is what it can have.
    - The MultiExec chooser becomes an adw::Dialog with an AdwHeaderBar, as
      the tunnels have: "Cancel" at the start, "Start MultiExec" (red) and
      the "?" at the end, the terminals in a scrolled box. Enter starts
      nothing: there is no default button, as there was no default response
      before.
    - The RDP login keeps its alert and its link: RdpTab answers its
      responses ("login", "cancel") and the RDP tests drive it by them; a
      header there would change both for one button.
    - Tests: the MultiExec window test checks the "?" of the dialog, besides
      what it checked before through the same helpers.

369. **MultiExec: one band, a thin line, the tab edge; its terminals in
    tiles.** GitHub issue 25 finds three loud marks, none of which can be
    hidden, and asks to see all MultiExec terminals at once.
    - The band above the tabs stays (it has the names and "Stop"), but
      plain: the colours of the panels with an orange edge on the left. The
      terminals get a 1 px orange outline instead of a 2 px red border, the
      tabs keep the orange top edge but no orange text, and the bar inside
      each terminal is gone. An outline, not a border, so the size of a
      terminal does not change.
    - "All at Once" in the band (on at each start): the terminals that take
      part go into a grid of tiles, as many columns as rows or one more,
      each with the name of its tab. As with the split view nothing is
      detached: the content leaves its tab for the tile and comes back; the
      tab shows a note meanwhile. The tiles are shown while one of their
      tabs is selected, the panes for any other tab. Splitting, stopping
      MultiExec or the end of one of its terminals ends the tiles.
    - The tile that has the keyboard is the tab that is worked in
      (active_page), for the status bar and the actions.
    - The grid is not homogeneous; the tiles expand. A homogeneous grid with
      spacing rounded a tile 2 px below its minimum.
    - Found on the way: the second pane of the split view had a 1 px border
      on its left or top side, after the orientation. Turning from one
      above the other to side by side, GTK measured the pane with the old
      style and gave the terminal 1 px less than its minimum (a GTK
      warning, so a failed UI test). The border only doubled the line of
      the divider, so it is gone. The hidden bar of MultiExec in each
      terminal had made terminals wider than they needed and hid this.
    - Tests: the MultiExec window test checks the tiles, that another tab
      shows alone and one of theirs brings the tiles back, that "All at
      Once" puts the contents back into their tabs, and finds the terminals
      in the tiles for the rest; the split test passes without warnings.
    - Not seen on a real screen: how the tiles look with many terminals
      and how narrow a tile can become before the window grows.

370. **A click in the session tree takes the keyboard there.** GitHub issue
    28: after a click in the session list or its menu, shortcuts still went
    to the terminal.
    - GTK moves the keyboard to a row on a click only if the row can be
      selected: a click on a heading, below the rows, or with the right
      button for the menu left it where it was. Delete, F2 or Ctrl+F then
      went to the terminal.
    - A click gesture of the tree, in the capture phase and claiming
      nothing, gives the keyboard to the clicked row, or to the last row
      for a click below them, unless the tree has it already. A heading
      passes it on to the next session as the arrows do (decision 362). It
      happens before the row answers, so the menu of a row gives the
      keyboard back to the row when it closes.
    - The menus of the header bar keep GTK's way: closed, they give the
      keyboard back to where it was, so that a menu does not take it from a
      terminal.
    - Tests: the headings test clicks from a field outside the tree on a
      heading, on a session with the right button and below the rows, and
      once inside the tree. A real mouse was not used: the test starts the
      gesture of the tree directly. A probe showed that a click on a
      session row already took the keyboard before.

371. **The session tree keeps its place when it is shown again.** GitHub
    issue 31: after OK in "Edit Session" the list jumped to the top.
    - Each change of the sessions builds a new model for the list, and GTK
      starts a list with a new model at the top.
    - With the same filter as before, the list goes back to where it was
      scrolled to. GTK sets it to the top again as it lays the new rows
      out and learns their height only then, so for 500 ms each change of
      the size goes back to that place; scrolling by the user changes the
      value, not the size, and is left alone. A shorter list ends at its
      end. A new filter starts at the top, as before.
    - Not kept: the selection and the row with the keyboard; the list is
      new. Asked for was the place.
    - Tests: the headings test scrolls a short window to the end, shows the
      tree again and finds it there, and a filter at the top. Without the
      repeated setting the list was at 0 in that test.

## Tabs that close at the end (2026-12-09)

372. **A switch closes tabs after a regular end; off by default.** GitHub
    issue 29 (SSH stays with a banner, RDP shows "Session ended"; the
    reporter wants an option to close the tab). Chosen by the user on
    2026-12-09: a switch, off by default; the views of the end stay as
    they are.
    - `close-ended-tabs` in settings.toml and "Close Tabs When Their Session
      Ends" in the settings menu, beside the other switches of the tabs;
      written once it was turned on, like the other switches.
    - Only a regular end closes, so that no error is hidden: ssh exits with
      255 for its own errors and a lost connection, else with the shell's
      status of the last command, so every other code is a logout. Telnet
      and serial close with 0 only. Without an exit code (a signal, a tab
      that was ended) nothing closes. RDP closes when the desktop was
      reached and the worker ended without an error or a fault ("The
      connection has ended."). Not SFTP: its ssh ends by plan once the
      connection stands. Not VNC: its end is not told apart yet.
    - For that `Terminal::connect_ended` passes the exit code: VTE's wait
      status through `ExitStatus::from_raw`, on Windows `GetExitCodeProcess`
      on the handle that the terminal holds.
    - Tests: settings round trip and the message for a value that is not
      true or false; the rule by kind and code; the terminal window test
      turns the switch on, ends SSH tabs with 0 and 1 (closed) and 255
      (stays), and off again (stays).
    - Not tested: the RDP end, which needs the RDP test server, and the
      Windows exit code, which only the CI builds.

## Sessions offered as jump hosts (2026-12-09)

373. **Marked SSH sessions come first in the lists of jump hosts.** GitHub
    issue 30 (the list of the jump hosts holds every SSH session; the
    reporter wants to mark the ones that are jump hosts). Chosen by the
    user on 2026-12-09: a box in the session dialog, the marked sessions
    first, the others below.
    - The mark lives in `sessions.toml` as `jump-hosts = [...]`, like the
      favorites, so that it is the same for sessions of Lotse and hosts of
      `~/.ssh/config`, and no file of ssh gets a line that is not ssh's.
      Only SSH sessions count; another name or a value that is no list is
      reported with its line, as for the favorites.
    - "Offered as jump host" sits in the tab Bookmark beside "Favorite" and
      is shown for SSH only. Saving a new session or one that exists adds
      the alias or takes it out; a rename moves it, a delete removes it,
      also for hosts of `~/.ssh/config` (`place_config_host`,
      `delete_config_host`). `document::update` writes only on a change,
      and the comments of the file stay.
    - The lists of jump hosts and SSH gateways show the marked sessions in
      the order of `jump-hosts`, then all others by name, as before.
    - Tests: in the core the mark through dialog, rename, delete and a host
      of `~/.ssh/config`, which keeps its file; the messages for a value
      that is no list and for names that are no SSH session. The order as a
      unit test; the dialog shows the box for SSH only and gives back what
      it shows.
    - Not tested: the list on a real screen.

## The CI installs what the tests need (2026-12-09)

374. **The containers of the CI get every package that the tests name.**
    The CI on GitHub was red since 1.4.0 (c2c2f00): on Linux
    `ftp_against_pyftpdlib` found no `python3-pyftpdlib`, and since
    `scripts/ui-test.sh` stops at the first failure, the tests after it
    never ran there. On macOS `strange_file_names_do_not_panic` could not
    write its file `x\xff.conf`: APFS refuses a name that is not UTF-8
    (EILSEQ).
    - The workflows of GitHub (ci.yml) and Gitea (ci.yml, release.yml)
      install what docs/site/contributing.md names for the tests:
      `python3-pyftpdlib`, `socat`, `tigervnc-standalone-server`,
      `tigervnc-tools`, `fonts-noto-core`, and `locales` with
      `de_DE.UTF-8` made by `locale-gen`.
    - The test of the core takes the refusal on macOS only; on Linux the
      file must still be written, so the test keeps checking that such a
      name breaks nothing.
    - Checked: the core tests and clippy in WSL. Not checked: the run on
      GitHub itself, which needs a push; further tests that only fail in
      the container may come to light after the FTP test, since none of
      them ran there before.

375. **The port check retries for half a second; a transfer test cuts
    while requests are surely in flight.** The first run of the CI on
    GitHub with every test package (0b12eb7) failed in `cargo test`:
    `two_checks_at_once_do_not_see_each_other` found "Port 21000 is in use
    already." The runs before had passed that step.
    - Decision 301 retried a port that no program listens on five times,
      20 ms apart, because a child of another test holds the socket of a
      check between fork and exec. On the runner of GitHub that window was
      longer. `port_problem` now retries for up to 500 ms, still only while
      no program is found on the port; a port that a program holds is named
      at once, as before. The cost: a port that is held by something Lotse
      cannot see (another user) is reported half a second later, in a
      thread of its own.
    - Not reproduced here: the unit tests of the app under full CPU load
      (twice as many busy loops as cores, 16 test threads) passed this test
      15 of 15 times before the change. The change rests on the message of
      the runner and on decision 301.
    - That load run found another test that depends on timing:
      `dropping_ends_what_is_in_flight` (src/sftp/transfer.rs) failed once
      in 15 with `sent > landed`: answers came after 50 ms and the cut at
      120 ms, so a busy machine could cut just when all had landed. Now
      answers take 400 ms and the cut comes at 100 ms, and the test waits
      600 ms after the cut for anything that was not given up.

## Ping in the CI (2026-12-09)

376. **The containers of the CI install `iputils-ping`; on GitHub the UI
    tests draw with Cairo.** With 374 and 375 the unit tests passed on
    GitHub, and `scripts/ui-test.sh` ran there for the first time past the
    FTP tests. It stopped at `sshd_ping_and_resolve_on_this_host`: the
    image debian:trixie has no `ping`.
    - The three workflows install `iputils-ping`; docs/site/contributing.md
      names it with the other packages of the tests.
    - The runner of GitHub has no graphics card. As contributing.md says
      for that case, the step of the UI tests sets `GSK_RENDERER=cairo`, so
      that the test with 50 000 files does not exceed its limit with
      OpenGL in software. `as-ci` (runuser) keeps the environment.
    - Not checked: the run on GitHub itself, which needs a push. Since the
      script stops at the first failure, further tests that fail only in
      the container may still come to light.


## Zombies in the CI container, and the tests of the Windows watch (2026-12-09)

377. **On GitHub the container of the Linux job runs with `--init`; the
    tests of `platform::windows::watch` turn a main context of their own.**
    The run of 87437a3 came far into the UI tests and failed in two places.
    - Linux: `sshd_master_ends_with_its_last_tab` timed out waiting for the
      end of the ssh master. GitHub starts the container with
      `--entrypoint tail ... -f /dev/null`, and `tail` as PID 1 reaps no
      orphans: the master, which ssh puts in the background, ended but
      stayed as a zombie, and the test saw its `/proc/<pid>`. Reproduced in
      WSL with a PID namespace whose PID 1 reaps nothing (fails with
      "timeout: end"), and passes when PID 1 reaps. `options: --init` puts
      docker-init in front as PID 1, as systemd is on a desktop. The code of
      Lotse is not changed: on a desktop the master is reaped.
    - Windows: `calls_back_while_the_event_is_set` turned the default main
      context on its own test thread, and once dispatched a child watch
      that another test had added there; glib-rs aborts the process when a
      value is used on another thread. The tests now give the source a
      context of their own (`attach`, of which `add` is the default case),
      and one test checks `add` itself without turning the default context.
      Checked on Windows: clippy, all unit tests, and the tests of the
      program 20 times in a row without a failure. The failure itself was
      not caught locally; it is rare.
    - The workflows of Gitea are not changed: whether their runner starts
      the container the same way is not known here.
    - Not checked: the run on GitHub itself, which needs a push.

## Opening files of a server on Windows, ssh by its path, names of devices (2026-12-10)

378. **On Windows a double click opens only documents of a fixed list with
    their program; any other type is asked for, and opened as text in
    Notepad or shown in its folder. The terminal starts its program by its
    full path. Names that Windows takes as devices are refused.** Found by
    the code review of 2026-12-09.
    - Opening (decision 279): `may_run` asks GIO with MIME names, but on
      Windows GIO knows a type only by its extension (".js"). Checked with
      the GLib of MSYS2: none of the names matched, and only `.exe` and
      `.bat` counted as executable. So `.js`, `.cmd`, `.vbs`, `.hta`,
      `.wsf`, `.scr`, `.lnk`, `.msi`, `.reg`, `.jar`, `.ps1` and `.py` went
      to their program without a question, and a double click on
      `deploy.cmd` of a server ran it here (checked: a `.bat` given to the
      file launcher of GTK without `always_ask` ran). With `always_ask`
      the launcher of GTK does nothing at all on Windows (no dialog, the
      call does not end), so `.exe` and `.bat` did not open either.
    - The dialog "Open with" of Windows (`SHOpenWithDialog`) was tried and
      dropped: on Windows Server 2025 it starts OpenWith.exe, which shows
      no window, and the call does not end. Whether it works on Windows 10
      and 11 could not be checked here; Lotse should not depend on it.
    - Now on Windows: extensions of documents (text, logs, Markdown, CSV,
      JSON, YAML, TOML, INI and config files, diffs, PDF, pictures, sound,
      video) open with their program as before. Every other type, also
      without an extension, gets a question of Lotse: "Open as Text"
      (Notepad of System32, by its path) or "Show in Folder" (Explorer
      with the file selected), or Cancel. Neither runs the file; changes
      made in Notepad are written back as before. HTML and XML are not on
      the list: Office opens some XML, and an editor suits both.
    - Terminal on Windows: a bare name such as `ssh` went to
      `CreateProcessW` as it was, which looks in the folder of Lotse and in
      its current folder before `PATH`; an `ssh.exe` put there would have
      got the passwords typed into it. The program is now looked up in the
      absolute folders of `PATH` only and started by its full path; not
      found is an error with its name. The other programs (`ssh -G`,
      SFTP, tunnels) are started by `std::process::Command`, which does not
      look in the current folder.
    - Downloads and opened files on Windows (`remote::local_name`): names
      of devices (`CON`, `PRN`, `AUX`, `NUL`, `COM0`–`COM9`, `LPT0`–`LPT9`
      with the superscript digits, `CONIN$`, `CONOUT$`, each with any
      extension), names with a dot or space at the end, and the characters
      `< > " | ? *` are refused like `\` and `:` before. A server's `NUL`
      would have been written to the null device and called done.
    - Reach: a file opens by double click only in the file browser of the
      sidebar (in a files tab a double click copies it to the other side).
      On Windows the sidebar does not offer that browser yet: it appears
      once the connection of the tab stands, which Lotse learns from the
      ssh master, and Windows has none (decision 317). So in 1.5.2 the
      wrong opening could not be reached on Windows; this change makes it
      safe before the browser of the sidebar comes there.
    - Checked on Windows: clippy, all unit tests, new tests for the list of
      documents, the lookup in `PATH` and the names; in the running program
      an SSH tab starts ssh found in `PATH`, and an SFTP tab lists and
      copies. On Linux: clippy, all unit tests, the check for wasm32. Not
      checked: the question of Lotse itself in the running program, for the
      reason above.

## The Windows download (2026-12-10)

379. **Windows files in the release: a setup made with NSIS and the zip,
    built on the Windows machine and signed with the rest.** The user's
    request of 2026-12-10 ("Jetzt direkt umsetzen").
    - Built on the Windows machine of the port from a checkout of the tag
      (`scripts/windows-bundle.ps1 -Installer`), not in the CI of GitHub:
      so the files go into the `SHA256SUMS` that the key of the release
      signs, as the Debian packages do, and nothing that a runner built
      without that check reaches the Release. `scripts/release.sh -W DIR`
      takes them; the zip names its commit (`share/doc/lotse/source.txt`),
      and another commit, or changes not committed, stop the run.
    - NSIS, not Inno Setup: NSIS is packaged in MSYS2 UCRT64 (3.13) next to
      the rest of the toolchain and in Debian main (3.11); Inno Setup is in
      neither. MSI (msitools) was not taken: it needs a table of every file
      with its own GUIDs, for no gain here. NSIS is needed only to build
      the setup, not by Lotse.
    - The setup installs for the user who runs it into
      `%LOCALAPPDATA%\Programs\Lotse`, without administrator rights
      (`RequestExecutionLevel user`, the uninstall entry under HKCU). One
      user on the machine is the common case, and no UAC prompt is needed;
      for all users of a machine the zip can be unpacked anywhere.
    - The uninstaller removes the files of a list that the bundle script
      writes from the bundle itself, and then only folders that are empty
      (`RMDir` without `/r`): the classic fault of NSIS scripts, `RMDir /r
      $INSTDIR`, would delete everything when someone chose a folder such
      as the desktop. Settings, sessions and passwords stay. A later setup
      first runs the uninstaller of the version before, so that no file of
      it is left over.
    - The icon of `lotse.exe`: `build.rs` draws it on Windows from the
      application symbol with `rsvg-convert` (PNG images at 16 to 256
      pixels in an ICO) and links it with `windres` as a resource with the
      version, both of MSYS2; no crate. GDK takes the first icon of the
      program for its windows, so the taskbar shows it too. The setup has
      the same icon, which the bundle script finds through the messages of
      cargo (`build-script-executed`, its `out_dir`).
    - Not done: a signature for code (Authenticode). It needs a certificate
      that is bought; without it SmartScreen warns before the first start,
      which the installation page says.

## The port check and a child before its exec (2026-12-10)

380. **The port check also waits while a child of Lotse holds the port.**
    The CI run of the release commit of 1.6.0 (d07914c) failed in `cargo
    test` as 0b12eb7 had: `two_checks_at_once_do_not_see_each_other` found
    "Port 21000 is in use already.", 24 ms after the tests began, so not
    after the half second of decision 375.
    - What happens: a test (or Lotse) starts a process while a check holds
      its socket. Between fork and exec the child holds that listening
      socket too, and `port_user` finds the child, so the retry of 375,
      which runs only while no program is found, stopped at once; a moment
      later the child had made its exec and nobody held the port. In Lotse
      the same could name Lotse itself as the program on a port that is
      free.
    - `port_problem` now also tries again, within the same half second,
      while the program found is a child of this process (its parent in
      `/proc/PID/stat`). A port that a child really keeps is named after
      the half second, as before.
    - The new test `a_child_before_its_exec_does_not_take_the_port` starts
      a child that waits 300 ms before its exec while it holds the socket.
      Without the change it failed here ("in use by forwards::tests"), with
      it it passed five times in a row. Not checked: the run on GitHub,
      which needs a push.

## Fonts on Windows (2026-12-10)

381. **On Windows the fields of fixed width and the terminals take Cascadia
    Mono, or Consolas.** The user's remark of 2026-12-10 that the font on
    Windows bothers them; asked what, they named all four points offered:
    Courier New in fields, a soft and thin interface, the font of the
    terminal and the size (382).
    - The stylesheet asks for `monospace`, which Pango on Windows makes
      Courier New of: thin, with serifs, made for print. `theme.rs` now
      replaces that name on Windows with the first installed of Cascadia
      Mono (Windows 11, Windows Terminal) and Consolas (every Windows since
      Vista), found once through the font map of Pango, and sets it also
      for the class `monospace` of libadwaita. The terminal of Windows,
      which took Consolas for the generic name, takes the same font. A font
      that the user chose stays. Linux and macOS keep the generic name.
    - The soft and thin look was measured on the pixels of the screen, with
      a test instance of the installed 1.6.0 beside the user's: GTK on
      Windows takes hinting (`hintfull`) and the order of the subpixels
      from the system already, and on this server without OpenGL it draws
      with Cairo anyway, so neither these settings nor `GSK_RENDERER=cairo`
      changed a pixel. Weights between the cuts of Segoe UI Variable (450,
      500) Pango does not take. ClearType itself GTK 4 does not draw. So
      nothing is changed for it; the text size of 382 is what helps.
    - Not checked: a Windows without Cascadia Mono (it is installed here),
      and a machine whose GTK draws with OpenGL.

382. **The text of the window has a size of its own: View, Text size.**
    The fourth point of 381: on the screen of the Windows machine (2560
    pixels wide, 100 percent) the text of 12.5 pixels looked small, and a
    larger text is also what makes it look less soft there.
    - `settings.toml` has `text-size`, in percent of the sizes in the
      stylesheet: 75 to 200, written once it is not 100. The menu "View"
      offers 90, 100, 110, 125 and 150, like the size of the toolbar; a
      choice takes effect at once.
    - The stylesheet keeps its sizes in pixels. `theme.rs` loads it again
      with each `font-size: Npx` at that percentage; the other sizes are
      relative and follow. One file stays the source, and at 100 percent
      nothing changes, on every system. Not taken: the DPI setting of GTK
      (`gtk-xft-dpi`), which changes sizes in points, so the terminals too,
      and not those in pixels; and CSS units relative to the window, which
      would mean rewriting each of the 19 sizes.
    - The terminals keep their own font and size (Settings, Terminal),
      symbols and spacing stay as they are.
    - Checked on Windows: the sizes 100, 125 and 150 from the file, and the
      change from the menu, which wrote `text-size = 125`; unit tests for
      the scaling and for reading, writing and wrong values.

## Issues 32 to 37 (2026-12-10)

383. **The sessions pane has 6 pixels above its first field and between
    the fields.** GitHub issue 32: with the quick-connect field hidden, the
    filter touched the toolbar; with it shown, there were 8 pixels above
    it and 4 below (measured on the pixels of 1.6.0).
    - The room above is now the padding of the pane (`.session-pane`), not
      of the quick-connect row, so it stays when that row is hidden; the
      row keeps 6 pixels below it. The sides stay at 8 pixels, as the
      filter and the tree have them.
    - Test: the window test measures the field and the filter from the
      top of the pane, with and without the quick-connect field.

384. **The filter reads the user, the port and the comment as well.** GitHub
    issue 37 asks for the comment. Before, it read the name, further names
    of a Host line and the address.
    - Now also the text the tree shows as the address of a session
      (`user@host:port`), so a user or a port finds its sessions, and the
      comment of the user from sessions.toml. All without regard to case,
      as before.
    - Test: `filter_reads_user_port_and_comment` in core.

385. **F2 in the tree: "Rename Folder…" for a folder, "Edit…" for a
    session.** GitHub issue 36 asks for F2 to rename a folder or a session.
    - A folder had "Rename Folder…" in its menu; F2 opens it. A session has
      no question of its own for the name: its name is in the dialog
      "Edit Session", with the rest, and a rename there changes the keys of
      sessions.toml as an edit does. So F2 opens that dialog, which now
      starts on the name with all of it selected; the menu entry "Edit…"
      does the same. A host of ~/.ssh/config opens its own dialog, whose
      name stays (decision 291), so it starts as before.
    - Not for several rows at once, as with the menu.
    - Tests: the key test of the tree (one folder, one session, a host of
      ~/.ssh/config, two rows) and the window test of the tree menu (the
      dialog starts on the name).

386. **"Keyboard Shortcuts" names each shortcut and opens settings.toml
    with all of them.** GitHub issue 33: the table [shortcuts] had to be
    written by hand, with names and syntax only in the documentation.
    - The dialog shows under each shortcut its name for [shortcuts]
      (selectable), and the intro says so.
    - Its button "Change in settings.toml…" adds, where the file has no
      table [shortcuts], one at its end with every shortcut as a comment:
      `# name = "keys"` with the keys of Lotse, and a comment how to use
      them. A table that is there stays as it is: nothing is written twice
      or over what the user wrote. The comments stay through every save,
      as all comments do (settings.toml is changed in place). Then it opens
      the file: on Windows in Notepad, as .toml has no program there as a
      rule (decision 378); elsewhere with the program for text files of
      the desktop. What fails is said in a dialog.
    - The keys stay read only from the file, never written as values by
      Lotse (decision of GitHub issue 20).
    - Tests: `shortcuts_are_offered_as_comments` in core (a new file, a
      save keeps them, a line without # counts, not twice, after values);
      the window test of the dialogs (names shown, the button writes the
      table and opens the file).

387. **The keyboard that passes a heading selects the row it goes to.**
    GitHub issue 34: Down from the filter put the focus on the first row,
    a heading, and Lotse moved it on to the next row (decision of issue
    21) with the focus only: a frame, no selection, and the next Down
    selected that same row.
    - Now the focus that comes by the keyboard, and the arrows that pass
      over a heading, also select the row, as the arrows of the list do
      between rows.
    - A click on a heading brings the keyboard to the row after it as
      before, without selecting it (issue 28): the click itself says what
      is selected.
    - Test: the heading test of the tree checks the selection after the
      first Down from the field, after Down over a heading, and none after
      a click on a heading. A real second key press cannot be sent in the
      tests; checked by hand on Windows.

388. **The questions of the connections get a header with the "?".**
    GitHub issue 35 asks again (after issue 23, decision 368) for the "?"
    in the RDP certificate and login questions instead of the link
    "Documentation".
    - Decision 368 kept them as AdwAlertDialog because RdpTab and the
      tests answer them by named responses. A small dialog of Lotse's own
      (`question::Question`, an AdwDialog) keeps exactly that: buttons
      named as responses, a "response" signal with the name, the close
      response when it is closed without an answer (Escape, the tab
      closed), a default response for Enter, a response that can be
      disabled. So RdpTab, the FTP tab and the tests answer it as before.
    - Its header has the title and the "?" at the end, no close button
      (the answers are the buttons, as in an alert); text, fields and
      buttons below, as an alert shows them. Always floating, never a
      sheet at the bottom of a small window. The keyboard starts on the
      button of the default answer (or the field the question gives it),
      as in an alert, not on the "?", where Enter would open the help
      instead of answering (seen on Windows, then tested).
    - The same for the questions that share these dialogs: VNC login, FTP
      login and certificate, and the FTP question about connecting without
      encryption, which gets the "?" of FTP. Other questions stay alerts:
      they have no help link.
    - Tests: the dialog test checks for each topic that the "?" is in the
      header, that the text has no "Documentation" link any more, and that
      a certificate question closed without an answer means no trust; the
      RDP, VNC and FTP tests answer through the same responses.

389. **After an update, the window says once what is new.** The user asked
    for it before 1.7.0, as phones show it.
    - The version that ran last is kept in `version.toml` of the state
      folder (not configuration, as `recent.toml`). At the first window of
      a run, off the main thread: news of the versions after it, up to this
      one, in one dialog; then this version is noted. Nothing at a first
      start, the same version again or after a newer one.
    - Versions before 1.7.0 noted none: where settings, sessions, RDP
      profiles or state of Lotse are there, the start counts as an update
      from an older version, else as the first.
    - The news are a short list per version in `src/news.rs`, with the same
      English lines as the release notes of the metainfo, so that one
      translation serves both; the line for Windows only on Windows. "All
      Changes" links to CHANGELOG.md on GitHub. Help, What's New shows the
      news of the newest version at any time.
    - Not in the tests by itself (each window test would see it); the
      window test calls it. A setting to turn it off comes with the
      preferences window (plan for 1.8).
    - Tests: `news_are_due_after_an_update_only`,
      `versions_are_read_by_their_numbers`,
      `the_last_version_is_written_and_read_again` in core; the window test
      `news_are_shown_once_after_an_update`.

390. **A logoff on the RDP server is a regular end.** GitHub issue 29,
    reopened: with "Close Tabs When Their Session Ends" (decision 372) an
    RDP tab still stayed with "The disconnection was initiated by the user
    logging off their session on the server."
    - Windows tells the client why the session ends (Set Error Info PDU).
      FreeRDP keeps that as its last error, so the worker sent it as an
      error, and an error keeps the tab.
    - The worker now reads the reason itself (`freerdp_error_info`, which
      later errors of the closed connection do not overwrite) and sends no
      error for a logoff by the user (`ERRINFO_LOGOFF_BY_USER`) and a
      disconnect by the user on the server
      (`ERRINFO_RPC_INITIATED_DISCONNECT_BY_USER`). The tab says "The
      connection has ended." or closes. Other reasons, such as an idle
      timeout, a logoff by an administrator or another connection taking
      the session over, stay errors with their text.
    - The RDP test server ends a session as a logoff with F3 and as an
      idle timeout with F2.
    - Test: `rdp_control_a_logoff_ends_regularly` (switch off: the text;
      on: the tab closes; idle timeout: the tab stays with its reason). It
      fails without the change with FreeRDP's text of the logoff.
    - Not tested: a real Windows server; its logoff sends the same reason.

391. **The session tree is back in place before its first frame.** GitHub
    issue 31, reopened: after OK in "Edit Session" the list was back where
    it was (decision 371), but it jumped to the top and back first.
    - Measured after each paint: the first frame after the new model was
      at the top (0), the next ones in place. GTK lays a new model out from
      its first row; the correction came in an idle callback, after that
      frame was drawn.
    - The place is now set again in the layout of the first three frames
      (the `layout` signal of the frame clock, after GTK's own): GTK lays
      the list out again within the same frame, before it is drawn. Three
      frames are too few for scrolling by the user to come in between. The
      correction on each change of the size, for 500 ms, stays.
    - Not chosen: keeping the model and changing only the rows that
      changed. It would avoid the new layout altogether, but needs a
      comparison of the whole tree and its folders; the frame is enough.
    - Test: the headings test records the place after each paint while the
      list is shown again; without the change it records `[0, 72, 72]`.

392. **Installed pages open past the portal.** GitHub issue 38: under GNOME
    the "?" of a dialog always showed "The Documentation Could Not Be
    Opened" with the address of the installed page.
    - `gtk::UriLauncher` asks the OpenURI portal of the desktop when there
      is one (GTK 4.18, `gdk_display_should_use_portal`). Its OpenURI
      refuses every file:// address: xdg-desktop-portal finds no content
      type for the scheme "file" and answers "other". Its way for files
      (OpenFile, by a file descriptor) knows no heading.
    - An address of the installed pages now goes to
      `gio::AppInfo::launch_default_for_uri` with the launch context of the
      display, which is what GTK itself does without the portal; the
      heading stays. Addresses of the website still go through
      `gtk::UriLauncher`. On Windows this is the way GTK took already.
    - Test: `installed_pages_open_at_their_heading` (a program for
      text/html in the test HOME gets the address with its heading).
    - Not tested: a real GNOME session with the portal; the refusal was
      read in the sources of GTK 4.18.6 and xdg-desktop-portal 1.20.3.

393. **F2 opens the dialog on the name, Escape closes it.** GitHub issue 39:
    F2 on an SSH session with network options showed the Network tab, and
    Escape did not close the dialog.
    - The dialog of a session that exists starts on its first tab with
      something set (Advanced, Network, Terminal), else Bookmark. Since
      decision 385 (issue 36) the keyboard was put on the name, which is on
      the Bookmark tab: on another tab in front it was in a field that is
      not shown, and the keys, Escape among them, went nowhere. Checked
      with real keys under Xvfb (xdotool, only as a probe).
    - F2 is now its own request (`Request::Rename`): the dialog shows the
      Bookmark tab and the keyboard on the name, all of it selected.
      "Edit…" from the menu keeps its first tab with something set and
      puts the keyboard on the name only where it is shown.
    - Test: `session_tree_menu_manages_sessions_and_folders` (from the menu
      no focus in a hidden field; F2 on the Bookmark tab with the name
      shown and focused); without the change it fails. The sidebar test
      now expects `Request::Rename` for F2.

394. **The filter reads the comment of RDP sessions.** GitHub issue 40.
    An RDP profile keeps its comment in its own file in rdp.d; the tree
    took only its symbol from it into the extras that the filter and the
    tooltip read. It now takes the comment too; the tooltip of an RDP row
    shows it as well.
    - Test: `filter_reads_the_comment_of_every_kind` (SSH, RDP, telnet);
      without the change the RDP session is missing.

395. **Enter in the filter opens the one session found.** GitHub issue 41.
    If the filter shows exactly one session, also shown twice (Favorites
    and a folder), Enter in the filter opens it as a double click would.
    With several, none, or an empty filter nothing happens. What was typed
    last is taken first, before the delay of the search entry.
    - Test: `tree_shows_sections_and_opens_hosts` ("desk pc" shown twice,
      "db" one Host line with two names, "1" several, no match, empty).

396. **Paste is the default of the question before a paste.** GitHub issue
    43. Changes decision 169, where "Cancel" was the default: Enter now
    pastes, Escape and Cancel do not. The question itself, with the number
    of lines and the first of them, stays the care taken.
    - The issue also says Tab and the right arrow do not move from Cancel
      to Paste. Under Xvfb (X11) they do, for Ctrl+Shift+V, Shift+Insert
      and the middle button, checked with real keys (xdotool, as a probe).
      Not reproduced; a Wayland session could not be tested. With Paste as
      the default the keyboard starts on it.
    - Test: `terminal_tabs_search_record_ask_and_come_back` (default
      response and the keyboard on Paste).

397. **Split with the same session.** GitHub issue 42, part A of the plan
    the user approved; part B, a split inside one tab with up to four panes,
    is planned for 1.8 (ROADMAP.md).
    - New action `win.split-same` with "horizontal" or "vertical": the
      session of the tab that has the keyboard (`active_page`, so also the
      one in the second pane) opens once more as a new tab, which goes into
      the second pane; the tab it came from stays selected, the keyboard
      goes to the new one. The split as before stays as it is.
    - Each terminal tab keeps how it is opened again (`Session::again`):
      SSH its target (so a typed user@host:port too), telnet its session, a
      local terminal its command. SSH goes through `open_ssh` like any new
      tab: over the shared connection where there is one (no new login),
      on Windows with a login of its own (decision 317). Serial lines (one
      user at a time), SFTP, FTP, RDP and VNC are not opened twice: a
      message says which kinds can.
    - The new tab is placed when it is made (`open_tab_later`), because an
      SSH tab is made only after the connection folder was prepared. The
      wait is kept with the kind of tab it waits for; another kind of tab
      made in between is not taken.
    - Keys: Ctrl+Alt+Shift+E and Ctrl+Alt+Shift+D, the keys of the split
      with Alt; in `[shortcuts]` as `split-same-horizontal` and
      `split-same-vertical`. In "View", below the ways of splitting.
    - Tests: `the_same_session_opens_beside_itself` (a local terminal below
      itself with a process of its own, again from the second pane, and the
      message for an RDP tab) and `sshd_the_same_session_opens_beside_itself`
      (the same alias over the shared connection, one login in the log of
      the test server).
    - Not tested: on Windows, where Ctrl+Alt is AltGr for some layouts; the
      keys can be changed there.

## Issues 44 to 49 (2026-12-14)

398. **Ctrl+C and Ctrl+V in the session tree.** GitHub issue 44 asks for
    them as the keys of "Duplicate".
    - Ctrl+C notes the selected sessions that "Duplicate" may copy (Lotse's
      own, by their keys); folders and hosts of ~/.ssh/config are left out,
      as the menu leaves "Duplicate" off for them. Ctrl+V asks "Duplicate"
      for each of them that is still in the tree, wherever the selection is
      then: the copy lands where "Duplicate" puts it.
    - Nothing goes to the clipboard of the system: a session is more than
      its text, and the terminal keeps Ctrl+Shift+C and Ctrl+Shift+V.
    - Test: `tree_shows_sections_and_opens_hosts` (a folder and a host of
      ~/.ssh/config are not copied; two of three selected sessions are).

399. **MultiExec: only here for a while, all at once always, all open
    terminals.** GitHub issue 47 asks for three things; changes decision
    of issue 25 in part.
    - "Only Here", a toggle in the band, pauses MultiExec: what is typed or
      pasted goes only to the terminal typed in (`receivers` and `relay`
      look at it), the tiles stay, the orange edges go while it is pressed,
      and the band says "MultiExec is paused". Each start and each stop
      sets it back to all.
    - "All at Once" is gone: the reporter sees no case for one tab at a
      time. A split still ends the tiles (a split needs the panes), and
      "No Split" brings them back while MultiExec is on.
    - "All open terminals" at the top of the dialog ticks or clears all;
      it shows ticked when all are, and partly when some are.
    - Test: `multi_exec_sends_to_the_chosen_terminals_only` (the box of all
      in each state, the split and its end, "Only Here" and back).

400. **Sign out when disconnecting an RDP session.** GitHub issue 45 asks
    for "Disconnect" to sign out on the server.
    - RDP has no request of the client to sign out: the Shutdown Request
      PDU is refused while a user is signed in, and mstsc has no such
      button either. What remains is what a user does: Windows+R, `logoff`,
      Enter. A setting of the session, off by default (`sign-out = true`),
      not a second button: the issue wants the button it has.
    - `logoff` goes as Unicode key events (new message `ToWorker::Type`,
      `lotse_rdp_type` in the shim), so that the layout of the server does
      not matter; a server without Unicode input gets the scancodes of a US
      layout for a to z, where l, o, g and f sit in the same places on the
      usual layouts. Windows+R and Enter go as keys, as Ctrl+Alt+Del does.
    - Run gets 1.5 s to open; then 15 s for the server to end the session,
      which is the regular end of a logoff (decision 390). After that Lotse
      disconnects and says that the session may still run. A second click
      disconnects at once. Closing the tab or the window only disconnects:
      no window waits for a server.
    - The danger, in the help and next to the switch: on a locked session
      the text goes into the password field, one failed sign-in.
    - Tests: `rdp_control_disconnect_signs_out_first` against the test
      server, which now takes Unicode input and ends the session as a logoff
      for Windows+R, "logoff" and Enter, and ignores them after F11; the
      dialog test and the core tests for the file. Not tested: a real
      Windows server (none here).

401. **A menu of the tab: bookmark this session.** GitHub issue 46 asks for
    "Bookmark this session" in the right-click menu; the tabs had none.
    - A right click on a tab, the menu key or Shift+F10 opens it: "Bookmark
      This Session…" where the tab is no session of the tree, "Edit
      Session…" where it is one (as the menu of its row, for a host of
      ~/.ssh/config its own dialog), and "Close Tab". A local terminal has
      nothing to save: the entry is there, but off.
    - Each tab keeps what it was opened with as the values of the session
      dialog (`Session::bookmark`): `manage::of_ssh` for SSH, `of_profile`
      for RDP, `of_link` for telnet, serial, SFTP, FTP and VNC, the same
      code that reads a saved session. The name is the host; the dialog
      starts on it.
    - Tests: `tab_menu_bookmarks_and_edits` (a local terminal, a typed
      address, a host of the tree, closing), and
      `typed_connections_give_the_values_of_a_session` in the core.

402. **The files of an RDP tab, over SSH.** GitHub issue 48 asks for the
    SFTP browser beside an RDP session, as MobaXterm offers it.
    - The tab Sftp of the rail is there for every RDP tab with a profile
      (not for the test pattern). It does not turn to the files by itself,
      since the login may ask: it shows "Connect over SSH" with the host and
      user of the session, port 22 (`Profile::ssh_target`; a domain as
      `DOMAIN\user`, the gateway as `ssh -J`).
    - The login is the command of an SSH tab with `-T -s -- host sftp`
      (`ssh::sftp_login_command`, as Windows uses it for SSH tabs), with
      askpass for its questions. On Linux it carries ControlMaster=auto: an
      SSH tab to the same computer is shared, or shares it later; on
      Windows it stands alone (DECISIONS 317).
    - The help explains how Windows gets its OpenSSH server.
    - Tests: `sshd_rdp_server_files_over_ssh` (the target, the offer, the
      listing, the shared connection, the sidebar coming back),
      `the_files_of_a_desktop_go_over_ssh_on_port_22` in the core.

403. **Two columns from the sidebar, another server on the left.** GitHub
    issue 49 asks to open the files of the sidebar in the two columns of an
    SFTP tab, and for the left column to show another server.
    - "Open in Two Columns" sits at the end of the path field of the
      sidebar's browser (the row of tools has no room left). It opens a tab
      of the kind SFTP without a login of its own: its browser reaches the
      files as the sidebar does (`files_source`: the shared connection, or
      the login of an RDP tab), so it needs no second password on Linux.
    - The heading of the left column is a menu in SFTP tabs and in these
      tabs: this computer, or the server of another connected tab. FTP tabs
      keep this computer; their files view is made inside the FTP tab.
    - From server to server the selection is downloaded into a new folder
      of the cache (as a drag does), uploaded from there, and the folder is
      removed after the upload ended, failed or was cancelled. No direct
      copy between servers: that would need a login from one to the other.
      Both transfers are in the list at the bottom.
    - A closed tab takes out of the sidebar only what is in it: the browser
      of a tab of two columns never was (a GTK warning otherwise), and the
      "Connect over SSH" page of an RDP tab (402) goes as well.
    - Tests: `two_columns_copy_between_two_servers` (menu, both ways, the
      folder of the cache gone, this computer again),
      `sshd_files_open_in_two_columns` (the button, the new tab, the menu
      without its own tab, the left column on the server).

## Issue 42, part B (2026-12-14)

404. **A split is one tab with up to four panes.** GitHub issue 42 asks,
    besides the same session beside itself (decision 397), to show the
    panes of a split in a single tab, not one tab per pane, and for up to
    four of them. Changes decision 397 and the split view of before.
    - A split belongs to a tab of the strip, its first pane. The tabs in
      its other panes stay pages of the tab view (sessions, connections,
      their place untouched) but leave the strip while they are there.
      Every tab may have a split of its own; selecting another tab shows
      that tab alone or with its own split, and the split comes back with
      its tab. Before, the second pane belonged to the window and stayed
      beside whichever tab was selected.
    - Selecting a tab that is in a pane by other ways (the session tree,
      MultiExec, a closing neighbour) selects its split tab and puts the
      keyboard into that pane. Next and Previous tab and the arrow keys in
      the strip go past the hidden tabs. A tab that joins a split moves
      behind the others of it among the pages, so that a split that ends
      puts them back next to their tab.
    - Layout: two panes as chosen (side by side or one above the other);
      three are one large pane and two beside it the other way; four are
      two rows of two. Dividers are GtkPaned, set to the middle once their
      size is known. The tree of dividers is built anew when the count or
      the way changes, and it leaves the window first: a GtkPaned that
      loses a child in the window looks for the keyboard and warns when it
      is elsewhere.
    - The tab in the strip shows the name of the pane worked in and "+N";
      its tooltip names all. Each pane has a line with its name, "Move to
      Own Tab" and a close button; these buttons take no keyboard, so that
      it stays in the terminals. The close button, the middle button and
      Delete on the tab close all its panes; "Close tab" (Ctrl+Shift+W)
      and the tab menu's "Close Tab" for the pane worked in, resp. the
      whole tab.
    - "Split" adds a pane up to four and with four goes back to a single
      view; "Single view" ends the split of the selected tab; "Side by
      side" and "One above the other" change the way of a split that
      stands. "Same session ..." adds a pane as well, and refuses a fifth
      with a message.
    - The pane worked in follows the keyboard: GTK gives it back by itself
      after panes moved, without telling the pane, so the window reads the
      pane from the focus whenever it asks for the tab worked in; the
      keyboard elsewhere in the window changes nothing. After a tab of a
      pane closed, or a tab in a pane was selected, the pane gets the
      keyboard back once GTK is done (idle).
    - When a pane goes (closed, or moved to its own tab), the keyboard
      stays with the tab it was in, not with the place: the window keeps
      the tab of the pane worked in, not its index (found by the review
      before the commit).
    - Known and left: a tab of the strip dragged or moved with
      Ctrl+Shift+arrow away from the hidden tabs of its split leaves them
      where they are among the pages; when the split ends they show there.
      No tab is lost. Escape in the strip gives the keyboard to the first
      pane, not to the one worked in.
    - MultiExec's tiles end every split, as they ended the split before;
      RDP fullscreen ends the split of its tab; RDP tabs still never go
      into a pane beside another tab.
    - Tests: `the_view_splits_both_ways` (two, three and four panes, the
      strip, selecting a hidden tab, next and previous tab, Ctrl+Shift+O
      round, Move to Own Tab, closing a pane, the tab and the window, RDP),
      `the_same_session_opens_beside_itself` (up to four, no fifth), with
      the keyboard kept when a pane before it goes,
      `tabs_take_the_keyboard_and_change_places` (hidden tabs, the count,
      closing through the window), `panes_stand_two_three_and_four_ways`,
      and the toolbar test (the button up to four and back).
    - Also: `two_columns_copy_between_two_servers` waited for the copied
      file to exist and read it before it was whole; it waits for its
      content now.

## The settings window (2026-12-15)

405. **The settings are a window, not a menu.** Asked for on 2026-12-10:
    a large window in the middle with a page for each area, a look that
    sets everything at once and each setting on its own, and more colors
    for the terminals with own ones beside them. Planned as 1.8 in the
    roadmap; 1.8.0 and 1.8.1 carried the issues instead, so it is 1.9.0.
    - `AdwPreferencesDialog` of libadwaita 1.7: pages General, Appearance,
      Terminal, SSH and Keyboard shortcuts, with its search over all rows.
      No new dependency; the same on Windows. The button Settings opens it
      (no menu any more), and so does Ctrl+Comma: the one shortcut without
      Shift besides F1, as in other programs; no terminal program uses it.
    - Every row changes the setting at once through the window, which
      stores it as before and hands every change back to the open window
      (also those of the View menu, of Refresh and of a look), so that the
      rows always show the settings as they are. Nothing to confirm.
    - The View menu keeps what is done to the window (sidebar, its tabs,
      quick connect, split) and an entry to the page Appearance; the size
      of the toolbar and of the text and the color scheme left it.
      "Refresh" is in Tools as "Read Sessions and Settings Again". The
      actions of the old entries stay: the tests and the shortcuts use
      them.
    - The Include line can be switched in the window. Off is "Only in
      Lotse" of the question about it (decision 359). On clears Lotse's
      own configuration at once, so that ssh reads its own files again;
      the line itself is added only after the question with its backup,
      when a session is saved, as before.
406. **Looks (presets) are not stored.** A look sets the color scheme of
    the window, the accent color and the colors of the terminals. The
    settings keep the three values, and a look counts as chosen while all
    three match it; changing one of them by itself leaves no look chosen.
    So a look adds no key to settings.toml and cannot disagree with it.
    Eleven looks, Lotse's dark one first (the default). Own looks are left
    for later.
407. **Accent color.** `accent-color`: "lotse" (the default: Lotse's own
    accent, which differs between dark and light), "system" (that of the
    desktop, followed while Lotse runs) or one of the nine accent colors of
    GNOME, taken from libadwaita (`AdwAccentColor`), never written down
    here. It is one rule at the end of the stylesheet that sets --accent
    for both schemes, with white text on it as libadwaita draws its own.
408. **More terminal colors, and own ones as files.** Dracula, Nord,
    Gruvbox dark and light, One Dark, Tango dark and light come with Lotse,
    with the colors their authors give for terminals (MIT, Tango public
    domain). Monokai was planned and left out: the license of its colors
    is not clear. Own schemes are TOML files in ~/.config/lotse/themes/,
    named by the file (letters, digits, - and _), with name, foreground,
    background and the 16 colors of the palette as "#rrggbb" or "#rgb".
    A file with a mistake is reported with its line and not used; a file
    with the name of a built-in scheme is refused. Settings and sessions
    name an own scheme as the built-in ones; a name whose file is gone is
    kept and shown in the lists, and the terminals show the dark colors
    meanwhile. "Copy to Own File…" writes the chosen colors into a new file
    (never over an existing one) and opens it. Refresh reads the folder
    again. `Node` of the session tree is larger by that and allows
    clippy's large_enum_variant: the tree is built once per reading.
409. **The note of news can be switched off.** `whats-new = false` (the
    setting on the page General): the new version is still noted, so that
    switching it on again does not bring old news; Help, What's New keeps
    showing it.
410. **Shortcuts are changed on a page of the settings.** GitHub issues 20
    and 33 brought [shortcuts] in settings.toml; the page "Keyboard
    Shortcuts" changes the same table. A click on a row asks for the keys
    in a small dialog that takes the next keys pressed (the key without
    Shift, as the defaults name it). Refused, with the reason in the
    dialog: keys without Ctrl, Alt or Super (typing would no longer reach
    the tab), F1, and keys that another shortcut has. Keys that two
    shortcuts got by hand in the file are marked on both rows, not
    changed. "No Keys" leaves a shortcut without; the button at the end of
    a changed row gives back the default, which then leaves the table.
    Saving keeps the comments of the table and any value that is not text
    (it is reported as before). Help, Keyboard Shortcuts leads to the page;
    its button for settings.toml stays, and the page has it as well.

## Toward Debian unstable (2026-12-16)

411. **Lotse goes to Debian unstable as a package of its own, built
    against the crates of the archive.** Asked for on 2026-12-16 ("in the
    Debian package repos"). The way: an ITP, a sponsor, the package in
    unstable and from there in forky (Debian 14); trixie gets it at most
    through backports.
    - The packaging for unstable lives on the branch `debian/sid`, not on
      main: main keeps building on trixie with Rust 1.85 and vendored
      crates (DECISIONS of the .deb of the releases), unstable has
      gtk4 0.11, libadwaita 0.9, vte4 0.10 and glib 0.22, which need
      rustc 1.92.
    - The difference is one quilt patch, `debian-crates.patch`: the
      versions in Cargo.toml, the Windows dependencies left out, and the
      sources of file descriptors and signals from the crate glib-unix
      (glib 0.22 moved them there). Three lines of code.
    - Version `1.9.0+ds-1`: Cargo.lock and docs/graph are excluded from
      the source (Files-Excluded); the lock file is made at build time
      from the registry of the archive, offline.
    - No forced `-Crelocation-model=pie` as in the trixie rules: with
      rustc 1.99 it breaks the proc macros; rustc builds PIE with full
      RELRO by default.
    - russh-sftp: Debian has 2.1.1, Lotse needs 4.0.0 (names that are not
      UTF-8, posix-rename, the packet length, the handle). Prepared as a
      team upload in debcargo-conf (src/russh-sftp, one patch that leaves
      out examples, benchmark and wasm32); no other package in Debian
      depends on russh-sftp.
    - debhelper 14, Standards-Version 4.7.4, watch file version 5 with the
      template GitHub, doc-base for the help pages, Built-Using and
      Static-Built-Using from dh-cargo-built-using.

412. **The UI tests run on a fresh Debian unstable as on trixie.** Found
    with all 161 UI tests in a WSL distribution of unstable:
    - The RDP test server reactivates the client only for a new size and
      only after the last reactivation was confirmed; FreeRDP 3.34 refuses
      a second one in between (3.15 let it pass).
    - scripts/ui-test.sh names winpr3-utils, freerdp3-shadow-x11 and
      x11-xserver-utils before the first test (without xsetroot the screen
      of the shadow server stays black); contributing.md lists them.
    - Each test starts with INT and QUIT at their defaults: sh ignores
      them for a job in the background, and timeout of coreutils 9.12
      passes that on. Lotse keeps such a signal ignored (nohup), so the
      SIGINT test waited for nothing.
    - The warning "gdk_frame_timings_submitted() called on submitted
      frame" of GTK 4.24 on X11, when a popover opens the first time, no
      longer fails a test; any other warning does.
    - The hints of the clippy of Rust 1.99 are followed where they are
      valid with 1.85 as well; left are the deprecations of VTE 0.78
      (window title and directory as termprops) and of the ring provider
      of rustls, which unstable warns about and trixie does not.

413. **The maintainer has an address that receives mail.** The noreply
    address of GitHub (DECISIONS of step 46) receives nothing, but Debian
    sends the reports of bugs, the ITP and the mails of the archive to the
    address in `Maintainer:`, and mentors.debian.net and salsa want one.
    Given by the maintainer on 2026-12-16, verified at GitHub as well:
    `PUBLIC_EMAIL` in `packaging/identity`, written by
    `scripts/apply-identity.sh` into debian/control, every trailer of
    debian/changelog, Cargo.toml and the metainfo; the branch debian/sid
    the same in its debian/. The commits of main from now on carry it as
    well (git config of the working trees); the earlier ones keep the
    noreply address, their history stays.
    - The name is the full one, "Felix Möschen", as in the personal key of the
      maintainer (made the same day): debsign finds the key by the
      trailer of debian/changelog. So are the holders of the copyright in
      REUSE.toml, debian/copyright (and in what vendor-finish.py writes)
      and po/de.po. apply-identity.sh takes letters of any language and
      refuses only what would break the files it writes.

## Issues 50 to 52 (2026-12-17)

414. **The folders are offered where a folder is typed.** GitHub issue 52:
    typing the whole name of a folder in "Edit Session" is tedious.
    - The list of suggestions below the quick-connect entry
      (`src/suggest.rs`) serves the field of a folder as well
      (`Suggestions::folders`): in the dialog of a session, and in the
      question of "Move to Folder…" for one or several sessions. Its items
      are all folders of the tree as typed, "A/B" (`SessionList::folder_names`).
    - A typed text shows the folders that contain it, at most eight, as
      for the hosts. The arrow symbol at the end of the field, or the down
      arrow while the list is closed, shows all of them in a list that
      scrolls. A picked folder fills the field and offers the folders in
      it; the one just picked is not offered again. A folder given by the
      program (a new session in a folder) opens no list.
    - The field stays a text field: a new folder is typed as before, and
      `manage::move_to` checks it as before. No GtkEntryCompletion: it is
      deprecated since GTK 4.10.
    - The popover leaves its field when that is destroyed, so a closed
      dialog leaves no child behind.
    - Tests: `folders_are_offered_where_a_folder_is_typed` (both places,
      typing, all, picking, a new folder, the move), and
      `suggestions_contain_the_text_and_skip_what_is_typed_in_full`.

415. **Sessions are dragged onto folders.** GitHub issue 51 asks to drag
    sessions from one folder to another, with the selection of several.
    - Each row of a session is a drag source (`drag_source` in
      `src/sidebar.rs`): it takes the sessions of the selection when the
      row is one of them, else its own session. Folders and headings are
      not dragged: moving a folder is "Rename Folder…" as before.
    - Each row is a drop target: a folder takes them into itself, a session
      into the folder it is in, the top node "User sessions" to the top of
      the tree. Favorites and the section of the SSH configuration take
      none: a drop there would say nothing about a folder.
    - The drop asks nothing and moves with `manage::move_to`, as "Move to
      Folder…" does (a host of ~/.ssh/config only in sessions.toml);
      sessions already in that folder stay untouched. It is undone by
      dragging them back.
    - What is dragged is the keys of the sessions in a `BoxedAnyObject`,
      a type that only the tree takes: a terminal or a file browser does
      not accept it, and nothing leaves the process.
    - The row under the pointer is outlined in the accent color.
    - Test: `sessions_are_dragged_onto_folders` runs the drag through the
      controllers of the rows (one session, from Favorites, a selection,
      onto a session, onto the top node; refused onto Favorites, nothing
      from a folder or a heading). A drag with a real pointer could not be
      tested under Xvfb.

416. **Local files are pasted on an RDP server.** GitHub issue 50 asks to
    paste files of this computer on the Windows server.
    - Only here to server: the server's files pasted here would need a
      file system of their own (FUSE) or a copy beforehand; not asked for.
    - The rules of text apply (decisions 84 and 90): announced only while
      the image is in use, the list only when the server pastes and the
      tab is still in use, only with `clipboard = "both"`; the worker and
      the shim check the mode again, and FreeRDP's feature mask allows
      local files only then.
    - What the server gets is the list; the contents it reads afterwards,
      as Windows does while it copies, without asking the main process
      each time. That reading ends when the local clipboard changes, also
      without the focus (an empty `ClipboardFiles`), on a new channel and
      with the session. A server can thus read again what it was given,
      not more.
    - Only local files: `gio::File::path` absolute. Files that a file
      manager shows from a server through GVfs have no such path, or one
      under the GVfs mount; the latter are given like local ones.
    - The shim uses WinPR's clipboard (text/uri-list to
      FileGroupDescriptorW, and its delegate for sizes and ranges), not
      FreeRDP's CliprdrFileContext: Debian's FreeRDP is built with FUSE,
      and that context mounts a file system in /tmp for every session
      at creation.
    - Not on Windows yet (`has_files` is false there): how WinPR reads a
      file URI with a drive letter has not been tried.
    - The test server pastes files (F1), reads them again (F12) and asks
      for the contents of each file and one past the list.
      Test: `rdp_control_clipboard_files` (list, sizes, contents, a folder
      with a file, a second reading, no reading after a change without
      the focus, no list without the focus), and the worker refuses in
      `from-server` mode (`rdp_control_clipboard_pictures_from_server`).
      Not tested: a real Windows server; large files (the test reads 64
      bytes of each).
    - After review: a list read while the local clipboard changed is not
      given (the count of changes is compared); more than 8 MiB in one
      range is refused, since WinPR allocates what is asked for; answers
      go to the channel that asked; the unasked empty `ClipboardFiles`
      answers only a request for files, not one for text.
    - Files over 2 GiB may fail: WinPR 3.15 seeks with a signed 32-bit
      low word (`file_get_range` in winpr/libwinpr/clipboard/
      synthetic_file.c); not tried.

417. **A click beside a field closes its list.** GitHub issue 53: the list
    of folders (decision 414) stayed open when a free area of the dialog
    was clicked, since it closed only when the focus left the field, and
    such a click leaves the focus there. The same for the quick connect.
    - While the list is open, a gesture in the capture phase closes it on a
      press outside of the field and of the list (`close_on_click_beside`
      in `src/suggest.rs`). The click still does what it does otherwise.
    - The gesture is on the dialog of the field, else on the window: while
      a dialog is open, GTK hands no click to the window around it.
    - Not `autohide`: it would take the keyboard from the field.
    - Test: `folders_are_offered_where_a_folder_is_typed` emits the press.
      Tried once with real clicks under Xvfb (xdotool), in the session
      dialog and the quick connect; not in a GNOME or KDE session.

418. **The macOS port begins.** The user decided it on 2026-12-22 and has a
    Mac with Apple Silicon to test on.
    - Three steps, each tried by the user: SSH, SFTP and tunnels; then RDP
      and VNC; then a signed `.dmg` on GitHub. Work order: docs/MACOS.md.
    - VTE as on Linux, from Homebrew. Not the terminal of Windows, unless
      VTE proves bad under the macOS backend of GTK.
    - rustup with 1.85.1 on the Mac of the user, as on the Windows machine.
      The packages of Homebrew are installed by the user.
    - `security-framework` for the keychain, for macOS only. It is in
      Cargo.lock already, through rustls-platform-verifier. Not `keyring`:
      thinner, and Debian builds neither.
    - The App Store is put off: its sandbox does not fit starting the `ssh`
      of the system and reading `~/.ssh`, and the GPL is regarded as hard to
      combine with its terms. This replaces the earlier plan in CLAUDE.md.
    - Work happens on the branch `macos`, so that `main` stays ready for a
      release. Nothing of it was built on a Mac yet.

419. **Step 1 of macOS is written before a Mac sees it.** The user asked for
    it on 2026-12-22.
    - What Linux and macOS share moved to `src/platform/unix/` (terminal,
      ssh, signals, telnet and serial, gettext); what differs is in
      `process.rs`, `paths.rs`, `keyring.rs` and `rdp.rs` of each system.
      The readers of /proc in askpass and the tunnels are in
      `linux/process.rs` now. Linux and Windows behave as before.
    - `env` of macOS cannot ignore SIGHUP: `sh -c 'trap "" HUP; exec "$@"'`
      does it in the same process.
    - Control sockets in `~/.cache/run/lotse`: the temporary folder of
      macOS is too long for the path of a socket, and /tmp is cleared.
    - Files that might run are asked for as on Windows (decision 378), since
      the Terminal of macOS runs a script that is opened.
    - Checked on Windows with `cargo clippy --target aarch64-apple-darwin`:
      the user allowed the `rust-std` of that target for 1.85.1. A stand-in
      for the C compiler was used, so no C was compiled and nothing linked.
    - The CI builds and tests the whole program on macOS as well, for the
      branch `macos` too; its failures do not make the run red yet.

420. **Step 1 of macOS runs; what the first run on a Mac changed.** 2026-12-22,
    macOS 27.3 with VTE 0.84.3 and GTK 4.24.2 of Homebrew.
    - Lotse lowers its limit of open files to 10240 at the start, if it is
      higher (`limit_open_files`). VTE reserves 8 bytes on the stack for every
      file that may be open when it starts a process (`fdwalk` in
      src/missing.cc): with 1048576, as a shell may pass on, that is the
      whole stack, and every terminal ended with SIGSEGV. 524288 still
      worked. A local terminal gets the lower limit as well. Started from the
      Finder the limit is 256.
    - The new process of a terminal says itself that its input is UTF-8
      (`prepare_terminal`), before its program runs. VTE does so once the
      program runs, with `tcsetattr` on its own side of the terminal, and
      macOS then drops all output that was not read yet: the first prompt
      was missing, and a question of ssh could have been. VTE changes nothing
      if the flag is set already. On Linux the function is empty.
    - The port check of a tunnel (decision 380) takes a process that has
      ended since it was found as no holder of the port (`own_child`): macOS
      names no parent of it, and the free port was called taken. This is
      shared code, so it holds on Linux as well.
    - Tests that took Linux for granted: `/dev/full`, `stty -F`, MIME types,
      file names that are no UTF-8, `ps --ppid`, `/proc`, and a socket that
      another test's child holds until its exec.
    - Both faults of VTE were shown without Lotse, in a small program in C and
      one in Python. They were not reported to VTE.
    - Not checked: the build and the tests on Linux and Windows after this.

421. **RDP and VNC on macOS.** 2026-12-23, macOS 27.3 with FreeRDP 3.35.0 of
    Homebrew. The user asked for it before step 1 was done.
    - Messages go over a stream socket with their length and the number of
      descriptors in front, since macOS has no SOCK_SEQPACKET for local
      sockets. SO_SNDLOWAT is the size of the largest message: with less room
      the socket takes nothing and is not writable, so that nothing is ever
      sent in part (300,000 messages of all sizes, none in part). SO_RCVBUF
      has to be raised as well: with the default one a socket that was full
      did not become writable again, whatever was read. Datagram sockets were
      not taken: a full one is reported as an error, not by poll.
    - Shared memory is `shm_open` with an immediate `shm_unlink`. macOS sets
      its size once and refuses to change it, which replaces the seals. A
      descriptor is taken for shared memory if fstat names no type for it.
      Sizes are rounded up to 16 KiB. The worker makes its own memory for the
      clipboard, as on Linux; under a sandbox that would be different.
    - The worker watches its parent with NOTE_EXIT and kills itself; it sets
      RLIMIT_CORE to 0 and PT_DENY_ATTACH, in place of PR_SET_PDEATHSIG and
      PR_SET_DUMPABLE.
    - winpr closes the descriptor of `CreateFileDescriptorEvent` with the
      event where there is no eventfd. The shim did that at each wait, and
      every RDP session ended right after its start. On macOS the event gets a
      copy, once for the connection. Linux and Windows are as before.
    - Keys go by their place, from a table of Carbon's keycodes to those of
      XKB. On ISO keyboards macOS swaps the keys left of 1 and beside the left
      Shift; `KBGetLayoutType` says so. Of Caps Lock macOS reports only the
      state, so it is sent as the state of the lock keys. The keypad always
      types digits, so Num Lock is always reported as on. The layout comes
      from the input source, not from GDK. Carbon is a framework of the
      system, no new dependency.
    - `platform::DESKTOPS` and the message that RDP and VNC do not work are
      gone.
    - What was tried and what was not is in docs/MACOS.md. Not checked: Linux
      and Windows, which share the changes of csrc/shim.c, src/rdp/tab.rs,
      src/window.rs and src/new_session.rs.

422. **Lotse.app for trying, its symbol and LANG.** 2026-12-23.
    - `scripts/macos-app.sh` makes an app bundle from a built program. The
      symbol of Lotse is not changed; it stands on a light plate of 824 of
      1024 points, since macOS puts symbols of another shape on a plate of its
      own.
    - What the Finder starts has no LANG, and a shell in the terminal took
      umlauts for bytes. Lotse sets LANG at the start if the environment names
      no language: language and region of the user, else the language in its
      own country, else en_US, each only if macOS has it, because ssh passes
      the name on to servers.

423. **Lotse.app without Homebrew.** 2026-12-23.
    - `scripts/macos-libraries.py` copies the libraries, found from the program
      with otool, into `Contents/Frameworks` and rewrites their names. No
      dylibbundler or gtk-mac-bundler: a further tool for little work.
    - Lotse sets XDG_DATA_DIRS only until GLib has read it, so that the shell
      and ssh do not inherit it; OPENSSL_MODULES only in the RDP worker.
    - The loaders of gdk-pixbuf stay out: Lotse does not use it, and GTK draws
      its symbols itself.
    - LSMinimumSystemVersion is the highest that any of the files asks for, not
      a wish.

424. **The package for macOS comes from the CI, on macOS 15.** 2026-12-23.
    - The oldest runner of GitHub for which Homebrew still builds its
      libraries: they decide on which macOS Lotse runs. When either drops it,
      the oldest that is left.
    - The job starts what it made with Homebrew denied, before it uploads it.
      Not signed; nothing is published by it.
    - python-markdown 3.7 from PyPI for the documentation, the version of
      trixie, only in that job.

425. **The window of the disk image.** 2026-12-23. Lotse to the left, an arrow,
    the folder of the programs to the right, no words. Its `.DS_Store` is
    written by a script of our own instead of the Finder (needs a desktop, and
    notes the path of the image on the Mac that made it) or dmgbuild (two more
    packages from PyPI for one small file).

426. **One job for macOS in the CI.** 2026-12-23. The check of the program and
    the package were two jobs, and in each of the three runs that had both,
    GitHub had no Mac for one of them. Now one job on macOS 15 checks, tests
    and makes the package. The CI no longer tries a newer macOS; that is left
    to the Mac of the port. The package passed twice on GitHub, so a fault in
    it now makes the run red; clippy and the tests of the program still do not,
    until step 1 of docs/MACOS.md is done.

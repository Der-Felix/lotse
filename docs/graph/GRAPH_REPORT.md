# Graph Report - lotse  (2026-12-14)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.8.0.

## Corpus Check
- 202 files · ~486,594 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6801 nodes · 17051 edges · 285 communities (241 shown, 44 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1087 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- manage.rs
- window.rs
- RdpTab
- gettext
- MainWindow
- icons.rs
- settings.rs
- chain.rs
- tunnels.rs
- store.rs
- carriers.rs
- Session
- sessions.rs
- run_with_ssh
- SftpBrowser
- windows/line.rs
- help.rs
- NewSessionDialog
- plain.rs
- mobaxterm.rs
- NewSession
- .new
- import.rs
- TunnelEditor
- src/helpers.rs
- forwards.rs
- vnc.rs
- src/ftp.rs
- FilesView
- windows/rdp.rs
- exchange.rs
- FtpTab
- TabStrip
- TunnelList
- ffi.rs
- ssh_config.rs
- Channel
- Status
- Error
- sftp_browser.rs
- transfers.rs
- ExportDialog
- shim.c
- scancodes.rs
- linux/ssh.rs
- rdp-test-server.c
- windows/keyring.rs
- rdp/remote.rs
- linux/rdp.rs
- Milestone 5: design round (branch m5-design, from m4-complete)
- opened.rs
- windows/terminal.rs
- watch.rs
- document.rs
- vnc.c
- ssh_config_edit.rs
- prelude
- Inner
- Question
- profile.rs
- sidebar.rs
- new_session.rs
- super
- output.rs
- core/src/ftp.rs
- src/remote.rs
- telnet.rs
- windows/shm.rs
- tree_actions.rs
- SessionList
- TransferPanel
- Changelog
- clipboard.rs
- worker.rs
- masters.rs
- NewSession
- Terminal
- dib.rs
- Host
- transfer_panel.rs
- WinTerminal
- platform/mod.rs
- TerminalView
- terminal_interface
- check-pool.py
- Control
- linux/line.rs
- run
- Split
- rdp_of
- Inner
- linux/terminal.rs
- Session
- src/askpass.rs
- known.rs
- ToWorker
- Field
- StationList
- .done
- RemoteView
- src/ssh.rs
- Run
- surface.rs
- ImportDialog
- io.rs
- unix.rs
- ToMain
- Inner
- tab.rs
- Client
- Home
- rdp-worker-test.py
- CliprdrClientContext
- env
- theme.rs
- OpenSsh
- Event
- client.rs
- core/src/askpass.rs
- Paths
- Canvas
- Link
- transfer.rs
- Fake
- Event
- terminal_log.rs
- ipc.rs
- testdir.rs
- build.rs
- linux
- .take
- windows/ssh.rs
- server_load.rs
- Configuration files
- .request
- local.rs
- Icon
- Launcher
- Architecture
- linux/shm.rs
- TerminalSettings
- Note
- .drag_content
- windows.rs
- core/src/helpers.rs
- dialogs.rs
- Porting Lotse to macOS and Windows
- with
- .build
- palette.rs
- files/mod.rs
- none.rs
- proto.rs
- ClipMode
- Opt
- build-site.py
- vendor-finish.py
- Form
- session.rs
- run
- folds.rs
- .decode
- Target
- Found
- .ask_convert
- .refresh
- check-pool-test.py
- Added
- KeyKind
- path
- import_dialog.rs
- .send
- write
- Lotse UI design
- RDP
- .github/workflows/ci.yml
- logins
- telnet
- remote_ops.rs
- .download
- UINT
- page.rs
- connection_notice
- stdio
- Releasing Lotse
- Suggestions
- Rail
- RemoteFiles
- .take
- Conn
- core/src/news.rs
- Decisions (nightly-m1)
- README.md
- Band
- Turned
- Widget
- icon-sheet.py
- Lotse
- Packaging and delivery
- The window
- Guides
- import.md
- windows
- keys.rs
- Shown
- ui-test.sh
- respond
- Fake
- Kind
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Writer
- 11. Planned crate structure
- .spawn
- .new
- secret.rs
- Lock
- windows/i18n.rs
- LinuxPaths
- Milestone 1
- platform/rdp.rs
- Button
- .file
- bind_row
- Troubleshooting
- serve_on
- github-release.py
- entry_icon
- arguments
- Installation
- MultiExec
- Security
- linux
- first_answer
- viewers.rs
- Contributing
- The file browser
- SSH sessions
- Lotse
- Roadmap
- release.sh
- run
- row_of
- Answer
- drawn_in_colors
- Escape
- [1.4.0] - 2026-12-04
- [1.5.0] - 2026-12-08
- [1.8.0] - 2026-12-14
- Request
- on
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- Source
- T
- Lotse
- Known limits
- Keyboard shortcuts
- main
- check-public.sh
- code-map.sh
- Checklist for you: GNOME and KDE Plasma
- lotse
- update-po.sh
- apply-identity.sh
- screenshots.sh
- smoke-test.sh
- vendor.sh
- is_colored
- Correction round 1.2.1 (branch m6-layout)
- lotse-line

## God Nodes (most connected - your core abstractions)
1. `gettext()` - 332 edges
2. `MainWindow` - 184 edges
3. `NewSessionDialog` - 123 edges
4. `RdpTab` - 118 edges
5. `SftpBrowser` - 114 edges
6. `gettext()` - 88 edges
7. `paths()` - 63 edges
8. `Tunnel` - 61 edges
9. `NewSession` - 58 edges
10. `settle()` - 58 edges

## Surprising Connections (you probably didn't know these)
- `The C shim (`csrc/shim.c`, `csrc/shim.h`)` --references--> `end_paint()`  [INFERRED]
  docs/ARCHITECTURE.md → csrc/shim.c
- `11.2 What stays shared` --references--> `channel_event()`  [INFERRED]
  docs/PORTING.md → csrc/shim.c
- `11.3 What `platform/macos` and `platform/windows` have to provide` --references--> `channel_event()`  [INFERRED]
  docs/PORTING.md → csrc/shim.c
- `Issues 44 to 49 (2026-12-14)` --references--> `lotse_rdp_type()`  [INFERRED]
  DECISIONS.md → csrc/shim.c
- `Milestone 5: design round (branch m5-design, from m4-complete)` --references--> `check_tree()`  [INFERRED]
  DECISIONS.md → scripts/check-pool.py

## Import Cycles
- 1-file cycle: `src/platform/mod.rs -> src/platform/mod.rs`
- 1-file cycle: `src/rdp/session.rs -> src/rdp/session.rs`
- 1-file cycle: `src/sidebar.rs -> src/sidebar.rs`
- 1-file cycle: `src/toolbar.rs -> src/toolbar.rs`
- 2-file cycle: `core/src/exchange.rs -> core/src/import.rs -> core/src/exchange.rs`
- 2-file cycle: `src/sftp/local.rs -> src/sftp/mod.rs -> src/sftp/local.rs`
- 2-file cycle: `core/src/ssh_file.rs -> core/src/store.rs -> core/src/ssh_file.rs`
- 3-file cycle: `core/src/exchange.rs -> core/src/import.rs -> src/export_dialog.rs -> core/src/exchange.rs`

## Communities (285 total, 44 thin omitted)

### Community 0 - "manage.rs"
Cohesion: 0.07
Nodes (92): a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out(), check_followers() (+84 more)

### Community 1 - "window.rs"
Cohesion: 0.06
Nodes (92): a_click_beside_a_dialog_closes_it_unless_it_was_changed(), a_session_ends_well_by_its_exit_code(), Ssh, answer(), answer_asked(), answer_question(), bad_symbols(), broken_rdp_profile_is_not_opened() (+84 more)

### Community 2 - "RdpTab"
Cohesion: 0.05
Nodes (8): has_image(), has_text(), Certificate, RdpTab, same_place(), Clipboard, content(), toggle()

### Community 3 - "gettext"
Cohesion: 0.05
Nodes (42): prepare_folder(), DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), read(), main() (+34 more)

### Community 4 - "MainWindow"
Cohesion: 0.06
Nodes (11): MainWindow, own_program(), Place, File, Folder, SettingsChange, Tool, Folder (+3 more)

### Community 5 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 6 - "settings.rs"
Cohesion: 0.05
Nodes (62): COMMENT, ICON, MAX_COMMENT, MAX_MOBAXTERM_ICON, MAX_PATH, MOBAXTERM_ICON, RECORD_TO, TERMINAL_COLORS (+54 more)

### Community 7 - "chain.rs"
Cohesion: 0.05
Nodes (53): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), Fault (+45 more)

### Community 8 - "tunnels.rs"
Cohesion: 0.05
Nodes (58): a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use(), entry() (+50 more)

### Community 9 - "store.rs"
Cohesion: 0.08
Nodes (63): gettext(), include_needed(), save(), own_config(), set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user() (+55 more)

### Community 10 - "carriers.rs"
Cohesion: 0.05
Nodes (46): alive(), askpass_program(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines() (+38 more)

### Community 11 - "Session"
Cohesion: 0.07
Nodes (21): Command, environment(), Start, wrap(), end(), idle(), Again, Local (+13 more)

### Community 12 - "sessions.rs"
Cohesion: 0.08
Nodes (53): Item, Table, Step, At, Key, walk(), bad_entries_are_reported(), contains() (+45 more)

### Community 13 - "run_with_ssh"
Cohesion: 0.09
Nodes (61): capture(), close_tab(), control_sockets(), echo_server(), IconSet, Adwaita, Breeze, Empty (+53 more)

### Community 14 - "SftpBrowser"
Cohesion: 0.05
Nodes (4): CommandSource, permission_grid(), pipe_start(), SftpBrowser

### Community 15 - "windows/line.rs"
Cohesion: 0.03
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 16 - "help.rs"
Cohesion: 0.05
Nodes (38): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT (+30 more)

### Community 17 - "NewSessionDialog"
Cohesion: 0.04
Nodes (3): choice(), entry(), NewSessionDialog

### Community 18 - "plain.rs"
Cohesion: 0.06
Nodes (39): ssh_name_is_free(), addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow (+31 more)

### Community 19 - "mobaxterm.rs"
Cohesion: 0.07
Nodes (56): field_name(), a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), by_name(), byte_of(), Call, decode() (+48 more)

### Community 20 - "NewSession"
Cohesion: 0.06
Nodes (48): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+40 more)

### Community 21 - ".new"
Cohesion: 0.09
Nodes (27): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), children(), command_line(), control_names(), design_elements_work_together() (+19 more)

### Community 22 - "import.rs"
Cohesion: 0.08
Nodes (38): entries(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole(), apply(), Candidate, Choice (+30 more)

### Community 23 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 24 - "src/helpers.rs"
Cohesion: 0.07
Nodes (36): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), Check, check_dialog(), Ping, check_port() (+28 more)

### Community 25 - "forwards.rs"
Cohesion: 0.09
Nodes (43): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+35 more)

### Community 26 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 27 - "src/ftp.rs"
Cohesion: 0.07
Nodes (28): ANONYMOUS_PASSWORD, fingerprint(), folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS (+20 more)

### Community 28 - "FilesView"
Cohesion: 0.09
Nodes (15): arrow(), Call, column(), DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay() (+7 more)

### Community 29 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (9): ending(), endings(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis(), wait_for() (+1 more)

### Community 30 - "exchange.rs"
Cohesion: 0.10
Nodes (32): candidate(), Chosen, describe(), Entry, entry_of(), export(), export_mobaxterm(), export_page() (+24 more)

### Community 31 - "FtpTab"
Cohesion: 0.08
Nodes (13): Ftp, debug_output_hides_the_text(), Secret, wipe(), account(), FtpTab, live(), place() (+5 more)

### Community 32 - "TabStrip"
Cohesion: 0.10
Nodes (11): HomeHandler, HomeTab, mark_active(), MenuHandler, MIDDLE_CLICK, reveal_active(), tabs_take_the_keyboard_and_change_places(), TabStrip (+3 more)

### Community 33 - "TunnelList"
Cohesion: 0.09
Nodes (10): forget_jumps(), jumps(), learn_jumps(), notes(), problem(), title(), version(), Row (+2 more)

### Community 34 - "ffi.rs"
Cohesion: 0.07
Nodes (42): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+34 more)

### Community 35 - "ssh_config.rs"
Cohesion: 0.09
Nodes (33): expand(), host_patterns_know_no_sets(), matches(), wildcards(), admits(), aliases(), basic_file(), fixture() (+25 more)

### Community 36 - "Channel"
Cohesion: 0.11
Nodes (18): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+10 more)

### Community 37 - "Status"
Cohesion: 0.04
Nodes (45): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+37 more)

### Community 38 - "Error"
Cohesion: 0.09
Nodes (16): Client, Ftp, Local, Sftp, Error, Closed, Denied, Local (+8 more)

### Community 39 - "sftp_browser.rs"
Cohesion: 0.13
Nodes (26): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), clear_drag_cache(), drag_base(), drag_folder(), DRAG_KEPT, empty_folders_say_so() (+18 more)

### Community 40 - "transfers.rs"
Cohesion: 0.10
Nodes (35): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below(), existing_files_are_only_replaced_when_the_user_says_so() (+27 more)

### Community 41 - "ExportDialog"
Cohesion: 0.08
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 42 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events(), lotse_rdp_clip_offer() (+21 more)

### Community 43 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 44 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 45 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (14): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+6 more)

### Community 46 - "windows/keyring.rs"
Cohesion: 0.11
Nodes (21): Account, Passwords, Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store(), PASSWORD_MAX (+13 more)

### Community 47 - "rdp/remote.rs"
Cohesion: 0.13
Nodes (23): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+15 more)

### Community 48 - "linux/rdp.rs"
Cohesion: 0.09
Nodes (15): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+7 more)

### Community 49 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.07
Nodes (32): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issues 32 to 37 (2026-12-10), Issues 44 to 49 (2026-12-14), Milestone 5: design round (branch m5-design, from m4-complete) (+24 more)

### Community 50 - "opened.rs"
Cohesion: 0.10
Nodes (17): ask_how_to_open(), base(), clear_left(), FOLDERS, Later, make_private(), may_run(), on_windows_only_documents_open_without_asking() (+9 more)

### Community 51 - "windows/terminal.rs"
Cohesion: 0.07
Nodes (16): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+8 more)

### Community 52 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 53 - "document.rs"
Cohesion: 0.11
Nodes (23): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+15 more)

### Community 54 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 55 - "ssh_config_edit.rs"
Cohesion: 0.16
Nodes (32): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+24 more)

### Community 56 - "prelude"
Cohesion: 0.09
Nodes (18): describe(), CHANGES, VERSIONS, HIDE_ICON, SHOW_ICON, collect_buttons(), MAX, add_beside() (+10 more)

### Community 57 - "Inner"
Cohesion: 0.10
Nodes (9): add_keys(), add_mouse(), BytesFn, call(), Callbacks, Inner, Pending, Size (+1 more)

### Community 58 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 59 - "profile.rs"
Cohesion: 0.12
Nodes (21): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+13 more)

### Community 60 - "sidebar.rs"
Cohesion: 0.09
Nodes (18): also_named(), bind_row(), chosen_symbol(), FOCUS_AND_SELECT, host_icon(), host_kind(), KEYBOARD_TO_TREE, LAYOUT_FRAMES (+10 more)

### Community 61 - "new_session.rs"
Cohesion: 0.06
Nodes (18): ADVANCED, BOOKMARK, CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE, HOST_LINE, NETWORK, OnSaved (+10 more)

### Community 62 - "super"
Cohesion: 0.08
Nodes (13): listens(), PROBE_TIME, TIME, is_ignored(), PATIENCE, watch_end_signals(), FLUSH, has_line_break() (+5 more)

### Community 63 - "output.rs"
Cohesion: 0.17
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 64 - "core/src/ftp.rs"
Cohesion: 0.11
Nodes (27): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+19 more)

### Community 65 - "src/remote.rs"
Cohesion: 0.10
Nodes (31): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+23 more)

### Community 66 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 67 - "windows/shm.rs"
Cohesion: 0.10
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 68 - "tree_actions.rs"
Cohesion: 0.15
Nodes (24): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+16 more)

### Community 69 - "SessionList"
Cohesion: 0.10
Nodes (4): OpenHosts, SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 70 - "TransferPanel"
Cohesion: 0.09
Nodes (4): collect_texts(), speed_text(), TransferPanel, empty_line()

### Community 71 - "Changelog"
Cohesion: 0.06
Nodes (32): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, [1.5.2] - 2026-12-09, [1.6.0] - 2026-12-10 (+24 more)

### Community 72 - "clipboard.rs"
Cohesion: 0.10
Nodes (13): Pending, PendingImage, PNG, RemoteContent, .NAME, Request, Source, Source<T> (+5 more)

### Community 73 - "worker.rs"
Cohesion: 0.12
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 74 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 75 - "NewSession"
Cohesion: 0.13
Nodes (6): Found, config_problem(), fill(), include_question(), NewSession, Serial

### Community 76 - "Terminal"
Cohesion: 0.08
Nodes (7): Directory, Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 77 - "dib.rs"
Cohesion: 0.11
Nodes (26): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+18 more)

### Community 78 - "Host"
Cohesion: 0.13
Nodes (13): Clicked, Folder, Host, Hosts, Nothing, clicked_of(), Inside, names_to() (+5 more)

### Community 79 - "transfer_panel.rs"
Cohesion: 0.11
Nodes (13): Speed, speed_is_measured_over_the_last_seconds(), .SPAN, Active, ActiveRow, Finished, Inner, request_name() (+5 more)

### Community 81 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 83 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 84 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 85 - "Control"
Cohesion: 0.14
Nodes (11): Reply, Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control (+3 more)

### Community 86 - "linux/line.rs"
Cohesion: 0.14
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 87 - "run"
Cohesion: 0.19
Nodes (6): run(), delete_question(), is_parent(), Link, too_many(), WeakBrowser

### Community 89 - "rdp_of"
Cohesion: 0.13
Nodes (18): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), forget_password() (+10 more)

### Community 90 - "Inner"
Cohesion: 0.12
Nodes (8): change_ways(), folder_menu(), host_menu(), hosts_menu(), Inner, is_heading(), LoadedHandler, RequestHandler

### Community 91 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), press_key() (+10 more)

### Community 92 - "Session"
Cohesion: 0.13
Nodes (8): Ending, Crashed, Exited, Kind, Image, Text, program(), Session

### Community 93 - "src/askpass.rs"
Cohesion: 0.10
Nodes (17): BINDING, exchange(), helper_main(), left_by(), login_of(), only_what_ended_runs_left_is_taken_away(), open_pipe(), parent_host() (+9 more)

### Community 94 - "known.rs"
Cohesion: 0.18
Nodes (23): Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER (+15 more)

### Community 95 - "ToWorker"
Cohesion: 0.08
Nodes (26): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+18 more)

### Community 96 - "Field"
Cohesion: 0.08
Nodes (25): apply(), Change, Forwards, Set, changes(), probe(), still_possible(), value_of() (+17 more)

### Community 98 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 99 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 100 - "src/ssh.rs"
Cohesion: 0.17
Nodes (20): a_login_of_its_own_forwards_by_itself(), argv_without_control_socket(), check_command(), command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), files_log_in_by_themselves_with_the_command_of_the_tab(), forward_spec(), gateway_command() (+12 more)

### Community 101 - "Run"
Cohesion: 0.21
Nodes (8): File, create_part(), Part, Run, Stop, Cancelled, Failed, with_name_left()

### Community 102 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 103 - "ImportDialog"
Cohesion: 0.12
Nodes (3): ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced(), kinds_taken_names_and_a_report_that_can_be_copied()

### Community 104 - "io.rs"
Cohesion: 0.12
Nodes (15): set_translator(), Translator, TRANSLATOR, a_failing_command_tells_what_it_said(), answer(), commands_succeed_fail_or_run_out_of_time(), enter(), Failure (+7 more)

### Community 105 - "unix.rs"
Cohesion: 0.17
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 106 - "ToMain"
Cohesion: 0.08
Nodes (23): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+15 more)

### Community 107 - "Inner"
Cohesion: 0.09
Nodes (9): SortKey, Modified, Name, Size, FileActivated, FollowToggled, Inner, KEYS (+1 more)

### Community 108 - "tab.rs"
Cohesion: 0.11
Nodes (10): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), READ_TIMEOUT, RESIZE_DELAY (+2 more)

### Community 109 - "Client"
Cohesion: 0.11
Nodes (3): attributes(), Client, Handle

### Community 110 - "Home"
Cohesion: 0.13
Nodes (4): Home, tile(), kind_name(), empty_state()

### Community 111 - "rdp-worker-test.py"
Cohesion: 0.15
Nodes (5): short(), start(), facts(), main(), serve()

### Community 112 - "CliprdrClientContext"
Cohesion: 0.13
Nodes (12): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), on_channel_connected() (+4 more)

### Community 113 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 114 - "theme.rs"
Cohesion: 0.16
Nodes (20): watch_theme(), CSS, every_scheme_is_complete_and_readable(), fields_of_fixed_width_get_a_font_of_windows(), ICONS, install(), LIGHT, monospace_family() (+12 more)

### Community 115 - "OpenSsh"
Cohesion: 0.12
Nodes (11): a_login_that_goes_into_the_background_ignores_the_hangup(), Errors, File, Terminal, jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving(), proxy_command() (+3 more)

### Community 116 - "Event"
Cohesion: 0.14
Nodes (16): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+8 more)

### Community 117 - "client.rs"
Cohesion: 0.10
Nodes (13): a_large_directory_is_listed(), ANSWER_SECONDS, Inner, LOGIN_SECONDS, MAX_CHUNK, MAX_COMPLAINT, MAX_ENTRIES, MAX_NAME (+5 more)

### Community 118 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 119 - "Paths"
Cohesion: 0.15
Nodes (5): Paths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 120 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 121 - "Link"
Cohesion: 0.13
Nodes (4): Busy, Link, Login, again()

### Community 122 - "transfer.rs"
Cohesion: 0.22
Nodes (15): block_on(), a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), pattern(), Pending, read() (+7 more)

### Community 123 - "Fake"
Cohesion: 0.24
Nodes (9): a_flood_does_not_starve_the_main_loop(), clipboard_requests_go_out_one_at_a_time(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit() (+1 more)

### Community 124 - "Event"
Cohesion: 0.12
Nodes (14): Event, Ask, AskDirect, LeftBehind, Progress, Finish, listed(), RemotePart (+6 more)

### Community 125 - "terminal_log.rs"
Cohesion: 0.16
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 126 - "ipc.rs"
Cohesion: 0.19
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 127 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 128 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 129 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 130 - ".take"
Cohesion: 0.14
Nodes (5): command_line_connects_by_name(), Counterpart, LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat()

### Community 131 - "windows/ssh.rs"
Cohesion: 0.17
Nodes (9): Resolved, a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name() (+1 more)

### Community 132 - "server_load.rs"
Cohesion: 0.16
Nodes (16): decode(), plain_absolute_paths_are_accepted(), COMMAND, FIRST, Load, load(), MAX_ANSWER, parse() (+8 more)

### Community 133 - "Configuration files"
Cohesion: 0.10
Nodes (20): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/tunnels.toml (+12 more)

### Community 134 - ".request"
Cohesion: 0.17
Nodes (19): Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders, DeleteHosts (+11 more)

### Community 135 - "local.rs"
Cohesion: 0.21
Nodes (7): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, mode(), path_of()

### Community 136 - "Icon"
Cohesion: 0.16
Nodes (11): Extras, Icon, .ALL, Container, Database, Linux, Network, Star (+3 more)

### Community 137 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 138 - "Architecture"
Cohesion: 0.11
Nodes (18): Architecture, Clipboard, Configuration files, Crates, End of a worker, Messages, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`) (+10 more)

### Community 139 - "linux/shm.rs"
Cohesion: 0.22
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 140 - "TerminalSettings"
Cohesion: 0.15
Nodes (3): color_names(), font_dialog(), TerminalSettings

### Community 141 - "Note"
Cohesion: 0.12
Nodes (15): a_hidden_name_stays_within_255_bytes(), Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, part_name() (+7 more)

### Community 142 - ".drag_content"
Cohesion: 0.16
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 143 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 144 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 145 - "dialogs.rs"
Cohesion: 0.17
Nodes (13): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+5 more)

### Community 146 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 147 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 148 - ".build"
Cohesion: 0.20
Nodes (9): beside(), block(), chooser(), note(), noted(), switch(), tile(), tile_texts() (+1 more)

### Community 149 - "palette.rs"
Cohesion: 0.25
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 150 - "files/mod.rs"
Cohesion: 0.18
Nodes (10): write(), write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), no_follow() (+2 more)

### Community 151 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 152 - "proto.rs"
Cohesion: 0.15
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 153 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 154 - "Opt"
Cohesion: 0.12
Nodes (14): Opt, Agent, .ALL, Command, Compression, Forwards, Host, Jump (+6 more)

### Community 155 - "build-site.py"
Cohesion: 0.25
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 156 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 157 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 158 - "session.rs"
Cohesion: 0.15
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 159 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 160 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 162 - "Target"
Cohesion: 0.16
Nodes (8): command_with_config(), plain(), Target, target(), TargetError, Empty, Invalid, valid_targets()

### Community 163 - "Found"
Cohesion: 0.25
Nodes (12): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, Plan (+4 more)

### Community 165 - ".refresh"
Cohesion: 0.19
Nodes (6): folder_names(), folder_paths(), Row, Heading, Node, store()

### Community 166 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 167 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 168 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 169 - "path"
Cohesion: 0.27
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 170 - "import_dialog.rs"
Cohesion: 0.19
Nodes (8): KINDS, MAX_FILE, remarks(), report_text(), summary(), tab_kind(), WAYS, ONLY_IN_LOTSE

### Community 171 - ".send"
Cohesion: 0.22
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 172 - "write"
Cohesion: 0.19
Nodes (14): is_replaceable(), open_without_blocking(), backup_path(), copied(), copied_already(), is_backup_of(), prune(), without_a_copy_nothing_is_written_in_any_order() (+6 more)

### Community 173 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 174 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 175 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 176 - "logins"
Cohesion: 0.19
Nodes (9): close(), Login, LOGINS, logins(), mark(), Purpose, Files, Tunnels (+1 more)

### Community 177 - "telnet"
Cohesion: 0.22
Nodes (9): Line, main(), other_arguments_are_not_for_this(), pump_input(), say(), serial(), show(), telnet() (+1 more)

### Community 178 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 179 - ".download"
Cohesion: 0.22
Nodes (4): a_file_with_a_wrong_size_is_read_to_its_end(), connect(), files_of_a_real_server(), the_process_ends_with_the_client()

### Community 180 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 181 - "page.rs"
Cohesion: 0.27
Nodes (12): unescape_html(), Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item() (+4 more)

### Community 182 - "connection_notice"
Cohesion: 0.21
Nodes (10): argv_with_control_socket(), printable(), connection_notice(), Endpoint, frame(), jumps_from_settings(), one_line(), the_connection_notice_is_framed_and_printable() (+2 more)

### Community 183 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 184 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 186 - "Rail"
Cohesion: 0.17
Nodes (6): Rail, tab(), tools(), tools_list(), build_sidebar(), Sidebar

### Community 187 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 188 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 190 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 191 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 192 - "README.md"
Cohesion: 0.21
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 195 - "Widget"
Cohesion: 0.20
Nodes (9): buttons_below(), buttons_without_text(), capture_widget(), carries_action(), find_below(), find_widget(), sample_names(), sampled() (+1 more)

### Community 196 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 197 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 198 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 200 - "The window"
Cohesion: 0.18
Nodes (11): First steps, Opening a session from the command line, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse, Tabs (+3 more)

### Community 201 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 202 - "import.md"
Cohesion: 0.18
Nodes (9): Import and export, Import from MobaXterm, A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels (+1 more)

### Community 203 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 204 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 205 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 206 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 207 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 208 - "Fake"
Cohesion: 0.24
Nodes (3): Fake, ReadAt, WriteAt

### Community 209 - "Kind"
Cohesion: 0.20
Nodes (11): Kind, Ftp, Ftps, kind_icon(), kind_image(), Local, Rdp, Sftp (+3 more)

### Community 210 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 211 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 213 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 215 - ".new"
Cohesion: 0.36
Nodes (6): console_modes(), input_mode(), mode_of(), output_mode(), Own, take_console()

### Community 216 - "secret.rs"
Cohesion: 0.36
Nodes (3): bind_textdomain_codeset(), bind_translations(), bindtextdomain()

### Community 217 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 218 - "windows/i18n.rs"
Cohesion: 0.44
Nodes (5): bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 220 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 222 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 223 - ".file"
Cohesion: 0.32
Nodes (5): Earlier, list_matches(), Place, Scope, Walk

### Community 224 - "bind_row"
Cohesion: 0.29
Nodes (5): bind_row(), now(), row_texts(), rows_show_sizes_of_files_and_dates_by_their_age(), setup_row()

### Community 225 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 226 - "serve_on"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), files_askpass()

### Community 227 - "github-release.py"
Cohesion: 0.36
Nodes (3): call(), main(), Stop

### Community 228 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 229 - "arguments"
Cohesion: 0.33
Nodes (5): Arg, Number, Text, arguments(), escaped()

### Community 230 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 231 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 232 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 233 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 235 - "first_answer"
Cohesion: 0.38
Nodes (5): Answer, Cancelled, Given, Late, first_answer()

### Community 236 - "viewers.rs"
Cohesion: 0.47
Nodes (3): open_as_text(), show_in_folder(), system_program()

### Community 237 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 238 - "The file browser"
Cohesion: 0.33
Nodes (6): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, The files of an RDP tab, Upload and download

### Community 239 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 240 - "Lotse"
Cohesion: 0.33
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 241 - "Roadmap"
Cohesion: 0.33
Nodes (6): Later, Next: 1.8, a preferences window, Not planned, Platforms and distribution, Roadmap, Still to be checked

### Community 242 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 243 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 245 - "Answer"
Cohesion: 0.33
Nodes (6): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll

### Community 246 - "drawn_in_colors"
Cohesion: 0.40
Nodes (4): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors()

### Community 247 - "Escape"
Cohesion: 0.40
Nodes (5): Escape, None, Sequence, Single, Started

### Community 248 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 249 - "[1.5.0] - 2026-12-08"
Cohesion: 0.50
Nodes (4): [1.5.0] - 2026-12-08, Added, Changed, Fixed

### Community 250 - "[1.8.0] - 2026-12-14"
Cohesion: 0.50
Nodes (4): [1.8.0] - 2026-12-14, Added, Changed, Fixed

### Community 252 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 253 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 254 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 256 - "Source"
Cohesion: 0.50
Nodes (3): Source, Lotse, MobaXterm

### Community 261 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 262 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 268 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **313 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+308 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2095 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **44 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `manage.rs`, `window.rs`, `RdpTab`, `MainWindow`, `settings.rs`, `chain.rs`, `tunnels.rs`, `store.rs`, `carriers.rs`, `Session`, `sessions.rs`, `SftpBrowser`, `windows/line.rs`, `help.rs`, `NewSessionDialog`, `plain.rs`, `mobaxterm.rs`, `NewSession`, `.new`, `import.rs`, `TunnelEditor`, `src/helpers.rs`, `forwards.rs`, `src/ftp.rs`, `FilesView`, `exchange.rs`, `FtpTab`, `TabStrip`, `TunnelList`, `ssh_config.rs`, `Error`, `sftp_browser.rs`, `transfers.rs`, `ExportDialog`, `linux/ssh.rs`, `opened.rs`, `windows/terminal.rs`, `document.rs`, `ssh_config_edit.rs`, `prelude`, `sidebar.rs`, `new_session.rs`, `super`, `output.rs`, `tree_actions.rs`, `SessionList`, `TransferPanel`, `NewSession`, `transfer_panel.rs`, `TerminalView`, `Control`, `linux/line.rs`, `run`, `Split`, `Inner`, `linux/terminal.rs`, `src/askpass.rs`, `StationList`, `.done`, `src/ssh.rs`, `Run`, `Inner`, `tab.rs`, `Home`, `client.rs`, `core/src/askpass.rs`, `Link`, `windows/ssh.rs`, `server_load.rs`, `local.rs`, `TerminalSettings`, `Note`, `dialogs.rs`, `.build`, `.ask_convert`, `.refresh`, `import_dialog.rs`, `telnet`, `remote_ops.rs`, `page.rs`, `Rail`, `.take`, `Shown`, `bind_row`, `.new`, `row_of`, `Source`?**
  _High betweenness centrality (0.235) - this node is a cross-community bridge._
- **Are the 265 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 265 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _313 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0746928746928747 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `README.md`, `worker.rs`, `tab.rs`, `rdp/remote.rs`, `Event`, `vnc.rs`, `Fake`?**
  _High betweenness centrality (0.064) - this node is a cross-community bridge._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05832467982000692 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `StationList`, `TunnelList`, `gettext`, `.ask_convert`, `tree_actions.rs`, `window.rs`, `MainWindow`, `NewSession`, `.build`, `Form`, `forwards.rs`, `new_session.rs`?**
  _High betweenness centrality (0.028) - this node is a cross-community bridge._
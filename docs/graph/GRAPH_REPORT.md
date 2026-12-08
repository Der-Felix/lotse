# Graph Report - lotse  (2026-12-08)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.5.0.

## Corpus Check
- 197 files · ~443,481 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 32 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6428 nodes · 16007 edges · 286 communities (241 shown, 45 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1001 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- manage.rs
- window.rs
- carriers.rs
- icons.rs
- tunnels.rs
- MainWindow
- ImportDialog
- NewSessionDialog
- gettext
- sessions.rs
- store.rs
- client.rs
- TransferPanel
- mobaxterm.rs
- windows/line.rs
- settle
- Inner
- TunnelEditor
- vnc.rs
- TabStrip
- sftp_browser.rs
- windows/rdp.rs
- forwards.rs
- exchange.rs
- import.rs
- Channel
- plain.rs
- SftpBrowser
- TunnelList
- ffi.rs
- windows/terminal.rs
- Error
- ExportDialog
- ssh_config.rs
- shim.c
- scancodes.rs
- the_sidebar_changes_the_server_only_when_asked
- transfers.rs
- linux/ssh.rs
- src/ftp.rs
- rdp/remote.rs
- Status
- .new
- rdp-test-server.c
- src/ssh.rs
- ssh_file.rs
- clipboard.rs
- src/remote.rs
- vnc.c
- watch.rs
- new_session.rs
- linux/terminal.rs
- opened.rs
- prelude
- document.rs
- profile.rs
- telnet.rs
- RdpTab
- ssh_config_edit.rs
- core/src/ftp.rs
- output.rs
- masters.rs
- windows/shm.rs
- rdp_of
- Home
- transfer.rs
- known.rs
- NewSession
- linux/line.rs
- Inner
- worker.rs
- linux/rdp.rs
- FtpTab
- src/askpass.rs
- TerminalView
- chain.rs
- terminal_interface
- telnet
- Terminal
- sidebar.rs
- StationList
- help.rs
- NewSession
- SessionList
- platform/mod.rs
- check-pool.py
- Run
- run
- Session
- .done
- RemoteView
- .request
- Changelog
- ToWorker
- Clicked
- surface.rs
- rdp-worker-test.py
- windows/keyring.rs
- ToMain
- find
- Opt
- src/helpers.rs
- tree_actions.rs
- Chooser
- Event
- io.rs
- env
- session.rs
- core/src/askpass.rs
- unix.rs
- settings.rs
- FilesView
- Canvas
- Link
- OpenSsh
- Event
- terminal_log.rs
- ipc.rs
- testdir.rs
- super
- Paths
- tab.rs
- linux/shm.rs
- linux
- Fake
- telnet_and_serial_tabs_talk_to_socat
- gateway.rs
- Serial
- .build
- local.rs
- Split
- windows/ssh.rs
- Icon
- dib.rs
- Configuration files
- TerminalSettings
- Inner
- CliprdrClientContext
- files/mod.rs
- windows.rs
- Secret
- Found
- Launcher
- Porting Lotse to macOS and Windows
- check-pool-test.py
- build.rs
- none.rs
- core/src/helpers.rs
- proto.rs
- ClipMode
- dialogs.rs
- Field
- vendor-finish.py
- theme.rs
- Form
- run
- folds.rs
- palette.rs
- .decode
- server_load.rs
- Milestone 5: design round (branch m5-design, from m4-complete)
- gio
- build-site.py
- .send
- respond
- glib
- Added
- pathbuf
- TerminalColors
- index.md
- Toolbar
- .open
- .start
- Note
- Gateway
- KeyKind
- Lotse UI design
- .github/workflows/ci.yml
- remote_ops.rs
- UINT
- Conn
- Command
- Control
- pixels.rs
- stdio
- Suggestions
- SystemPaths
- Decisions (nightly-m1)
- Releasing Lotse
- Session types
- check_dialog
- gdk
- logins
- button
- check_port
- Turned
- icon-sheet.py
- Lotse
- extras.rs
- Architecture
- Packaging and delivery
- The window
- Guides
- windows
- Shown
- ui-test.sh
- linux/keyring.rs
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Verifier
- platform/rdp.rs
- Writer
- path
- 11. Planned crate structure
- README.md
- gateway_link.rs
- Handle
- .spawn
- ftp_tab.rs
- with
- windows/i18n.rs
- github-release.py
- ping
- clipboard_requests_go_out_one_at_a_time
- Milestone 1
- Button
- .file
- RDP: channel between main process and worker
- Troubleshooting
- entry_icon
- arguments
- Lotse and MobaXterm
- Security
- RDP
- Tunnels
- duration
- steps
- Fault
- Contributing
- Installation
- linux
- drawn_in_colors
- release.sh
- run
- core/src/i18n.rs
- Scheme
- Toolbar
- The file browser
- MultiExec
- [1.5.0] - 2026-12-08
- Request
- on
- apt-repo.sh
- rdp-server.sh
- open
- Fault
- Policy
- Lotse
- Known limits
- main
- check-public.sh
- code-map.sh
- windows-bundle.ps1
- Checklist for you: GNOME and KDE Plasma
- shortcuts.md
- lotse
- update-po.sh
- apply-identity.sh
- screenshots.sh
- smoke-test.sh
- vendor.sh
- Correction round 1.2.1 (branch m6-layout)
- lotse-line

## God Nodes (most connected - your core abstractions)
1. `gettext()` - 309 edges
2. `MainWindow` - 159 edges
3. `NewSessionDialog` - 116 edges
4. `RdpTab` - 113 edges
5. `SftpBrowser` - 105 edges
6. `gettext()` - 86 edges
7. `Tunnel` - 61 edges
8. `paths()` - 57 edges
9. `NewSession` - 55 edges
10. `Terminal` - 51 edges

## Surprising Connections (you probably didn't know these)
- `The C shim (`csrc/shim.c`, `csrc/shim.h`)` --references--> `end_paint()`  [INFERRED]
  docs/ARCHITECTURE.md → csrc/shim.c
- `11.2 What stays shared` --references--> `channel_event()`  [INFERRED]
  docs/PORTING.md → csrc/shim.c
- `11.3 What `platform/macos` and `platform/windows` have to provide` --references--> `channel_event()`  [INFERRED]
  docs/PORTING.md → csrc/shim.c
- `Milestone 5: design round (branch m5-design, from m4-complete)` --references--> `check_tree()`  [INFERRED]
  DECISIONS.md → scripts/check-pool.py
- `Milestone 5: design round (branch m5-design, from m4-complete)` --references--> `start()`  [INFERRED]
  DECISIONS.md → scripts/rdp-worker-test.py

## Import Cycles
- 1-file cycle: `src/platform/mod.rs -> src/platform/mod.rs`
- 1-file cycle: `src/rdp/session.rs -> src/rdp/session.rs`
- 1-file cycle: `src/sidebar.rs -> src/sidebar.rs`
- 1-file cycle: `src/toolbar.rs -> src/toolbar.rs`
- 2-file cycle: `core/src/exchange.rs -> core/src/import.rs -> core/src/exchange.rs`
- 2-file cycle: `src/sftp/local.rs -> src/sftp/mod.rs -> src/sftp/local.rs`
- 2-file cycle: `core/src/ssh_file.rs -> core/src/store.rs -> core/src/ssh_file.rs`
- 3-file cycle: `core/src/exchange.rs -> core/src/import.rs -> src/export_dialog.rs -> core/src/exchange.rs`

## Communities (286 total, 45 thin omitted)

### Community 0 - "manage.rs"
Cohesion: 0.08
Nodes (86): gather(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out() (+78 more)

### Community 1 - "window.rs"
Cohesion: 0.06
Nodes (89): bad_symbols(), buttons_without_text(), capture(), capture_widget(), carries_action(), CHECK_INTERVAL, CHECK_TIME, close_tab() (+81 more)

### Community 2 - "carriers.rs"
Cohesion: 0.04
Nodes (54): environment(), serve_on(), serving(), alive(), askpass_program(), Carrier, CHECK_TIME, connect() (+46 more)

### Community 3 - "icons.rs"
Cohesion: 0.03
Nodes (79): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+71 more)

### Community 4 - "tunnels.rs"
Cohesion: 0.05
Nodes (62): tunnel_count(), a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone() (+54 more)

### Community 5 - "MainWindow"
Cohesion: 0.07
Nodes (9): Settings, build_sidebar(), duration_text(), load_wanted(), MainWindow, Session, SettingsChange, Sidebar (+1 more)

### Community 6 - "ImportDialog"
Cohesion: 0.06
Nodes (26): Candidate, Choice, Rename, Replace, Skip, Report, Way, AsInFile (+18 more)

### Community 7 - "NewSessionDialog"
Cohesion: 0.04
Nodes (4): choice(), entry(), NewSessionDialog, say_not_kept()

### Community 8 - "gettext"
Cohesion: 0.05
Nodes (26): DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), read(), main(), symbol_names() (+18 more)

### Community 9 - "sessions.rs"
Cohesion: 0.08
Nodes (50): Item, Table, Step, At, Key, walk(), bad_entries_are_reported(), contains() (+42 more)

### Community 10 - "store.rs"
Cohesion: 0.09
Nodes (54): gettext(), placement(), add_include(), backup_is_not_included_by_the_user(), changed_file_is_not_replaced(), create(), existing_configuration_is_backed_up_and_kept(), files_that_cannot_be_replaced_safely_are_left_alone() (+46 more)

### Community 11 - "client.rs"
Cohesion: 0.05
Nodes (21): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, attributes(), Client, connect(), files_of_a_real_server(), Handle (+13 more)

### Community 12 - "TransferPanel"
Cohesion: 0.06
Nodes (18): Active, ActiveRow, collect_texts(), Finished, Inner, request_name(), result_text(), results_name_what_was_left_out_and_why() (+10 more)

### Community 13 - "mobaxterm.rs"
Cohesion: 0.08
Nodes (57): field_name(), a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), by_name(), byte_of(), Call, decode() (+49 more)

### Community 14 - "windows/line.rs"
Cohesion: 0.04
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 15 - "settle"
Cohesion: 0.11
Nodes (53): a_click_beside_a_dialog_closes_it_unless_it_was_changed(), answer(), answer_question(), broken_rdp_profile_is_not_opened(), find_row(), ftp_log_in(), ftp_question(), ftp_tabs_with_keyring_warn_ask_and_show_files() (+45 more)

### Community 16 - "Inner"
Cohesion: 0.08
Nodes (11): add_keys(), add_mouse(), BytesFn, call(), Callbacks, create_terminal(), Inner, Pending (+3 more)

### Community 17 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 18 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 19 - "TabStrip"
Cohesion: 0.08
Nodes (21): HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_icon(), kind_image(), Local (+13 more)

### Community 20 - "sftp_browser.rs"
Cohesion: 0.05
Nodes (28): SortKey, Modified, Name, Size, bind_row(), clear_drag_cache(), delete_question(), drag_base() (+20 more)

### Community 21 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (7): ending(), endings(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, WaitHandle

### Community 22 - "forwards.rs"
Cohesion: 0.10
Nodes (39): Tunnel, release(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask(), Busy (+31 more)

### Community 23 - "exchange.rs"
Cohesion: 0.10
Nodes (30): candidate(), Chosen, describe(), Entry, export_mobaxterm(), export_page(), Exported, ExportedPage (+22 more)

### Community 24 - "import.rs"
Cohesion: 0.11
Nodes (30): entries(), export(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole(), apply(), conflicts() (+22 more)

### Community 25 - "Channel"
Cohesion: 0.10
Nodes (19): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+11 more)

### Community 26 - "plain.rs"
Cohesion: 0.07
Nodes (29): entry_of(), not_simple(), plain_kind(), addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong() (+21 more)

### Community 27 - "SftpBrowser"
Cohesion: 0.07
Nodes (3): CommandSource, SftpBrowser, without_a_shared_connection_it_says_so()

### Community 28 - "TunnelList"
Cohesion: 0.09
Nodes (10): forget_jumps(), jumps(), learn_jumps(), notes(), problem(), title(), version(), Row (+2 more)

### Community 29 - "ffi.rs"
Cohesion: 0.08
Nodes (40): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+32 more)

### Community 30 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (13): end_all(), Child, Listener, literal(), mouse_report(), Note, Ended, Event (+5 more)

### Community 31 - "Error"
Cohesion: 0.09
Nodes (17): Attributes, Client, Ftp, Local, Sftp, Error, Closed, Denied (+9 more)

### Community 32 - "ExportDialog"
Cohesion: 0.08
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 33 - "ssh_config.rs"
Cohesion: 0.10
Nodes (32): expand(), host_patterns_know_no_sets(), matches(), wildcards(), admits(), aliases(), basic_file(), fixture() (+24 more)

### Community 34 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), forget_password(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events() (+21 more)

### Community 35 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 36 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.12
Nodes (17): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+9 more)

### Community 37 - "transfers.rs"
Cohesion: 0.10
Nodes (33): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below(), existing_files_are_only_replaced_when_the_user_says_so() (+25 more)

### Community 38 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 39 - "src/ftp.rs"
Cohesion: 0.09
Nodes (25): ANONYMOUS_PASSWORD, fingerprint(), folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS (+17 more)

### Community 40 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 41 - "Status"
Cohesion: 0.05
Nodes (40): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+32 more)

### Community 42 - ".new"
Cohesion: 0.14
Nodes (23): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), control_names(), design_elements_work_together(), dialogs_explain_themselves(), hosts_and_quick_connect_start_ssh() (+15 more)

### Community 43 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (12): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+4 more)

### Community 44 - "src/ssh.rs"
Cohesion: 0.10
Nodes (30): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), printable(), connection_notice() (+22 more)

### Community 45 - "ssh_file.rs"
Cohesion: 0.10
Nodes (35): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+27 more)

### Community 46 - "clipboard.rs"
Cohesion: 0.09
Nodes (16): has_image(), has_text(), Pending, PendingImage, PNG, RemoteContent, .NAME, Request (+8 more)

### Community 47 - "src/remote.rs"
Cohesion: 0.09
Nodes (32): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_harmless(), is_hidden(), is_plain_name(), join() (+24 more)

### Community 48 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 49 - "watch.rs"
Cohesion: 0.08
Nodes (11): add(), Callback, calls_back_while_the_event_is_set(), check(), dispatch(), ends_with_break(), event(), EventSource (+3 more)

### Community 50 - "new_session.rs"
Cohesion: 0.06
Nodes (19): ADVANCED, BOOKMARK, CLIP_MODES, config_problem(), DATA_BITS, EXAMPLE_DEVICE, folder_text(), HOST_LINE (+11 more)

### Community 51 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (23): a_child_runs_until_it_has_ended(), background(), compose_text(), create_terminal(), end_group(), font(), goes_on(), MAX_WRAP (+15 more)

### Community 52 - "opened.rs"
Cohesion: 0.11
Nodes (15): base(), clear_left(), FOLDERS, Later, make_private(), may_run(), only_what_might_run_asks_for_the_program(), Opened (+7 more)

### Community 53 - "prelude"
Cohesion: 0.11
Nodes (21): FLUSH, has_line_break(), line_breaks_and_names(), numbered_name(), paste_lines(), proposed_name(), recordings_of_the_same_second_are_numbered(), add_beside() (+13 more)

### Community 54 - "document.rs"
Cohesion: 0.13
Nodes (20): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+12 more)

### Community 55 - "profile.rs"
Cohesion: 0.14
Nodes (22): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), load_all(), Loaded (+14 more)

### Community 56 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 58 - "ssh_config_edit.rs"
Cohesion: 0.09
Nodes (31): open_without_blocking(), BACKUP, backup_path(), COPIED, copied(), copied_already(), is_backup_of(), KEEP_BACKUPS (+23 more)

### Community 59 - "core/src/ftp.rs"
Cohesion: 0.12
Nodes (26): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+18 more)

### Community 60 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 61 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 62 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 63 - "rdp_of"
Cohesion: 0.11
Nodes (20): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), global_init() (+12 more)

### Community 64 - "Home"
Cohesion: 0.11
Nodes (9): Home, tile(), bind_row(), host_icon(), host_kind(), setup_row(), tab_kind(), kind_name() (+1 more)

### Community 65 - "transfer.rs"
Cohesion: 0.14
Nodes (16): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+8 more)

### Community 66 - "known.rs"
Cohesion: 0.15
Nodes (25): Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER (+17 more)

### Community 67 - "NewSession"
Cohesion: 0.11
Nodes (22): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+14 more)

### Community 68 - "linux/line.rs"
Cohesion: 0.12
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 69 - "Inner"
Cohesion: 0.07
Nodes (9): FileActivated, FollowToggled, Inner, permission_grid(), State, Target, Path, Reload (+1 more)

### Community 70 - "worker.rs"
Cohesion: 0.13
Nodes (9): Channel, Incoming, Empty, End, Message, main(), Pattern, run_test() (+1 more)

### Community 71 - "linux/rdp.rs"
Cohesion: 0.11
Nodes (13): Channel, ending(), endings(), enter_worker(), harden(), take_channel(), WaitHandle, waiting_ends_after_the_timeout() (+5 more)

### Community 72 - "FtpTab"
Cohesion: 0.15
Nodes (4): FtpTab, live(), place(), passwords()

### Community 73 - "src/askpass.rs"
Cohesion: 0.09
Nodes (19): BINDING, exchange(), helper_main(), left_by(), Login, login_of(), LOGINS, only_what_ended_runs_left_is_taken_away() (+11 more)

### Community 75 - "chain.rs"
Cohesion: 0.15
Nodes (25): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), first_wrong() (+17 more)

### Community 76 - "terminal_interface"
Cohesion: 0.16
Nodes (5): directory(), literal(), reap(), terminal_interface(), VteTerminal

### Community 77 - "telnet"
Cohesion: 0.11
Nodes (20): console_modes(), Escape, None, Sequence, Single, Started, input_mode(), Line (+12 more)

### Community 78 - "Terminal"
Cohesion: 0.08
Nodes (6): Directory, Source, Primary, Terminal, TitleChanged, Typed

### Community 79 - "sidebar.rs"
Cohesion: 0.08
Nodes (15): replace_through_a_temporary_file(), chosen_symbol(), Parts, parts(), Row, Heading, Node, Selected (+7 more)

### Community 81 - "help.rs"
Cohesion: 0.13
Nodes (26): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT, FTP, headings() (+18 more)

### Community 82 - "NewSession"
Cohesion: 0.14
Nodes (4): fill(), include_question(), NewSession, Serial

### Community 84 - "platform/mod.rs"
Cohesion: 0.09
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 85 - "check-pool.py"
Cohesion: 0.13
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 86 - "Run"
Cohesion: 0.19
Nodes (10): File, create_part(), local_folder(), Part, Run, shown(), Stop, Cancelled (+2 more)

### Community 87 - "run"
Cohesion: 0.20
Nodes (4): run(), is_parent(), Link, WeakBrowser

### Community 89 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 90 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 91 - ".request"
Cohesion: 0.14
Nodes (19): also_named(), Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteHosts (+11 more)

### Community 92 - "Changelog"
Cohesion: 0.08
Nodes (24): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.0] - 2026-12-04, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, Added (+16 more)

### Community 93 - "ToWorker"
Cohesion: 0.08
Nodes (25): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+17 more)

### Community 94 - "Clicked"
Cohesion: 0.16
Nodes (12): change_ways(), Clicked, Folder, Host, Hosts, Nothing, clicked_of(), folder_menu() (+4 more)

### Community 95 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 96 - "rdp-worker-test.py"
Cohesion: 0.14
Nodes (6): short(), start(), wait(), facts(), main(), serve()

### Community 97 - "windows/keyring.rs"
Cohesion: 0.16
Nodes (12): Account, account(), credentials_are_stored_and_found(), escape(), Keyring, kind(), lookup(), names_are_unambiguous() (+4 more)

### Community 98 - "ToMain"
Cohesion: 0.08
Nodes (23): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+15 more)

### Community 99 - "find"
Cohesion: 0.23
Nodes (22): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+14 more)

### Community 100 - "Opt"
Cohesion: 0.10
Nodes (21): apply(), Change, Forwards, Set, changes(), Opt, Agent, .ALL (+13 more)

### Community 101 - "src/helpers.rs"
Cohesion: 0.13
Nodes (16): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), KEYGEN_TIME, KeyRequest, keys_are_linked_into_place_and_never_replace_a_file() (+8 more)

### Community 102 - "tree_actions.rs"
Cohesion: 0.22
Nodes (16): Found, config_question(), lines_view(), numbered(), shown_path(), stamp(), ask(), ask_user() (+8 more)

### Community 104 - "Event"
Cohesion: 0.11
Nodes (16): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll, Event, Ask (+8 more)

### Community 105 - "io.rs"
Cohesion: 0.15
Nodes (16): a_failing_command_tells_what_it_said(), answer(), apart(), block_on(), commands_succeed_fail_or_run_out_of_time(), enter(), Failure, Said (+8 more)

### Community 106 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 107 - "session.rs"
Cohesion: 0.10
Nodes (16): Ending, Crashed, Exited, a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE (+8 more)

### Community 108 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 109 - "unix.rs"
Cohesion: 0.19
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 110 - "settings.rs"
Cohesion: 0.23
Nodes (20): CONNECTION_NOTICE, EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), file(), HEADER, load(), MAX_DIVIDER, MAX_FONT (+12 more)

### Community 111 - "FilesView"
Cohesion: 0.18
Nodes (3): arrow(), FilesView, two_columns_move_files_both_ways()

### Community 112 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 113 - "Link"
Cohesion: 0.13
Nodes (4): Busy, Link, Login, again()

### Community 114 - "OpenSsh"
Cohesion: 0.13
Nodes (10): a_login_that_goes_into_the_background_ignores_the_hangup(), Errors, File, Terminal, jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving(), proxy_command() (+2 more)

### Community 115 - "Event"
Cohesion: 0.14
Nodes (15): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+7 more)

### Community 116 - "terminal_log.rs"
Cohesion: 0.16
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 117 - "ipc.rs"
Cohesion: 0.19
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 118 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 119 - "super"
Cohesion: 0.11
Nodes (8): decode(), plain_absolute_paths_are_accepted(), HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list()

### Community 121 - "tab.rs"
Cohesion: 0.12
Nodes (9): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), passwords_belong_to_one_host(), READ_TIMEOUT (+1 more)

### Community 122 - "linux/shm.rs"
Cohesion: 0.19
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 123 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 124 - "Fake"
Cohesion: 0.25
Nodes (8): a_flood_does_not_starve_the_main_loop(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit(), violations_end_the_worker()

### Community 125 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.13
Nodes (5): Counterpart, LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat(), Xvnc

### Community 126 - "gateway.rs"
Cohesion: 0.13
Nodes (18): a_free_port_is_free_and_another_than_one_in_use(), Failure, Refused, Target, Unreachable, free_port(), gateways_cannot_reach_a_shell(), HOST (+10 more)

### Community 127 - "Serial"
Cohesion: 0.14
Nodes (11): Flow, .ALL, Hardware, None, Software, Parity, .ALL, Even (+3 more)

### Community 128 - ".build"
Cohesion: 0.17
Nodes (10): beside(), block(), chooser(), note(), noted(), switch(), tile(), tile_texts() (+2 more)

### Community 129 - "local.rs"
Cohesion: 0.21
Nodes (7): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, mode(), path_of()

### Community 131 - "windows/ssh.rs"
Cohesion: 0.17
Nodes (6): Resolved, connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), wait()

### Community 132 - "Icon"
Cohesion: 0.16
Nodes (11): Extras, Icon, .ALL, Container, Database, Linux, Network, Star (+3 more)

### Community 133 - "dib.rs"
Cohesion: 0.22
Nodes (18): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+10 more)

### Community 134 - "Configuration files"
Cohesion: 0.11
Nodes (19): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/tunnels.toml, Configuration files (+11 more)

### Community 136 - "TerminalSettings"
Cohesion: 0.15
Nodes (3): color_names(), font_dialog(), TerminalSettings

### Community 137 - "Inner"
Cohesion: 0.16
Nodes (5): folder_names(), folder_paths(), Inner, LoadedHandler, RequestHandler

### Community 138 - "CliprdrClientContext"
Cohesion: 0.18
Nodes (9): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), send_data() (+1 more)

### Community 139 - "files/mod.rs"
Cohesion: 0.18
Nodes (11): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), is_replaceable(), no_follow() (+3 more)

### Community 140 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 141 - "Secret"
Cohesion: 0.15
Nodes (5): Passwords, debug_output_hides_the_text(), Secret, wipe(), Keyring

### Community 142 - "Found"
Cohesion: 0.20
Nodes (13): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, lines_of() (+5 more)

### Community 143 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 144 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 145 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 146 - "build.rs"
Cohesion: 0.24
Nodes (15): command(), compile_icons(), fail(), flags(), HEADERS, ICONS, LINUX_PACKAGES, LINUX_SOURCES (+7 more)

### Community 147 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 148 - "core/src/helpers.rs"
Cohesion: 0.21
Nodes (15): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+7 more)

### Community 149 - "proto.rs"
Cohesion: 0.15
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 150 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 151 - "dialogs.rs"
Cohesion: 0.18
Nodes (12): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+4 more)

### Community 152 - "Field"
Cohesion: 0.12
Nodes (17): Field, Command, Comment, Device, Domain, Folder, Gateway, Host (+9 more)

### Community 153 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 154 - "theme.rs"
Cohesion: 0.18
Nodes (14): watch_theme(), apply_scheme(), CSS, every_scheme_is_complete_and_readable(), ICONS, install(), LIGHT, Scheme16 (+6 more)

### Community 155 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 156 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 157 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 158 - "palette.rs"
Cohesion: 0.27
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 160 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 161 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.19
Nodes (9): GitHub issues 7 to 15 (2026-12-08), Milestone 5: design round (branch m5-design, from m4-complete), Release preparation of 1.4.0 (2026-12-04), Windows port, stage 1 (2026-12-08, branch windows-port, without the user), Windows port, stage 2: the terminal (2026-12-08, without the user), Windows port, stage 3: files and questions (2026-12-08, without the user), Windows port, stage 4: RDP and VNC, Windows port, stage 5: packaging (+1 more)

### Community 162 - "gio"
Cohesion: 0.22
Nodes (9): COMPACT, HELP_KEY, help_menu(), LARGE, menus(), settings_menu(), title_bar(), tools_menu() (+1 more)

### Community 163 - "build-site.py"
Cohesion: 0.26
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 165 - "respond"
Cohesion: 0.22
Nodes (12): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, bind(), Listener, pipe_server(), read_request() (+4 more)

### Community 167 - "glib"
Cohesion: 0.16
Nodes (6): column(), DEFAULT_DIVIDER, DividerMoved, SETTLE, MAX, icon_label()

### Community 168 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 169 - "pathbuf"
Cohesion: 0.27
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 170 - "TerminalColors"
Cohesion: 0.14
Nodes (9): TerminalColors, .ALL, Dark, Light, SolarizedDark, SolarizedLight, WindowButtons, All (+1 more)

### Community 172 - "Toolbar"
Cohesion: 0.14
Nodes (3): Item, outer_size(), Toolbar

### Community 173 - ".open"
Cohesion: 0.22
Nodes (7): connect_tcp(), ConnectError, Certificate, Login, Other, Params, Tls

### Community 174 - ".start"
Cohesion: 0.16
Nodes (8): Answer, Cancelled, Given, Late, first_answer(), the_process_ends_with_the_client(), Start, children()

### Community 175 - "Note"
Cohesion: 0.16
Nodes (11): a_hidden_name_stays_within_255_bytes(), Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, part_name() (+3 more)

### Community 177 - "KeyKind"
Cohesion: 0.16
Nodes (12): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+4 more)

### Community 178 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 179 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 180 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 181 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 182 - "Conn"
Cohesion: 0.23
Nodes (3): Conn, Plain, Tls

### Community 183 - "Command"
Cohesion: 0.19
Nodes (5): Command, plain(), Target, local_shell(), local_shell()

### Community 184 - "Control"
Cohesion: 0.28
Nodes (4): Reply, Control, io_error(), missing()

### Community 185 - "pixels.rs"
Cohesion: 0.17
Nodes (8): layouts(), windows_layout(), byte_size(), MAX_BLOB, MAX_DIB, MAX_IMAGE, PIXEL, WORKER_ARG

### Community 186 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 188 - "SystemPaths"
Cohesion: 0.32
Nodes (4): folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 189 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 190 - "Releasing Lotse"
Cohesion: 0.17
Nodes (11): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+3 more)

### Community 191 - "Session types"
Cohesion: 0.17
Nodes (12): Editing hosts of ~/.ssh/config, FTP and FTPS, Session types, SFTP tabs, Shared connections, SSH sessions, Telnet and serial lines, The "New session" dialog (+4 more)

### Community 192 - "check_dialog"
Cohesion: 0.26
Nodes (4): check_dialog(), KeyDialog, kind_names(), show_public_key()

### Community 193 - "gdk"
Cohesion: 0.29
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 194 - "logins"
Cohesion: 0.21
Nodes (7): close(), logins(), mark(), Purpose, Files, Tunnels, Registered

### Community 195 - "button"
Cohesion: 0.20
Nodes (6): button(), button_in(), info(), intro(), link(), topic_in()

### Community 196 - "check_port"
Cohesion: 0.21
Nodes (12): Check, Ping, check_port(), first_line(), ping_text(), Port, Failed, Open (+4 more)

### Community 198 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 199 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 200 - "extras.rs"
Cohesion: 0.18
Nodes (9): COMMENT, ICON, MAX_COMMENT, MAX_MOBAXTERM_ICON, MAX_PATH, MOBAXTERM_ICON, RECORD_TO, TERMINAL_COLORS (+1 more)

### Community 201 - "Architecture"
Cohesion: 0.18
Nodes (11): Architecture, Configuration files, Crates, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`), Pitfalls and where the code handles them, Processes, Security boundaries (+3 more)

### Community 202 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 203 - "The window"
Cohesion: 0.18
Nodes (11): First steps, Opening a session from the command line, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse, Tabs (+3 more)

### Community 204 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 205 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 206 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 207 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 208 - "linux/keyring.rs"
Cohesion: 0.42
Nodes (8): keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store(), PASSWORD_MAX, service(), store(), strings()

### Community 209 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 210 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 212 - "platform/rdp.rs"
Cohesion: 0.22
Nodes (4): EnterError, NoChannel, Unprotected, Received

### Community 214 - "path"
Cohesion: 0.31
Nodes (3): bind_textdomain_codeset(), bind_translations(), bindtextdomain()

### Community 215 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 216 - "README.md"
Cohesion: 0.20
Nodes (5): Bugs and contributing, Features, Install, License, Lotse

### Community 217 - "gateway_link.rs"
Cohesion: 0.24
Nodes (5): listens(), login_command(), own_login_command(), PROBE_TIME, TIME

### Community 220 - "ftp_tab.rs"
Cohesion: 0.22
Nodes (4): State, Connected, Connecting, Stopped

### Community 221 - "with"
Cohesion: 0.22
Nodes (9): with, if-no-files-found, install, msystem, name, path, path-type, persist-credentials (+1 more)

### Community 222 - "windows/i18n.rs"
Cohesion: 0.44
Nodes (5): bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 223 - "github-release.py"
Cohesion: 0.31
Nodes (3): call(), main(), Stop

### Community 224 - "ping"
Cohesion: 0.28
Nodes (6): output(), ping(), ports_open_and_closed_on_this_host(), resolve(), run(), sshd_ping_and_resolve_on_this_host()

### Community 225 - "clipboard_requests_go_out_one_at_a_time"
Cohesion: 0.31
Nodes (4): clipboard_requests_go_out_one_at_a_time(), Kind, Image, Text

### Community 227 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 228 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 229 - ".file"
Cohesion: 0.32
Nodes (5): Earlier, list_matches(), Place, Scope, Walk

### Community 230 - "RDP: channel between main process and worker"
Cohesion: 0.25
Nodes (8): Clipboard, End of a worker, Messages, Pixel buffers, Questions, RDP: channel between main process and worker, The release handshake, Transport

### Community 231 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 232 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 233 - "arguments"
Cohesion: 0.33
Nodes (5): Arg, Number, Text, arguments(), escaped()

### Community 234 - "Lotse and MobaXterm"
Cohesion: 0.29
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 235 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 236 - "RDP"
Cohesion: 0.29
Nodes (7): Certificates, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, The bar above the image

### Community 237 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 238 - "duration"
Cohesion: 0.33
Nodes (3): is_ignored(), PATIENCE, watch_end_signals()

### Community 239 - "steps"
Cohesion: 0.48
Nodes (7): steps, steps, name, run, shell, uses, steps

### Community 240 - "Fault"
Cohesion: 0.33
Nodes (6): Fault, HostKey, Onward, Refused, Unknown, Unreachable

### Community 241 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 242 - "Installation"
Cohesion: 0.33
Nodes (6): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported

### Community 243 - "linux"
Cohesion: 0.33
Nodes (6): image, linux, container, name, runs-on, timeout-minutes

### Community 244 - "drawn_in_colors"
Cohesion: 0.33
Nodes (5): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors(), pixel()

### Community 245 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 246 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 247 - "core/src/i18n.rs"
Cohesion: 0.70
Nodes (3): set_translator(), Translator, TRANSLATOR

### Community 248 - "Scheme"
Cohesion: 0.40
Nodes (4): Scheme, Dark, Light, System

### Community 249 - "Toolbar"
Cohesion: 0.40
Nodes (3): Toolbar, Compact, Large

### Community 250 - "The file browser"
Cohesion: 0.40
Nodes (5): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, Upload and download

### Community 251 - "MultiExec"
Cohesion: 0.40
Nodes (5): Limits, MultiExec, Pasting, Turning it off, Turning it on

### Community 252 - "[1.5.0] - 2026-12-08"
Cohesion: 0.50
Nodes (4): [1.5.0] - 2026-12-08, Added, Changed, Fixed

### Community 254 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 255 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 256 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 257 - "open"
Cohesion: 0.83
Nodes (3): launch(), not_opened(), open()

### Community 259 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 260 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 262 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 263 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 269 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **306 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+301 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1982 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **45 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `manage.rs`, `window.rs`, `carriers.rs`, `tunnels.rs`, `MainWindow`, `ImportDialog`, `NewSessionDialog`, `sessions.rs`, `store.rs`, `client.rs`, `TransferPanel`, `mobaxterm.rs`, `windows/line.rs`, `settle`, `TunnelEditor`, `TabStrip`, `sftp_browser.rs`, `forwards.rs`, `exchange.rs`, `import.rs`, `plain.rs`, `SftpBrowser`, `TunnelList`, `Error`, `ExportDialog`, `ssh_config.rs`, `transfers.rs`, `linux/ssh.rs`, `src/ftp.rs`, `.new`, `src/ssh.rs`, `ssh_file.rs`, `new_session.rs`, `linux/terminal.rs`, `opened.rs`, `prelude`, `document.rs`, `ssh_config_edit.rs`, `output.rs`, `Home`, `NewSession`, `linux/line.rs`, `Inner`, `FtpTab`, `src/askpass.rs`, `TerminalView`, `chain.rs`, `telnet`, `sidebar.rs`, `StationList`, `help.rs`, `NewSession`, `Run`, `run`, `.done`, `.request`, `Clicked`, `src/helpers.rs`, `tree_actions.rs`, `Chooser`, `core/src/askpass.rs`, `settings.rs`, `FilesView`, `Link`, `super`, `tab.rs`, `gateway.rs`, `.build`, `local.rs`, `Split`, `windows/ssh.rs`, `.connect_input`, `TerminalSettings`, `Inner`, `dialogs.rs`, `server_load.rs`, `gio`, `.send`, `.on_event`, `glib`, `.open`, `.start`, `Note`, `remote_ops.rs`, `check_dialog`, `button`, `check_port`, `Shown`, `gateway_link.rs`, `ftp_tab.rs`, `ping`, `.answer_clipboard`, `open`?**
  _High betweenness centrality (0.214) - this node is a cross-community bridge._
- **Are the 244 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 244 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _306 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07762803234501348 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `worker.rs`, `rdp/remote.rs`, `vnc.rs`, `Event`, `README.md`, `tab.rs`, `Fake`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06072720350276033 - nodes in this community are weakly interconnected._
- **Why does `SftpBrowser` connect `SftpBrowser` to `local.rs`, `window.rs`, `the_sidebar_changes_the_server_only_when_asked`, `Inner`, `MainWindow`, `glib`, `FtpTab`, `FilesView`, `sftp_browser.rs`, `run`, `ftp_tab.rs`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._
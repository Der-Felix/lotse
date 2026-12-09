# Graph Report - lotse  (2026-12-09)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.5.2.

## Corpus Check
- 197 files · ~460,379 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 32 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6552 nodes · 16366 edges · 279 communities (232 shown, 47 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1035 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- window.rs
- MainWindow
- tunnels.rs
- icons.rs
- ImportDialog
- SftpBrowser
- manage.rs
- settle
- client.rs
- chain.rs
- sessions.rs
- TransferPanel
- store.rs
- .update_status
- NewSessionDialog
- ssh_masters.rs
- windows/line.rs
- TunnelEditor
- plain.rs
- mobaxterm.rs
- Run
- glib
- vnc.rs
- windows/rdp.rs
- gettext
- forwards.rs
- TabStrip
- transfers.rs
- gettext
- windows/terminal.rs
- TunnelList
- ExportDialog
- sftp_browser.rs
- Error
- ffi.rs
- Channel
- ssh_config.rs
- .new
- help.rs
- shim.c
- scancodes.rs
- Status
- ssh_file.rs
- linux/ssh.rs
- src/ftp.rs
- rdp/remote.rs
- transfer.rs
- rdp-test-server.c
- exchange.rs
- src/ssh.rs
- vnc.c
- opened.rs
- the_sidebar_changes_the_server_only_when_asked
- watch.rs
- SessionList
- new_session.rs
- import.rs
- windows/shm.rs
- core/src/ftp.rs
- telnet.rs
- worker.rs
- document.rs
- extras.rs
- ssh_config_edit.rs
- profile.rs
- output.rs
- linux/rdp.rs
- masters.rs
- settings.rs
- Inner
- tree_actions.rs
- carriers.rs
- rdp_of
- linux/line.rs
- Paths
- dib.rs
- src/remote.rs
- Home
- NewSession
- Inner
- RdpTab
- .request
- platform/mod.rs
- TerminalView
- Changelog
- Terminal
- known.rs
- src/askpass.rs
- Split
- check-pool.py
- palette.rs
- StationList
- linux/terminal.rs
- FtpTab
- Milestone 5: design round (branch m5-design, from m4-complete)
- Band
- terminal_interface
- Session
- rdp-worker-test.py
- rail.rs
- RemoteView
- io.rs
- ToWorker
- TerminalColors
- surface.rs
- WinTerminal
- super
- env
- core/src/askpass.rs
- unix.rs
- ToMain
- tab.rs
- FilesView
- sidebar.rs
- src/helpers.rs
- .done
- Fake
- Event
- testdir.rs
- windows/ssh.rs
- windows/keyring.rs
- Found
- Field
- linux
- Configuration files
- linux/shm.rs
- clipboard.rs
- terminal_log.rs
- parse
- path
- Launcher
- session.rs
- CliprdrClientContext
- NewSession
- windows.rs
- Control
- core/src/helpers.rs
- pathbuf
- find
- Porting Lotse to macOS and Windows
- gio
- .build
- .delete_selected
- Plan
- build.rs
- none.rs
- proto.rs
- ClipMode
- TerminalSettings
- build-site.py
- vendor-finish.py
- ipc.rs
- Form
- OpenSsh
- .offer_clipboard
- local.rs
- files/mod.rs
- page.rs
- .decode
- server_load.rs
- Target
- with
- check-pool-test.py
- Verifier
- Added
- telnet_and_serial_tabs_talk_to_socat
- folds.rs
- KeyKind
- Secret
- Opt
- index.md
- .refresh
- .drag_content
- Lotse UI design
- check_dialog
- .github/workflows/ci.yml
- linux/keyring.rs
- telnet
- UINT
- stdio
- .send
- Suggestions
- T
- RemoteFiles
- clicked_of
- .take
- ftp_tab.rs
- Conn
- Decisions (nightly-m1)
- Releasing Lotse
- Session types
- gdk
- Ask
- logins
- check_port
- .ask_convert
- icon-sheet.py
- Ending
- Lotse
- README.md
- Architecture
- Packaging and delivery
- The window
- Guides
- windows
- ui-test.sh
- Tls
- Worker
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Writer
- 11. Planned crate structure
- ping
- .spawn
- Canvas
- .new
- Lock
- respond
- Milestone 1
- Button
- Change
- RDP: channel between main process and worker
- Troubleshooting
- serve
- github-release.py
- entry_icon
- .request
- arguments
- Lotse and MobaXterm
- Security
- RDP
- Tunnels
- outliving
- Contributing
- Installation
- MultiExec
- linux
- release.sh
- run
- The file browser
- drawn_in_colors
- Escape
- [1.4.0] - 2026-12-04
- Request
- Rect
- on
- apt-repo.sh
- rdp-server.sh
- Fault
- Lotse
- Known limits
- Keyboard shortcuts
- main
- check-public.sh
- code-map.sh
- windows-bundle.ps1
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
1. `gettext()` - 315 edges
2. `MainWindow` - 164 edges
3. `NewSessionDialog` - 118 edges
4. `RdpTab` - 114 edges
5. `SftpBrowser` - 105 edges
6. `gettext()` - 88 edges
7. `Tunnel` - 61 edges
8. `paths()` - 60 edges
9. `NewSession` - 55 edges
10. `settle()` - 52 edges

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

## Communities (279 total, 47 thin omitted)

### Community 0 - "window.rs"
Cohesion: 0.06
Nodes (95): wait_until_idle(), a_session_ends_well_by_its_exit_code(), bad_symbols(), buttons_without_text(), capture(), capture_widget(), carries_action(), CHECK_INTERVAL (+87 more)

### Community 1 - "MainWindow"
Cohesion: 0.04
Nodes (21): askpass_program(), paths(), Settings, apply_scheme(), shortcuts_dialog(), build_sidebar(), local_options(), MainWindow (+13 more)

### Community 2 - "tunnels.rs"
Cohesion: 0.06
Nodes (62): a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use() (+54 more)

### Community 3 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 4 - "ImportDialog"
Cohesion: 0.05
Nodes (28): Choice, Rename, Replace, Skip, Report, Way, AsInFile, Remove (+20 more)

### Community 5 - "SftpBrowser"
Cohesion: 0.07
Nodes (6): run(), is_parent(), permission_grid(), SftpBrowser, Link, WeakBrowser

### Community 6 - "manage.rs"
Cohesion: 0.10
Nodes (57): a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), create_folder(), delete_config_host() (+49 more)

### Community 7 - "settle"
Cohesion: 0.08
Nodes (62): the_process_ends_with_the_client(), kind_icon(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), answer(), answer_question(), broken_rdp_profile_is_not_opened(), children(), ctrl_f_filters_the_tree_only_outside_the_tabs() (+54 more)

### Community 8 - "client.rs"
Cohesion: 0.05
Nodes (24): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), Answer, Cancelled, Given, Late, ANSWER_SECONDS, attributes() (+16 more)

### Community 9 - "chain.rs"
Cohesion: 0.05
Nodes (50): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), Fault (+42 more)

### Community 10 - "sessions.rs"
Cohesion: 0.08
Nodes (51): Item, Table, Step, At, Key, walk(), bad_entries_are_reported(), contains() (+43 more)

### Community 11 - "TransferPanel"
Cohesion: 0.05
Nodes (20): Speed, speed_is_measured_over_the_last_seconds(), .SPAN, Active, ActiveRow, collect_texts(), Finished, Inner (+12 more)

### Community 12 - "store.rs"
Cohesion: 0.08
Nodes (55): open_without_blocking(), include_needed(), File, own_config(), set_own_config(), apply_own_config(), backup_is_not_included_by_the_user(), changed_file_is_not_replaced() (+47 more)

### Community 13 - ".update_status"
Cohesion: 0.07
Nodes (22): Command, alive(), Plain, succeeds(), ssh(), wrap(), end(), idle() (+14 more)

### Community 14 - "NewSessionDialog"
Cohesion: 0.04
Nodes (4): choice(), entry(), folder_text(), NewSessionDialog

### Community 15 - "ssh_masters.rs"
Cohesion: 0.05
Nodes (24): Gateway, Busy, Link, listens(), log_levels(), Login, login_command(), own_login_command() (+16 more)

### Community 16 - "windows/line.rs"
Cohesion: 0.03
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 17 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 18 - "plain.rs"
Cohesion: 0.06
Nodes (35): entry_of(), not_simple(), plain_kind(), addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong() (+27 more)

### Community 19 - "mobaxterm.rs"
Cohesion: 0.07
Nodes (54): a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), by_name(), byte_of(), Call, decode(), decode_link() (+46 more)

### Community 20 - "Run"
Cohesion: 0.07
Nodes (33): a_hidden_name_stays_within_255_bytes(), create_part(), Event, Ask, AskDirect, LeftBehind, Progress, Finish (+25 more)

### Community 21 - "glib"
Cohesion: 0.07
Nodes (28): column(), DEFAULT_DIVIDER, DividerMoved, SETTLE, is_ignored(), PATIENCE, watch_end_signals(), MAX (+20 more)

### Community 22 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 23 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (9): ending(), endings(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis(), wait_for() (+1 more)

### Community 24 - "gettext"
Cohesion: 0.12
Nodes (47): read(), gather(), gettext(), carry_out(), check_followers(), delete(), duplicate(), files_of() (+39 more)

### Community 25 - "forwards.rs"
Cohesion: 0.10
Nodes (40): Tunnel, release(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask(), Busy (+32 more)

### Community 26 - "TabStrip"
Cohesion: 0.08
Nodes (20): HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_image(), Local, Rdp (+12 more)

### Community 27 - "transfers.rs"
Cohesion: 0.08
Nodes (40): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), Answer, Cancel (+32 more)

### Community 28 - "gettext"
Cohesion: 0.07
Nodes (27): DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), main(), about_dialog(), apply_shortcuts() (+19 more)

### Community 29 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (15): end_all(), Child, exit_code(), Listener, literal(), local_shell(), mouse_report(), Note (+7 more)

### Community 30 - "TunnelList"
Cohesion: 0.09
Nodes (9): forget_jumps(), jumps(), learn_jumps(), notes(), title(), version(), Row, TunnelDialog (+1 more)

### Community 31 - "ExportDialog"
Cohesion: 0.07
Nodes (13): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+5 more)

### Community 32 - "sftp_browser.rs"
Cohesion: 0.06
Nodes (23): SortKey, Modified, Name, Size, bind_row(), clear_drag_cache(), CommandSource, drag_base() (+15 more)

### Community 33 - "Error"
Cohesion: 0.09
Nodes (18): Attributes, Client, Ftp, Local, Sftp, Error, Closed, Denied (+10 more)

### Community 34 - "ffi.rs"
Cohesion: 0.08
Nodes (40): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+32 more)

### Community 35 - "Channel"
Cohesion: 0.11
Nodes (18): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+10 more)

### Community 36 - "ssh_config.rs"
Cohesion: 0.09
Nodes (32): expand(), host_patterns_know_no_sets(), matches(), wildcards(), admits(), aliases(), basic_file(), fixture() (+24 more)

### Community 37 - ".new"
Cohesion: 0.12
Nodes (24): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), command_line(), control_names(), design_elements_work_together(), dialogs_explain_themselves() (+16 more)

### Community 38 - "help.rs"
Cohesion: 0.09
Nodes (36): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, bold_names_of_the_guides_are_those_of_the_program(), button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading() (+28 more)

### Community 39 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), forget_password(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events() (+21 more)

### Community 40 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 41 - "Status"
Cohesion: 0.05
Nodes (42): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+34 more)

### Community 42 - "ssh_file.rs"
Cohesion: 0.10
Nodes (39): full_path(), plan_folders(), a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT (+31 more)

### Community 43 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 44 - "src/ftp.rs"
Cohesion: 0.10
Nodes (26): ANONYMOUS_PASSWORD, folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 45 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 46 - "transfer.rs"
Cohesion: 0.10
Nodes (18): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+10 more)

### Community 47 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (12): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+4 more)

### Community 48 - "exchange.rs"
Cohesion: 0.13
Nodes (21): candidate(), describe(), Entry, export(), export_mobaxterm(), export_page(), Exported, ExportedPage (+13 more)

### Community 49 - "src/ssh.rs"
Cohesion: 0.11
Nodes (30): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), printable(), connection_notice() (+22 more)

### Community 50 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 51 - "opened.rs"
Cohesion: 0.12
Nodes (16): base(), clear_left(), File, FOLDERS, Later, make_private(), may_run(), only_what_might_run_asks_for_the_program() (+8 more)

### Community 52 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.14
Nodes (18): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+10 more)

### Community 53 - "watch.rs"
Cohesion: 0.08
Nodes (11): add(), Callback, calls_back_while_the_event_is_set(), check(), dispatch(), ends_with_break(), event(), EventSource (+3 more)

### Community 54 - "SessionList"
Cohesion: 0.09
Nodes (4): also_named(), SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 55 - "new_session.rs"
Cohesion: 0.06
Nodes (19): ADVANCED, BOOKMARK, CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE, HOST_LINE, NETWORK, OnSaved (+11 more)

### Community 56 - "import.rs"
Cohesion: 0.11
Nodes (22): parse(), apply(), Candidate, conflicts(), everything(), exists(), exported_files_are_checked(), field_name() (+14 more)

### Community 57 - "windows/shm.rs"
Cohesion: 0.10
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 58 - "core/src/ftp.rs"
Cohesion: 0.11
Nodes (26): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+18 more)

### Community 59 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 60 - "worker.rs"
Cohesion: 0.11
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 61 - "document.rs"
Cohesion: 0.13
Nodes (19): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+11 more)

### Community 62 - "extras.rs"
Cohesion: 0.08
Nodes (21): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+13 more)

### Community 63 - "ssh_config_edit.rs"
Cohesion: 0.10
Nodes (28): is_replaceable(), BACKUP, backup_path(), COPIED, copied(), copied_already(), Earlier, is_backup_of() (+20 more)

### Community 64 - "profile.rs"
Cohesion: 0.13
Nodes (19): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+11 more)

### Community 65 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 66 - "linux/rdp.rs"
Cohesion: 0.10
Nodes (13): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+5 more)

### Community 67 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 68 - "settings.rs"
Cohesion: 0.17
Nodes (30): CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), HEADER (+22 more)

### Community 69 - "Inner"
Cohesion: 0.12
Nodes (12): change_ways(), Clicked, Folder, Hosts, Nothing, folder_menu(), host_menu(), hosts_menu() (+4 more)

### Community 70 - "tree_actions.rs"
Cohesion: 0.16
Nodes (23): lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload, Start (+15 more)

### Community 71 - "carriers.rs"
Cohesion: 0.10
Nodes (22): environment(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines(), forget_all() (+14 more)

### Community 72 - "rdp_of"
Cohesion: 0.11
Nodes (20): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), global_init() (+12 more)

### Community 73 - "linux/line.rs"
Cohesion: 0.12
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 74 - "Paths"
Cohesion: 0.10
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 75 - "dib.rs"
Cohesion: 0.11
Nodes (26): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+18 more)

### Community 76 - "src/remote.rs"
Cohesion: 0.11
Nodes (28): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_harmless(), is_hidden(), is_plain_name(), join() (+20 more)

### Community 77 - "Home"
Cohesion: 0.11
Nodes (9): Home, tile(), bind_row(), host_icon(), host_kind(), setup_row(), tab_kind(), kind_name() (+1 more)

### Community 78 - "NewSession"
Cohesion: 0.14
Nodes (7): Found, config_problem(), config_question(), fill(), include_question(), NewSession, Serial

### Community 79 - "Inner"
Cohesion: 0.14
Nodes (9): add_keys(), add_mouse(), BytesFn, call(), Callbacks, create_terminal(), Inner, Pending (+1 more)

### Community 81 - ".request"
Cohesion: 0.14
Nodes (20): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+12 more)

### Community 82 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 84 - "Changelog"
Cohesion: 0.07
Nodes (28): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, [1.5.0] - 2026-12-08, [1.5.2] - 2026-12-09 (+20 more)

### Community 85 - "Terminal"
Cohesion: 0.08
Nodes (6): Directory, Source, Primary, Terminal, TitleChanged, Typed

### Community 86 - "known.rs"
Cohesion: 0.16
Nodes (25): Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER (+17 more)

### Community 87 - "src/askpass.rs"
Cohesion: 0.10
Nodes (19): BINDING, exchange(), helper_main(), left_by(), Login, login_of(), LOGINS, only_what_ended_runs_left_is_taken_away() (+11 more)

### Community 89 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 90 - "palette.rs"
Cohesion: 0.15
Nodes (10): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), rgba(), XTERM (+2 more)

### Community 92 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (19): a_child_runs_until_it_has_ended(), background(), compose_text(), create_terminal(), end_group(), exit_code(), font(), local_shell() (+11 more)

### Community 93 - "FtpTab"
Cohesion: 0.17
Nodes (3): FtpTab, live(), passwords()

### Community 94 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.10
Nodes (20): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Milestone 5: design round (branch m5-design, from m4-complete), MultiExec: help, quieter marks, tiles; the keyboard after a click in the tree (2026-12-09), README and code map (2026-12-08), Release preparation of 1.4.0 (2026-12-04) (+12 more)

### Community 96 - "terminal_interface"
Cohesion: 0.18
Nodes (4): directory(), literal(), terminal_interface(), VteTerminal

### Community 98 - "rdp-worker-test.py"
Cohesion: 0.13
Nodes (7): Two tests that failed now and then (2026-12-09), short(), start(), wait(), facts(), main(), serve()

### Community 99 - "rail.rs"
Cohesion: 0.09
Nodes (8): HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list(), Turned, .NAME

### Community 100 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 101 - "io.rs"
Cohesion: 0.13
Nodes (16): set_translator(), Translator, TRANSLATOR, a_failing_command_tells_what_it_said(), answer(), block_on(), commands_succeed_fail_or_run_out_of_time(), enter() (+8 more)

### Community 102 - "ToWorker"
Cohesion: 0.08
Nodes (25): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+17 more)

### Community 103 - "TerminalColors"
Cohesion: 0.08
Nodes (16): Scheme, Dark, Light, System, TerminalColors, .ALL, Dark, Light (+8 more)

### Community 104 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 106 - "super"
Cohesion: 0.13
Nodes (14): decode(), plain_absolute_paths_are_accepted(), certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login() (+6 more)

### Community 107 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 108 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 109 - "unix.rs"
Cohesion: 0.19
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 110 - "ToMain"
Cohesion: 0.09
Nodes (22): Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData, ClipboardImage (+14 more)

### Community 111 - "tab.rs"
Cohesion: 0.12
Nodes (8): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), READ_TIMEOUT, RESIZE_DELAY

### Community 112 - "FilesView"
Cohesion: 0.18
Nodes (3): arrow(), FilesView, two_columns_move_files_both_ways()

### Community 113 - "sidebar.rs"
Cohesion: 0.11
Nodes (9): chosen_symbol(), KEYBOARD_TO_TREE, Parts, parts(), symbol_choice(), symbol_icon(), SYMBOL_ICONS, USER_SESSIONS_ICON (+1 more)

### Community 114 - "src/helpers.rs"
Cohesion: 0.14
Nodes (14): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), KEYGEN_TIME, keys_are_linked_into_place_and_never_replace_a_file(), make_key() (+6 more)

### Community 115 - ".done"
Cohesion: 0.30
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 116 - "Fake"
Cohesion: 0.24
Nodes (9): a_flood_does_not_starve_the_main_loop(), clipboard_requests_go_out_one_at_a_time(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit() (+1 more)

### Community 117 - "Event"
Cohesion: 0.14
Nodes (15): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+7 more)

### Community 118 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 119 - "windows/ssh.rs"
Cohesion: 0.16
Nodes (9): Resolved, a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name() (+1 more)

### Community 120 - "windows/keyring.rs"
Cohesion: 0.20
Nodes (11): Account, credentials_are_stored_and_found(), escape(), Keyring, kind(), lookup(), names_are_unambiguous(), PREFIX (+3 more)

### Community 121 - "Found"
Cohesion: 0.16
Nodes (16): a_block_is_deleted_without_the_comments_around_it(), a_later_block_of_the_same_name_is_named(), forward_line(), forward_of(), Found, join(), key_of(), later_warning() (+8 more)

### Community 122 - "Field"
Cohesion: 0.10
Nodes (20): changes(), probe(), value_of(), Field, Command, Comment, Device, Domain (+12 more)

### Community 123 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 124 - "Configuration files"
Cohesion: 0.10
Nodes (20): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/tunnels.toml (+12 more)

### Community 125 - "linux/shm.rs"
Cohesion: 0.21
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 126 - "clipboard.rs"
Cohesion: 0.14
Nodes (11): Pending, PendingImage, PNG, RemoteContent, .NAME, Request, Source, TEXT (+3 more)

### Community 127 - "terminal_log.rs"
Cohesion: 0.17
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 128 - "parse"
Cohesion: 0.30
Nodes (15): entries(), write(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole(), export_then_import_into_an_empty_profile_gives_the_same_sessions(), hosts_of_the_ssh_configuration_are_exported_and_become_sessions_of_lotse() (+7 more)

### Community 129 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 130 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 131 - "session.rs"
Cohesion: 0.13
Nodes (12): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+4 more)

### Community 132 - "CliprdrClientContext"
Cohesion: 0.18
Nodes (9): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), send_data() (+1 more)

### Community 133 - "NewSession"
Cohesion: 0.16
Nodes (11): Chosen, Kind, Ftp, Ftps, Rdp, Serial, Sftp, Ssh (+3 more)

### Community 134 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 135 - "Control"
Cohesion: 0.25
Nodes (4): Reply, Control, io_error(), missing()

### Community 136 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 137 - "pathbuf"
Cohesion: 0.20
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 138 - "find"
Cohesion: 0.30
Nodes (16): a_file_changed_since_reading_is_not_written(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says(), an_earlier_value_is_named_before_writing(), crlf_and_tabs_stay(), edited() (+8 more)

### Community 139 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 140 - "gio"
Cohesion: 0.16
Nodes (14): watch_theme(), Look, CSS, every_scheme_is_complete_and_readable(), ICONS, install(), LIGHT, Scheme16 (+6 more)

### Community 141 - ".build"
Cohesion: 0.20
Nodes (9): beside(), block(), chooser(), note(), noted(), switch(), tile(), tile_texts() (+1 more)

### Community 142 - ".delete_selected"
Cohesion: 0.22
Nodes (13): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+5 more)

### Community 143 - "Plan"
Cohesion: 0.24
Nodes (9): a_plan_is_limited_in_steps_and_bytes(), local(), Pair, Plan, Step, Get, LocalFolder, Put (+1 more)

### Community 144 - "build.rs"
Cohesion: 0.24
Nodes (15): command(), compile_icons(), fail(), flags(), HEADERS, ICONS, LINUX_PACKAGES, LINUX_SOURCES (+7 more)

### Community 145 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 146 - "proto.rs"
Cohesion: 0.15
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 147 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 149 - "TerminalSettings"
Cohesion: 0.15
Nodes (3): color_names(), font_dialog(), TerminalSettings

### Community 150 - "build-site.py"
Cohesion: 0.25
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 151 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 152 - "ipc.rs"
Cohesion: 0.26
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 153 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 154 - "OpenSsh"
Cohesion: 0.16
Nodes (4): a_login_that_goes_into_the_background_ignores_the_hangup(), jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, settings()

### Community 155 - ".offer_clipboard"
Cohesion: 0.17
Nodes (3): has_image(), has_text(), Clipboard

### Community 156 - "local.rs"
Cohesion: 0.26
Nodes (6): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of()

### Community 157 - "files/mod.rs"
Cohesion: 0.20
Nodes (9): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), no_follow(), set_access() (+1 more)

### Community 158 - "page.rs"
Cohesion: 0.20
Nodes (13): parse_page(), unescape_html(), Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back() (+5 more)

### Community 160 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 161 - "Target"
Cohesion: 0.16
Nodes (8): command_with_config(), plain(), Target, target(), TargetError, Empty, Invalid, valid_targets()

### Community 162 - "with"
Cohesion: 0.17
Nodes (16): steps, steps, name, run, shell, uses, with, steps (+8 more)

### Community 163 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 165 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 166 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.19
Nodes (4): command_line_connects_by_name(), Counterpart, LOGGED, telnet_and_serial_tabs_talk_to_socat()

### Community 167 - "folds.rs"
Cohesion: 0.28
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 168 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 169 - "Secret"
Cohesion: 0.17
Nodes (4): Passwords, debug_output_hides_the_text(), Secret, wipe()

### Community 170 - "Opt"
Cohesion: 0.14
Nodes (13): Opt, Agent, .ALL, Command, Compression, Forwards, Host, Jump (+5 more)

### Community 172 - ".refresh"
Cohesion: 0.22
Nodes (4): folder_names(), folder_paths(), Node, store()

### Community 173 - ".drag_content"
Cohesion: 0.18
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 174 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 175 - "check_dialog"
Cohesion: 0.22
Nodes (5): check_dialog(), KeyDialog, kind_names(), passphrase_problem(), show_public_key()

### Community 176 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 177 - "linux/keyring.rs"
Cohesion: 0.31
Nodes (9): Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store(), PASSWORD_MAX, service(), store() (+1 more)

### Community 178 - "telnet"
Cohesion: 0.22
Nodes (9): Line, main(), other_arguments_are_not_for_this(), pump_input(), say(), serial(), show(), telnet() (+1 more)

### Community 179 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 180 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 184 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 185 - "clicked_of"
Cohesion: 0.22
Nodes (10): Host, clicked_of(), names_to(), Row, Heading, row_of(), Selected, Folder (+2 more)

### Community 186 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 187 - "ftp_tab.rs"
Cohesion: 0.20
Nodes (7): Ftp, account(), place(), State, Connected, Connecting, Stopped

### Community 189 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 190 - "Releasing Lotse"
Cohesion: 0.17
Nodes (11): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+3 more)

### Community 191 - "Session types"
Cohesion: 0.17
Nodes (12): Editing hosts of ~/.ssh/config, FTP and FTPS, Session types, SFTP tabs, Shared connections, SSH sessions, Telnet and serial lines, The "New session" dialog (+4 more)

### Community 192 - "gdk"
Cohesion: 0.29
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 193 - "Ask"
Cohesion: 0.26
Nodes (5): Ask, present(), receive(), show_next(), Shown

### Community 195 - "logins"
Cohesion: 0.21
Nodes (7): close(), logins(), mark(), Purpose, Files, Tunnels, Registered

### Community 196 - "check_port"
Cohesion: 0.21
Nodes (12): Check, Ping, check_port(), first_line(), ping_text(), Port, Failed, Open (+4 more)

### Community 198 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 199 - "Ending"
Cohesion: 0.20
Nodes (4): Ending, Crashed, Exited, Received

### Community 200 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 201 - "README.md"
Cohesion: 0.18
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 202 - "Architecture"
Cohesion: 0.18
Nodes (11): Architecture, Configuration files, Crates, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`), Pitfalls and where the code handles them, Processes, Security boundaries (+3 more)

### Community 203 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 204 - "The window"
Cohesion: 0.18
Nodes (11): First steps, Opening a session from the command line, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse, Tabs (+3 more)

### Community 205 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 206 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 207 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 208 - "Tls"
Cohesion: 0.22
Nodes (6): connect_tcp(), ConnectError, Certificate, Login, Other, Tls

### Community 210 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 211 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 213 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 214 - "ping"
Cohesion: 0.24
Nodes (7): keys_are_made_with_the_passphrase_from_a_pipe(), output(), ping(), resolve(), run(), sshd_ping_and_resolve_on_this_host(), mode()

### Community 216 - "Canvas"
Cohesion: 0.20
Nodes (4): Canvas, .NAME, Draw, Resized

### Community 217 - ".new"
Cohesion: 0.36
Nodes (6): console_modes(), input_mode(), mode_of(), output_mode(), Own, take_console()

### Community 218 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 219 - "respond"
Cohesion: 0.33
Nodes (6): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), read_request(), respond(), send_reply()

### Community 221 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 222 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 223 - "Change"
Cohesion: 0.29
Nodes (7): a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), apply(), Change, Forwards, Set, changes_made_again_after_reading_keep_what_others_wrote(), still_possible()

### Community 224 - "RDP: channel between main process and worker"
Cohesion: 0.25
Nodes (8): Clipboard, End of a worker, Messages, Pixel buffers, Questions, RDP: channel between main process and worker, The release handshake, Transport

### Community 225 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 226 - "serve"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve(), serve_on(), serving()

### Community 227 - "github-release.py"
Cohesion: 0.36
Nodes (3): call(), main(), Stop

### Community 228 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 229 - ".request"
Cohesion: 0.32
Nodes (3): Kind, Image, Text

### Community 230 - "arguments"
Cohesion: 0.33
Nodes (5): Arg, Number, Text, arguments(), escaped()

### Community 231 - "Lotse and MobaXterm"
Cohesion: 0.29
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 232 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 233 - "RDP"
Cohesion: 0.29
Nodes (7): Certificates, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, The bar above the image

### Community 234 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 235 - "outliving"
Cohesion: 0.33
Nodes (7): Errors, File, Terminal, outliving(), proxy_command(), shell_quote(), the_stations_read_the_configuration_of_lotse_as_well()

### Community 236 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 237 - "Installation"
Cohesion: 0.33
Nodes (6): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported

### Community 238 - "MultiExec"
Cohesion: 0.33
Nodes (6): All at once, Limits, MultiExec, Pasting, Turning it off, Turning it on

### Community 239 - "linux"
Cohesion: 0.33
Nodes (6): image, linux, container, name, runs-on, timeout-minutes

### Community 240 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 241 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 243 - "The file browser"
Cohesion: 0.40
Nodes (5): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, Upload and download

### Community 244 - "drawn_in_colors"
Cohesion: 0.40
Nodes (4): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors()

### Community 245 - "Escape"
Cohesion: 0.40
Nodes (5): Escape, None, Sequence, Single, Started

### Community 246 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 249 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 250 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 251 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 253 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 254 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 255 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 262 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **308 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+303 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2020 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **47 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `window.rs`, `MainWindow`, `tunnels.rs`, `ImportDialog`, `SftpBrowser`, `manage.rs`, `settle`, `client.rs`, `chain.rs`, `sessions.rs`, `TransferPanel`, `store.rs`, `.update_status`, `NewSessionDialog`, `ssh_masters.rs`, `windows/line.rs`, `TunnelEditor`, `plain.rs`, `mobaxterm.rs`, `Run`, `glib`, `forwards.rs`, `TabStrip`, `transfers.rs`, `TunnelList`, `ExportDialog`, `sftp_browser.rs`, `Error`, `ssh_config.rs`, `.new`, `help.rs`, `ssh_file.rs`, `linux/ssh.rs`, `src/ftp.rs`, `exchange.rs`, `src/ssh.rs`, `opened.rs`, `new_session.rs`, `import.rs`, `document.rs`, `ssh_config_edit.rs`, `output.rs`, `settings.rs`, `Inner`, `tree_actions.rs`, `carriers.rs`, `linux/line.rs`, `Home`, `NewSession`, `.request`, `TerminalView`, `src/askpass.rs`, `Split`, `StationList`, `linux/terminal.rs`, `FtpTab`, `Band`, `rail.rs`, `super`, `core/src/askpass.rs`, `tab.rs`, `FilesView`, `sidebar.rs`, `src/helpers.rs`, `windows/ssh.rs`, `Control`, `.build`, `.delete_selected`, `.connect_input`, `TerminalSettings`, `OpenSsh`, `.offer_clipboard`, `local.rs`, `page.rs`, `server_load.rs`, `.refresh`, `check_dialog`, `telnet`, `.send`, `.take`, `ftp_tab.rs`, `Ask`, `.start`, `check_port`, `.ask_convert`, `Tls`, `ping`, `.on_event`?**
  _High betweenness centrality (0.194) - this node is a cross-community bridge._
- **Are the 250 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 250 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _308 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05604670558798999 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `README.md`, `rdp/remote.rs`, `tab.rs`, `Fake`, `Event`, `vnc.rs`, `worker.rs`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Should `MainWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.04294249439880508 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `window.rs`, `MainWindow`, `.ask_convert`, `tree_actions.rs`, `settle`, `.build`, `NewSession`, `TunnelList`, `SessionList`, `new_session.rs`, `Form`, `StationList`, `forwards.rs`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._
# Graph Report - lotse  (2026-12-15)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.9.0.

## Corpus Check
- 205 files · ~500,692 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6999 nodes · 17629 edges · 297 communities (254 shown, 43 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1118 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- MainWindow
- manage.rs
- windows/line.rs
- store.rs
- icons.rs
- tunnels.rs
- RdpTab
- window.rs
- sessions.rs
- NewSessionDialog
- .join
- mobaxterm.rs
- forwards.rs
- ImportDialog
- run_with_ssh
- TabStrip
- TunnelEditor
- paths
- import.rs
- plain.rs
- TransferPanel
- windows/rdp.rs
- vnc.rs
- client.rs
- FilesView
- Split
- SftpBrowser
- windows/terminal.rs
- carriers.rs
- super
- NewSession
- ssh_config_edit.rs
- theme.rs
- exchange.rs
- ffi.rs
- Status
- sftp_browser.rs
- ExportDialog
- shim.c
- transfers.rs
- Error
- ssh_config.rs
- .new
- new_session.rs
- windows/keyring.rs
- FtpTab
- scancodes.rs
- linux/ssh.rs
- TunnelList
- Channel
- watch.rs
- rdp-test-server.c
- Milestone 5: design round (branch m5-design, from m4-complete)
- opened.rs
- sidebar.rs
- linux/rdp.rs
- rdp/remote.rs
- src/remote.rs
- src/ftp.rs
- core/src/ftp.rs
- ssh_file.rs
- Question
- vnc.c
- windows.rs
- profile.rs
- clipboard.rs
- document.rs
- src/helpers.rs
- Inner
- the_sidebar_changes_the_server_only_when_asked
- Changelog
- extras.rs
- worker.rs
- output.rs
- WinTerminal
- SessionList
- transfer.rs
- masters.rs
- dib.rs
- windows/shm.rs
- .delete_selected
- .take
- Paths
- .request
- tree_actions.rs
- platform/mod.rs
- TerminalView
- Home
- check-pool.py
- palette.rs
- known.rs
- tab.rs
- linux/terminal.rs
- Run
- toolbar.rs
- telnet.rs
- StationList
- dialogs.rs
- linux/line.rs
- Session
- src/askpass.rs
- ToMain
- ToWorker
- src/ssh.rs
- rail.rs
- surface.rs
- .done
- Link
- RemoteView
- Terminal
- linux/shm.rs
- rdp_of
- find
- preferences.rs
- terminal_interface
- TestRows
- unix.rs
- .go
- Inner
- io.rs
- CliprdrClientContext
- env
- OpenSsh
- Event
- testdir.rs
- core/src/askpass.rs
- settings.rs
- pathbuf
- Control
- Fake
- Event
- terminal_log.rs
- build.rs
- rdp-worker-test.py
- themes.rs
- load
- Configuration files
- linux
- help.rs
- Preferences
- local.rs
- windows/ssh.rs
- chain.rs
- files/mod.rs
- path
- Launcher
- Architecture
- Found
- core/src/helpers.rs
- TerminalColors
- Porting Lotse to macOS and Windows
- Toolbar
- ClipMode
- .decode
- build-site.py
- vendor-finish.py
- ipc.rs
- Form
- .build
- session.rs
- run
- folds.rs
- proto.rs
- server_load.rs
- Target
- check-pool-test.py
- Verifier
- Added
- .drag_content
- Opt
- index.md
- Folder
- Band
- NewSession
- .send
- gateway.rs
- Gateway
- KeyKind
- Settings
- Accent
- Lotse UI design
- RDP
- .github/workflows/ci.yml
- logins
- gettext
- Chooser
- UINT
- recent.rs
- stdio
- Releasing Lotse
- Handle
- Suggestions
- RemoteFiles
- Note
- icon-sheet.py
- core/src/news.rs
- connection_notice
- Decisions (nightly-m1)
- The window
- check_dialog
- gdk
- Conn
- .spawn
- .refresh
- .take
- Lotse
- Directory
- README.md
- Packaging and delivery
- Guides
- windows
- Shown
- ui-test.sh
- respond
- check_port
- Start
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- explain
- .from_table
- Writer
- 11. Planned crate structure
- .ask_convert
- Canvas
- Lock
- steps
- with
- button
- Milestone 1
- platform/rdp.rs
- Way
- Button
- .file
- Troubleshooting
- serve_on
- github-release.py
- address
- Installation
- MultiExec
- Security
- Tunnels
- linux
- .ask_keys
- viewers.rs
- WindowButtons
- State
- Lotse and MobaXterm
- Contributing
- The file browser
- SSH sessions
- Lotse
- release.sh
- folder
- Answer
- core/src/i18n.rs
- Toolbar
- drawn_in_colors
- every_topic_is_a_page_with_that_heading
- [1.4.0] - 2026-12-04
- [1.5.2] - 2026-12-09
- [1.7.0] - 2026-12-10
- Request
- on
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- button_in
- [1.2.1] - 2026-12-03
- [1.3.0] - 2026-12-03
- Lotse
- Known limits
- shortcuts.md
- main
- check-public.sh
- code-map.sh
- create_terminal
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
1. `gettext()` - 345 edges
2. `MainWindow` - 198 edges
3. `NewSessionDialog` - 124 edges
4. `RdpTab` - 118 edges
5. `SftpBrowser` - 114 edges
6. `gettext()` - 92 edges
7. `paths()` - 66 edges
8. `Tunnel` - 61 edges
9. `settle()` - 59 edges
10. `NewSession` - 58 edges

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

## Communities (297 total, 43 thin omitted)

### Community 0 - "MainWindow"
Cohesion: 0.05
Nodes (11): Command, askpass_program(), wrap(), add(), idle(), endpoint_parts(), explain_way(), files_start() (+3 more)

### Community 1 - "manage.rs"
Cohesion: 0.07
Nodes (92): a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out(), check_followers() (+84 more)

### Community 2 - "windows/line.rs"
Cohesion: 0.03
Nodes (47): CONNECT_TIME, console_modes(), Escape, None, Sequence, Single, Started, F_ABORT_ON_ERROR (+39 more)

### Community 3 - "store.rs"
Cohesion: 0.08
Nodes (68): gettext(), include_needed(), ssh_name_is_free(), load_all(), same_name(), own_config(), set_own_config(), add_include() (+60 more)

### Community 4 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 5 - "tunnels.rs"
Cohesion: 0.06
Nodes (61): a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use() (+53 more)

### Community 7 - "window.rs"
Cohesion: 0.04
Nodes (56): a_session_ends_well_by_its_exit_code(), bad_symbols(), build_sidebar(), buttons_below(), buttons_without_text(), capture_widget(), carries_action(), CHECK_INTERVAL (+48 more)

### Community 8 - "sessions.rs"
Cohesion: 0.08
Nodes (53): Item, Table, Step, At, Key, walk(), bad_entries_are_reported(), contains() (+45 more)

### Community 9 - "NewSessionDialog"
Cohesion: 0.04
Nodes (4): choice(), entry(), folder_text(), NewSessionDialog

### Community 10 - ".join"
Cohesion: 0.10
Nodes (61): kind_icon(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), Ssh, answer(), answer_asked(), answer_question(), broken_rdp_profile_is_not_opened(), ctrl_f_filters_the_tree_only_outside_the_tabs() (+53 more)

### Community 11 - "mobaxterm.rs"
Cohesion: 0.07
Nodes (60): a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number, Text, arguments(), by_name() (+52 more)

### Community 12 - "forwards.rs"
Cohesion: 0.08
Nodes (51): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+43 more)

### Community 13 - "ImportDialog"
Cohesion: 0.06
Nodes (21): Choice, Rename, Replace, Skip, CHOICES, ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced(), KINDS (+13 more)

### Community 14 - "run_with_ssh"
Cohesion: 0.10
Nodes (57): wait_until_idle(), capture(), close_tab(), control_sockets(), echo_server(), IconSet, Adwaita, Breeze (+49 more)

### Community 15 - "TabStrip"
Cohesion: 0.07
Nodes (22): CloseHandler, HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_image(), Local (+14 more)

### Community 16 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 17 - "paths"
Cohesion: 0.06
Nodes (16): keep_ssh_config(), paths(), Again, Local, Plain, command_line(), local_options(), own_program() (+8 more)

### Community 18 - "import.rs"
Cohesion: 0.09
Nodes (39): entries(), export(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed() (+31 more)

### Community 19 - "plain.rs"
Cohesion: 0.06
Nodes (34): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow, .ALL (+26 more)

### Community 20 - "TransferPanel"
Cohesion: 0.06
Nodes (13): Active, ActiveRow, collect_texts(), Finished, Inner, request_name(), result_text(), results_name_what_was_left_out_and_why() (+5 more)

### Community 21 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (8): harden(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis(), wait_for(), WaitHandle

### Community 22 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 23 - "client.rs"
Cohesion: 0.06
Nodes (21): Attributes, a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, attributes(), Client, connect(), files_of_a_real_server() (+13 more)

### Community 24 - "FilesView"
Cohesion: 0.09
Nodes (15): arrow(), Call, column(), DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay() (+7 more)

### Community 25 - "Split"
Cohesion: 0.08
Nodes (11): arrangement(), Group, halve(), Pane, PaneAction, Close, TakeOut, PaneHandler (+3 more)

### Community 27 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (17): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+9 more)

### Community 28 - "carriers.rs"
Cohesion: 0.08
Nodes (31): environment(), alive(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines() (+23 more)

### Community 29 - "super"
Cohesion: 0.09
Nodes (21): is_ignored(), PATIENCE, watch_end_signals(), MOST, MAX, FLUSH, has_line_break(), line_breaks_and_names() (+13 more)

### Community 30 - "NewSession"
Cohesion: 0.06
Nodes (39): unescape_html(), Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item() (+31 more)

### Community 31 - "ssh_config_edit.rs"
Cohesion: 0.09
Nodes (40): apply(), BACKUP, backup_path(), Change, Forwards, Set, changes(), COPIED (+32 more)

### Community 32 - "theme.rs"
Cohesion: 0.09
Nodes (40): watch_theme(), accent_rule(), adw_accent(), apply_scheme(), built_in_title(), color_choices(), CSS, DRACULA (+32 more)

### Community 33 - "exchange.rs"
Cohesion: 0.11
Nodes (26): candidate(), Chosen, describe(), Entry, entry_of(), export_mobaxterm(), export_page(), Exported (+18 more)

### Community 34 - "ffi.rs"
Cohesion: 0.07
Nodes (41): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+33 more)

### Community 35 - "Status"
Cohesion: 0.04
Nodes (47): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+39 more)

### Community 36 - "sftp_browser.rs"
Cohesion: 0.06
Nodes (20): SortKey, Modified, Name, Size, clear_drag_cache(), drag_base(), drag_folder(), DRAG_KEPT (+12 more)

### Community 37 - "ExportDialog"
Cohesion: 0.07
Nodes (12): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+4 more)

### Community 38 - "shim.c"
Cohesion: 0.09
Nodes (31): configure(), force_nla(), forget_password(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events() (+23 more)

### Community 39 - "transfers.rs"
Cohesion: 0.10
Nodes (35): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_hidden_name_stays_within_255_bytes(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below() (+27 more)

### Community 40 - "Error"
Cohesion: 0.09
Nodes (16): Client, Ftp, Local, Sftp, Error, Closed, Denied, Local (+8 more)

### Community 41 - "ssh_config.rs"
Cohesion: 0.10
Nodes (33): expand(), host_patterns_know_no_sets(), matches(), wildcards(), admits(), aliases(), basic_file(), fixture() (+25 more)

### Community 42 - ".new"
Cohesion: 0.13
Nodes (26): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), design_elements_work_together(), dialogs_explain_themselves(), hosts_and_quick_connect_start_ssh(), multi_exec_sends_to_the_chosen_terminals_only() (+18 more)

### Community 43 - "new_session.rs"
Cohesion: 0.05
Nodes (22): ADVANCED, BOOKMARK, chooser(), CLIP_MODES, config_problem(), DATA_BITS, EXAMPLE_DEVICE, HOST_LINE (+14 more)

### Community 44 - "windows/keyring.rs"
Cohesion: 0.11
Nodes (22): Account, Passwords, account(), Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store() (+14 more)

### Community 45 - "FtpTab"
Cohesion: 0.10
Nodes (11): debug_output_hides_the_text(), Secret, wipe(), FtpTab, live(), place(), State, Connected (+3 more)

### Community 46 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 47 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 48 - "TunnelList"
Cohesion: 0.09
Nodes (7): jumps(), learn_jumps(), problem(), title(), Row, TunnelDialog, TunnelList

### Community 49 - "Channel"
Cohesion: 0.12
Nodes (17): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+9 more)

### Community 50 - "watch.rs"
Cohesion: 0.08
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 51 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (14): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+6 more)

### Community 52 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.06
Nodes (34): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issue 42, part B (2026-12-14), Issues 32 to 37 (2026-12-10), Issues 44 to 49 (2026-12-14) (+26 more)

### Community 53 - "opened.rs"
Cohesion: 0.11
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 54 - "sidebar.rs"
Cohesion: 0.07
Nodes (19): symbol_names(), also_named(), bind_row(), chosen_symbol(), FOCUS_AND_SELECT, host_icon(), host_kind(), KEYBOARD_TO_TREE (+11 more)

### Community 55 - "linux/rdp.rs"
Cohesion: 0.09
Nodes (15): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+7 more)

### Community 56 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 57 - "src/remote.rs"
Cohesion: 0.08
Nodes (34): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+26 more)

### Community 58 - "src/ftp.rs"
Cohesion: 0.10
Nodes (26): ANONYMOUS_PASSWORD, folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 59 - "core/src/ftp.rs"
Cohesion: 0.10
Nodes (28): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+20 more)

### Community 60 - "ssh_file.rs"
Cohesion: 0.11
Nodes (36): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+28 more)

### Community 61 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 62 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 63 - "windows.rs"
Cohesion: 0.11
Nodes (24): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+16 more)

### Community 64 - "profile.rs"
Cohesion: 0.12
Nodes (21): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+13 more)

### Community 65 - "clipboard.rs"
Cohesion: 0.09
Nodes (13): Pending, PendingImage, PNG, RemoteContent, .NAME, Request, Source, Source<T> (+5 more)

### Community 66 - "document.rs"
Cohesion: 0.12
Nodes (21): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+13 more)

### Community 67 - "src/helpers.rs"
Cohesion: 0.11
Nodes (23): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), first_line(), KEYGEN_TIME, KeyRequest (+15 more)

### Community 68 - "Inner"
Cohesion: 0.11
Nodes (12): change_ways(), Clicked, Folder, Hosts, Nothing, folder_menu(), host_menu(), hosts_menu() (+4 more)

### Community 69 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.17
Nodes (18): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+10 more)

### Community 70 - "Changelog"
Cohesion: 0.06
Nodes (32): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, [1.5.0] - 2026-12-08, [1.6.0] - 2026-12-10, [1.8.0] - 2026-12-14, [1.8.1] - 2026-12-14 (+24 more)

### Community 71 - "extras.rs"
Cohesion: 0.08
Nodes (21): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+13 more)

### Community 72 - "worker.rs"
Cohesion: 0.11
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 73 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 74 - "WinTerminal"
Cohesion: 0.14
Nodes (3): add_mouse(), create_terminal(), WinTerminal

### Community 75 - "SessionList"
Cohesion: 0.10
Nodes (3): SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 76 - "transfer.rs"
Cohesion: 0.13
Nodes (16): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+8 more)

### Community 77 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 78 - "dib.rs"
Cohesion: 0.11
Nodes (27): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+19 more)

### Community 79 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 80 - ".delete_selected"
Cohesion: 0.12
Nodes (14): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+6 more)

### Community 81 - ".take"
Cohesion: 0.09
Nodes (8): command_line_connects_by_name(), Counterpart, load_wanted(), LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat(), the_server_load_is_shown_as_the_session_and_settings_say(), Xvnc

### Community 82 - "Paths"
Cohesion: 0.10
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 83 - ".request"
Cohesion: 0.13
Nodes (21): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+13 more)

### Community 84 - "tree_actions.rs"
Cohesion: 0.17
Nodes (20): lines_view(), Target, Path, Reload, Start, ask(), ask_user(), ask_ways() (+12 more)

### Community 85 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 87 - "Home"
Cohesion: 0.10
Nodes (7): Home, tile(), button(), content(), empty_state(), text(), toggle()

### Community 88 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 89 - "palette.rs"
Cohesion: 0.14
Nodes (10): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), rgba(), XTERM (+2 more)

### Community 90 - "known.rs"
Cohesion: 0.16
Nodes (24): accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER, hosts_without_regard_to_case() (+16 more)

### Community 91 - "tab.rs"
Cohesion: 0.09
Nodes (13): has_image(), has_text(), a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send() (+5 more)

### Community 92 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (19): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), MAX_WRAP (+11 more)

### Community 93 - "Run"
Cohesion: 0.16
Nodes (14): create_part(), local(), local_folder(), Part, Policy, Always, Ask, Never (+6 more)

### Community 94 - "toolbar.rs"
Cohesion: 0.12
Nodes (18): about_dialog(), apply_shortcuts(), changeable_shortcuts(), COMPACT, HELP_KEY, LARGE, not_opened(), open_file() (+10 more)

### Community 95 - "telnet.rs"
Cohesion: 0.11
Nodes (21): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+13 more)

### Community 97 - "dialogs.rs"
Cohesion: 0.13
Nodes (14): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+6 more)

### Community 98 - "linux/line.rs"
Cohesion: 0.15
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 99 - "Session"
Cohesion: 0.13
Nodes (8): Ending, Crashed, Exited, Kind, Image, Text, program(), Session

### Community 100 - "src/askpass.rs"
Cohesion: 0.10
Nodes (17): BINDING, exchange(), helper_main(), left_by(), login_of(), only_what_ended_runs_left_is_taken_away(), open_pipe(), parent_host() (+9 more)

### Community 101 - "ToMain"
Cohesion: 0.08
Nodes (24): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+16 more)

### Community 102 - "ToWorker"
Cohesion: 0.08
Nodes (26): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+18 more)

### Community 103 - "src/ssh.rs"
Cohesion: 0.17
Nodes (21): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), files_log_in_by_themselves_with_the_command_of_the_tab(), forward_spec() (+13 more)

### Community 104 - "rail.rs"
Cohesion: 0.09
Nodes (8): HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list(), Turned, .NAME

### Community 105 - "surface.rs"
Cohesion: 0.19
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 106 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 107 - "Link"
Cohesion: 0.11
Nodes (5): Busy, Link, Login, again(), resolved()

### Community 108 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 109 - "Terminal"
Cohesion: 0.09
Nodes (6): Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 110 - "linux/shm.rs"
Cohesion: 0.15
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 111 - "rdp_of"
Cohesion: 0.14
Nodes (16): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), global_init() (+8 more)

### Community 112 - "find"
Cohesion: 0.22
Nodes (23): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+15 more)

### Community 113 - "preferences.rs"
Cohesion: 0.11
Nodes (15): accent_title(), APPEARANCE, BUTTONS, draw_look(), GENERAL, group(), page(), preset_title() (+7 more)

### Community 114 - "terminal_interface"
Cohesion: 0.19
Nodes (4): directory(), literal(), terminal_interface(), VteTerminal

### Community 115 - "TestRows"
Cohesion: 0.10
Nodes (4): combo(), KeyRow, switch(), TestRows

### Community 116 - "unix.rs"
Cohesion: 0.17
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 117 - ".go"
Cohesion: 0.14
Nodes (7): bind_row(), entry_icon(), is_parent(), now(), row_texts(), rows_show_sizes_of_files_and_dates_by_their_age(), Link

### Community 118 - "Inner"
Cohesion: 0.13
Nodes (7): add_keys(), BytesFn, call(), Callbacks, Inner, Pending, TitleFn

### Community 119 - "io.rs"
Cohesion: 0.15
Nodes (16): a_failing_command_tells_what_it_said(), answer(), apart(), block_on(), commands_succeed_fail_or_run_out_of_time(), enter(), Failure, Said (+8 more)

### Community 120 - "CliprdrClientContext"
Cohesion: 0.13
Nodes (12): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), on_channel_connected() (+4 more)

### Community 121 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 122 - "OpenSsh"
Cohesion: 0.12
Nodes (11): a_login_that_goes_into_the_background_ignores_the_hangup(), Errors, File, Terminal, jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving(), proxy_command() (+3 more)

### Community 123 - "Event"
Cohesion: 0.14
Nodes (16): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+8 more)

### Community 124 - "testdir.rs"
Cohesion: 0.15
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 125 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 126 - "settings.rs"
Cohesion: 0.09
Nodes (20): ACCENT, CLOSE_ENDED_TABS, CONNECTION_NOTICE, EDIT_SSH_CONFIG, HEADER, MAX_DIVIDER, MAX_FONT, SERVER_LOAD (+12 more)

### Community 127 - "pathbuf"
Cohesion: 0.13
Nodes (13): busy(), is_idle(), path(), resumed(), run_shut_down(), set_busy(), shut_down(), shut_down_slowly() (+5 more)

### Community 128 - "Control"
Cohesion: 0.18
Nodes (9): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, io_error() (+1 more)

### Community 129 - "Fake"
Cohesion: 0.24
Nodes (9): a_flood_does_not_starve_the_main_loop(), clipboard_requests_go_out_one_at_a_time(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit() (+1 more)

### Community 130 - "Event"
Cohesion: 0.12
Nodes (13): Event, Ask, AskDirect, LeftBehind, Progress, Finish, RemotePart, removed() (+5 more)

### Community 131 - "terminal_log.rs"
Cohesion: 0.16
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 132 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 133 - "rdp-worker-test.py"
Cohesion: 0.15
Nodes (5): short(), start(), facts(), main(), serve()

### Community 134 - "themes.rs"
Cohesion: 0.22
Nodes (18): create_private_dirs(), a_copy_is_a_new_file_that_reads_the_same(), Colors, colors_are_only_hex(), exists(), folder(), load(), MAX_FILES (+10 more)

### Community 135 - "load"
Cohesion: 0.33
Nodes (20): accent_and_news_are_kept(), decline_include(), editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), load(), problems(), rail_and_quick_connect_can_be_hidden() (+12 more)

### Community 136 - "Configuration files"
Cohesion: 0.10
Nodes (21): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/themes/NAME.toml (+13 more)

### Community 137 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 138 - "help.rs"
Cohesion: 0.18
Nodes (19): ALL, CERTIFICATES, EXPORT, FTP, IMPORT, INCLUDE, MULTIEXEC, PASSWORDS (+11 more)

### Community 139 - "Preferences"
Cohesion: 0.23
Nodes (8): Settings, Actions, Change, Preferences, changeable(), keys_problem(), same_keys(), Shortcut

### Community 140 - "local.rs"
Cohesion: 0.21
Nodes (7): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, mode(), path_of()

### Community 141 - "windows/ssh.rs"
Cohesion: 0.18
Nodes (9): Resolved, a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name() (+1 more)

### Community 142 - "chain.rs"
Cohesion: 0.22
Nodes (18): a_station_is_made_from_and_taken_into_its_parts(), CLOSED, countable(), first_wrong(), join(), last_through(), notice(), numeric_hosts_in_brackets_are_stations() (+10 more)

### Community 143 - "files/mod.rs"
Cohesion: 0.17
Nodes (13): write(), write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), is_replaceable() (+5 more)

### Community 144 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 145 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 146 - "Architecture"
Cohesion: 0.11
Nodes (18): Architecture, Clipboard, Configuration files, Crates, End of a worker, Messages, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`) (+10 more)

### Community 147 - "Found"
Cohesion: 0.20
Nodes (7): Found, config_question(), fill(), include_question(), numbered(), shown_path(), stamp()

### Community 148 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 149 - "TerminalColors"
Cohesion: 0.12
Nodes (14): TerminalColors, .BUILT_IN, Dark, Dracula, GruvboxDark, GruvboxLight, Light, Nord (+6 more)

### Community 150 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 151 - "Toolbar"
Cohesion: 0.16
Nodes (7): TOOLBARS, help_menu(), Item, menus(), Toolbar, tools_menu(), view_menu()

### Community 152 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 154 - "build-site.py"
Cohesion: 0.25
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 155 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 156 - "ipc.rs"
Cohesion: 0.26
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 157 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 158 - ".build"
Cohesion: 0.25
Nodes (6): beside(), block(), note(), noted(), switch(), with_info()

### Community 159 - "session.rs"
Cohesion: 0.15
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 160 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 161 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 162 - "proto.rs"
Cohesion: 0.17
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 163 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 164 - "Target"
Cohesion: 0.16
Nodes (8): command_with_config(), plain(), Target, target(), TargetError, Empty, Invalid, valid_targets()

### Community 165 - "check-pool-test.py"
Cohesion: 0.23
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 167 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 168 - ".drag_content"
Cohesion: 0.19
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 169 - "Opt"
Cohesion: 0.14
Nodes (13): Opt, Agent, .ALL, Command, Compression, Forwards, Host, Jump (+5 more)

### Community 171 - "Folder"
Cohesion: 0.23
Nodes (9): Host, clicked_of(), folder_names(), names_to(), row_of(), Selected, Folder, Host (+1 more)

### Community 173 - "NewSession"
Cohesion: 0.19
Nodes (3): TILES, NewSession, Serial

### Community 174 - ".send"
Cohesion: 0.22
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 175 - "gateway.rs"
Cohesion: 0.16
Nodes (9): a_free_port_is_free_and_another_than_one_in_use(), free_port(), HOST, KEYS, PORT, SESSION, taken(), TRIES (+1 more)

### Community 176 - "Gateway"
Cohesion: 0.20
Nodes (7): Failure, Refused, Target, Unreachable, Gateway, login_failure(), what_ssh_said_tells_the_failure_apart()

### Community 177 - "KeyKind"
Cohesion: 0.16
Nodes (12): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+4 more)

### Community 178 - "Settings"
Cohesion: 0.27
Nodes (10): chosen(), Preset, preset(), PRESETS, presets_set_three_values_and_are_recognized(), Scheme, Dark, Light (+2 more)

### Community 179 - "Accent"
Cohesion: 0.14
Nodes (13): Accent, .ALL, Blue, Green, Lotse, Orange, Pink, Purple (+5 more)

### Community 180 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 181 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 182 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 183 - "logins"
Cohesion: 0.19
Nodes (9): close(), Login, LOGINS, logins(), mark(), Purpose, Files, Tunnels (+1 more)

### Community 184 - "gettext"
Cohesion: 0.23
Nodes (11): DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), main(), CHANGES, dialog() (+3 more)

### Community 186 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 187 - "recent.rs"
Cohesion: 0.32
Nodes (12): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+4 more)

### Community 188 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 189 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 190 - "Handle"
Cohesion: 0.19
Nodes (3): Handle, ReadAt, WriteAt

### Community 192 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 193 - "Note"
Cohesion: 0.18
Nodes (9): Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, Swap, Moved (+1 more)

### Community 194 - "icon-sheet.py"
Cohesion: 0.26
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 195 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 196 - "connection_notice"
Cohesion: 0.23
Nodes (9): printable(), connection_notice(), Endpoint, frame(), jumps_from_settings(), one_line(), the_connection_notice_is_framed_and_printable(), the_endpoint_is_what_the_configuration_says() (+1 more)

### Community 197 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 198 - "The window"
Cohesion: 0.17
Nodes (12): First steps, Opening a session from the command line, Own colors of the terminals, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse (+4 more)

### Community 199 - "check_dialog"
Cohesion: 0.26
Nodes (4): check_dialog(), KeyDialog, kind_names(), show_public_key()

### Community 200 - "gdk"
Cohesion: 0.29
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 202 - ".spawn"
Cohesion: 0.24
Nodes (4): ending(), endings(), Worker, workers_are_watched_and_killed()

### Community 203 - ".refresh"
Cohesion: 0.23
Nodes (5): folder_paths(), Row, Heading, Node, store()

### Community 204 - ".take"
Cohesion: 0.45
Nodes (6): goes_on(), maybe_missing(), missing(), position(), Recording, rows_text()

### Community 205 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 206 - "Directory"
Cohesion: 0.22
Nodes (3): decode(), Directory, plain_absolute_paths_are_accepted()

### Community 207 - "README.md"
Cohesion: 0.24
Nodes (5): Later, Not planned, Platforms and distribution, Roadmap, Still to be checked

### Community 208 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 209 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 210 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 211 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 212 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 213 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 214 - "check_port"
Cohesion: 0.24
Nodes (11): Check, Ping, check_port(), ping_text(), Port, Failed, Open, Refused (+3 more)

### Community 215 - "Start"
Cohesion: 0.22
Nodes (6): Answer, Cancelled, Given, Late, first_answer(), Start

### Community 216 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 217 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 218 - "explain"
Cohesion: 0.24
Nodes (9): Broken, broken(), explain(), Fault, HostKey, Onward, Refused, Unknown (+1 more)

### Community 219 - ".from_table"
Cohesion: 0.27
Nodes (7): from_parts(), NotStation, station_ok(), gateways_are_read_written_and_checked(), gateways_cannot_reach_a_shell(), messages_name_the_gateway_or_the_station(), stations()

### Community 221 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 223 - "Canvas"
Cohesion: 0.20
Nodes (4): Canvas, .NAME, Draw, Resized

### Community 224 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 225 - "steps"
Cohesion: 0.33
Nodes (9): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+1 more)

### Community 226 - "with"
Cohesion: 0.22
Nodes (9): with, if-no-files-found, install, msystem, name, path, path-type, persist-credentials (+1 more)

### Community 227 - "button"
Cohesion: 0.25
Nodes (4): button(), info(), intro(), link()

### Community 228 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 230 - "Way"
Cohesion: 0.25
Nodes (5): arrows(), Way, AsInFile, Remove, Replace

### Community 231 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 232 - ".file"
Cohesion: 0.32
Nodes (5): Earlier, list_matches(), Place, Scope, Walk

### Community 233 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 234 - "serve_on"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), files_askpass()

### Community 235 - "github-release.py"
Cohesion: 0.36
Nodes (3): call(), main(), Stop

### Community 236 - "address"
Cohesion: 0.39
Nodes (7): address(), addresses_go_to_the_installed_pages_or_the_website(), installed_pages_open_at_their_heading(), launch(), launch_page(), not_opened(), open()

### Community 237 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 238 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 239 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 240 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 241 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 243 - "viewers.rs"
Cohesion: 0.47
Nodes (3): open_as_text(), show_in_folder(), system_program()

### Community 244 - "WindowButtons"
Cohesion: 0.33
Nodes (3): WindowButtons, All, System

### Community 245 - "State"
Cohesion: 0.33
Nodes (6): State, Command, Option, Sub, SubCommand, Text

### Community 246 - "Lotse and MobaXterm"
Cohesion: 0.33
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 247 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 248 - "The file browser"
Cohesion: 0.33
Nodes (6): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, The files of an RDP tab, Upload and download

### Community 249 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 250 - "Lotse"
Cohesion: 0.33
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 251 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 252 - "folder"
Cohesion: 0.67
Nodes (5): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own()

### Community 253 - "Answer"
Cohesion: 0.33
Nodes (6): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll

### Community 254 - "core/src/i18n.rs"
Cohesion: 0.70
Nodes (3): set_translator(), Translator, TRANSLATOR

### Community 255 - "Toolbar"
Cohesion: 0.40
Nodes (3): Toolbar, Compact, Large

### Community 256 - "drawn_in_colors"
Cohesion: 0.40
Nodes (4): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors()

### Community 257 - "every_topic_is_a_page_with_that_heading"
Cohesion: 0.40
Nodes (5): every_topic_is_a_page_with_that_heading(), headings(), pages(), slug(), slugs_are_those_of_python_markdown()

### Community 258 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 259 - "[1.5.2] - 2026-12-09"
Cohesion: 0.50
Nodes (4): [1.5.2] - 2026-12-09, Added, Changed, Fixed

### Community 260 - "[1.7.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.7.0] - 2026-12-10, Added, Changed, Fixed

### Community 262 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 263 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 264 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 268 - "[1.2.1] - 2026-12-03"
Cohesion: 0.67
Nodes (3): [1.2.1] - 2026-12-03, Changed, Fixed

### Community 269 - "[1.3.0] - 2026-12-03"
Cohesion: 0.67
Nodes (3): [1.3.0] - 2026-12-03, Added, Fixed

### Community 270 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 271 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 279 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **333 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+328 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2150 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **43 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `MainWindow`, `manage.rs`, `windows/line.rs`, `store.rs`, `tunnels.rs`, `RdpTab`, `window.rs`, `sessions.rs`, `NewSessionDialog`, `.join`, `mobaxterm.rs`, `forwards.rs`, `ImportDialog`, `TabStrip`, `TunnelEditor`, `paths`, `import.rs`, `plain.rs`, `TransferPanel`, `client.rs`, `FilesView`, `Split`, `SftpBrowser`, `windows/terminal.rs`, `carriers.rs`, `super`, `NewSession`, `ssh_config_edit.rs`, `theme.rs`, `exchange.rs`, `sftp_browser.rs`, `ExportDialog`, `transfers.rs`, `Error`, `ssh_config.rs`, `.new`, `new_session.rs`, `FtpTab`, `linux/ssh.rs`, `TunnelList`, `opened.rs`, `sidebar.rs`, `src/ftp.rs`, `ssh_file.rs`, `document.rs`, `src/helpers.rs`, `Inner`, `output.rs`, `.delete_selected`, `.take`, `.request`, `tree_actions.rs`, `TerminalView`, `Home`, `tab.rs`, `linux/terminal.rs`, `Run`, `toolbar.rs`, `StationList`, `dialogs.rs`, `linux/line.rs`, `src/askpass.rs`, `src/ssh.rs`, `rail.rs`, `.done`, `Link`, `preferences.rs`, `.go`, `core/src/askpass.rs`, `settings.rs`, `Control`, `Event`, `themes.rs`, `help.rs`, `Preferences`, `local.rs`, `windows/ssh.rs`, `chain.rs`, `Found`, `Toolbar`, `.build`, `server_load.rs`, `Band`, `gateway.rs`, `Note`, `check_dialog`, `.refresh`, `.take`, `Shown`, `check_port`, `Start`, `.ask_convert`, `button`, `address`, `.ask_keys`?**
  _High betweenness centrality (0.245) - this node is a cross-community bridge._
- **Are the 275 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 275 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _333 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `MainWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.05420353982300885 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `Fake`, `worker.rs`, `Event`, `README.md`, `vnc.rs`, `rdp/remote.rs`, `tab.rs`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.074002574002574 - nodes in this community are weakly interconnected._
- **Why does `SftpBrowser` connect `SftpBrowser` to `MainWindow`, `sftp_browser.rs`, `the_sidebar_changes_the_server_only_when_asked`, `window.rs`, `.drag_content`, `local.rs`, `FtpTab`, `.delete_selected`, `.go`, `FilesView`, `super`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
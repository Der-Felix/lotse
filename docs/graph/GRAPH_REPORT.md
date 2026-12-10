# Graph Report - lotse  (2026-12-10)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.6.0.

## Corpus Check
- 198 files · ~465,842 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6587 nodes · 16442 edges · 291 communities (242 shown, 49 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1039 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- MainWindow
- window.rs
- gettext
- icons.rs
- tunnels.rs
- windows/shm.rs
- manage.rs
- gettext
- client.rs
- sessions.rs
- run_with_ssh
- windows/line.rs
- store.rs
- NewSessionDialog
- TransferPanel
- super
- Error
- TunnelEditor
- src/ssh.rs
- TabStrip
- windows/rdp.rs
- vnc.rs
- src/ftp.rs
- exchange.rs
- SftpBrowser
- forwards.rs
- windows/terminal.rs
- import.rs
- .new
- sftp_browser.rs
- TunnelList
- ffi.rs
- transfers.rs
- ssh_file.rs
- ssh_config_edit.rs
- Channel
- RdpTab
- Status
- shim.c
- scancodes.rs
- linux/ssh.rs
- linux/rdp.rs
- rdp/remote.rs
- rdp-test-server.c
- document.rs
- update
- opened.rs
- NewSession
- watch.rs
- new_session.rs
- plain.rs
- vnc.c
- transfer.rs
- platform/mod.rs
- Inner
- output.rs
- core/src/ftp.rs
- ssh_config.rs
- Event
- src/remote.rs
- telnet.rs
- Milestone 5: design round (branch m5-design, from m4-complete)
- Home
- chain.rs
- Gateway
- clipboard.rs
- tree_actions.rs
- masters.rs
- FtpTab
- settings.rs
- worker.rs
- ExportDialog
- SessionList
- .request
- rdp_of
- profile.rs
- the_sidebar_opens_files_and_writes_back_only_when_asked
- ImportDialog
- linux/line.rs
- Run
- TerminalView
- io.rs
- check-pool.py
- Command
- known.rs
- help.rs
- carriers.rs
- telnet_and_serial_tabs_talk_to_socat
- Control
- Inner
- StationList
- Session
- Split
- linux/terminal.rs
- Link
- terminal_interface
- src/askpass.rs
- .done
- run
- RemoteView
- button
- Changelog
- dib.rs
- ToWorker
- TerminalColors
- surface.rs
- NewSession
- src/helpers.rs
- dialogs.rs
- Opt
- sidebar.rs
- rdp-worker-test.py
- Secret
- windows/keyring.rs
- FilesView
- env
- Terminal
- core/src/askpass.rs
- unix.rs
- Paths
- ToMain
- Canvas
- Fake
- Event
- terminal_log.rs
- testdir.rs
- build.rs
- Icon
- linux
- .build
- Serial
- tab.rs
- Configuration files
- WinTerminal
- core/src/helpers.rs
- path
- session.rs
- .open_ftp
- telnet
- CliprdrClientContext
- windows/ssh.rs
- windows.rs
- Launcher
- Porting Lotse to macOS and Windows
- TerminalSettings
- with
- ssh_masters.rs
- Plan
- none.rs
- proto.rs
- ClipMode
- build-site.py
- vendor-finish.py
- Form
- folds.rs
- palette.rs
- fs
- files/mod.rs
- write
- .decode
- server_load.rs
- Found
- .send
- Widget
- Added
- .drag_content
- KeyKind
- import_dialog.rs
- Found
- theme.rs
- check-pool-test.py
- extras.rs
- recent.rs
- Lotse UI design
- Clicked
- widgets.rs
- .github/workflows/ci.yml
- remote_ops.rs
- Ending
- UINT
- stdio
- Releasing Lotse
- index.md
- RDP
- Suggestions
- Chooser
- RemoteFiles
- .take
- Conn
- page.rs
- Decisions (nightly-m1)
- check_dialog
- .ask_convert
- make_key
- Band
- Turned
- .setup_menu
- icon-sheet.py
- Lotse
- Directory
- README.md
- Architecture
- Packaging and delivery
- The window
- Guides
- windows
- keys.rs
- ui-test.sh
- respond
- button
- the_sidebar_changes_the_server_only_when_asked
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Writer
- 11. Planned crate structure
- serve_on
- check_port
- .new
- .spawn
- .new
- github-release.py
- LinuxPaths
- clipboard_requests_go_out_one_at_a_time
- Milestone 1
- ftp_tab.rs
- Candidate
- Button
- RDP: channel between main process and worker
- Troubleshooting
- tunnels.md
- Shown
- Lotse and MobaXterm
- Installation
- Security
- linux
- Format
- first_answer
- Choice
- .with_c_str
- Contributing
- The file browser
- MultiExec
- SSH sessions
- drawn_in_colors
- release.sh
- run
- folder
- row_of
- .for_selected
- has_text
- [1.4.0] - 2026-12-04
- [1.5.0] - 2026-12-08
- [1.6.0] - 2026-12-10
- Request
- Rect
- on
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- open
- build_sidebar
- Fault
- Policy
- Lotse
- Known limits
- Keyboard shortcuts
- main
- check-public.sh
- code-map.sh
- EnterError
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
1. `gettext()` - 317 edges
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

## Communities (291 total, 49 thin omitted)

### Community 0 - "MainWindow"
Cohesion: 0.05
Nodes (18): log_levels(), ssh(), add(), end(), idle(), duration_text(), endpoint_parts(), explain_way() (+10 more)

### Community 1 - "window.rs"
Cohesion: 0.07
Nodes (81): a_click_beside_a_dialog_closes_it_unless_it_was_changed(), a_session_ends_well_by_its_exit_code(), answer(), answer_question(), broken_rdp_profile_is_not_opened(), CHECK_INTERVAL, CHECK_TIME, CONNECT_OPTION (+73 more)

### Community 2 - "gettext"
Cohesion: 0.04
Nodes (39): prepare_folder(), DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), read(), main() (+31 more)

### Community 3 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 4 - "tunnels.rs"
Cohesion: 0.06
Nodes (61): a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use() (+53 more)

### Community 5 - "windows/shm.rs"
Cohesion: 0.05
Nodes (29): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+21 more)

### Community 6 - "manage.rs"
Cohesion: 0.09
Nodes (58): bad_folder(), carry_out(), check_followers(), create_folder(), delete(), delete_config_host(), delete_folder(), duplicate() (+50 more)

### Community 7 - "gettext"
Cohesion: 0.07
Nodes (62): gettext(), a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number, Text, arguments() (+54 more)

### Community 8 - "client.rs"
Cohesion: 0.05
Nodes (22): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, attributes(), Client, connect(), files_of_a_real_server(), Handle (+14 more)

### Community 9 - "sessions.rs"
Cohesion: 0.08
Nodes (49): Step, At, Key, walk(), problems_name_file_and_line(), bad_entries_are_reported(), contains(), control_characters_never_reach_the_tree() (+41 more)

### Community 10 - "run_with_ssh"
Cohesion: 0.09
Nodes (59): wait_until_idle(), capture(), close_tab(), control_sockets(), echo_server(), IconSet, Adwaita, Breeze (+51 more)

### Community 11 - "windows/line.rs"
Cohesion: 0.03
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 12 - "store.rs"
Cohesion: 0.09
Nodes (53): set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user(), changed_file_is_not_replaced(), create(), existing_configuration_is_backed_up_and_kept(), files_that_cannot_be_replaced_safely_are_left_alone() (+45 more)

### Community 13 - "NewSessionDialog"
Cohesion: 0.04
Nodes (3): choice(), entry(), NewSessionDialog

### Community 14 - "TransferPanel"
Cohesion: 0.06
Nodes (18): Speed, speed_is_measured_over_the_last_seconds(), .SPAN, column(), Active, ActiveRow, collect_texts(), Finished (+10 more)

### Community 15 - "super"
Cohesion: 0.06
Nodes (23): Outcome, report_text(), the_report_names_the_number_left_out_first(), DEFAULT_DIVIDER, SETTLE, listens(), login_command(), own_login_command() (+15 more)

### Community 16 - "Error"
Cohesion: 0.07
Nodes (22): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of(), Client, Ftp (+14 more)

### Community 17 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 18 - "src/ssh.rs"
Cohesion: 0.08
Nodes (39): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), command_with_config(), commands_on_a_shared_connection_cannot_connect_by_themselves(), printable() (+31 more)

### Community 19 - "TabStrip"
Cohesion: 0.08
Nodes (21): HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_icon(), kind_image(), Local (+13 more)

### Community 20 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (10): ending(), endings(), harden(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis() (+2 more)

### Community 21 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 22 - "src/ftp.rs"
Cohesion: 0.07
Nodes (28): ANONYMOUS_PASSWORD, fingerprint(), folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS (+20 more)

### Community 23 - "exchange.rs"
Cohesion: 0.09
Nodes (34): candidate(), Chosen, describe(), Entry, entry_of(), export(), export_mobaxterm(), export_page() (+26 more)

### Community 25 - "forwards.rs"
Cohesion: 0.11
Nodes (38): Tunnel, release(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask(), Busy (+30 more)

### Community 26 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (16): end_all(), Child, exit_code(), full_path(), Listener, literal(), mouse_report(), Note (+8 more)

### Community 27 - "import.rs"
Cohesion: 0.11
Nodes (32): entries(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole(), apply(), conflicts(), everything() (+24 more)

### Community 28 - ".new"
Cohesion: 0.11
Nodes (23): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), control_names(), design_elements_work_together(), dialogs_explain_themselves(), hosts_and_quick_connect_start_ssh() (+15 more)

### Community 29 - "sftp_browser.rs"
Cohesion: 0.06
Nodes (23): SortKey, Modified, Name, Size, bind_row(), delete_question(), DRAG_KEPT, FileActivated (+15 more)

### Community 30 - "TunnelList"
Cohesion: 0.09
Nodes (10): forget_jumps(), jumps(), learn_jumps(), notes(), problem(), title(), version(), Row (+2 more)

### Community 31 - "ffi.rs"
Cohesion: 0.08
Nodes (40): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+32 more)

### Community 32 - "transfers.rs"
Cohesion: 0.10
Nodes (35): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_hidden_name_stays_within_255_bytes(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below() (+27 more)

### Community 33 - "ssh_file.rs"
Cohesion: 0.09
Nodes (40): full_path(), plan_folders(), a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT (+32 more)

### Community 34 - "ssh_config_edit.rs"
Cohesion: 0.13
Nodes (40): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+32 more)

### Community 35 - "Channel"
Cohesion: 0.11
Nodes (17): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+9 more)

### Community 37 - "Status"
Cohesion: 0.05
Nodes (43): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+35 more)

### Community 38 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), forget_password(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events() (+21 more)

### Community 39 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 40 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 41 - "linux/rdp.rs"
Cohesion: 0.09
Nodes (12): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+4 more)

### Community 42 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 43 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (12): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+4 more)

### Community 44 - "document.rs"
Cohesion: 0.11
Nodes (24): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+16 more)

### Community 45 - "update"
Cohesion: 0.19
Nodes (31): a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), every_name_of_a_host_line_is_its_session(), extras_are_kept_for_every_kind(), folders_get_and_lose_a_symbol() (+23 more)

### Community 46 - "opened.rs"
Cohesion: 0.11
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 47 - "NewSession"
Cohesion: 0.07
Nodes (31): Field, Command, Comment, Device, Domain, Folder, Gateway, Host (+23 more)

### Community 48 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 49 - "new_session.rs"
Cohesion: 0.06
Nodes (20): ADVANCED, BOOKMARK, CLIP_MODES, config_problem(), DATA_BITS, EXAMPLE_DEVICE, folder_text(), HOST_LINE (+12 more)

### Community 50 - "plain.rs"
Cohesion: 0.10
Nodes (23): plain_of(), addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), FTP_PORT (+15 more)

### Community 51 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 52 - "transfer.rs"
Cohesion: 0.12
Nodes (19): block_on(), a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending (+11 more)

### Community 53 - "platform/mod.rs"
Cohesion: 0.07
Nodes (8): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start(), open_as_text(), show_in_folder(), system_program()

### Community 54 - "Inner"
Cohesion: 0.12
Nodes (10): add_keys(), add_mouse(), BytesFn, call(), Callbacks, create_terminal(), Inner, Pending (+2 more)

### Community 55 - "output.rs"
Cohesion: 0.16
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 56 - "core/src/ftp.rs"
Cohesion: 0.11
Nodes (27): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+19 more)

### Community 57 - "ssh_config.rs"
Cohesion: 0.12
Nodes (28): admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported(), includes() (+20 more)

### Community 58 - "Event"
Cohesion: 0.07
Nodes (24): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll, Event, Ask (+16 more)

### Community 59 - "src/remote.rs"
Cohesion: 0.10
Nodes (31): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+23 more)

### Community 60 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 61 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.08
Nodes (27): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Milestone 5: design round (branch m5-design, from m4-complete), MultiExec: help, quieter marks, tiles; the keyboard after a click in the tree (2026-12-09), Opening files of a server on Windows, ssh by its path, names of devices (2026-12-10), Ping in the CI (2026-12-09) (+19 more)

### Community 62 - "Home"
Cohesion: 0.09
Nodes (9): Home, tile(), bind_row(), host_icon(), host_kind(), setup_row(), tab_kind(), kind_name() (+1 more)

### Community 63 - "chain.rs"
Cohesion: 0.13
Nodes (31): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), Fault (+23 more)

### Community 64 - "Gateway"
Cohesion: 0.10
Nodes (20): a_free_port_is_free_and_another_than_one_in_use(), Failure, Refused, Target, Unreachable, free_port(), Gateway, gateways_are_read_written_and_checked() (+12 more)

### Community 65 - "clipboard.rs"
Cohesion: 0.10
Nodes (13): Pending, PendingImage, PNG, RemoteContent, .NAME, Request, Source, Source<T> (+5 more)

### Community 66 - "tree_actions.rs"
Cohesion: 0.15
Nodes (24): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+16 more)

### Community 67 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 68 - "FtpTab"
Cohesion: 0.14
Nodes (5): Ftp, FtpTab, live(), place(), passwords()

### Community 69 - "settings.rs"
Cohesion: 0.17
Nodes (30): CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), HEADER (+22 more)

### Community 70 - "worker.rs"
Cohesion: 0.12
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 71 - "ExportDialog"
Cohesion: 0.10
Nodes (3): Done, ExportDialog, session_row()

### Community 72 - "SessionList"
Cohesion: 0.10
Nodes (4): OpenHosts, SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 73 - ".request"
Cohesion: 0.11
Nodes (24): also_named(), Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder (+16 more)

### Community 74 - "rdp_of"
Cohesion: 0.11
Nodes (20): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), global_init() (+12 more)

### Community 75 - "profile.rs"
Cohesion: 0.14
Nodes (18): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+10 more)

### Community 76 - "the_sidebar_opens_files_and_writes_back_only_when_asked"
Cohesion: 0.17
Nodes (17): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), press() (+9 more)

### Community 77 - "ImportDialog"
Cohesion: 0.12
Nodes (4): Report, ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced(), kinds_taken_names_and_a_report_that_can_be_copied()

### Community 78 - "linux/line.rs"
Cohesion: 0.12
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 79 - "Run"
Cohesion: 0.16
Nodes (14): create_part(), local_folder(), Note, Mode, OldNotRemoved, Owner, OwnerUnknown, Part (+6 more)

### Community 81 - "io.rs"
Cohesion: 0.10
Nodes (20): set_translator(), Translator, TRANSLATOR, alive(), log_in(), a_failing_command_tells_what_it_said(), answer(), apart() (+12 more)

### Community 82 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 83 - "Command"
Cohesion: 0.10
Nodes (14): Command, a_login_that_goes_into_the_background_ignores_the_hangup(), Errors, File, Terminal, jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving() (+6 more)

### Community 84 - "known.rs"
Cohesion: 0.16
Nodes (24): accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER, hosts_without_regard_to_case() (+16 more)

### Community 85 - "help.rs"
Cohesion: 0.13
Nodes (27): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT, FTP, headings() (+19 more)

### Community 86 - "carriers.rs"
Cohesion: 0.11
Nodes (20): environment(), askpass_program(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines() (+12 more)

### Community 87 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.10
Nodes (5): Counterpart, LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat(), Xvnc

### Community 88 - "Control"
Cohesion: 0.14
Nodes (11): Reply, Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control (+3 more)

### Community 89 - "Inner"
Cohesion: 0.12
Nodes (6): folder_names(), folder_paths(), Inner, is_heading(), LoadedHandler, RequestHandler

### Community 91 - "Session"
Cohesion: 0.17
Nodes (3): find(), program(), Session

### Community 93 - "linux/terminal.rs"
Cohesion: 0.14
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), create_terminal(), end_group(), exit_code(), font(), press_key() (+10 more)

### Community 94 - "Link"
Cohesion: 0.11
Nodes (5): Busy, Link, Login, again(), resolved()

### Community 95 - "terminal_interface"
Cohesion: 0.18
Nodes (4): directory(), literal(), terminal_interface(), VteTerminal

### Community 96 - "src/askpass.rs"
Cohesion: 0.10
Nodes (17): BINDING, exchange(), helper_main(), left_by(), Login, LOGINS, only_what_ended_runs_left_is_taken_away(), open_pipe() (+9 more)

### Community 97 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 98 - "run"
Cohesion: 0.22
Nodes (4): run(), entry_icon(), is_parent(), Link

### Community 99 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 100 - "button"
Cohesion: 0.14
Nodes (4): button(), content(), set_text(), toggle()

### Community 101 - "Changelog"
Cohesion: 0.08
Nodes (24): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, [1.5.2] - 2026-12-09, Added (+16 more)

### Community 102 - "dib.rs"
Cohesion: 0.15
Nodes (23): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+15 more)

### Community 103 - "ToWorker"
Cohesion: 0.08
Nodes (25): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+17 more)

### Community 104 - "TerminalColors"
Cohesion: 0.08
Nodes (16): Scheme, Dark, Light, System, TerminalColors, .ALL, Dark, Light (+8 more)

### Community 105 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 106 - "NewSession"
Cohesion: 0.17
Nodes (3): fill(), include_question(), NewSession

### Community 107 - "src/helpers.rs"
Cohesion: 0.13
Nodes (16): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), first_line(), KEYGEN_TIME, output(), ping() (+8 more)

### Community 108 - "dialogs.rs"
Cohesion: 0.12
Nodes (15): layouts(), windows_layout(), certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login() (+7 more)

### Community 109 - "Opt"
Cohesion: 0.09
Nodes (20): Change, Forwards, Set, changes(), Opt, Agent, .ALL, Command (+12 more)

### Community 110 - "sidebar.rs"
Cohesion: 0.10
Nodes (11): chosen_symbol(), KEYBOARD_TO_TREE, Parts, parts(), Row, Heading, Node, store() (+3 more)

### Community 111 - "rdp-worker-test.py"
Cohesion: 0.14
Nodes (5): short(), start(), facts(), main(), serve()

### Community 112 - "Secret"
Cohesion: 0.18
Nodes (11): Passwords, Secret, Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store(), PASSWORD_MAX (+3 more)

### Community 113 - "windows/keyring.rs"
Cohesion: 0.17
Nodes (12): Account, account(), credentials_are_stored_and_found(), escape(), Keyring, kind(), lookup(), names_are_unambiguous() (+4 more)

### Community 114 - "FilesView"
Cohesion: 0.17
Nodes (4): arrow(), DividerMoved, FilesView, two_columns_move_files_both_ways()

### Community 115 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 116 - "Terminal"
Cohesion: 0.10
Nodes (5): Source, Primary, Terminal, TitleChanged, Typed

### Community 117 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 118 - "unix.rs"
Cohesion: 0.19
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 119 - "Paths"
Cohesion: 0.15
Nodes (5): Paths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 120 - "ToMain"
Cohesion: 0.09
Nodes (22): Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData, ClipboardImage (+14 more)

### Community 121 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 122 - "Fake"
Cohesion: 0.23
Nodes (8): a_flood_does_not_starve_the_main_loop(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit(), violations_end_the_worker()

### Community 123 - "Event"
Cohesion: 0.14
Nodes (15): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+7 more)

### Community 124 - "terminal_log.rs"
Cohesion: 0.16
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 125 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 126 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 127 - "Icon"
Cohesion: 0.14
Nodes (13): Extras, Icon, .ALL, Container, Database, Linux, Network, Star (+5 more)

### Community 128 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 129 - ".build"
Cohesion: 0.16
Nodes (10): beside(), block(), chooser(), note(), noted(), tile(), tile_texts(), with_info() (+2 more)

### Community 130 - "Serial"
Cohesion: 0.14
Nodes (11): Flow, .ALL, Hardware, None, Software, Parity, .ALL, Even (+3 more)

### Community 131 - "tab.rs"
Cohesion: 0.13
Nodes (8): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), READ_TIMEOUT, RESIZE_DELAY

### Community 132 - "Configuration files"
Cohesion: 0.10
Nodes (20): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/tunnels.toml (+12 more)

### Community 134 - "core/src/helpers.rs"
Cohesion: 0.20
Nodes (17): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+9 more)

### Community 135 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 136 - "session.rs"
Cohesion: 0.13
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 137 - ".open_ftp"
Cohesion: 0.13
Nodes (9): Settings, wrap(), apply_scheme(), ftp_label(), kind_scheme(), load_wanted(), the_server_load_is_shown_as_the_session_and_settings_say(), titles_are_unique() (+1 more)

### Community 138 - "telnet"
Cohesion: 0.15
Nodes (14): Escape, None, Sequence, Single, Started, Line, main(), other_arguments_are_not_for_this() (+6 more)

### Community 139 - "CliprdrClientContext"
Cohesion: 0.18
Nodes (9): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), send_data() (+1 more)

### Community 140 - "windows/ssh.rs"
Cohesion: 0.19
Nodes (8): a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name(), wait()

### Community 141 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 142 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 143 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 144 - "TerminalSettings"
Cohesion: 0.16
Nodes (3): color_names(), font_dialog(), TerminalSettings

### Community 145 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 147 - "ssh_masters.rs"
Cohesion: 0.18
Nodes (13): busy(), is_idle(), path(), resumed(), run_shut_down(), set_busy(), shut_down(), shut_down_slowly() (+5 more)

### Community 148 - "Plan"
Cohesion: 0.24
Nodes (9): a_plan_is_limited_in_steps_and_bytes(), local(), Pair, Plan, Step, Get, LocalFolder, Put (+1 more)

### Community 149 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 150 - "proto.rs"
Cohesion: 0.15
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 151 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 152 - "build-site.py"
Cohesion: 0.25
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 153 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 154 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 155 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 156 - "palette.rs"
Cohesion: 0.27
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 157 - "fs"
Cohesion: 0.17
Nodes (9): expand(), host_patterns_know_no_sets(), matches(), wildcards(), Earlier, list_matches(), Place, Scope (+1 more)

### Community 158 - "files/mod.rs"
Cohesion: 0.20
Nodes (9): Access, .PRIVATE, create_new(), create_private_dir(), is_private(), is_replaceable(), no_follow(), set_access() (+1 more)

### Community 159 - "write"
Cohesion: 0.14
Nodes (16): open_without_blocking(), backup_path(), Lock, Foreign, Includes, Names, NotText, Off (+8 more)

### Community 161 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 162 - "Found"
Cohesion: 0.25
Nodes (12): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, Plan (+4 more)

### Community 164 - "Widget"
Cohesion: 0.15
Nodes (13): bad_symbols(), buttons_without_text(), capture_widget(), carries_action(), drawn_pixels(), find_below(), find_widget(), painted() (+5 more)

### Community 165 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 166 - ".drag_content"
Cohesion: 0.17
Nodes (8): clear_drag_cache(), drag_base(), drag_folder(), Fetch, Done, Idle, Running, FetchGuard

### Community 167 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 168 - "import_dialog.rs"
Cohesion: 0.19
Nodes (8): KINDS, MAX_FILE, remarks(), report_text(), summary(), tab_kind(), WAYS, ONLY_IN_LOTSE

### Community 169 - "Found"
Cohesion: 0.17
Nodes (10): close(), Found, login_of(), logins(), mark(), parent_of(), Purpose, Files (+2 more)

### Community 170 - "theme.rs"
Cohesion: 0.20
Nodes (13): watch_theme(), CSS, every_scheme_is_complete_and_readable(), ICONS, install(), LIGHT, Scheme16, SOLARIZED (+5 more)

### Community 171 - "check-pool-test.py"
Cohesion: 0.23
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 172 - "extras.rs"
Cohesion: 0.14
Nodes (10): COMMENT, ICON, MAX_COMMENT, MAX_MOBAXTERM_ICON, MAX_PATH, MOBAXTERM_ICON, RECORD_TO, TERMINAL_COLORS (+2 more)

### Community 173 - "recent.rs"
Cohesion: 0.30
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 174 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 175 - "Clicked"
Cohesion: 0.25
Nodes (8): Clicked, Folder, Host, Hosts, Nothing, clicked_of(), names_to(), row_of()

### Community 176 - "widgets.rs"
Cohesion: 0.25
Nodes (9): add_beside(), BESIDE, close_beside(), close_beside_unchanged(), is_beside(), report_dialog(), report_of(), SAVED_AT_ONCE (+1 more)

### Community 177 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 178 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 179 - "Ending"
Cohesion: 0.17
Nodes (5): Ending, Crashed, Exited, Received, command_line_connects_by_name()

### Community 180 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 181 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 182 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 184 - "RDP"
Cohesion: 0.15
Nodes (13): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+5 more)

### Community 187 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 188 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 190 - "page.rs"
Cohesion: 0.30
Nodes (11): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+3 more)

### Community 191 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 192 - "check_dialog"
Cohesion: 0.26
Nodes (4): check_dialog(), KeyDialog, kind_names(), show_public_key()

### Community 194 - "make_key"
Cohesion: 0.23
Nodes (8): exists(), keys_are_linked_into_place_and_never_replace_a_file(), keys_are_made_with_the_passphrase_from_a_pipe(), make_key(), opens_without_passphrase(), passphrase_problem(), Scratch, mode()

### Community 197 - ".setup_menu"
Cohesion: 0.27
Nodes (4): change_ways(), folder_menu(), host_menu(), hosts_menu()

### Community 198 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 199 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 200 - "Directory"
Cohesion: 0.22
Nodes (3): decode(), Directory, plain_absolute_paths_are_accepted()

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

### Community 207 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 208 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 209 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 210 - "button"
Cohesion: 0.22
Nodes (5): button(), button_in(), info(), intro(), topic_in()

### Community 212 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 213 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 215 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 216 - "serve_on"
Cohesion: 0.24
Nodes (8): bind(), Listener, pipe_server(), receive(), remove_left(), serve_on(), serving(), show_next()

### Community 217 - "check_port"
Cohesion: 0.24
Nodes (9): Check, Ping, check_port(), Port, Failed, Open, Refused, Silent (+1 more)

### Community 218 - ".new"
Cohesion: 0.31
Nodes (3): Source, Lotse, MobaXterm

### Community 220 - ".new"
Cohesion: 0.36
Nodes (6): console_modes(), input_mode(), mode_of(), output_mode(), Own, take_console()

### Community 221 - "github-release.py"
Cohesion: 0.31
Nodes (3): call(), main(), Stop

### Community 223 - "clipboard_requests_go_out_one_at_a_time"
Cohesion: 0.31
Nodes (4): clipboard_requests_go_out_one_at_a_time(), Kind, Image, Text

### Community 224 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 225 - "ftp_tab.rs"
Cohesion: 0.25
Nodes (4): State, Connected, Connecting, Stopped

### Community 226 - "Candidate"
Cohesion: 0.32
Nodes (5): Candidate, Way, AsInFile, Remove, Replace

### Community 227 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 228 - "RDP: channel between main process and worker"
Cohesion: 0.25
Nodes (8): Clipboard, End of a worker, Messages, Pixel buffers, Questions, RDP: channel between main process and worker, The release handshake, Transport

### Community 229 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 230 - "tunnels.md"
Cohesion: 0.25
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 232 - "Lotse and MobaXterm"
Cohesion: 0.29
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 233 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 234 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 235 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 236 - "Format"
Cohesion: 0.29
Nodes (5): Format, .ALL, Html, Lotse, MobaXterm

### Community 237 - "first_answer"
Cohesion: 0.38
Nodes (5): Answer, Cancelled, Given, Late, first_answer()

### Community 238 - "Choice"
Cohesion: 0.33
Nodes (5): Choice, Rename, Replace, Skip, CHOICES

### Community 240 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 241 - "The file browser"
Cohesion: 0.33
Nodes (5): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, Upload and download

### Community 242 - "MultiExec"
Cohesion: 0.33
Nodes (6): All at once, Limits, MultiExec, Pasting, Turning it off, Turning it on

### Community 243 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 244 - "drawn_in_colors"
Cohesion: 0.33
Nodes (5): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors(), pixel()

### Community 245 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 246 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 247 - "folder"
Cohesion: 0.67
Nodes (5): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own()

### Community 249 - ".for_selected"
Cohesion: 0.40
Nodes (5): Tool, Folder, FolderSymbol, Ping, Port

### Community 250 - "has_text"
Cohesion: 0.50
Nodes (3): has_image(), has_text(), Clipboard

### Community 251 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 252 - "[1.5.0] - 2026-12-08"
Cohesion: 0.50
Nodes (4): [1.5.0] - 2026-12-08, Added, Changed, Fixed

### Community 253 - "[1.6.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.6.0] - 2026-12-10, Added, Fixed, Security

### Community 256 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 257 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 258 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 260 - "open"
Cohesion: 0.83
Nodes (3): launch(), not_opened(), open()

### Community 262 - "build_sidebar"
Cohesion: 0.50
Nodes (3): tools(), tools_list(), build_sidebar()

### Community 263 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 264 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 266 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 267 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 273 - "EnterError"
Cohesion: 0.67
Nodes (3): EnterError, NoChannel, Unprotected

### Community 274 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **308 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+303 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2034 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **49 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `MainWindow`, `window.rs`, `tunnels.rs`, `manage.rs`, `gettext`, `client.rs`, `sessions.rs`, `windows/line.rs`, `store.rs`, `NewSessionDialog`, `TransferPanel`, `super`, `Error`, `TunnelEditor`, `src/ssh.rs`, `TabStrip`, `src/ftp.rs`, `exchange.rs`, `SftpBrowser`, `forwards.rs`, `windows/terminal.rs`, `import.rs`, `.new`, `sftp_browser.rs`, `TunnelList`, `transfers.rs`, `ssh_file.rs`, `ssh_config_edit.rs`, `RdpTab`, `linux/ssh.rs`, `document.rs`, `opened.rs`, `new_session.rs`, `plain.rs`, `output.rs`, `ssh_config.rs`, `Event`, `Home`, `chain.rs`, `Gateway`, `tree_actions.rs`, `FtpTab`, `settings.rs`, `ExportDialog`, `SessionList`, `ImportDialog`, `linux/line.rs`, `Run`, `TerminalView`, `io.rs`, `help.rs`, `carriers.rs`, `telnet_and_serial_tabs_talk_to_socat`, `Control`, `Inner`, `StationList`, `Split`, `linux/terminal.rs`, `Link`, `src/askpass.rs`, `.done`, `run`, `button`, `NewSession`, `src/helpers.rs`, `dialogs.rs`, `sidebar.rs`, `FilesView`, `core/src/askpass.rs`, `.build`, `tab.rs`, `telnet`, `windows/ssh.rs`, `TerminalSettings`, `.on_event`, `server_load.rs`, `.send`, `import_dialog.rs`, `widgets.rs`, `remote_ops.rs`, `.take`, `page.rs`, `check_dialog`, `.ask_convert`, `make_key`, `Band`, `.setup_menu`, `button`, `check_port`, `.new`, `ftp_tab.rs`, `Shown`, `row_of`, `.for_selected`, `open`, `build_sidebar`?**
  _High betweenness centrality (0.222) - this node is a cross-community bridge._
- **Are the 251 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 251 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _308 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `MainWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.05368671423717295 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `tab.rs`, `worker.rs`, `README.md`, `rdp/remote.rs`, `vnc.rs`, `Fake`, `Event`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07023411371237458 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `MainWindow`, `.ask_convert`, `.build`, `gettext`, `tree_actions.rs`, `StationList`, `window.rs`, `SessionList`, `Found`, `NewSession`, `new_session.rs`, `forwards.rs`, `Form`, `TunnelList`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._
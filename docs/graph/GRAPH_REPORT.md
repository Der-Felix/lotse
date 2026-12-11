# Graph Report - lotse  (2026-12-11)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.7.1.

## Corpus Check
- 202 files · ~477,895 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6713 nodes · 16743 edges · 276 communities (230 shown, 46 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1069 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- NewSessionDialog
- gettext
- window.rs
- manage.rs
- settle
- carriers.rs
- icons.rs
- RdpTab
- store.rs
- chain.rs
- mobaxterm.rs
- tunnels.rs
- linux/ssh.rs
- Error
- import.rs
- sessions.rs
- TunnelEditor
- windows/line.rs
- plain.rs
- windows/rdp.rs
- src/ssh.rs
- forwards.rs
- vnc.rs
- src/ftp.rs
- Secret
- TabStrip
- SftpBrowser
- sftp_browser.rs
- windows/terminal.rs
- TunnelList
- NewSession
- ffi.rs
- transfers.rs
- exchange.rs
- ExportDialog
- Channel
- Status
- shim.c
- profile.rs
- ssh_config_edit.rs
- ssh_file.rs
- scancodes.rs
- opened.rs
- help.rs
- rdp/remote.rs
- rdp-test-server.c
- settings.rs
- ssh_config.rs
- ImportDialog
- Opt
- clipboard.rs
- watch.rs
- vnc.c
- Client
- Milestone 5: design round (branch m5-design, from m4-complete)
- TransferPanel
- pathbuf
- SessionList
- Question
- transfer.rs
- platform/mod.rs
- document.rs
- core/src/ftp.rs
- src/remote.rs
- telnet.rs
- sidebar.rs
- worker.rs
- tree_actions.rs
- Changelog
- output.rs
- FtpTab
- WinTerminal
- masters.rs
- transfer_panel.rs
- windows/shm.rs
- the_sidebar_changes_the_server_only_when_asked
- rdp_of
- Terminal
- FilesView
- linux/line.rs
- Run
- TerminalView
- palette.rs
- prelude
- linux/rdp.rs
- terminal_interface
- src/askpass.rs
- check-pool.py
- client.rs
- write
- Control
- StationList
- toolbar.rs
- Split
- known.rs
- Inner
- linux/terminal.rs
- Session
- ftp_tab.rs
- rail.rs
- import_dialog.rs
- .done
- RemoteView
- rc
- dib.rs
- ToWorker
- TerminalColors
- surface.rs
- theme.rs
- run
- Host
- Inner
- linux/shm.rs
- io.rs
- rdp-worker-test.py
- unix.rs
- env
- Link
- telnet_and_serial_tabs_talk_to_socat
- core/src/askpass.rs
- ToMain
- tab.rs
- Event
- testdir.rs
- build.rs
- linux
- Fake
- .request
- glib
- Icon
- Configuration files
- terminal_log.rs
- path
- Launcher
- ipc.rs
- telnet
- CliprdrClientContext
- windows/ssh.rs
- super
- windows.rs
- core/src/helpers.rs
- Porting Lotse to macOS and Windows
- Home
- with
- session.rs
- Event
- none.rs
- proto.rs
- ClipMode
- src/helpers.rs
- build-site.py
- vendor-finish.py
- Toolbar
- Form
- run
- check-pool-test.py
- folds.rs
- fs
- .decode
- server_load.rs
- .refresh
- Added
- KeyKind
- Note
- .drag_content
- recent.rs
- Lotse UI design
- .github/workflows/ci.yml
- .send
- terminal_view.rs
- remote_ops.rs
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
- core/src/news.rs
- Decisions (nightly-m1)
- Architecture
- README.md
- Ask
- logins
- Band
- icon-sheet.py
- Ending
- Lotse
- Kind
- Packaging and delivery
- The window
- Guides
- windows
- keys.rs
- ui-test.sh
- Worker
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Writer
- 11. Planned crate structure
- KeyDialog
- check_port
- .spawn
- Canvas
- .new
- Lock
- ping
- respond
- check_dialog
- clipboard_requests_go_out_one_at_a_time
- Milestone 1
- Button
- RDP: channel between main process and worker
- Troubleshooting
- tunnels.md
- serve
- github-release.py
- entry_icon
- permission_grid
- .selected
- Installation
- Security
- linux
- first_answer
- Lotse and MobaXterm
- Contributing
- The file browser
- MultiExec
- SSH sessions
- drawn_in_colors
- Roadmap
- release.sh
- run
- intro
- main
- Tool
- [1.5.0] - 2026-12-08
- [1.5.2] - 2026-12-09
- Request
- Rect
- on
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- Fault
- local_options
- [1.4.1] - 2026-12-07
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
1. `gettext()` - 324 edges
2. `MainWindow` - 169 edges
3. `NewSessionDialog` - 121 edges
4. `RdpTab` - 114 edges
5. `SftpBrowser` - 105 edges
6. `gettext()` - 88 edges
7. `paths()` - 63 edges
8. `Tunnel` - 61 edges
9. `settle()` - 56 edges
10. `NewSession` - 55 edges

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

## Communities (276 total, 46 thin omitted)

### Community 0 - "NewSessionDialog"
Cohesion: 0.03
Nodes (38): Found, ADVANCED, beside(), block(), BOOKMARK, choice(), chooser(), CLIP_MODES (+30 more)

### Community 1 - "gettext"
Cohesion: 0.05
Nodes (22): prepare_folder(), DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), keep_ssh_config(), symbol_names() (+14 more)

### Community 2 - "window.rs"
Cohesion: 0.05
Nodes (105): wait_until_idle(), a_session_ends_well_by_its_exit_code(), answer_asked(), bad_symbols(), buttons_below(), buttons_without_text(), capture(), capture_widget() (+97 more)

### Community 3 - "manage.rs"
Cohesion: 0.08
Nodes (89): read(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out() (+81 more)

### Community 4 - "settle"
Cohesion: 0.06
Nodes (84): layouts(), windows_layout(), the_process_ends_with_the_client(), kind_icon(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), activate(), activating_a_host_row_starts_ssh(), Ssh (+76 more)

### Community 5 - "carriers.rs"
Cohesion: 0.04
Nodes (60): Command, environment(), alive(), askpass_program(), Carrier, CHECK_TIME, connect(), end_all_own() (+52 more)

### Community 6 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 8 - "store.rs"
Cohesion: 0.08
Nodes (62): gettext(), quote(), quoting_survives_the_parser(), own_config(), set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user() (+54 more)

### Community 9 - "chain.rs"
Cohesion: 0.05
Nodes (51): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), Fault (+43 more)

### Community 10 - "mobaxterm.rs"
Cohesion: 0.07
Nodes (61): a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number, Text, arguments(), by_name() (+53 more)

### Community 11 - "tunnels.rs"
Cohesion: 0.07
Nodes (55): a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone(), entry() (+47 more)

### Community 12 - "linux/ssh.rs"
Cohesion: 0.06
Nodes (39): a_login_that_goes_into_the_background_ignores_the_hangup(), a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end() (+31 more)

### Community 13 - "Error"
Cohesion: 0.06
Nodes (23): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of(), Client, Ftp (+15 more)

### Community 14 - "import.rs"
Cohesion: 0.08
Nodes (43): entries(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole() (+35 more)

### Community 15 - "sessions.rs"
Cohesion: 0.09
Nodes (48): Step, At, Key, walk(), bad_entries_are_reported(), contains(), control_characters_never_reach_the_tree(), count() (+40 more)

### Community 16 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 17 - "windows/line.rs"
Cohesion: 0.04
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 18 - "plain.rs"
Cohesion: 0.06
Nodes (34): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow, .ALL (+26 more)

### Community 19 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (10): ending(), endings(), harden(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis() (+2 more)

### Community 20 - "src/ssh.rs"
Cohesion: 0.08
Nodes (39): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), command_with_config(), commands_on_a_shared_connection_cannot_connect_by_themselves(), printable() (+31 more)

### Community 21 - "forwards.rs"
Cohesion: 0.09
Nodes (42): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+34 more)

### Community 22 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 23 - "src/ftp.rs"
Cohesion: 0.07
Nodes (28): ANONYMOUS_PASSWORD, fingerprint(), folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS (+20 more)

### Community 24 - "Secret"
Cohesion: 0.08
Nodes (25): Account, Passwords, debug_output_hides_the_text(), Secret, wipe(), account(), Keyring, keyring_stores_and_finds_passwords() (+17 more)

### Community 25 - "TabStrip"
Cohesion: 0.08
Nodes (20): HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_image(), Local, Rdp (+12 more)

### Community 27 - "sftp_browser.rs"
Cohesion: 0.05
Nodes (27): SortKey, Modified, Name, Size, bind_row(), clear_drag_cache(), CommandSource, delete_question() (+19 more)

### Community 28 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (17): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+9 more)

### Community 29 - "TunnelList"
Cohesion: 0.08
Nodes (11): forget_jumps(), jumps(), learn_jumps(), notes(), problem(), stop_saved(), title(), version() (+3 more)

### Community 30 - "NewSession"
Cohesion: 0.06
Nodes (38): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+30 more)

### Community 31 - "ffi.rs"
Cohesion: 0.08
Nodes (40): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+32 more)

### Community 32 - "transfers.rs"
Cohesion: 0.09
Nodes (37): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), Answer, Cancel (+29 more)

### Community 33 - "exchange.rs"
Cohesion: 0.12
Nodes (27): candidate(), Chosen, describe(), Entry, entry_of(), export(), export_mobaxterm(), export_page() (+19 more)

### Community 34 - "ExportDialog"
Cohesion: 0.07
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 35 - "Channel"
Cohesion: 0.11
Nodes (17): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+9 more)

### Community 36 - "Status"
Cohesion: 0.05
Nodes (44): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+36 more)

### Community 37 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), forget_password(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events() (+21 more)

### Community 38 - "profile.rs"
Cohesion: 0.11
Nodes (27): ssh_name_is_free(), load_all(), Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load() (+19 more)

### Community 39 - "ssh_config_edit.rs"
Cohesion: 0.13
Nodes (38): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+30 more)

### Community 40 - "ssh_file.rs"
Cohesion: 0.09
Nodes (38): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+30 more)

### Community 41 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 42 - "opened.rs"
Cohesion: 0.10
Nodes (17): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+9 more)

### Community 43 - "help.rs"
Cohesion: 0.10
Nodes (35): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT (+27 more)

### Community 44 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 45 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (12): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+4 more)

### Community 46 - "settings.rs"
Cohesion: 0.14
Nodes (37): CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), HEADER (+29 more)

### Community 47 - "ssh_config.rs"
Cohesion: 0.10
Nodes (29): Item, admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported() (+21 more)

### Community 48 - "ImportDialog"
Cohesion: 0.09
Nodes (8): Choice, Rename, Replace, Skip, CHOICES, ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced(), kinds_taken_names_and_a_report_that_can_be_copied()

### Community 49 - "Opt"
Cohesion: 0.08
Nodes (31): Change, Forwards, Set, changes(), forward_line(), forward_of(), Found, join() (+23 more)

### Community 50 - "clipboard.rs"
Cohesion: 0.09
Nodes (16): has_image(), has_text(), Pending, PendingImage, PNG, RemoteContent, .NAME, Request (+8 more)

### Community 51 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 52 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 53 - "Client"
Cohesion: 0.08
Nodes (5): attributes(), Client, Handle, ReadAt, WriteAt

### Community 54 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.07
Nodes (29): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issues 32 to 37 (2026-12-10), Milestone 5: design round (branch m5-design, from m4-complete), MultiExec: help, quieter marks, tiles; the keyboard after a click in the tree (2026-12-09) (+21 more)

### Community 55 - "TransferPanel"
Cohesion: 0.09
Nodes (8): request_name(), speed_text(), TransferPanel, Why, Link, NoNewFile, NoReplace, empty_line()

### Community 56 - "pathbuf"
Cohesion: 0.09
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 57 - "SessionList"
Cohesion: 0.09
Nodes (4): also_named(), SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 58 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 59 - "transfer.rs"
Cohesion: 0.12
Nodes (16): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+8 more)

### Community 60 - "platform/mod.rs"
Cohesion: 0.07
Nodes (8): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start(), open_as_text(), show_in_folder(), system_program()

### Community 61 - "document.rs"
Cohesion: 0.12
Nodes (20): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+12 more)

### Community 62 - "core/src/ftp.rs"
Cohesion: 0.11
Nodes (27): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+19 more)

### Community 63 - "src/remote.rs"
Cohesion: 0.10
Nodes (31): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+23 more)

### Community 64 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 65 - "sidebar.rs"
Cohesion: 0.09
Nodes (15): tile(), bind_row(), FOCUS_AND_SELECT, host_icon(), host_kind(), KEYBOARD_TO_TREE, LAYOUT_FRAMES, Parts (+7 more)

### Community 66 - "worker.rs"
Cohesion: 0.11
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 67 - "tree_actions.rs"
Cohesion: 0.15
Nodes (24): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+16 more)

### Community 68 - "Changelog"
Cohesion: 0.06
Nodes (32): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.0] - 2026-12-04, [1.4.2] - 2026-12-07, [1.6.0] - 2026-12-10, [1.7.0] - 2026-12-10 (+24 more)

### Community 69 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 70 - "FtpTab"
Cohesion: 0.13
Nodes (8): FtpTab, live(), place(), State, Connected, Connecting, Stopped, passwords()

### Community 71 - "WinTerminal"
Cohesion: 0.14
Nodes (3): add_mouse(), create_terminal(), WinTerminal

### Community 72 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 73 - "transfer_panel.rs"
Cohesion: 0.10
Nodes (13): Speed, speed_is_measured_over_the_last_seconds(), .SPAN, Active, ActiveRow, collect_texts(), Finished, Inner (+5 more)

### Community 74 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 75 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.18
Nodes (17): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+9 more)

### Community 76 - "rdp_of"
Cohesion: 0.11
Nodes (20): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), global_init() (+12 more)

### Community 77 - "Terminal"
Cohesion: 0.08
Nodes (7): Directory, Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 78 - "FilesView"
Cohesion: 0.12
Nodes (8): arrow(), column(), DEFAULT_DIVIDER, DividerMoved, FilesView, SETTLE, two_columns_move_files_both_ways(), icon_label()

### Community 79 - "linux/line.rs"
Cohesion: 0.12
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 80 - "Run"
Cohesion: 0.15
Nodes (15): create_part(), local(), local_folder(), Pair, Part, Policy, Always, Ask (+7 more)

### Community 82 - "palette.rs"
Cohesion: 0.14
Nodes (10): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), rgba(), XTERM (+2 more)

### Community 83 - "prelude"
Cohesion: 0.09
Nodes (8): CHANGES, VERSIONS, wrap(), color_names(), font_dialog(), TerminalSettings, ftp_label(), kind_scheme()

### Community 84 - "linux/rdp.rs"
Cohesion: 0.12
Nodes (13): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+5 more)

### Community 85 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 86 - "src/askpass.rs"
Cohesion: 0.10
Nodes (19): BINDING, exchange(), helper_main(), left_by(), Login, login_of(), LOGINS, only_what_ended_runs_left_is_taken_away() (+11 more)

### Community 87 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 88 - "client.rs"
Cohesion: 0.09
Nodes (16): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, connect(), files_of_a_real_server(), Inner, LOGIN_SECONDS, MAX_CHUNK (+8 more)

### Community 89 - "write"
Cohesion: 0.11
Nodes (20): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), is_replaceable(), no_follow() (+12 more)

### Community 90 - "Control"
Cohesion: 0.14
Nodes (11): Reply, Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control (+3 more)

### Community 92 - "toolbar.rs"
Cohesion: 0.12
Nodes (17): apply_shortcuts(), changeable_shortcuts(), COMPACT, HELP_KEY, LARGE, not_opened(), open_file(), open_settings() (+9 more)

### Community 94 - "known.rs"
Cohesion: 0.17
Nodes (24): Table, Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER (+16 more)

### Community 95 - "Inner"
Cohesion: 0.12
Nodes (8): change_ways(), folder_menu(), host_menu(), hosts_menu(), Inner, is_heading(), LoadedHandler, RequestHandler

### Community 96 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), press_key() (+10 more)

### Community 98 - "ftp_tab.rs"
Cohesion: 0.11
Nodes (13): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+5 more)

### Community 99 - "rail.rs"
Cohesion: 0.09
Nodes (8): HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list(), Turned, .NAME

### Community 100 - "import_dialog.rs"
Cohesion: 0.11
Nodes (14): KINDS, MAX_FILE, read(), remarks(), report_text(), Row, row_of(), Source (+6 more)

### Community 101 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 102 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 103 - "rc"
Cohesion: 0.14
Nodes (13): add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), content(), is_beside(), report_of() (+5 more)

### Community 104 - "dib.rs"
Cohesion: 0.15
Nodes (23): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+15 more)

### Community 105 - "ToWorker"
Cohesion: 0.08
Nodes (25): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+17 more)

### Community 106 - "TerminalColors"
Cohesion: 0.08
Nodes (16): Scheme, Dark, Light, System, TerminalColors, .ALL, Dark, Light (+8 more)

### Community 107 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 108 - "theme.rs"
Cohesion: 0.14
Nodes (21): watch_theme(), apply_scheme(), CSS, every_scheme_is_complete_and_readable(), fields_of_fixed_width_get_a_font_of_windows(), ICONS, install(), LIGHT (+13 more)

### Community 109 - "run"
Cohesion: 0.23
Nodes (3): run(), is_parent(), Link

### Community 110 - "Host"
Cohesion: 0.18
Nodes (9): Clicked, Folder, Host, Hosts, Nothing, clicked_of(), Inside, names_to() (+1 more)

### Community 111 - "Inner"
Cohesion: 0.13
Nodes (7): add_keys(), BytesFn, call(), Callbacks, Inner, Pending, TitleFn

### Community 112 - "linux/shm.rs"
Cohesion: 0.17
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 113 - "io.rs"
Cohesion: 0.15
Nodes (16): a_failing_command_tells_what_it_said(), answer(), apart(), block_on(), commands_succeed_fail_or_run_out_of_time(), enter(), Failure, Said (+8 more)

### Community 114 - "rdp-worker-test.py"
Cohesion: 0.15
Nodes (6): short(), start(), wait(), facts(), main(), serve()

### Community 115 - "unix.rs"
Cohesion: 0.18
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 116 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 117 - "Link"
Cohesion: 0.13
Nodes (4): Busy, Link, Login, again()

### Community 118 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.13
Nodes (8): answer_question(), command_line_connects_by_name(), Counterpart, LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat(), tree_answer(), tree_helpers_check_hosts_and_open_sessions()

### Community 119 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 120 - "ToMain"
Cohesion: 0.09
Nodes (22): Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData, ClipboardImage (+14 more)

### Community 121 - "tab.rs"
Cohesion: 0.12
Nodes (8): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), READ_TIMEOUT, RESIZE_DELAY

### Community 122 - "Event"
Cohesion: 0.14
Nodes (15): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+7 more)

### Community 123 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 124 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 125 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 126 - "Fake"
Cohesion: 0.25
Nodes (8): a_flood_does_not_starve_the_main_loop(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit(), violations_end_the_worker()

### Community 127 - ".request"
Cohesion: 0.17
Nodes (20): Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders, DeleteHosts (+12 more)

### Community 128 - "glib"
Cohesion: 0.14
Nodes (7): set_translator(), Translator, TRANSLATOR, is_ignored(), PATIENCE, watch_end_signals(), MAX

### Community 129 - "Icon"
Cohesion: 0.15
Nodes (12): Extras, Icon, .ALL, Container, Database, Linux, Network, Star (+4 more)

### Community 130 - "Configuration files"
Cohesion: 0.10
Nodes (20): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/tunnels.toml (+12 more)

### Community 131 - "terminal_log.rs"
Cohesion: 0.17
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 132 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 133 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 134 - "ipc.rs"
Cohesion: 0.22
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 135 - "telnet"
Cohesion: 0.15
Nodes (14): Escape, None, Sequence, Single, Started, Line, main(), other_arguments_are_not_for_this() (+6 more)

### Community 136 - "CliprdrClientContext"
Cohesion: 0.18
Nodes (9): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), send_data() (+1 more)

### Community 137 - "windows/ssh.rs"
Cohesion: 0.19
Nodes (8): a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name(), wait()

### Community 138 - "super"
Cohesion: 0.12
Nodes (11): decode(), plain_absolute_paths_are_accepted(), COMMENT, ICON, MAX_COMMENT, MAX_MOBAXTERM_ICON, MAX_PATH, MOBAXTERM_ICON (+3 more)

### Community 139 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 140 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 141 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 143 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 144 - "session.rs"
Cohesion: 0.14
Nodes (12): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+4 more)

### Community 145 - "Event"
Cohesion: 0.15
Nodes (10): Event, Ask, AskDirect, LeftBehind, Progress, Finish, listed(), RemotePart (+2 more)

### Community 146 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 147 - "proto.rs"
Cohesion: 0.15
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 148 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 149 - "src/helpers.rs"
Cohesion: 0.18
Nodes (11): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_program(), exists(), KEYGEN_TIME, keys_are_linked_into_place_and_never_replace_a_file(), make_key(), opens_without_passphrase() (+3 more)

### Community 150 - "build-site.py"
Cohesion: 0.25
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 151 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 152 - "Toolbar"
Cohesion: 0.18
Nodes (7): help_menu(), Item, menus(), settings_menu(), Toolbar, tools_menu(), view_menu()

### Community 153 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 154 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 155 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 156 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 157 - "fs"
Cohesion: 0.17
Nodes (9): expand(), host_patterns_know_no_sets(), matches(), wildcards(), Earlier, list_matches(), Place, Scope (+1 more)

### Community 159 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 160 - ".refresh"
Cohesion: 0.19
Nodes (6): folder_names(), folder_paths(), Row, Heading, Node, store()

### Community 161 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 162 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 163 - "Note"
Cohesion: 0.16
Nodes (11): a_hidden_name_stays_within_255_bytes(), Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, part_name() (+3 more)

### Community 164 - ".drag_content"
Cohesion: 0.18
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 165 - "recent.rs"
Cohesion: 0.30
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 166 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 167 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 169 - "terminal_view.rs"
Cohesion: 0.23
Nodes (7): FLUSH, has_line_break(), line_breaks_and_names(), numbered_name(), paste_lines(), proposed_name(), recordings_of_the_same_second_are_numbered()

### Community 170 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 171 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 172 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 173 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 175 - "RDP"
Cohesion: 0.15
Nodes (13): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+5 more)

### Community 178 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 179 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 181 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 182 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 183 - "Architecture"
Cohesion: 0.17
Nodes (11): Architecture, Configuration files, Crates, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`), Pitfalls and where the code handles them, Processes, Security boundaries (+3 more)

### Community 184 - "README.md"
Cohesion: 0.21
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 185 - "Ask"
Cohesion: 0.26
Nodes (5): Ask, present(), receive(), show_next(), Shown

### Community 186 - "logins"
Cohesion: 0.21
Nodes (7): close(), logins(), mark(), Purpose, Files, Tunnels, Registered

### Community 188 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 189 - "Ending"
Cohesion: 0.20
Nodes (4): Ending, Crashed, Exited, Received

### Community 190 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 191 - "Kind"
Cohesion: 0.22
Nodes (6): each_kind_has_its_way_option_and_use(), Kind, .ALL, Dynamic, Local, Remote

### Community 192 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 193 - "The window"
Cohesion: 0.18
Nodes (11): First steps, Opening a session from the command line, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse, Tabs (+3 more)

### Community 194 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 195 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 196 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 197 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 199 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 200 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 202 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 203 - "KeyDialog"
Cohesion: 0.20
Nodes (4): KeyDialog, keys_are_made_with_the_passphrase_from_a_pipe(), passphrase_problem(), mode()

### Community 204 - "check_port"
Cohesion: 0.27
Nodes (10): check_port(), first_line(), ping_text(), Port, Failed, Open, Refused, Silent (+2 more)

### Community 206 - "Canvas"
Cohesion: 0.20
Nodes (4): Canvas, .NAME, Draw, Resized

### Community 207 - ".new"
Cohesion: 0.36
Nodes (6): console_modes(), input_mode(), mode_of(), output_mode(), Own, take_console()

### Community 208 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 209 - "ping"
Cohesion: 0.28
Nodes (6): output(), ping(), ports_open_and_closed_on_this_host(), resolve(), run(), sshd_ping_and_resolve_on_this_host()

### Community 210 - "respond"
Cohesion: 0.33
Nodes (6): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), read_request(), respond(), send_reply()

### Community 211 - "check_dialog"
Cohesion: 0.36
Nodes (5): Check, check_dialog(), Ping, kind_names(), show_public_key()

### Community 212 - "clipboard_requests_go_out_one_at_a_time"
Cohesion: 0.31
Nodes (4): clipboard_requests_go_out_one_at_a_time(), Kind, Image, Text

### Community 213 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 214 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 215 - "RDP: channel between main process and worker"
Cohesion: 0.25
Nodes (8): Clipboard, End of a worker, Messages, Pixel buffers, Questions, RDP: channel between main process and worker, The release handshake, Transport

### Community 216 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 217 - "tunnels.md"
Cohesion: 0.25
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 218 - "serve"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve(), serve_on(), serving()

### Community 219 - "github-release.py"
Cohesion: 0.36
Nodes (3): call(), main(), Stop

### Community 220 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 222 - ".selected"
Cohesion: 0.25
Nodes (5): chosen_symbol(), Selected, Folder, Host, Nothing

### Community 223 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 224 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 225 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 226 - "first_answer"
Cohesion: 0.38
Nodes (5): Answer, Cancelled, Given, Late, first_answer()

### Community 227 - "Lotse and MobaXterm"
Cohesion: 0.33
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 228 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 229 - "The file browser"
Cohesion: 0.33
Nodes (5): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, Upload and download

### Community 230 - "MultiExec"
Cohesion: 0.33
Nodes (6): All at once, Limits, MultiExec, Pasting, Turning it off, Turning it on

### Community 231 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 232 - "drawn_in_colors"
Cohesion: 0.33
Nodes (5): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors(), pixel()

### Community 233 - "Roadmap"
Cohesion: 0.33
Nodes (6): Later, Next: 1.8, a preferences window, Not planned, Platforms and distribution, Roadmap, Still to be checked

### Community 234 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 235 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 237 - "main"
Cohesion: 0.33
Nodes (4): askpass_main(), main(), remove_all(), wait_idle()

### Community 238 - "Tool"
Cohesion: 0.40
Nodes (5): Tool, Folder, FolderSymbol, Ping, Port

### Community 239 - "[1.5.0] - 2026-12-08"
Cohesion: 0.50
Nodes (4): [1.5.0] - 2026-12-08, Added, Changed, Fixed

### Community 240 - "[1.5.2] - 2026-12-09"
Cohesion: 0.50
Nodes (4): [1.5.2] - 2026-12-09, Added, Changed, Fixed

### Community 243 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 244 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 245 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 249 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 251 - "[1.4.1] - 2026-12-07"
Cohesion: 0.67
Nodes (3): [1.4.1] - 2026-12-07, Changed, Fixed

### Community 252 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 253 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 259 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **312 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+307 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2077 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **46 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `NewSessionDialog`, `window.rs`, `manage.rs`, `settle`, `carriers.rs`, `RdpTab`, `store.rs`, `chain.rs`, `mobaxterm.rs`, `tunnels.rs`, `linux/ssh.rs`, `Error`, `import.rs`, `sessions.rs`, `TunnelEditor`, `windows/line.rs`, `plain.rs`, `src/ssh.rs`, `forwards.rs`, `src/ftp.rs`, `TabStrip`, `SftpBrowser`, `sftp_browser.rs`, `windows/terminal.rs`, `TunnelList`, `NewSession`, `transfers.rs`, `exchange.rs`, `ExportDialog`, `ssh_config_edit.rs`, `ssh_file.rs`, `opened.rs`, `help.rs`, `settings.rs`, `ssh_config.rs`, `ImportDialog`, `Client`, `TransferPanel`, `document.rs`, `sidebar.rs`, `tree_actions.rs`, `output.rs`, `FtpTab`, `transfer_panel.rs`, `FilesView`, `linux/line.rs`, `Run`, `TerminalView`, `prelude`, `src/askpass.rs`, `client.rs`, `Control`, `StationList`, `toolbar.rs`, `Split`, `Inner`, `linux/terminal.rs`, `ftp_tab.rs`, `rail.rs`, `import_dialog.rs`, `.done`, `rc`, `run`, `Host`, `Link`, `core/src/askpass.rs`, `tab.rs`, `telnet`, `windows/ssh.rs`, `Home`, `src/helpers.rs`, `Toolbar`, `server_load.rs`, `.refresh`, `Note`, `.send`, `terminal_view.rs`, `remote_ops.rs`, `.take`, `Ask`, `Band`, `KeyDialog`, `check_port`, `ping`, `check_dialog`, `permission_grid`, `intro`, `main`, `local_options`?**
  _High betweenness centrality (0.230) - this node is a cross-community bridge._
- **Are the 257 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 257 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _312 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `NewSessionDialog` be split into smaller, more focused modules?**
  _Cohesion score 0.02732919254658385 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `gettext`, `window.rs`, `tree_actions.rs`, `settle`, `forwards.rs`, `Form`, `StationList`, `TunnelList`, `SessionList`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Should `gettext` be split into smaller, more focused modules?**
  _Cohesion score 0.048530416951469584 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `worker.rs`, `rdp/remote.rs`, `vnc.rs`, `README.md`, `tab.rs`, `Event`, `Fake`?**
  _High betweenness centrality (0.022) - this node is a cross-community bridge._
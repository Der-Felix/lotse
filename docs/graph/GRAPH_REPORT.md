# Graph Report - lotse  (2026-12-10)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.7.0.

## Corpus Check
- 199 files · ~471,547 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6666 nodes · 16603 edges · 269 communities (229 shown, 40 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1056 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- manage.rs
- window.rs
- NewSessionDialog
- MainWindow
- glib
- tunnels.rs
- icons.rs
- RdpTab
- chain.rs
- store.rs
- sessions.rs
- ImportDialog
- mobaxterm.rs
- settle
- TransferPanel
- import.rs
- SftpBrowser
- windows/line.rs
- gettext
- ssh_masters.rs
- TunnelEditor
- unix.rs
- windows/rdp.rs
- forwards.rs
- new_session.rs
- io.rs
- vnc.rs
- TabStrip
- Secret
- windows/terminal.rs
- TunnelList
- sftp_browser.rs
- Error
- NewSession
- help.rs
- ffi.rs
- exchange.rs
- ExportDialog
- Status
- transfers.rs
- linux/rdp.rs
- .new
- shim.c
- ssh_file.rs
- scancodes.rs
- Channel
- rdp/remote.rs
- FtpTab
- rdp-test-server.c
- settings.rs
- opened.rs
- core/src/ftp.rs
- src/ftp.rs
- watch.rs
- vnc.c
- Milestone 5: design round (branch m5-design, from m4-complete)
- Question
- transfer.rs
- telnet_and_serial_tabs_talk_to_socat
- document.rs
- ssh_config_edit.rs
- extras.rs
- plain.rs
- src/remote.rs
- ssh_config.rs
- telnet.rs
- Client
- client.rs
- profile.rs
- Run
- output.rs
- tree_actions.rs
- WinTerminal
- the_sidebar_changes_the_server_only_when_asked
- masters.rs
- windows/shm.rs
- SessionList
- rdp_of
- Terminal
- Paths
- Changelog
- write
- Inner
- sidebar.rs
- TerminalView
- dib.rs
- linux/ssh.rs
- .setup_menu
- worker.rs
- terminal_interface
- Session
- src/askpass.rs
- platform/mod.rs
- Split
- check-pool.py
- known.rs
- tab.rs
- StationList
- Opt
- Home
- surface.rs
- linux/line.rs
- linux/terminal.rs
- .request
- linux/shm.rs
- .done
- RemoteView
- ToWorker
- TerminalColors
- theme.rs
- run
- Band
- RemoteContent
- src/ssh.rs
- Event
- Inner
- rdp-worker-test.py
- FilesView
- env
- Control
- core/src/askpass.rs
- ToMain
- Canvas
- src/helpers.rs
- Link
- Event
- testdir.rs
- build.rs
- proto.rs
- Launcher
- linux
- terminal_log.rs
- Fake
- Serial
- .decode
- dialogs.rs
- Configuration files
- .drop
- session.rs
- path
- TerminalSettings
- CliprdrClientContext
- palette.rs
- windows/ssh.rs
- core/src/helpers.rs
- Found
- Porting Lotse to macOS and Windows
- with
- ipc.rs
- local.rs
- none.rs
- ClipMode
- build-site.py
- vendor-finish.py
- Form
- run
- check-pool-test.py
- folds.rs
- Target
- OpenSsh
- Verifier
- Added
- Ending
- fs
- KeyKind
- pathbuf
- TargetError
- Lotse UI design
- check_dialog
- .github/workflows/ci.yml
- telnet
- remote_ops.rs
- UINT
- .drag_content
- stdio
- Releasing Lotse
- index.md
- RDP
- Suggestions
- .send
- RemoteFiles
- .take
- Conn
- Decisions (nightly-m1)
- Ask
- logins
- check_port
- Turned
- icon-sheet.py
- Lotse
- README.md
- Architecture
- Packaging and delivery
- The window
- Guides
- windows
- keys.rs
- ui-test.sh
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- super
- Writer
- 11. Planned crate structure
- ping
- .spawn
- .new
- Lock
- respond
- clipboard_requests_go_out_one_at_a_time
- Milestone 1
- RDP: channel between main process and worker
- Troubleshooting
- tunnels.md
- serve
- github-release.py
- entry_icon
- .swap
- local_options
- Lotse and MobaXterm
- Installation
- Security
- linux
- first_answer
- viewers.rs
- Contributing
- The file browser
- MultiExec
- SSH sessions
- drawn_in_colors
- release.sh
- run
- Escape
- Tool
- [1.4.0] - 2026-12-04
- [1.6.0] - 2026-12-10
- Request
- on
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- Selected
- Policy
- [1.4.1] - 2026-12-07
- Lotse
- Known limits
- Keyboard shortcuts
- main
- check-public.sh
- code-map.sh
- Pending<T>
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
1. `gettext()` - 320 edges
2. `MainWindow` - 164 edges
3. `NewSessionDialog` - 119 edges
4. `RdpTab` - 114 edges
5. `SftpBrowser` - 105 edges
6. `gettext()` - 88 edges
7. `Tunnel` - 61 edges
8. `paths()` - 61 edges
9. `NewSession` - 55 edges
10. `settle()` - 53 edges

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

## Communities (269 total, 40 thin omitted)

### Community 0 - "manage.rs"
Cohesion: 0.07
Nodes (96): gettext(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out() (+88 more)

### Community 1 - "window.rs"
Cohesion: 0.06
Nodes (95): a_session_ends_well_by_its_exit_code(), bad_symbols(), buttons_below(), buttons_without_text(), capture(), capture_widget(), carries_action(), CHECK_INTERVAL (+87 more)

### Community 2 - "NewSessionDialog"
Cohesion: 0.04
Nodes (11): Found, describe(), choice(), config_problem(), entry(), folder_text(), NewSessionDialog, say_not_kept() (+3 more)

### Community 3 - "MainWindow"
Cohesion: 0.05
Nodes (12): askpass_program(), paths(), Settings, load_wanted(), MainWindow, marked_first(), marked_jump_hosts_come_first(), open_ftp_address() (+4 more)

### Community 4 - "glib"
Cohesion: 0.04
Nodes (42): column(), DEFAULT_DIVIDER, DividerMoved, SETTLE, listens(), PROBE_TIME, TIME, is_ignored() (+34 more)

### Community 5 - "tunnels.rs"
Cohesion: 0.06
Nodes (62): a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use() (+54 more)

### Community 6 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 8 - "chain.rs"
Cohesion: 0.05
Nodes (52): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), Fault (+44 more)

### Community 9 - "store.rs"
Cohesion: 0.08
Nodes (58): own_config(), set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user(), changed_file_is_not_replaced(), create(), existing_configuration_is_backed_up_and_kept() (+50 more)

### Community 10 - "sessions.rs"
Cohesion: 0.08
Nodes (51): Item, Table, Step, At, Key, walk(), bad_entries_are_reported(), contains() (+43 more)

### Community 11 - "ImportDialog"
Cohesion: 0.06
Nodes (23): Choice, Rename, Replace, Skip, CHOICES, ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced(), KINDS (+15 more)

### Community 12 - "mobaxterm.rs"
Cohesion: 0.06
Nodes (60): a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number, Text, arguments(), by_name() (+52 more)

### Community 13 - "settle"
Cohesion: 0.09
Nodes (57): kind_icon(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), answer(), answer_asked(), answer_question(), broken_rdp_profile_is_not_opened(), ctrl_f_filters_the_tree_only_outside_the_tabs(), expected_fingerprint() (+49 more)

### Community 14 - "TransferPanel"
Cohesion: 0.05
Nodes (21): Speed, speed_is_measured_over_the_last_seconds(), .SPAN, Active, ActiveRow, collect_texts(), Finished, Inner (+13 more)

### Community 15 - "import.rs"
Cohesion: 0.08
Nodes (45): entries(), export(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed() (+37 more)

### Community 16 - "SftpBrowser"
Cohesion: 0.05
Nodes (3): CommandSource, permission_grid(), SftpBrowser

### Community 17 - "windows/line.rs"
Cohesion: 0.03
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 18 - "gettext"
Cohesion: 0.06
Nodes (34): DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), main(), Rail, tab() (+26 more)

### Community 19 - "ssh_masters.rs"
Cohesion: 0.07
Nodes (31): Command, log_levels(), login_command(), own_login_command(), ssh(), add(), busy(), end() (+23 more)

### Community 20 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 21 - "unix.rs"
Cohesion: 0.07
Nodes (43): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+35 more)

### Community 22 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (10): ending(), endings(), harden(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis() (+2 more)

### Community 23 - "forwards.rs"
Cohesion: 0.09
Nodes (43): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+35 more)

### Community 24 - "new_session.rs"
Cohesion: 0.06
Nodes (29): ADVANCED, beside(), block(), BOOKMARK, chooser(), CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE (+21 more)

### Community 25 - "io.rs"
Cohesion: 0.06
Nodes (38): set_translator(), Translator, TRANSLATOR, environment(), alive(), Carrier, CHECK_TIME, connect() (+30 more)

### Community 26 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 27 - "TabStrip"
Cohesion: 0.08
Nodes (19): HomeHandler, HomeTab, Kind, Ftp, Ftps, Local, Rdp, Sftp (+11 more)

### Community 28 - "Secret"
Cohesion: 0.09
Nodes (24): Account, Passwords, debug_output_hides_the_text(), Secret, wipe(), Keyring, keyring_stores_and_finds_passwords(), lookup() (+16 more)

### Community 29 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (17): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+9 more)

### Community 30 - "TunnelList"
Cohesion: 0.09
Nodes (9): forget_jumps(), jumps(), learn_jumps(), notes(), title(), version(), Row, TunnelDialog (+1 more)

### Community 31 - "sftp_browser.rs"
Cohesion: 0.06
Nodes (24): SortKey, Modified, Name, Size, bind_row(), clear_drag_cache(), delete_question(), drag_base() (+16 more)

### Community 32 - "Error"
Cohesion: 0.09
Nodes (18): Attributes, Client, Ftp, Local, Sftp, Error, Closed, Denied (+10 more)

### Community 33 - "NewSession"
Cohesion: 0.06
Nodes (38): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+30 more)

### Community 34 - "help.rs"
Cohesion: 0.08
Nodes (35): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT (+27 more)

### Community 35 - "ffi.rs"
Cohesion: 0.08
Nodes (40): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+32 more)

### Community 36 - "exchange.rs"
Cohesion: 0.12
Nodes (24): candidate(), Chosen, describe(), Entry, entry_of(), export_mobaxterm(), export_page(), Exported (+16 more)

### Community 37 - "ExportDialog"
Cohesion: 0.08
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 38 - "Status"
Cohesion: 0.05
Nodes (44): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+36 more)

### Community 39 - "transfers.rs"
Cohesion: 0.10
Nodes (35): block_on(), a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below() (+27 more)

### Community 40 - "linux/rdp.rs"
Cohesion: 0.08
Nodes (15): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+7 more)

### Community 41 - ".new"
Cohesion: 0.12
Nodes (23): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), control_names(), design_elements_work_together(), dialogs_explain_themselves(), hosts_and_quick_connect_start_ssh() (+15 more)

### Community 42 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), forget_password(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events() (+21 more)

### Community 43 - "ssh_file.rs"
Cohesion: 0.09
Nodes (38): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+30 more)

### Community 44 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 45 - "Channel"
Cohesion: 0.12
Nodes (17): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+9 more)

### Community 46 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 47 - "FtpTab"
Cohesion: 0.11
Nodes (10): Ftp, account(), FtpTab, live(), place(), State, Connected, Connecting (+2 more)

### Community 48 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (12): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+4 more)

### Community 49 - "settings.rs"
Cohesion: 0.14
Nodes (37): CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), HEADER (+29 more)

### Community 50 - "opened.rs"
Cohesion: 0.10
Nodes (17): ask_how_to_open(), base(), clear_left(), FOLDERS, Later, make_private(), may_run(), on_windows_only_documents_open_without_asking() (+9 more)

### Community 51 - "core/src/ftp.rs"
Cohesion: 0.10
Nodes (28): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+20 more)

### Community 52 - "src/ftp.rs"
Cohesion: 0.10
Nodes (26): ANONYMOUS_PASSWORD, folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 53 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 54 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 55 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.07
Nodes (29): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issues 32 to 37 (2026-12-10), Milestone 5: design round (branch m5-design, from m4-complete), MultiExec: help, quieter marks, tiles; the keyboard after a click in the tree (2026-12-09) (+21 more)

### Community 56 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 57 - "transfer.rs"
Cohesion: 0.12
Nodes (17): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, read() (+9 more)

### Community 58 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.08
Nodes (12): wrap(), Counterpart, ftp_label(), kind_scheme(), LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat(), the_server_load_is_shown_as_the_session_and_settings_say() (+4 more)

### Community 59 - "document.rs"
Cohesion: 0.12
Nodes (22): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+14 more)

### Community 60 - "ssh_config_edit.rs"
Cohesion: 0.17
Nodes (31): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+23 more)

### Community 61 - "extras.rs"
Cohesion: 0.08
Nodes (22): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+14 more)

### Community 62 - "plain.rs"
Cohesion: 0.10
Nodes (21): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), FTP_PORT, Link (+13 more)

### Community 63 - "src/remote.rs"
Cohesion: 0.10
Nodes (31): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+23 more)

### Community 64 - "ssh_config.rs"
Cohesion: 0.13
Nodes (28): admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported(), includes() (+20 more)

### Community 65 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 66 - "Client"
Cohesion: 0.09
Nodes (4): spawn(), attributes(), Client, Handle

### Community 67 - "client.rs"
Cohesion: 0.08
Nodes (18): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, connect(), files_of_a_real_server(), Inner, LOGIN_SECONDS, MAX_CHUNK (+10 more)

### Community 68 - "profile.rs"
Cohesion: 0.13
Nodes (19): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+11 more)

### Community 69 - "Run"
Cohesion: 0.14
Nodes (14): File, create_part(), local_folder(), Note, Mode, OldNotRemoved, Owner, OwnerUnknown (+6 more)

### Community 70 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 71 - "tree_actions.rs"
Cohesion: 0.15
Nodes (24): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+16 more)

### Community 72 - "WinTerminal"
Cohesion: 0.14
Nodes (3): add_mouse(), create_terminal(), WinTerminal

### Community 73 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.17
Nodes (18): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+10 more)

### Community 74 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 75 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 76 - "SessionList"
Cohesion: 0.10
Nodes (4): also_named(), SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 77 - "rdp_of"
Cohesion: 0.11
Nodes (20): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), global_init() (+12 more)

### Community 78 - "Terminal"
Cohesion: 0.08
Nodes (7): Directory, Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 79 - "Paths"
Cohesion: 0.10
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 80 - "Changelog"
Cohesion: 0.07
Nodes (29): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.2] - 2026-12-07, [1.5.0] - 2026-12-08, [1.5.2] - 2026-12-09, [1.7.0] - 2026-12-10 (+21 more)

### Community 81 - "write"
Cohesion: 0.10
Nodes (23): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), is_replaceable(), no_follow() (+15 more)

### Community 82 - "Inner"
Cohesion: 0.10
Nodes (6): folder_paths(), Inner, is_heading(), LoadedHandler, RequestHandler, setup_row()

### Community 83 - "sidebar.rs"
Cohesion: 0.09
Nodes (15): chosen_symbol(), FOCUS_AND_SELECT, KEYBOARD_TO_TREE, Parts, parts(), Row, Heading, Node (+7 more)

### Community 85 - "dib.rs"
Cohesion: 0.12
Nodes (25): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+17 more)

### Community 86 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (22): check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), END_TIME, Errors, File, Terminal (+14 more)

### Community 87 - ".setup_menu"
Cohesion: 0.16
Nodes (13): change_ways(), Clicked, Folder, Host, Hosts, Nothing, clicked_of(), folder_menu() (+5 more)

### Community 88 - "worker.rs"
Cohesion: 0.14
Nodes (9): Channel, Incoming, Empty, End, Message, main(), Pattern, run_test() (+1 more)

### Community 89 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 91 - "src/askpass.rs"
Cohesion: 0.10
Nodes (19): BINDING, exchange(), helper_main(), left_by(), Login, login_of(), LOGINS, only_what_ended_runs_left_is_taken_away() (+11 more)

### Community 92 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 94 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 95 - "known.rs"
Cohesion: 0.16
Nodes (24): accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER, hosts_without_regard_to_case() (+16 more)

### Community 96 - "tab.rs"
Cohesion: 0.09
Nodes (11): has_image(), has_text(), a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send() (+3 more)

### Community 98 - "Opt"
Cohesion: 0.09
Nodes (22): apply(), Change, Forwards, Set, changes(), Opt, Agent, .ALL (+14 more)

### Community 99 - "Home"
Cohesion: 0.13
Nodes (7): Home, tile(), bind_row(), host_icon(), host_kind(), kind_name(), empty_state()

### Community 100 - "surface.rs"
Cohesion: 0.18
Nodes (15): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+7 more)

### Community 101 - "linux/line.rs"
Cohesion: 0.15
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 102 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), press_key() (+10 more)

### Community 103 - ".request"
Cohesion: 0.15
Nodes (20): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+12 more)

### Community 104 - "linux/shm.rs"
Cohesion: 0.14
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 105 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 106 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 107 - "ToWorker"
Cohesion: 0.08
Nodes (25): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+17 more)

### Community 108 - "TerminalColors"
Cohesion: 0.08
Nodes (16): Scheme, Dark, Light, System, TerminalColors, .ALL, Dark, Light (+8 more)

### Community 109 - "theme.rs"
Cohesion: 0.14
Nodes (21): watch_theme(), apply_scheme(), CSS, every_scheme_is_complete_and_readable(), fields_of_fixed_width_get_a_font_of_windows(), ICONS, install(), LIGHT (+13 more)

### Community 110 - "run"
Cohesion: 0.23
Nodes (4): run(), is_parent(), Link, WeakBrowser

### Community 112 - "RemoteContent"
Cohesion: 0.13
Nodes (8): RemoteContent, .NAME, Request, Source, Source<T>, Waiting, Waiting<T>, WaitingState

### Community 113 - "src/ssh.rs"
Cohesion: 0.16
Nodes (20): check_command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), connection_notice(), Endpoint, forward_spec(), frame(), gateway_command(), holder_command() (+12 more)

### Community 114 - "Event"
Cohesion: 0.11
Nodes (16): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll, Event, Ask (+8 more)

### Community 115 - "Inner"
Cohesion: 0.13
Nodes (7): add_keys(), BytesFn, call(), Callbacks, Inner, Pending, TitleFn

### Community 116 - "rdp-worker-test.py"
Cohesion: 0.15
Nodes (6): short(), start(), wait(), facts(), main(), serve()

### Community 117 - "FilesView"
Cohesion: 0.17
Nodes (3): arrow(), FilesView, two_columns_move_files_both_ways()

### Community 118 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 119 - "Control"
Cohesion: 0.18
Nodes (9): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, io_error() (+1 more)

### Community 120 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 121 - "ToMain"
Cohesion: 0.09
Nodes (22): Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData, ClipboardImage (+14 more)

### Community 122 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 123 - "src/helpers.rs"
Cohesion: 0.14
Nodes (14): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), KEYGEN_TIME, keys_are_linked_into_place_and_never_replace_a_file(), make_key() (+6 more)

### Community 124 - "Link"
Cohesion: 0.13
Nodes (4): Busy, Link, Login, again()

### Community 125 - "Event"
Cohesion: 0.14
Nodes (15): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+7 more)

### Community 126 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 127 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 128 - "proto.rs"
Cohesion: 0.11
Nodes (17): Button, Back, Forward, Left, Middle, Right, long_text_is_cut_at_a_character(), main_messages() (+9 more)

### Community 129 - "Launcher"
Cohesion: 0.10
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 130 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 131 - "terminal_log.rs"
Cohesion: 0.16
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 132 - "Fake"
Cohesion: 0.25
Nodes (8): a_flood_does_not_starve_the_main_loop(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit(), violations_end_the_worker()

### Community 133 - "Serial"
Cohesion: 0.14
Nodes (11): Flow, .ALL, Hardware, None, Software, Parity, .ALL, Even (+3 more)

### Community 134 - ".decode"
Cohesion: 0.28
Nodes (4): decode(), random_input_never_panics(), Reader, Reader<'a>

### Community 135 - "dialogs.rs"
Cohesion: 0.15
Nodes (14): Rect, certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user() (+6 more)

### Community 136 - "Configuration files"
Cohesion: 0.10
Nodes (20): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/tunnels.toml (+12 more)

### Community 137 - ".drop"
Cohesion: 0.19
Nodes (13): a_replaced_lock_file_is_locked_again(), alone(), end(), ending_waits_until_the_socket_is_gone(), ensure_lock(), is_dead(), locks_of_several_instances(), nobody_is_alone_on_a_replaced_lock_file() (+5 more)

### Community 138 - "session.rs"
Cohesion: 0.12
Nodes (16): a_handler_may_close_the_session(), BATCH, Buffers, Status, Fault, Protocol, Resources, Stuck (+8 more)

### Community 139 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 140 - "TerminalSettings"
Cohesion: 0.15
Nodes (3): color_names(), font_dialog(), TerminalSettings

### Community 141 - "CliprdrClientContext"
Cohesion: 0.18
Nodes (9): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), send_data() (+1 more)

### Community 142 - "palette.rs"
Cohesion: 0.23
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 143 - "windows/ssh.rs"
Cohesion: 0.19
Nodes (8): a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name(), wait()

### Community 144 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 145 - "Found"
Cohesion: 0.22
Nodes (13): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, lines_of() (+5 more)

### Community 146 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 147 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 148 - "ipc.rs"
Cohesion: 0.24
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 149 - "local.rs"
Cohesion: 0.24
Nodes (6): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of()

### Community 150 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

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

### Community 155 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 156 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 157 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 158 - "Target"
Cohesion: 0.22
Nodes (10): a_login_of_its_own_forwards_by_itself(), argv_without_control_socket(), command(), command_with_config(), files_log_in_by_themselves_with_the_command_of_the_tab(), jump_hosts_are_passed_in_order_when_they_are_stations(), own_forwarding(), sftp_login_command() (+2 more)

### Community 159 - "OpenSsh"
Cohesion: 0.17
Nodes (4): a_login_that_goes_into_the_background_ignores_the_hangup(), jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, settings()

### Community 161 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 162 - "Ending"
Cohesion: 0.14
Nodes (8): Ending, Crashed, Exited, EnterError, NoChannel, Unprotected, Received, command_line_connects_by_name()

### Community 163 - "fs"
Cohesion: 0.19
Nodes (9): expand(), host_patterns_know_no_sets(), matches(), wildcards(), Earlier, list_matches(), Place, Scope (+1 more)

### Community 164 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 165 - "pathbuf"
Cohesion: 0.29
Nodes (12): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+4 more)

### Community 166 - "TargetError"
Cohesion: 0.16
Nodes (9): argv_with_control_socket(), printable(), plain(), target(), TargetError, Empty, Invalid, the_endpoint_is_what_the_configuration_says() (+1 more)

### Community 167 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 168 - "check_dialog"
Cohesion: 0.22
Nodes (5): check_dialog(), KeyDialog, kind_names(), passphrase_problem(), show_public_key()

### Community 169 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 170 - "telnet"
Cohesion: 0.22
Nodes (9): Line, main(), other_arguments_are_not_for_this(), pump_input(), say(), serial(), show(), telnet() (+1 more)

### Community 171 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 172 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 173 - ".drag_content"
Cohesion: 0.21
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 174 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 175 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 177 - "RDP"
Cohesion: 0.15
Nodes (13): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+5 more)

### Community 180 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 181 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 183 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 184 - "Ask"
Cohesion: 0.26
Nodes (5): Ask, present(), receive(), show_next(), Shown

### Community 185 - "logins"
Cohesion: 0.21
Nodes (7): close(), logins(), mark(), Purpose, Files, Tunnels, Registered

### Community 186 - "check_port"
Cohesion: 0.21
Nodes (12): Check, Ping, check_port(), first_line(), ping_text(), Port, Failed, Open (+4 more)

### Community 188 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 189 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 190 - "README.md"
Cohesion: 0.18
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 191 - "Architecture"
Cohesion: 0.18
Nodes (11): Architecture, Configuration files, Crates, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`), Pitfalls and where the code handles them, Processes, Security boundaries (+3 more)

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

### Community 198 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 199 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 200 - "super"
Cohesion: 0.24
Nodes (4): decode(), plain_absolute_paths_are_accepted(), layouts(), windows_layout()

### Community 202 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 203 - "ping"
Cohesion: 0.24
Nodes (7): keys_are_made_with_the_passphrase_from_a_pipe(), output(), ping(), resolve(), run(), sshd_ping_and_resolve_on_this_host(), mode()

### Community 205 - ".new"
Cohesion: 0.36
Nodes (6): console_modes(), input_mode(), mode_of(), output_mode(), Own, take_console()

### Community 206 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 207 - "respond"
Cohesion: 0.33
Nodes (6): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), read_request(), respond(), send_reply()

### Community 208 - "clipboard_requests_go_out_one_at_a_time"
Cohesion: 0.31
Nodes (4): clipboard_requests_go_out_one_at_a_time(), Kind, Image, Text

### Community 209 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 210 - "RDP: channel between main process and worker"
Cohesion: 0.25
Nodes (8): Clipboard, End of a worker, Messages, Pixel buffers, Questions, RDP: channel between main process and worker, The release handshake, Transport

### Community 211 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 212 - "tunnels.md"
Cohesion: 0.25
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 213 - "serve"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve(), serve_on(), serving()

### Community 214 - "github-release.py"
Cohesion: 0.36
Nodes (3): call(), main(), Stop

### Community 215 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 216 - ".swap"
Cohesion: 0.32
Nodes (6): a_hidden_name_stays_within_255_bytes(), Finished, part_name(), Swap, Moved, Untouched

### Community 218 - "Lotse and MobaXterm"
Cohesion: 0.29
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 219 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 220 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 221 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 222 - "first_answer"
Cohesion: 0.38
Nodes (5): Answer, Cancelled, Given, Late, first_answer()

### Community 223 - "viewers.rs"
Cohesion: 0.47
Nodes (3): open_as_text(), show_in_folder(), system_program()

### Community 224 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 225 - "The file browser"
Cohesion: 0.33
Nodes (5): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, Upload and download

### Community 226 - "MultiExec"
Cohesion: 0.33
Nodes (6): All at once, Limits, MultiExec, Pasting, Turning it off, Turning it on

### Community 227 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 228 - "drawn_in_colors"
Cohesion: 0.33
Nodes (5): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors(), pixel()

### Community 229 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 230 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 231 - "Escape"
Cohesion: 0.40
Nodes (5): Escape, None, Sequence, Single, Started

### Community 232 - "Tool"
Cohesion: 0.40
Nodes (5): Tool, Folder, FolderSymbol, Ping, Port

### Community 233 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 234 - "[1.6.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.6.0] - 2026-12-10, Added, Fixed, Security

### Community 236 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 237 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 238 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 241 - "Selected"
Cohesion: 0.50
Nodes (4): Selected, Folder, Host, Nothing

### Community 242 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 243 - "[1.4.1] - 2026-12-07"
Cohesion: 0.67
Nodes (3): [1.4.1] - 2026-12-07, Changed, Fixed

### Community 244 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 245 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 252 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **311 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+306 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2062 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **40 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `manage.rs`, `window.rs`, `NewSessionDialog`, `MainWindow`, `glib`, `tunnels.rs`, `RdpTab`, `chain.rs`, `store.rs`, `sessions.rs`, `ImportDialog`, `mobaxterm.rs`, `settle`, `TransferPanel`, `import.rs`, `SftpBrowser`, `windows/line.rs`, `ssh_masters.rs`, `TunnelEditor`, `unix.rs`, `forwards.rs`, `new_session.rs`, `io.rs`, `TabStrip`, `windows/terminal.rs`, `TunnelList`, `sftp_browser.rs`, `Error`, `NewSession`, `help.rs`, `exchange.rs`, `ExportDialog`, `transfers.rs`, `.new`, `ssh_file.rs`, `FtpTab`, `settings.rs`, `opened.rs`, `src/ftp.rs`, `document.rs`, `ssh_config_edit.rs`, `plain.rs`, `ssh_config.rs`, `Client`, `client.rs`, `Run`, `output.rs`, `tree_actions.rs`, `Inner`, `sidebar.rs`, `TerminalView`, `linux/ssh.rs`, `.setup_menu`, `src/askpass.rs`, `Split`, `tab.rs`, `StationList`, `Home`, `linux/line.rs`, `linux/terminal.rs`, `.request`, `.done`, `run`, `Band`, `src/ssh.rs`, `FilesView`, `Control`, `core/src/askpass.rs`, `src/helpers.rs`, `Link`, `dialogs.rs`, `.drop`, `TerminalSettings`, `windows/ssh.rs`, `local.rs`, `check_dialog`, `telnet`, `remote_ops.rs`, `.send`, `.take`, `Ask`, `check_port`, `ping`, `local_options`?**
  _High betweenness centrality (0.229) - this node is a cross-community bridge._
- **Are the 254 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 254 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _311 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07294429708222812 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `StationList`, `window.rs`, `MainWindow`, `tree_actions.rs`, `settle`, `forwards.rs`, `new_session.rs`, `Form`, `TunnelList`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05554628857381151 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `tab.rs`, `Fake`, `rdp/remote.rs`, `worker.rs`, `vnc.rs`, `Event`, `README.md`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
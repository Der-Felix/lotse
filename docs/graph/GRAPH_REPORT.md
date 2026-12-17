# Graph Report - lotse  (2026-12-18)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.10.0.

## Corpus Check
- 205 files · ~508,662 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 7074 nodes · 17840 edges · 289 communities (248 shown, 41 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1125 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- MainWindow
- window.rs
- gettext
- manage.rs
- store.rs
- RdpTab
- windows/line.rs
- gettext
- icons.rs
- SftpBrowser
- tunnels.rs
- .join
- ImportDialog
- sessions.rs
- NewSessionDialog
- TabStrip
- client.rs
- linux/ssh.rs
- carriers.rs
- TunnelEditor
- TransferPanel
- windows/rdp.rs
- plain.rs
- import.rs
- forwards.rs
- src/ssh.rs
- FilesView
- vnc.rs
- Inner
- Split
- .new
- sftp_browser.rs
- ffi.rs
- Status
- windows/terminal.rs
- rdp-test-server.c
- ssh_config.rs
- transfers.rs
- sidebar.rs
- TunnelList
- help.rs
- Error
- ExportDialog
- opened.rs
- shim.c
- exchange.rs
- scancodes.rs
- Channel
- clipboard.rs
- ssh_file.rs
- glib
- rdp/remote.rs
- new_session.rs
- watch.rs
- src/ftp.rs
- theme.rs
- core/src/ftp.rs
- Preferences
- SessionList
- Run
- document.rs
- the_sidebar_changes_the_server_only_when_asked
- transfer.rs
- UINT
- pathbuf
- Question
- windows/shm.rs
- platform/mod.rs
- extras.rs
- profile.rs
- telnet.rs
- tree_actions.rs
- Changelog
- output.rs
- rc
- FtpTab
- masters.rs
- worker.rs
- rdp_of
- Terminal
- linux/line.rs
- chain.rs
- Milestone 5: design round (branch m5-design, from m4-complete)
- TerminalView
- known.rs
- tab.rs
- StationList
- linux/rdp.rs
- NewSession
- terminal_interface
- src/askpass.rs
- src/remote.rs
- check-pool.py
- Secret
- ToWorker
- surface.rs
- linux/terminal.rs
- ToMain
- Opt
- rail.rs
- .done
- RemoteView
- Inner
- ssh_config_edit.rs
- rdp-worker-test.py
- find
- Home
- linux/shm.rs
- widgets.rs
- env
- Event
- io.rs
- core/src/askpass.rs
- load
- unix.rs
- settings.rs
- vnc.c
- Canvas
- Control
- Link
- Fake
- Event
- testdir.rs
- build.rs
- telnet_and_serial_tabs_talk_to_socat
- Configuration files
- linux
- src/helpers.rs
- .build
- Session
- .request
- Launcher
- windows/keyring.rs
- terminal_log.rs
- preferences.rs
- .drag_content
- files/mod.rs
- gateway.rs
- dib.rs
- path
- TerminalColors
- themes.rs
- Architecture
- ipc.rs
- Clicked
- palette.rs
- windows.rs
- core/src/helpers.rs
- Porting Lotse to macOS and Windows
- .github/workflows/ci.yml
- with
- .setup_menu
- local.rs
- check-pool-test.py
- windows/ssh.rs
- none.rs
- ClipMode
- .decode
- vendor-finish.py
- Form
- run
- Gateway
- proto.rs
- server_load.rs
- build-site.py
- Suggestions
- .new
- Verifier
- Added
- UINT
- folds.rs
- KeyKind
- Found
- index.md
- session.rs
- Settings
- recent.rs
- Accent
- Lotse UI design
- RDP
- check_dialog
- remote_ops.rs
- stdio
- Releasing Lotse
- gateway_link.rs
- RemoteFiles
- .take
- Ending
- core/src/news.rs
- pixels.rs
- Decisions (nightly-m1)
- The window
- duration
- Conn
- .ask_convert
- check_port
- icon-sheet.py
- Lotse
- Session
- README.md
- Packaging and delivery
- Guides
- windows
- keys.rs
- Shown
- ui-test.sh
- respond
- logins
- Worker
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Writer
- 11. Planned crate structure
- rfbClient
- drag_source
- ping
- .spawn
- Lock
- github-release.py
- clipboard_requests_go_out_one_at_a_time
- terminal_look
- Milestone 1
- Button
- .file
- Troubleshooting
- serve_on
- entry_icon
- .attach
- .swap
- super
- Installation
- MultiExec
- Security
- Tunnels
- linux
- first_answer
- .connect_typed
- Fault
- .with_c_str
- Kind
- Lotse and MobaXterm
- Contributing
- The file browser
- SSH sessions
- drawn_in_colors
- Lotse
- release.sh
- run
- Speed
- Toolbar
- WindowButtons
- keep
- [1.4.0] - 2026-12-04
- [1.5.0] - 2026-12-08
- [1.7.0] - 2026-12-10
- [1.8.0] - 2026-12-14
- Request
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- Fault
- [1.2.1] - 2026-12-03
- Lotse
- Known limits
- shortcuts.md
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
1. `gettext()` - 347 edges
2. `MainWindow` - 198 edges
3. `NewSessionDialog` - 127 edges
4. `RdpTab` - 121 edges
5. `SftpBrowser` - 114 edges
6. `gettext()` - 92 edges
7. `paths()` - 66 edges
8. `settle()` - 62 edges
9. `Tunnel` - 61 edges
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
- 1-file cycle: `src/suggest.rs -> src/suggest.rs`
- 1-file cycle: `src/toolbar.rs -> src/toolbar.rs`
- 2-file cycle: `core/src/exchange.rs -> core/src/import.rs -> core/src/exchange.rs`
- 2-file cycle: `src/sftp/local.rs -> src/sftp/mod.rs -> src/sftp/local.rs`
- 2-file cycle: `core/src/ssh_file.rs -> core/src/store.rs -> core/src/ssh_file.rs`
- 3-file cycle: `core/src/exchange.rs -> core/src/import.rs -> src/export_dialog.rs -> core/src/exchange.rs`

## Communities (289 total, 41 thin omitted)

### Community 0 - "MainWindow"
Cohesion: 0.04
Nodes (22): Command, environment(), askpass_program(), wrap(), path(), resumed(), Again, Local (+14 more)

### Community 1 - "window.rs"
Cohesion: 0.05
Nodes (104): wait_until_idle(), a_session_ends_well_by_its_exit_code(), bad_symbols(), buttons_below(), buttons_without_text(), capture(), capture_widget(), carries_action() (+96 more)

### Community 2 - "gettext"
Cohesion: 0.03
Nodes (53): prepare_folder(), DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), read(), main() (+45 more)

### Community 3 - "manage.rs"
Cohesion: 0.07
Nodes (96): a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out(), check_followers() (+88 more)

### Community 4 - "store.rs"
Cohesion: 0.05
Nodes (88): include_needed(), set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user(), changed_file_is_not_replaced(), create(), existing_configuration_is_backed_up_and_kept() (+80 more)

### Community 5 - "RdpTab"
Cohesion: 0.05
Nodes (4): read_files(), uri_list(), Certificate, RdpTab

### Community 6 - "windows/line.rs"
Cohesion: 0.03
Nodes (47): CONNECT_TIME, console_modes(), Escape, None, Sequence, Single, Started, F_ABORT_ON_ERROR (+39 more)

### Community 7 - "gettext"
Cohesion: 0.05
Nodes (74): gettext(), field_name(), not_this_kind(), a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number (+66 more)

### Community 8 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 9 - "SftpBrowser"
Cohesion: 0.06
Nodes (5): run(), permission_grid(), SftpBrowser, Link, WeakBrowser

### Community 10 - "tunnels.rs"
Cohesion: 0.06
Nodes (58): apply(), AUTO, BIND_ALL, Change, changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use(), entry(), entry_of() (+50 more)

### Community 11 - ".join"
Cohesion: 0.09
Nodes (66): a_click_beside_a_dialog_closes_it_unless_it_was_changed(), Ssh, answer(), answer_asked(), answer_question(), broken_rdp_profile_is_not_opened(), ctrl_f_filters_the_tree_only_outside_the_tabs(), expected_fingerprint() (+58 more)

### Community 12 - "ImportDialog"
Cohesion: 0.05
Nodes (25): Choice, Rename, Replace, Skip, Way, AsInFile, Remove, Replace (+17 more)

### Community 13 - "sessions.rs"
Cohesion: 0.08
Nodes (51): Table, Step, At, Key, walk(), problems_name_file_and_line(), bad_entries_are_reported(), contains() (+43 more)

### Community 14 - "NewSessionDialog"
Cohesion: 0.04
Nodes (3): choice(), entry(), NewSessionDialog

### Community 15 - "TabStrip"
Cohesion: 0.07
Nodes (23): CloseHandler, HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_icon(), kind_image() (+15 more)

### Community 16 - "client.rs"
Cohesion: 0.05
Nodes (21): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, attributes(), Client, connect(), files_of_a_real_server(), Handle (+13 more)

### Community 17 - "linux/ssh.rs"
Cohesion: 0.06
Nodes (39): a_login_that_goes_into_the_background_ignores_the_hangup(), a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end() (+31 more)

### Community 18 - "carriers.rs"
Cohesion: 0.06
Nodes (40): close(), alive(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines() (+32 more)

### Community 19 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 20 - "TransferPanel"
Cohesion: 0.06
Nodes (14): Active, ActiveRow, collect_texts(), Finished, Inner, request_name(), result_text(), results_name_what_was_left_out_and_why() (+6 more)

### Community 21 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (10): ending(), endings(), harden(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis() (+2 more)

### Community 22 - "plain.rs"
Cohesion: 0.06
Nodes (35): plain_of(), addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow (+27 more)

### Community 23 - "import.rs"
Cohesion: 0.09
Nodes (38): entries(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole() (+30 more)

### Community 24 - "forwards.rs"
Cohesion: 0.09
Nodes (43): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+35 more)

### Community 25 - "src/ssh.rs"
Cohesion: 0.08
Nodes (40): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), command_with_config(), commands_on_a_shared_connection_cannot_connect_by_themselves(), printable() (+32 more)

### Community 26 - "FilesView"
Cohesion: 0.08
Nodes (16): arrow(), Call, column(), DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay() (+8 more)

### Community 27 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 28 - "Inner"
Cohesion: 0.09
Nodes (9): add_keys(), add_mouse(), BytesFn, Callbacks, create_terminal(), Inner, Pending, TitleFn (+1 more)

### Community 29 - "Split"
Cohesion: 0.08
Nodes (12): arrangement(), Group, halve(), MOST, Pane, PaneAction, Close, TakeOut (+4 more)

### Community 30 - ".new"
Cohesion: 0.10
Nodes (28): title_bar(), activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), control_names(), design_elements_work_together(), dialogs_explain_themselves() (+20 more)

### Community 31 - "sftp_browser.rs"
Cohesion: 0.06
Nodes (27): SortKey, Modified, Name, Size, bind_row(), clear_drag_cache(), CommandSource, delete_question() (+19 more)

### Community 32 - "ffi.rs"
Cohesion: 0.07
Nodes (44): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_FILES (+36 more)

### Community 33 - "Status"
Cohesion: 0.04
Nodes (50): After 1.9.0: pictures, README and manual page, After 1.9.0: toward Debian unstable, After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested (+42 more)

### Community 34 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (17): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+9 more)

### Community 35 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (16): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+8 more)

### Community 36 - "ssh_config.rs"
Cohesion: 0.09
Nodes (33): expand(), host_patterns_know_no_sets(), matches(), wildcards(), admits(), aliases(), basic_file(), fixture() (+25 more)

### Community 37 - "transfers.rs"
Cohesion: 0.09
Nodes (37): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), Answer, Cancel (+29 more)

### Community 38 - "sidebar.rs"
Cohesion: 0.06
Nodes (26): also_named(), bind_row(), chosen_symbol(), FOCUS_AND_SELECT, host_icon(), host_kind(), KEYBOARD_TO_TREE, LAYOUT_FRAMES (+18 more)

### Community 39 - "TunnelList"
Cohesion: 0.08
Nodes (9): forget_jumps(), jumps(), learn_jumps(), notes(), title(), version(), Row, TunnelDialog (+1 more)

### Community 40 - "help.rs"
Cohesion: 0.09
Nodes (37): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT (+29 more)

### Community 41 - "Error"
Cohesion: 0.09
Nodes (17): Attributes, Client, Ftp, Local, Sftp, Error, Closed, Denied (+9 more)

### Community 42 - "ExportDialog"
Cohesion: 0.07
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 43 - "opened.rs"
Cohesion: 0.10
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 44 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events(), lotse_rdp_clip_offer() (+21 more)

### Community 45 - "exchange.rs"
Cohesion: 0.12
Nodes (25): candidate(), Chosen, describe(), Entry, entry_of(), export(), export_mobaxterm(), export_page() (+17 more)

### Community 46 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 47 - "Channel"
Cohesion: 0.12
Nodes (17): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+9 more)

### Community 48 - "clipboard.rs"
Cohesion: 0.08
Nodes (17): has_files(), has_image(), has_text(), Pending, PendingImage, PNG, RemoteContent, .NAME (+9 more)

### Community 49 - "ssh_file.rs"
Cohesion: 0.10
Nodes (38): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+30 more)

### Community 50 - "glib"
Cohesion: 0.08
Nodes (20): set_translator(), Translator, TRANSLATOR, CHANGES, VERSIONS, certificate(), fingerprints_are_grouped(), grouped() (+12 more)

### Community 51 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 52 - "new_session.rs"
Cohesion: 0.06
Nodes (20): ADVANCED, BOOKMARK, CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE, folder_text(), HOST_LINE, NETWORK (+12 more)

### Community 53 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 54 - "src/ftp.rs"
Cohesion: 0.10
Nodes (26): ANONYMOUS_PASSWORD, folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 55 - "theme.rs"
Cohesion: 0.10
Nodes (33): watch_theme(), accent_rule(), adw_accent(), apply_scheme(), CSS, DRACULA, fields_of_fixed_width_get_a_font_of_windows(), full_stylesheet() (+25 more)

### Community 56 - "core/src/ftp.rs"
Cohesion: 0.10
Nodes (28): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+20 more)

### Community 57 - "Preferences"
Cohesion: 0.08
Nodes (6): Actions, combo(), KeyRow, Preferences, switch(), TestRows

### Community 58 - "SessionList"
Cohesion: 0.10
Nodes (3): SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 59 - "Run"
Cohesion: 0.11
Nodes (20): create_part(), local(), local_folder(), Note, Mode, OldNotRemoved, Owner, OwnerUnknown (+12 more)

### Community 60 - "document.rs"
Cohesion: 0.12
Nodes (22): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+14 more)

### Community 61 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.15
Nodes (18): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+10 more)

### Community 62 - "transfer.rs"
Cohesion: 0.13
Nodes (18): block_on(), a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending (+10 more)

### Community 63 - "UINT"
Cohesion: 0.12
Nodes (20): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_contents(), clip_server_data(), clip_server_formats(), clip_server_request(), delegate_answer() (+12 more)

### Community 64 - "pathbuf"
Cohesion: 0.09
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 65 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 66 - "windows/shm.rs"
Cohesion: 0.10
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 67 - "platform/mod.rs"
Cohesion: 0.07
Nodes (8): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start(), open_as_text(), show_in_folder(), system_program()

### Community 68 - "extras.rs"
Cohesion: 0.08
Nodes (22): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+14 more)

### Community 69 - "profile.rs"
Cohesion: 0.13
Nodes (20): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+12 more)

### Community 70 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 71 - "tree_actions.rs"
Cohesion: 0.15
Nodes (25): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+17 more)

### Community 72 - "Changelog"
Cohesion: 0.06
Nodes (32): [1.10.0] - 2026-12-18, [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.3.0] - 2026-12-03, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, [1.5.2] - 2026-12-09, [1.6.0] - 2026-12-10 (+24 more)

### Community 73 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 74 - "rc"
Cohesion: 0.07
Nodes (3): Band, Chooser, describe()

### Community 75 - "FtpTab"
Cohesion: 0.13
Nodes (8): FtpTab, live(), place(), State, Connected, Connecting, Stopped, passwords()

### Community 76 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 77 - "worker.rs"
Cohesion: 0.12
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 78 - "rdp_of"
Cohesion: 0.11
Nodes (21): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), forget_password() (+13 more)

### Community 79 - "Terminal"
Cohesion: 0.08
Nodes (7): Directory, Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 80 - "linux/line.rs"
Cohesion: 0.12
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 81 - "chain.rs"
Cohesion: 0.15
Nodes (25): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), first_wrong() (+17 more)

### Community 82 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.07
Nodes (30): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issue 42, part B (2026-12-14), Issues 32 to 37 (2026-12-10), Issues 44 to 49 (2026-12-14) (+22 more)

### Community 84 - "known.rs"
Cohesion: 0.16
Nodes (24): accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER, hosts_without_regard_to_case() (+16 more)

### Community 85 - "tab.rs"
Cohesion: 0.09
Nodes (12): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), passwords_belong_to_one_host(), READ_TIMEOUT (+4 more)

### Community 87 - "linux/rdp.rs"
Cohesion: 0.12
Nodes (13): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+5 more)

### Community 88 - "NewSession"
Cohesion: 0.15
Nodes (6): Found, config_problem(), fill(), include_question(), Change, NewSession

### Community 89 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 90 - "src/askpass.rs"
Cohesion: 0.10
Nodes (19): BINDING, exchange(), helper_main(), left_by(), Login, login_of(), LOGINS, only_what_ended_runs_left_is_taken_away() (+11 more)

### Community 91 - "src/remote.rs"
Cohesion: 0.13
Nodes (26): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+18 more)

### Community 92 - "check-pool.py"
Cohesion: 0.13
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 93 - "Secret"
Cohesion: 0.18
Nodes (13): Account, Passwords, Secret, Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store() (+5 more)

### Community 94 - "ToWorker"
Cohesion: 0.07
Nodes (27): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardFiles, ClipboardImage, ClipboardImageRequest, ClipboardKinds (+19 more)

### Community 95 - "surface.rs"
Cohesion: 0.18
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 96 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), press_key() (+10 more)

### Community 97 - "ToMain"
Cohesion: 0.08
Nodes (24): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+16 more)

### Community 98 - "Opt"
Cohesion: 0.09
Nodes (22): apply(), Change, Forwards, Set, changes(), Opt, Agent, .ALL (+14 more)

### Community 99 - "rail.rs"
Cohesion: 0.09
Nodes (8): HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list(), Turned, .NAME

### Community 100 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 101 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 102 - "Inner"
Cohesion: 0.14
Nodes (3): folder_paths(), Inner, Inside

### Community 103 - "ssh_config_edit.rs"
Cohesion: 0.13
Nodes (23): open_without_blocking(), BACKUP, backup_path(), COPIED, copied(), copied_already(), forward_line(), is_backup_of() (+15 more)

### Community 104 - "rdp-worker-test.py"
Cohesion: 0.14
Nodes (7): Two tests that failed now and then (2026-12-09), short(), start(), wait(), facts(), main(), serve()

### Community 105 - "find"
Cohesion: 0.23
Nodes (22): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+14 more)

### Community 106 - "Home"
Cohesion: 0.13
Nodes (4): Home, tile(), kind_name(), empty_state()

### Community 107 - "linux/shm.rs"
Cohesion: 0.17
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 108 - "widgets.rs"
Cohesion: 0.15
Nodes (14): add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), content(), is_beside(), report_of() (+6 more)

### Community 109 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 110 - "Event"
Cohesion: 0.13
Nodes (16): Event, Certificate, ClipboardFilesRequest, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest (+8 more)

### Community 111 - "io.rs"
Cohesion: 0.14
Nodes (15): a_failing_command_tells_what_it_said(), answer(), apart(), commands_succeed_fail_or_run_out_of_time(), enter(), Failure, Said, Start (+7 more)

### Community 112 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 113 - "load"
Cohesion: 0.32
Nodes (20): accent_and_news_are_kept(), decline_include(), editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), load(), problems(), rail_and_quick_connect_can_be_hidden() (+12 more)

### Community 114 - "unix.rs"
Cohesion: 0.19
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 115 - "settings.rs"
Cohesion: 0.09
Nodes (20): ACCENT, CLOSE_ENDED_TABS, CONNECTION_NOTICE, EDIT_SSH_CONFIG, HEADER, MAX_DIVIDER, MAX_FONT, SERVER_LOAD (+12 more)

### Community 116 - "vnc.c"
Cohesion: 0.16
Nodes (15): handle(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free(), lotse_vnc_key(), lotse_vnc_new(), lotse_vnc_pixels() (+7 more)

### Community 117 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 118 - "Control"
Cohesion: 0.18
Nodes (9): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, io_error() (+1 more)

### Community 119 - "Link"
Cohesion: 0.13
Nodes (4): Busy, Link, Login, again()

### Community 120 - "Fake"
Cohesion: 0.23
Nodes (8): a_flood_does_not_starve_the_main_loop(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit(), violations_end_the_worker()

### Community 121 - "Event"
Cohesion: 0.12
Nodes (14): Event, Ask, AskDirect, LeftBehind, Progress, Finish, listed(), RemotePart (+6 more)

### Community 122 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 123 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 124 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.12
Nodes (6): command_line_connects_by_name(), Counterpart, LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat(), Xvnc

### Community 125 - "Configuration files"
Cohesion: 0.10
Nodes (21): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/themes/NAME.toml (+13 more)

### Community 126 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 127 - "src/helpers.rs"
Cohesion: 0.14
Nodes (13): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), KEYGEN_TIME, keys_are_linked_into_place_and_never_replace_a_file(), make_key() (+5 more)

### Community 128 - ".build"
Cohesion: 0.17
Nodes (10): beside(), block(), chooser(), note(), noted(), symbol_names(), tile(), tile_texts() (+2 more)

### Community 130 - ".request"
Cohesion: 0.17
Nodes (20): Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders, DeleteHosts (+12 more)

### Community 131 - "Launcher"
Cohesion: 0.11
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 132 - "windows/keyring.rs"
Cohesion: 0.17
Nodes (10): account(), credentials_are_stored_and_found(), escape(), kind(), lookup(), names_are_unambiguous(), PREFIX, store() (+2 more)

### Community 133 - "terminal_log.rs"
Cohesion: 0.17
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 134 - "preferences.rs"
Cohesion: 0.14
Nodes (12): accent_title(), APPEARANCE, BUTTONS, draw_look(), GENERAL, rgba(), scheme_title(), SCHEMES (+4 more)

### Community 135 - ".drag_content"
Cohesion: 0.15
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 136 - "files/mod.rs"
Cohesion: 0.16
Nodes (13): write(), write(), Access, .PRIVATE, create_new(), create_private_dir(), create_private_dirs(), is_private() (+5 more)

### Community 137 - "gateway.rs"
Cohesion: 0.15
Nodes (13): a_free_port_is_free_and_another_than_one_in_use(), free_port(), gateways_are_read_written_and_checked(), gateways_cannot_reach_a_shell(), HOST, KEYS, messages_name_the_gateway_or_the_station(), PORT (+5 more)

### Community 138 - "dib.rs"
Cohesion: 0.22
Nodes (18): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+10 more)

### Community 139 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 140 - "TerminalColors"
Cohesion: 0.12
Nodes (14): TerminalColors, .BUILT_IN, Dark, Dracula, GruvboxDark, GruvboxLight, Light, Nord (+6 more)

### Community 141 - "themes.rs"
Cohesion: 0.26
Nodes (17): a_copy_is_a_new_file_that_reads_the_same(), Colors, colors_are_only_hex(), exists(), folder(), load(), MAX_FILES, MAX_NAME (+9 more)

### Community 142 - "Architecture"
Cohesion: 0.11
Nodes (18): Architecture, Clipboard, Configuration files, Crates, End of a worker, Messages, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`) (+10 more)

### Community 143 - "ipc.rs"
Cohesion: 0.22
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 144 - "Clicked"
Cohesion: 0.20
Nodes (9): Clicked, Folder, Host, Hosts, Nothing, clicked_of(), folder_names(), names_to() (+1 more)

### Community 145 - "palette.rs"
Cohesion: 0.23
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 146 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 147 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 148 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 149 - ".github/workflows/ci.yml"
Cohesion: 0.11
Nodes (17): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+9 more)

### Community 150 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 151 - ".setup_menu"
Cohesion: 0.19
Nodes (5): change_ways(), folder_menu(), host_menu(), hosts_menu(), is_heading()

### Community 152 - "local.rs"
Cohesion: 0.24
Nodes (6): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of()

### Community 153 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 154 - "windows/ssh.rs"
Cohesion: 0.21
Nodes (8): a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name(), wait()

### Community 155 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 156 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 158 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 159 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 160 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 161 - "Gateway"
Cohesion: 0.17
Nodes (9): Failure, Refused, Target, Unreachable, Gateway, login_failure(), what_ssh_said_tells_the_failure_apart(), a_failed_login_names_the_station() (+1 more)

### Community 162 - "proto.rs"
Cohesion: 0.17
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 163 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 164 - "build-site.py"
Cohesion: 0.26
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 166 - ".new"
Cohesion: 0.19
Nodes (8): group(), keys_label(), only_modifier(), page(), preset_title(), changeable(), keys_problem(), same_keys()

### Community 168 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 169 - "UINT"
Cohesion: 0.17
Nodes (6): clip_contents(), clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 170 - "folds.rs"
Cohesion: 0.28
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 171 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 172 - "Found"
Cohesion: 0.28
Nodes (11): forward_of(), Found, join(), key_of(), later_warning(), Line, Plan, plan() (+3 more)

### Community 174 - "session.rs"
Cohesion: 0.17
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 175 - "Settings"
Cohesion: 0.27
Nodes (10): chosen(), Preset, preset(), PRESETS, presets_set_three_values_and_are_recognized(), Scheme, Dark, Light (+2 more)

### Community 176 - "recent.rs"
Cohesion: 0.30
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 177 - "Accent"
Cohesion: 0.14
Nodes (13): Accent, .ALL, Blue, Green, Lotse, Orange, Pink, Purple (+5 more)

### Community 178 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 179 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 180 - "check_dialog"
Cohesion: 0.22
Nodes (5): check_dialog(), KeyDialog, kind_names(), passphrase_problem(), show_public_key()

### Community 181 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 182 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 183 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 184 - "gateway_link.rs"
Cohesion: 0.17
Nodes (6): listens(), PROBE_TIME, TIME, is_ignored(), PATIENCE, watch_end_signals()

### Community 185 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 186 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 187 - "Ending"
Cohesion: 0.18
Nodes (4): Ending, Crashed, Exited, Received

### Community 188 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 189 - "pixels.rs"
Cohesion: 0.18
Nodes (8): layouts(), windows_layout(), byte_size(), MAX_BLOB, MAX_DIB, MAX_IMAGE, PIXEL, WORKER_ARG

### Community 190 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 191 - "The window"
Cohesion: 0.17
Nodes (12): First steps, Opening a session from the command line, Own colors of the terminals, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse (+4 more)

### Community 192 - "duration"
Cohesion: 0.26
Nodes (7): FLUSH, has_line_break(), line_breaks_and_names(), numbered_name(), paste_lines(), proposed_name(), recordings_of_the_same_second_are_numbered()

### Community 195 - "check_port"
Cohesion: 0.21
Nodes (12): Check, Ping, check_port(), first_line(), ping_text(), Port, Failed, Open (+4 more)

### Community 196 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 197 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 198 - "Session"
Cohesion: 0.29
Nodes (4): Release preparation of 1.4.0 (2026-12-04), SSH without the Include line (2026-12-09), Threads and runtimes, Session

### Community 199 - "README.md"
Cohesion: 0.24
Nodes (5): Later, Not planned, Platforms and distribution, Roadmap, Still to be checked

### Community 200 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 201 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 202 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 203 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 204 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 205 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 206 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 207 - "logins"
Cohesion: 0.24
Nodes (6): logins(), mark(), Purpose, Files, Tunnels, Registered

### Community 209 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 210 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 212 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 213 - "rfbClient"
Cohesion: 0.36
Nodes (8): damage(), keep_text(), of(), on_latin1(), on_password(), on_size(), on_update(), on_utf8()

### Community 214 - "drag_source"
Cohesion: 0.20
Nodes (5): drag_source(), Dragged, drop_target(), DropHosts, setup_row()

### Community 215 - "ping"
Cohesion: 0.24
Nodes (7): keys_are_made_with_the_passphrase_from_a_pipe(), output(), ping(), resolve(), run(), sshd_ping_and_resolve_on_this_host(), mode()

### Community 217 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 218 - "github-release.py"
Cohesion: 0.31
Nodes (3): call(), main(), Stop

### Community 219 - "clipboard_requests_go_out_one_at_a_time"
Cohesion: 0.31
Nodes (4): clipboard_requests_go_out_one_at_a_time(), Kind, Image, Text

### Community 220 - "terminal_look"
Cohesion: 0.28
Nodes (7): built_in_title(), color_choices(), every_scheme_is_complete_and_readable(), set_own_schemes(), stylesheet_defines_all_terminal_colors(), terminal_look(), variable_text()

### Community 221 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 222 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 223 - ".file"
Cohesion: 0.32
Nodes (5): Earlier, list_matches(), Place, Scope, Walk

### Community 224 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 225 - "serve_on"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), files_askpass()

### Community 226 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 228 - ".swap"
Cohesion: 0.32
Nodes (6): a_hidden_name_stays_within_255_bytes(), Finished, part_name(), Swap, Moved, Untouched

### Community 230 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 231 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 232 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 233 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 234 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 235 - "first_answer"
Cohesion: 0.38
Nodes (5): Answer, Cancelled, Given, Late, first_answer()

### Community 236 - ".connect_typed"
Cohesion: 0.43
Nodes (3): pick_suggestion(), suggested(), suggestion_list()

### Community 237 - "Fault"
Cohesion: 0.33
Nodes (6): Fault, HostKey, Onward, Refused, Unknown, Unreachable

### Community 239 - "Kind"
Cohesion: 0.33
Nodes (5): Kind, Directory, File, Link, Other

### Community 240 - "Lotse and MobaXterm"
Cohesion: 0.33
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 241 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 242 - "The file browser"
Cohesion: 0.33
Nodes (6): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, The files of an RDP tab, Upload and download

### Community 243 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 244 - "drawn_in_colors"
Cohesion: 0.33
Nodes (5): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors(), pixel()

### Community 245 - "Lotse"
Cohesion: 0.33
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 246 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 247 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 249 - "Speed"
Cohesion: 0.40
Nodes (3): Speed, speed_is_measured_over_the_last_seconds(), .SPAN

### Community 250 - "Toolbar"
Cohesion: 0.40
Nodes (3): Toolbar, Compact, Large

### Community 251 - "WindowButtons"
Cohesion: 0.40
Nodes (3): WindowButtons, All, System

### Community 252 - "keep"
Cohesion: 0.50
Nodes (4): keep(), note(), on_error(), on_log()

### Community 253 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 254 - "[1.5.0] - 2026-12-08"
Cohesion: 0.50
Nodes (4): [1.5.0] - 2026-12-08, Added, Changed, Fixed

### Community 255 - "[1.7.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.7.0] - 2026-12-10, Added, Changed, Fixed

### Community 256 - "[1.8.0] - 2026-12-14"
Cohesion: 0.50
Nodes (4): [1.8.0] - 2026-12-14, Added, Changed, Fixed

### Community 258 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 259 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 262 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 263 - "[1.2.1] - 2026-12-03"
Cohesion: 0.67
Nodes (3): [1.2.1] - 2026-12-03, Changed, Fixed

### Community 264 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 265 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 272 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **336 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+331 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2169 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **41 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `MainWindow`, `window.rs`, `manage.rs`, `store.rs`, `RdpTab`, `windows/line.rs`, `gettext`, `SftpBrowser`, `tunnels.rs`, `.join`, `ImportDialog`, `sessions.rs`, `NewSessionDialog`, `TabStrip`, `client.rs`, `linux/ssh.rs`, `carriers.rs`, `TunnelEditor`, `TransferPanel`, `plain.rs`, `import.rs`, `forwards.rs`, `src/ssh.rs`, `FilesView`, `Split`, `.new`, `sftp_browser.rs`, `windows/terminal.rs`, `ssh_config.rs`, `transfers.rs`, `sidebar.rs`, `TunnelList`, `help.rs`, `Error`, `ExportDialog`, `opened.rs`, `exchange.rs`, `ssh_file.rs`, `glib`, `new_session.rs`, `src/ftp.rs`, `theme.rs`, `SessionList`, `Run`, `document.rs`, `tree_actions.rs`, `output.rs`, `rc`, `FtpTab`, `linux/line.rs`, `chain.rs`, `TerminalView`, `tab.rs`, `StationList`, `NewSession`, `src/askpass.rs`, `linux/terminal.rs`, `rail.rs`, `.done`, `Inner`, `ssh_config_edit.rs`, `Home`, `widgets.rs`, `core/src/askpass.rs`, `settings.rs`, `Control`, `Link`, `src/helpers.rs`, `.build`, `preferences.rs`, `gateway.rs`, `themes.rs`, `.setup_menu`, `local.rs`, `windows/ssh.rs`, `server_load.rs`, `Suggestions`, `.new`, `check_dialog`, `remote_ops.rs`, `gateway_link.rs`, `.take`, `duration`, `.ask_convert`, `check_port`, `Shown`, `drag_source`, `ping`, `terminal_look`?**
  _High betweenness centrality (0.220) - this node is a cross-community bridge._
- **Are the 276 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 276 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _336 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `MainWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.04360397871848253 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `.build`, `window.rs`, `.ask_convert`, `gettext`, `MainWindow`, `Suggestions`, `TunnelList`, `tree_actions.rs`, `.join`, `new_session.rs`, `StationList`, `NewSession`, `forwards.rs`, `SessionList`, `Form`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.048209366391184574 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `README.md`, `worker.rs`, `Event`, `rdp/remote.rs`, `tab.rs`, `Fake`, `vnc.rs`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._
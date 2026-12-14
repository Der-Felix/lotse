# Graph Report - lotse  (2026-12-14)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.8.1.

## Corpus Check
- 202 files · ~491,166 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6850 nodes · 17254 edges · 275 communities (238 shown, 37 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1093 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- manage.rs
- NewSessionDialog
- MainWindow
- windows/line.rs
- RdpTab
- window.rs
- icons.rs
- tunnels.rs
- run_with_ssh
- store.rs
- gettext
- ImportDialog
- sessions.rs
- .join
- TabStrip
- TransferPanel
- SftpBrowser
- import.rs
- Session
- TunnelEditor
- windows/rdp.rs
- Split
- gettext
- plain.rs
- forwards.rs
- vnc.rs
- Inner
- FilesView
- Secret
- src/ssh.rs
- sftp_browser.rs
- windows/terminal.rs
- TunnelList
- NewSession
- ffi.rs
- .new
- new_session.rs
- Status
- transfers.rs
- Error
- exchange.rs
- ExportDialog
- help.rs
- ssh_file.rs
- Channel
- shim.c
- ssh_config_edit.rs
- scancodes.rs
- linux/ssh.rs
- watch.rs
- rdp-test-server.c
- ssh_config.rs
- opened.rs
- core/src/ftp.rs
- rdp/remote.rs
- FtpTab
- src/remote.rs
- settings.rs
- Opt
- Milestone 5: design round (branch m5-design, from m4-complete)
- src/ftp.rs
- linux/rdp.rs
- src/helpers.rs
- clipboard.rs
- sidebar.rs
- vnc.c
- the_sidebar_changes_the_server_only_when_asked
- telnet_and_serial_tabs_talk_to_socat
- Inner
- transfer.rs
- platform/mod.rs
- Question
- SessionList
- document.rs
- profile.rs
- telnet.rs
- rc
- glib
- Changelog
- extras.rs
- worker.rs
- output.rs
- tree_actions.rs
- Run
- masters.rs
- windows/shm.rs
- .request
- TerminalView
- client.rs
- chain.rs
- tab.rs
- Client
- StationList
- check-pool.py
- known.rs
- linux/line.rs
- terminal_interface
- rdp_of
- .done
- Link
- Session
- src/askpass.rs
- ToWorker
- rail.rs
- RemoteView
- Terminal
- TerminalColors
- surface.rs
- run
- widgets.rs
- ToMain
- Event
- carriers.rs
- rdp-worker-test.py
- CliprdrClientContext
- unix.rs
- env
- dialogs.rs
- Control
- theme.rs
- OpenSsh
- Event
- testdir.rs
- core/src/askpass.rs
- Canvas
- Fake
- terminal_log.rs
- ipc.rs
- build.rs
- Launcher
- linux/shm.rs
- linux
- linux/terminal.rs
- windows/ssh.rs
- .decode
- Configuration files
- dib.rs
- TerminalSettings
- run
- local.rs
- palette.rs
- files/mod.rs
- write
- windows.rs
- core/src/helpers.rs
- Paths
- Porting Lotse to macOS and Windows
- Home
- with
- none.rs
- ClipMode
- super
- build-site.py
- vendor-finish.py
- Form
- session.rs
- ssh_masters.rs
- folds.rs
- gateway.rs
- check-pool-test.py
- Verifier
- Added
- .drag_content
- path
- Folder
- .send
- .refresh
- io.rs
- KeyKind
- Lotse UI design
- RDP
- .github/workflows/ci.yml
- logins
- remote_ops.rs
- UINT
- proto.rs
- stdio
- Releasing Lotse
- Suggestions
- SystemPaths
- RemoteFiles
- .take
- Conn
- .login_message
- core/src/news.rs
- pixels.rs
- Decisions (nightly-m1)
- Architecture
- README.md
- check_dialog
- icon-sheet.py
- Lotse
- Directory
- Packaging and delivery
- The window
- Guides
- import.md
- windows
- keys.rs
- Shown
- ui-test.sh
- respond
- .start
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Writer
- 11. Planned crate structure
- .spawn
- Gateway
- secret.rs
- windows/i18n.rs
- Milestone 1
- platform/rdp.rs
- Button
- .file
- RDP: channel between main process and worker
- Troubleshooting
- serve_on
- github-release.py
- check_port
- entry_icon
- Installation
- MultiExec
- Security
- linux
- .spawn
- Fault
- Lotse and MobaXterm
- Contributing
- The file browser
- SSH sessions
- drawn_in_colors
- prelude
- Lotse
- release.sh
- run
- answer
- core/src/i18n.rs
- Tool
- [1.5.0] - 2026-12-08
- [1.7.0] - 2026-12-10
- [1.8.0] - 2026-12-14
- Request
- on
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- Policy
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
1. `gettext()` - 334 edges
2. `MainWindow` - 195 edges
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

## Communities (275 total, 37 thin omitted)

### Community 0 - "manage.rs"
Cohesion: 0.07
Nodes (97): read(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out() (+89 more)

### Community 1 - "NewSessionDialog"
Cohesion: 0.03
Nodes (14): Found, describe(), choice(), config_problem(), entry(), fill(), folder_text(), include_question() (+6 more)

### Community 2 - "MainWindow"
Cohesion: 0.05
Nodes (6): paths(), MainWindow, own_program(), Place, File, Folder

### Community 3 - "windows/line.rs"
Cohesion: 0.03
Nodes (47): CONNECT_TIME, console_modes(), Escape, None, Sequence, Single, Started, F_ABORT_ON_ERROR (+39 more)

### Community 5 - "window.rs"
Cohesion: 0.04
Nodes (56): a_session_ends_well_by_its_exit_code(), answer_asked(), bad_symbols(), build_sidebar(), buttons_below(), buttons_without_text(), capture_widget(), carries_action() (+48 more)

### Community 6 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 7 - "tunnels.rs"
Cohesion: 0.06
Nodes (59): apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use(), entry() (+51 more)

### Community 8 - "run_with_ssh"
Cohesion: 0.09
Nodes (57): capture(), close_tab(), control_sockets(), echo_server(), IconSet, Adwaita, Breeze, Empty (+49 more)

### Community 9 - "store.rs"
Cohesion: 0.08
Nodes (61): quote(), quoting_survives_the_parser(), own_config(), set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user(), changed_file_is_not_replaced() (+53 more)

### Community 10 - "gettext"
Cohesion: 0.07
Nodes (63): gettext(), not_this_kind(), a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number, Text (+55 more)

### Community 11 - "ImportDialog"
Cohesion: 0.06
Nodes (23): Choice, Rename, Replace, Skip, CHOICES, ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced(), KINDS (+15 more)

### Community 12 - "sessions.rs"
Cohesion: 0.08
Nodes (51): Item, Step, At, Key, walk(), bad_entries_are_reported(), contains(), control_characters_never_reach_the_tree() (+43 more)

### Community 13 - ".join"
Cohesion: 0.10
Nodes (57): a_click_beside_a_dialog_closes_it_unless_it_was_changed(), Ssh, answer(), answer_question(), broken_rdp_profile_is_not_opened(), ctrl_f_filters_the_tree_only_outside_the_tabs(), expected_fingerprint(), find_row() (+49 more)

### Community 14 - "TabStrip"
Cohesion: 0.07
Nodes (22): CloseHandler, HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_image(), Local (+14 more)

### Community 15 - "TransferPanel"
Cohesion: 0.05
Nodes (20): column(), Active, ActiveRow, collect_texts(), Finished, Inner, request_name(), result_text() (+12 more)

### Community 16 - "SftpBrowser"
Cohesion: 0.05
Nodes (3): CommandSource, pipe_start(), SftpBrowser

### Community 17 - "import.rs"
Cohesion: 0.08
Nodes (43): entries(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole() (+35 more)

### Community 18 - "Session"
Cohesion: 0.07
Nodes (30): Command, environment(), alive(), askpass_program(), connect(), Holder, log_in(), own_tunnel() (+22 more)

### Community 19 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 20 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (9): ending(), endings(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis(), wait_for() (+1 more)

### Community 21 - "Split"
Cohesion: 0.08
Nodes (13): arrangement(), Group, halve(), MOST, Pane, PaneAction, Close, TakeOut (+5 more)

### Community 22 - "gettext"
Cohesion: 0.07
Nodes (32): DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), main(), about_dialog(), apply_shortcuts() (+24 more)

### Community 23 - "plain.rs"
Cohesion: 0.06
Nodes (33): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow, .ALL (+25 more)

### Community 24 - "forwards.rs"
Cohesion: 0.10
Nodes (42): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+34 more)

### Community 25 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 26 - "Inner"
Cohesion: 0.09
Nodes (9): add_keys(), add_mouse(), BytesFn, Callbacks, create_terminal(), Inner, Pending, TitleFn (+1 more)

### Community 27 - "FilesView"
Cohesion: 0.09
Nodes (14): arrow(), Call, DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay(), remove_relayed() (+6 more)

### Community 28 - "Secret"
Cohesion: 0.09
Nodes (24): Account, Passwords, debug_output_hides_the_text(), Secret, wipe(), Keyring, keyring_stores_and_finds_passwords(), lookup() (+16 more)

### Community 29 - "src/ssh.rs"
Cohesion: 0.08
Nodes (38): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), command_with_config(), commands_on_a_shared_connection_cannot_connect_by_themselves(), printable() (+30 more)

### Community 30 - "sftp_browser.rs"
Cohesion: 0.05
Nodes (25): SortKey, Modified, Name, Size, bind_row(), clear_drag_cache(), delete_question(), drag_base() (+17 more)

### Community 31 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (17): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+9 more)

### Community 32 - "TunnelList"
Cohesion: 0.09
Nodes (10): forget_jumps(), jumps(), learn_jumps(), notes(), problem(), title(), version(), Row (+2 more)

### Community 33 - "NewSession"
Cohesion: 0.06
Nodes (38): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+30 more)

### Community 34 - "ffi.rs"
Cohesion: 0.07
Nodes (41): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+33 more)

### Community 35 - ".new"
Cohesion: 0.12
Nodes (26): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), command_line(), design_elements_work_together(), dialogs_explain_themselves(), hosts_and_quick_connect_start_ssh() (+18 more)

### Community 36 - "new_session.rs"
Cohesion: 0.07
Nodes (25): ADVANCED, beside(), block(), BOOKMARK, chooser(), CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE (+17 more)

### Community 37 - "Status"
Cohesion: 0.04
Nodes (46): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+38 more)

### Community 38 - "transfers.rs"
Cohesion: 0.09
Nodes (37): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), Answer, Cancel (+29 more)

### Community 39 - "Error"
Cohesion: 0.09
Nodes (17): Client, Ftp, Local, Sftp, Error, Closed, Denied, Local (+9 more)

### Community 40 - "exchange.rs"
Cohesion: 0.12
Nodes (27): candidate(), Chosen, describe(), Entry, entry_of(), export(), export_mobaxterm(), export_page() (+19 more)

### Community 41 - "ExportDialog"
Cohesion: 0.07
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 42 - "help.rs"
Cohesion: 0.09
Nodes (36): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT (+28 more)

### Community 43 - "ssh_file.rs"
Cohesion: 0.09
Nodes (40): full_path(), plan_folders(), a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT (+32 more)

### Community 44 - "Channel"
Cohesion: 0.12
Nodes (18): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+10 more)

### Community 45 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events(), lotse_rdp_clip_offer() (+21 more)

### Community 46 - "ssh_config_edit.rs"
Cohesion: 0.13
Nodes (38): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+30 more)

### Community 47 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 48 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 49 - "watch.rs"
Cohesion: 0.08
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 50 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (14): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+6 more)

### Community 51 - "ssh_config.rs"
Cohesion: 0.10
Nodes (31): expand(), host_patterns_know_no_sets(), matches(), wildcards(), admits(), aliases(), basic_file(), fixture() (+23 more)

### Community 52 - "opened.rs"
Cohesion: 0.10
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 53 - "core/src/ftp.rs"
Cohesion: 0.09
Nodes (28): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+20 more)

### Community 54 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 55 - "FtpTab"
Cohesion: 0.11
Nodes (10): Ftp, account(), FtpTab, live(), place(), State, Connected, Connecting (+2 more)

### Community 56 - "src/remote.rs"
Cohesion: 0.08
Nodes (34): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+26 more)

### Community 57 - "settings.rs"
Cohesion: 0.14
Nodes (37): CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), HEADER (+29 more)

### Community 58 - "Opt"
Cohesion: 0.08
Nodes (32): Change, Forwards, Set, changes(), forward_line(), forward_of(), Found, join() (+24 more)

### Community 59 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.07
Nodes (32): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issue 42, part B (2026-12-14), Issues 32 to 37 (2026-12-10), Issues 44 to 49 (2026-12-14) (+24 more)

### Community 60 - "src/ftp.rs"
Cohesion: 0.10
Nodes (26): ANONYMOUS_PASSWORD, folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 61 - "linux/rdp.rs"
Cohesion: 0.09
Nodes (15): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+7 more)

### Community 62 - "src/helpers.rs"
Cohesion: 0.10
Nodes (26): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), first_line(), KEYGEN_TIME, KeyRequest (+18 more)

### Community 63 - "clipboard.rs"
Cohesion: 0.09
Nodes (16): has_image(), has_text(), Pending, PendingImage, PNG, RemoteContent, .NAME, Request (+8 more)

### Community 64 - "sidebar.rs"
Cohesion: 0.09
Nodes (20): tile(), also_named(), bind_row(), chosen_symbol(), FOCUS_AND_SELECT, host_icon(), host_kind(), KEYBOARD_TO_TREE (+12 more)

### Community 65 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 66 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.14
Nodes (18): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+10 more)

### Community 67 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.07
Nodes (10): Settings, apply_scheme(), command_line_connects_by_name(), Counterpart, load_wanted(), LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat() (+2 more)

### Community 68 - "Inner"
Cohesion: 0.10
Nodes (12): change_ways(), Clicked, Folder, Hosts, Nothing, folder_menu(), host_menu(), hosts_menu() (+4 more)

### Community 69 - "transfer.rs"
Cohesion: 0.12
Nodes (18): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+10 more)

### Community 70 - "platform/mod.rs"
Cohesion: 0.07
Nodes (8): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start(), open_as_text(), show_in_folder(), system_program()

### Community 71 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 72 - "SessionList"
Cohesion: 0.09
Nodes (3): SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 73 - "document.rs"
Cohesion: 0.12
Nodes (20): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+12 more)

### Community 74 - "profile.rs"
Cohesion: 0.12
Nodes (20): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+12 more)

### Community 75 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 76 - "rc"
Cohesion: 0.07
Nodes (4): intro(), Band, Chooser, describe()

### Community 77 - "glib"
Cohesion: 0.09
Nodes (14): listens(), PROBE_TIME, TIME, is_ignored(), PATIENCE, watch_end_signals(), MAX, FLUSH (+6 more)

### Community 78 - "Changelog"
Cohesion: 0.06
Nodes (32): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.0] - 2026-12-04, [1.4.2] - 2026-12-07, [1.5.2] - 2026-12-09, [1.6.0] - 2026-12-10 (+24 more)

### Community 79 - "extras.rs"
Cohesion: 0.08
Nodes (21): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+13 more)

### Community 80 - "worker.rs"
Cohesion: 0.12
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 81 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 82 - "tree_actions.rs"
Cohesion: 0.15
Nodes (24): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+16 more)

### Community 83 - "Run"
Cohesion: 0.14
Nodes (16): a_hidden_name_stays_within_255_bytes(), create_part(), local_folder(), Note, Mode, OldNotRemoved, Owner, OwnerUnknown (+8 more)

### Community 84 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 85 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 86 - ".request"
Cohesion: 0.13
Nodes (21): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+13 more)

### Community 88 - "client.rs"
Cohesion: 0.09
Nodes (16): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, connect(), files_of_a_real_server(), Inner, LOGIN_SECONDS, MAX_CHUNK (+8 more)

### Community 89 - "chain.rs"
Cohesion: 0.15
Nodes (25): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), first_wrong() (+17 more)

### Community 90 - "tab.rs"
Cohesion: 0.09
Nodes (12): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), passwords_belong_to_one_host(), READ_TIMEOUT (+4 more)

### Community 91 - "Client"
Cohesion: 0.10
Nodes (3): attributes(), Client, Handle

### Community 93 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 94 - "known.rs"
Cohesion: 0.16
Nodes (25): Table, Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER (+17 more)

### Community 95 - "linux/line.rs"
Cohesion: 0.14
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 96 - "terminal_interface"
Cohesion: 0.17
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 97 - "rdp_of"
Cohesion: 0.13
Nodes (18): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), forget_password() (+10 more)

### Community 98 - ".done"
Cohesion: 0.26
Nodes (5): Attributes, browse_and_transfer(), Client, Lent, refused()

### Community 99 - "Link"
Cohesion: 0.11
Nodes (5): Busy, Link, Login, again(), resolved()

### Community 100 - "Session"
Cohesion: 0.13
Nodes (8): Ending, Crashed, Exited, Kind, Image, Text, program(), Session

### Community 101 - "src/askpass.rs"
Cohesion: 0.10
Nodes (17): BINDING, exchange(), helper_main(), left_by(), login_of(), only_what_ended_runs_left_is_taken_away(), open_pipe(), parent_host() (+9 more)

### Community 102 - "ToWorker"
Cohesion: 0.08
Nodes (26): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+18 more)

### Community 103 - "rail.rs"
Cohesion: 0.09
Nodes (8): HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list(), Turned, .NAME

### Community 104 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 105 - "Terminal"
Cohesion: 0.09
Nodes (6): Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 106 - "TerminalColors"
Cohesion: 0.08
Nodes (16): Scheme, Dark, Light, System, TerminalColors, .ALL, Dark, Light (+8 more)

### Community 107 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 108 - "run"
Cohesion: 0.23
Nodes (4): run(), is_parent(), Link, WeakBrowser

### Community 109 - "widgets.rs"
Cohesion: 0.14
Nodes (15): add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), content(), is_beside(), report_dialog() (+7 more)

### Community 110 - "ToMain"
Cohesion: 0.08
Nodes (23): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+15 more)

### Community 111 - "Event"
Cohesion: 0.12
Nodes (14): Event, Ask, AskDirect, LeftBehind, Progress, Finish, Finished, listed() (+6 more)

### Community 112 - "carriers.rs"
Cohesion: 0.10
Nodes (15): Carrier, CHECK_TIME, end_all_own(), end_own(), failure_lines(), forget_all(), hold(), is_starting() (+7 more)

### Community 113 - "rdp-worker-test.py"
Cohesion: 0.15
Nodes (5): short(), start(), facts(), main(), serve()

### Community 114 - "CliprdrClientContext"
Cohesion: 0.13
Nodes (12): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), on_channel_connected() (+4 more)

### Community 115 - "unix.rs"
Cohesion: 0.18
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 116 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 117 - "dialogs.rs"
Cohesion: 0.16
Nodes (13): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+5 more)

### Community 118 - "Control"
Cohesion: 0.18
Nodes (9): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, io_error() (+1 more)

### Community 119 - "theme.rs"
Cohesion: 0.16
Nodes (20): watch_theme(), CSS, every_scheme_is_complete_and_readable(), fields_of_fixed_width_get_a_font_of_windows(), ICONS, install(), LIGHT, monospace_family() (+12 more)

### Community 120 - "OpenSsh"
Cohesion: 0.12
Nodes (11): a_login_that_goes_into_the_background_ignores_the_hangup(), Errors, File, Terminal, jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving(), proxy_command() (+3 more)

### Community 121 - "Event"
Cohesion: 0.14
Nodes (16): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+8 more)

### Community 122 - "testdir.rs"
Cohesion: 0.15
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 123 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 124 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 125 - "Fake"
Cohesion: 0.24
Nodes (9): a_flood_does_not_starve_the_main_loop(), clipboard_requests_go_out_one_at_a_time(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit() (+1 more)

### Community 126 - "terminal_log.rs"
Cohesion: 0.16
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 127 - "ipc.rs"
Cohesion: 0.19
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 128 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 129 - "Launcher"
Cohesion: 0.11
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 130 - "linux/shm.rs"
Cohesion: 0.19
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 131 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 132 - "linux/terminal.rs"
Cohesion: 0.19
Nodes (14): background(), compose_text(), exit_code(), font(), local_shell(), press_key(), SEARCH_FLAGS, select_text() (+6 more)

### Community 133 - "windows/ssh.rs"
Cohesion: 0.17
Nodes (9): Resolved, a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name() (+1 more)

### Community 134 - ".decode"
Cohesion: 0.28
Nodes (4): decode(), random_input_never_panics(), Reader, Reader<'a>

### Community 135 - "Configuration files"
Cohesion: 0.10
Nodes (20): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/tunnels.toml (+12 more)

### Community 136 - "dib.rs"
Cohesion: 0.22
Nodes (18): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+10 more)

### Community 137 - "TerminalSettings"
Cohesion: 0.15
Nodes (3): color_names(), font_dialog(), TerminalSettings

### Community 138 - "run"
Cohesion: 0.25
Nodes (10): a_plan_is_limited_in_steps_and_bytes(), local(), Pair, Plan, run(), Step, Get, LocalFolder (+2 more)

### Community 139 - "local.rs"
Cohesion: 0.23
Nodes (7): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, mode(), path_of()

### Community 140 - "palette.rs"
Cohesion: 0.23
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 141 - "files/mod.rs"
Cohesion: 0.17
Nodes (11): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), no_follow(), open_without_blocking() (+3 more)

### Community 142 - "write"
Cohesion: 0.12
Nodes (17): is_replaceable(), backup_path(), is_backup_of(), Lock, Foreign, Includes, Names, NotText (+9 more)

### Community 143 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 144 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 146 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 148 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 149 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 150 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 151 - "super"
Cohesion: 0.21
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 152 - "build-site.py"
Cohesion: 0.25
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 153 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 154 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 155 - "session.rs"
Cohesion: 0.15
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 156 - "ssh_masters.rs"
Cohesion: 0.19
Nodes (12): busy(), is_idle(), resumed(), run_shut_down(), set_busy(), shut_down(), shut_down_slowly(), SHUT_DOWN_TIME (+4 more)

### Community 157 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 158 - "gateway.rs"
Cohesion: 0.16
Nodes (12): a_free_port_is_free_and_another_than_one_in_use(), free_port(), gateways_cannot_reach_a_shell(), HOST, KEYS, messages_name_the_gateway_or_the_station(), PORT, SESSION (+4 more)

### Community 159 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 161 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 162 - ".drag_content"
Cohesion: 0.19
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 163 - "path"
Cohesion: 0.27
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 164 - "Folder"
Cohesion: 0.23
Nodes (9): Host, clicked_of(), folder_names(), names_to(), row_of(), Selected, Folder, Host (+1 more)

### Community 165 - ".send"
Cohesion: 0.22
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 166 - ".refresh"
Cohesion: 0.19
Nodes (5): folder_paths(), Row, Heading, Node, store()

### Community 167 - "io.rs"
Cohesion: 0.23
Nodes (7): block_on(), commands_succeed_fail_or_run_out_of_time(), enter(), runtime(), spawn(), start(), work_that_panics_is_reported()

### Community 168 - "KeyKind"
Cohesion: 0.16
Nodes (12): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+4 more)

### Community 169 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 170 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 171 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 172 - "logins"
Cohesion: 0.19
Nodes (9): close(), Login, LOGINS, logins(), mark(), Purpose, Files, Tunnels (+1 more)

### Community 173 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 174 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 175 - "proto.rs"
Cohesion: 0.21
Nodes (11): long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE, MAX_TEXT (+3 more)

### Community 176 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 177 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 179 - "SystemPaths"
Cohesion: 0.32
Nodes (4): folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 180 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 181 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 183 - ".login_message"
Cohesion: 0.21
Nodes (8): Failure, Refused, Target, Unreachable, login_failure(), what_ssh_said_tells_the_failure_apart(), a_failed_login_names_the_station(), login_failure()

### Community 184 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 185 - "pixels.rs"
Cohesion: 0.18
Nodes (8): layouts(), windows_layout(), byte_size(), MAX_BLOB, MAX_DIB, MAX_IMAGE, PIXEL, WORKER_ARG

### Community 186 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 187 - "Architecture"
Cohesion: 0.17
Nodes (11): Architecture, Configuration files, Crates, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`), Pitfalls and where the code handles them, Processes, Security boundaries (+3 more)

### Community 188 - "README.md"
Cohesion: 0.21
Nodes (6): Later, Next: 1.8, a preferences window, Not planned, Platforms and distribution, Roadmap, Still to be checked

### Community 189 - "check_dialog"
Cohesion: 0.26
Nodes (4): check_dialog(), KeyDialog, kind_names(), show_public_key()

### Community 190 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 191 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 192 - "Directory"
Cohesion: 0.22
Nodes (3): decode(), Directory, plain_absolute_paths_are_accepted()

### Community 193 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 195 - "The window"
Cohesion: 0.18
Nodes (11): First steps, Opening a session from the command line, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse, Tabs (+3 more)

### Community 196 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 197 - "import.md"
Cohesion: 0.18
Nodes (9): Import and export, Import from MobaXterm, A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels (+1 more)

### Community 198 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 199 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 200 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 201 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 202 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 203 - ".start"
Cohesion: 0.24
Nodes (6): Answer, Cancelled, Given, Late, first_answer(), the_process_ends_with_the_client()

### Community 204 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 205 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 207 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 210 - "secret.rs"
Cohesion: 0.36
Nodes (3): bind_textdomain_codeset(), bind_translations(), bindtextdomain()

### Community 211 - "windows/i18n.rs"
Cohesion: 0.44
Nodes (5): bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 212 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 214 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 215 - ".file"
Cohesion: 0.32
Nodes (5): Earlier, list_matches(), Place, Scope, Walk

### Community 216 - "RDP: channel between main process and worker"
Cohesion: 0.25
Nodes (8): Clipboard, End of a worker, Messages, Pixel buffers, Questions, RDP: channel between main process and worker, The release handshake, Transport

### Community 217 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 218 - "serve_on"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), files_askpass()

### Community 219 - "github-release.py"
Cohesion: 0.36
Nodes (3): call(), main(), Stop

### Community 220 - "check_port"
Cohesion: 0.32
Nodes (8): Check, Ping, check_port(), Port, Failed, Open, Refused, Silent

### Community 221 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 222 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 223 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 224 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 225 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 226 - ".spawn"
Cohesion: 0.33
Nodes (4): a_child_runs_until_it_has_ended(), end_group(), reap(), runs()

### Community 227 - "Fault"
Cohesion: 0.33
Nodes (6): Fault, HostKey, Onward, Refused, Unknown, Unreachable

### Community 228 - "Lotse and MobaXterm"
Cohesion: 0.33
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 229 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 230 - "The file browser"
Cohesion: 0.33
Nodes (6): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, The files of an RDP tab, Upload and download

### Community 231 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 232 - "drawn_in_colors"
Cohesion: 0.33
Nodes (5): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors(), pixel()

### Community 233 - "prelude"
Cohesion: 0.40
Nodes (4): CHANGES, dialog(), items(), VERSIONS

### Community 234 - "Lotse"
Cohesion: 0.33
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 235 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 236 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 237 - "answer"
Cohesion: 0.40
Nodes (6): a_failing_command_tells_what_it_said(), answer(), Failure, Said, Start, Time

### Community 238 - "core/src/i18n.rs"
Cohesion: 0.70
Nodes (3): set_translator(), Translator, TRANSLATOR

### Community 239 - "Tool"
Cohesion: 0.40
Nodes (5): Tool, Folder, FolderSymbol, Ping, Port

### Community 240 - "[1.5.0] - 2026-12-08"
Cohesion: 0.50
Nodes (4): [1.5.0] - 2026-12-08, Added, Changed, Fixed

### Community 241 - "[1.7.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.7.0] - 2026-12-10, Added, Changed, Fixed

### Community 242 - "[1.8.0] - 2026-12-14"
Cohesion: 0.50
Nodes (4): [1.8.0] - 2026-12-14, Added, Changed, Fixed

### Community 244 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 245 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 246 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 249 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 250 - "[1.4.1] - 2026-12-07"
Cohesion: 0.67
Nodes (3): [1.4.1] - 2026-12-07, Changed, Fixed

### Community 251 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 252 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 258 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **315 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+310 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2103 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **37 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `manage.rs`, `NewSessionDialog`, `MainWindow`, `windows/line.rs`, `RdpTab`, `window.rs`, `tunnels.rs`, `run_with_ssh`, `store.rs`, `gettext`, `ImportDialog`, `sessions.rs`, `.join`, `TabStrip`, `TransferPanel`, `SftpBrowser`, `import.rs`, `Session`, `TunnelEditor`, `Split`, `plain.rs`, `forwards.rs`, `FilesView`, `src/ssh.rs`, `sftp_browser.rs`, `windows/terminal.rs`, `TunnelList`, `NewSession`, `.new`, `new_session.rs`, `transfers.rs`, `Error`, `exchange.rs`, `ExportDialog`, `help.rs`, `ssh_file.rs`, `ssh_config_edit.rs`, `linux/ssh.rs`, `ssh_config.rs`, `opened.rs`, `FtpTab`, `settings.rs`, `src/ftp.rs`, `src/helpers.rs`, `sidebar.rs`, `telnet_and_serial_tabs_talk_to_socat`, `Inner`, `document.rs`, `rc`, `glib`, `output.rs`, `tree_actions.rs`, `Run`, `.request`, `TerminalView`, `client.rs`, `chain.rs`, `tab.rs`, `StationList`, `linux/line.rs`, `.done`, `Link`, `src/askpass.rs`, `rail.rs`, `run`, `widgets.rs`, `carriers.rs`, `dialogs.rs`, `Control`, `core/src/askpass.rs`, `linux/terminal.rs`, `windows/ssh.rs`, `TerminalSettings`, `local.rs`, `Home`, `super`, `gateway.rs`, `.refresh`, `remote_ops.rs`, `.take`, `check_dialog`, `Shown`, `.start`, `check_port`, `prelude`?**
  _High betweenness centrality (0.235) - this node is a cross-community bridge._
- **Are the 267 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 267 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _315 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06936333855576128 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `worker.rs`, `rdp/remote.rs`, `Event`, `tab.rs`, `README.md`, `Fake`, `vnc.rs`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Should `NewSessionDialog` be split into smaller, more focused modules?**
  _Cohesion score 0.03461045435123202 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `TunnelList`, `MainWindow`, `new_session.rs`, `window.rs`, `SessionList`, `.join`, `tree_actions.rs`, `forwards.rs`, `Form`, `StationList`?**
  _High betweenness centrality (0.028) - this node is a cross-community bridge._
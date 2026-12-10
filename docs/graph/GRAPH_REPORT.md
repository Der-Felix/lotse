# Graph Report - lotse  (2026-12-10)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.7.0.

## Corpus Check
- 201 files · ~473,197 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 6686 nodes · 16662 edges · 299 communities (250 shown, 49 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1064 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- window.rs
- manage.rs
- MainWindow
- store.rs
- gettext
- RdpTab
- tunnels.rs
- icons.rs
- gettext
- settle
- windows/line.rs
- sessions.rs
- NewSessionDialog
- Error
- carriers.rs
- import.rs
- vnc.rs
- TunnelEditor
- SftpBrowser
- windows/rdp.rs
- glib
- windows/terminal.rs
- TunnelList
- ffi.rs
- exchange.rs
- Channel
- sftp_browser.rs
- ExportDialog
- Status
- FtpTab
- forwards.rs
- Inner
- help.rs
- TabStrip
- shim.c
- windows/keyring.rs
- scancodes.rs
- opened.rs
- linux/ssh.rs
- watch.rs
- transfers.rs
- ssh_file.rs
- linux/rdp.rs
- .new
- rdp/remote.rs
- rdp-test-server.c
- core/src/ftp.rs
- src/remote.rs
- settings.rs
- src/ftp.rs
- vnc.c
- new_session.rs
- Milestone 5: design round (branch m5-design, from m4-complete)
- SessionList
- Inner
- plain.rs
- sidebar.rs
- Question
- output.rs
- document.rs
- ssh_config.rs
- telnet.rs
- windows/shm.rs
- worker.rs
- clipboard.rs
- tree_actions.rs
- masters.rs
- rdp_of
- Paths
- profile.rs
- Inner
- FilesView
- RemoteView
- TransferPanel
- Changelog
- telnet_and_serial_tabs_talk_to_socat
- TerminalView
- linux/line.rs
- terminal_interface
- src/askpass.rs
- platform/mod.rs
- check-pool.py
- client.rs
- transfer_panel.rs
- NewSession
- Band
- transfer.rs
- .request
- Split
- tab.rs
- Home
- linux/terminal.rs
- ImportDialog
- Session
- chain.rs
- WinTerminal
- known.rs
- .done
- Terminal
- ToMain
- ToWorker
- TerminalColors
- surface.rs
- run
- unix.rs
- src/ssh.rs
- find
- Opt
- StationList
- Run
- rdp-worker-test.py
- env
- Control
- theme.rs
- OpenSsh
- Event
- src/helpers.rs
- core/src/askpass.rs
- ssh_config_edit.rs
- Canvas
- dialogs.rs
- Link
- Fake
- Event
- ipc.rs
- testdir.rs
- build.rs
- io.rs
- Icon
- dib.rs
- Launcher
- Client
- linux
- .tree_request
- gateway.rs
- Serial
- Configuration files
- terminal_log.rs
- files/mod.rs
- path
- linux/shm.rs
- TerminalSettings
- widgets.rs
- .build
- telnet
- CliprdrClientContext
- palette.rs
- windows/ssh.rs
- windows.rs
- core/src/helpers.rs
- import_dialog.rs
- Found
- Field
- Porting Lotse to macOS and Windows
- with
- .drag_content
- none.rs
- ClipMode
- .decode
- build-site.py
- vendor-finish.py
- Form
- session.rs
- run
- check-pool-test.py
- folds.rs
- proto.rs
- server_load.rs
- Target
- ssh_masters.rs
- Verifier
- Added
- KeyKind
- .send
- Note
- extras.rs
- Gateway
- TargetError
- Lotse UI design
- check_dialog
- .github/workflows/ci.yml
- remote_ops.rs
- UINT
- recent.rs
- stdio
- Releasing Lotse
- index.md
- RDP
- Handle
- Suggestions
- RemoteFiles
- .new
- .take
- pathbuf
- Conn
- core/src/news.rs
- page.rs
- Decisions (nightly-m1)
- check_port
- Rail
- Turned
- icon-sheet.py
- Lotse
- pixels.rs
- README.md
- Architecture
- Packaging and delivery
- The window
- Guides
- windows
- keys.rs
- Shown
- ui-test.sh
- respond
- logins
- .ask_convert
- .start
- .refresh
- Kind
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Way
- Writer
- 11. Planned crate structure
- ping
- .spawn
- .new
- .file
- Lock
- Milestone 1
- platform/rdp.rs
- Button
- bind_row
- RDP: channel between main process and worker
- Troubleshooting
- tunnels.md
- github-release.py
- port_problem
- entry_icon
- super
- .new
- Lotse and MobaXterm
- Installation
- Security
- linux
- viewers.rs
- Fault
- Contributing
- The file browser
- MultiExec
- SSH sessions
- release.sh
- .keep_converted
- run
- row_of
- Answer
- core/src/i18n.rs
- drawn_in_colors
- bind
- [1.4.0] - 2026-12-04
- [1.6.0] - 2026-12-10
- Request
- .from_table
- SshHost
- quote
- on
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- Source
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
1. `gettext()` - 323 edges
2. `MainWindow` - 166 edges
3. `NewSessionDialog` - 119 edges
4. `RdpTab` - 114 edges
5. `SftpBrowser` - 105 edges
6. `gettext()` - 88 edges
7. `paths()` - 63 edges
8. `Tunnel` - 61 edges
9. `NewSession` - 55 edges
10. `settle()` - 54 edges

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

## Communities (299 total, 49 thin omitted)

### Community 0 - "window.rs"
Cohesion: 0.05
Nodes (102): load(), path(), wait_until_idle(), a_session_ends_well_by_its_exit_code(), bad_symbols(), buttons_below(), buttons_without_text(), capture() (+94 more)

### Community 1 - "manage.rs"
Cohesion: 0.07
Nodes (94): read(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out() (+86 more)

### Community 2 - "MainWindow"
Cohesion: 0.05
Nodes (11): Settings, idle(), endpoint_parts(), explain_way(), load_wanted(), MainWindow, Place, File (+3 more)

### Community 3 - "store.rs"
Cohesion: 0.06
Nodes (71): include_needed(), own_config(), set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user(), changed_file_is_not_replaced(), create() (+63 more)

### Community 4 - "gettext"
Cohesion: 0.04
Nodes (45): prepare_folder(), DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), read(), main() (+37 more)

### Community 6 - "tunnels.rs"
Cohesion: 0.05
Nodes (62): tunnel_count(), a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone() (+54 more)

### Community 7 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 8 - "gettext"
Cohesion: 0.07
Nodes (63): gettext(), field_name(), a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number, Text (+55 more)

### Community 9 - "settle"
Cohesion: 0.09
Nodes (59): a_click_beside_a_dialog_closes_it_unless_it_was_changed(), answer(), answer_asked(), answer_question(), broken_rdp_profile_is_not_opened(), ctrl_f_filters_the_tree_only_outside_the_tabs(), expected_fingerprint(), ftp_log_in() (+51 more)

### Community 10 - "windows/line.rs"
Cohesion: 0.03
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 11 - "sessions.rs"
Cohesion: 0.08
Nodes (48): Step, At, Key, walk(), bad_entries_are_reported(), contains(), control_characters_never_reach_the_tree(), count() (+40 more)

### Community 12 - "NewSessionDialog"
Cohesion: 0.04
Nodes (3): choice(), entry(), NewSessionDialog

### Community 13 - "Error"
Cohesion: 0.06
Nodes (23): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of(), Client, Ftp (+15 more)

### Community 14 - "carriers.rs"
Cohesion: 0.06
Nodes (38): Command, environment(), serve_on(), serving(), alive(), askpass_program(), Carrier, CHECK_TIME (+30 more)

### Community 15 - "import.rs"
Cohesion: 0.09
Nodes (37): entries(), export(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed() (+29 more)

### Community 16 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 17 - "TunnelEditor"
Cohesion: 0.08
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 19 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (9): ending(), endings(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis(), wait_for() (+1 more)

### Community 20 - "glib"
Cohesion: 0.07
Nodes (17): listens(), PROBE_TIME, TIME, CHANGES, VERSIONS, is_ignored(), PATIENCE, watch_end_signals() (+9 more)

### Community 21 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (17): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+9 more)

### Community 22 - "TunnelList"
Cohesion: 0.09
Nodes (9): forget_jumps(), jumps(), learn_jumps(), notes(), title(), version(), Row, TunnelDialog (+1 more)

### Community 23 - "ffi.rs"
Cohesion: 0.08
Nodes (40): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_IMAGE (+32 more)

### Community 24 - "exchange.rs"
Cohesion: 0.11
Nodes (26): candidate(), Chosen, describe(), Entry, entry_of(), export_mobaxterm(), export_page(), Exported (+18 more)

### Community 25 - "Channel"
Cohesion: 0.11
Nodes (18): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+10 more)

### Community 26 - "sftp_browser.rs"
Cohesion: 0.13
Nodes (25): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), delete_question(), DRAG_KEPT, empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal() (+17 more)

### Community 27 - "ExportDialog"
Cohesion: 0.08
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 28 - "Status"
Cohesion: 0.05
Nodes (44): After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested, Notes from the run, Only checked against the test servers on 127.0.0.1 (+36 more)

### Community 29 - "FtpTab"
Cohesion: 0.09
Nodes (10): debug_output_hides_the_text(), Secret, wipe(), FtpTab, live(), place(), State, Connected (+2 more)

### Community 30 - "forwards.rs"
Cohesion: 0.13
Nodes (32): Tunnel, release(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask(), Busy (+24 more)

### Community 31 - "Inner"
Cohesion: 0.11
Nodes (16): change_ways(), Clicked, Folder, Host, Hosts, Nothing, clicked_of(), folder_menu() (+8 more)

### Community 32 - "help.rs"
Cohesion: 0.09
Nodes (35): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT (+27 more)

### Community 33 - "TabStrip"
Cohesion: 0.11
Nodes (10): HomeHandler, HomeTab, mark_active(), MIDDLE_CLICK, reveal_active(), tabs_take_the_keyboard_and_change_places(), TabStrip, title_width() (+2 more)

### Community 34 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), forget_password(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events() (+21 more)

### Community 35 - "windows/keyring.rs"
Cohesion: 0.11
Nodes (22): Account, Passwords, account(), Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store() (+14 more)

### Community 36 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 37 - "opened.rs"
Cohesion: 0.10
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 38 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 39 - "watch.rs"
Cohesion: 0.08
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 40 - "transfers.rs"
Cohesion: 0.10
Nodes (33): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below(), existing_files_are_only_replaced_when_the_user_says_so() (+25 more)

### Community 41 - "ssh_file.rs"
Cohesion: 0.10
Nodes (38): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+30 more)

### Community 42 - "linux/rdp.rs"
Cohesion: 0.09
Nodes (15): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+7 more)

### Community 43 - ".new"
Cohesion: 0.14
Nodes (24): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), control_names(), design_elements_work_together(), dialogs_explain_themselves(), hosts_and_quick_connect_start_ssh() (+16 more)

### Community 44 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 45 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (12): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+4 more)

### Community 46 - "core/src/ftp.rs"
Cohesion: 0.10
Nodes (29): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+21 more)

### Community 47 - "src/remote.rs"
Cohesion: 0.08
Nodes (34): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+26 more)

### Community 48 - "settings.rs"
Cohesion: 0.14
Nodes (37): CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), HEADER (+29 more)

### Community 49 - "src/ftp.rs"
Cohesion: 0.10
Nodes (26): ANONYMOUS_PASSWORD, folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 50 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 51 - "new_session.rs"
Cohesion: 0.06
Nodes (19): ADVANCED, BOOKMARK, CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE, folder_text(), HOST_LINE, NETWORK (+11 more)

### Community 52 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.07
Nodes (29): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issues 32 to 37 (2026-12-10), Milestone 5: design round (branch m5-design, from m4-complete), MultiExec: help, quieter marks, tiles; the keyboard after a click in the tree (2026-12-09) (+21 more)

### Community 53 - "SessionList"
Cohesion: 0.09
Nodes (4): also_named(), SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 54 - "Inner"
Cohesion: 0.11
Nodes (9): add_keys(), add_mouse(), BytesFn, call(), Callbacks, create_terminal(), Inner, Pending (+1 more)

### Community 55 - "plain.rs"
Cohesion: 0.10
Nodes (21): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Ftp, FTP_PORT (+13 more)

### Community 56 - "sidebar.rs"
Cohesion: 0.07
Nodes (18): chosen_symbol(), FOCUS_AND_SELECT, KEYBOARD_TO_TREE, Parts, parts(), Row, Heading, Node (+10 more)

### Community 57 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 58 - "output.rs"
Cohesion: 0.17
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 59 - "document.rs"
Cohesion: 0.12
Nodes (20): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+12 more)

### Community 60 - "ssh_config.rs"
Cohesion: 0.13
Nodes (28): admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported(), includes() (+20 more)

### Community 61 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 62 - "windows/shm.rs"
Cohesion: 0.10
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 63 - "worker.rs"
Cohesion: 0.11
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 64 - "clipboard.rs"
Cohesion: 0.10
Nodes (13): Pending, PendingImage, PNG, RemoteContent, .NAME, Request, Source, Source<T> (+5 more)

### Community 65 - "tree_actions.rs"
Cohesion: 0.15
Nodes (24): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+16 more)

### Community 66 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 67 - "rdp_of"
Cohesion: 0.11
Nodes (20): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), global_init() (+12 more)

### Community 68 - "Paths"
Cohesion: 0.10
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 69 - "profile.rs"
Cohesion: 0.14
Nodes (19): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+11 more)

### Community 70 - "Inner"
Cohesion: 0.07
Nodes (10): SortKey, Modified, Name, Size, FileActivated, FollowToggled, Inner, KEYS (+2 more)

### Community 71 - "FilesView"
Cohesion: 0.12
Nodes (8): arrow(), column(), DEFAULT_DIVIDER, DividerMoved, FilesView, SETTLE, two_columns_move_files_both_ways(), icon_label()

### Community 72 - "RemoteView"
Cohesion: 0.10
Nodes (11): HIDE_ICON, SHOW_ICON, fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME (+3 more)

### Community 73 - "TransferPanel"
Cohesion: 0.11
Nodes (3): speed_text(), TransferPanel, empty_line()

### Community 74 - "Changelog"
Cohesion: 0.07
Nodes (29): [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.3.0] - 2026-12-03, [1.4.2] - 2026-12-07, [1.5.0] - 2026-12-08, [1.5.2] - 2026-12-09, [1.7.0] - 2026-12-10 (+21 more)

### Community 75 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.09
Nodes (10): wrap(), command_line_connects_by_name(), Counterpart, ftp_label(), kind_scheme(), LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat() (+2 more)

### Community 77 - "linux/line.rs"
Cohesion: 0.13
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 78 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 79 - "src/askpass.rs"
Cohesion: 0.10
Nodes (19): BINDING, exchange(), helper_main(), left_by(), Login, login_of(), LOGINS, only_what_ended_runs_left_is_taken_away() (+11 more)

### Community 80 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 81 - "check-pool.py"
Cohesion: 0.12
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 82 - "client.rs"
Cohesion: 0.09
Nodes (16): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, connect(), files_of_a_real_server(), Inner, LOGIN_SECONDS, MAX_CHUNK (+8 more)

### Community 83 - "transfer_panel.rs"
Cohesion: 0.12
Nodes (11): Active, ActiveRow, collect_texts(), Finished, Inner, request_name(), result_text(), results_name_what_was_left_out_and_why() (+3 more)

### Community 84 - "NewSession"
Cohesion: 0.16
Nodes (5): Found, config_problem(), fill(), include_question(), NewSession

### Community 86 - "transfer.rs"
Cohesion: 0.16
Nodes (15): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, read() (+7 more)

### Community 87 - ".request"
Cohesion: 0.14
Nodes (20): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+12 more)

### Community 89 - "tab.rs"
Cohesion: 0.10
Nodes (11): passwords(), a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), passwords_belong_to_one_host() (+3 more)

### Community 90 - "Home"
Cohesion: 0.13
Nodes (7): Home, tile(), bind_row(), host_icon(), host_kind(), kind_name(), empty_state()

### Community 91 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), press_key() (+10 more)

### Community 92 - "ImportDialog"
Cohesion: 0.12
Nodes (3): ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced(), kinds_taken_names_and_a_report_that_can_be_copied()

### Community 93 - "Session"
Cohesion: 0.13
Nodes (8): Ending, Crashed, Exited, Kind, Image, Text, program(), Session

### Community 94 - "chain.rs"
Cohesion: 0.17
Nodes (22): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), first_wrong() (+14 more)

### Community 96 - "known.rs"
Cohesion: 0.18
Nodes (23): Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER (+15 more)

### Community 97 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 98 - "Terminal"
Cohesion: 0.09
Nodes (6): Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 99 - "ToMain"
Cohesion: 0.08
Nodes (23): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+15 more)

### Community 100 - "ToWorker"
Cohesion: 0.08
Nodes (25): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardImage, ClipboardImageRequest, ClipboardKinds, ClipboardOffer (+17 more)

### Community 101 - "TerminalColors"
Cohesion: 0.08
Nodes (16): Scheme, Dark, Light, System, TerminalColors, .ALL, Dark, Light (+8 more)

### Community 102 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 103 - "run"
Cohesion: 0.23
Nodes (4): run(), is_parent(), Link, WeakBrowser

### Community 104 - "unix.rs"
Cohesion: 0.17
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 105 - "src/ssh.rs"
Cohesion: 0.16
Nodes (20): check_command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), connection_notice(), Endpoint, forward_spec(), frame(), gateway_command(), holder_command() (+12 more)

### Community 106 - "find"
Cohesion: 0.23
Nodes (22): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+14 more)

### Community 107 - "Opt"
Cohesion: 0.10
Nodes (21): apply(), Change, Forwards, Set, changes(), Opt, Agent, .ALL (+13 more)

### Community 109 - "Run"
Cohesion: 0.22
Nodes (9): create_part(), local_folder(), Part, Run, shown(), Stop, Cancelled, Failed (+1 more)

### Community 110 - "rdp-worker-test.py"
Cohesion: 0.15
Nodes (6): short(), start(), wait(), facts(), main(), serve()

### Community 111 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 112 - "Control"
Cohesion: 0.18
Nodes (9): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, io_error() (+1 more)

### Community 113 - "theme.rs"
Cohesion: 0.16
Nodes (20): watch_theme(), CSS, every_scheme_is_complete_and_readable(), fields_of_fixed_width_get_a_font_of_windows(), ICONS, install(), LIGHT, monospace_family() (+12 more)

### Community 114 - "OpenSsh"
Cohesion: 0.12
Nodes (11): a_login_that_goes_into_the_background_ignores_the_hangup(), Errors, File, Terminal, jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving(), proxy_command() (+3 more)

### Community 115 - "Event"
Cohesion: 0.14
Nodes (16): Event, Certificate, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest, ClipboardText (+8 more)

### Community 116 - "src/helpers.rs"
Cohesion: 0.13
Nodes (13): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), KEYGEN_TIME, keys_are_linked_into_place_and_never_replace_a_file(), make_key() (+5 more)

### Community 117 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 118 - "ssh_config_edit.rs"
Cohesion: 0.15
Nodes (20): BACKUP, backup_path(), COPIED, copied(), copied_already(), is_backup_of(), KEEP_BACKUPS, MAX_DEPTH (+12 more)

### Community 119 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 120 - "dialogs.rs"
Cohesion: 0.16
Nodes (13): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+5 more)

### Community 121 - "Link"
Cohesion: 0.13
Nodes (4): Busy, Link, Login, again()

### Community 122 - "Fake"
Cohesion: 0.24
Nodes (9): a_flood_does_not_starve_the_main_loop(), clipboard_requests_go_out_one_at_a_time(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit() (+1 more)

### Community 123 - "Event"
Cohesion: 0.12
Nodes (14): Event, Ask, AskDirect, LeftBehind, Progress, Finish, listed(), RemotePart (+6 more)

### Community 124 - "ipc.rs"
Cohesion: 0.19
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 125 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 126 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 127 - "io.rs"
Cohesion: 0.16
Nodes (14): a_failing_command_tells_what_it_said(), answer(), block_on(), commands_succeed_fail_or_run_out_of_time(), enter(), Failure, Said, Start (+6 more)

### Community 128 - "Icon"
Cohesion: 0.15
Nodes (13): Table, Extras, Icon, .ALL, Container, Database, Linux, Network (+5 more)

### Community 129 - "dib.rs"
Cohesion: 0.19
Nodes (20): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+12 more)

### Community 130 - "Launcher"
Cohesion: 0.10
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 132 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 133 - ".tree_request"
Cohesion: 0.12
Nodes (7): marked_first(), marked_jump_hosts_come_first(), Tool, Folder, FolderSymbol, Ping, Port

### Community 134 - "gateway.rs"
Cohesion: 0.14
Nodes (13): a_free_port_is_free_and_another_than_one_in_use(), free_port(), gateways_are_read_written_and_checked(), gateways_cannot_reach_a_shell(), HOST, KEYS, messages_name_the_gateway_or_the_station(), PORT (+5 more)

### Community 135 - "Serial"
Cohesion: 0.14
Nodes (11): Flow, .ALL, Hardware, None, Software, Parity, .ALL, Even (+3 more)

### Community 136 - "Configuration files"
Cohesion: 0.10
Nodes (20): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/tunnels.toml (+12 more)

### Community 137 - "terminal_log.rs"
Cohesion: 0.17
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 138 - "files/mod.rs"
Cohesion: 0.16
Nodes (12): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), is_replaceable(), no_follow() (+4 more)

### Community 139 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 140 - "linux/shm.rs"
Cohesion: 0.22
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 141 - "TerminalSettings"
Cohesion: 0.15
Nodes (3): color_names(), font_dialog(), TerminalSettings

### Community 142 - "widgets.rs"
Cohesion: 0.19
Nodes (13): add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), is_beside(), report_dialog(), report_of() (+5 more)

### Community 143 - ".build"
Cohesion: 0.19
Nodes (9): beside(), block(), chooser(), note(), noted(), switch(), tile_texts(), with_info() (+1 more)

### Community 144 - "telnet"
Cohesion: 0.15
Nodes (14): Escape, None, Sequence, Single, Started, Line, main(), other_arguments_are_not_for_this() (+6 more)

### Community 145 - "CliprdrClientContext"
Cohesion: 0.18
Nodes (9): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_data(), clip_server_formats(), clip_server_request(), disp_caps(), send_data() (+1 more)

### Community 146 - "palette.rs"
Cohesion: 0.23
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 147 - "windows/ssh.rs"
Cohesion: 0.19
Nodes (8): a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name(), wait()

### Community 148 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 149 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 150 - "import_dialog.rs"
Cohesion: 0.14
Nodes (10): Choice, Rename, Replace, Skip, CHOICES, KINDS, MAX_FILE, tab_kind() (+2 more)

### Community 151 - "Found"
Cohesion: 0.20
Nodes (13): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, lines_of() (+5 more)

### Community 152 - "Field"
Cohesion: 0.11
Nodes (17): Field, Command, Comment, Device, Domain, Folder, Gateway, Host (+9 more)

### Community 153 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 154 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 155 - ".drag_content"
Cohesion: 0.14
Nodes (8): clear_drag_cache(), drag_base(), drag_folder(), Fetch, Done, Idle, Running, FetchGuard

### Community 156 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 157 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 159 - "build-site.py"
Cohesion: 0.25
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 160 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 161 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 162 - "session.rs"
Cohesion: 0.15
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 163 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 164 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 165 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 166 - "proto.rs"
Cohesion: 0.17
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 167 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 168 - "Target"
Cohesion: 0.22
Nodes (10): a_login_of_its_own_forwards_by_itself(), argv_without_control_socket(), command(), command_with_config(), files_log_in_by_themselves_with_the_command_of_the_tab(), jump_hosts_are_passed_in_order_when_they_are_stations(), own_forwarding(), sftp_login_command() (+2 more)

### Community 169 - "ssh_masters.rs"
Cohesion: 0.20
Nodes (10): close(), is_idle(), resumed(), run_shut_down(), set_busy(), shut_down_slowly(), SHUT_DOWN_TIME, shutting_down_is_limited_but_never_overlaps_new_tabs() (+2 more)

### Community 171 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 172 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 173 - ".send"
Cohesion: 0.22
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 174 - "Note"
Cohesion: 0.16
Nodes (11): a_hidden_name_stays_within_255_bytes(), Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, part_name() (+3 more)

### Community 175 - "extras.rs"
Cohesion: 0.14
Nodes (10): COMMENT, ICON, MAX_COMMENT, MAX_MOBAXTERM_ICON, MAX_PATH, MOBAXTERM_ICON, RECORD_TO, TERMINAL_COLORS (+2 more)

### Community 176 - "Gateway"
Cohesion: 0.20
Nodes (7): Failure, Refused, Target, Unreachable, Gateway, login_failure(), what_ssh_said_tells_the_failure_apart()

### Community 177 - "TargetError"
Cohesion: 0.16
Nodes (9): argv_with_control_socket(), printable(), plain(), target(), TargetError, Empty, Invalid, the_endpoint_is_what_the_configuration_says() (+1 more)

### Community 178 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 179 - "check_dialog"
Cohesion: 0.22
Nodes (5): check_dialog(), KeyDialog, kind_names(), passphrase_problem(), show_public_key()

### Community 180 - ".github/workflows/ci.yml"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+5 more)

### Community 181 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 182 - "UINT"
Cohesion: 0.19
Nodes (5): clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 183 - "recent.rs"
Cohesion: 0.32
Nodes (12): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+4 more)

### Community 184 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 185 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 187 - "RDP"
Cohesion: 0.15
Nodes (13): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+5 more)

### Community 188 - "Handle"
Cohesion: 0.19
Nodes (3): Handle, ReadAt, WriteAt

### Community 190 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 191 - ".new"
Cohesion: 0.21
Nodes (5): has_image(), has_text(), Clipboard, content(), toggle()

### Community 192 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 193 - "pathbuf"
Cohesion: 0.21
Nodes (4): expand(), host_patterns_know_no_sets(), matches(), wildcards()

### Community 195 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 196 - "page.rs"
Cohesion: 0.30
Nodes (11): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+3 more)

### Community 197 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 198 - "check_port"
Cohesion: 0.21
Nodes (12): Check, Ping, check_port(), first_line(), ping_text(), Port, Failed, Open (+4 more)

### Community 199 - "Rail"
Cohesion: 0.18
Nodes (6): Rail, tab(), tools(), tools_list(), build_sidebar(), Sidebar

### Community 201 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 202 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 203 - "pixels.rs"
Cohesion: 0.20
Nodes (7): layouts(), windows_layout(), MAX_BLOB, MAX_DIB, MAX_IMAGE, PIXEL, WORKER_ARG

### Community 204 - "README.md"
Cohesion: 0.18
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 205 - "Architecture"
Cohesion: 0.18
Nodes (11): Architecture, Configuration files, Crates, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`), Pitfalls and where the code handles them, Processes, Security boundaries (+3 more)

### Community 206 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 207 - "The window"
Cohesion: 0.18
Nodes (11): First steps, Opening a session from the command line, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse, Tabs (+3 more)

### Community 208 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 209 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 210 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 211 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 212 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 213 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 214 - "logins"
Cohesion: 0.24
Nodes (6): logins(), mark(), Purpose, Files, Tunnels, Registered

### Community 216 - ".start"
Cohesion: 0.24
Nodes (6): Answer, Cancelled, Given, Late, first_answer(), the_process_ends_with_the_client()

### Community 218 - "Kind"
Cohesion: 0.20
Nodes (11): Kind, Ftp, Ftps, kind_icon(), kind_image(), Local, Rdp, Sftp (+3 more)

### Community 219 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 220 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 221 - "Way"
Cohesion: 0.24
Nodes (4): Way, AsInFile, Remove, Replace

### Community 223 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 224 - "ping"
Cohesion: 0.24
Nodes (7): keys_are_made_with_the_passphrase_from_a_pipe(), output(), ping(), resolve(), run(), sshd_ping_and_resolve_on_this_host(), mode()

### Community 226 - ".new"
Cohesion: 0.36
Nodes (6): console_modes(), input_mode(), mode_of(), output_mode(), Own, take_console()

### Community 227 - ".file"
Cohesion: 0.28
Nodes (6): Earlier, list_matches(), Place, Scope, Walk, read_regular_bytes()

### Community 228 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 229 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 231 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 232 - "bind_row"
Cohesion: 0.29
Nodes (5): bind_row(), now(), row_texts(), rows_show_sizes_of_files_and_dates_by_their_age(), setup_row()

### Community 233 - "RDP: channel between main process and worker"
Cohesion: 0.25
Nodes (8): Clipboard, End of a worker, Messages, Pixel buffers, Questions, RDP: channel between main process and worker, The release handshake, Transport

### Community 234 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 235 - "tunnels.md"
Cohesion: 0.25
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 236 - "github-release.py"
Cohesion: 0.36
Nodes (3): call(), main(), Stop

### Community 237 - "port_problem"
Cohesion: 0.32
Nodes (7): a_child_before_its_exec_does_not_take_the_port(), own_child(), parent_in_stat(), port_problem(), port_user(), the_parent_is_read_after_the_name(), two_checks_at_once_do_not_see_each_other()

### Community 238 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 240 - ".new"
Cohesion: 0.52
Nodes (4): Report, remarks(), report_text(), summary()

### Community 241 - "Lotse and MobaXterm"
Cohesion: 0.29
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 242 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 243 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 244 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 245 - "viewers.rs"
Cohesion: 0.47
Nodes (3): open_as_text(), show_in_folder(), system_program()

### Community 246 - "Fault"
Cohesion: 0.33
Nodes (6): Fault, HostKey, Onward, Refused, Unknown, Unreachable

### Community 247 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 248 - "The file browser"
Cohesion: 0.33
Nodes (5): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, Upload and download

### Community 249 - "MultiExec"
Cohesion: 0.33
Nodes (6): All at once, Limits, MultiExec, Pasting, Turning it off, Turning it on

### Community 250 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 251 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 252 - ".keep_converted"
Cohesion: 0.40
Nodes (3): is_saved(), problem(), settled()

### Community 253 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 255 - "Answer"
Cohesion: 0.33
Nodes (6): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll

### Community 256 - "core/src/i18n.rs"
Cohesion: 0.70
Nodes (3): set_translator(), Translator, TRANSLATOR

### Community 257 - "drawn_in_colors"
Cohesion: 0.40
Nodes (4): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors()

### Community 258 - "bind"
Cohesion: 0.50
Nodes (4): bind(), Listener, pipe_server(), remove_left()

### Community 259 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 260 - "[1.6.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.6.0] - 2026-12-10, Added, Fixed, Security

### Community 262 - ".from_table"
Cohesion: 0.67
Nodes (3): from_parts(), NotStation, station_ok()

### Community 265 - "on"
Cohesion: 0.50
Nodes (4): on, pull_request, push, branches

### Community 266 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 267 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 269 - "Source"
Cohesion: 0.50
Nodes (3): Source, Lotse, MobaXterm

### Community 271 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 273 - "[1.4.1] - 2026-12-07"
Cohesion: 0.67
Nodes (3): [1.4.1] - 2026-12-07, Changed, Fixed

### Community 274 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 275 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 282 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **311 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+306 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2066 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **49 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `window.rs`, `manage.rs`, `MainWindow`, `store.rs`, `RdpTab`, `tunnels.rs`, `gettext`, `settle`, `windows/line.rs`, `sessions.rs`, `NewSessionDialog`, `Error`, `carriers.rs`, `import.rs`, `TunnelEditor`, `SftpBrowser`, `glib`, `windows/terminal.rs`, `TunnelList`, `exchange.rs`, `sftp_browser.rs`, `ExportDialog`, `FtpTab`, `forwards.rs`, `Inner`, `help.rs`, `TabStrip`, `opened.rs`, `linux/ssh.rs`, `transfers.rs`, `ssh_file.rs`, `.new`, `settings.rs`, `src/ftp.rs`, `new_session.rs`, `plain.rs`, `sidebar.rs`, `output.rs`, `document.rs`, `ssh_config.rs`, `tree_actions.rs`, `Inner`, `FilesView`, `RemoteView`, `TransferPanel`, `telnet_and_serial_tabs_talk_to_socat`, `TerminalView`, `linux/line.rs`, `src/askpass.rs`, `client.rs`, `transfer_panel.rs`, `NewSession`, `Band`, `.request`, `Split`, `tab.rs`, `Home`, `linux/terminal.rs`, `ImportDialog`, `chain.rs`, `.done`, `run`, `src/ssh.rs`, `StationList`, `Run`, `Control`, `src/helpers.rs`, `core/src/askpass.rs`, `ssh_config_edit.rs`, `dialogs.rs`, `Link`, `.tree_request`, `gateway.rs`, `TerminalSettings`, `widgets.rs`, `.build`, `telnet`, `windows/ssh.rs`, `import_dialog.rs`, `server_load.rs`, `Note`, `check_dialog`, `remote_ops.rs`, `.new`, `.take`, `page.rs`, `check_port`, `Rail`, `Shown`, `.ask_convert`, `.start`, `.refresh`, `Way`, `ping`, `bind_row`, `port_problem`, `.new`, `.keep_converted`, `row_of`, `Source`?**
  _High betweenness centrality (0.253) - this node is a cross-community bridge._
- **Are the 256 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 256 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _311 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05055772852383022 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `window.rs`, `Form`, `tree_actions.rs`, `MainWindow`, `gettext`, `settle`, `StationList`, `.build`, `new_session.rs`, `NewSession`, `SessionList`, `TunnelList`, `.ask_convert`, `.keep_converted`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07322654462242563 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `README.md`, `rdp/remote.rs`, `vnc.rs`, `Event`, `tab.rs`, `Fake`, `worker.rs`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
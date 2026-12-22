# Graph Report - lotse  (2026-12-22)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.10.1.

## Corpus Check
- 205 files · ~509,283 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 7081 nodes · 17854 edges · 296 communities (255 shown, 41 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1126 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- window.rs
- MainWindow
- manage.rs
- RdpTab
- .join
- gettext
- tunnels.rs
- icons.rs
- store.rs
- sessions.rs
- ImportDialog
- windows.rs
- SftpBrowser
- TabStrip
- windows/line.rs
- TunnelEditor
- help.rs
- Error
- NewSessionDialog
- import.rs
- plain.rs
- FilesView
- forwards.rs
- vnc.rs
- Split
- windows/rdp.rs
- TerminalColors
- ffi.rs
- Status
- theme.rs
- sftp_browser.rs
- carriers.rs
- NewSession
- rdp-test-server.c
- TunnelList
- exchange.rs
- Channel
- shim.c
- mobaxterm.rs
- settings.rs
- ExportDialog
- scancodes.rs
- linux/ssh.rs
- transfers.rs
- windows/terminal.rs
- ssh
- ssh_file.rs
- profile.rs
- opened.rs
- linux/rdp.rs
- glib
- src/remote.rs
- src/ftp.rs
- rdp/remote.rs
- new_session.rs
- SessionList
- sidebar.rs
- Inner
- watch.rs
- chain.rs
- Client
- transfer.rs
- UINT
- FtpTab
- Secret
- ssh_config.rs
- ssh_config_edit.rs
- NewSession
- Question
- super
- extras.rs
- core/src/ftp.rs
- telnet.rs
- windows/shm.rs
- worker.rs
- tree_actions.rs
- output.rs
- Changelog
- clipboard.rs
- rdp_of
- Terminal
- Paths
- Inner
- TransferPanel
- Milestone 5: design round (branch m5-design, from m4-complete)
- linux/line.rs
- Home
- .request
- platform/mod.rs
- TerminalView
- dib.rs
- StationList
- terminal_interface
- document.rs
- Control
- known.rs
- transfer_panel.rs
- check-pool.py
- telnet_and_serial_tabs_talk_to_socat
- ToMain
- ToWorker
- linux/terminal.rs
- preferences.rs
- src/askpass.rs
- client.rs
- Opt
- Suggestions
- rail.rs
- .done
- RemoteView
- toolbar.rs
- widgets.rs
- src/ssh.rs
- Preferences
- surface.rs
- run
- WinTerminal
- rdp-worker-test.py
- TestRows
- Event
- Run
- Inner
- env
- Link
- OpenSsh
- Session
- src/helpers.rs
- core/src/askpass.rs
- unix.rs
- vnc.c
- Canvas
- Fake
- Event
- terminal_log.rs
- ipc.rs
- testdir.rs
- build.rs
- Configuration files
- linux
- ftp_tab.rs
- windows/ssh.rs
- telnet
- gateway.rs
- .build
- path
- Launcher
- themes.rs
- Architecture
- linux/shm.rs
- .drag_content
- core/src/helpers.rs
- Porting Lotse to macOS and Windows
- .github/workflows/ci.yml
- with
- Widget
- check-pool-test.py
- palette.rs
- files/mod.rs
- none.rs
- proto.rs
- ClipMode
- Found
- vendor-finish.py
- Toolbar
- Form
- session.rs
- run
- fs
- .decode
- server_load.rs
- Target
- build-site.py
- Verifier
- Added
- UINT
- KeyKind
- index.md
- Note
- io.rs
- write
- Lotse UI design
- RDP
- check_dialog
- logins
- remote_ops.rs
- Clicked
- pathbuf
- recent.rs
- connection_notice
- stdio
- Releasing Lotse
- .ask_convert
- RemoteFiles
- .take
- Ending
- Decisions (nightly-m1)
- The window
- Conn
- check_port
- Band
- linux/keyring.rs
- .refresh
- icon-sheet.py
- Lotse
- Parsed
- Session
- README.md
- Packaging and delivery
- Guides
- windows
- keys.rs
- Shown
- ui-test.sh
- respond
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- .login_message
- Writer
- 11. Planned crate structure
- rfbClient
- ping
- .spawn
- .fetch
- Lock
- github-release.py
- Milestone 1
- Button
- bind_row
- Troubleshooting
- serve_on
- entry_icon
- Escape
- arguments
- session
- Installation
- MultiExec
- Security
- Tunnels
- linux
- first_answer
- viewers.rs
- .with_c_str
- Lotse and MobaXterm
- Contributing
- The file browser
- SSH sessions
- drawn_in_colors
- Lotse
- release.sh
- run
- answer
- Answer
- core/src/i18n.rs
- Toolbar
- keep
- [1.4.0] - 2026-12-04
- [1.5.2] - 2026-12-09
- [1.7.0] - 2026-12-10
- [1.8.0] - 2026-12-14
- Request
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- .show_serial
- Fault
- Selected
- Policy
- [1.2.0] - 2026-12-02
- [1.3.0] - 2026-12-03
- Lotse
- Known limits
- shortcuts.md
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

## Communities (296 total, 41 thin omitted)

### Community 0 - "window.rs"
Cohesion: 0.05
Nodes (105): wait_until_idle(), a_session_ends_well_by_its_exit_code(), bad_symbols(), build_sidebar(), capture(), CHECK_INTERVAL, CHECK_TIME, close_tab() (+97 more)

### Community 1 - "MainWindow"
Cohesion: 0.05
Nodes (8): wrap(), endpoint_parts(), explain_way(), load_wanted(), MainWindow, open_ftp_address(), Session, unique_title()

### Community 2 - "manage.rs"
Cohesion: 0.07
Nodes (92): read(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out() (+84 more)

### Community 3 - "RdpTab"
Cohesion: 0.05
Nodes (7): has_text(), login(), Certificate, RdpTab, same_place(), answer(), buttons_without_text()

### Community 4 - ".join"
Cohesion: 0.08
Nodes (76): shortcuts_dialog(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), activate(), activating_a_host_row_starts_ssh(), Ssh, alive(), answer_paste(), answer_question() (+68 more)

### Community 5 - "gettext"
Cohesion: 0.05
Nodes (31): prepare_folder(), DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), read(), main() (+23 more)

### Community 6 - "tunnels.rs"
Cohesion: 0.05
Nodes (62): tunnel_count(), a_failed_login_names_the_station(), apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone() (+54 more)

### Community 7 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 8 - "store.rs"
Cohesion: 0.08
Nodes (67): gettext(), include_needed(), ssh_name_is_free(), load_all(), same_name(), load(), own_config(), set_own_config() (+59 more)

### Community 9 - "sessions.rs"
Cohesion: 0.08
Nodes (53): Item, Table, Step, At, Key, walk(), problems_name_file_and_line(), bad_entries_are_reported() (+45 more)

### Community 10 - "ImportDialog"
Cohesion: 0.05
Nodes (26): Choice, Rename, Replace, Skip, Report, Way, AsInFile, Remove (+18 more)

### Community 11 - "windows.rs"
Cohesion: 0.07
Nodes (47): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+39 more)

### Community 12 - "SftpBrowser"
Cohesion: 0.05
Nodes (4): CommandSource, permission_grid(), pipe_start(), SftpBrowser

### Community 13 - "TabStrip"
Cohesion: 0.07
Nodes (23): CloseHandler, HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_icon(), kind_image() (+15 more)

### Community 14 - "windows/line.rs"
Cohesion: 0.03
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 15 - "TunnelEditor"
Cohesion: 0.07
Nodes (16): problem(), arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots() (+8 more)

### Community 16 - "help.rs"
Cohesion: 0.06
Nodes (38): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT (+30 more)

### Community 17 - "Error"
Cohesion: 0.07
Nodes (23): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of(), Client, Ftp (+15 more)

### Community 18 - "NewSessionDialog"
Cohesion: 0.04
Nodes (3): entry(), folder_text(), NewSessionDialog

### Community 19 - "import.rs"
Cohesion: 0.09
Nodes (37): entries(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole() (+29 more)

### Community 20 - "plain.rs"
Cohesion: 0.06
Nodes (33): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow, .ALL (+25 more)

### Community 21 - "FilesView"
Cohesion: 0.08
Nodes (16): arrow(), Call, column(), DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay() (+8 more)

### Community 22 - "forwards.rs"
Cohesion: 0.10
Nodes (42): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+34 more)

### Community 23 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 24 - "Split"
Cohesion: 0.08
Nodes (12): arrangement(), Group, halve(), MOST, Pane, PaneAction, Close, TakeOut (+4 more)

### Community 25 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (9): ending(), endings(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis(), wait_for() (+1 more)

### Community 26 - "TerminalColors"
Cohesion: 0.06
Nodes (40): chosen(), Preset, preset(), PRESETS, presets_set_three_values_and_are_recognized(), Accent, .ALL, Blue (+32 more)

### Community 27 - "ffi.rs"
Cohesion: 0.07
Nodes (45): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_FILES (+37 more)

### Community 28 - "Status"
Cohesion: 0.04
Nodes (50): After 1.9.0: pictures, README and manual page, After 1.9.0: toward Debian unstable, After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested (+42 more)

### Community 29 - "theme.rs"
Cohesion: 0.09
Nodes (40): watch_theme(), accent_rule(), adw_accent(), apply_scheme(), built_in_title(), color_choices(), CSS, DRACULA (+32 more)

### Community 30 - "sftp_browser.rs"
Cohesion: 0.12
Nodes (28): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), clear_drag_cache(), delete_question(), drag_base(), drag_folder(), DRAG_KEPT (+20 more)

### Community 31 - "carriers.rs"
Cohesion: 0.06
Nodes (32): Carrier, CHECK_TIME, end_all_own(), end_own(), failure_lines(), forget_all(), hold(), is_starting() (+24 more)

### Community 32 - "NewSession"
Cohesion: 0.06
Nodes (38): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+30 more)

### Community 33 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (16): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+8 more)

### Community 34 - "TunnelList"
Cohesion: 0.09
Nodes (9): forget_jumps(), jumps(), learn_jumps(), notes(), title(), version(), Row, TunnelDialog (+1 more)

### Community 35 - "exchange.rs"
Cohesion: 0.12
Nodes (27): candidate(), Chosen, describe(), Entry, entry_of(), export(), export_mobaxterm(), export_page() (+19 more)

### Community 36 - "Channel"
Cohesion: 0.11
Nodes (18): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+10 more)

### Community 37 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events(), lotse_rdp_clip_offer() (+21 more)

### Community 38 - "mobaxterm.rs"
Cohesion: 0.10
Nodes (42): a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), by_name(), byte_of(), decode(), decode_link(), encode() (+34 more)

### Community 39 - "settings.rs"
Cohesion: 0.12
Nodes (40): ACCENT, accent_and_news_are_kept(), CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed() (+32 more)

### Community 40 - "ExportDialog"
Cohesion: 0.08
Nodes (11): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+3 more)

### Community 41 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 42 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (28): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+20 more)

### Community 43 - "transfers.rs"
Cohesion: 0.10
Nodes (33): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below(), existing_files_are_only_replaced_when_the_user_says_so() (+25 more)

### Community 44 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (16): end_all(), BytesFn, Callbacks, Child, exit_code(), full_path(), literal(), local_shell() (+8 more)

### Community 45 - "ssh"
Cohesion: 0.10
Nodes (28): Command, Gateway, environment(), alive(), askpass_program(), connect(), Holder, log_in() (+20 more)

### Community 46 - "ssh_file.rs"
Cohesion: 0.10
Nodes (38): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), COLORS, COMMENT, comments_behind_values_are_no_values(), compression_is_switched_and_a_proxy_command_stays() (+30 more)

### Community 47 - "profile.rs"
Cohesion: 0.10
Nodes (23): line_at(), Lines, lines_of_keys_and_entries_are_found(), Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find() (+15 more)

### Community 48 - "opened.rs"
Cohesion: 0.11
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 49 - "linux/rdp.rs"
Cohesion: 0.09
Nodes (15): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+7 more)

### Community 50 - "glib"
Cohesion: 0.09
Nodes (15): listens(), PROBE_TIME, TIME, CHANGES, VERSIONS, is_ignored(), PATIENCE, watch_end_signals() (+7 more)

### Community 51 - "src/remote.rs"
Cohesion: 0.08
Nodes (34): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+26 more)

### Community 52 - "src/ftp.rs"
Cohesion: 0.10
Nodes (26): ANONYMOUS_PASSWORD, folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 53 - "rdp/remote.rs"
Cohesion: 0.15
Nodes (23): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+15 more)

### Community 54 - "new_session.rs"
Cohesion: 0.06
Nodes (18): ADVANCED, BOOKMARK, CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE, HOST_LINE, NETWORK, OnSaved (+10 more)

### Community 55 - "SessionList"
Cohesion: 0.09
Nodes (4): also_named(), SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 56 - "sidebar.rs"
Cohesion: 0.06
Nodes (20): chosen_symbol(), drag_source(), Dragged, drop_target(), FOCUS_AND_SELECT, KEYBOARD_TO_TREE, LAYOUT_FRAMES, LoadedHandler (+12 more)

### Community 57 - "Inner"
Cohesion: 0.11
Nodes (9): add_keys(), add_mouse(), create_terminal(), Inner, Listener, Note, Ended, Event (+1 more)

### Community 58 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 59 - "chain.rs"
Cohesion: 0.11
Nodes (31): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), Fault (+23 more)

### Community 60 - "Client"
Cohesion: 0.09
Nodes (7): a_file_with_a_wrong_size_is_read_to_its_end(), Client, connect(), files_of_a_real_server(), Handle, the_process_ends_with_the_client(), children()

### Community 61 - "transfer.rs"
Cohesion: 0.12
Nodes (18): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+10 more)

### Community 62 - "UINT"
Cohesion: 0.12
Nodes (20): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_contents(), clip_server_data(), clip_server_formats(), clip_server_request(), delegate_answer() (+12 more)

### Community 63 - "FtpTab"
Cohesion: 0.12
Nodes (9): Ftp, FtpTab, live(), place(), State, Connected, Connecting, Stopped (+1 more)

### Community 64 - "Secret"
Cohesion: 0.12
Nodes (15): Account, Passwords, Secret, account(), Keyring, credentials_are_stored_and_found(), escape(), Keyring (+7 more)

### Community 65 - "ssh_config.rs"
Cohesion: 0.11
Nodes (27): admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported(), includes() (+19 more)

### Community 66 - "ssh_config_edit.rs"
Cohesion: 0.17
Nodes (31): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+23 more)

### Community 67 - "NewSession"
Cohesion: 0.14
Nodes (5): Found, config_problem(), fill(), include_question(), NewSession

### Community 68 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 69 - "super"
Cohesion: 0.07
Nodes (14): decode(), plain_absolute_paths_are_accepted(), layouts(), windows_layout(), a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler (+6 more)

### Community 70 - "extras.rs"
Cohesion: 0.08
Nodes (22): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+14 more)

### Community 71 - "core/src/ftp.rs"
Cohesion: 0.11
Nodes (27): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+19 more)

### Community 72 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 73 - "windows/shm.rs"
Cohesion: 0.10
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 74 - "worker.rs"
Cohesion: 0.11
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 75 - "tree_actions.rs"
Cohesion: 0.15
Nodes (25): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+17 more)

### Community 76 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 77 - "Changelog"
Cohesion: 0.06
Nodes (31): [1.10.0] - 2026-12-18, [1.10.1] - 2026-12-22, [1.1.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, [1.5.0] - 2026-12-08, [1.6.0] - 2026-12-10 (+23 more)

### Community 78 - "clipboard.rs"
Cohesion: 0.09
Nodes (17): has_files(), has_image(), Pending, PendingImage, PNG, read_files(), RemoteContent, .NAME (+9 more)

### Community 79 - "rdp_of"
Cohesion: 0.11
Nodes (21): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), forget_password() (+13 more)

### Community 80 - "Terminal"
Cohesion: 0.08
Nodes (7): Directory, Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 81 - "Paths"
Cohesion: 0.10
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 82 - "Inner"
Cohesion: 0.13
Nodes (7): change_ways(), Host, folder_menu(), host_menu(), hosts_menu(), Inner, is_heading()

### Community 83 - "TransferPanel"
Cohesion: 0.11
Nodes (3): speed_text(), TransferPanel, empty_line()

### Community 84 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.07
Nodes (30): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issue 42, part B (2026-12-14), Issues 32 to 37 (2026-12-10), Issues 44 to 49 (2026-12-14) (+22 more)

### Community 85 - "linux/line.rs"
Cohesion: 0.12
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 86 - "Home"
Cohesion: 0.11
Nodes (8): Home, tile(), bind_row(), host_icon(), host_kind(), tab_kind(), kind_name(), empty_state()

### Community 87 - ".request"
Cohesion: 0.13
Nodes (21): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+13 more)

### Community 88 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 90 - "dib.rs"
Cohesion: 0.12
Nodes (25): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+17 more)

### Community 92 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 93 - "document.rs"
Cohesion: 0.14
Nodes (17): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_ends_a_mark_and_an_open_end_are_kept(), parse() (+9 more)

### Community 94 - "Control"
Cohesion: 0.14
Nodes (11): Reply, Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control (+3 more)

### Community 95 - "known.rs"
Cohesion: 0.16
Nodes (24): accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER, hosts_without_regard_to_case() (+16 more)

### Community 96 - "transfer_panel.rs"
Cohesion: 0.12
Nodes (11): Active, ActiveRow, collect_texts(), Finished, Inner, request_name(), result_text(), results_name_what_was_left_out_and_why() (+3 more)

### Community 97 - "check-pool.py"
Cohesion: 0.13
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 98 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.10
Nodes (11): answer_asked(), command_line_connects_by_name(), Counterpart, find_row(), ftp_log_in(), ftp_question(), ftp_tabs_with_keyring_warn_ask_and_show_files(), LoadState (+3 more)

### Community 99 - "ToMain"
Cohesion: 0.07
Nodes (25): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+17 more)

### Community 100 - "ToWorker"
Cohesion: 0.07
Nodes (27): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardFiles, ClipboardImage, ClipboardImageRequest, ClipboardKinds (+19 more)

### Community 101 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), press_key() (+10 more)

### Community 102 - "preferences.rs"
Cohesion: 0.10
Nodes (16): accent_title(), APPEARANCE, BUTTONS, draw_look(), GENERAL, group(), only_modifier(), page() (+8 more)

### Community 103 - "src/askpass.rs"
Cohesion: 0.10
Nodes (17): BINDING, exchange(), helper_main(), left_by(), login_of(), only_what_ended_runs_left_is_taken_away(), open_pipe(), parent_host() (+9 more)

### Community 104 - "client.rs"
Cohesion: 0.09
Nodes (14): a_large_directory_is_listed(), ANSWER_SECONDS, attributes(), Inner, LOGIN_SECONDS, MAX_CHUNK, MAX_COMPLAINT, MAX_ENTRIES (+6 more)

### Community 105 - "Opt"
Cohesion: 0.09
Nodes (22): apply(), Change, Forwards, Set, changes(), Opt, Agent, .ALL (+14 more)

### Community 106 - "Suggestions"
Cohesion: 0.11
Nodes (8): BESIDE, close_on_click_beside(), is_beside(), matching(), MAX, MAX_HEIGHT, Suggestions, suggestions_contain_the_text_and_skip_what_is_typed_in_full()

### Community 107 - "rail.rs"
Cohesion: 0.09
Nodes (8): HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list(), Turned, .NAME

### Community 108 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 109 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 110 - "toolbar.rs"
Cohesion: 0.11
Nodes (15): apply_shortcuts(), changeable_shortcuts(), COMPACT, HELP_KEY, LARGE, not_opened(), open_file(), open_settings() (+7 more)

### Community 111 - "widgets.rs"
Cohesion: 0.13
Nodes (15): describe(), add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), content(), is_beside() (+7 more)

### Community 112 - "src/ssh.rs"
Cohesion: 0.17
Nodes (20): a_login_of_its_own_forwards_by_itself(), argv_without_control_socket(), check_command(), command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), files_log_in_by_themselves_with_the_command_of_the_tab(), forward_spec(), gateway_command() (+12 more)

### Community 113 - "Preferences"
Cohesion: 0.17
Nodes (8): Settings, Actions, Change, keys_label(), Preferences, changeable(), keys_problem(), same_keys()

### Community 114 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 115 - "run"
Cohesion: 0.23
Nodes (4): run(), is_parent(), Link, WeakBrowser

### Community 117 - "rdp-worker-test.py"
Cohesion: 0.14
Nodes (7): Two tests that failed now and then (2026-12-09), short(), start(), wait(), facts(), main(), serve()

### Community 118 - "TestRows"
Cohesion: 0.10
Nodes (4): combo(), KeyRow, switch(), TestRows

### Community 119 - "Event"
Cohesion: 0.13
Nodes (17): Event, Certificate, ClipboardFilesRequest, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest (+9 more)

### Community 120 - "Run"
Cohesion: 0.22
Nodes (9): create_part(), local_folder(), Part, Run, shown(), Stop, Cancelled, Failed (+1 more)

### Community 121 - "Inner"
Cohesion: 0.09
Nodes (9): SortKey, Modified, Name, Size, FileActivated, FollowToggled, Inner, KEYS (+1 more)

### Community 122 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 123 - "Link"
Cohesion: 0.13
Nodes (4): Busy, Link, Login, again()

### Community 124 - "OpenSsh"
Cohesion: 0.12
Nodes (11): a_login_that_goes_into_the_background_ignores_the_hangup(), Errors, File, Terminal, jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving(), proxy_command() (+3 more)

### Community 125 - "Session"
Cohesion: 0.16
Nodes (5): Kind, Image, Text, program(), Session

### Community 126 - "src/helpers.rs"
Cohesion: 0.13
Nodes (13): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), KEYGEN_TIME, keys_are_linked_into_place_and_never_replace_a_file(), make_key() (+5 more)

### Community 127 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 128 - "unix.rs"
Cohesion: 0.19
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 129 - "vnc.c"
Cohesion: 0.16
Nodes (15): handle(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free(), lotse_vnc_key(), lotse_vnc_new(), lotse_vnc_pixels() (+7 more)

### Community 130 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 131 - "Fake"
Cohesion: 0.24
Nodes (9): a_flood_does_not_starve_the_main_loop(), clipboard_requests_go_out_one_at_a_time(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit() (+1 more)

### Community 132 - "Event"
Cohesion: 0.12
Nodes (14): Event, Ask, AskDirect, LeftBehind, Progress, Finish, listed(), RemotePart (+6 more)

### Community 133 - "terminal_log.rs"
Cohesion: 0.16
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 134 - "ipc.rs"
Cohesion: 0.19
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 135 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 136 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 137 - "Configuration files"
Cohesion: 0.10
Nodes (21): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/themes/NAME.toml (+13 more)

### Community 138 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 139 - "ftp_tab.rs"
Cohesion: 0.15
Nodes (11): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, split_user(), Trust, Always (+3 more)

### Community 140 - "windows/ssh.rs"
Cohesion: 0.17
Nodes (9): Resolved, a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name() (+1 more)

### Community 141 - "telnet"
Cohesion: 0.17
Nodes (14): console_modes(), input_mode(), main(), mode_of(), other_arguments_are_not_for_this(), output_mode(), Own, pump_input() (+6 more)

### Community 142 - "gateway.rs"
Cohesion: 0.13
Nodes (13): a_free_port_is_free_and_another_than_one_in_use(), free_port(), gateways_are_read_written_and_checked(), gateways_cannot_reach_a_shell(), HOST, KEYS, messages_name_the_gateway_or_the_station(), PORT (+5 more)

### Community 143 - ".build"
Cohesion: 0.17
Nodes (10): beside(), block(), choice(), chooser(), note(), noted(), switch(), tile() (+2 more)

### Community 144 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 145 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 146 - "themes.rs"
Cohesion: 0.26
Nodes (17): a_copy_is_a_new_file_that_reads_the_same(), Colors, colors_are_only_hex(), exists(), folder(), load(), MAX_FILES, MAX_NAME (+9 more)

### Community 147 - "Architecture"
Cohesion: 0.11
Nodes (18): Architecture, Clipboard, Configuration files, Crates, End of a worker, Messages, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`) (+10 more)

### Community 148 - "linux/shm.rs"
Cohesion: 0.22
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 149 - ".drag_content"
Cohesion: 0.16
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 150 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 151 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 152 - ".github/workflows/ci.yml"
Cohesion: 0.11
Nodes (17): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+9 more)

### Community 153 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 154 - "Widget"
Cohesion: 0.15
Nodes (11): buttons_below(), capture_widget(), carries_action(), find_below(), find_widget(), folders_are_offered_where_a_folder_is_typed(), pick_suggestion(), press_beside_suggestions() (+3 more)

### Community 155 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 156 - "palette.rs"
Cohesion: 0.25
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 157 - "files/mod.rs"
Cohesion: 0.18
Nodes (11): write(), write(), Access, .PRIVATE, create_new(), create_private_dir(), create_private_dirs(), is_private() (+3 more)

### Community 158 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 159 - "proto.rs"
Cohesion: 0.15
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 160 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 161 - "Found"
Cohesion: 0.23
Nodes (13): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, lines_of() (+5 more)

### Community 162 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 163 - "Toolbar"
Cohesion: 0.17
Nodes (7): TOOLBARS, help_menu(), Item, menus(), Toolbar, tools_menu(), view_menu()

### Community 164 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 165 - "session.rs"
Cohesion: 0.15
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 166 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 167 - "fs"
Cohesion: 0.17
Nodes (9): expand(), host_patterns_know_no_sets(), matches(), wildcards(), Earlier, list_matches(), Place, Scope (+1 more)

### Community 169 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 170 - "Target"
Cohesion: 0.16
Nodes (8): command_with_config(), plain(), Target, target(), TargetError, Empty, Invalid, valid_targets()

### Community 171 - "build-site.py"
Cohesion: 0.26
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 173 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 174 - "UINT"
Cohesion: 0.17
Nodes (6): clip_contents(), clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 175 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 177 - "Note"
Cohesion: 0.16
Nodes (11): a_hidden_name_stays_within_255_bytes(), Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, part_name() (+3 more)

### Community 178 - "io.rs"
Cohesion: 0.23
Nodes (7): block_on(), commands_succeed_fail_or_run_out_of_time(), enter(), runtime(), spawn(), start(), work_that_panics_is_reported()

### Community 179 - "write"
Cohesion: 0.19
Nodes (14): is_replaceable(), open_without_blocking(), backup_path(), copied(), copied_already(), is_backup_of(), prune(), without_a_copy_nothing_is_written_in_any_order() (+6 more)

### Community 180 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 181 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 182 - "check_dialog"
Cohesion: 0.22
Nodes (5): check_dialog(), KeyDialog, kind_names(), passphrase_problem(), show_public_key()

### Community 183 - "logins"
Cohesion: 0.19
Nodes (9): close(), Login, LOGINS, logins(), mark(), Purpose, Files, Tunnels (+1 more)

### Community 184 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 185 - "Clicked"
Cohesion: 0.27
Nodes (7): Clicked, Folder, Hosts, Nothing, clicked_of(), names_to(), row_of()

### Community 186 - "pathbuf"
Cohesion: 0.27
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 187 - "recent.rs"
Cohesion: 0.32
Nodes (12): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+4 more)

### Community 188 - "connection_notice"
Cohesion: 0.21
Nodes (10): argv_with_control_socket(), printable(), connection_notice(), Endpoint, frame(), jumps_from_settings(), one_line(), the_connection_notice_is_framed_and_printable() (+2 more)

### Community 189 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 190 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 192 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 193 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 194 - "Ending"
Cohesion: 0.18
Nodes (4): Ending, Crashed, Exited, Received

### Community 195 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 196 - "The window"
Cohesion: 0.17
Nodes (12): First steps, Opening a session from the command line, Own colors of the terminals, Quick connect, Settings, Sidebar and session tree, Split view, Starting Lotse (+4 more)

### Community 198 - "check_port"
Cohesion: 0.21
Nodes (12): Check, Ping, check_port(), first_line(), ping_text(), Port, Failed, Open (+4 more)

### Community 200 - "linux/keyring.rs"
Cohesion: 0.36
Nodes (8): keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store(), PASSWORD_MAX, service(), store(), strings()

### Community 203 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 204 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 205 - "Parsed"
Cohesion: 0.33
Nodes (8): Call, from_link(), from_links(), from_tree(), Lines<'a>, parse_html(), tree_calls(), unescape_html()

### Community 206 - "Session"
Cohesion: 0.29
Nodes (4): Release preparation of 1.4.0 (2026-12-04), SSH without the Include line (2026-12-09), Threads and runtimes, Session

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

### Community 211 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 212 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 213 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 214 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 215 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 216 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 217 - ".login_message"
Cohesion: 0.27
Nodes (6): Failure, Refused, Target, Unreachable, login_failure(), what_ssh_said_tells_the_failure_apart()

### Community 219 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 220 - "rfbClient"
Cohesion: 0.36
Nodes (8): damage(), keep_text(), of(), on_latin1(), on_password(), on_size(), on_update(), on_utf8()

### Community 221 - "ping"
Cohesion: 0.24
Nodes (7): keys_are_made_with_the_passphrase_from_a_pipe(), output(), ping(), resolve(), run(), sshd_ping_and_resolve_on_this_host(), mode()

### Community 224 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 225 - "github-release.py"
Cohesion: 0.31
Nodes (3): call(), main(), Stop

### Community 226 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 227 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 228 - "bind_row"
Cohesion: 0.29
Nodes (5): bind_row(), now(), row_texts(), rows_show_sizes_of_files_and_dates_by_their_age(), setup_row()

### Community 229 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 230 - "serve_on"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), files_askpass()

### Community 231 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 232 - "Escape"
Cohesion: 0.25
Nodes (6): Escape, None, Sequence, Single, Started, Line

### Community 233 - "arguments"
Cohesion: 0.33
Nodes (5): Arg, Number, Text, arguments(), escaped()

### Community 234 - "session"
Cohesion: 0.29
Nodes (6): is_logout(), jump_hosts_keep_their_order(), jumps(), printable(), session(), way_problem()

### Community 235 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 236 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 237 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 238 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 239 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 240 - "first_answer"
Cohesion: 0.38
Nodes (5): Answer, Cancelled, Given, Late, first_answer()

### Community 241 - "viewers.rs"
Cohesion: 0.47
Nodes (3): open_as_text(), show_in_folder(), system_program()

### Community 243 - "Lotse and MobaXterm"
Cohesion: 0.33
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 244 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 245 - "The file browser"
Cohesion: 0.33
Nodes (6): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, The files of an RDP tab, Upload and download

### Community 246 - "SSH sessions"
Cohesion: 0.33
Nodes (6): Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 247 - "drawn_in_colors"
Cohesion: 0.33
Nodes (5): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors(), pixel()

### Community 248 - "Lotse"
Cohesion: 0.33
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 249 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 250 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 251 - "answer"
Cohesion: 0.40
Nodes (6): a_failing_command_tells_what_it_said(), answer(), Failure, Said, Start, Time

### Community 252 - "Answer"
Cohesion: 0.33
Nodes (6): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll

### Community 253 - "core/src/i18n.rs"
Cohesion: 0.70
Nodes (3): set_translator(), Translator, TRANSLATOR

### Community 254 - "Toolbar"
Cohesion: 0.40
Nodes (3): Toolbar, Compact, Large

### Community 255 - "keep"
Cohesion: 0.50
Nodes (4): keep(), note(), on_error(), on_log()

### Community 256 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 257 - "[1.5.2] - 2026-12-09"
Cohesion: 0.50
Nodes (4): [1.5.2] - 2026-12-09, Added, Changed, Fixed

### Community 258 - "[1.7.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.7.0] - 2026-12-10, Added, Changed, Fixed

### Community 259 - "[1.8.0] - 2026-12-14"
Cohesion: 0.50
Nodes (4): [1.8.0] - 2026-12-14, Added, Changed, Fixed

### Community 261 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 262 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 267 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 268 - "Selected"
Cohesion: 0.50
Nodes (4): Selected, Folder, Host, Nothing

### Community 269 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 270 - "[1.2.0] - 2026-12-02"
Cohesion: 0.67
Nodes (3): [1.2.0] - 2026-12-02, Added, Changed

### Community 271 - "[1.3.0] - 2026-12-03"
Cohesion: 0.67
Nodes (3): [1.3.0] - 2026-12-03, Added, Fixed

### Community 272 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 273 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 279 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **336 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+331 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2171 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **41 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `window.rs`, `MainWindow`, `manage.rs`, `RdpTab`, `.join`, `tunnels.rs`, `store.rs`, `sessions.rs`, `ImportDialog`, `SftpBrowser`, `TabStrip`, `windows/line.rs`, `TunnelEditor`, `help.rs`, `Error`, `NewSessionDialog`, `import.rs`, `plain.rs`, `FilesView`, `forwards.rs`, `Split`, `theme.rs`, `sftp_browser.rs`, `carriers.rs`, `NewSession`, `TunnelList`, `exchange.rs`, `mobaxterm.rs`, `settings.rs`, `ExportDialog`, `linux/ssh.rs`, `transfers.rs`, `windows/terminal.rs`, `ssh`, `ssh_file.rs`, `opened.rs`, `glib`, `src/ftp.rs`, `new_session.rs`, `sidebar.rs`, `chain.rs`, `Client`, `FtpTab`, `ssh_config.rs`, `ssh_config_edit.rs`, `NewSession`, `super`, `tree_actions.rs`, `output.rs`, `Inner`, `TransferPanel`, `linux/line.rs`, `Home`, `TerminalView`, `StationList`, `document.rs`, `Control`, `transfer_panel.rs`, `linux/terminal.rs`, `preferences.rs`, `src/askpass.rs`, `client.rs`, `Suggestions`, `rail.rs`, `.done`, `toolbar.rs`, `widgets.rs`, `src/ssh.rs`, `Preferences`, `run`, `Run`, `Inner`, `Link`, `src/helpers.rs`, `core/src/askpass.rs`, `ftp_tab.rs`, `windows/ssh.rs`, `telnet`, `gateway.rs`, `.build`, `themes.rs`, `Toolbar`, `server_load.rs`, `Note`, `check_dialog`, `remote_ops.rs`, `Clicked`, `.ask_convert`, `.take`, `check_port`, `.refresh`, `Shown`, `ping`, `bind_row`?**
  _High betweenness centrality (0.229) - this node is a cross-community bridge._
- **Are the 276 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 276 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _336 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.04541935483870968 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `window.rs`, `MainWindow`, `TunnelList`, `NewSession`, `Form`, `.join`, `.show_serial`, `Suggestions`, `tree_actions.rs`, `.build`, `new_session.rs`, `forwards.rs`, `StationList`, `.ask_convert`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Should `MainWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.049862258953168044 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `Fake`, `super`, `worker.rs`, `README.md`, `vnc.rs`, `rdp/remote.rs`, `Event`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._
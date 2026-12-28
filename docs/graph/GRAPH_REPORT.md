# Graph Report - lotse  (2026-12-28)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.11.0.

## Corpus Check
- 208 files · ~519,855 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 7206 nodes · 18256 edges · 302 communities (262 shown, 40 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1172 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- manage.rs
- window.rs
- sessions.rs
- MainWindow
- NewSessionDialog
- RdpTab
- .join
- icons.rs
- tunnels.rs
- ImportDialog
- store.rs
- mobaxterm.rs
- TabStrip
- help.rs
- Split
- forwards.rs
- TunnelEditor
- SftpBrowser
- windows/line.rs
- gettext
- gettext
- windows/rdp.rs
- vnc.rs
- paths
- .new
- FilesView
- client.rs
- FtpTab
- ffi.rs
- Status
- NewSession
- ssh
- theme.rs
- sftp_browser.rs
- linux/rdp.rs
- rdp-test-server.c
- ExportDialog
- clipboard.rs
- Error
- linux/ssh.rs
- Channel
- src/ftp.rs
- shim.c
- io.rs
- exchange.rs
- ssh_file.rs
- scancodes.rs
- opened.rs
- windows/keyring.rs
- transfers.rs
- rdp/remote.rs
- new_session.rs
- windows/terminal.rs
- ssh_config.rs
- core/src/ftp.rs
- watch.rs
- glib
- SessionList
- Inner
- Question
- TransferPanel
- src/helpers.rs
- UINT
- kind.rs
- profile.rs
- output.rs
- document.rs
- telnet.rs
- tree_actions.rs
- Changelog
- Preferences
- worker.rs
- transfer.rs
- masters.rs
- windows/shm.rs
- rdp_of
- Terminal
- dialogs.rs
- Inner
- Milestone 5: design round (branch m5-design, from m4-complete)
- sidebar.rs
- .setup_menu
- preferences.rs
- chain.rs
- extras.rs
- src/remote.rs
- linux/line.rs
- WinTerminal
- .request
- TerminalView
- .take
- terminal_interface
- src/askpass.rs
- platform/mod.rs
- Accent
- Home
- StationList
- check-pool.py
- ToWorker
- src/ssh.rs
- linux/terminal.rs
- NewSession
- known.rs
- Inner
- Suggestions
- rail.rs
- .done
- Link
- RemoteView
- Gateway
- transfer_panel.rs
- surface.rs
- run
- PortsDialog
- Run
- ssh_config_edit.rs
- Opt
- Control
- widgets.rs
- ftps_server.py
- load
- ToMain
- settings.rs
- find
- linux/shm.rs
- env
- src/ports.rs
- Event
- Event
- toolbar.rs
- core/src/askpass.rs
- unix.rs
- pathbuf
- vnc.c
- Canvas
- tab.rs
- Fake
- testdir.rs
- build.rs
- themes.rs
- Configuration files
- linux
- OpenSsh
- Session
- terminal_log.rs
- Serial
- .decode
- dib.rs
- path
- Found
- Launcher
- Architecture
- telnet
- windows.rs
- core/src/helpers.rs
- Porting Lotse to macOS and Windows
- .github/workflows/ci.yml
- with
- ssh_masters.rs
- check-pool-test.py
- palette.rs
- windows/ssh.rs
- none.rs
- ClipMode
- vendor-finish.py
- ipc.rs
- Form
- .refresh
- run
- local.rs
- folds.rs
- server_load.rs
- start
- .present
- build-site.py
- .build
- Added
- UINT
- super
- .drag_content
- files/mod.rs
- .login_message
- proto.rs
- TerminalColors
- Target
- index.md
- Toolbar
- Band
- session.rs
- Note
- KeyKind
- recent.rs
- .name
- TargetError
- Lotse UI design
- RDP
- remote_ops.rs
- stdio
- Releasing Lotse
- The window
- Handle
- SystemPaths
- changeable
- RemoteFiles
- Start
- .take
- Ending
- core/src/news.rs
- pixels.rs
- Decisions (nightly-m1)
- Conn
- rdp-worker-test.py
- logins
- icon-sheet.py
- Verifier
- Lotse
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
- Writer
- 11. Planned crate structure
- rfbClient
- .spawn
- .new
- Lock
- github-release.py
- clipboard_requests_go_out_one_at_a_time
- Milestone 1
- core/src/ports.rs
- Button
- .file
- bind_row
- Troubleshooting
- main
- entry_icon
- .attach
- Installation
- MultiExec
- Security
- SSH sessions
- Tunnels
- linux
- menus
- viewers.rs
- Fault
- Lotse and MobaXterm
- Contributing
- The file browser
- Lotse
- release.sh
- core/src/i18n.rs
- Speed
- keep
- drawn_in_colors
- Entry
- [1.4.0] - 2026-12-04
- [1.5.2] - 2026-12-09
- [1.6.0] - 2026-12-10
- [1.8.0] - 2026-12-14
- Request
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- .show_serial
- Fault
- Selected
- Policy
- [1.1.0] - 2026-12-02
- [1.3.0] - 2026-12-03
- [1.8.1] - 2026-12-14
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
1. `gettext()` - 357 edges
2. `MainWindow` - 202 edges
3. `NewSessionDialog` - 136 edges
4. `RdpTab` - 123 edges
5. `SftpBrowser` - 114 edges
6. `gettext()` - 95 edges
7. `paths()` - 67 edges
8. `NewSession` - 65 edges
9. `settle()` - 63 edges
10. `Tunnel` - 61 edges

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
- 2-file cycle: `core/src/manage/kind.rs -> core/src/ssh_file.rs -> core/src/manage/kind.rs`
- 2-file cycle: `core/src/ssh_file.rs -> core/src/store.rs -> core/src/ssh_file.rs`
- 2-file cycle: `core/src/manage.rs -> core/src/manage/kind.rs -> core/src/manage.rs`
- 3-file cycle: `core/src/manage.rs -> core/src/ssh_file.rs -> core/src/manage/kind.rs -> core/src/manage.rs`
- 3-file cycle: `core/src/manage/kind.rs -> core/src/store.rs -> core/src/ssh_file.rs -> core/src/manage/kind.rs`
- 3-file cycle: `core/src/manage.rs -> core/src/ssh_config_edit.rs -> core/src/manage/kind.rs -> core/src/manage.rs`
- 4-file cycle: `core/src/manage/kind.rs -> core/src/sessions.rs -> core/src/store.rs -> core/src/ssh_file.rs -> core/src/manage/kind.rs`
- 4-file cycle: `core/src/manage.rs -> core/src/store.rs -> core/src/ssh_file.rs -> core/src/manage/kind.rs -> core/src/manage.rs`
- 5-file cycle: `core/src/manage.rs -> core/src/sessions.rs -> core/src/store.rs -> core/src/ssh_file.rs -> core/src/manage/kind.rs -> core/src/manage.rs`
- 5-file cycle: `core/src/manage.rs -> core/src/ssh_config_edit.rs -> core/src/store.rs -> core/src/ssh_file.rs -> core/src/manage/kind.rs -> core/src/manage.rs`

## Communities (302 total, 40 thin omitted)

### Community 0 - "manage.rs"
Cohesion: 0.07
Nodes (99): read(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_has_a_name_of_several_words(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder() (+91 more)

### Community 1 - "window.rs"
Cohesion: 0.05
Nodes (99): bad_symbols(), buttons_below(), buttons_without_text(), capture(), capture_widget(), carries_action(), CHECK_INTERVAL, CHECK_TIME (+91 more)

### Community 2 - "sessions.rs"
Cohesion: 0.05
Nodes (76): Item, Table, Step, At, Key, entry_of(), plain_kind(), walk() (+68 more)

### Community 3 - "MainWindow"
Cohesion: 0.06
Nodes (10): environment(), askpass_program(), build_sidebar(), endpoint_parts(), files_start(), load_wanted(), MainWindow, open_ftp_address() (+2 more)

### Community 4 - "NewSessionDialog"
Cohesion: 0.04
Nodes (6): entry(), folder_text(), NewSessionDialog, own_choice(), tile_texts(), TILES

### Community 6 - ".join"
Cohesion: 0.09
Nodes (68): kind_icon(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), a_session_changes_between_rdp_and_ssh(), Ssh, answer(), answer_asked(), answer_question(), broken_rdp_profile_is_not_opened() (+60 more)

### Community 7 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 8 - "tunnels.rs"
Cohesion: 0.06
Nodes (58): apply(), AUTO, BIND_ALL, Change, changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use(), entry(), entry_of() (+50 more)

### Community 9 - "ImportDialog"
Cohesion: 0.06
Nodes (27): Choice, Rename, Replace, Skip, Report, Way, AsInFile, Remove (+19 more)

### Community 10 - "store.rs"
Cohesion: 0.08
Nodes (58): quote(), quoting_survives_the_parser(), load_all(), File, set_own_config(), add_include(), apply_own_config(), backup_is_not_included_by_the_user() (+50 more)

### Community 11 - "mobaxterm.rs"
Cohesion: 0.06
Nodes (62): a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), Arg, Number, Text, arguments(), by_name() (+54 more)

### Community 12 - "TabStrip"
Cohesion: 0.07
Nodes (23): CloseHandler, HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_image(), Local (+15 more)

### Community 13 - "help.rs"
Cohesion: 0.05
Nodes (41): address(), addresses_go_to_the_installed_pages_or_the_website(), ALL, bold_names_of_the_guides_are_those_of_the_program(), button(), button_in(), CERTIFICATES, every_topic_is_a_page_with_that_heading() (+33 more)

### Community 14 - "Split"
Cohesion: 0.07
Nodes (21): arrangement(), arrow_keys_lead_to_the_pane_beside(), Direction, .ALL, Down, Left, Right, Up (+13 more)

### Community 15 - "forwards.rs"
Cohesion: 0.08
Nodes (48): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+40 more)

### Community 16 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 17 - "SftpBrowser"
Cohesion: 0.05
Nodes (3): CommandSource, pipe_start(), SftpBrowser

### Community 18 - "windows/line.rs"
Cohesion: 0.04
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 19 - "gettext"
Cohesion: 0.09
Nodes (42): entries(), export(), parse(), parse_page(), text_of(), gettext(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole() (+34 more)

### Community 20 - "gettext"
Cohesion: 0.07
Nodes (17): describe(), forget_jumps(), jumps(), notes(), problem(), settled(), title(), version() (+9 more)

### Community 21 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (10): ending(), endings(), harden(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis() (+2 more)

### Community 22 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 23 - "paths"
Cohesion: 0.06
Nodes (16): keep_ssh_config(), paths(), Settings, apply_shortcuts(), local_options(), marked_first(), marked_jump_hosts_come_first(), own_program() (+8 more)

### Community 24 - ".new"
Cohesion: 0.10
Nodes (28): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), command_line(), control_names(), design_elements_work_together(), dialogs_explain_themselves() (+20 more)

### Community 25 - "FilesView"
Cohesion: 0.09
Nodes (15): arrow(), Call, column(), DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay() (+7 more)

### Community 26 - "client.rs"
Cohesion: 0.06
Nodes (20): Attributes, a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, attributes(), Client, connect(), files_of_a_real_server() (+12 more)

### Community 27 - "FtpTab"
Cohesion: 0.08
Nodes (13): Ftp, debug_output_hides_the_text(), Secret, wipe(), account(), FtpTab, live(), place() (+5 more)

### Community 28 - "ffi.rs"
Cohesion: 0.07
Nodes (44): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_FILES (+36 more)

### Community 29 - "Status"
Cohesion: 0.04
Nodes (50): After 1.9.0: pictures, README and manual page, After 1.9.0: toward Debian unstable, After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested (+42 more)

### Community 30 - "NewSession"
Cohesion: 0.06
Nodes (39): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+31 more)

### Community 31 - "ssh"
Cohesion: 0.08
Nodes (23): Command, log_levels(), login_command(), own_login_command(), ssh(), wrap(), add(), closed() (+15 more)

### Community 32 - "theme.rs"
Cohesion: 0.09
Nodes (40): watch_theme(), accent_rule(), adw_accent(), apply_scheme(), built_in_title(), color_choices(), CSS, DRACULA (+32 more)

### Community 33 - "sftp_browser.rs"
Cohesion: 0.12
Nodes (28): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), clear_drag_cache(), delete_question(), drag_base(), drag_folder(), DRAG_KEPT (+20 more)

### Community 34 - "linux/rdp.rs"
Cohesion: 0.07
Nodes (15): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+7 more)

### Community 35 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (16): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+8 more)

### Community 36 - "ExportDialog"
Cohesion: 0.07
Nodes (12): Done, ExportDialog, Format, .ALL, Html, Lotse, MobaXterm, Outcome (+4 more)

### Community 37 - "clipboard.rs"
Cohesion: 0.07
Nodes (19): has_files(), has_image(), has_text(), Pending, PendingImage, PNG, read_files(), RemoteContent (+11 more)

### Community 38 - "Error"
Cohesion: 0.09
Nodes (16): Client, Ftp, Local, Sftp, Error, Closed, Denied, Local (+8 more)

### Community 39 - "linux/ssh.rs"
Cohesion: 0.09
Nodes (32): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+24 more)

### Community 40 - "Channel"
Cohesion: 0.11
Nodes (17): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+9 more)

### Community 41 - "src/ftp.rs"
Cohesion: 0.08
Nodes (26): ANONYMOUS_PASSWORD, fingerprint(), folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 42 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events(), lotse_rdp_clip_offer() (+21 more)

### Community 43 - "io.rs"
Cohesion: 0.08
Nodes (29): alive(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines(), forget_all() (+21 more)

### Community 44 - "exchange.rs"
Cohesion: 0.11
Nodes (23): candidate(), Chosen, describe(), Entry, export_mobaxterm(), export_page(), Exported, ExportedPage (+15 more)

### Community 45 - "ssh_file.rs"
Cohesion: 0.10
Nodes (41): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), by_hand(), COLORS, COMMENT, comments_behind_values_are_no_values() (+33 more)

### Community 46 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 47 - "opened.rs"
Cohesion: 0.10
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 48 - "windows/keyring.rs"
Cohesion: 0.11
Nodes (21): Account, Passwords, Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store(), PASSWORD_MAX (+13 more)

### Community 49 - "transfers.rs"
Cohesion: 0.11
Nodes (32): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below(), existing_files_are_only_replaced_when_the_user_says_so() (+24 more)

### Community 50 - "rdp/remote.rs"
Cohesion: 0.14
Nodes (24): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+16 more)

### Community 51 - "new_session.rs"
Cohesion: 0.06
Nodes (20): ADVANCED, BOOKMARK, choice(), chosen_own(), CLIP_MODES, DATA_BITS, EXAMPLE_DEVICE, fill() (+12 more)

### Community 52 - "windows/terminal.rs"
Cohesion: 0.07
Nodes (16): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+8 more)

### Community 53 - "ssh_config.rs"
Cohesion: 0.11
Nodes (30): open_without_blocking(), admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported() (+22 more)

### Community 54 - "core/src/ftp.rs"
Cohesion: 0.10
Nodes (28): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+20 more)

### Community 55 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 56 - "glib"
Cohesion: 0.09
Nodes (14): listens(), PROBE_TIME, TIME, APP_ID, is_ignored(), PATIENCE, watch_end_signals(), FLUSH (+6 more)

### Community 57 - "SessionList"
Cohesion: 0.09
Nodes (3): SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 58 - "Inner"
Cohesion: 0.10
Nodes (9): add_keys(), add_mouse(), BytesFn, call(), Callbacks, Inner, Pending, Size (+1 more)

### Community 59 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 60 - "TransferPanel"
Cohesion: 0.08
Nodes (7): collect_texts(), speed_text(), TransferPanel, Why, Link, NoNewFile, NoReplace

### Community 61 - "src/helpers.rs"
Cohesion: 0.10
Nodes (24): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), exists(), first_line(), KEYGEN_TIME, KeyRequest (+16 more)

### Community 62 - "UINT"
Cohesion: 0.12
Nodes (20): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_contents(), clip_server_data(), clip_server_formats(), clip_server_request(), delegate_answer() (+12 more)

### Community 63 - "kind.rs"
Cohesion: 0.15
Nodes (25): a_refused_change_leaves_everything(), all_that_was_written_by_hand_is_named(), an_rdp_session_becomes_an_ssh_session(), an_ssh_session_becomes_an_rdp_session(), as_kind(), can_become(), change_kind(), Home (+17 more)

### Community 64 - "profile.rs"
Cohesion: 0.12
Nodes (21): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+13 more)

### Community 65 - "output.rs"
Cohesion: 0.17
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 66 - "document.rs"
Cohesion: 0.12
Nodes (20): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+12 more)

### Community 67 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 68 - "tree_actions.rs"
Cohesion: 0.15
Nodes (25): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+17 more)

### Community 69 - "Changelog"
Cohesion: 0.06
Nodes (32): [1.10.0] - 2026-12-18, [1.10.1] - 2026-12-22, [1.11.0] - 2026-12-28, [1.2.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.4.1] - 2026-12-07, [1.4.2] - 2026-12-07, [1.5.0] - 2026-12-08 (+24 more)

### Community 70 - "Preferences"
Cohesion: 0.09
Nodes (5): combo(), KeyRow, Preferences, switch(), TestRows

### Community 71 - "worker.rs"
Cohesion: 0.12
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 72 - "transfer.rs"
Cohesion: 0.13
Nodes (18): block_on(), work_that_panics_is_reported(), a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern() (+10 more)

### Community 73 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 74 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 75 - "rdp_of"
Cohesion: 0.11
Nodes (21): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), forget_password() (+13 more)

### Community 76 - "Terminal"
Cohesion: 0.08
Nodes (7): Directory, Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 77 - "dialogs.rs"
Cohesion: 0.12
Nodes (15): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+7 more)

### Community 78 - "Inner"
Cohesion: 0.07
Nodes (10): SortKey, Modified, Name, Size, FileActivated, FollowToggled, Inner, KEYS (+2 more)

### Community 79 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.06
Nodes (31): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issue 42, part B (2026-12-14), Issues 32 to 37 (2026-12-10), Issues 42, 45 and 54 to 58 (2026-12-28) (+23 more)

### Community 80 - "sidebar.rs"
Cohesion: 0.09
Nodes (17): symbol_names(), also_named(), bind_row(), chosen_symbol(), drag_source(), Dragged, FOCUS_AND_SELECT, KEYBOARD_TO_TREE (+9 more)

### Community 81 - ".setup_menu"
Cohesion: 0.15
Nodes (13): change_ways(), Clicked, Folder, Host, Hosts, Nothing, clicked_of(), Several (+5 more)

### Community 82 - "preferences.rs"
Cohesion: 0.09
Nodes (17): accent_title(), Actions, APPEARANCE, BUTTONS, draw_look(), GENERAL, group(), page() (+9 more)

### Community 83 - "chain.rs"
Cohesion: 0.15
Nodes (25): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), first_wrong() (+17 more)

### Community 84 - "extras.rs"
Cohesion: 0.09
Nodes (20): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+12 more)

### Community 85 - "src/remote.rs"
Cohesion: 0.11
Nodes (27): Entry, entry(), is_device_name(), is_hidden(), is_plain_name(), join(), Kind, Directory (+19 more)

### Community 86 - "linux/line.rs"
Cohesion: 0.12
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 88 - ".request"
Cohesion: 0.13
Nodes (21): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+13 more)

### Community 90 - ".take"
Cohesion: 0.09
Nodes (7): command_line_connects_by_name(), Counterpart, LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat(), the_server_load_is_shown_as_the_session_and_settings_say(), Xvnc

### Community 91 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 92 - "src/askpass.rs"
Cohesion: 0.10
Nodes (19): BINDING, exchange(), helper_main(), left_by(), Login, login_of(), LOGINS, only_what_ended_runs_left_is_taken_away() (+11 more)

### Community 93 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 94 - "Accent"
Cohesion: 0.11
Nodes (23): chosen(), Preset, preset(), PRESETS, presets_set_three_values_and_are_recognized(), Accent, .ALL, Blue (+15 more)

### Community 95 - "Home"
Cohesion: 0.11
Nodes (6): Home, tile(), host_icon(), host_kind(), tab_kind(), empty_state()

### Community 97 - "check-pool.py"
Cohesion: 0.13
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 98 - "ToWorker"
Cohesion: 0.07
Nodes (27): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardFiles, ClipboardImage, ClipboardImageRequest, ClipboardKinds (+19 more)

### Community 99 - "src/ssh.rs"
Cohesion: 0.15
Nodes (23): check_command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), connection_notice(), Endpoint, forward_spec(), frame(), gateway_command(), holder_command() (+15 more)

### Community 100 - "linux/terminal.rs"
Cohesion: 0.13
Nodes (18): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), local_shell(), press_key() (+10 more)

### Community 101 - "NewSession"
Cohesion: 0.19
Nodes (4): Found, config_problem(), Change, NewSession

### Community 102 - "known.rs"
Cohesion: 0.18
Nodes (23): Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER (+15 more)

### Community 103 - "Inner"
Cohesion: 0.10
Nodes (6): drop_target(), Inner, is_heading(), Parts, DropHosts, RequestHandler

### Community 104 - "Suggestions"
Cohesion: 0.11
Nodes (8): BESIDE, close_on_click_beside(), is_beside(), matching(), MAX, MAX_HEIGHT, Suggestions, suggestions_contain_the_text_and_skip_what_is_typed_in_full()

### Community 105 - "rail.rs"
Cohesion: 0.09
Nodes (8): HIDE_ICON, Rail, SHOW_ICON, tab(), tools(), tools_list(), Turned, .NAME

### Community 106 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 107 - "Link"
Cohesion: 0.11
Nodes (5): Busy, Link, Login, again(), resolved()

### Community 108 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 109 - "Gateway"
Cohesion: 0.12
Nodes (14): a_free_port_is_free_and_another_than_one_in_use(), free_port(), Gateway, gateways_are_read_written_and_checked(), gateways_cannot_reach_a_shell(), HOST, KEYS, messages_name_the_gateway_or_the_station() (+6 more)

### Community 110 - "transfer_panel.rs"
Cohesion: 0.14
Nodes (10): Active, ActiveRow, Finished, Inner, request_name(), result_text(), results_name_what_was_left_out_and_why(), State (+2 more)

### Community 111 - "surface.rs"
Cohesion: 0.20
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 112 - "run"
Cohesion: 0.23
Nodes (4): run(), is_parent(), Link, WeakBrowser

### Community 114 - "Run"
Cohesion: 0.20
Nodes (10): create_part(), local_folder(), Pair, Part, Run, shown(), Stop, Cancelled (+2 more)

### Community 115 - "ssh_config_edit.rs"
Cohesion: 0.14
Nodes (22): is_replaceable(), BACKUP, backup_path(), COPIED, copied(), copied_already(), is_backup_of(), KEEP_BACKUPS (+14 more)

### Community 116 - "Opt"
Cohesion: 0.10
Nodes (21): apply(), Change, Forwards, Set, changes(), Opt, Agent, .ALL (+13 more)

### Community 117 - "Control"
Cohesion: 0.18
Nodes (11): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, Inner (+3 more)

### Community 118 - "widgets.rs"
Cohesion: 0.15
Nodes (14): add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), content(), empty_line(), is_beside() (+6 more)

### Community 119 - "ftps_server.py"
Cohesion: 0.14
Nodes (9): Release preparation of 1.4.0 (2026-12-04), SSH without the Include line (2026-12-09), Two tests that failed now and then (2026-12-09), Threads and runtimes, wait(), facts(), main(), serve() (+1 more)

### Community 120 - "load"
Cohesion: 0.32
Nodes (21): accent_and_news_are_kept(), decline_include(), editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed(), file(), load(), problems(), rail_and_quick_connect_can_be_hidden() (+13 more)

### Community 121 - "ToMain"
Cohesion: 0.09
Nodes (23): Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData, ClipboardFilesRequest (+15 more)

### Community 122 - "settings.rs"
Cohesion: 0.09
Nodes (21): ACCENT, CLOSE_ENDED_TABS, CONNECTION_NOTICE, EDIT_SSH_CONFIG, HEADER, MAX_DIVIDER, MAX_FONT, RDP_SIGN_OUT (+13 more)

### Community 123 - "find"
Cohesion: 0.24
Nodes (21): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+13 more)

### Community 124 - "linux/shm.rs"
Cohesion: 0.17
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 125 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 126 - "src/ports.rs"
Cohesion: 0.13
Nodes (16): addresses_of(), check_addresses(), Port, Failed, Open, Refused, Silent, PORT_TIME (+8 more)

### Community 127 - "Event"
Cohesion: 0.13
Nodes (16): Event, Certificate, ClipboardFilesRequest, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest (+8 more)

### Community 128 - "Event"
Cohesion: 0.11
Nodes (15): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll, Event, Ask (+7 more)

### Community 129 - "toolbar.rs"
Cohesion: 0.14
Nodes (16): about_dialog(), changeable_shortcuts(), COMPACT, HELP_KEY, LARGE, not_opened(), open_file(), open_settings() (+8 more)

### Community 130 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 131 - "unix.rs"
Cohesion: 0.19
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 133 - "vnc.c"
Cohesion: 0.16
Nodes (15): handle(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free(), lotse_vnc_key(), lotse_vnc_new(), lotse_vnc_pixels() (+7 more)

### Community 134 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 135 - "tab.rs"
Cohesion: 0.12
Nodes (10): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), READ_TIMEOUT, RESIZE_DELAY (+2 more)

### Community 136 - "Fake"
Cohesion: 0.23
Nodes (8): a_flood_does_not_starve_the_main_loop(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit(), violations_end_the_worker()

### Community 137 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 138 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 139 - "themes.rs"
Cohesion: 0.22
Nodes (18): create_private_dirs(), a_copy_is_a_new_file_that_reads_the_same(), Colors, colors_are_only_hex(), exists(), folder(), load(), MAX_FILES (+10 more)

### Community 140 - "Configuration files"
Cohesion: 0.10
Nodes (21): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/themes/NAME.toml (+13 more)

### Community 141 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 142 - "OpenSsh"
Cohesion: 0.13
Nodes (7): a_login_that_goes_into_the_background_ignores_the_hangup(), helpers_that_hang_are_ended(), jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, settings(), start(), wait_all()

### Community 144 - "terminal_log.rs"
Cohesion: 0.17
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 145 - "Serial"
Cohesion: 0.14
Nodes (11): Flow, .ALL, Hardware, None, Software, Parity, .ALL, Even (+3 more)

### Community 146 - ".decode"
Cohesion: 0.28
Nodes (4): decode(), random_input_never_panics(), Reader, Reader<'a>

### Community 147 - "dib.rs"
Cohesion: 0.22
Nodes (18): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+10 more)

### Community 148 - "path"
Cohesion: 0.19
Nodes (8): bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 149 - "Found"
Cohesion: 0.19
Nodes (14): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, lines_of() (+6 more)

### Community 150 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 151 - "Architecture"
Cohesion: 0.11
Nodes (18): Architecture, Clipboard, Configuration files, Crates, End of a worker, Messages, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`) (+10 more)

### Community 152 - "telnet"
Cohesion: 0.15
Nodes (14): Escape, None, Sequence, Single, Started, Line, main(), other_arguments_are_not_for_this() (+6 more)

### Community 153 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 154 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 155 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 156 - ".github/workflows/ci.yml"
Cohesion: 0.11
Nodes (17): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+9 more)

### Community 157 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 158 - "ssh_masters.rs"
Cohesion: 0.18
Nodes (13): busy(), is_idle(), path(), resumed(), run_shut_down(), set_busy(), shut_down(), shut_down_slowly() (+5 more)

### Community 159 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 160 - "palette.rs"
Cohesion: 0.25
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 161 - "windows/ssh.rs"
Cohesion: 0.21
Nodes (8): a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name(), wait()

### Community 162 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 163 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 164 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 165 - "ipc.rs"
Cohesion: 0.26
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 166 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 167 - ".refresh"
Cohesion: 0.18
Nodes (6): folder_names(), folder_paths(), Row, Heading, Node, store()

### Community 168 - "run"
Cohesion: 0.29
Nodes (8): a_plan_is_limited_in_steps_and_bytes(), Plan, run(), Step, Get, LocalFolder, Put, RemoteFolder

### Community 169 - "local.rs"
Cohesion: 0.26
Nodes (6): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of()

### Community 170 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 171 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 172 - "start"
Cohesion: 0.17
Nodes (11): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), enter(), runtime() (+3 more)

### Community 173 - ".present"
Cohesion: 0.19
Nodes (6): KeyDialog, kind_names(), ping_dialog(), ports_open_and_closed_on_this_host(), Scratch, show_public_key()

### Community 174 - "build-site.py"
Cohesion: 0.26
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 175 - ".build"
Cohesion: 0.24
Nodes (8): beside(), block(), chooser(), note(), noted(), switch(), tile(), with_info()

### Community 176 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 177 - "UINT"
Cohesion: 0.17
Nodes (6): clip_contents(), clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 178 - "super"
Cohesion: 0.17
Nodes (6): decode(), plain_absolute_paths_are_accepted(), expand(), host_patterns_know_no_sets(), matches(), wildcards()

### Community 179 - ".drag_content"
Cohesion: 0.19
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 180 - "files/mod.rs"
Cohesion: 0.21
Nodes (9): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), no_follow(), set_access() (+1 more)

### Community 181 - ".login_message"
Cohesion: 0.17
Nodes (11): Failure, Refused, Target, Unreachable, login_failure(), what_ssh_said_tells_the_failure_apart(), control_characters_never_reach_the_interface(), display() (+3 more)

### Community 182 - "proto.rs"
Cohesion: 0.17
Nodes (12): long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE, MAX_TEXT (+4 more)

### Community 183 - "TerminalColors"
Cohesion: 0.14
Nodes (14): TerminalColors, .BUILT_IN, Dark, Dracula, GruvboxDark, GruvboxLight, Light, Nord (+6 more)

### Community 184 - "Target"
Cohesion: 0.21
Nodes (7): a_login_of_its_own_forwards_by_itself(), argv_without_control_socket(), command(), command_with_config(), files_log_in_by_themselves_with_the_command_of_the_tab(), jump_hosts_are_passed_in_order_when_they_are_stations(), Target

### Community 186 - "Toolbar"
Cohesion: 0.14
Nodes (4): TOOLBARS, Item, outer_size(), Toolbar

### Community 188 - "session.rs"
Cohesion: 0.17
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 189 - "Note"
Cohesion: 0.16
Nodes (11): a_hidden_name_stays_within_255_bytes(), Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, part_name() (+3 more)

### Community 190 - "KeyKind"
Cohesion: 0.16
Nodes (12): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+4 more)

### Community 191 - "recent.rs"
Cohesion: 0.30
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 192 - ".name"
Cohesion: 0.14
Nodes (6): Toolbar, Compact, Large, WindowButtons, All, System

### Community 193 - "TargetError"
Cohesion: 0.16
Nodes (9): argv_with_control_socket(), printable(), plain(), target(), TargetError, Empty, Invalid, the_endpoint_is_what_the_configuration_says() (+1 more)

### Community 194 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 195 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 196 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 197 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 198 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 199 - "The window"
Cohesion: 0.15
Nodes (13): Checking ports, First steps, Opening a session from the command line, Own colors of the terminals, Quick connect, Settings, Sidebar and session tree, Split view (+5 more)

### Community 200 - "Handle"
Cohesion: 0.19
Nodes (3): Handle, ReadAt, WriteAt

### Community 201 - "SystemPaths"
Cohesion: 0.32
Nodes (4): folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 202 - "changeable"
Cohesion: 0.23
Nodes (5): keys_label(), only_modifier(), changeable(), keys_problem(), same_keys()

### Community 203 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 204 - "Start"
Cohesion: 0.19
Nodes (7): Answer, Cancelled, Given, Late, first_answer(), the_process_ends_with_the_client(), Start

### Community 205 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 206 - "Ending"
Cohesion: 0.18
Nodes (4): Ending, Crashed, Exited, Received

### Community 207 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 208 - "pixels.rs"
Cohesion: 0.18
Nodes (8): layouts(), windows_layout(), byte_size(), MAX_BLOB, MAX_DIB, MAX_IMAGE, PIXEL, WORKER_ARG

### Community 209 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 212 - "logins"
Cohesion: 0.21
Nodes (7): close(), logins(), mark(), Purpose, Files, Tunnels, Registered

### Community 213 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 215 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 216 - "README.md"
Cohesion: 0.24
Nodes (5): Later, Not planned, Platforms and distribution, Roadmap, Still to be checked

### Community 217 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 218 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 219 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 220 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 221 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 222 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 223 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 224 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 225 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 227 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 228 - "rfbClient"
Cohesion: 0.36
Nodes (8): damage(), keep_text(), of(), on_latin1(), on_password(), on_size(), on_update(), on_utf8()

### Community 230 - ".new"
Cohesion: 0.36
Nodes (6): console_modes(), input_mode(), mode_of(), output_mode(), Own, take_console()

### Community 231 - "Lock"
Cohesion: 0.22
Nodes (9): Lock, Foreign, Includes, Names, NotText, Off, Patterns, Scoped (+1 more)

### Community 232 - "github-release.py"
Cohesion: 0.31
Nodes (3): call(), main(), Stop

### Community 233 - "clipboard_requests_go_out_one_at_a_time"
Cohesion: 0.31
Nodes (4): clipboard_requests_go_out_one_at_a_time(), Kind, Image, Text

### Community 234 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 235 - "core/src/ports.rs"
Cohesion: 0.36
Nodes (5): name_of(), text_of(), usual(), USUAL, usual_ports_are_in_order_and_named()

### Community 236 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 237 - ".file"
Cohesion: 0.32
Nodes (5): Earlier, list_matches(), Place, Scope, Walk

### Community 238 - "bind_row"
Cohesion: 0.29
Nodes (5): bind_row(), now(), row_texts(), rows_show_sizes_of_files_and_dates_by_their_age(), setup_row()

### Community 239 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 240 - "main"
Cohesion: 0.32
Nodes (6): DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), init(), main(), wait_idle()

### Community 241 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 243 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 244 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 245 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 246 - "SSH sessions"
Cohesion: 0.29
Nodes (7): Changing between SSH and RDP, Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 247 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 248 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 249 - "menus"
Cohesion: 0.67
Nodes (5): help_menu(), menus(), split_menu(), tools_menu(), view_menu()

### Community 250 - "viewers.rs"
Cohesion: 0.47
Nodes (3): open_as_text(), show_in_folder(), system_program()

### Community 251 - "Fault"
Cohesion: 0.33
Nodes (6): Fault, HostKey, Onward, Refused, Unknown, Unreachable

### Community 252 - "Lotse and MobaXterm"
Cohesion: 0.33
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 253 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 254 - "The file browser"
Cohesion: 0.33
Nodes (6): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, The files of an RDP tab, Upload and download

### Community 255 - "Lotse"
Cohesion: 0.33
Nodes (6): Bugs and contributing, Code map, Features, Install, License, Lotse

### Community 256 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 257 - "core/src/i18n.rs"
Cohesion: 0.70
Nodes (3): set_translator(), Translator, TRANSLATOR

### Community 258 - "Speed"
Cohesion: 0.40
Nodes (3): Speed, speed_is_measured_over_the_last_seconds(), .SPAN

### Community 259 - "keep"
Cohesion: 0.50
Nodes (4): keep(), note(), on_error(), on_log()

### Community 260 - "drawn_in_colors"
Cohesion: 0.40
Nodes (4): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors()

### Community 261 - "Entry"
Cohesion: 0.60
Nodes (3): pick_suggestion(), suggested(), suggestion_list()

### Community 262 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 263 - "[1.5.2] - 2026-12-09"
Cohesion: 0.50
Nodes (4): [1.5.2] - 2026-12-09, Added, Changed, Fixed

### Community 264 - "[1.6.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.6.0] - 2026-12-10, Added, Fixed, Security

### Community 265 - "[1.8.0] - 2026-12-14"
Cohesion: 0.50
Nodes (4): [1.8.0] - 2026-12-14, Added, Changed, Fixed

### Community 267 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 268 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 272 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 273 - "Selected"
Cohesion: 0.50
Nodes (4): Selected, Folder, Host, Nothing

### Community 274 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 275 - "[1.1.0] - 2026-12-02"
Cohesion: 0.67
Nodes (3): [1.1.0] - 2026-12-02, Added, Changed

### Community 276 - "[1.3.0] - 2026-12-03"
Cohesion: 0.67
Nodes (3): [1.3.0] - 2026-12-03, Added, Fixed

### Community 277 - "[1.8.1] - 2026-12-14"
Cohesion: 0.67
Nodes (3): [1.8.1] - 2026-12-14, Changed, Fixed

### Community 278 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 279 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 285 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **341 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+336 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2215 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **40 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `manage.rs`, `window.rs`, `sessions.rs`, `MainWindow`, `NewSessionDialog`, `RdpTab`, `.join`, `tunnels.rs`, `ImportDialog`, `store.rs`, `mobaxterm.rs`, `TabStrip`, `help.rs`, `Split`, `forwards.rs`, `TunnelEditor`, `SftpBrowser`, `windows/line.rs`, `gettext`, `paths`, `.new`, `FilesView`, `client.rs`, `FtpTab`, `NewSession`, `ssh`, `theme.rs`, `sftp_browser.rs`, `ExportDialog`, `Error`, `linux/ssh.rs`, `src/ftp.rs`, `io.rs`, `exchange.rs`, `ssh_file.rs`, `opened.rs`, `transfers.rs`, `new_session.rs`, `windows/terminal.rs`, `ssh_config.rs`, `glib`, `TransferPanel`, `src/helpers.rs`, `kind.rs`, `output.rs`, `document.rs`, `tree_actions.rs`, `dialogs.rs`, `Inner`, `sidebar.rs`, `.setup_menu`, `preferences.rs`, `chain.rs`, `linux/line.rs`, `.request`, `TerminalView`, `.take`, `src/askpass.rs`, `Home`, `StationList`, `src/ssh.rs`, `linux/terminal.rs`, `NewSession`, `Suggestions`, `rail.rs`, `.done`, `Link`, `Gateway`, `transfer_panel.rs`, `run`, `PortsDialog`, `Run`, `ssh_config_edit.rs`, `Control`, `widgets.rs`, `settings.rs`, `src/ports.rs`, `toolbar.rs`, `core/src/askpass.rs`, `tab.rs`, `themes.rs`, `telnet`, `windows/ssh.rs`, `.refresh`, `local.rs`, `server_load.rs`, `.present`, `.build`, `Band`, `Note`, `remote_ops.rs`, `changeable`, `Start`, `.take`, `Shown`, `bind_row`, `main`, `menus`?**
  _High betweenness centrality (0.247) - this node is a cross-community bridge._
- **Are the 284 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 284 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _341 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07021791767554479 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `tab.rs`, `Fake`, `worker.rs`, `rdp/remote.rs`, `vnc.rs`, `README.md`, `Event`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05214917825537294 - nodes in this community are weakly interconnected._
- **Why does `RdpTab` connect `RdpTab` to `window.rs`, `MainWindow`, `clipboard.rs`, `.join`, `tab.rs`, `RemoteView`, `dialogs.rs`, `windows/keyring.rs`, `.new`, `Question`, `ssh`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
# Graph Report - lotse  (2026-12-28)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.11.0.

## Corpus Check
- 208 files · ~517,240 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 7191 nodes · 18204 edges · 299 communities (259 shown, 40 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1168 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- MainWindow
- window.rs
- manage.rs
- RdpTab
- store.rs
- icons.rs
- NewSessionDialog
- sessions.rs
- Split
- TabStrip
- client.rs
- .join
- gettext
- windows/line.rs
- TunnelEditor
- plain.rs
- ImportDialog
- mobaxterm.rs
- tunnels.rs
- forwards.rs
- windows/rdp.rs
- import.rs
- Secret
- src/ssh.rs
- FilesView
- vnc.rs
- SftpBrowser
- .new
- ffi.rs
- Status
- sftp_browser.rs
- TunnelList
- theme.rs
- transfers.rs
- windows/terminal.rs
- linux/ssh.rs
- linux/rdp.rs
- rdp-test-server.c
- settings.rs
- NewSession
- Error
- clipboard.rs
- src/ftp.rs
- shim.c
- exchange.rs
- rdp/remote.rs
- Channel
- new_session.rs
- scancodes.rs
- opened.rs
- ssh_file.rs
- src/remote.rs
- .take
- core/src/ftp.rs
- session.rs
- Session
- watch.rs
- chain.rs
- ssh_config_edit.rs
- SessionList
- the_sidebar_changes_the_server_only_when_asked
- Changelog
- ssh
- UINT
- profile.rs
- Preferences
- Question
- document.rs
- extras.rs
- ssh_config.rs
- telnet.rs
- tree_actions.rs
- Gateway
- output.rs
- WinTerminal
- .request
- TransferPanel
- masters.rs
- windows/shm.rs
- transfer.rs
- rdp_of
- Paths
- Milestone 5: design round (branch m5-design, from m4-complete)
- ExportDialog
- FtpTab
- carriers.rs
- Terminal
- kind.rs
- sidebar.rs
- NewSession
- help.rs
- ftp_tab.rs
- TerminalView
- TerminalColors
- linux/line.rs
- StationList
- worker.rs
- terminal_interface
- platform/mod.rs
- telnet
- Accent
- toolbar.rs
- check-pool.py
- ToWorker
- Event
- transfer_panel.rs
- src/askpass.rs
- widgets.rs
- known.rs
- Opt
- tab.rs
- surface.rs
- .done
- linux/terminal.rs
- PortsDialog
- RemoteView
- linux/shm.rs
- Command
- dib.rs
- Suggestions
- src/helpers.rs
- io.rs
- unix.rs
- Inner
- Home
- Control
- ssh_masters.rs
- Event
- Inner
- ftps_server.py
- cell
- env
- rail.rs
- preferences.rs
- core/src/askpass.rs
- write
- ToMain
- vnc.c
- Canvas
- src/ports.rs
- .go
- Run
- build.rs
- windows/ssh.rs
- themes.rs
- Configuration files
- linux
- glib
- terminal_log.rs
- testdir.rs
- .build
- Architecture
- .drag_content
- windows.rs
- core/src/helpers.rs
- Launcher
- Porting Lotse to macOS and Windows
- .github/workflows/ci.yml
- with
- Plan
- check-pool-test.py
- palette.rs
- none.rs
- proto.rs
- ClipMode
- Found
- vendor-finish.py
- ipc.rs
- Form
- .setup_menu
- local.rs
- folds.rs
- path
- .decode
- server_load.rs
- row_of
- build-site.py
- .refresh
- Added
- UINT
- super
- KeyKind
- index.md
- Chooser
- Candidate
- recent.rs
- Lotse UI design
- RDP
- .new
- logins
- remote_ops.rs
- stdio
- Releasing Lotse
- The window
- .present
- RemoteFiles
- .take
- pathbuf
- core/src/news.rs
- Kind
- Decisions (nightly-m1)
- Conn
- rdp-worker-test.py
- button
- make_key
- Settings
- Note
- Widget
- icon-sheet.py
- Verifier
- Ending
- Lotse
- README.md
- Packaging and delivery
- Guides
- windows
- keys.rs
- Shown
- ui-test.sh
- Toolbar
- respond
- .ask_convert
- Start
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Writer
- 11. Planned crate structure
- rfbClient
- .spawn
- secret.rs
- bad_symbols
- windows/i18n.rs
- github-release.py
- Milestone 1
- Button
- Troubleshooting
- serve_on
- address
- entry_icon
- permission_grid
- arguments
- .file
- Installation
- MultiExec
- Security
- SSH sessions
- Tunnels
- gio
- linux
- menus
- Format
- .connect_typed
- Lotse and MobaXterm
- Contributing
- The file browser
- Lotse
- release.sh
- run
- Sidebar
- core/src/i18n.rs
- Problem
- keep
- [1.4.0] - 2026-12-04
- [1.5.2] - 2026-12-09
- [1.7.0] - 2026-12-10
- Request
- Status
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- KeyRow
- Policy
- [1.2.0] - 2026-12-02
- [1.3.0] - 2026-12-03
- [1.4.1] - 2026-12-07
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
- Correction round 1.2.1 (branch m6-layout)
- lotse-line

## God Nodes (most connected - your core abstractions)
1. `gettext()` - 356 edges
2. `MainWindow` - 202 edges
3. `NewSessionDialog` - 135 edges
4. `RdpTab` - 123 edges
5. `SftpBrowser` - 114 edges
6. `gettext()` - 94 edges
7. `paths()` - 67 edges
8. `settle()` - 63 edges
9. `NewSession` - 62 edges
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

## Communities (299 total, 40 thin omitted)

### Community 0 - "MainWindow"
Cohesion: 0.05
Nodes (10): askpass_program(), wrap(), idle(), endpoint_parts(), explain_way(), files_start(), MainWindow, open_ftp_address() (+2 more)

### Community 1 - "window.rs"
Cohesion: 0.05
Nodes (99): wait_until_idle(), a_session_ends_well_by_its_exit_code(), capture(), capture_widget(), CHECK_INTERVAL, CHECK_TIME, children(), close_tab() (+91 more)

### Community 2 - "manage.rs"
Cohesion: 0.08
Nodes (88): read(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder(), carry_out() (+80 more)

### Community 3 - "RdpTab"
Cohesion: 0.05
Nodes (3): passwords(), Certificate, RdpTab

### Community 4 - "store.rs"
Cohesion: 0.07
Nodes (72): gettext(), include_needed(), duplicate(), not_this_kind(), plain_of(), profile_of(), ssh_name_is_free(), load_all() (+64 more)

### Community 5 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 6 - "NewSessionDialog"
Cohesion: 0.04
Nodes (4): entry(), NewSessionDialog, tile_texts(), TILES

### Community 7 - "sessions.rs"
Cohesion: 0.08
Nodes (52): Item, Table, Step, At, Key, walk(), bad_entries_are_reported(), contains() (+44 more)

### Community 8 - "Split"
Cohesion: 0.06
Nodes (21): arrangement(), arrow_keys_lead_to_the_pane_beside(), Direction, .ALL, Down, Left, Right, Up (+13 more)

### Community 9 - "TabStrip"
Cohesion: 0.07
Nodes (22): CloseHandler, HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_image(), Local (+14 more)

### Community 10 - "client.rs"
Cohesion: 0.05
Nodes (22): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, attributes(), Client, connect(), files_of_a_real_server(), Handle (+14 more)

### Community 11 - ".join"
Cohesion: 0.10
Nodes (59): kind_icon(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), a_session_changes_between_rdp_and_ssh(), Again, Local, Plain, Ssh, answer() (+51 more)

### Community 12 - "gettext"
Cohesion: 0.06
Nodes (28): prepare_folder(), DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), main(), keep_ssh_config() (+20 more)

### Community 13 - "windows/line.rs"
Cohesion: 0.03
Nodes (27): CONNECT_TIME, F_ABORT_ON_ERROR, F_BINARY, F_DSR_SENSITIVITY, F_DTR_CONTROL_ENABLE, F_DTR_CONTROL_MASK, F_ERROR_CHAR, F_INX (+19 more)

### Community 14 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 15 - "plain.rs"
Cohesion: 0.06
Nodes (35): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow, .ALL (+27 more)

### Community 16 - "ImportDialog"
Cohesion: 0.07
Nodes (20): Choice, Rename, Replace, Skip, Report, CHOICES, ImportDialog, jump_hosts_as_in_the_file_removed_or_replaced() (+12 more)

### Community 17 - "mobaxterm.rs"
Cohesion: 0.08
Nodes (56): a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_of(), by_name(), byte_of(), Call, decode(), decode_link() (+48 more)

### Community 18 - "tunnels.rs"
Cohesion: 0.07
Nodes (46): apply(), AUTO, BIND_ALL, Change, changes_leave_the_rest_of_the_file_alone(), entry(), entry_of(), Fields (+38 more)

### Community 19 - "forwards.rs"
Cohesion: 0.09
Nodes (44): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+36 more)

### Community 20 - "windows/rdp.rs"
Cohesion: 0.04
Nodes (9): ending(), endings(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES, millis(), wait_for() (+1 more)

### Community 21 - "import.rs"
Cohesion: 0.09
Nodes (36): entries(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed(), an_export_replaces_a_file_whole() (+28 more)

### Community 22 - "Secret"
Cohesion: 0.08
Nodes (25): Account, Passwords, debug_output_hides_the_text(), Secret, wipe(), account(), Keyring, keyring_stores_and_finds_passwords() (+17 more)

### Community 23 - "src/ssh.rs"
Cohesion: 0.08
Nodes (39): a_login_of_its_own_forwards_by_itself(), argv_with_control_socket(), argv_without_control_socket(), check_command(), command(), command_with_config(), commands_on_a_shared_connection_cannot_connect_by_themselves(), printable() (+31 more)

### Community 24 - "FilesView"
Cohesion: 0.09
Nodes (15): arrow(), Call, column(), DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay() (+7 more)

### Community 25 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 27 - ".new"
Cohesion: 0.10
Nodes (27): activate(), activating_a_host_row_starts_ssh(), alive(), answer_paste(), control_names(), design_elements_work_together(), dialogs_explain_themselves(), hosts_and_quick_connect_start_ssh() (+19 more)

### Community 28 - "ffi.rs"
Cohesion: 0.07
Nodes (45): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_FILES (+37 more)

### Community 29 - "Status"
Cohesion: 0.04
Nodes (50): After 1.9.0: pictures, README and manual page, After 1.9.0: toward Debian unstable, After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested (+42 more)

### Community 30 - "sftp_browser.rs"
Cohesion: 0.05
Nodes (26): SortKey, Modified, Name, Size, bind_row(), clear_drag_cache(), delete_question(), drag_base() (+18 more)

### Community 31 - "TunnelList"
Cohesion: 0.08
Nodes (9): forget_jumps(), jumps(), learn_jumps(), notes(), title(), version(), Row, TunnelDialog (+1 more)

### Community 32 - "theme.rs"
Cohesion: 0.09
Nodes (40): watch_theme(), accent_rule(), adw_accent(), apply_scheme(), built_in_title(), color_choices(), CSS, DRACULA (+32 more)

### Community 33 - "transfers.rs"
Cohesion: 0.10
Nodes (37): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_hidden_name_stays_within_255_bytes(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below() (+29 more)

### Community 34 - "windows/terminal.rs"
Cohesion: 0.06
Nodes (16): end_all(), Child, exit_code(), full_path(), Listener, literal(), mouse_report(), Note (+8 more)

### Community 35 - "linux/ssh.rs"
Cohesion: 0.09
Nodes (33): a_replaced_lock_file_is_locked_again(), alone(), check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), end(), END_TIME (+25 more)

### Community 36 - "linux/rdp.rs"
Cohesion: 0.07
Nodes (18): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+10 more)

### Community 37 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (16): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+8 more)

### Community 38 - "settings.rs"
Cohesion: 0.12
Nodes (42): ACCENT, accent_and_news_are_kept(), CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed() (+34 more)

### Community 39 - "NewSession"
Cohesion: 0.06
Nodes (38): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+30 more)

### Community 40 - "Error"
Cohesion: 0.09
Nodes (17): Attributes, Client, Ftp, Local, Sftp, Error, Closed, Denied (+9 more)

### Community 41 - "clipboard.rs"
Cohesion: 0.08
Nodes (19): has_files(), has_image(), has_text(), Pending, PendingImage, PNG, read_files(), RemoteContent (+11 more)

### Community 42 - "src/ftp.rs"
Cohesion: 0.08
Nodes (26): ANONYMOUS_PASSWORD, fingerprint(), folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), MAX_CONNECTIONS, MAX_DRAIN (+18 more)

### Community 43 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events(), lotse_rdp_clip_offer() (+21 more)

### Community 44 - "exchange.rs"
Cohesion: 0.12
Nodes (26): candidate(), Chosen, describe(), Entry, entry_of(), export(), export_mobaxterm(), export_page() (+18 more)

### Community 45 - "rdp/remote.rs"
Cohesion: 0.12
Nodes (23): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+15 more)

### Community 46 - "Channel"
Cohesion: 0.12
Nodes (18): a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event(), Handle (+10 more)

### Community 47 - "new_session.rs"
Cohesion: 0.05
Nodes (22): ADVANCED, BOOKMARK, choice(), chosen_own(), CLIP_MODES, config_problem(), DATA_BITS, EXAMPLE_DEVICE (+14 more)

### Community 48 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 49 - "opened.rs"
Cohesion: 0.11
Nodes (18): ask_how_to_open(), base(), clear_left(), File, FOLDERS, Later, make_private(), may_run() (+10 more)

### Community 50 - "ssh_file.rs"
Cohesion: 0.11
Nodes (39): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), by_hand(), COLORS, COMMENT, comments_behind_values_are_no_values() (+31 more)

### Community 51 - "src/remote.rs"
Cohesion: 0.08
Nodes (34): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+26 more)

### Community 52 - ".take"
Cohesion: 0.09
Nodes (17): add(), command_line_connects_by_name(), Counterpart, expected_fingerprint(), heading(), LoadState, log_in_as(), LOGGED (+9 more)

### Community 53 - "core/src/ftp.rs"
Cohesion: 0.10
Nodes (28): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+20 more)

### Community 54 - "session.rs"
Cohesion: 0.13
Nodes (21): a_flood_does_not_starve_the_main_loop(), a_handler_may_close_the_session(), BATCH, Buffers, clipboard_requests_go_out_one_at_a_time(), dropping_the_last_frame_inside_the_session_is_safe(), Status, Fake (+13 more)

### Community 55 - "Session"
Cohesion: 0.12
Nodes (5): find(), Kind, Image, Text, Session

### Community 56 - "watch.rs"
Cohesion: 0.09
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 57 - "chain.rs"
Cohesion: 0.11
Nodes (32): a_station_is_made_from_and_taken_into_its_parts(), arrows(), Broken, broken(), CLOSED, countable(), explain(), Fault (+24 more)

### Community 58 - "ssh_config_edit.rs"
Cohesion: 0.16
Nodes (33): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+25 more)

### Community 59 - "SessionList"
Cohesion: 0.09
Nodes (3): SessionList, the_keyboard_passes_over_the_headings(), tree_shows_sections_and_opens_hosts()

### Community 60 - "the_sidebar_changes_the_server_only_when_asked"
Cohesion: 0.14
Nodes (18): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), empty_folders_say_so(), files_in(), following_the_folder_of_the_terminal(), label_texts(), mode_of() (+10 more)

### Community 61 - "Changelog"
Cohesion: 0.06
Nodes (35): [1.10.0] - 2026-12-18, [1.10.1] - 2026-12-22, [1.11.0] - 2026-12-28, [1.1.0] - 2026-12-02, [1.2.1] - 2026-12-03, [1.4.2] - 2026-12-07, [1.5.0] - 2026-12-08, [1.6.0] - 2026-12-10 (+27 more)

### Community 62 - "ssh"
Cohesion: 0.10
Nodes (11): Busy, Link, listens(), log_levels(), Login, login_command(), own_login_command(), PROBE_TIME (+3 more)

### Community 63 - "UINT"
Cohesion: 0.12
Nodes (20): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_contents(), clip_server_data(), clip_server_formats(), clip_server_request(), delegate_answer() (+12 more)

### Community 64 - "profile.rs"
Cohesion: 0.12
Nodes (21): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+13 more)

### Community 65 - "Preferences"
Cohesion: 0.09
Nodes (5): Actions, combo(), Preferences, switch(), TestRows

### Community 66 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 67 - "document.rs"
Cohesion: 0.12
Nodes (20): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+12 more)

### Community 68 - "extras.rs"
Cohesion: 0.08
Nodes (22): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+14 more)

### Community 69 - "ssh_config.rs"
Cohesion: 0.12
Nodes (27): admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported(), includes() (+19 more)

### Community 70 - "telnet.rs"
Cohesion: 0.09
Nodes (27): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+19 more)

### Community 71 - "tree_actions.rs"
Cohesion: 0.15
Nodes (25): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+17 more)

### Community 72 - "Gateway"
Cohesion: 0.08
Nodes (21): a_free_port_is_free_and_another_than_one_in_use(), Failure, Refused, Target, Unreachable, free_port(), Gateway, gateways_cannot_reach_a_shell() (+13 more)

### Community 73 - "output.rs"
Cohesion: 0.18
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 74 - "WinTerminal"
Cohesion: 0.14
Nodes (3): add_mouse(), create_terminal(), WinTerminal

### Community 75 - ".request"
Cohesion: 0.12
Nodes (21): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+13 more)

### Community 76 - "TransferPanel"
Cohesion: 0.09
Nodes (7): request_name(), speed_text(), TransferPanel, Why, Link, NoNewFile, NoReplace

### Community 77 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 78 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 79 - "transfer.rs"
Cohesion: 0.13
Nodes (16): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+8 more)

### Community 80 - "rdp_of"
Cohesion: 0.11
Nodes (21): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), forget_password() (+13 more)

### Community 81 - "Paths"
Cohesion: 0.10
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 82 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.06
Nodes (31): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issue 42, part B (2026-12-14), Issues 32 to 37 (2026-12-10), Issues 42, 45 and 54 to 58 (2026-12-28) (+23 more)

### Community 84 - "FtpTab"
Cohesion: 0.14
Nodes (7): FtpTab, live(), place(), State, Connected, Connecting, Stopped

### Community 85 - "carriers.rs"
Cohesion: 0.10
Nodes (20): environment(), alive(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines() (+12 more)

### Community 86 - "Terminal"
Cohesion: 0.08
Nodes (7): Directory, Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 87 - "kind.rs"
Cohesion: 0.19
Nodes (20): a_refused_change_leaves_everything(), all_that_was_written_by_hand_is_named(), an_rdp_session_becomes_an_ssh_session(), an_ssh_session_becomes_an_rdp_session(), as_kind(), can_become(), change_kind(), Home (+12 more)

### Community 88 - "sidebar.rs"
Cohesion: 0.10
Nodes (15): also_named(), bind_row(), chosen_symbol(), drag_source(), Dragged, FOCUS_AND_SELECT, host_icon(), host_kind() (+7 more)

### Community 89 - "NewSession"
Cohesion: 0.16
Nodes (5): Found, fill(), include_question(), Change, NewSession

### Community 90 - "help.rs"
Cohesion: 0.12
Nodes (28): ALL, bold_names_of_the_guides_are_those_of_the_program(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT, FTP, headings(), IMPORT (+20 more)

### Community 91 - "ftp_tab.rs"
Cohesion: 0.10
Nodes (15): layouts(), windows_layout(), certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login() (+7 more)

### Community 93 - "TerminalColors"
Cohesion: 0.07
Nodes (20): TerminalColors, .BUILT_IN, Dark, Dracula, GruvboxDark, GruvboxLight, Light, Nord (+12 more)

### Community 94 - "linux/line.rs"
Cohesion: 0.13
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 96 - "worker.rs"
Cohesion: 0.14
Nodes (9): Channel, Incoming, Empty, End, Message, main(), Pattern, run_test() (+1 more)

### Community 97 - "terminal_interface"
Cohesion: 0.16
Nodes (5): create_terminal(), directory(), literal(), terminal_interface(), VteTerminal

### Community 98 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 99 - "telnet"
Cohesion: 0.11
Nodes (20): console_modes(), Escape, None, Sequence, Single, Started, input_mode(), Line (+12 more)

### Community 100 - "Accent"
Cohesion: 0.11
Nodes (23): chosen(), Preset, preset(), PRESETS, presets_set_three_values_and_are_recognized(), Accent, .ALL, Blue (+15 more)

### Community 101 - "toolbar.rs"
Cohesion: 0.11
Nodes (17): about_dialog(), apply_shortcuts(), changeable_shortcuts(), COMPACT, HELP_KEY, LARGE, not_opened(), open_file() (+9 more)

### Community 102 - "check-pool.py"
Cohesion: 0.13
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 103 - "ToWorker"
Cohesion: 0.07
Nodes (27): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardFiles, ClipboardImage, ClipboardImageRequest, ClipboardKinds (+19 more)

### Community 104 - "Event"
Cohesion: 0.11
Nodes (20): Event, Certificate, ClipboardFilesRequest, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest (+12 more)

### Community 105 - "transfer_panel.rs"
Cohesion: 0.11
Nodes (9): Active, ActiveRow, collect_texts(), Finished, Inner, result_text(), results_name_what_was_left_out_and_why(), State (+1 more)

### Community 106 - "src/askpass.rs"
Cohesion: 0.10
Nodes (17): BINDING, exchange(), helper_main(), left_by(), login_of(), only_what_ended_runs_left_is_taken_away(), open_pipe(), parent_host() (+9 more)

### Community 107 - "widgets.rs"
Cohesion: 0.13
Nodes (16): add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), content(), empty_line(), is_beside() (+8 more)

### Community 108 - "known.rs"
Cohesion: 0.18
Nodes (23): Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER, HEADER (+15 more)

### Community 109 - "Opt"
Cohesion: 0.09
Nodes (22): apply(), Change, Forwards, Set, changes(), Opt, Agent, .ALL (+14 more)

### Community 110 - "tab.rs"
Cohesion: 0.10
Nodes (12): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), passwords_belong_to_one_host(), READ_TIMEOUT (+4 more)

### Community 111 - "surface.rs"
Cohesion: 0.19
Nodes (14): a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H, Image (+6 more)

### Community 112 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 113 - "linux/terminal.rs"
Cohesion: 0.14
Nodes (17): a_child_runs_until_it_has_ended(), background(), compose_text(), end_group(), exit_code(), font(), press_key(), reap() (+9 more)

### Community 115 - "RemoteView"
Cohesion: 0.13
Nodes (9): fitting_keeps_proportions(), place(), Placement, positions_are_mapped_and_clamped(), RemoteView, .NAME, SizeHandler, to_remote() (+1 more)

### Community 116 - "linux/shm.rs"
Cohesion: 0.15
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 117 - "Command"
Cohesion: 0.11
Nodes (9): Command, a_login_that_goes_into_the_background_ignores_the_hangup(), jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, outliving(), settings(), the_stations_read_the_configuration_of_lotse_as_well(), local_shell() (+1 more)

### Community 118 - "dib.rs"
Cohesion: 0.15
Nodes (23): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+15 more)

### Community 119 - "Suggestions"
Cohesion: 0.12
Nodes (8): BESIDE, close_on_click_beside(), is_beside(), matching(), MAX, MAX_HEIGHT, Suggestions, suggestions_contain_the_text_and_skip_what_is_typed_in_full()

### Community 120 - "src/helpers.rs"
Cohesion: 0.15
Nodes (16): ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_main(), askpass_program(), first_line(), KEYGEN_TIME, output(), ping() (+8 more)

### Community 121 - "io.rs"
Cohesion: 0.16
Nodes (17): a_failing_command_tells_what_it_said(), answer(), apart(), block_on(), commands_succeed_fail_or_run_out_of_time(), enter(), Failure, Said (+9 more)

### Community 122 - "unix.rs"
Cohesion: 0.17
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 123 - "Inner"
Cohesion: 0.11
Nodes (7): drop_target(), Inner, is_heading(), LoadedHandler, Parts, DropHosts, RequestHandler

### Community 124 - "Home"
Cohesion: 0.13
Nodes (4): Home, tile(), kind_name(), empty_state()

### Community 125 - "Control"
Cohesion: 0.18
Nodes (11): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, Inner (+3 more)

### Community 126 - "ssh_masters.rs"
Cohesion: 0.13
Nodes (16): busy(), closed(), end(), is_idle(), path(), resolved(), resumed(), run_shut_down() (+8 more)

### Community 127 - "Event"
Cohesion: 0.11
Nodes (16): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll, Event, Ask (+8 more)

### Community 128 - "Inner"
Cohesion: 0.13
Nodes (7): add_keys(), BytesFn, call(), Callbacks, Inner, Pending, TitleFn

### Community 129 - "ftps_server.py"
Cohesion: 0.14
Nodes (9): Release preparation of 1.4.0 (2026-12-04), SSH without the Include line (2026-12-09), Two tests that failed now and then (2026-12-09), Threads and runtimes, wait(), facts(), main(), serve() (+1 more)

### Community 130 - "cell"
Cohesion: 0.11
Nodes (5): Band, describe(), is_ignored(), PATIENCE, watch_end_signals()

### Community 131 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 132 - "rail.rs"
Cohesion: 0.10
Nodes (6): HIDE_ICON, Rail, SHOW_ICON, tab(), Turned, .NAME

### Community 133 - "preferences.rs"
Cohesion: 0.12
Nodes (14): accent_title(), APPEARANCE, BUTTONS, draw_look(), GENERAL, group(), preset_title(), rgba() (+6 more)

### Community 134 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 135 - "write"
Cohesion: 0.10
Nodes (22): is_replaceable(), open_without_blocking(), backup_path(), copied(), copied_already(), is_backup_of(), Lock, Foreign (+14 more)

### Community 136 - "ToMain"
Cohesion: 0.09
Nodes (20): Rect, ToMain, Certificate, ClipboardData, ClipboardFilesRequest, ClipboardImage, ClipboardImageRequest, ClipboardKinds (+12 more)

### Community 137 - "vnc.c"
Cohesion: 0.16
Nodes (15): handle(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free(), lotse_vnc_key(), lotse_vnc_new(), lotse_vnc_pixels() (+7 more)

### Community 138 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 139 - "src/ports.rs"
Cohesion: 0.13
Nodes (16): addresses_of(), check_addresses(), Port, Failed, Open, Refused, Silent, PORT_TIME (+8 more)

### Community 141 - "Run"
Cohesion: 0.24
Nodes (7): create_part(), Part, Run, Stop, Cancelled, Failed, with_name_left()

### Community 142 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 143 - "windows/ssh.rs"
Cohesion: 0.16
Nodes (9): Resolved, a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name() (+1 more)

### Community 144 - "themes.rs"
Cohesion: 0.22
Nodes (18): create_private_dirs(), a_copy_is_a_new_file_that_reads_the_same(), Colors, colors_are_only_hex(), exists(), folder(), load(), MAX_FILES (+10 more)

### Community 145 - "Configuration files"
Cohesion: 0.10
Nodes (21): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/themes/NAME.toml (+13 more)

### Community 146 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 147 - "glib"
Cohesion: 0.13
Nodes (9): CHANGES, VERSIONS, FLUSH, has_line_break(), line_breaks_and_names(), numbered_name(), paste_lines(), proposed_name() (+1 more)

### Community 148 - "terminal_log.rs"
Cohesion: 0.17
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 149 - "testdir.rs"
Cohesion: 0.17
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 150 - ".build"
Cohesion: 0.17
Nodes (10): beside(), block(), chooser(), note(), noted(), switch(), tile(), with_info() (+2 more)

### Community 151 - "Architecture"
Cohesion: 0.11
Nodes (18): Architecture, Clipboard, Configuration files, Crates, End of a worker, Messages, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`) (+10 more)

### Community 152 - ".drag_content"
Cohesion: 0.16
Nodes (5): Fetch, Done, Idle, Running, FetchGuard

### Community 153 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 154 - "core/src/helpers.rs"
Cohesion: 0.22
Nodes (16): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+8 more)

### Community 155 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 156 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 157 - ".github/workflows/ci.yml"
Cohesion: 0.11
Nodes (17): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+9 more)

### Community 158 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 159 - "Plan"
Cohesion: 0.24
Nodes (9): a_plan_is_limited_in_steps_and_bytes(), local(), Pair, Plan, Step, Get, LocalFolder, Put (+1 more)

### Community 160 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 161 - "palette.rs"
Cohesion: 0.25
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 162 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 163 - "proto.rs"
Cohesion: 0.15
Nodes (13): decode(), long_text_is_cut_at_a_character(), main_messages(), malformed_input_is_rejected(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE (+5 more)

### Community 164 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 165 - "Found"
Cohesion: 0.24
Nodes (12): forward_line(), forward_of(), Found, join(), key_of(), later_warning(), Line, Plan (+4 more)

### Community 166 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 167 - "ipc.rs"
Cohesion: 0.26
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 168 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 169 - ".setup_menu"
Cohesion: 0.20
Nodes (8): change_ways(), Clicked, Folder, Hosts, Nothing, folder_menu(), host_menu(), hosts_menu()

### Community 170 - "local.rs"
Cohesion: 0.26
Nodes (6): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, path_of()

### Community 171 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 172 - "path"
Cohesion: 0.19
Nodes (9): write(), Access, .PRIVATE, create_new(), create_private_dir(), is_private(), no_follow(), set_access() (+1 more)

### Community 174 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 175 - "row_of"
Cohesion: 0.23
Nodes (9): Host, clicked_of(), folder_names(), names_to(), row_of(), Selected, Folder, Host (+1 more)

### Community 176 - "build-site.py"
Cohesion: 0.26
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 177 - ".refresh"
Cohesion: 0.17
Nodes (5): folder_paths(), Row, Heading, Node, store()

### Community 178 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 179 - "UINT"
Cohesion: 0.17
Nodes (6): clip_contents(), clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 180 - "super"
Cohesion: 0.17
Nodes (7): decode(), plain_absolute_paths_are_accepted(), name_of(), text_of(), usual(), USUAL, usual_ports_are_in_order_and_named()

### Community 181 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 184 - "Candidate"
Cohesion: 0.20
Nodes (7): Candidate, Way, AsInFile, Remove, Replace, Row, row_of()

### Community 185 - "recent.rs"
Cohesion: 0.30
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 186 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 187 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 188 - ".new"
Cohesion: 0.24
Nodes (7): keys_label(), only_modifier(), page(), changeable(), keys_problem(), same_keys(), shortcuts()

### Community 189 - "logins"
Cohesion: 0.19
Nodes (9): close(), Login, LOGINS, logins(), mark(), Purpose, Files, Tunnels (+1 more)

### Community 190 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 191 - "stdio"
Cohesion: 0.23
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 192 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 193 - "The window"
Cohesion: 0.15
Nodes (13): Checking ports, First steps, Opening a session from the command line, Own colors of the terminals, Quick connect, Settings, Sidebar and session tree, Split view (+5 more)

### Community 194 - ".present"
Cohesion: 0.21
Nodes (4): KeyDialog, kind_names(), ports_open_and_closed_on_this_host(), show_public_key()

### Community 195 - "RemoteFiles"
Cohesion: 0.15
Nodes (3): Fetching, RemoteFiles, .NAME

### Community 196 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 197 - "pathbuf"
Cohesion: 0.24
Nodes (7): expand(), host_patterns_know_no_sets(), matches(), wildcards(), open_as_text(), show_in_folder(), system_program()

### Community 198 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 199 - "Kind"
Cohesion: 0.20
Nodes (7): each_kind_has_its_way_option_and_use(), Kind, .ALL, Dynamic, Local, Remote, write_into()

### Community 200 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 203 - "button"
Cohesion: 0.20
Nodes (5): button(), button_in(), info(), intro(), topic_in()

### Community 204 - "make_key"
Cohesion: 0.23
Nodes (8): exists(), keys_are_linked_into_place_and_never_replace_a_file(), keys_are_made_with_the_passphrase_from_a_pipe(), make_key(), opens_without_passphrase(), passphrase_problem(), Scratch, mode()

### Community 205 - "Settings"
Cohesion: 0.26
Nodes (3): Settings, load_wanted(), the_server_load_is_shown_as_the_session_and_settings_say()

### Community 206 - "Note"
Cohesion: 0.20
Nodes (9): Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, Swap, Moved (+1 more)

### Community 207 - "Widget"
Cohesion: 0.18
Nodes (8): buttons_below(), buttons_without_text(), carries_action(), drawn_pixels(), find_below(), find_row(), find_widget(), press_beside_suggestions()

### Community 208 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 210 - "Ending"
Cohesion: 0.20
Nodes (4): Ending, Crashed, Exited, Received

### Community 211 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 212 - "README.md"
Cohesion: 0.24
Nodes (5): Later, Not planned, Platforms and distribution, Roadmap, Still to be checked

### Community 213 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 214 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 215 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 216 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 217 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 218 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 219 - "Toolbar"
Cohesion: 0.20
Nodes (3): TOOLBARS, Item, Toolbar

### Community 220 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 222 - "Start"
Cohesion: 0.22
Nodes (6): Answer, Cancelled, Given, Late, first_answer(), Start

### Community 223 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 224 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 226 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 227 - "rfbClient"
Cohesion: 0.36
Nodes (8): damage(), keep_text(), of(), on_latin1(), on_password(), on_size(), on_update(), on_utf8()

### Community 229 - "secret.rs"
Cohesion: 0.36
Nodes (3): bind_textdomain_codeset(), bind_translations(), bindtextdomain()

### Community 230 - "bad_symbols"
Cohesion: 0.22
Nodes (8): drawn_in_colors(), every_symbol_is_drawn_bundled_and_colored_as_named(), in_colors(), is_colored(), one_color_is_told_from_several(), several_colors(), bad_symbols(), whereabouts()

### Community 231 - "windows/i18n.rs"
Cohesion: 0.44
Nodes (5): bind_translations(), LC_ALL, libintl_bind_textdomain_codeset(), libintl_setlocale(), libintl_wbindtextdomain()

### Community 232 - "github-release.py"
Cohesion: 0.31
Nodes (3): call(), main(), Stop

### Community 233 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 234 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 235 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 236 - "serve_on"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), files_askpass()

### Community 237 - "address"
Cohesion: 0.39
Nodes (7): address(), addresses_go_to_the_installed_pages_or_the_website(), installed_pages_open_at_their_heading(), launch(), launch_page(), not_opened(), open()

### Community 238 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 240 - "arguments"
Cohesion: 0.33
Nodes (5): Arg, Number, Text, arguments(), escaped()

### Community 241 - ".file"
Cohesion: 0.38
Nodes (5): Earlier, list_matches(), Place, Scope, Walk

### Community 242 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 243 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 244 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 245 - "SSH sessions"
Cohesion: 0.29
Nodes (7): Changing between SSH and RDP, Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 246 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 247 - "gio"
Cohesion: 0.38
Nodes (4): Done, Outcome, report_text(), the_report_names_the_number_left_out_first()

### Community 248 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 249 - "menus"
Cohesion: 0.67
Nodes (5): help_menu(), menus(), split_menu(), tools_menu(), view_menu()

### Community 250 - "Format"
Cohesion: 0.29
Nodes (5): Format, .ALL, Html, Lotse, MobaXterm

### Community 251 - ".connect_typed"
Cohesion: 0.43
Nodes (3): pick_suggestion(), suggested(), suggestion_list()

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

### Community 257 - "run"
Cohesion: 0.40
Nodes (6): Run, run(), Failed, Running, Starting, Stopped

### Community 258 - "Sidebar"
Cohesion: 0.33
Nodes (4): tools(), tools_list(), build_sidebar(), Sidebar

### Community 259 - "core/src/i18n.rs"
Cohesion: 0.70
Nodes (3): set_translator(), Translator, TRANSLATOR

### Community 260 - "Problem"
Cohesion: 0.40
Nodes (5): Problem, Host, ListenPort, Port, Target

### Community 261 - "keep"
Cohesion: 0.50
Nodes (4): keep(), note(), on_error(), on_log()

### Community 262 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 263 - "[1.5.2] - 2026-12-09"
Cohesion: 0.50
Nodes (4): [1.5.2] - 2026-12-09, Added, Changed, Fixed

### Community 264 - "[1.7.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.7.0] - 2026-12-10, Added, Changed, Fixed

### Community 266 - "Status"
Cohesion: 0.50
Nodes (4): Status, Connected, Connecting, Disconnected

### Community 267 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 268 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 272 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 273 - "[1.2.0] - 2026-12-02"
Cohesion: 0.67
Nodes (3): [1.2.0] - 2026-12-02, Added, Changed

### Community 274 - "[1.3.0] - 2026-12-03"
Cohesion: 0.67
Nodes (3): [1.3.0] - 2026-12-03, Added, Fixed

### Community 275 - "[1.4.1] - 2026-12-07"
Cohesion: 0.67
Nodes (3): [1.4.1] - 2026-12-07, Changed, Fixed

### Community 276 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 277 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 283 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **341 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+336 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2210 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **40 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `MainWindow`, `window.rs`, `manage.rs`, `RdpTab`, `store.rs`, `NewSessionDialog`, `sessions.rs`, `Split`, `TabStrip`, `client.rs`, `.join`, `windows/line.rs`, `TunnelEditor`, `plain.rs`, `ImportDialog`, `mobaxterm.rs`, `tunnels.rs`, `forwards.rs`, `import.rs`, `src/ssh.rs`, `FilesView`, `SftpBrowser`, `.new`, `sftp_browser.rs`, `TunnelList`, `theme.rs`, `transfers.rs`, `windows/terminal.rs`, `linux/ssh.rs`, `settings.rs`, `NewSession`, `Error`, `src/ftp.rs`, `exchange.rs`, `new_session.rs`, `opened.rs`, `ssh_file.rs`, `chain.rs`, `ssh_config_edit.rs`, `ssh`, `document.rs`, `ssh_config.rs`, `tree_actions.rs`, `Gateway`, `output.rs`, `.request`, `TransferPanel`, `ExportDialog`, `FtpTab`, `carriers.rs`, `kind.rs`, `sidebar.rs`, `NewSession`, `help.rs`, `ftp_tab.rs`, `TerminalView`, `linux/line.rs`, `StationList`, `telnet`, `toolbar.rs`, `transfer_panel.rs`, `src/askpass.rs`, `widgets.rs`, `tab.rs`, `.done`, `linux/terminal.rs`, `PortsDialog`, `Suggestions`, `src/helpers.rs`, `Home`, `Control`, `cell`, `rail.rs`, `preferences.rs`, `core/src/askpass.rs`, `src/ports.rs`, `.go`, `Run`, `windows/ssh.rs`, `themes.rs`, `glib`, `.build`, `.setup_menu`, `local.rs`, `server_load.rs`, `.refresh`, `Candidate`, `.new`, `remote_ops.rs`, `.present`, `.take`, `button`, `make_key`, `Note`, `Shown`, `.ask_convert`, `Start`, `address`, `permission_grid`, `gio`, `menus`, `Sidebar`?**
  _High betweenness centrality (0.257) - this node is a cross-community bridge._
- **Are the 283 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 283 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _341 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `MainWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.052313586796345415 - nodes in this community are weakly interconnected._
- **Why does `Status` connect `session.rs` to `worker.rs`, `Event`, `rdp/remote.rs`, `tab.rs`, `README.md`, `vnc.rs`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Should `window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05325537294563843 - nodes in this community are weakly interconnected._
- **Why does `SftpBrowser` connect `SftpBrowser` to `MainWindow`, `window.rs`, `local.rs`, `.go`, `permission_grid`, `FtpTab`, `FilesView`, `ftp_tab.rs`, `the_sidebar_changes_the_server_only_when_asked`, `.drag_content`, `sftp_browser.rs`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
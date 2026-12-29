# Graph Report - lotse  (2026-12-29)

Made by scripts/code-map.sh with graphify 0.9.106 from lotse 1.11.1.

## Corpus Check
- 209 files · ~521,191 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 33 file(s) not represented in the graph (top: (none) 10, .toml 5, .in 4)

## Summary
- 7236 nodes · 18299 edges · 293 communities (252 shown, 41 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 1174 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- MainWindow
- manage.rs
- sidebar.rs
- super
- windows/line.rs
- RdpTab
- window.rs
- NewSessionDialog
- icons.rs
- SftpBrowser
- store.rs
- tunnels.rs
- .join
- ImportDialog
- gettext
- sessions.rs
- src/helpers.rs
- run_with_ssh
- Split
- import.rs
- TabStrip
- forwards.rs
- TunnelEditor
- paths
- windows/rdp.rs
- TerminalColors
- FilesView
- gettext
- plain.rs
- vnc.rs
- sftp_browser.rs
- ffi.rs
- Status
- theme.rs
- rdp-test-server.c
- settings.rs
- Secret
- exchange.rs
- clipboard.rs
- src/ftp.rs
- TunnelList
- Channel
- shim.c
- ssh_file.rs
- Error
- ssh_config_edit.rs
- scancodes.rs
- watch.rs
- rdp/remote.rs
- linux/rdp.rs
- new_session.rs
- windows/terminal.rs
- FtpTab
- core/src/ftp.rs
- src/remote.rs
- Opt
- Changelog
- vnc.c
- SessionList
- .take
- ssh_config.rs
- Question
- transfer.rs
- UINT
- profile.rs
- Client
- transfers.rs
- output.rs
- tree_actions.rs
- document.rs
- Field
- masters.rs
- Inner
- windows/shm.rs
- ExportDialog
- WinTerminal
- .request
- Inner
- rdp_of
- client.rs
- extras.rs
- Paths
- Milestone 5: design round (branch m5-design, from m4-complete)
- help.rs
- worker.rs
- carriers.rs
- Home
- NewSession
- platform/mod.rs
- TerminalView
- io.rs
- linux/ssh.rs
- .drag_content
- chain.rs
- kind.rs
- telnet.rs
- surface.rs
- StationList
- terminal_interface
- check-pool.py
- known.rs
- ToMain
- ToWorker
- linux/line.rs
- Terminal
- src/askpass.rs
- rdp-worker-test.py
- .done
- Link
- PortsDialog
- linux/shm.rs
- Preferences
- File
- toolbar.rs
- widgets.rs
- windows/i18n.rs
- preferences.rs
- Run
- unix.rs
- env
- Control
- Event
- core/src/askpass.rs
- Canvas
- .build
- TestRows
- Fake
- testdir.rs
- build.rs
- Configuration files
- linux
- tab.rs
- Suggestions
- Session
- gateway.rs
- reopen
- terminal_log.rs
- linux/terminal.rs
- Event
- core/src/helpers.rs
- dib.rs
- src/ssh.rs
- Launcher
- themes.rs
- Architecture
- RemoteView
- local.rs
- telnet_and_serial_tabs_talk_to_socat
- palette.rs
- files/mod.rs
- write
- windows.rs
- .decode
- Porting Lotse to macOS and Windows
- .github/workflows/ci.yml
- with
- Turned
- Plan
- run
- check-pool-test.py
- none.rs
- ClipMode
- README.md
- vendor-finish.py
- ipc.rs
- Form
- windows/ssh.rs
- folds.rs
- fs
- Gateway
- server_load.rs
- build-site.py
- dialogs.rs
- Chooser
- OpenSsh
- Added
- UINT
- KeyKind
- proto.rs
- Resolved
- index.md
- Toolbar
- Band
- session.rs
- recent.rs
- Lotse UI design
- RDP
- transfer_panel.rs
- .send
- logins
- remote_ops.rs
- Note
- Target
- Releasing Lotse
- The window
- .drop
- .take
- Ending
- core/src/news.rs
- page.rs
- pixels.rs
- keyring.c
- Decisions (nightly-m1)
- Conn
- .spawn
- icon-sheet.py
- Lotse
- Directory
- Session
- Packaging and delivery
- Guides
- windows
- keys.rs
- Shown
- ui-test.sh
- respond
- Start
- Design round (branch m5-design, from m4-complete)
- Layout round (branch m6-layout, from m5-design)
- Verifier
- Writer
- 11. Planned crate structure
- button
- .ask_convert
- TargetError
- github-release.py
- clipboard_requests_go_out_one_at_a_time
- Milestone 1
- Fault
- core/src/ports.rs
- Button
- bind_row
- Troubleshooting
- serve_on
- end
- address
- entry_icon
- .attach
- Installation
- MultiExec
- Security
- SSH sessions
- Tunnels
- linux
- .spawn
- Format
- viewers.rs
- State
- Lotse and MobaXterm
- Contributing
- The file browser
- release.sh
- drawn_in_colors
- open_settings
- [1.4.0] - 2026-12-04
- [1.5.0] - 2026-12-08
- [1.6.0] - 2026-12-10
- [1.7.0] - 2026-12-10
- [1.8.0] - 2026-12-14
- Request
- quote
- apt-repo.sh
- rdp-server.sh
- windows-bundle.ps1
- KeyRow
- Fault
- Policy
- [1.2.1] - 2026-12-03
- Lotse
- Known limits
- shortcuts.md
- main
- check-public.sh
- code-map.sh
- title_bar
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
2. `MainWindow` - 206 edges
3. `NewSessionDialog` - 136 edges
4. `RdpTab` - 123 edges
5. `SftpBrowser` - 114 edges
6. `gettext()` - 95 edges
7. `paths()` - 67 edges
8. `NewSession` - 65 edges
9. `settle()` - 65 edges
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

## Communities (293 total, 41 thin omitted)

### Community 0 - "MainWindow"
Cohesion: 0.04
Nodes (23): Command, environment(), askpass_program(), log_levels(), login_command(), own_login_command(), ssh(), wrap() (+15 more)

### Community 1 - "manage.rs"
Cohesion: 0.07
Nodes (94): read(), a_host_of_the_ssh_configuration_is_edited_placed_and_deleted(), a_jump_host_never_joins_a_proxy_command(), a_line_break_never_reaches_a_session_file_of_lotse(), an_rdp_session_is_edited_copied_and_deleted(), an_ssh_session_has_a_name_of_several_words(), an_ssh_session_is_edited_renamed_and_deleted(), bad_folder() (+86 more)

### Community 2 - "sidebar.rs"
Cohesion: 0.05
Nodes (40): change_ways(), chosen_symbol(), Clicked, Folder, Host, Hosts, Nothing, clicked_of() (+32 more)

### Community 3 - "super"
Cohesion: 0.04
Nodes (50): Outcome, report_text(), the_report_names_the_number_left_out_first(), listens(), PROBE_TIME, TIME, APP_ID, base() (+42 more)

### Community 4 - "windows/line.rs"
Cohesion: 0.03
Nodes (47): CONNECT_TIME, console_modes(), Escape, None, Sequence, Single, Started, F_ABORT_ON_ERROR (+39 more)

### Community 6 - "window.rs"
Cohesion: 0.04
Nodes (63): a_session_ends_well_by_its_exit_code(), answer_asked(), bad_symbols(), build_sidebar(), buttons_below(), buttons_without_text(), capture_widget(), carries_action() (+55 more)

### Community 7 - "NewSessionDialog"
Cohesion: 0.04
Nodes (5): entry(), folder_text(), NewSessionDialog, tile_texts(), TILES

### Community 8 - "icons.rs"
Cohesion: 0.03
Nodes (77): ADD, ALL, APPLICATIONS_UTILITIES, AVATAR, BOOKMARK, CANCEL, CHECK, CLOSE (+69 more)

### Community 9 - "SftpBrowser"
Cohesion: 0.06
Nodes (4): is_parent(), SftpBrowser, Link, WeakBrowser

### Community 10 - "store.rs"
Cohesion: 0.07
Nodes (63): is_free_but(), load_all(), load_all(), same_name(), load(), set_own_config(), add_include(), apply_own_config() (+55 more)

### Community 11 - "tunnels.rs"
Cohesion: 0.06
Nodes (60): apply(), AUTO, BIND_ALL, Change, change(), changes_leave_the_rest_of_the_file_alone(), each_kind_has_its_way_option_and_use(), entry() (+52 more)

### Community 12 - ".join"
Cohesion: 0.10
Nodes (63): kind_icon(), a_click_beside_a_dialog_closes_it_unless_it_was_changed(), a_session_changes_between_rdp_and_ssh(), activate(), activating_a_host_row_starts_ssh(), Ssh, alive(), answer() (+55 more)

### Community 13 - "ImportDialog"
Cohesion: 0.06
Nodes (26): Choice, Rename, Replace, Skip, Report, Way, AsInFile, Remove (+18 more)

### Community 14 - "gettext"
Cohesion: 0.07
Nodes (65): gettext(), not_this_kind(), a_line_with_logout_before_the_symbol_is_read(), a_page_of_plain_links_is_read_with_escapes(), alias_note(), alias_of(), Arg, Number (+57 more)

### Community 15 - "sessions.rs"
Cohesion: 0.08
Nodes (51): Item, Step, At, Key, walk(), bad_entries_are_reported(), contains(), control_characters_never_reach_the_tree() (+43 more)

### Community 16 - "src/helpers.rs"
Cohesion: 0.06
Nodes (43): addresses_of(), ASKPASS_ENV, askpass_is_found_from_another_process(), askpass_program(), check_addresses(), exists(), first_line(), KeyDialog (+35 more)

### Community 17 - "run_with_ssh"
Cohesion: 0.09
Nodes (61): path(), wait_until_idle(), capture(), close_tab(), control_sockets(), echo_server(), IconSet, Adwaita (+53 more)

### Community 18 - "Split"
Cohesion: 0.06
Nodes (21): arrangement(), arrow_keys_lead_to_the_pane_beside(), Direction, .ALL, Down, Left, Right, Up (+13 more)

### Community 19 - "import.rs"
Cohesion: 0.08
Nodes (44): entries(), export(), parse(), parse_page(), text_of(), a_desktop_follows_its_renamed_gateway(), a_failed_replace_puts_the_files_back_whole(), a_file_that_cannot_be_read_is_never_removed() (+36 more)

### Community 20 - "TabStrip"
Cohesion: 0.07
Nodes (22): CloseHandler, HomeHandler, HomeTab, Kind, Ftp, Ftps, kind_image(), Local (+14 more)

### Community 21 - "forwards.rs"
Cohesion: 0.08
Nodes (50): Tunnel, release(), a_child_before_its_exec_does_not_take_the_port(), a_connection_is_gone_after_two_missing_answers(), active(), all_saved(), answered(), ask() (+42 more)

### Community 22 - "TunnelEditor"
Cohesion: 0.07
Nodes (15): arrow(), drawing(), entry(), label(), note(), OnSaved, or_dots(), purpose() (+7 more)

### Community 23 - "paths"
Cohesion: 0.06
Nodes (14): keep_ssh_config(), paths(), Settings, command_line(), local_options(), own_program(), Place, File (+6 more)

### Community 24 - "windows/rdp.rs"
Cohesion: 0.03
Nodes (11): EnterError, NoChannel, Unprotected, harden(), KILLED, LAST_WORDS, MAX_FRAME, MAX_HANDLES (+3 more)

### Community 25 - "TerminalColors"
Cohesion: 0.05
Nodes (43): chosen(), Preset, preset(), PRESETS, presets_set_three_values_and_are_recognized(), Accent, .ALL, Blue (+35 more)

### Community 26 - "FilesView"
Cohesion: 0.08
Nodes (17): arrow(), Call, column(), DEFAULT_DIVIDER, DividerMoved, FilesView, move_panel(), relay() (+9 more)

### Community 27 - "gettext"
Cohesion: 0.06
Nodes (18): DOMAIN, german_translation_is_used(), german_translation_reaches_the_core(), gettext(), init(), main(), CHANGES, dialog() (+10 more)

### Community 28 - "plain.rs"
Cohesion: 0.06
Nodes (31): addresses(), BAUD_RATES, bracketed(), DEFAULT_BAUD, files_round_trip_and_say_what_is_wrong(), find(), Flow, .ALL (+23 more)

### Community 29 - "vnc.rs"
Cohesion: 0.09
Nodes (33): button_bit(), buttons_and_wheel_as_vnc_counts_them(), Callbacks, Client, clipboard_text_in_both_encodings(), from_latin1(), lotse_vnc_auth_failed(), lotse_vnc_connect() (+25 more)

### Community 30 - "sftp_browser.rs"
Cohesion: 0.10
Nodes (28): a_folder_with_fifty_thousand_entries(), browser_in(), browsing_sorting_and_hidden_files(), clear_drag_cache(), delete_question(), drag_base(), drag_folder(), DRAG_KEPT (+20 more)

### Community 31 - "ffi.rs"
Cohesion: 0.07
Nodes (44): Callbacks, CLIP_DATA, CLIP_READY, CLIP_REMOTE_IMAGE, CLIP_REMOTE_OTHER, CLIP_REMOTE_TEXT, CLIP_REQUEST, CLIP_REQUEST_FILES (+36 more)

### Community 32 - "Status"
Cohesion: 0.04
Nodes (50): After 1.9.0: pictures, README and manual page, After 1.9.0: toward Debian unstable, After step 11: zombies, Debian main: open point, Known limits, Known messages, Milestone 2: done (steps 6 to 10, one commit each), Not tested (+42 more)

### Community 33 - "theme.rs"
Cohesion: 0.09
Nodes (40): watch_theme(), accent_rule(), adw_accent(), apply_scheme(), built_in_title(), color_choices(), CSS, DRACULA (+32 more)

### Community 34 - "rdp-test-server.c"
Cohesion: 0.08
Nodes (16): accepted(), activate(), context_free(), context_new(), copy_or_paste(), on_key(), on_mouse(), on_mouse_ex() (+8 more)

### Community 35 - "settings.rs"
Cohesion: 0.12
Nodes (42): ACCENT, accent_and_news_are_kept(), CLOSE_ENDED_TABS, CONNECTION_NOTICE, decline_include(), EDIT_SSH_CONFIG, editing_ssh_config_is_on_until_switched_off(), ended_tabs_can_be_closed() (+34 more)

### Community 36 - "Secret"
Cohesion: 0.10
Nodes (22): Account, Passwords, Secret, Keyring, keyring_stores_and_finds_passwords(), lookup(), lotse_keyring_lookup(), lotse_keyring_store() (+14 more)

### Community 37 - "exchange.rs"
Cohesion: 0.11
Nodes (24): candidate(), Chosen, describe(), Entry, entry_of(), export_mobaxterm(), export_page(), Exported (+16 more)

### Community 38 - "clipboard.rs"
Cohesion: 0.08
Nodes (19): has_files(), has_image(), has_text(), Pending, PendingImage, PNG, read_files(), RemoteContent (+11 more)

### Community 39 - "src/ftp.rs"
Cohesion: 0.09
Nodes (27): ANONYMOUS_PASSWORD, fingerprint(), folder(), ftp_against_pyftpdlib(), ftp_anonymous_against_pyftpdlib(), ftps_with_an_accepted_certificate(), Inner, MAX_CONNECTIONS (+19 more)

### Community 40 - "TunnelList"
Cohesion: 0.09
Nodes (9): forget_jumps(), jumps(), learn_jumps(), notes(), title(), version(), Row, TunnelDialog (+1 more)

### Community 41 - "Channel"
Cohesion: 0.11
Nodes (18): askpass_main(), a_worker_gets_its_channel_and_handles(), Channel, current_process(), duplicate(), empty_and_large_messages_are_refused(), enter_worker(), event() (+10 more)

### Community 42 - "shim.c"
Cohesion: 0.09
Nodes (29): configure(), force_nla(), hardware_decoding(), lotse_rdp_auth_failed(), lotse_rdp_button(), lotse_rdp_clip_answer(), lotse_rdp_clip_events(), lotse_rdp_clip_offer() (+21 more)

### Community 43 - "ssh_file.rs"
Cohesion: 0.10
Nodes (41): a_command_brings_its_terminal_and_takes_it_along(), a_new_file_is_written_in_a_fixed_order(), argument(), block(), by_hand(), COLORS, COMMENT, comments_behind_values_are_no_values() (+33 more)

### Community 44 - "Error"
Cohesion: 0.10
Nodes (16): Client, Ftp, Local, Sftp, Error, Closed, Denied, Local (+8 more)

### Community 45 - "ssh_config_edit.rs"
Cohesion: 0.13
Nodes (38): a_block_is_deleted_without_the_comments_around_it(), a_file_changed_since_reading_is_not_written(), a_jump_host_is_not_put_beside_a_proxy_command_written_meanwhile(), a_last_line_without_an_end_stays_so_when_a_line_goes(), a_later_block_of_the_same_name_is_named(), a_line_break_never_reaches_the_file(), a_new_option_goes_behind_the_last_one_with_its_indent(), a_simple_block_is_read_with_what_it_says() (+30 more)

### Community 46 - "scancodes.rs"
Cohesion: 0.05
Nodes (8): evdev(), keys_become_the_keycodes_of_their_places(), modifiers_keep_their_side(), PAUSE, rdp_keycode(), scancodes_map_to_evdev(), side(), XKB

### Community 47 - "watch.rs"
Cohesion: 0.08
Nodes (14): add(), add_keeps_a_copy_of_the_event(), add_to(), attach(), Callback, calls_back_while_the_event_is_set(), check(), dispatch() (+6 more)

### Community 48 - "rdp/remote.rs"
Cohesion: 0.13
Nodes (23): answer(), answer_raw(), Client, clipboard(), clipboard_text_conversion(), credentials(), drop_input(), fill() (+15 more)

### Community 49 - "linux/rdp.rs"
Cohesion: 0.09
Nodes (12): Channel, ending(), endings(), enter_worker(), Handle, harden(), messages_carry_handles(), take_channel() (+4 more)

### Community 50 - "new_session.rs"
Cohesion: 0.06
Nodes (21): ADVANCED, BOOKMARK, choice(), chosen_own(), CLIP_MODES, config_problem(), DATA_BITS, EXAMPLE_DEVICE (+13 more)

### Community 51 - "windows/terminal.rs"
Cohesion: 0.07
Nodes (16): end_all(), Child, exit_code(), full_path(), Listener, literal(), local_shell(), mouse_report() (+8 more)

### Community 52 - "FtpTab"
Cohesion: 0.11
Nodes (10): Ftp, account(), FtpTab, live(), place(), State, Connected, Connecting (+2 more)

### Community 53 - "core/src/ftp.rs"
Cohesion: 0.10
Nodes (29): code_of(), command(), commands_cannot_be_ended_by_a_name(), days(), epsv_port(), facts_with_mode(), list_entry(), listings_in_both_forms() (+21 more)

### Community 54 - "src/remote.rs"
Cohesion: 0.08
Nodes (34): control_characters_never_reach_the_interface(), display(), Entry, entry(), is_device_name(), is_harmless(), is_hidden(), is_plain_name() (+26 more)

### Community 55 - "Opt"
Cohesion: 0.08
Nodes (31): Change, Forwards, Set, changes(), forward_line(), forward_of(), Found, join() (+23 more)

### Community 56 - "Changelog"
Cohesion: 0.05
Nodes (36): [1.10.0] - 2026-12-18, [1.10.1] - 2026-12-22, [1.11.0] - 2026-12-28, [1.11.1] - 2026-12-29, [1.1.0] - 2026-12-02, [1.2.0] - 2026-12-02, [1.3.0] - 2026-12-03, [1.4.1] - 2026-12-07 (+28 more)

### Community 57 - "vnc.c"
Cohesion: 0.11
Nodes (27): damage(), handle(), keep(), keep_text(), lotse_vnc_auth_failed(), lotse_vnc_connect(), lotse_vnc_error(), lotse_vnc_free() (+19 more)

### Community 58 - "SessionList"
Cohesion: 0.08
Nodes (3): also_named(), SessionList, tree_shows_sections_and_opens_hosts()

### Community 59 - ".take"
Cohesion: 0.11
Nodes (28): expected_fingerprint(), heading(), log_in(), log_in_as(), log_in_with(), logged(), logged_times(), paste() (+20 more)

### Community 60 - "ssh_config.rs"
Cohesion: 0.11
Nodes (28): admits(), aliases(), basic_file(), fixture(), hostile_names_are_skipped(), include_fan_out_is_bounded(), include_loop_is_reported(), includes() (+20 more)

### Community 61 - "Question"
Cohesion: 0.07
Nodes (6): Look, Destructive, Plain, Suggested, Question, .NAME

### Community 62 - "transfer.rs"
Cohesion: 0.12
Nodes (16): a_failed_write_ends_the_writing(), answers_against_the_protocol_end_the_reading(), checked(), dropping_ends_what_is_in_flight(), Fake, pattern(), Pending, Pending<T> (+8 more)

### Community 63 - "UINT"
Cohesion: 0.12
Nodes (20): clip_event(), clip_monitor_ready(), clip_server_capabilities(), clip_server_contents(), clip_server_data(), clip_server_formats(), clip_server_request(), delegate_answer() (+12 more)

### Community 64 - "profile.rs"
Cohesion: 0.12
Nodes (21): Broken, broken_profile_with_the_host_of_a_named_one(), clipboard_modes(), DEFAULT_PORT, find(), load(), Loaded, MAX_FILES (+13 more)

### Community 65 - "Client"
Cohesion: 0.08
Nodes (5): attributes(), Client, Handle, ReadAt, WriteAt

### Community 66 - "transfers.rs"
Cohesion: 0.13
Nodes (25): a_cancelled_download_leaves_nothing_behind(), a_cancelled_replace_leaves_the_old_file_whole(), a_download_does_not_leave_its_target_folder(), a_folder_is_downloaded_without_following_its_links(), a_replace_cancelled_at_any_point_keeps_one_whole_file(), a_replaced_file_keeps_its_permissions(), below(), existing_files_are_only_replaced_when_the_user_says_so() (+17 more)

### Community 67 - "output.rs"
Cohesion: 0.17
Nodes (15): Counter, Fixture, full_screen_programs_are_left_out(), goes_on(), KEPT, lines_are_handed_out_once(), lines_text(), MAX_WRAP (+7 more)

### Community 68 - "tree_actions.rs"
Cohesion: 0.15
Nodes (25): config_question(), lines_view(), numbered(), shown_path(), stamp(), Target, Path, Reload (+17 more)

### Community 69 - "document.rs"
Cohesion: 0.13
Nodes (19): a_broken_file_is_reported_with_its_line_and_left_alone(), a_change_leaves_everything_else_byte_for_byte(), a_link_stays_a_link(), a_missing_file_starts_with_the_header(), BOM, dir(), line_at(), line_ends_a_mark_and_an_open_end_are_kept() (+11 more)

### Community 70 - "Field"
Cohesion: 0.07
Nodes (27): Field, Command, Comment, Device, Domain, Folder, Gateway, Host (+19 more)

### Community 71 - "masters.rs"
Cohesion: 0.14
Nodes (20): a_master_ends_when_no_tab_runs_on_it(), a_master_ends_with_its_last_tab(), a_tab_closed_before_its_path_was_known(), a_tab_that_gave_up_holds_nothing_back_until_it_tries_again(), a_tab_that_is_still_opening_holds_everything_back(), a_tab_that_stays_unclear_holds_everything_back(), an_idle_tab_ends_nothing_while_another_is_not_known(), Found (+12 more)

### Community 72 - "Inner"
Cohesion: 0.07
Nodes (11): SortKey, Modified, Name, Size, CommandSource, FileActivated, FollowToggled, Inner (+3 more)

### Community 73 - "windows/shm.rs"
Cohesion: 0.11
Nodes (9): blobs_go_through_sections(), create(), files_and_other_handles_are_refused(), Mapping, read_blob(), read_image(), read_limited(), views_share_memory() (+1 more)

### Community 74 - "ExportDialog"
Cohesion: 0.10
Nodes (3): Done, ExportDialog, session_row()

### Community 76 - ".request"
Cohesion: 0.12
Nodes (25): Inside, Request, ChangeWays, CheckPort, Delete, DeleteConfig, DeleteFolder, DeleteFolders (+17 more)

### Community 77 - "Inner"
Cohesion: 0.10
Nodes (8): add_keys(), add_mouse(), BytesFn, Callbacks, Inner, Pending, Size, TitleFn

### Community 78 - "rdp_of"
Cohesion: 0.11
Nodes (21): add_damage(), authenticate(), begin_paint(), client_new(), copy_rect(), desktop_resize(), end_paint(), forget_password() (+13 more)

### Community 79 - "client.rs"
Cohesion: 0.09
Nodes (17): a_file_with_a_wrong_size_is_read_to_its_end(), a_large_directory_is_listed(), ANSWER_SECONDS, connect(), files_of_a_real_server(), Inner, LOGIN_SECONDS, MAX_CHUNK (+9 more)

### Community 80 - "extras.rs"
Cohesion: 0.09
Nodes (21): COMMENT, Extras, Icon, .ALL, ICON, Container, Database, Linux (+13 more)

### Community 81 - "Paths"
Cohesion: 0.10
Nodes (6): Paths, LinuxPaths, folders_are_absolute_and_runtime_is_missing(), from_env(), installed(), SystemPaths

### Community 82 - "Milestone 5: design round (branch m5-design, from m4-complete)"
Cohesion: 0.06
Nodes (31): Ctrl+F for the session tree (2026-12-09), Deleting a folder with its sessions (2026-12-09), Fonts on Windows (2026-12-10), GitHub issues 7 to 15 (2026-12-08), Hiding the rail and the quick-connect field (2026-12-09), Issue 42, part B (2026-12-14), Issues 32 to 37 (2026-12-10), Issues 42, 45 and 54 to 58 (2026-12-28) (+23 more)

### Community 83 - "help.rs"
Cohesion: 0.12
Nodes (28): ALL, bold_names_of_the_guides_are_those_of_the_program(), CERTIFICATES, every_topic_is_a_page_with_that_heading(), EXPORT, FTP, headings(), IMPORT (+20 more)

### Community 84 - "worker.rs"
Cohesion: 0.12
Nodes (12): Interest, Readable, Writable, Channel, Incoming, Empty, End, Message (+4 more)

### Community 85 - "carriers.rs"
Cohesion: 0.10
Nodes (20): alive(), Carrier, CHECK_TIME, connect(), end_all_own(), end_own(), failure_lines(), forget_all() (+12 more)

### Community 86 - "Home"
Cohesion: 0.11
Nodes (8): Home, tile(), bind_row(), host_icon(), host_kind(), tab_kind(), kind_name(), empty_state()

### Community 87 - "NewSession"
Cohesion: 0.16
Nodes (5): Found, fill(), include_question(), Change, NewSession

### Community 88 - "platform/mod.rs"
Cohesion: 0.08
Nodes (5): CREATE_NO_WINDOW, end_children_with_lotse(), parent_process(), pipe_client(), process_start()

### Community 90 - "io.rs"
Cohesion: 0.13
Nodes (20): set_translator(), Translator, TRANSLATOR, a_failing_command_tells_what_it_said(), answer(), apart(), block_on(), commands_succeed_fail_or_run_out_of_time() (+12 more)

### Community 91 - "linux/ssh.rs"
Cohesion: 0.10
Nodes (21): check_control_path(), control_dir_is_private(), control_paths_that_ssh_would_expand_are_refused(), create_private_dir(), END_TIME, Errors, File, Terminal (+13 more)

### Community 92 - ".drag_content"
Cohesion: 0.09
Nodes (8): Fetch, Done, Idle, Running, FetchGuard, Fetching, RemoteFiles, .NAME

### Community 93 - "chain.rs"
Cohesion: 0.16
Nodes (24): a_station_is_made_from_and_taken_into_its_parts(), arrows(), broken(), CLOSED, countable(), explain(), first_wrong(), from_parts() (+16 more)

### Community 94 - "kind.rs"
Cohesion: 0.20
Nodes (18): a_refused_change_leaves_everything(), all_that_was_written_by_hand_is_named(), an_rdp_session_becomes_an_ssh_session(), an_ssh_session_becomes_an_rdp_session(), as_kind(), can_become(), change_kind(), Home (+10 more)

### Community 95 - "telnet.rs"
Cohesion: 0.11
Nodes (21): BINARY, DO, DONT, ECHO, IAC, IS, MAX_SUB, only_what_a_terminal_needs_is_agreed_to() (+13 more)

### Community 96 - "surface.rs"
Cohesion: 0.17
Nodes (16): frame_image(), a_lent_buffer_is_never_written(), add(), both_buffers_catch_up_with_missed_changes(), Buffer, Buffers, copy(), H (+8 more)

### Community 98 - "terminal_interface"
Cohesion: 0.15
Nodes (6): directory(), exit_code(), literal(), terminal_interface(), VteTerminal, wait_until()

### Community 99 - "check-pool.py"
Cohesion: 0.13
Nodes (13): Bad, check(), check_root(), check_tree(), dearmor(), digest(), files_below(), judge() (+5 more)

### Community 100 - "known.rs"
Cohesion: 0.17
Nodes (24): Table, Value, accepted(), check(), check_for(), entry(), first_use_then_same_then_changed(), FTP_HEADER (+16 more)

### Community 101 - "ToMain"
Cohesion: 0.07
Nodes (25): Rect, Status, Connected, Connecting, Disconnected, ToMain, Certificate, ClipboardData (+17 more)

### Community 102 - "ToWorker"
Cohesion: 0.07
Nodes (27): ToWorker, Buffers, CertificateAnswer, ClipboardData, ClipboardFiles, ClipboardImage, ClipboardImageRequest, ClipboardKinds (+19 more)

### Community 103 - "linux/line.rs"
Cohesion: 0.15
Nodes (17): a_line_is_set_as_asked(), CONNECT_TIME, line_settings(), main(), other_arguments_are_not_for_this(), Own, pump_input(), say() (+9 more)

### Community 104 - "Terminal"
Cohesion: 0.09
Nodes (6): Look, Source, Primary, Terminal, TitleChanged, Typed

### Community 105 - "src/askpass.rs"
Cohesion: 0.10
Nodes (17): BINDING, exchange(), helper_main(), left_by(), login_of(), only_what_ended_runs_left_is_taken_away(), open_pipe(), parent_host() (+9 more)

### Community 106 - "rdp-worker-test.py"
Cohesion: 0.12
Nodes (7): Two tests that failed now and then (2026-12-09), short(), start(), wait(), facts(), main(), serve()

### Community 107 - ".done"
Cohesion: 0.27
Nodes (4): browse_and_transfer(), Client, Lent, refused()

### Community 108 - "Link"
Cohesion: 0.11
Nodes (5): Busy, Link, Login, again(), resolved()

### Community 110 - "linux/shm.rs"
Cohesion: 0.15
Nodes (10): blobs(), buffers_cannot_shrink(), create(), Mapping, mappings_share_memory(), read_blob(), read_image(), read_limited() (+2 more)

### Community 111 - "Preferences"
Cohesion: 0.16
Nodes (8): Actions, keys_label(), only_modifier(), Preferences, preset_title(), changeable(), keys_problem(), same_keys()

### Community 112 - "File"
Cohesion: 0.18
Nodes (8): ask_how_to_open(), File, Later, Opened, Owner, RemoteStamp, Stamp, stamp_of()

### Community 113 - "toolbar.rs"
Cohesion: 0.16
Nodes (19): about_dialog(), apply_shortcuts(), changeable_shortcuts(), COMPACT, HELP_KEY, help_menu(), LARGE, menus() (+11 more)

### Community 114 - "widgets.rs"
Cohesion: 0.14
Nodes (15): add_beside(), BESIDE, button(), close_beside(), close_beside_unchanged(), content(), is_beside(), report_dialog() (+7 more)

### Community 115 - "windows/i18n.rs"
Cohesion: 0.13
Nodes (10): debug_output_hides_the_text(), wipe(), bind_textdomain_codeset(), bind_translations(), bindtextdomain(), bind_translations(), LC_ALL, libintl_bind_textdomain_codeset() (+2 more)

### Community 116 - "preferences.rs"
Cohesion: 0.11
Nodes (14): accent_title(), APPEARANCE, BUTTONS, draw_look(), GENERAL, group(), page(), rgba() (+6 more)

### Community 117 - "Run"
Cohesion: 0.22
Nodes (9): create_part(), local_folder(), Part, Run, shown(), Stop, Cancelled, Failed (+1 more)

### Community 118 - "unix.rs"
Cohesion: 0.18
Nodes (15): Access, access_and_ownership(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_own(), is_private() (+7 more)

### Community 119 - "env"
Cohesion: 0.09
Nodes (22): image, APT_SIGNING_KEY, GH_PUBLISH_TOKEN, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN (+14 more)

### Community 120 - "Control"
Cohesion: 0.18
Nodes (9): Plain, connect_tcp(), ConnectError, Certificate, Login, Other, Control, io_error() (+1 more)

### Community 121 - "Event"
Cohesion: 0.13
Nodes (16): Event, Certificate, ClipboardFilesRequest, ClipboardImage, ClipboardImageRequest, ClipboardOffer, ClipboardReady, ClipboardRequest (+8 more)

### Community 122 - "core/src/askpass.rs"
Cohesion: 0.13
Nodes (21): clean(), fingerprint(), is_invisible(), MAGIC, MAX_ANSWER, MAX_LINES, MAX_PROMPT, MAX_REQUEST (+13 more)

### Community 123 - "Canvas"
Cohesion: 0.14
Nodes (7): rgba(), Canvas, .NAME, Draw, Fonts, Resized, Run

### Community 124 - ".build"
Cohesion: 0.16
Nodes (11): beside(), block(), chooser(), note(), noted(), switch(), symbol_names(), tile() (+3 more)

### Community 125 - "TestRows"
Cohesion: 0.12
Nodes (3): combo(), switch(), TestRows

### Community 126 - "Fake"
Cohesion: 0.23
Nodes (8): a_flood_does_not_starve_the_main_loop(), dropping_the_last_frame_inside_the_session_is_safe(), Fake, old_generations_are_ignored(), release_comes_after_the_last_user(), requests_in_quick_succession_are_not_a_violation(), the_error_text_survives_an_early_exit(), violations_end_the_worker()

### Community 127 - "testdir.rs"
Cohesion: 0.16
Nodes (11): a_folder_goes_when_the_test_passes_and_stays_when_it_fails(), a_sweep_removes_what_a_run_broken_off_left_and_nothing_else(), KEPT, pid_of(), PREFIX, remove(), running(), sweep() (+3 more)

### Community 128 - "build.rs"
Cohesion: 0.21
Nodes (19): APP_ICON, command(), compile_icons(), fail(), flags(), HEADERS, icon_file(), ICON_SIZES (+11 more)

### Community 129 - "Configuration files"
Cohesion: 0.10
Nodes (21): ~/.config/lotse/ftp_known_hosts.toml, ~/.config/lotse/rdp.d/NAME.toml, ~/.config/lotse/rdp_known_hosts.toml, ~/.config/lotse/sessions.d/NAME.toml, ~/.config/lotse/sessions.toml, ~/.config/lotse/settings.toml, ~/.config/lotse/ssh_config, ~/.config/lotse/themes/NAME.toml (+13 more)

### Community 130 - "linux"
Cohesion: 0.10
Nodes (20): image, LOTSE_INTERNAL_PATTERNS, REPOSITORY, SERVER, SHA, TOKEN, jobs, linux (+12 more)

### Community 131 - "tab.rs"
Cohesion: 0.12
Nodes (10): a_vnc_key_comes_up_as_it_went_down(), answer_later(), Bar, BoolHandler, DEFAULT_SIZE, keysym_to_send(), READ_TIMEOUT, RESIZE_DELAY (+2 more)

### Community 132 - "Suggestions"
Cohesion: 0.13
Nodes (5): close_on_click_beside(), is_beside(), matching(), Suggestions, suggestions_contain_the_text_and_skip_what_is_typed_in_full()

### Community 134 - "gateway.rs"
Cohesion: 0.14
Nodes (13): a_free_port_is_free_and_another_than_one_in_use(), free_port(), gateways_are_read_written_and_checked(), gateways_cannot_reach_a_shell(), HOST, KEYS, messages_name_the_gateway_or_the_station(), PORT (+5 more)

### Community 135 - "reopen"
Cohesion: 0.10
Nodes (19): GH_TOKEN, NUMBER, REPO, types, jobs, reopen, name, on (+11 more)

### Community 136 - "terminal_log.rs"
Cohesion: 0.17
Nodes (7): a_recording_is_private_and_replaces_what_is_there(), LAST_WORDS, Log, open(), open_new(), open_with(), wait_for()

### Community 137 - "linux/terminal.rs"
Cohesion: 0.22
Nodes (13): background(), compose_text(), create_terminal(), font(), local_shell(), press_key(), SEARCH_FLAGS, select_text() (+5 more)

### Community 138 - "Event"
Cohesion: 0.13
Nodes (13): Event, Ask, AskDirect, LeftBehind, Progress, Finish, listed(), RemotePart (+5 more)

### Community 139 - "core/src/helpers.rs"
Cohesion: 0.20
Nodes (17): is_host_name(), MAX_PASSPHRASE, Ping, ping_arguments(), PING_COUNT, ping_lines_and_summaries(), ping_summary(), Place (+9 more)

### Community 140 - "dib.rs"
Cohesion: 0.22
Nodes (18): a_picture_survives_both_ways(), BI_BITFIELDS, BI_RGB, byte_of(), decode(), encode(), header(), HEADER (+10 more)

### Community 141 - "src/ssh.rs"
Cohesion: 0.21
Nodes (15): check_command(), commands_on_a_shared_connection_cannot_connect_by_themselves(), forward_spec(), gateway_command(), holder_command(), load_command(), OWN_CONFIG, own_forwarding() (+7 more)

### Community 142 - "Launcher"
Cohesion: 0.12
Nodes (4): Fake, Launcher, prepare(), sharing_is_only_prepared_where_it_is_possible()

### Community 143 - "themes.rs"
Cohesion: 0.26
Nodes (17): a_copy_is_a_new_file_that_reads_the_same(), Colors, colors_are_only_hex(), exists(), folder(), load(), MAX_FILES, MAX_NAME (+9 more)

### Community 144 - "Architecture"
Cohesion: 0.11
Nodes (18): Architecture, Clipboard, Configuration files, Crates, End of a worker, Messages, Modules of lotse-core (`core/src/`), Modules of lotse (`src/`) (+10 more)

### Community 145 - "RemoteView"
Cohesion: 0.14
Nodes (3): RemoteView, .NAME, SizeHandler

### Community 146 - "local.rs"
Cohesion: 0.23
Nodes (7): attributes(), bytes_of(), error(), LocalClient, MAX_ENTRIES, mode(), path_of()

### Community 147 - "telnet_and_serial_tabs_talk_to_socat"
Cohesion: 0.15
Nodes (5): command_line_connects_by_name(), Counterpart, LoadState, LOGGED, telnet_and_serial_tabs_talk_to_socat()

### Community 148 - "palette.rs"
Cohesion: 0.23
Nodes (7): brighter(), colors_of_the_look_and_of_programs(), dim(), Palette, parse(), rgb(), XTERM

### Community 149 - "files/mod.rs"
Cohesion: 0.18
Nodes (12): write(), write(), Access, .PRIVATE, create_new(), create_private_dir(), create_private_dirs(), is_private() (+4 more)

### Community 150 - "write"
Cohesion: 0.12
Nodes (18): is_replaceable(), backup_path(), is_backup_of(), Lock, Foreign, Includes, Names, NotText (+10 more)

### Community 151 - "windows.rs"
Cohesion: 0.26
Nodes (14): Access, access_is_the_read_only_flag(), access_of(), create_new(), create_private_dir(), create_private_dirs(), is_private(), is_replaceable() (+6 more)

### Community 152 - ".decode"
Cohesion: 0.34
Nodes (3): malformed_input_is_rejected(), random_input_never_panics(), Reader<'a>

### Community 153 - "Porting Lotse to macOS and Windows"
Cohesion: 0.11
Nodes (18): 10. Workspace and Debian packaging, 1. VTE with GTK4, 2. Terminal on Windows, 3. OpenSSH, 4. RDP transport, 5. Password stores, 6. FreeRDP 3, 7. GTK4/libadwaita on both systems (+10 more)

### Community 154 - ".github/workflows/ci.yml"
Cohesion: 0.11
Nodes (17): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, jobs, macos, name (+9 more)

### Community 155 - "with"
Cohesion: 0.15
Nodes (18): GSK_RENDERER, steps, steps, env, name, run, shell, uses (+10 more)

### Community 156 - "Turned"
Cohesion: 0.12
Nodes (4): Rail, tab(), Turned, .NAME

### Community 157 - "Plan"
Cohesion: 0.24
Nodes (9): a_plan_is_limited_in_steps_and_bytes(), local(), Pair, Plan, Step, Get, LocalFolder, Put (+1 more)

### Community 158 - "run"
Cohesion: 0.13
Nodes (15): Answer, Cancel, Overwrite, OverwriteAll, Skip, SkipAll, in_place_only_when_the_user_agrees(), Request (+7 more)

### Community 159 - "check-pool-test.py"
Cohesion: 0.21
Nodes (7): armor(), expect(), findings(), main(), probe(), root_probe(), make_deb()

### Community 160 - "none.rs"
Cohesion: 0.21
Nodes (10): Access, access_of(), create_new(), is_private(), is_replaceable(), no_follow(), open_without_blocking(), PRIVATE (+2 more)

### Community 161 - "ClipMode"
Cohesion: 0.14
Nodes (9): ClipMode, Both, FromServer, Off, Decode, .ALL, Auto, Cpu (+1 more)

### Community 162 - "README.md"
Cohesion: 0.14
Nodes (11): Bugs and contributing, Code map, Features, Install, License, Lotse, Later, Not planned (+3 more)

### Community 163 - "vendor-finish.py"
Cohesion: 0.24
Nodes (10): holder(), indent(), licence_files(), main(), metadata(), normal(), prune(), to_dep5() (+2 more)

### Community 164 - "ipc.rs"
Cohesion: 0.26
Nodes (10): Control, datagrams_and_end_of_stream(), descriptors_are_passed_close_on_exec(), limits(), MAX_FDS, pair(), receive(), Received (+2 more)

### Community 165 - "Form"
Cohesion: 0.28
Nodes (4): Form, Item, label(), the_shown_fields_close_up()

### Community 166 - "windows/ssh.rs"
Cohesion: 0.21
Nodes (8): a_configuration_in_a_folder_with_a_space_is_given_by_its_short_name(), config_path(), connections_are_never_shared(), OpenSsh, RESOLVE_TIME, settings(), short_name(), wait()

### Community 167 - "folds.rs"
Cohesion: 0.25
Nodes (13): COLLAPSED, file(), Folder, folders_are_written_and_read_again(), HEADER, MAX, MAX_NAME, parse() (+5 more)

### Community 168 - "fs"
Cohesion: 0.17
Nodes (9): expand(), host_patterns_know_no_sets(), matches(), wildcards(), Earlier, list_matches(), Place, Scope (+1 more)

### Community 169 - "Gateway"
Cohesion: 0.17
Nodes (9): Failure, Refused, Target, Unreachable, Gateway, login_failure(), what_ssh_said_tells_the_failure_apart(), a_failed_login_names_the_station() (+1 more)

### Community 170 - "server_load.rs"
Cohesion: 0.23
Nodes (14): COMMAND, FIRST, Load, load(), MAX_ANSWER, parse(), rate(), rates_are_short() (+6 more)

### Community 171 - "build-site.py"
Cohesion: 0.26
Nodes (11): convert(), walk(), copy_graph(), inside_repo(), main(), rewrite(), link(), picture() (+3 more)

### Community 172 - "dialogs.rs"
Cohesion: 0.20
Nodes (12): certificate(), fingerprints_are_grouped(), grouped(), limited(), Login, login(), split_user(), Trust (+4 more)

### Community 174 - "OpenSsh"
Cohesion: 0.17
Nodes (4): a_login_that_goes_into_the_background_ignores_the_hangup(), jump_hosts_become_a_proxy_that_outlives_the_terminal(), OpenSsh, settings()

### Community 175 - "Added"
Cohesion: 0.13
Nodes (15): [1.0.0] - 2026-12-02, Added, FTP and FTPS, Packaging and delivery, RDP, Security, SFTP, SSH (+7 more)

### Community 176 - "UINT"
Cohesion: 0.17
Nodes (6): clip_contents(), clip_data(), clip_offered(), clip_request(), clip_response(), on_layout()

### Community 177 - "KeyKind"
Cohesion: 0.15
Nodes (13): KeyError, Comment, Passphrase, Path, keygen_arguments(), keygen_lines_never_hold_a_passphrase(), KeyKind, .ALL (+5 more)

### Community 178 - "proto.rs"
Cohesion: 0.16
Nodes (12): decode(), long_text_is_cut_at_a_character(), main_messages(), MAX_MESSAGE, MAX_RECTS, MAX_SHORT, MAX_SIZE, MAX_TEXT (+4 more)

### Community 179 - "Resolved"
Cohesion: 0.17
Nodes (11): argv_with_control_socket(), printable(), connection_notice(), Endpoint, frame(), jumps_from_settings(), one_line(), Resolved (+3 more)

### Community 181 - "Toolbar"
Cohesion: 0.14
Nodes (3): TOOLBARS, outer_size(), Toolbar

### Community 183 - "session.rs"
Cohesion: 0.17
Nodes (11): a_handler_may_close_the_session(), BATCH, Buffers, Status, GRACE, Handler, Lease, MAX_DRAIN (+3 more)

### Community 184 - "recent.rs"
Cohesion: 0.30
Nodes (13): add(), file(), fresh(), HEADER, MAX, MAX_KEY, parse(), plausible() (+5 more)

### Community 185 - "Lotse UI design"
Cohesion: 0.14
Nodes (13): Click beside a dialog, Colors, Import and export, Layout, top to bottom, Lotse UI design, Principles, RDP tab, Session dialog ("Session settings" in MobaXterm; titled "New Session" or "Edit Session") (+5 more)

### Community 186 - "RDP"
Cohesion: 0.14
Nodes (14): Certificates, FTP and FTPS, Passwords, Profiles, RDP, RDP and the clipboard, RDP decoding, Session types (+6 more)

### Community 187 - "transfer_panel.rs"
Cohesion: 0.23
Nodes (6): Active, ActiveRow, Finished, Inner, State, Waiting

### Community 189 - "logins"
Cohesion: 0.19
Nodes (9): close(), Login, LOGINS, logins(), mark(), Purpose, Files, Tunnels (+1 more)

### Community 190 - "remote_ops.rs"
Cohesion: 0.31
Nodes (11): base(), changed(), count_below(), delete(), enters(), MAX_DEPTH, MAX_ENTRIES, new_file() (+3 more)

### Community 191 - "Note"
Cohesion: 0.16
Nodes (11): a_hidden_name_stays_within_255_bytes(), Finished, Note, Mode, OldNotRemoved, Owner, OwnerUnknown, part_name() (+3 more)

### Community 192 - "Target"
Cohesion: 0.26
Nodes (7): a_login_of_its_own_forwards_by_itself(), argv_without_control_socket(), command(), command_with_config(), files_log_in_by_themselves_with_the_command_of_the_tab(), jump_hosts_are_passed_in_order_when_they_are_stations(), Target

### Community 193 - "Releasing Lotse"
Cohesion: 0.15
Nodes (12): Build tools, Extending it, Later releases by hand, Releasing Lotse, Replacing the key, The first release, by hand on the Dev-VM, The secret APT_SIGNING_KEY, The signing key (+4 more)

### Community 194 - "The window"
Cohesion: 0.15
Nodes (13): Checking ports, First steps, Opening a session from the command line, Own colors of the terminals, Quick connect, Settings, Sidebar and session tree, Split view (+5 more)

### Community 195 - ".drop"
Cohesion: 0.29
Nodes (9): a_replaced_lock_file_is_locked_again(), alone(), ensure_lock(), is_dead(), locks_of_several_instances(), nobody_is_alone_on_a_replaced_lock_file(), only_sockets_without_a_listener_are_dead(), open_lock() (+1 more)

### Community 196 - ".take"
Cohesion: 0.39
Nodes (7): goes_on(), MAX_WRAP, maybe_missing(), missing(), position(), Recording, rows_text()

### Community 197 - "Ending"
Cohesion: 0.18
Nodes (4): Ending, Crashed, Exited, Received

### Community 198 - "core/src/news.rs"
Cohesion: 0.30
Nodes (11): due(), file(), HEADER, LAST, news_are_due_after_an_update_only(), numbers(), read(), the_last_version_is_written_and_read_again() (+3 more)

### Community 199 - "page.rs"
Cohesion: 0.30
Nodes (11): Data, data(), DATA_END, DATA_START, escape(), every_value_is_escaped_and_read_back(), item(), list() (+3 more)

### Community 200 - "pixels.rs"
Cohesion: 0.18
Nodes (8): layouts(), windows_layout(), byte_size(), MAX_BLOB, MAX_DIB, MAX_IMAGE, PIXEL, WORKER_ARG

### Community 201 - "keyring.c"
Cohesion: 0.26
Nodes (3): lotse_keyring_lookup(), lotse_keyring_store(), schema()

### Community 202 - "Decisions (nightly-m1)"
Cohesion: 0.17
Nodes (11): Decisions (m2-rdp), Decisions (nightly-m1), Environment, Run of 2026-12-01 (branch m4-complete, steps 12 to 20, without the user), Run of 2026-12-02 (branch m4-complete, steps 26 to 31, without the user), Step 1, Step 2, Step 3 (+3 more)

### Community 204 - ".spawn"
Cohesion: 0.24
Nodes (4): ending(), endings(), Worker, workers_are_watched_and_killed()

### Community 205 - "icon-sheet.py"
Cohesion: 0.29
Nodes (5): drawing(), handle(), main(), rgb(), text()

### Community 206 - "Lotse"
Cohesion: 0.18
Nodes (10): Abhaengigkeiten, Arbeitsregeln, Architektur (beschlossen, gilt fuer Linux), Bekannte Fallstricke, Bezeichner, Entwicklungsumgebung, Lotse, Meilensteine (+2 more)

### Community 207 - "Directory"
Cohesion: 0.22
Nodes (3): decode(), Directory, plain_absolute_paths_are_accepted()

### Community 208 - "Session"
Cohesion: 0.29
Nodes (4): Release preparation of 1.4.0 (2026-12-04), SSH without the Include line (2026-12-09), Threads and runtimes, Session

### Community 209 - "Packaging and delivery"
Cohesion: 0.18
Nodes (11): APT repository, arm64, Building against system crates in forky/sid, CI, Documentation site, Library dependencies, Open questions for the maintainer, Package for trixie (vendored crates) (+3 more)

### Community 210 - "Guides"
Cohesion: 0.18
Nodes (11): A database over a local tunnel, A server behind jump hosts, A SOCKS proxy for the browser, Editing a file of the server, Editing a host of ~/.ssh/config, Guides, Moving from MobaXterm, Passing sessions on (+3 more)

### Community 211 - "windows"
Cohesion: 0.18
Nodes (11): run, CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER, RUSTUP_TOOLCHAIN, windows, shell, continue-on-error, defaults, env (+3 more)

### Community 212 - "keys.rs"
Cohesion: 0.33
Nodes (6): character(), characters_with_ctrl_and_alt(), encode(), keys_send_what_xterm_sends(), modifiers(), sent()

### Community 213 - "Shown"
Cohesion: 0.25
Nodes (4): present(), receive(), show_next(), Shown

### Community 214 - "ui-test.sh"
Cohesion: 0.40
Nodes (10): cleanup(), listening(), remove(), ui-test.sh script, start_chain(), start_password(), start_server(), start_sshd() (+2 more)

### Community 215 - "respond"
Cohesion: 0.33
Nodes (8): a_helper_speaks_with_lotse_over_a_named_pipe(), alive(), answer(), Ask, read_request(), respond(), send_reply(), serve()

### Community 216 - "Start"
Cohesion: 0.22
Nodes (6): Answer, Cancelled, Given, Late, first_answer(), Start

### Community 217 - "Design round (branch m5-design, from m4-complete)"
Cohesion: 0.18
Nodes (11): Design round (branch m5-design, from m4-complete), End of the round: UI tests and pictures, Offene Fragen, Step 32: the sidebar follows the tab, Step 33: two columns for SFTP and FTP tabs, Step 34: the session dialog, Step 35: symbols, Step 36: start page and polish (+3 more)

### Community 218 - "Layout round (branch m6-layout, from m5-design)"
Cohesion: 0.18
Nodes (11): End of the round, Layout round (branch m6-layout, from m5-design), Offene Fragen, Step 38: toolbar, Step 39: rail of vertical tabs, Step 40a: uploads replace through a temporary file, Step 40b: file browser of the sidebar, Step 40c: changes on the server (+3 more)

### Community 221 - "11. Planned crate structure"
Cohesion: 0.22
Nodes (8): channel_event(), 11.1 What exists, 11.2 What stays shared, 11.3 What `platform/macos` and `platform/windows` have to provide, 11.4 The open question for Windows: ssh without ControlMaster, 11.5 More crates?, 11.6 Known gaps in the code, 11. Planned crate structure

### Community 222 - "button"
Cohesion: 0.22
Nodes (5): button(), button_in(), info(), intro(), topic_in()

### Community 224 - "TargetError"
Cohesion: 0.22
Nodes (6): plain(), target(), TargetError, Empty, Invalid, valid_targets()

### Community 225 - "github-release.py"
Cohesion: 0.31
Nodes (3): call(), main(), Stop

### Community 226 - "clipboard_requests_go_out_one_at_a_time"
Cohesion: 0.31
Nodes (4): clipboard_requests_go_out_one_at_a_time(), Kind, Image, Text

### Community 227 - "Milestone 1"
Cohesion: 0.22
Nodes (8): Checked by hand, outside the test suite, Done, Milestone 1, Not tested, Please check, Requirements, Side notes from the run, Why step 2 took six hours

### Community 228 - "Fault"
Cohesion: 0.25
Nodes (7): Broken, Fault, HostKey, Onward, Refused, Unknown, Unreachable

### Community 229 - "core/src/ports.rs"
Cohesion: 0.36
Nodes (5): name_of(), text_of(), usual(), USUAL, usual_ports_are_in_order_and_named()

### Community 230 - "Button"
Cohesion: 0.25
Nodes (6): Button, Back, Forward, Left, Middle, Right

### Community 231 - "bind_row"
Cohesion: 0.29
Nodes (5): bind_row(), now(), row_texts(), rows_show_sizes_of_files_and_dates_by_their_age(), setup_row()

### Community 232 - "Troubleshooting"
Cohesion: 0.25
Nodes (8): A tunnel does not start, An SSH tab ends at once, RDP, Reporting a problem, The documentation does not open, The file browser stays empty, The settings or a session file are not read, Troubleshooting

### Community 233 - "serve_on"
Cohesion: 0.39
Nodes (7): bind(), Listener, pipe_server(), remove_left(), serve_on(), serving(), files_askpass()

### Community 234 - "end"
Cohesion: 0.32
Nodes (5): end(), ending_waits_until_the_socket_is_gone(), helpers_that_hang_are_ended(), start(), wait_all()

### Community 235 - "address"
Cohesion: 0.39
Nodes (7): address(), addresses_go_to_the_installed_pages_or_the_website(), installed_pages_open_at_their_heading(), launch(), launch_page(), not_opened(), open()

### Community 236 - "entry_icon"
Cohesion: 0.50
Nodes (6): file_type(), files_fall_back_to_own_colored_symbols(), folder(), plain_file(), themed_or_own(), entry_icon()

### Community 238 - "Installation"
Cohesion: 0.29
Nodes (7): A single package from GitHub, Build from source, From the APT repository, Installation, Removing it, What is supported, Windows (preview)

### Community 239 - "MultiExec"
Cohesion: 0.29
Nodes (7): All at once, Limits, MultiExec, Only here, for a while, Pasting, Turning it off, Turning it on

### Community 240 - "Security"
Cohesion: 0.29
Nodes (7): Connections, Passwords and keys, Reporting a weakness, Security, Servers you have not seen before, The documentation, Your files

### Community 241 - "SSH sessions"
Cohesion: 0.29
Nodes (7): Changing between SSH and RDP, Editing hosts of ~/.ssh/config, Shared connections, SSH sessions, The "New session" dialog, The one change to ~/.ssh/config, Where sessions come from

### Community 242 - "Tunnels"
Cohesion: 0.29
Nodes (7): A new tunnel, Desktops behind an SSH gateway, How tunnels run, Jump hosts, The three kinds, Tunnels, Tunnels and jump hosts

### Community 243 - "linux"
Cohesion: 0.29
Nodes (7): image, options, linux, container, name, runs-on, timeout-minutes

### Community 244 - ".spawn"
Cohesion: 0.33
Nodes (4): a_child_runs_until_it_has_ended(), end_group(), reap(), runs()

### Community 245 - "Format"
Cohesion: 0.29
Nodes (5): Format, .ALL, Html, Lotse, MobaXterm

### Community 246 - "viewers.rs"
Cohesion: 0.47
Nodes (3): open_as_text(), show_in_folder(), system_program()

### Community 247 - "State"
Cohesion: 0.33
Nodes (6): State, Command, Option, Sub, SubCommand, Text

### Community 248 - "Lotse and MobaXterm"
Cohesion: 0.33
Nodes (6): Files, Graphics and system, Lotse and MobaXterm, Network tools, Sessions and connections, Terminal

### Community 249 - "Contributing"
Cohesion: 0.33
Nodes (6): Building and testing, Contributing, License, Reporting a bug, Rules for changes, Translations

### Community 250 - "The file browser"
Cohesion: 0.33
Nodes (6): Follow the terminal folder, Limits of the SFTP browser, Opening a file, The file browser, The files of an RDP tab, Upload and download

### Community 251 - "release.sh"
Cohesion: 0.60
Nodes (5): die(), frame(), list_files(), release.sh script, usage()

### Community 252 - "drawn_in_colors"
Cohesion: 0.40
Nodes (4): drawn_in_colors(), in_colors(), one_color_is_told_from_several(), several_colors()

### Community 253 - "open_settings"
Cohesion: 0.60
Nodes (3): not_opened(), open_file(), open_settings()

### Community 254 - "[1.4.0] - 2026-12-04"
Cohesion: 0.50
Nodes (4): [1.4.0] - 2026-12-04, Added, Changed, Fixed

### Community 255 - "[1.5.0] - 2026-12-08"
Cohesion: 0.50
Nodes (4): [1.5.0] - 2026-12-08, Added, Changed, Fixed

### Community 256 - "[1.6.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.6.0] - 2026-12-10, Added, Fixed, Security

### Community 257 - "[1.7.0] - 2026-12-10"
Cohesion: 0.50
Nodes (4): [1.7.0] - 2026-12-10, Added, Changed, Fixed

### Community 258 - "[1.8.0] - 2026-12-14"
Cohesion: 0.50
Nodes (4): [1.8.0] - 2026-12-14, Added, Changed, Fixed

### Community 261 - "apt-repo.sh"
Cohesion: 0.83
Nodes (3): die(), apt-repo.sh script, usage()

### Community 262 - "rdp-server.sh"
Cohesion: 0.50
Nodes (3): HOME, rdp-server.sh script, XDG_RUNTIME_DIR

### Community 265 - "Fault"
Cohesion: 0.50
Nodes (4): Fault, Protocol, Resources, Stuck

### Community 266 - "Policy"
Cohesion: 0.50
Nodes (4): Policy, Always, Ask, Never

### Community 267 - "[1.2.1] - 2026-12-03"
Cohesion: 0.67
Nodes (3): [1.2.1] - 2026-12-03, Changed, Fixed

### Community 268 - "Lotse"
Cohesion: 0.67
Nodes (3): Lotse, What it does, Where to go from here

### Community 269 - "Known limits"
Cohesion: 0.67
Nodes (3): How far it is tested, Known limits, Limits

### Community 276 - "Checklist for you: GNOME and KDE Plasma"
Cohesion: 0.67
Nodes (3): Checklist for you: GNOME and KDE Plasma, GNOME, KDE Plasma

## Knowledge Gaps
- **341 isolated node(s):** `lotse`, `lotse-core`, `Secret`, `HostKey`, `Confirm` (+336 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 2230 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **41 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `gettext()` connect `gettext` to `MainWindow`, `manage.rs`, `sidebar.rs`, `super`, `windows/line.rs`, `RdpTab`, `window.rs`, `NewSessionDialog`, `SftpBrowser`, `store.rs`, `tunnels.rs`, `.join`, `ImportDialog`, `gettext`, `sessions.rs`, `src/helpers.rs`, `Split`, `import.rs`, `TabStrip`, `forwards.rs`, `TunnelEditor`, `paths`, `FilesView`, `plain.rs`, `sftp_browser.rs`, `theme.rs`, `settings.rs`, `exchange.rs`, `src/ftp.rs`, `TunnelList`, `ssh_file.rs`, `Error`, `ssh_config_edit.rs`, `new_session.rs`, `windows/terminal.rs`, `FtpTab`, `ssh_config.rs`, `transfers.rs`, `output.rs`, `tree_actions.rs`, `document.rs`, `Inner`, `ExportDialog`, `client.rs`, `help.rs`, `carriers.rs`, `Home`, `NewSession`, `TerminalView`, `linux/ssh.rs`, `chain.rs`, `kind.rs`, `StationList`, `linux/line.rs`, `src/askpass.rs`, `.done`, `Link`, `PortsDialog`, `Preferences`, `File`, `toolbar.rs`, `widgets.rs`, `preferences.rs`, `Run`, `Control`, `core/src/askpass.rs`, `.build`, `tab.rs`, `Suggestions`, `gateway.rs`, `linux/terminal.rs`, `Event`, `src/ssh.rs`, `themes.rs`, `local.rs`, `Turned`, `windows/ssh.rs`, `server_load.rs`, `dialogs.rs`, `Chooser`, `Band`, `transfer_panel.rs`, `.send`, `remote_ops.rs`, `Note`, `.take`, `page.rs`, `Shown`, `Start`, `button`, `.ask_convert`, `bind_row`, `address`, `open_settings`?**
  _High betweenness centrality (0.241) - this node is a cross-community bridge._
- **Are the 284 inferred relationships involving `gettext()` (e.g. with `present()` and `connect()`) actually correct?**
  _`gettext()` has 284 INFERRED edges - model-reasoned connections that need verification._
- **What connects `lotse`, `lotse-core`, `Secret` to the rest of the system?**
  _341 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `MainWindow` be split into smaller, more focused modules?**
  _Cohesion score 0.039735099337748346 - nodes in this community are weakly interconnected._
- **Why does `NewSessionDialog` connect `NewSessionDialog` to `MainWindow`, `StationList`, `tree_actions.rs`, `Form`, `Suggestions`, `window.rs`, `TunnelList`, `.join`, `new_session.rs`, `forwards.rs`, `NewSession`, `SessionList`, `.build`, `.ask_convert`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Should `manage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07411504424778761 - nodes in this community are weakly interconnected._
- **Why does `RdpTab` connect `RdpTab` to `MainWindow`, `tab.rs`, `Secret`, `clipboard.rs`, `window.rs`, `.join`, `RemoteView`, `run_with_ssh`, `.take`, `.send`, `Question`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._
// SPDX-License-Identifier: GPL-3.0-or-later
//! Terminals with VTE.

use std::cell::{Cell, RefCell};
use std::ffi::c_long;
use std::rc::Rc;

use adw::prelude::*;
use gtk::{gdk, glib, pango};
use lotse_core::platform::Paths;
use vte4::prelude::*;

use crate::i18n::gettext;
use crate::platform::system::paths::SystemPaths;
use crate::platform::system::process::prepare_terminal;
use crate::terminal::{Command, Directory, Look, Source, Terminal, TitleChanged, Typed};

/// PCRE2_CASELESS and PCRE2_MULTILINE, as VTE wants them for a search.
const SEARCH_FLAGS: u32 = 0x8 | 0x400;

struct VteTerminal {
    widget: glib::WeakRef<vte4::Terminal>,
    /// What is searched for at the moment.
    pattern: RefCell<String>,
    /// While output is recorded.
    recording: RefCell<Option<Recording>>,
    /// The program itself is sending or pasting: none of it was typed.
    quiet: Rc<Cell<bool>>,
    /// The row of the cursor when the last process was started.
    started: Cell<c_long>,
    /// The process that was started, until it has ended.
    child: Rc<Cell<Option<i32>>>,
    /// `end_process` was called: a process whose start is reported later is
    /// ended then.
    ending: Rc<Cell<bool>>,
}

/// Where the recording of the output stands. The terminal counts the rows of
/// its normal screen onwards for as long as it lives, whatever is cleared. The
/// screen of full-screen programs has rows with numbers of its own, and
/// nothing says which of the two is shown. Only complete lines of the normal
/// screen are handed out; what tells the screens apart is described at `take`.
struct Recording {
    /// The first row that was not handed out yet.
    next: c_long,
    /// Whether `next` is known to be a row of the normal screen.
    sure: bool,
    /// A row at or above `next` that was not empty, and how its text began:
    /// while it still begins so, the same screen is shown.
    anchor: Option<(c_long, String)>,
    /// The anchor that the recording began with, until it is known whether
    /// it began on the normal screen.
    origin: Option<(c_long, String)>,
    /// Nothing was handed out the last time, because the screen was unknown.
    waited: bool,
    columns: c_long,
}

/// How many rows a wrapped line is followed back at most.
const MAX_WRAP: c_long = 500;

/// The text of the rows, as the terminal gives it: a row that goes on in the
/// next one has no line feed.
fn rows_text(terminal: &vte4::Terminal, from: c_long, to: c_long) -> String {
    let columns = terminal.column_count();
    let (text, _) = terminal.text_range_format(vte4::Format::Text, from, 0, to, columns);
    text.map(Into::into).unwrap_or_default()
}

/// Whether the line of this row goes on in the next row, because it is longer
/// than the terminal is wide.
fn goes_on(terminal: &vte4::Terminal, row: c_long) -> bool {
    let alone = rows_text(terminal, row, row);
    let ended = format!("{}\n", alone.trim_end_matches('\n'));
    !rows_text(terminal, row, row + 1).starts_with(&ended)
}

/// Cursor row, rows on the screen, and rows that the terminal keeps in all.
fn position(terminal: &vte4::Terminal) -> (c_long, c_long, c_long) {
    let adjustment = terminal.vadjustment();
    let kept = adjustment.map_or(0.0, |a| a.upper() - a.lower());
    let (_, row) = terminal.cursor_position();
    (row, terminal.row_count(), kept as c_long)
}

fn missing() -> String {
    format!("{}\n", gettext("[Lotse: output is missing here]"))
}

/// Where rows are passed over that may or may not have held output.
fn maybe_missing() -> String {
    format!("{}\n", gettext("[Lotse: output may be missing here]"))
}

impl Recording {
    fn start(terminal: &vte4::Terminal) -> Self {
        let (row, screen, kept) = position(terminal);
        // What stands in the line of the cursor stays its beginning while
        // the line is written on.
        let here =
            Some((row, rows_text(terminal, row, row))).filter(|(_, text)| !text.trim().is_empty());
        let anchor = Self::anchor_above(terminal, row, screen).or(here);
        Self {
            next: row,
            // A screen with history is not the one of a full-screen program.
            sure: kept > screen,
            anchor: anchor.clone(),
            origin: anchor,
            waited: false,
            columns: terminal.column_count(),
        }
    }

    fn anchor_above(
        terminal: &vte4::Terminal,
        next: c_long,
        screen: c_long,
    ) -> Option<(c_long, String)> {
        let rows = ((next - screen).max(0)..next).rev();
        let mut rows = rows.map(|row| (row, rows_text(terminal, row, row)));
        rows.find(|(_, text)| !text.trim().is_empty())
    }

    /// The lines that were completed since the last call; with `all` also
    /// the line of the cursor.
    ///
    /// A screen with history is the normal one. Without history it is taken
    /// for the normal one only while the row of the anchor reads as it did;
    /// else nothing is handed out, and nothing is guessed: it may be the screen
    /// of a full-screen program, or the normal one after "clear". The rows of
    /// the normal screen keep their numbers, so the lines are handed out later,
    /// when the anchor is back or there is history again.
    fn take(&mut self, terminal: &vte4::Terminal, all: bool) -> String {
        let (row, screen, kept) = position(terminal);
        let columns = terminal.column_count();
        let bare = kept <= screen;
        let mut out = String::new();
        if columns != self.columns {
            // Another width has put the lines into other rows: what was
            // handed out cannot be found again. On from here, rather than
            // lines twice.
            self.columns = columns;
            self.next = row;
            self.sure = !bare;
            self.anchor = Self::anchor_above(terminal, row, screen);
            self.origin.clone_from(&self.anchor);
            if !all {
                return out;
            }
        }
        let reads = |anchor: &Option<(c_long, String)>| {
            anchor.as_ref().is_some_and(|(at, text)| {
                rows_text(terminal, *at, *at).starts_with(text.trim_end_matches('\n'))
            })
        };
        let same = reads(&self.anchor);
        if bare && !same {
            self.waited = true;
            if all {
                out.push_str(&self.unknown_rest(terminal, row, screen));
            }
            return out;
        }
        // The wait ends with history, and the anchor is gone, not rewritten:
        // the screen was cleared. What was written and cleared again while
        // nothing was handed out is gone with it.
        let cleared = std::mem::take(&mut self.waited)
            && !same
            && self
                .anchor
                .as_ref()
                .is_some_and(|(at, _)| rows_text(terminal, *at, *at).trim().is_empty());
        if !bare && !self.sure {
            // This is the normal screen. If neither the line that the
            // recording began with nor the anchor is on it, the recording may
            // have begun on the other screen, and its rows mean nothing here.
            // Then only what the screen shows now is taken.
            if !same && !reads(&self.origin) {
                out.push_str(&maybe_missing());
                self.next = row + 1 - screen;
            }
            self.sure = true;
            self.origin = None;
        }
        if cleared && out.is_empty() {
            out.push_str(&maybe_missing());
        }
        // Rows that left the history before they were asked for. The
        // terminal says how many rows it keeps, not where they start; the
        // cursor is in one of the last of them.
        let first = row + 1 - kept;
        if self.next < first {
            // One note for one gap.
            if out.is_empty() {
                out.push_str(&missing());
            }
            self.next = first;
        }
        // Not in the middle of a line that goes on in the row of the cursor.
        let mut end = row;
        let lowest = self.next.max(row - MAX_WRAP);
        while end > lowest && goes_on(terminal, end - 1) {
            end -= 1;
        }
        if end > self.next {
            let text = rows_text(terminal, self.next, end - 1);
            out.push_str(&text);
            if !text.ends_with('\n') {
                out.push('\n');
            }
            self.next = end;
        }
        if all && self.next <= row {
            // The line that is being written, unless it is empty.
            let last = rows_text(terminal, self.next, row);
            if !last.trim().is_empty() {
                out.push_str(last.trim_end_matches('\n'));
                out.push('\n');
            }
        }
        if let Some(anchor) = Self::anchor_above(terminal, self.next, screen) {
            self.anchor = Some(anchor);
        }
        out
    }

    /// The end of a recording while it is not known which screen is shown:
    /// what stands between the last line handed out and the cursor, if the
    /// cursor is behind it. That is right after "clear"; it is the screen of
    /// a full-screen program if one is running.
    fn unknown_rest(&self, terminal: &vte4::Terminal, row: c_long, screen: c_long) -> String {
        if row < self.next {
            return missing();
        }
        let from = self.next.max(row + 1 - screen);
        // Rows that are passed over may have held output.
        let mut out = if from > self.next {
            maybe_missing()
        } else {
            String::new()
        };
        let text = rows_text(terminal, from, row);
        let text = text.trim_matches('\n');
        if !text.trim().is_empty() {
            out.push_str(text);
            out.push('\n');
        }
        out
    }
}

/// Creates a terminal with this look. The widget is what a tab shows.
pub fn create_terminal(look: &Look) -> (gtk::Widget, Rc<dyn Terminal>) {
    let terminal = vte4::Terminal::new();
    terminal.set_scrollback_lines(10_000);
    terminal.set_hexpand(true);
    terminal.set_vexpand(true);
    terminal.search_set_wrap_around(true);
    let scroller = gtk::ScrolledWindow::builder().child(&terminal).build();
    let child: Rc<Cell<Option<i32>>> = Rc::default();
    let ended = child.clone();
    terminal.connect_child_exited(move |_, _| ended.set(None));
    let this = Rc::new(VteTerminal {
        widget: terminal.downgrade(),
        pattern: RefCell::default(),
        recording: RefCell::default(),
        quiet: Rc::default(),
        started: Cell::default(),
        child,
        ending: Rc::default(),
    });
    this.set_look(look);
    (scroller.upcast(), this)
}

/// A text as a pattern that means exactly this text.
fn literal(text: &str) -> String {
    let mut pattern = String::new();
    for c in text.chars() {
        if !c.is_alphanumeric() && c.is_ascii() {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern
}

/// The user's shell (`$SHELL`), started as a non-login shell.
pub fn local_shell(title: String) -> Command {
    let shell = std::env::var("SHELL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/bin/sh".to_owned());
    Command {
        env: Vec::new(),
        argv: vec![shell],
        title,
    }
}

impl VteTerminal {
    fn with<T>(&self, f: impl FnOnce(&vte4::Terminal) -> T) -> Option<T> {
        self.widget.upgrade().map(|terminal| f(&terminal))
    }
}

/// Waits for a process whose terminal went away before it was told about the
/// start. VTE only waits for the others; nobody else would, and the process would
/// stay as a zombie.
fn reap(pid: glib::Pid) {
    if pid.0 > 0 {
        glib::child_watch_add_local(pid, |_, _| ());
    }
}

/// Ends a process that this terminal started, with its group, while that
/// process itself runs. VTE starts it as the leader of a session and group
/// of its own. Once it has ended, the rest of its group is left alone: the
/// proxies of a connection that ssh put into the background stay in it.
fn end_group(pid: i32) {
    if pid > 1 && runs(pid) {
        // SAFETY: kill(2) on the group of a child of this program.
        unsafe {
            libc::kill(-pid, libc::SIGTERM);
        }
    }
}

/// Whether a child of this program runs: it has not ended, and was not
/// waited for (then its number may be another process's). Only looks; the
/// one who waits for it (VTE) still does.
fn runs(pid: i32) -> bool {
    let Ok(id) = libc::id_t::try_from(pid) else {
        return false;
    };
    // SAFETY: a zeroed siginfo_t is valid; waitid(2) with WNOWAIT and
    // WNOHANG neither waits nor reaps.
    unsafe {
        let mut info: libc::siginfo_t = std::mem::zeroed();
        let flags = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
        libc::waitid(libc::P_PID, id, &mut info, flags) == 0 && info.si_pid() == 0
    }
}

fn directory(terminal: &vte4::Terminal) -> Option<Directory> {
    Directory::parse_claim(&terminal.current_directory_uri()?)
}

/// The exit code in the status that VTE reports, as waitpid gives it; none
/// for a process ended by a signal.
fn exit_code(status: i32) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    std::process::ExitStatus::from_raw(status).code()
}

impl Terminal for VteTerminal {
    fn spawn(&self, command: &Command, on_result: Box<dyn FnOnce(Result<(), String>)>) {
        let argv: Vec<&str> = command.argv.iter().map(String::as_str).collect();
        // Added to the environment of Lotse, not in its place.
        let env: Vec<String> = command
            .env
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        let env: Vec<&str> = env.iter().map(String::as_str).collect();
        let weak = self.widget.clone();
        let (child, ending) = (self.child.clone(), self.ending.clone());
        ending.set(false);
        if let Some((_, row)) = self.with(|terminal| terminal.cursor_position()) {
            self.started.set(row);
        }
        self.with(|terminal| {
            terminal.spawn_async(
                vte4::PtyFlags::DEFAULT,
                SystemPaths.home().to_str(),
                &argv,
                &env,
                glib::SpawnFlags::SEARCH_PATH,
                prepare_terminal,
                -1,
                gtk::gio::Cancellable::NONE,
                move |result| {
                    if let Ok(pid) = result {
                        if ending.get() {
                            end_group(pid.0);
                        }
                        if weak.upgrade().is_none() {
                            reap(pid);
                        } else if !ending.get() {
                            child.set(Some(pid.0));
                        }
                    }
                    on_result(result.map(|_| ()).map_err(|err| err.to_string()));
                },
            );
        });
    }

    fn feed(&self, bytes: &[u8]) {
        self.with(|terminal| terminal.feed(bytes));
    }

    fn size(&self) -> Option<(u32, u32)> {
        self.with(|terminal| {
            let columns = u32::try_from(terminal.column_count()).ok()?;
            Some((columns, u32::try_from(terminal.row_count()).ok()?))
        })?
    }

    fn title(&self) -> Option<String> {
        self.with(|terminal| terminal.window_title().map(Into::into))?
    }

    fn directory(&self) -> Option<Directory> {
        self.with(directory)?
    }

    fn copy(&self) {
        self.with(|terminal| terminal.copy_clipboard_format(vte4::Format::Text));
    }

    fn send(&self, bytes: &[u8]) {
        self.quiet.set(true);
        self.with(|terminal| terminal.feed_child(bytes));
        self.quiet.set(false);
    }

    fn connect_typed(&self, f: Typed) {
        self.with(|terminal| {
            // VTE reports everything that goes to the process in one signal:
            // keys, pastes, what `send` sends and its own answers to queries
            // of programs. Typed is what arrives while a key press is handled.
            // Text of an input method (dead keys, compose) can arrive later:
            // it is plain text for the terminal that has the keyboard, which
            // none of the terminal's own answers is: they are or begin with
            // control characters.
            let typing = Rc::new(Cell::new(false));
            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            let pressed = typing.clone();
            keys.connect_key_pressed(move |_, _, _, _| {
                if !pressed.replace(true) {
                    // Over before anything else is handled.
                    let pressed = pressed.clone();
                    glib::idle_add_local_full(glib::Priority::HIGH, move || {
                        pressed.set(false);
                        glib::ControlFlow::Break
                    });
                }
                glib::Propagation::Proceed
            });
            terminal.add_controller(keys);
            let quiet = self.quiet.clone();
            terminal.connect_commit(move |terminal, text, _| {
                let composed = !quiet.get()
                    && terminal.has_focus()
                    && !text.is_empty()
                    && !text.contains(char::is_control);
                if typing.get() || composed {
                    f(text.as_bytes());
                }
            });
        });
    }

    fn paste_text(&self, text: &str) {
        self.quiet.set(true);
        self.with(|terminal| terminal.paste_text(text));
        self.quiet.set(false);
    }

    fn connect_paste_wanted(&self, f: Box<dyn Fn(Source)>) {
        let f: Rc<dyn Fn(Source)> = f.into();
        self.with(|terminal| {
            // Before the terminal sees them: it would paste by itself.
            let click = gtk::GestureClick::builder()
                .button(gdk::BUTTON_MIDDLE)
                .propagation_phase(gtk::PropagationPhase::Capture)
                .build();
            let wanted = f.clone();
            click.connect_pressed(move |click, _, _, _| {
                click.set_state(gtk::EventSequenceState::Claimed);
                wanted(Source::Primary);
            });
            terminal.add_controller(click);
            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            keys.connect_key_pressed(move |_, key, _, state| {
                let insert = matches!(key, gdk::Key::Insert | gdk::Key::KP_Insert);
                if !insert || !state.contains(gdk::ModifierType::SHIFT_MASK) {
                    return glib::Propagation::Proceed;
                }
                f(if state.contains(gdk::ModifierType::CONTROL_MASK) {
                    Source::Clipboard
                } else {
                    Source::Primary
                });
                glib::Propagation::Stop
            });
            terminal.add_controller(keys);
        });
    }

    fn find(&self, text: &str, backward: bool) -> bool {
        self.with(|terminal| {
            if *self.pattern.borrow() != text {
                let regex = (!text.is_empty())
                    .then(|| vte4::Regex::for_search(&literal(text), SEARCH_FLAGS).ok())
                    .flatten();
                terminal.search_set_regex(regex.as_ref(), 0);
                text.clone_into(&mut self.pattern.borrow_mut());
            }
            if text.is_empty() {
                terminal.unselect_all();
                return false;
            }
            if backward {
                terminal.search_find_previous()
            } else {
                terminal.search_find_next()
            }
        })
        .unwrap_or(false)
    }

    fn set_look(&self, look: &Look) {
        self.with(|terminal| {
            terminal.set_font(Some(&pango::FontDescription::from_string(&look.font)));
            let color = |text: &String| gdk::RGBA::parse(text.as_str()).ok();
            let palette: Vec<gdk::RGBA> = look.palette.iter().filter_map(color).collect();
            // VTE takes 16 colors or none.
            let palette: Vec<&gdk::RGBA> = if palette.len() == 16 {
                palette.iter().collect()
            } else {
                Vec::new()
            };
            let (foreground, background) = (color(&look.foreground), color(&look.background));
            terminal.set_colors(foreground.as_ref(), background.as_ref(), &palette);
        });
    }

    fn connect_activity(&self, f: Box<dyn Fn()>) {
        self.with(|terminal| terminal.connect_contents_changed(move |_| f()));
    }

    fn start_output(&self) {
        let recording = self.with(Recording::start);
        *self.recording.borrow_mut() = recording;
    }

    fn take_output(&self, all: bool) -> Option<String> {
        let mut recording = self.recording.borrow_mut();
        let out = self.with(|terminal| recording.as_mut().map(|r| r.take(terminal, all)));
        if all || out.is_none() {
            *recording = None;
        }
        out.flatten()
    }

    fn since_start(&self, rows: usize) -> String {
        self.with(|terminal| {
            let (_, row) = terminal.cursor_position();
            let rows = c_long::try_from(rows).unwrap_or(c_long::MAX);
            let from = self.started.get().max(row.saturating_sub(rows)).max(0);
            rows_text(terminal, from, row)
        })
        .unwrap_or_default()
    }

    fn grab_focus(&self) {
        self.with(|terminal| terminal.grab_focus());
    }

    fn connect_title_changed(&self, f: TitleChanged) {
        self.with(|terminal| {
            terminal.connect_window_title_changed(move |t| f(t.window_title().as_deref()))
        });
    }

    fn connect_directory_changed(&self, f: Box<dyn Fn(Option<Directory>)>) {
        self.with(|terminal| {
            terminal.connect_current_directory_uri_changed(move |t| f(directory(t)))
        });
    }

    fn connect_ended(&self, f: Box<dyn Fn(Option<i32>)>) {
        self.with(|terminal| terminal.connect_child_exited(move |_, status| f(exit_code(status))));
    }

    fn end_process(&self) {
        self.ending.set(true);
        if let Some(pid) = self.child.take() {
            end_group(pid);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;

    #[test]
    fn a_child_runs_until_it_has_ended() {
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("sleep");
        let pid = i32::try_from(child.id()).expect("pid");
        assert!(runs(pid));
        // Ended, not yet waited for: no longer running, and still there.
        // SAFETY: kill(2) on a child of this test.
        unsafe {
            libc::kill(pid, libc::SIGKILL);
        }
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while runs(pid) {
            assert!(std::time::Instant::now() < end, "still runs");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        // Only looked at: the one who waits still gets it.
        assert!(child.wait().is_ok());
        assert!(!runs(pid));
    }

    fn wait_until(what: &str, done: impl Fn() -> bool) {
        let context = glib::MainContext::default();
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !done() {
            assert!(std::time::Instant::now() < end, "timeout: {what}");
            context.iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// Run with: scripts/ui-test.sh
    #[test]
    #[ignore = "needs a display"]
    fn terminal_interface() {
        // VTE asks for it; otherwise GApplication sets it.
        glib::set_prgname(Some("lotse"));
        adw::init().expect("display");
        let look = crate::theme::terminal_look(&Default::default(), "Monospace 11");
        let (widget, terminal) = create_terminal(&look);
        let window = gtk::Window::builder()
            .child(&widget)
            .default_width(900)
            .default_height(500)
            .build();
        window.present();

        // Size: what the process sees as well.
        wait_until("size", || terminal.size().is_some_and(|s| s.0 > 80));
        let size = terminal.size().expect("size");
        let home = std::path::PathBuf::from(std::env::var_os("HOME").expect("HOME"));
        let out = home.join("out");
        let script = "stty size > out.new; pwd >> out.new; mv out.new out; read -r line; echo \"$line\" > line; exit 3";
        let command = Command {
            env: Vec::new(),
            argv: ["sh", "-c", script].map(str::to_owned).to_vec(),
            title: String::new(),
        };
        let result = Rc::new(RefCell::new(None));
        let ended = Rc::new(Cell::new(0));
        let (r, e) = (result.clone(), ended.clone());
        terminal.connect_ended(Box::new(move |_| e.set(e.get() + 1)));
        terminal.spawn(
            &command,
            Box::new(move |outcome| *r.borrow_mut() = Some(outcome)),
        );
        wait_until("start", || result.borrow().is_some() && out.exists());
        assert_eq!(*result.borrow(), Some(Ok(())));
        let text = std::fs::read_to_string(&out).expect("output");
        assert_eq!(text, format!("{} {}\n{}\n", size.1, size.0, home.display()));

        // Title and directory.
        assert_eq!((terminal.title(), terminal.directory()), (None, None));
        let titles = Rc::new(RefCell::new(Vec::new()));
        let directories = Rc::new(RefCell::new(Vec::new()));
        let (t, d) = (titles.clone(), directories.clone());
        terminal.connect_title_changed(Box::new(move |title| {
            t.borrow_mut().push(title.map(str::to_owned));
        }));
        terminal.connect_directory_changed(Box::new(move |dir| d.borrow_mut().push(dir)));
        terminal.feed(b"\x1b]2;a title\x07\x1b]7;file://web1/srv/a%20b\x07");
        wait_until("OSC", || {
            !titles.borrow().is_empty() && !directories.borrow().is_empty()
        });
        let directory = Some(Directory {
            host: Some("web1".into()),
            path: "/srv/a b".into(),
        });
        assert_eq!(*titles.borrow(), [Some("a title".to_owned())]);
        assert_eq!(*directories.borrow(), std::slice::from_ref(&directory));
        assert_eq!(terminal.title().as_deref(), Some("a title"));
        assert_eq!(terminal.directory(), directory);

        // Copying takes the selection, pasting goes to the process.
        let vte = terminal_of(&widget);
        terminal.feed(b"\x1b[2J\x1b[Hcopied text");
        wait_until("text", || {
            vte.text_format(vte4::Format::Text)
                .is_some_and(|t| t.contains("copied text"))
        });
        let clipboard = widget.clipboard();
        vte.select_all();
        terminal.copy();
        let copied = || {
            let content = clipboard.content()?;
            content.value(glib::Type::STRING).ok()?.get::<String>().ok()
        };
        wait_until("copy", || {
            copied().is_some_and(|t| t.contains("copied text"))
        });
        clipboard.set_text("pasted\n");
        terminal.grab_focus();
        assert!(vte.has_focus());
        terminal.paste_text("pasted\n");
        let line = home.join("line");
        wait_until("end", || ended.get() == 1);
        assert_eq!(std::fs::read_to_string(line).expect("line"), "pasted\n");

        // A program that does not exist.
        let (widget, failing) = create_terminal(&look);
        let command = Command {
            env: Vec::new(),
            argv: vec!["lotse-no-such-program".into()],
            title: String::new(),
        };
        let result = Rc::new(RefCell::new(None));
        let r = result.clone();
        failing.spawn(
            &command,
            Box::new(move |outcome| *r.borrow_mut() = Some(outcome)),
        );
        wait_until("failure", || result.borrow().is_some());
        assert!(matches!(&*result.borrow(), Some(Err(text)) if !text.is_empty()));

        // Search: any case, the text as it is typed, both directions.
        let (search_widget, search) = create_terminal(&look);
        window.set_child(Some(&search_widget));
        let vte = terminal_of(&search_widget);
        let changes = Rc::new(Cell::new(0));
        let c = changes.clone();
        search.connect_activity(Box::new(move || c.set(c.get() + 1)));
        search.feed(b"first a.c\r\nsecond axc\r\nthird A.C\r\n");
        wait_until("activity", || changes.get() > 0);
        let selected = || {
            vte.text_selected(vte4::Format::Text)
                .map(String::from)
                .unwrap_or_default()
        };
        let row = || vte.cursor_position().1;
        assert!(row() == 3);
        assert!(search.find("a.c", true));
        assert_eq!(selected(), "A.C");
        assert!(search.find("a.c", true));
        assert_eq!(selected(), "a.c");
        // The dot is a dot: "axc" is not found, and the search goes around.
        assert!(search.find("a.c", true));
        assert_eq!(selected(), "A.C");
        assert!(search.find("a.c", false));
        assert_eq!(selected(), "a.c");
        assert!(!search.find("nowhere", true));
        assert!(!search.find("(", true) && search.find("second", false));
        assert!(!search.find("", true));
        assert_eq!(selected(), "");
        assert_eq!(literal("a.c*[x] ä"), "a\\.c\\*\\[x\\]\\ ä");

        // Output: complete lines once, the line of the cursor only at the end.
        assert_eq!(search.take_output(false), None);
        search.start_output();
        assert_eq!(search.take_output(false).as_deref(), Some(""));
        search.feed(b"one\r\n\r\ntwo  \r\nhalf");
        wait_until("output", || row() == 6);
        assert_eq!(search.take_output(false).as_deref(), Some("one\n\ntwo  \n"));
        assert_eq!(search.take_output(false).as_deref(), Some(""));
        search.feed(b" line\r\n\x1b[31mred\x1b[0m");
        wait_until("output", || row() == 7);
        assert_eq!(search.take_output(false).as_deref(), Some("half line\n"));
        assert_eq!(search.take_output(true).as_deref(), Some("red\n"));
        assert_eq!(search.take_output(true), None);
        // More than the terminal keeps: said, not silently left out.
        let some: Vec<String> = (0..50).map(|i| format!("some {i}\r\n")).collect();
        search.feed(some.concat().as_bytes());
        wait_until("some", || row() > 50);
        search.start_output();
        let many: Vec<String> = (0..10_600).map(|i| format!("line {i}\r\n")).collect();
        let many = many.concat();
        search.feed(many.as_bytes());
        wait_until("many", || row() > 10_600);
        let all = search.take_output(true).expect("output");
        assert!(
            all.starts_with("[Lotse: output is missing here]\n"),
            "{}",
            &all[..60]
        );
        assert!(all.ends_with("line 10599\n") && all.lines().count() >= 9_990);

        // A full-screen program: its screen is not recorded, and what was on
        // the screen before the recording began does not get into it.
        let take = |all: bool| search.take_output(all).expect("recording");
        search.feed(b"\x1bc");
        let old: Vec<String> = (0..200).map(|i| format!("old {i}\r\n")).collect();
        search.feed(old.concat().as_bytes());
        let last = row();
        wait_until("old", || row() >= last + 200);
        search.start_output();
        search.feed(b"$ vim\r\n\x1b[?1049h\x1b[H\x1b[2Jin the editor\r\nline two\r\n");
        let normal = row() + 1;
        wait_until("editor", || row() != normal && row() != normal - 1);
        let during = take(false);
        assert!(
            !during.contains("old") && !during.contains("editor"),
            "{during}"
        );
        search.feed(b"\x1b[?1049l");
        wait_until("back", || row() == normal);
        search.feed(b"after\r\n");
        wait_until("after", || row() == normal + 1);
        let all = during + &take(true);
        assert_eq!(all, "$ vim\nafter\n");
        // The same on a terminal that has no history yet, and with "clear".
        search.feed(b"\x1bc\x1b[3Jprompt\r\n");
        wait_until("reset", || {
            vte.text_format(vte4::Format::Text)
                .is_some_and(|t| t.starts_with("prompt"))
        });
        search.start_output();
        search.feed(b"one\r\n\x1b[?1049h\x1b[H\x1b[2Jeditor\r\n");
        let normal = row() + 1;
        wait_until("editor", || row() != normal && row() != normal - 1);
        let mut all = take(false);
        search.feed(b"\x1b[?1049ltwo\r\n");
        wait_until("back", || row() == normal + 1);
        all += &take(false);
        search.feed(b"\x1b[H\x1b[2J\x1b[3Jthree\r\nfour");
        wait_until("clear", || {
            vte.text_format(vte4::Format::Text)
                .is_some_and(|t| t.starts_with("three"))
        });
        all += &take(true);
        let lines: Vec<&str> = all.lines().filter(|line| !line.is_empty()).collect();
        assert_eq!(lines, ["one", "two", "three", "four"], "{all:?}");
        // Begun inside a full-screen program: it cannot be known where the
        // normal screen stood. The file says so and goes on with the screen
        // that comes back, not with the history before it.
        let old: Vec<String> = (0..100).map(|i| format!("old {i}\r\n")).collect();
        search.feed(old.concat().as_bytes());
        search.feed(b"\x1b[?1049h\x1b[H\x1b[2Jeditor\r\n");
        wait_until("editor", || {
            vte.text_format(vte4::Format::Text)
                .is_some_and(|t| t.starts_with("editor"))
        });
        search.start_output();
        search.feed(b"more\r\n\x1b[?1049lthen\r\nlast\r\n");
        wait_until("back", || {
            vte.text_format(vte4::Format::Text)
                .is_some_and(|t| t.contains("last"))
        });
        let all = take(false);
        assert!(
            all.starts_with("[Lotse: output may be missing here]\n"),
            "{all}"
        );
        assert!(all.ends_with("old 99\nthen\nlast\n"), "{all}");
        let screen = usize::try_from(vte.row_count()).expect("rows");
        assert!(all.lines().count() <= screen + 1, "{all}");
        assert!(!all.contains("more") && !all.contains("editor"), "{all}");
        search.feed(b"end\r\n");
        let last = row();
        wait_until("end", || row() > last);
        assert_eq!(take(true), "end\n");

        // A line longer than the terminal is wide stays one line, also while
        // it is being written.
        search.feed(b"\x1bc\x1b[3Jprompt\r\n");
        wait_until("reset", || {
            vte.text_format(vte4::Format::Text)
                .is_some_and(|t| t.starts_with("prompt"))
        });
        search.start_output();
        let columns = usize::try_from(vte.column_count()).expect("columns");
        let long = "x".repeat(columns + 10);
        let last = row();
        search.feed(format!("short\r\n{long}").as_bytes());
        wait_until("wrap", || row() == last + 2);
        assert_eq!(take(false), "short\n");
        search.feed(b" end\r\n");
        wait_until("line", || row() == last + 3);
        assert_eq!(take(true), format!("{long} end\n"));
        // A narrower window puts the lines into other rows: none twice.
        let lines: Vec<String> = (0..20)
            .map(|i| format!("{i} {}\r\n", "y".repeat(60)))
            .collect();
        // With history, so that the screen is known to be the normal one.
        let pad: Vec<String> = (0..100).map(|i| format!("pad {i}\r\n")).collect();
        let last = row();
        search.feed(pad.concat().as_bytes());
        wait_until("pad", || row() == last + 100);
        search.start_output();
        let last = row();
        search.feed(lines.concat().as_bytes());
        wait_until("lines", || row() == last + 20);
        let mut all = take(false);
        window.set_default_size(300, 500);
        wait_until("narrow", || vte.column_count() < 60);
        all += &take(false);
        // And what comes after that is recorded as before.
        let last = row();
        search.feed(b"z\r\n");
        wait_until("z", || row() > last);
        all += &take(true);
        assert!(all.ends_with("yyy\nz\n"), "{all}");
        assert_eq!(all.matches("yyy\n").count(), 20, "{all}");
        assert_eq!(all.matches("19 y").count(), 1, "{all}");
        window.set_default_size(900, 500);
        wait_until("wide", || vte.column_count() > 80);

        // A terminal that is new: the rows of the other screen have higher
        // numbers than its own, and are still not taken for output.
        let (young_widget, young) = create_terminal(&look);
        window.set_child(Some(&young_widget));
        let young_vte = terminal_of(&young_widget);
        let young_text = move || {
            let text = young_vte.text_format(vte4::Format::Text);
            text.map(String::from).unwrap_or_default()
        };
        young.feed(b"prompt\r\n");
        wait_until("prompt", || young_text().contains("prompt"));
        young.start_output();
        young.feed(b"one\r\n\x1b[?1049h\x1b[H\x1b[2J");
        let editor: Vec<String> = (0..80).map(|i| format!("editor {i}\r\n")).collect();
        young.feed(editor.concat().as_bytes());
        wait_until("editor", || young_text().contains("editor 79"));
        let during = young.take_output(false).expect("recording");
        assert!(!during.contains("editor"), "{during}");
        young.feed(b"\x1b[?1049ltwo\r\n");
        wait_until("two", || young_text().contains("two"));
        let all = during + &young.take_output(true).expect("recording");
        assert_eq!(all, "one\ntwo\n");
        // Step by step, as the timer takes it: right after the other screen
        // is entered, while it is drawn, and after it is left.
        young.feed(b"\x1bc\x1b[3Jmotd\r\n$ ");
        wait_until("motd", || young_text().contains("motd"));
        young.start_output();
        let all = RefCell::new(String::new());
        let step = |bytes: &[u8], shown: &str| {
            young.feed(bytes);
            wait_until(shown, || young_text().contains(shown));
            let text = young.take_output(false).expect("recording");
            all.borrow_mut().push_str(&text);
            text
        };
        assert_eq!(step(b"top\r\n", "$ top"), "$ top\n");
        assert_eq!(step(b"\x1b[?1049h\x1b[H\x1b[2J", ""), "");
        let screen: Vec<String> = (0..26).map(|i| format!("task {i}\r\n")).collect();
        assert_eq!(step(screen.concat().as_bytes(), "task 25"), "");
        assert_eq!(step(b"\x1b[Hagain 1\r\nagain 2\r\n", "again 2"), "");
        assert_eq!(step(b"\x1b[?1049l", "$ top"), "");
        assert_eq!(step(b"$ ls\r\n", "$ ls"), "$ ls\n");
        assert_eq!(step(b"f1\r\nf2\r\n$ ", "f2"), "f1\nf2\n");
        // "clear" leaves nothing to know the screen by: the lines come when
        // it is certain again, or at the end.
        assert_eq!(step(b"clear\r\n\x1b[H\x1b[2J\x1b[3J$ ", "$ "), "");
        let before = all.borrow().len();
        step(b"date\r\nMonday\r\n$ vi\r\n", "$ vi");
        step(b"\x1b[?1049h\x1b[H\x1b[2Jtext\r\n", "text");
        step(b"\x1b[?1049l$ w\r\nusers\r\n$ ", "users");
        for i in 0..40 {
            let line = format!("row {i}");
            step(format!("{line}\r\n").as_bytes(), &line);
        }
        let mut all = all.into_inner();
        all += &young.take_output(true).expect("recording");
        let rest: Vec<&str> = all[before..].lines().filter(|l| !l.is_empty()).collect();
        // Certain again with the first line that leaves the screen: that
        // one is lost, and the file says so.
        let head = [
            "[Lotse: output may be missing here]",
            "Monday",
            "$ vi",
            "$ w",
            "users",
            "$ row 0",
            "row 1",
        ];
        assert_eq!(rest[..7], head, "{rest:?}");
        assert!(rest.len() == 45 && rest[44] == "row 39", "{rest:?}");
        assert!(!all.contains("task") && !all.contains("again") && !all.contains("text"));
        // Stopped right after "clear": what was written since is there. The
        // line of the command itself was erased before it could be read.
        young.feed(b"\x1bc\x1b[3Jmotd\r\n$ ");
        wait_until("motd", || young_text().contains("motd"));
        young.start_output();
        young.feed(b"clear\r\n\x1b[H\x1b[2J\x1b[3J$ id\r\nme\r\n$ ");
        wait_until("me", || young_text().contains("me"));
        let all = young.take_output(true).expect("recording");
        let lines: Vec<&str> = all.lines().filter(|l| !l.is_empty()).collect();
        assert_eq!(lines, ["$ id", "me", "$ "], "{all:?}");
        // A program rewrites the remembered line: nothing is written until
        // the first line of the recording proves the screen, and nothing is
        // lost then.
        young.feed(b"\x1bc\x1b[3Jmotd\r\n$ ");
        wait_until("motd", || young_text().contains("motd"));
        young.start_output();
        young.feed(b"a\r\n");
        wait_until("a", || young_text().contains("$ a"));
        let mut all = young.take_output(false).expect("recording");
        assert_eq!(all, "$ a\n");
        young.feed(b"\x1b[A\r\x1b[2Kchanged\r\nb\r\n");
        wait_until("changed", || young_text().contains("b\n"));
        assert_eq!(young.take_output(false).as_deref(), Some(""));
        let many: Vec<String> = (0..40).map(|i| format!("row {i}\r\n")).collect();
        young.feed(many.concat().as_bytes());
        wait_until("rows", || young_text().contains("row 39"));
        all += &young.take_output(true).expect("recording");
        assert!(all.starts_with("$ a\nb\nrow 0\nrow 1\n"), "{all}");
        assert!(all.ends_with("row 39\n") && !all.contains("Lotse"), "{all}");
        // Begun inside a full-screen program on a new terminal: the note is
        // there, however the rows of the two screens happen to be numbered.
        young.feed(b"\x1bc\x1b[3Ja\r\nb\r\nc\r\n\x1b[?1049h\x1b[H\x1b[2Jeditor\r\n");
        wait_until("editor", || young_text().starts_with("editor"));
        young.start_output();
        young.feed(b"\x1b[?1049l");
        let many: Vec<String> = (0..30).map(|i| format!("n {i}\r\n")).collect();
        young.feed(many.concat().as_bytes());
        wait_until("rows", || young_text().contains("n 29"));
        let all = young.take_output(true).expect("recording");
        assert!(
            all.starts_with("[Lotse: output may be missing here]\n"),
            "{all}"
        );
        assert!(
            all.ends_with("n 28\nn 29\n") && !all.contains("editor"),
            "{all}"
        );
        window.set_child(Some(&search_widget));

        // "clear", a few lines, "clear" again: the lines between were erased
        // while it was not known which screen is shown. The file says so,
        // when there is history again as when the recording stops before.
        let clear: &[u8] = b"\x1b[H\x1b[2J\x1b[3J";
        let lines = |name: &str, count: usize| {
            let lines: Vec<String> = (0..count).map(|i| format!("{name} {i}\r\n")).collect();
            lines.concat()
        };
        let feed = |text: &str, shown: &str| {
            search.feed(text.as_bytes());
            wait_until(shown, || {
                vte.text_format(vte4::Format::Text)
                    .is_some_and(|t| t.contains(shown))
            });
        };
        for stop_early in [false, true] {
            feed(&lines("hist", 100), "hist 99");
            search.start_output();
            feed(&lines("first", 5), "first 4");
            let mut all = take(false);
            assert!(all.ends_with("first 4\n"), "{all}");
            search.feed(clear);
            feed(&lines("between", 10), "between 9");
            all += &take(false);
            search.feed(clear);
            feed(&lines("after", 5), "after 4");
            all += &take(false);
            assert!(all.ends_with("first 4\n"), "{all}");
            if !stop_early {
                feed(&lines("more", 40), "more 39");
            }
            all += &take(true);
            assert!(!all.contains("hist") && !all.contains("between"), "{all}");
            let note = "[Lotse: output may be missing here]";
            assert_eq!(all.matches(note).count(), 1, "{all}");
            let rest = &all[all.find(note).expect("note")..];
            let rest: Vec<&str> = rest.lines().filter(|l| !l.is_empty()).collect();
            assert_eq!(rest[1], "after 0", "{all}");
            let last = if stop_early { "after 4" } else { "more 39" };
            assert_eq!(rest.last(), Some(&last), "{all}");
        }

        // The look: font and colors arrive.
        let light =
            crate::theme::terminal_look(&crate::settings::TerminalColors::Light, "Monospace 14");
        search.set_look(&light);
        assert_eq!(
            vte.font().map(|f| f.to_string()).as_deref(),
            Some("Monospace 14")
        );
        assert_eq!(vte.color_background_for_draw(), gdk::RGBA::WHITE);

        // Pasting by the keys of the terminal is handed over, not done.
        let wanted = Rc::new(RefCell::new(Vec::new()));
        let w = wanted.clone();
        search.connect_paste_wanted(Box::new(move |source| w.borrow_mut().push(source)));
        let shift = gdk::ModifierType::SHIFT_MASK;
        assert!(press_key(&search_widget, gdk::Key::Insert, shift));
        assert!(press_key(
            &search_widget,
            gdk::Key::Insert,
            shift | gdk::ModifierType::CONTROL_MASK
        ));
        assert!(!press_key(
            &search_widget,
            gdk::Key::Insert,
            gdk::ModifierType::empty()
        ));
        assert!(!press_key(&search_widget, gdk::Key::a, shift));
        assert_eq!(*wanted.borrow(), [Source::Primary, Source::Clipboard]);

        // The handle does not keep the widget alive.
        drop(widget);
        wait_until("release", || failing.size().is_none());
        failing.feed(b"x");
        assert_eq!((failing.title(), failing.directory()), (None, None));
    }

    pub fn terminal_of(widget: &gtk::Widget) -> vte4::Terminal {
        fn find(widget: &gtk::Widget) -> Option<vte4::Terminal> {
            if let Some(terminal) = widget.downcast_ref::<vte4::Terminal>() {
                return Some(terminal.clone());
            }
            let mut child = widget.first_child();
            while let Some(widget) = child {
                if let Some(found) = find(&widget) {
                    return Some(found);
                }
                child = widget.next_sibling();
            }
            None
        }
        find(widget).expect("terminal")
    }

    /// For tests of the window: presses a key on the terminal as its own
    /// controllers see it. True if one of them took it.
    pub fn press_key(widget: &gtk::Widget, key: gdk::Key, state: gdk::ModifierType) -> bool {
        let terminal = terminal_of(widget);
        let controllers = terminal.observe_controllers();
        (0..controllers.n_items())
            .filter_map(|i| {
                controllers
                    .item(i)
                    .and_downcast::<gtk::EventControllerKey>()
            })
            .filter(|keys| keys.propagation_phase() == gtk::PropagationPhase::Capture)
            .any(|keys| {
                keys.emit_by_name::<bool>(
                    "key-pressed",
                    &[&glib::translate::IntoGlib::into_glib(key), &0u32, &state],
                )
            })
    }

    /// For tests of the window: types text as the keyboard does. A key press
    /// that no real keyboard sent is followed by what VTE would send for it.
    pub fn type_text(widget: &gtk::Widget, text: &str) {
        press_key(widget, gdk::Key::a, gdk::ModifierType::empty());
        terminal_of(widget).feed_child(text.as_bytes());
    }

    /// For tests of the window: text as an input method hands it over, after
    /// the key press and without one.
    pub fn compose_text(widget: &gtk::Widget, text: &str) {
        terminal_of(widget).feed_child(text.as_bytes());
    }

    /// For tests of the window: the text, with nothing selected, so that it can
    /// be asked for again and again.
    pub fn text(widget: &gtk::Widget) -> String {
        let text = terminal_of(widget).text_format(vte4::Format::Text);
        text.map(Into::into).unwrap_or_default()
    }

    /// For tests of the window: the background and the font in use.
    pub fn background(widget: &gtk::Widget) -> gdk::RGBA {
        terminal_of(widget).color_background_for_draw()
    }

    pub fn font(widget: &gtk::Widget) -> Option<String> {
        terminal_of(widget).font().map(|font| font.to_string())
    }

    pub fn terminal_has_focus(widget: &gtk::Widget) -> bool {
        terminal_of(widget).has_focus()
    }

    /// For tests of the window: nothing selected any more.
    pub fn unselect(widget: &gtk::Widget) {
        terminal_of(widget).unselect_all();
    }

    /// For tests of the window: the text, which is selected as well.
    pub fn select_text(widget: &gtk::Widget) -> String {
        let terminal = terminal_of(widget);
        terminal.select_all();
        let text = terminal.text_format(vte4::Format::Text);
        text.map(Into::into).unwrap_or_default()
    }
}

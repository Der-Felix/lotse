// SPDX-License-Identifier: GPL-3.0-or-later
//! Terminals on Windows, where VTE does not run: the terminal state of
//! alacritty_terminal, a pseudo console of Windows (ConPTY) for the program,
//! and a widget of Lotse's own that draws the cells with Pango.
//!
//! alacritty_terminal reads the output of the program on a thread of its own
//! and reports to the thread of GTK through a channel; the terminal state is
//! behind a lock that both take for short times. Everything else, as for VTE,
//! happens on the thread of GTK.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, OwnedHandle};
use std::rc::{Rc, Weak};
use std::sync::Arc;

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Boundary, Column, Direction, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::cell::{Cell as Glyph, Flags};
use alacritty_terminal::term::search::RegexSearch;
use alacritty_terminal::term::{Config, Osc52, Term, TermMode};
use alacritty_terminal::tty;
use alacritty_terminal::vte::ansi::{CursorShape, NamedColor, Processor, Rgb};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, pango};
use lotse_core::platform::Paths;

use super::keys;
use super::output::{self, Counter, Recording};
use super::palette::{self, Palette};
use crate::terminal::{Command, Directory, Look, Source, Terminal, TitleChanged, Typed};

/// What the threads of alacritty_terminal report.
enum Note {
    Event(Event),
    /// The thread of a process has ended, with the number of its start.
    Ended(u64),
}

#[derive(Clone)]
struct Listener(tokio::sync::mpsc::UnboundedSender<Note>);

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        let _ = self.0.send(Note::Event(event));
    }
}

/// Columns and rows, as alacritty_terminal asks for them.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Size {
    columns: usize,
    rows: usize,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }
    fn screen_lines(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.columns
    }
}

mod imp {
    use super::*;

    type Draw = Box<dyn Fn(&super::Canvas, &gtk::Snapshot)>;
    type Resized = Box<dyn Fn(i32, i32)>;

    /// The widget that shows the cells. What it draws and what its size
    /// means is the terminal's.
    #[derive(Default)]
    pub struct Canvas {
        pub draw: RefCell<Option<Draw>>,
        pub resized: RefCell<Option<Resized>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Canvas {
        const NAME: &'static str = "LotseTerminalCanvas";
        type Type = super::Canvas;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Canvas {}

    impl WidgetImpl for Canvas {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            if let Some(draw) = &*self.draw.borrow() {
                draw(&self.obj(), snapshot);
            }
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            self.parent_size_allocate(width, height, baseline);
            if let Some(resized) = &*self.resized.borrow() {
                resized(width, height);
            }
        }

        fn measure(&self, _orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            (1, 1, -1, -1)
        }
    }
}

glib::wrapper! {
    pub struct Canvas(ObjectSubclass<imp::Canvas>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// The fonts of a look, and the size of a cell in pixels.
struct Fonts {
    regular: pango::FontDescription,
    bold: pango::FontDescription,
    italic: pango::FontDescription,
    bold_italic: pango::FontDescription,
    width: f64,
    height: f64,
}

impl Fonts {
    fn of(look: &Look, widget: &impl IsA<gtk::Widget>) -> Self {
        let mut regular = pango::FontDescription::from_string(&look.font);
        // The generic name finds no font with fixed width on Windows.
        let family = regular.family().map(|f| f.to_lowercase());
        if family.is_none() || family.as_deref() == Some("monospace") {
            regular.set_family(crate::theme::monospace_family());
        }
        if regular.size() <= 0 {
            regular.set_size(11 * pango::SCALE);
        }
        let mut bold = regular.clone();
        bold.set_weight(pango::Weight::Bold);
        let mut italic = regular.clone();
        italic.set_style(pango::Style::Italic);
        let mut bold_italic = bold.clone();
        bold_italic.set_style(pango::Style::Italic);
        let layout = widget.create_pango_layout(Some("M"));
        layout.set_font_description(Some(&regular));
        let (width, height) = layout.size();
        let scale = f64::from(pango::SCALE);
        Self {
            regular,
            bold,
            italic,
            bold_italic,
            width: (f64::from(width) / scale).max(1.0),
            height: (f64::from(height) / scale).ceil().max(1.0),
        }
    }

    fn pick(&self, flags: Flags) -> &pango::FontDescription {
        match (flags.contains(Flags::BOLD), flags.contains(Flags::ITALIC)) {
            (false, false) => &self.regular,
            (true, false) => &self.bold,
            (false, true) => &self.italic,
            (true, true) => &self.bold_italic,
        }
    }
}

/// The process that runs in the terminal.
struct Child {
    /// The number of its start, as `Note::Ended` names it.
    start: u64,
    sender: EventLoopSender,
    /// Its own handle of the process, so that ending it never reaches
    /// another process with the same number.
    process: Option<OwnedHandle>,
}

type Callbacks<F> = RefCell<Vec<Rc<F>>>;
type Pending = (Command, Box<dyn FnOnce(Result<(), String>)>);
type BytesFn = dyn Fn(&[u8]);
type TitleFn = dyn Fn(Option<&str>);

struct Inner {
    me: Weak<Inner>,
    canvas: glib::WeakRef<Canvas>,
    scrollbar: gtk::Adjustment,
    term: Arc<FairMutex<Term<Listener>>>,
    listener: Listener,
    /// For `feed`: a sequence may be split between two calls.
    parser: RefCell<Processor>,
    counter: RefCell<Counter>,
    recording: RefCell<Option<Recording>>,
    /// The row of the cursor when the last process was started.
    started: Cell<i64>,
    child: RefCell<Option<Child>>,
    /// A start that waits for the widget to have its size.
    pending: RefCell<Option<Pending>>,
    starts: Cell<u64>,
    size: Cell<Size>,
    fonts: RefCell<Fonts>,
    palette: RefCell<Palette>,
    title: RefCell<Option<String>>,
    /// The scroll bar is being set from the terminal, not by the user.
    syncing: Cell<bool>,
    /// Scrolling of a touchpad, in rows, until it makes a whole one.
    scrolled: Cell<f64>,
    /// The mouse button that is reported as held to a program.
    held: Cell<Option<u8>>,
    activity: Callbacks<dyn Fn()>,
    typed: Callbacks<BytesFn>,
    paste_wanted: Callbacks<dyn Fn(Source)>,
    titles: Callbacks<TitleFn>,
    ended: Callbacks<dyn Fn(Option<i32>)>,
}

/// Calls each of the callbacks; they may add more meanwhile.
/// The exit code of a process that has ended; none while it runs.
fn exit_code(process: &OwnedHandle) -> Option<i32> {
    use windows_sys::Win32::Foundation::STILL_ACTIVE;
    let mut code = 0_u32;
    // SAFETY: a handle of a process that this terminal owns, still open.
    let read = unsafe {
        windows_sys::Win32::System::Threading::GetExitCodeProcess(
            process.as_raw_handle(),
            &mut code,
        )
    };
    let running = code == STILL_ACTIVE as u32;
    (read != 0 && !running).then(|| i32::from_ne_bytes(code.to_ne_bytes()))
}

fn call<F: ?Sized>(list: &Callbacks<F>, f: impl Fn(&F)) {
    let list: Vec<Rc<F>> = list.borrow().clone();
    for callback in &list {
        f(callback);
    }
}

struct WinTerminal {
    inner: Weak<Inner>,
}

/// Creates a terminal with this look. The widget is what a tab shows.
pub fn create_terminal(look: &Look) -> (gtk::Widget, Rc<dyn Terminal>) {
    let canvas: Canvas = glib::Object::new();
    canvas.set_focusable(true);
    canvas.set_focus_on_click(true);
    canvas.set_hexpand(true);
    canvas.set_vexpand(true);
    canvas.set_cursor_from_name(Some("text"));
    let scrollbar = gtk::Adjustment::new(0.0, 0.0, 24.0, 1.0, 24.0, 24.0);
    let bar = gtk::Scrollbar::new(gtk::Orientation::Vertical, Some(&scrollbar));
    let shown = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    shown.append(&canvas);
    shown.append(&bar);

    let (sender, mut notes) = tokio::sync::mpsc::unbounded_channel();
    let listener = Listener(sender);
    let size = Size {
        columns: 80,
        rows: 24,
    };
    let config = Config {
        scrolling_history: output::ROOM,
        osc52: Osc52::Disabled,
        ..Config::default()
    };
    let term = Term::new(config, &size, listener.clone());
    let inner = Rc::new_cyclic(|me| Inner {
        me: me.clone(),
        canvas: canvas.downgrade(),
        scrollbar: scrollbar.clone(),
        term: Arc::new(FairMutex::new(term)),
        listener,
        parser: RefCell::new(Processor::new()),
        counter: RefCell::default(),
        recording: RefCell::default(),
        started: Cell::new(0),
        child: RefCell::default(),
        pending: RefCell::default(),
        starts: Cell::new(0),
        size: Cell::new(size),
        fonts: RefCell::new(Fonts::of(look, &canvas)),
        palette: RefCell::new(Palette::of(look)),
        title: RefCell::default(),
        syncing: Cell::new(false),
        scrolled: Cell::new(0.0),
        held: Cell::new(None),
        activity: RefCell::default(),
        typed: RefCell::default(),
        paste_wanted: RefCell::default(),
        titles: RefCell::default(),
        ended: RefCell::default(),
    });

    // The widget owns the terminal; everything else only refers to it.
    let drawn = inner.clone();
    *canvas.imp().draw.borrow_mut() = Some(Box::new(move |canvas, snapshot| {
        drawn.draw(canvas, snapshot);
    }));
    let weak = Rc::downgrade(&inner);
    *canvas.imp().resized.borrow_mut() = Some(Box::new(move |width, height| {
        if let Some(inner) = weak.upgrade() {
            inner.fit(width, height);
        }
    }));
    let weak = Rc::downgrade(&inner);
    scrollbar.connect_value_changed(move |bar| {
        if let Some(inner) = weak.upgrade() {
            inner.scrolled_to(bar.value());
        }
    });
    let weak = Rc::downgrade(&inner);
    canvas.connect_destroy(move |_| {
        if let Some(inner) = weak.upgrade() {
            inner.end_child();
            if let Some(child) = inner.child.take() {
                let _ = child.sender.send(Msg::Shutdown);
            }
        }
    });
    add_keys(&canvas, &inner);
    add_mouse(&canvas, &inner);

    let weak = Rc::downgrade(&inner);
    glib::spawn_future_local(async move {
        while let Some(note) = notes.recv().await {
            let Some(inner) = weak.upgrade() else {
                break;
            };
            let mut changed = inner.handle(note);
            while let Ok(note) = notes.try_recv() {
                changed |= inner.handle(note);
            }
            if changed {
                inner.counter.borrow_mut().keep(&mut inner.term.lock());
                inner.refresh();
                call(&inner.activity, |f| f());
            }
        }
    });
    (
        shown.upcast(),
        Rc::new(WinTerminal {
            inner: Rc::downgrade(&inner),
        }),
    )
}

/// The command prompt of Windows.
pub fn local_shell(title: String) -> Command {
    let shell = std::env::var("COMSPEC")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "cmd.exe".to_owned());
    Command {
        env: Vec::new(),
        argv: vec![shell],
        title,
    }
}

/// A program by its full path. A bare name such as `ssh` is looked up in
/// the folders of PATH only: given as it is, Windows would look in the
/// folder of Lotse and in its current folder first, and an ssh.exe put
/// there would get the passwords typed into it (decision 378).
fn full_path(program: &str) -> Result<String, String> {
    if program.contains(['\\', '/', ':']) {
        return Ok(program.to_owned());
    }
    let name = if std::path::Path::new(program).extension().is_some() {
        program.to_owned()
    } else {
        format!("{program}.exe")
    };
    let folders = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&folders)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(&name))
        .find(|path| path.is_file())
        .and_then(|path| path.into_os_string().into_string().ok())
        .ok_or_else(|| {
            crate::i18n::gettext("{program} was not found").replace("{program}", program)
        })
}

/// A text as a pattern that means exactly this text.
fn literal(text: &str) -> String {
    let mut pattern = String::with_capacity(text.len() + 4);
    pattern.push_str("(?i)");
    for c in text.chars() {
        if c.is_ascii_punctuation() {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern
}

/// Text to paste, as the program in the terminal wants it.
fn pasted(text: &str, bracketed: bool) -> Vec<u8> {
    if bracketed {
        // The end of the paste cannot be written inside it.
        let text = text.replace('\x1b', "");
        format!("\x1b[200~{text}\x1b[201~").into_bytes()
    } else {
        text.replace("\r\n", "\r").replace('\n', "\r").into_bytes()
    }
}

/// How a mouse event is reported to a program, in the encoding it asked for.
/// `button`: 0 to 2, 64 and 65 for the wheel; with 32 added for a movement.
/// Column and row start at 0.
fn mouse_report(mode: TermMode, button: u8, pressed: bool, column: usize, row: usize) -> Vec<u8> {
    if mode.contains(TermMode::SGR_MOUSE) {
        let end = if pressed { 'M' } else { 'm' };
        return format!("\x1b[<{button};{};{}{end}", column + 1, row + 1).into_bytes();
    }
    // The old encoding knows no button for a release, and ends at 223.
    let button = if pressed { button } else { 3 };
    let at = |n: usize| u8::try_from(n + 33).unwrap_or(255);
    vec![0x1b, b'[', b'M', 32 + button, at(column), at(row)]
}

impl Inner {
    fn canvas(&self) -> Option<Canvas> {
        self.canvas.upgrade()
    }

    /// Handles a report; true if what is shown has changed.
    fn handle(&self, note: Note) -> bool {
        match note {
            Note::Ended(start) => {
                let current = self.child.borrow().as_ref().map(|c| c.start);
                if current == Some(start) {
                    let child = self.child.take();
                    let code = child
                        .as_ref()
                        .and_then(|c| c.process.as_ref())
                        .and_then(exit_code);
                    call(&self.ended, |f| f(code));
                }
                false
            }
            Note::Event(Event::Wakeup) => true,
            Note::Event(Event::Title(title)) => {
                *self.title.borrow_mut() = Some(title.clone());
                call(&self.titles, |f| f(Some(&title)));
                false
            }
            Note::Event(Event::ResetTitle) => {
                self.title.take();
                call(&self.titles, |f| f(None));
                false
            }
            Note::Event(Event::PtyWrite(text)) => {
                self.write(text.into_bytes());
                false
            }
            Note::Event(Event::ColorRequest(index, answer)) => {
                let color = {
                    let term = self.term.lock();
                    self.palette.borrow().number(term.colors(), index)
                };
                self.write(answer(color).into_bytes());
                false
            }
            Note::Event(Event::TextAreaSizeRequest(answer)) => {
                self.write(answer(self.window_size()).into_bytes());
                false
            }
            // The end of the process comes as `Ended`. The clipboard is not
            // given to programs.
            Note::Event(_) => false,
        }
    }

    fn window_size(&self) -> WindowSize {
        let size = self.size.get();
        let fonts = self.fonts.borrow();
        let short = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        WindowSize {
            num_lines: short(size.rows),
            num_cols: short(size.columns),
            cell_width: fonts.width.round() as u16,
            cell_height: fonts.height as u16,
        }
    }

    /// Sends bytes to the process, if one runs.
    fn write(&self, bytes: Vec<u8>) {
        if bytes.is_empty() {
            return;
        }
        if let Some(child) = &*self.child.borrow() {
            let _ = child.sender.send(Msg::Input(bytes.into()));
        }
    }

    /// What the user types: shown from the bottom, and reported.
    fn type_in(&self, bytes: &[u8]) {
        self.term.lock().scroll_display(Scroll::Bottom);
        self.write(bytes.to_vec());
        call(&self.typed, |f| f(bytes));
        self.refresh();
    }

    fn refresh(&self) {
        let Some(canvas) = self.canvas() else {
            return;
        };
        canvas.queue_draw();
        let (history, offset, rows) = {
            let term = self.term.lock();
            let grid = term.grid();
            (
                grid.history_size(),
                grid.display_offset(),
                grid.screen_lines(),
            )
        };
        self.syncing.set(true);
        self.scrollbar.configure(
            (history - offset) as f64,
            0.0,
            (history + rows) as f64,
            1.0,
            rows as f64,
            rows as f64,
        );
        self.syncing.set(false);
    }

    /// The user has moved the scroll bar.
    fn scrolled_to(&self, value: f64) {
        if self.syncing.get() {
            return;
        }
        {
            let mut term = self.term.lock();
            let grid = term.grid();
            let wanted = grid.history_size() as f64 - value.round();
            let delta = wanted as i32 - grid.display_offset() as i32;
            term.scroll_display(Scroll::Delta(delta));
        }
        if let Some(canvas) = self.canvas() {
            canvas.queue_draw();
        }
    }

    /// The widget has a new size: so many cells fit in it.
    fn fit(&self, width: i32, height: i32) {
        let (cell_width, cell_height) = {
            let fonts = self.fonts.borrow();
            (fonts.width, fonts.height)
        };
        let size = Size {
            columns: ((f64::from(width) / cell_width) as usize).max(2),
            rows: ((f64::from(height) / cell_height) as usize).max(1),
        };
        if size != self.size.get() {
            self.size.set(size);
            self.term.lock().resize(size);
            if let Some(child) = &*self.child.borrow() {
                let _ = child.sender.send(Msg::Resize(self.window_size()));
            }
            self.refresh();
        }
        if self.pending.borrow().is_some() {
            // Not while GTK lays out the widgets: the report may change them.
            let weak = self.canvas.clone();
            let inner = self.weak_self();
            glib::idle_add_local_once(move || {
                let Some(inner) = inner.upgrade().filter(|_| weak.upgrade().is_some()) else {
                    return;
                };
                if let Some((command, on_result)) = inner.pending.take() {
                    on_result(inner.start(&command));
                }
            });
        }
    }

    /// A weak reference to this terminal, which the widget holds.
    fn weak_self(&self) -> Weak<Inner> {
        self.me.clone()
    }

    /// Starts a process in a pseudo console of the size that the widget has.
    fn start(&self, command: &Command) -> Result<(), String> {
        let mut env: HashMap<String, String> = command.env.iter().cloned().collect();
        env.entry("TERM".to_owned())
            .or_insert_with(|| "xterm-256color".to_owned());
        let (program, args) = command.argv.split_first().expect("a command");
        let program = full_path(program)?;
        let options = tty::Options {
            shell: Some(tty::Shell::new(program, args.to_vec())),
            working_directory: Some(super::paths::SystemPaths.home()),
            drain_on_exit: true,
            env,
            escape_args: true,
        };
        let pty = tty::new(&options, self.window_size(), 0).map_err(|e| e.to_string())?;
        let process = {
            // SAFETY: the handle of the process stays open while the pseudo
            // console lives; it is only copied here.
            let raw = pty.child_watcher().raw_handle();
            unsafe { BorrowedHandle::borrow_raw(raw as _) }
                .try_clone_to_owned()
                .ok()
        };
        let event_loop = EventLoop::new(self.term.clone(), self.listener.clone(), pty, true, false)
            .map_err(|e| e.to_string())?;
        let start = self.starts.get() + 1;
        self.starts.set(start);
        {
            let term = self.term.lock();
            let cursor = term.grid().cursor.point.line;
            self.started.set(self.counter.borrow().row(&term, cursor));
        }
        *self.child.borrow_mut() = Some(Child {
            start,
            sender: event_loop.channel(),
            process,
        });
        let thread = event_loop.spawn();
        let ended = self.listener.0.clone();
        std::thread::spawn(move || {
            let _ = thread.join();
            let _ = ended.send(Note::Ended(start));
        });
        Ok(())
    }

    /// Ends the process while it runs.
    fn end_child(&self) {
        if let Some(process) = self
            .child
            .borrow()
            .as_ref()
            .and_then(|c| c.process.as_ref())
        {
            // SAFETY: a handle of a process that this terminal owns.
            unsafe {
                windows_sys::Win32::System::Threading::TerminateProcess(process.as_raw_handle(), 1);
            }
        }
    }

    /// The cell at a place of the widget, and its side there.
    fn point_at(&self, term: &Term<Listener>, x: f64, y: f64) -> (Point, Side) {
        let fonts = self.fonts.borrow();
        let column = (x.max(0.0) / fonts.width).floor() as usize;
        let row = (y.max(0.0) / fonts.height).floor() as usize;
        let column = column.min(term.columns() - 1);
        let row = row.min(term.screen_lines() - 1);
        let side = if (x / fonts.width).fract() < 0.5 {
            Side::Left
        } else {
            Side::Right
        };
        let line = row as i32 - term.grid().display_offset() as i32;
        (Point::new(Line(line), Column(column)), side)
    }

    /// Reports the mouse to a program that asked for it; false if none did,
    /// or the user holds Shift to select.
    fn report_mouse(
        &self,
        button: u8,
        pressed: bool,
        x: f64,
        y: f64,
        state: gdk::ModifierType,
    ) -> bool {
        let report = {
            let term = self.term.lock();
            let mode = *term.mode();
            if !mode.intersects(TermMode::MOUSE_MODE)
                || state.contains(gdk::ModifierType::SHIFT_MASK)
            {
                return false;
            }
            let (point, _) = self.point_at(&term, x, y);
            let row =
                usize::try_from(point.line.0 + term.grid().display_offset() as i32).unwrap_or(0);
            let mut button = button;
            if state.contains(gdk::ModifierType::ALT_MASK) {
                button += 8;
            }
            if state.contains(gdk::ModifierType::CONTROL_MASK) {
                button += 16;
            }
            mouse_report(mode, button, pressed, point.column.0, row)
        };
        self.write(report);
        true
    }

    fn scroll(&self, rows: i32) {
        let arrows = {
            let mut term = self.term.lock();
            let mode = *term.mode();
            if mode.contains(TermMode::ALT_SCREEN) && mode.contains(TermMode::ALTERNATE_SCROLL) {
                // A full-screen program gets arrow keys instead.
                let key = match (rows > 0, mode.contains(TermMode::APP_CURSOR)) {
                    (true, true) => "\x1bOA",
                    (true, false) => "\x1b[A",
                    (false, true) => "\x1bOB",
                    (false, false) => "\x1b[B",
                };
                Some(key.repeat(rows.unsigned_abs() as usize))
            } else {
                term.scroll_display(Scroll::Delta(rows));
                None
            }
        };
        match arrows {
            Some(keys) => self.write(keys.into_bytes()),
            None => self.refresh(),
        }
    }

    fn draw(&self, canvas: &Canvas, snapshot: &gtk::Snapshot) {
        let term = self.term.lock();
        let fonts = self.fonts.borrow();
        let palette = self.palette.borrow();
        let content = term.renderable_content();
        let colors = content.colors;
        let (width, height) = (fonts.width as f32, fonts.height as f32);
        let background = palette.number(colors, NamedColor::Background as usize);
        let bounds = graphene::Rect::new(0.0, 0.0, canvas.width() as f32, canvas.height() as f32);
        snapshot.append_color(&palette::rgba(background), &bounds);
        let offset = content.display_offset as i32;
        let focused = canvas.has_focus();
        let cursor = content.cursor;
        let cursor_color = palette.number(colors, NamedColor::Cursor as usize);
        let block = focused && cursor.shape == CursorShape::Block;
        let mut run = Run::default();
        let mut lines: Vec<(f32, f32, f32, Rgb)> = Vec::new();
        for item in content.display_iter {
            let cell: &Glyph = item.cell;
            if cell
                .flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }
            let row = item.point.line.0 + offset;
            let column = item.point.column.0;
            let mut fg_color = cell.fg;
            if cell.flags.contains(Flags::BOLD) {
                fg_color = palette::brighter(fg_color);
            }
            let mut fg = palette.resolve(colors, fg_color);
            let mut bg = palette.resolve(colors, cell.bg);
            if cell.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg);
            }
            if content.selection.is_some_and(|s| s.contains(item.point)) {
                std::mem::swap(&mut fg, &mut bg);
            }
            if block && item.point == cursor.point {
                fg = bg;
                bg = cursor_color;
            }
            if cell.flags.contains(Flags::DIM) {
                fg = palette::dim(fg);
            }
            if cell.flags.contains(Flags::HIDDEN) {
                fg = bg;
            }
            let cells = if cell.flags.contains(Flags::WIDE_CHAR) {
                2.0
            } else {
                1.0
            };
            let x = column as f32 * width;
            let y = row as f32 * height;
            if bg != background {
                let rect = graphene::Rect::new(x, y, width * cells, height);
                snapshot.append_color(&palette::rgba(bg), &rect);
            }
            if cell.flags.contains(Flags::UNDERLINE) || cell.flags.contains(Flags::DOUBLE_UNDERLINE)
            {
                lines.push((x, y + height - 1.0, width * cells, fg));
            }
            if cell.flags.contains(Flags::STRIKEOUT) {
                lines.push((x, y + height / 2.0, width * cells, fg));
            }
            let visible = cell.c != ' ' && cell.c != '\t' && fg != bg;
            if !visible {
                run.flush(canvas, snapshot, &fonts);
                continue;
            }
            let style = (fg, cell.flags & (Flags::BOLD | Flags::ITALIC));
            let mut text = String::new();
            text.push(cell.c);
            for c in cell.zerowidth().into_iter().flatten() {
                text.push(*c);
            }
            // Plain characters in a row go to Pango together; others alone,
            // in their cells.
            let plain = text.len() == 1 && cell.c.is_ascii_graphic() && cells == 1.0;
            if !(plain && run.extends(row, column, style)) {
                run.flush(canvas, snapshot, &fonts);
                run = Run {
                    row,
                    column,
                    end: column,
                    x,
                    y,
                    style: Some(style),
                    text: String::new(),
                };
            }
            run.text.push_str(&text);
            run.end = column + 1;
            if !plain {
                run.flush(canvas, snapshot, &fonts);
            }
        }
        run.flush(canvas, snapshot, &fonts);
        for (x, y, length, color) in lines {
            let rect = graphene::Rect::new(x, y, length, 1.0);
            snapshot.append_color(&palette::rgba(color), &rect);
        }
        // The cursor, unless it is shown as a block above.
        let row = cursor.point.line.0 + offset;
        let x = cursor.point.column.0 as f32 * width;
        let y = row as f32 * height;
        let color = palette::rgba(cursor_color);
        let bar = |x: f32, y: f32, w: f32, h: f32| {
            snapshot.append_color(&color, &graphene::Rect::new(x, y, w, h));
        };
        match cursor.shape {
            CursorShape::Hidden => {}
            CursorShape::Block if focused => {}
            CursorShape::Beam if focused => bar(x, y, 2.0, height),
            CursorShape::Underline if focused => bar(x, y + height - 2.0, width, 2.0),
            _ => {
                bar(x, y, width, 1.0);
                bar(x, y + height - 1.0, width, 1.0);
                bar(x, y, 1.0, height);
                bar(x + width - 1.0, y, 1.0, height);
            }
        }
    }
}

/// Characters of a row with the same look, drawn together.
#[derive(Default)]
struct Run {
    row: i32,
    column: usize,
    /// The column after the last character.
    end: usize,
    x: f32,
    y: f32,
    style: Option<(Rgb, Flags)>,
    text: String,
}

impl Run {
    fn extends(&self, row: i32, column: usize, style: (Rgb, Flags)) -> bool {
        self.style == Some(style) && self.row == row && self.end == column && self.column <= column
    }

    fn flush(&mut self, canvas: &Canvas, snapshot: &gtk::Snapshot, fonts: &Fonts) {
        let Some((color, flags)) = self.style.take() else {
            return;
        };
        if self.text.is_empty() {
            return;
        }
        let layout = canvas.create_pango_layout(Some(&self.text));
        layout.set_font_description(Some(fonts.pick(flags)));
        snapshot.save();
        snapshot.translate(&graphene::Point::new(self.x, self.y));
        snapshot.append_layout(&layout, &palette::rgba(color));
        snapshot.restore();
        self.text.clear();
    }
}

fn add_keys(canvas: &Canvas, inner: &Rc<Inner>) {
    let keys = gtk::EventControllerKey::new();
    let input = gtk::IMMulticontext::new();
    input.set_client_widget(Some(canvas));
    keys.set_im_context(Some(&input));
    let weak = Rc::downgrade(inner);
    input.connect_commit(move |_, text| {
        if let Some(inner) = weak.upgrade() {
            inner.type_in(text.as_bytes());
        }
    });
    let weak = Rc::downgrade(inner);
    keys.connect_key_pressed(move |_, key, _, state| {
        let Some(inner) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        let shift = state.contains(gdk::ModifierType::SHIFT_MASK);
        let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
        match key {
            gdk::Key::Insert | gdk::Key::KP_Insert if shift => {
                // The clipboard: Windows has no selection to paste.
                call(&inner.paste_wanted, |f| f(Source::Clipboard));
                return glib::Propagation::Stop;
            }
            gdk::Key::Page_Up | gdk::Key::Page_Down if shift && !ctrl => {
                let rows = inner.size.get().rows as i32;
                inner.scroll(if key == gdk::Key::Page_Up {
                    rows
                } else {
                    -rows
                });
                return glib::Propagation::Stop;
            }
            _ => {}
        }
        let app_cursor = inner.term.lock().mode().contains(TermMode::APP_CURSOR);
        match keys::encode(key, state, app_cursor) {
            Some(bytes) => {
                inner.type_in(&bytes);
                glib::Propagation::Stop
            }
            None => glib::Propagation::Proceed,
        }
    });
    canvas.add_controller(keys);

    let focus = gtk::EventControllerFocus::new();
    let weak = Rc::downgrade(inner);
    let entered = input.clone();
    focus.connect_enter(move |_| {
        entered.focus_in();
        if let Some(inner) = weak.upgrade() {
            if inner.term.lock().mode().contains(TermMode::FOCUS_IN_OUT) {
                inner.write(b"\x1b[I".to_vec());
            }
            inner.refresh();
        }
    });
    let weak = Rc::downgrade(inner);
    focus.connect_leave(move |_| {
        input.focus_out();
        if let Some(inner) = weak.upgrade() {
            if inner.term.lock().mode().contains(TermMode::FOCUS_IN_OUT) {
                inner.write(b"\x1b[O".to_vec());
            }
            inner.refresh();
        }
    });
    canvas.add_controller(focus);
}

fn add_mouse(canvas: &Canvas, inner: &Rc<Inner>) {
    let click = gtk::GestureClick::builder().button(0).build();
    let weak = Rc::downgrade(inner);
    click.connect_pressed(move |click, presses, x, y| {
        let Some(inner) = weak.upgrade() else {
            return;
        };
        if let Some(canvas) = inner.canvas() {
            canvas.grab_focus();
        }
        let state = click.current_event_state();
        let button = match click.current_button() {
            gdk::BUTTON_PRIMARY => 0,
            gdk::BUTTON_MIDDLE => 1,
            gdk::BUTTON_SECONDARY => 2,
            _ => return,
        };
        if inner.report_mouse(button, true, x, y, state) {
            inner.held.set(Some(button));
            return;
        }
        if button != 0 {
            return;
        }
        {
            let mut term = inner.term.lock();
            let (point, side) = inner.point_at(&term, x, y);
            let kind = match presses {
                1 => SelectionType::Simple,
                2 => SelectionType::Semantic,
                _ => SelectionType::Lines,
            };
            term.selection = Some(Selection::new(kind, point, side));
        }
        inner.refresh();
    });
    let weak = Rc::downgrade(inner);
    click.connect_released(move |click, _, x, y| {
        let Some(inner) = weak.upgrade() else {
            return;
        };
        if let Some(button) = inner.held.take() {
            inner.report_mouse(button, false, x, y, click.current_event_state());
            return;
        }
        // A click without dragging selects nothing.
        let mut term = inner.term.lock();
        if term.selection.as_ref().is_some_and(Selection::is_empty) {
            term.selection = None;
        }
    });
    canvas.add_controller(click);

    let drag = gtk::GestureDrag::new();
    let weak = Rc::downgrade(inner);
    drag.connect_drag_update(move |drag, dx, dy| {
        let Some(inner) = weak.upgrade() else {
            return;
        };
        let Some((x0, y0)) = drag.start_point() else {
            return;
        };
        let (x, y) = (x0 + dx, y0 + dy);
        if let Some(button) = inner.held.get() {
            let mode = *inner.term.lock().mode();
            if mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION) {
                inner.report_mouse(button + 32, true, x, y, drag.current_event_state());
            }
            return;
        }
        {
            let mut term = inner.term.lock();
            let (point, side) = inner.point_at(&term, x, y);
            if let Some(selection) = term.selection.as_mut() {
                selection.update(point, side);
            }
            // Selecting beyond the top or bottom scrolls.
            let height = inner.fonts.borrow().height;
            if y < 0.0 {
                term.scroll_display(Scroll::Delta(1));
            } else if inner
                .canvas()
                .is_some_and(|c| y > f64::from(c.height()) - 1.0)
                && height > 0.0
            {
                term.scroll_display(Scroll::Delta(-1));
            }
        }
        inner.refresh();
    });
    canvas.add_controller(drag);

    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    let weak = Rc::downgrade(inner);
    wheel.connect_scroll(move |wheel, _, dy| {
        let Some(inner) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        let rows = if wheel.unit() == gdk::ScrollUnit::Wheel {
            dy * 3.0
        } else {
            dy / inner.fonts.borrow().height
        };
        let rows = inner.scrolled.get() + rows;
        let whole = rows.trunc();
        inner.scrolled.set(rows - whole);
        if whole == 0.0 {
            return glib::Propagation::Stop;
        }
        let state = wheel.current_event_state();
        let button = if whole < 0.0 { 64 } else { 65 };
        let (x, y) = (0.0, 0.0);
        let reported = {
            let mode = *inner.term.lock().mode();
            mode.intersects(TermMode::MOUSE_MODE) && !state.contains(gdk::ModifierType::SHIFT_MASK)
        };
        if reported {
            for _ in 0..(whole.abs() as usize).min(10) {
                inner.report_mouse(button, true, x, y, state);
            }
        } else {
            inner.scroll(-(whole as i32));
        }
        glib::Propagation::Stop
    });
    canvas.add_controller(wheel);
}

impl WinTerminal {
    /// The terminal while its widget is there.
    fn inner(&self) -> Option<Rc<Inner>> {
        self.inner
            .upgrade()
            .filter(|inner| inner.canvas().is_some())
    }
}

impl Terminal for WinTerminal {
    /// Starts the process once the widget has its size: a pseudo console
    /// that changes its size right after the start draws the screen anew
    /// for the old one, and lines get lost.
    fn spawn(&self, command: &Command, on_result: Box<dyn FnOnce(Result<(), String>)>) {
        let Some(inner) = self.inner() else {
            return;
        };
        let sized = inner
            .canvas()
            .is_some_and(|c| c.width() > 1 && c.height() > 1);
        if sized {
            on_result(inner.start(command));
        } else {
            *inner.pending.borrow_mut() = Some((command.clone(), on_result));
        }
    }

    fn feed(&self, bytes: &[u8]) {
        let Some(inner) = self.inner() else {
            return;
        };
        {
            let mut term = inner.term.lock();
            inner.parser.borrow_mut().advance(&mut *term, bytes);
            inner.counter.borrow_mut().keep(&mut term);
        }
        inner.refresh();
        call(&inner.activity, |f| f());
    }

    fn size(&self) -> Option<(u32, u32)> {
        let size = self.inner()?.size.get();
        Some((
            u32::try_from(size.columns).ok()?,
            u32::try_from(size.rows).ok()?,
        ))
    }

    fn title(&self) -> Option<String> {
        self.inner()?.title.borrow().clone()
    }

    /// alacritty_terminal does not pass on what programs say about their
    /// folder (OSC 7).
    fn directory(&self) -> Option<Directory> {
        None
    }

    fn copy(&self) {
        let Some(inner) = self.inner() else {
            return;
        };
        let text = inner.term.lock().selection_to_string();
        if let (Some(text), Some(canvas)) = (text.filter(|t| !t.is_empty()), inner.canvas()) {
            canvas.clipboard().set_text(&text);
        }
    }

    fn send(&self, bytes: &[u8]) {
        if let Some(inner) = self.inner() {
            inner.write(bytes.to_vec());
        }
    }

    fn connect_typed(&self, f: Typed) {
        if let Some(inner) = self.inner() {
            inner.typed.borrow_mut().push(f.into());
        }
    }

    fn paste_text(&self, text: &str) {
        let Some(inner) = self.inner() else {
            return;
        };
        let bracketed = {
            let mut term = inner.term.lock();
            term.scroll_display(Scroll::Bottom);
            term.mode().contains(TermMode::BRACKETED_PASTE)
        };
        inner.write(pasted(text, bracketed));
        inner.refresh();
    }

    fn connect_paste_wanted(&self, f: Box<dyn Fn(Source)>) {
        if let Some(inner) = self.inner() {
            inner.paste_wanted.borrow_mut().push(f.into());
        }
    }

    fn find(&self, text: &str, backward: bool) -> bool {
        let Some(inner) = self.inner() else {
            return false;
        };
        let found = {
            let mut term = inner.term.lock();
            if text.is_empty() {
                term.selection = None;
                None
            } else {
                let Ok(mut regex) = RegexSearch::new(&literal(text)) else {
                    return false;
                };
                let selected = term.selection.as_ref().and_then(|s| s.to_range(&term));
                let origin = match (selected, backward) {
                    (Some(range), false) => range.end.add(&*term, Boundary::None, 1),
                    (Some(range), true) => range.start.sub(&*term, Boundary::None, 1),
                    (None, false) => Point::new(term.topmost_line(), Column(0)),
                    (None, true) => Point::new(term.bottommost_line(), term.last_column()),
                };
                let (direction, side) = if backward {
                    (Direction::Left, Side::Right)
                } else {
                    (Direction::Right, Side::Left)
                };
                let found = term.search_next(&mut regex, origin, direction, side, None);
                if let Some(found) = &found {
                    let mut selection =
                        Selection::new(SelectionType::Simple, *found.start(), Side::Left);
                    selection.update(*found.end(), Side::Right);
                    term.selection = Some(selection);
                    term.scroll_to_point(*found.start());
                }
                found
            }
        };
        inner.refresh();
        found.is_some()
    }

    fn set_look(&self, look: &Look) {
        let Some(inner) = self.inner() else {
            return;
        };
        let Some(canvas) = inner.canvas() else {
            return;
        };
        *inner.fonts.borrow_mut() = Fonts::of(look, &canvas);
        *inner.palette.borrow_mut() = Palette::of(look);
        inner.fit(canvas.width(), canvas.height());
        inner.refresh();
    }

    fn connect_activity(&self, f: Box<dyn Fn()>) {
        if let Some(inner) = self.inner() {
            inner.activity.borrow_mut().push(f.into());
        }
    }

    fn start_output(&self) {
        if let Some(inner) = self.inner() {
            let recording = Recording::start(&inner.term.lock(), &inner.counter.borrow());
            *inner.recording.borrow_mut() = Some(recording);
        }
    }

    fn take_output(&self, all: bool) -> Option<String> {
        let inner = self.inner()?;
        let mut recording = inner.recording.borrow_mut();
        let out = recording
            .as_mut()
            .map(|recording| recording.take(&inner.term.lock(), &inner.counter.borrow(), all));
        if all {
            *recording = None;
        }
        out
    }

    fn since_start(&self, rows: usize) -> String {
        let Some(inner) = self.inner() else {
            return String::new();
        };
        let term = inner.term.lock();
        output::since(&term, &inner.counter.borrow(), inner.started.get(), rows)
    }

    fn grab_focus(&self) {
        let Some(canvas) = self.inner().and_then(|inner| inner.canvas()) else {
            return;
        };
        if canvas.is_mapped() {
            canvas.grab_focus();
            return;
        }
        // Shown with the next frame, as a page of a stack that was just
        // chosen: GTK gives the focus only to what is shown.
        let handler: Rc<RefCell<Option<glib::SignalHandlerId>>> = Rc::default();
        let once = handler.clone();
        let id = canvas.connect_map(move |canvas| {
            canvas.grab_focus();
            if let Some(id) = once.take() {
                canvas.disconnect(id);
            }
        });
        handler.replace(Some(id));
    }

    fn connect_title_changed(&self, f: TitleChanged) {
        if let Some(inner) = self.inner() {
            inner.titles.borrow_mut().push(f.into());
        }
    }

    /// Never called: see `directory`.
    fn connect_directory_changed(&self, _f: Box<dyn Fn(Option<Directory>)>) {}

    fn connect_ended(&self, f: Box<dyn Fn(Option<i32>)>) {
        if let Some(inner) = self.inner() {
            inner.ended.borrow_mut().push(f.into());
        }
    }

    /// Ends the process. Programs that it started in the same console end
    /// with the console, which goes with it.
    fn end_process(&self) {
        if let Some(inner) = self.inner() {
            inner.end_child();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bare name comes from PATH with its full path (decision 378); a
    /// path stays as it is.
    #[test]
    fn programs_are_looked_up_in_the_path_only() {
        let cmd = full_path("cmd").expect("cmd");
        assert!(std::path::Path::new(&cmd).is_absolute(), "{cmd}");
        assert!(cmd.to_ascii_lowercase().ends_with("\\cmd.exe"), "{cmd}");
        assert_eq!(full_path(r"C:\x\y.exe").as_deref(), Ok(r"C:\x\y.exe"));
        assert!(full_path("no-such-program-of-lotse").is_err());
    }

    #[test]
    fn searched_text_is_meant_literally() {
        assert_eq!(literal("a.b c(1)"), "(?i)a\\.b c\\(1\\)");
        assert!(RegexSearch::new(&literal("a.b c(1) ä [x]")).is_ok());
    }

    #[test]
    fn pastes_as_programs_want_them() {
        assert_eq!(pasted("a\nb\r\nc", false), b"a\rb\rc");
        assert_eq!(pasted("a\x1b[201~b", true), b"\x1b[200~a[201~b\x1b[201~");
    }

    #[test]
    fn the_mouse_in_both_encodings() {
        assert_eq!(
            mouse_report(TermMode::SGR_MOUSE, 0, true, 4, 9),
            b"\x1b[<0;5;10M"
        );
        assert_eq!(
            mouse_report(TermMode::SGR_MOUSE, 2, false, 0, 0),
            b"\x1b[<2;1;1m"
        );
        assert_eq!(
            mouse_report(TermMode::empty(), 0, true, 4, 9),
            [0x1b, b'[', b'M', 32, 37, 42]
        );
        assert_eq!(
            mouse_report(TermMode::empty(), 0, false, 300, 0),
            [0x1b, b'[', b'M', 35, 255, 33]
        );
    }
}

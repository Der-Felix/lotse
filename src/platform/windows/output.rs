// SPDX-License-Identifier: GPL-3.0-or-later
//! Rows with numbers that stay, and the recording of the output of a
//! terminal on Windows (`Terminal::take_output`).
//!
//! The terminal keeps a history of rows above the screen and drops the oldest
//! ones once it is full, without saying so. Lotse lets it keep more than it
//! shows and cuts the history back itself after every output: what it cut is
//! counted, and so each row of the normal screen keeps its number for as long
//! as the terminal lives. Should the room run out before the next cut, or
//! the history be cleared, the numbers jump; a recording notes that output is
//! missing and goes on from the cursor.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Term, TermMode};

use crate::i18n::gettext;

/// The rows of history that are kept.
pub const KEPT: usize = 10_000;
/// The rows of history that the terminal may hold between two cuts.
pub const ROOM: usize = KEPT + 10_000;
/// How many rows a wrapped line is followed back at most.
const MAX_WRAP: i64 = 500;

#[derive(Debug, Default)]
pub struct Counter {
    /// Rows cut from the top of the history.
    dropped: i64,
    /// The history after the last cut.
    last: usize,
    /// How often the numbers jumped.
    jumps: u64,
}

fn missing() -> String {
    format!("{}\n", gettext("[Lotse: output is missing here]"))
}

impl Counter {
    /// After the terminal took output: cuts the history back to `KEPT` rows.
    pub fn keep<T>(&mut self, term: &mut Term<T>) {
        // The screen of full-screen programs has no history, and the one of
        // the normal screen does not change while it is not shown.
        if term.mode().contains(TermMode::ALT_SCREEN) {
            return;
        }
        let history = term.grid().history_size();
        if history < self.last || history >= ROOM {
            // Cleared, or full before it was cut: rows went without being
            // counted.
            self.dropped += self.last as i64;
            self.jumps += 1;
        }
        if history > KEPT {
            let grid = term.grid_mut();
            grid.update_history(KEPT);
            grid.update_history(ROOM);
            self.dropped += (history - KEPT) as i64;
        }
        self.last = history.min(KEPT);
    }

    /// The number of a line of the normal screen.
    pub fn row<T>(&self, term: &Term<T>, line: Line) -> i64 {
        self.dropped + term.grid().history_size() as i64 + i64::from(line.0)
    }

    /// The line of a row of the normal screen, which must be in the terminal.
    fn line<T>(&self, term: &Term<T>, row: i64) -> Line {
        Line((row - self.dropped - term.grid().history_size() as i64) as i32)
    }

    /// The first row that the terminal still has.
    fn first(&self) -> i64 {
        self.dropped
    }
}

/// The text of the lines from one to the other, both included, with a line
/// feed after each line that does not go on in the next one.
pub fn lines_text<T>(term: &Term<T>, from: Line, to: Line) -> String {
    let end = Point::new(to, term.last_column());
    let mut text = term.bounds_to_string(Point::new(from, Column(0)), end);
    if !goes_on(term, to) {
        text.push('\n');
    }
    text
}

/// Whether the line goes on in the next one, being longer than the terminal
/// is wide.
fn goes_on<T>(term: &Term<T>, line: Line) -> bool {
    term.grid()[line][term.last_column()]
        .flags
        .contains(Flags::WRAPLINE)
}

/// What the last process wrote, from the row it started in, at most `rows`
/// rows up to the cursor.
pub fn since<T>(term: &Term<T>, counter: &Counter, started: i64, rows: usize) -> String {
    let cursor = term.grid().cursor.point.line;
    let rows = i64::try_from(rows).unwrap_or(i64::MAX);
    if term.mode().contains(TermMode::ALT_SCREEN) {
        let from = (i64::from(cursor.0) - rows).max(0) as i32;
        return lines_text(term, Line(from), cursor);
    }
    let row = counter.row(term, cursor);
    let from = started.max(row.saturating_sub(rows)).max(counter.first());
    lines_text(term, counter.line(term, from), cursor)
}

#[derive(Debug)]
pub struct Recording {
    /// The first row that was not handed out yet; none while the recording
    /// has only seen the screen of a full-screen program.
    next: Option<i64>,
    columns: usize,
    jumps: u64,
}

impl Recording {
    pub fn start<T>(term: &Term<T>, counter: &Counter) -> Self {
        let next = (!term.mode().contains(TermMode::ALT_SCREEN))
            .then(|| counter.row(term, term.grid().cursor.point.line));
        Self {
            next,
            columns: term.columns(),
            jumps: counter.jumps,
        }
    }

    /// The lines that were completed since the last call; with `all` also
    /// the line of the cursor. Nothing while a full-screen program shows its
    /// screen: the lines of the normal screen are handed out once it is back.
    pub fn take<T>(&mut self, term: &Term<T>, counter: &Counter, all: bool) -> String {
        let mut out = String::new();
        if term.mode().contains(TermMode::ALT_SCREEN) {
            return out;
        }
        let row = counter.row(term, term.grid().cursor.point.line);
        let mut next = *self.next.get_or_insert(row);
        if term.columns() != self.columns || counter.jumps != self.jumps {
            // Another width has put the lines into other rows, or the numbers
            // jumped: what was handed out cannot be found again. On from the
            // cursor, rather than lines twice.
            if counter.jumps != self.jumps {
                out.push_str(&missing());
            }
            self.columns = term.columns();
            self.jumps = counter.jumps;
            next = row;
        }
        if next < counter.first() {
            if out.is_empty() {
                out.push_str(&missing());
            }
            next = counter.first();
        }
        // Not in the middle of a line that goes on in the row of the cursor.
        let mut end = row;
        let lowest = next.max(row - MAX_WRAP);
        while end > lowest && goes_on(term, counter.line(term, end - 1)) {
            end -= 1;
        }
        if end > next {
            let (from, to) = (counter.line(term, next), counter.line(term, end - 1));
            out.push_str(&lines_text(term, from, to));
            if !out.ends_with('\n') {
                out.push('\n');
            }
            next = end;
        }
        if all && next <= row {
            // The line that is being written, unless it is empty.
            let (from, to) = (counter.line(term, next), counter.line(term, row));
            let last = lines_text(term, from, to);
            if !last.trim().is_empty() {
                out.push_str(last.trim_end_matches('\n'));
                out.push('\n');
            }
        }
        self.next = Some(next);
        out
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::term::Config;
    use alacritty_terminal::vte::ansi::Processor;

    use super::*;

    struct Size(usize, usize);

    impl Dimensions for Size {
        fn total_lines(&self) -> usize {
            self.1
        }
        fn screen_lines(&self) -> usize {
            self.1
        }
        fn columns(&self) -> usize {
            self.0
        }
    }

    struct Fixture {
        term: Term<VoidListener>,
        parser: Processor,
        counter: Counter,
    }

    impl Fixture {
        fn new(history: usize) -> Self {
            let config = Config {
                scrolling_history: history,
                ..Config::default()
            };
            Self {
                term: Term::new(config, &Size(10, 4), VoidListener),
                parser: Processor::new(),
                counter: Counter::default(),
            }
        }

        fn feed(&mut self, text: &str) {
            self.parser.advance(&mut self.term, text.as_bytes());
            self.counter.keep(&mut self.term);
        }
    }

    #[test]
    fn lines_are_handed_out_once() {
        let mut f = Fixture::new(ROOM);
        let mut recording = Recording::start(&f.term, &f.counter);
        assert_eq!(recording.take(&f.term, &f.counter, false), "");
        f.feed("one\r\n\r\ntwo\r\nhalf");
        assert_eq!(recording.take(&f.term, &f.counter, false), "one\n\ntwo\n");
        assert_eq!(recording.take(&f.term, &f.counter, false), "");
        // Longer than the terminal is wide: one line in two rows.
        f.feed(" line\r\n0123456789abc\r\n");
        assert_eq!(
            recording.take(&f.term, &f.counter, false),
            "half line\n0123456789abc\n"
        );
        f.feed("\x1b[31mred");
        assert_eq!(recording.take(&f.term, &f.counter, true), "red\n");
    }

    #[test]
    fn rows_keep_their_numbers_when_the_history_is_cut() {
        let mut f = Fixture::new(ROOM);
        let mut recording = Recording::start(&f.term, &f.counter);
        let mut all = String::new();
        let mut want = String::new();
        for i in 0..KEPT + 500 {
            f.feed(&format!("{i}\r\n"));
            want.push_str(&format!("{i}\n"));
            if i % 1000 == 0 {
                all.push_str(&recording.take(&f.term, &f.counter, false));
            }
        }
        all.push_str(&recording.take(&f.term, &f.counter, true));
        assert_eq!(all, want);
        assert_eq!(f.term.grid().history_size(), KEPT);
    }

    #[test]
    fn rows_that_are_gone_are_noted() {
        let mut f = Fixture::new(ROOM);
        let mut recording = Recording::start(&f.term, &f.counter);
        for i in 0..KEPT + 100 {
            f.feed(&format!("{i}\r\n"));
        }
        let out = recording.take(&f.term, &f.counter, false);
        assert!(out.starts_with(&missing()), "{}", &out[..40]);
        assert!(out.ends_with(&format!("{}\n", KEPT + 99)));
        // Cleared history: the numbers jump.
        f.feed("\x1b[3J\x1b[2Jafter\r\n");
        let out = recording.take(&f.term, &f.counter, false);
        assert!(out.starts_with(&missing()), "{out}");
    }

    #[test]
    fn full_screen_programs_are_left_out() {
        let mut f = Fixture::new(ROOM);
        let mut recording = Recording::start(&f.term, &f.counter);
        f.feed("before\r\n\x1b[?1049hfull\r\nscreen\r\n");
        assert_eq!(recording.take(&f.term, &f.counter, false), "");
        f.feed("\x1b[?1049lafter\r\n");
        assert_eq!(
            recording.take(&f.term, &f.counter, false),
            "before\nafter\n"
        );
        let started = f.counter.row(&f.term, Line(0)) + 1;
        f.feed("x\r\ny\r\nz");
        assert_eq!(
            since(&f.term, &f.counter, started, usize::MAX),
            "after\nx\ny\nz\n"
        );
        assert_eq!(since(&f.term, &f.counter, started, 1), "y\nz\n");
    }
}

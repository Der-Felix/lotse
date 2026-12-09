// SPDX-License-Identifier: GPL-3.0-or-later
//! What the program needs from a terminal. The implementation is in `platform`.

pub use lotse_core::command::Command;
pub use lotse_core::directory::Directory;

pub type TitleChanged = Box<dyn Fn(Option<&str>)>;
pub type Typed = Box<dyn Fn(&[u8])>;

/// Where a paste takes its text from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Clipboard,
    /// What is selected, as the middle mouse button pastes it.
    #[cfg_attr(
        windows,
        allow(dead_code, reason = "no terminal pastes it on Windows yet")
    )]
    Primary,
}

/// How the terminals look: a font as Pango describes it, and colors as CSS
/// writes them. The palette has 16 colors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub font: String,
    pub foreground: String,
    pub background: String,
    pub palette: Vec<String>,
}

/// Access to a terminal. It does not keep the widget alive: once that is gone,
/// the process is told to end, the functions do nothing and the queries return
/// nothing. Everything, including the callbacks, happens on the main thread;
/// callbacks may run inside the call that causes them. They must not hold the
/// widget, or it would never go away.
pub trait Terminal {
    /// Starts `command`, which is not empty, in the home directory and reports
    /// whether that worked. Again only after the process before has ended. A
    /// widget that goes away may take the report with it.
    fn spawn(&self, command: &Command, on_result: Box<dyn FnOnce(Result<(), String>)>);

    /// Shows text as if the process had written it.
    fn feed(&self, bytes: &[u8]);

    /// Columns and rows.
    #[cfg_attr(not(test), expect(dead_code, reason = "for the SFTP browser"))]
    fn size(&self) -> Option<(u32, u32)>;

    /// The title set by the process.
    #[cfg_attr(not(test), expect(dead_code, reason = "only changes are used"))]
    fn title(&self) -> Option<String>;

    /// What the process claims.
    fn directory(&self) -> Option<Directory>;

    /// Copies the selected text to the clipboard.
    fn copy(&self);

    /// Sends bytes to the process as if they were typed.
    fn send(&self, bytes: &[u8]);

    /// Called with what the user types on the keyboard, as it is sent to the
    /// process. Not with pastes, with what `send` sends, or with what the
    /// terminal answers a program by itself.
    fn connect_typed(&self, f: Typed);

    /// Types text as a paste: programs that ask for it are told where it
    /// starts and ends. Nobody is asked first; see `connect_paste_wanted`.
    fn paste_text(&self, text: &str);

    /// Called when the user pastes with the mouse or the keyboard of the
    /// terminal. The terminal itself pastes nothing then.
    fn connect_paste_wanted(&self, f: Box<dyn Fn(Source)>);

    /// Marks the next place where `text` stands, towards the start of the
    /// output or its end, and scrolls there. Upper and lower case count as the
    /// same. False if there is none; an empty text ends the search.
    fn find(&self, text: &str, backward: bool) -> bool;

    fn set_look(&self, look: &Look);

    /// Called whenever what the terminal shows has changed.
    fn connect_activity(&self, f: Box<dyn Fn()>);

    /// From now on `take_output` hands out what is written.
    fn start_output(&self);

    /// The lines that were completed since the last call, as plain text; with
    /// `all` also the line that the cursor is in. None if nothing is recorded,
    /// and `all` ends the recording. Lines that a program changes after they
    /// were handed out are handed out again.
    fn take_output(&self, all: bool) -> Option<String>;

    /// What the last process that was started wrote, at most its last rows,
    /// up to the cursor, as plain text.
    fn since_start(&self, rows: usize) -> String;

    fn grab_focus(&self);

    fn connect_title_changed(&self, f: TitleChanged);

    fn connect_directory_changed(&self, f: Box<dyn Fn(Option<Directory>)>);

    /// Called when the process has ended, but not if it could not be started,
    /// with its exit code where it exited by itself (not by a signal).
    fn connect_ended(&self, f: Box<dyn Fn(Option<i32>)>);

    /// Ends the process that was started, with the processes of its group,
    /// while it runs. Once it has ended, nothing is sent: what is left of
    /// its group stays.
    fn end_process(&self);
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Terminals on Windows. VTE does not run there; a terminal of Lotse's own
//! over ConPTY follows (docs/PORTING.md). Until then a tab shows text that is
//! fed to it, and starting a program fails with a message.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{glib, pango};

use crate::i18n::gettext;
use crate::terminal::{Command, Directory, Look, Source, Terminal, TitleChanged, Typed};

struct TextTerminal {
    view: glib::WeakRef<gtk::TextView>,
    activity: RefCell<Vec<Box<dyn Fn()>>>,
}

/// Creates a terminal with this look. The widget is what a tab shows.
pub fn create_terminal(look: &Look) -> (gtk::Widget, Rc<dyn Terminal>) {
    let view = gtk::TextView::builder()
        .editable(false)
        .cursor_visible(false)
        .monospace(true)
        .wrap_mode(gtk::WrapMode::Char)
        .hexpand(true)
        .vexpand(true)
        .build();
    let scroller = gtk::ScrolledWindow::builder().child(&view).build();
    let this = Rc::new(TextTerminal {
        view: view.downgrade(),
        activity: RefCell::default(),
    });
    this.set_look(look);
    (scroller.upcast(), this)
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

impl TextTerminal {
    fn with<T>(&self, f: impl FnOnce(&gtk::TextView) -> T) -> Option<T> {
        self.view.upgrade().map(|view| f(&view))
    }

    fn text(&self) -> String {
        self.with(|view| {
            let buffer = view.buffer();
            let (start, end) = buffer.bounds();
            buffer.text(&start, &end, false).to_string()
        })
        .unwrap_or_default()
    }
}

/// Text without the control sequences of a terminal, which this view does not
/// interpret.
fn plain(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => {
                // CSI to its final byte, OSC to BEL or ST, else one character.
                match chars.next() {
                    Some('[') => {
                        for c in chars.by_ref() {
                            if ('@'..='~').contains(&c) {
                                break;
                            }
                        }
                    }
                    Some(']') => {
                        while let Some(c) = chars.next() {
                            if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                                break;
                            }
                        }
                    }
                    _ => {}
                }
            }
            '\r' => {}
            '\n' | '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

impl Terminal for TextTerminal {
    fn spawn(&self, _command: &Command, on_result: Box<dyn FnOnce(Result<(), String>)>) {
        on_result(Err(gettext(
            "Programs cannot run in a terminal on Windows yet.",
        )));
    }

    fn feed(&self, bytes: &[u8]) {
        let text = plain(bytes);
        self.with(|view| {
            let buffer = view.buffer();
            buffer.insert(&mut buffer.end_iter(), &text);
        });
        for f in self.activity.borrow().iter() {
            f();
        }
    }

    fn size(&self) -> Option<(u32, u32)> {
        self.with(|_| (80, 24))
    }

    fn title(&self) -> Option<String> {
        None
    }

    fn directory(&self) -> Option<Directory> {
        None
    }

    fn copy(&self) {
        self.with(|view| view.buffer().copy_clipboard(&view.clipboard()));
    }

    fn send(&self, _bytes: &[u8]) {}

    fn connect_typed(&self, _f: Typed) {}

    fn paste_text(&self, _text: &str) {}

    fn connect_paste_wanted(&self, _f: Box<dyn Fn(Source)>) {}

    fn find(&self, text: &str, backward: bool) -> bool {
        self.with(|view| {
            let buffer = view.buffer();
            if text.is_empty() {
                let at = buffer.iter_at_mark(&buffer.get_insert());
                buffer.select_range(&at, &at);
                return false;
            }
            let flags = gtk::TextSearchFlags::CASE_INSENSITIVE;
            let (start, end) = buffer.selection_bounds().unwrap_or_else(|| {
                let at = buffer.iter_at_mark(&buffer.get_insert());
                (at, at)
            });
            let found = if backward {
                start
                    .backward_search(text, flags, None)
                    .or_else(|| buffer.end_iter().backward_search(text, flags, None))
            } else {
                end.forward_search(text, flags, None)
                    .or_else(|| buffer.start_iter().forward_search(text, flags, None))
            };
            let Some((mut from, to)) = found else {
                return false;
            };
            buffer.select_range(&from, &to);
            view.scroll_to_iter(&mut from, 0.0, false, 0.0, 0.0);
            true
        })
        .unwrap_or(false)
    }

    fn set_look(&self, look: &Look) {
        self.with(|view| {
            let font = pango::FontDescription::from_string(&look.font);
            let css = format!(
                "textview {{ font-family: \"{}\"; font-size: {}pt; }} \
                 textview text {{ color: {}; background-color: {}; }}",
                font.family().unwrap_or_else(|| "monospace".into()),
                font.size() / pango::SCALE,
                look.foreground,
                look.background,
            );
            let provider = gtk::CssProvider::new();
            provider.load_from_string(&css);
            #[expect(deprecated, reason = "the only way to style one widget")]
            view.style_context()
                .add_provider(&provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        });
    }

    fn connect_activity(&self, f: Box<dyn Fn()>) {
        self.activity.borrow_mut().push(f);
    }

    fn start_output(&self) {}

    fn take_output(&self, _all: bool) -> Option<String> {
        None
    }

    fn since_start(&self, _rows: usize) -> String {
        self.text()
    }

    fn grab_focus(&self) {
        self.with(|view| view.grab_focus());
    }

    fn connect_title_changed(&self, _f: TitleChanged) {}

    fn connect_directory_changed(&self, _f: Box<dyn Fn(Option<Directory>)>) {}

    fn connect_ended(&self, _f: Box<dyn Fn()>) {}

    fn end_process(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_sequences_are_left_out() {
        assert_eq!(
            plain(b"a\x1b[31mred\x1b[0m\r\n\x1b]2;title\x07b\x1b]7;x\x1b\\c"),
            "ared\nbc"
        );
    }
}

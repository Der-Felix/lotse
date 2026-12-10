// SPDX-License-Identifier: GPL-3.0-or-later
//! A question with answers, as an AdwAlertDialog asks it, but with a header
//! for the "?" at the top right (GitHub issue 35): the questions of the RDP,
//! VNC and FTP connections. Its answers are named responses, as those of an
//! alert are: "response" is emitted with the name of the button pressed, or
//! with the close response when it is closed without one.

use std::cell::{Cell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

mod imp {
    use std::sync::OnceLock;

    use glib::subclass::Signal;

    use super::*;

    #[derive(Default)]
    pub struct Question {
        pub header: adw::HeaderBar,
        pub body: gtk::Label,
        /// Holds the extra child, between the text and the buttons.
        pub extra: gtk::Box,
        pub buttons: gtk::Box,
        pub help: RefCell<Option<gtk::Button>>,
        pub responses: RefCell<Vec<(String, gtk::Button)>>,
        pub close_response: RefCell<String>,
        pub default_response: RefCell<Option<String>>,
        /// A response was emitted: closing emits no other.
        pub answered: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Question {
        const NAME: &'static str = "LotseQuestion";
        type Type = super::Question;
        type ParentType = adw::Dialog;
    }

    impl ObjectImpl for Question {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    Signal::builder("response")
                        .param_types([String::static_type()])
                        .build(),
                ]
            })
        }

        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            self.body.set_wrap(true);
            self.body.set_xalign(0.0);
            self.body.set_visible(false);
            self.extra.set_orientation(gtk::Orientation::Vertical);
            self.buttons.set_orientation(gtk::Orientation::Horizontal);
            self.buttons.set_spacing(12);
            self.buttons.set_homogeneous(true);
            self.buttons.set_margin_top(12);
            let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
            content.set_margin_top(6);
            content.set_margin_bottom(18);
            content.set_margin_start(18);
            content.set_margin_end(18);
            content.append(&self.body);
            content.append(&self.extra);
            content.append(&self.buttons);
            // The answers are the buttons below: no other way to close it
            // but Escape, as with an alert.
            self.header.set_show_start_title_buttons(false);
            self.header.set_show_end_title_buttons(false);
            let view = adw::ToolbarView::new();
            view.add_top_bar(&self.header);
            view.set_content(Some(&content));
            obj.set_child(Some(&view));
            obj.set_content_width(420);
            // As an alert: never a sheet at the bottom of a small window.
            obj.set_presentation_mode(adw::DialogPresentationMode::Floating);
            obj.connect_local("response", false, |values| {
                let question = values[0].get::<super::Question>().ok()?;
                question.imp().answered.set(true);
                None
            });
        }
    }

    impl WidgetImpl for Question {}

    impl AdwDialogImpl for Question {
        fn closed(&self) {
            if !self.answered.get() {
                let response = self.close_response.borrow().clone();
                self.obj().emit_by_name::<()>("response", &[&response]);
            }
            self.parent_closed();
        }
    }
}

glib::wrapper! {
    pub struct Question(ObjectSubclass<imp::Question>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

/// How a button of an answer looks, as with an alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Plain,
    Suggested,
    Destructive,
}

impl Question {
    /// A question with this heading as its title and a "?" for the topic.
    pub fn new(heading: &str, help: crate::help::Topic) -> Self {
        let question: Self = glib::Object::builder().property("title", heading).build();
        let button = crate::help::button(help);
        question.imp().header.pack_end(&button);
        question.imp().help.replace(Some(button));
        question
    }

    pub fn heading(&self) -> Option<String> {
        Some(self.title().to_string())
    }

    pub fn body(&self) -> String {
        self.imp().body.label().to_string()
    }

    pub fn set_body(&self, text: &str) {
        let body = &self.imp().body;
        body.set_label(text);
        body.set_visible(!text.is_empty());
    }

    pub fn extra_child(&self) -> Option<gtk::Widget> {
        self.imp().extra.first_child()
    }

    pub fn set_extra_child(&self, child: Option<&impl IsA<gtk::Widget>>) {
        let extra = &self.imp().extra;
        while let Some(old) = extra.first_child() {
            extra.remove(&old);
        }
        if let Some(child) = child {
            extra.append(child);
        }
    }

    /// A button that answers with `id` and closes the question.
    pub fn add_response(&self, id: &str, label: &str) {
        let button = gtk::Button::with_mnemonic(label);
        button.set_hexpand(true);
        let name = id.to_owned();
        let weak = self.downgrade();
        button.connect_clicked(move |_| {
            if let Some(question) = weak.upgrade() {
                question.respond(&name);
            }
        });
        self.imp().buttons.append(&button);
        self.imp()
            .responses
            .borrow_mut()
            .push((id.to_owned(), button));
    }

    fn button(&self, id: &str) -> Option<gtk::Button> {
        let responses = self.imp().responses.borrow();
        let found = responses.iter().find(|(name, _)| name == id);
        found.map(|(_, button)| button.clone())
    }

    pub fn set_response_look(&self, id: &str, look: Look) {
        let Some(button) = self.button(id) else {
            return;
        };
        for class in ["suggested-action", "destructive-action"] {
            button.remove_css_class(class);
        }
        match look {
            Look::Plain => {}
            Look::Suggested => button.add_css_class("suggested-action"),
            Look::Destructive => button.add_css_class("destructive-action"),
        }
    }

    /// The button that Enter presses, in a field that activates the default.
    /// It also starts with the keyboard, as in an alert, not on the "?";
    /// a field given the focus later keeps it.
    pub fn set_default_response(&self, id: &str) {
        let button = self.button(id);
        self.set_default_widget(button.as_ref());
        self.set_focus(button.as_ref());
        self.imp().default_response.replace(Some(id.to_owned()));
    }

    pub fn default_response(&self) -> Option<String> {
        self.imp().default_response.borrow().clone()
    }

    /// The answer when the question is closed without one, with Escape or
    /// with its tab.
    pub fn set_close_response(&self, id: &str) {
        self.imp().close_response.replace(id.to_owned());
    }

    pub fn set_response_enabled(&self, id: &str, enabled: bool) {
        if let Some(button) = self.button(id) {
            button.set_sensitive(enabled);
        }
    }

    pub fn is_response_enabled(&self, id: &str) -> bool {
        self.button(id).is_some_and(|button| button.is_sensitive())
    }

    /// Answers with `id`, as its button does, and closes the question.
    pub fn respond(&self, id: &str) {
        if self.imp().answered.get() || !self.is_response_enabled(id) {
            return;
        }
        self.emit_by_name::<()>("response", &[&id]);
        self.close();
    }

    pub fn connect_response(&self, answer: impl Fn(&Self, &str) + 'static) {
        self.connect_local("response", false, move |values| {
            let question = values[0].get::<Self>().ok()?;
            let response = values[1].get::<String>().ok()?;
            answer(&question, &response);
            None
        });
    }

    /// The "?" of the question.
    #[cfg(test)]
    pub fn help_button(&self) -> Option<gtk::Button> {
        self.imp().help.borrow().clone()
    }
}

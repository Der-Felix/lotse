// SPDX-License-Identifier: GPL-3.0-or-later
//! Contents of an RDP tab: the remote image, or a message after the end.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::{gio, glib};

use super::clipboard::{self, Pending, PendingImage, RemoteContent, Source, Waiting};
use super::dialogs::{self, Login, Trust};
use super::dib;
use super::keymap;
use super::known::{self, Known, Service};
use super::profile::Profile;
use super::proto::{Button, ClipMode, Decode, MAX_SIZE, MIN_SIZE, Status, ToWorker};
use super::secret::Secret;
use super::session::{Certificate, Event, Fault, Kind, Session};
use super::view::RemoteView;

/// How long Windows takes to open Run before "logoff" is typed into it.
const RUN_OPENS: Duration = Duration::from_millis(1500);
/// How long the server has to end the session after that.
const SIGN_OUT_WAIT: Duration = Duration::from_secs(if cfg!(test) { 5 } else { 15 });
use crate::i18n::gettext;
use crate::platform::rdp::Ending;
use crate::platform::{Account, passwords, paths};
use crate::ssh_config::printable;
use crate::widgets;

/// How long the size must be unchanged before the worker hears about it.
const RESIZE_DELAY: Duration = Duration::from_millis(150);

pub struct RdpTab {
    stack: gtk::Stack,
    view: RemoteView,
    bar: Bar,
    /// Keys the server believes to be down.
    pressed: RefCell<BTreeSet<u32>>,
    /// A VNC session: keys go as keysyms, and only a password is asked for.
    vnc: Cell<bool>,
    /// Through an SSH gateway: the local port of its forwarding.
    through: Cell<Option<u16>>,
    /// Runs for "Connect again" instead of connecting at once: the way
    /// through a gateway comes first.
    on_again: RefCell<Option<Rc<dyn Fn()>>>,
    /// Of VNC: the keysym that each key held down was sent as, so that its
    /// release names the same one whatever the modifiers do meanwhile.
    keysyms: RefCell<std::collections::BTreeMap<u32, u32>>,
    buttons: RefCell<BTreeSet<u32>>,
    focused: Cell<bool>,
    /// Last position of the pointer in the image.
    position: Cell<(u32, u32)>,
    /// Rest of wheel movements below one unit.
    wheel: Cell<(f64, f64)>,
    connected: Cell<bool>,
    /// The last attempt reached the desktop, whatever happened after.
    reached: Cell<bool>,
    /// The session ended as it should, by the server or the user, without
    /// an error (GitHub issue 29).
    ended_well: Cell<bool>,
    /// "Disconnect" has asked the server to sign out (GitHub issue 45).
    signing_out: Cell<bool>,
    /// Said at the end instead of what the worker reports.
    end_note: RefCell<Option<String>>,
    clipboard: Cell<bool>,
    /// Changes of the local clipboard so far, and the one the server knows.
    changes: Cell<u64>,
    offered: Cell<Option<u64>>,
    /// The server believes that there is local text.
    text_offered: Cell<bool>,
    /// The same for a local picture.
    image_offered: Cell<bool>,
    /// The same for local files (GitHub issue 50).
    files_offered: Cell<bool>,
    /// The server got a list of local files, whose contents it can read.
    files_given: Cell<bool>,
    /// What the worker said about how it decodes.
    hardware: Cell<bool>,
    /// The attempt in which a request of the server is being answered.
    answering: Cell<Option<u32>>,
    #[cfg(test)]
    pub empty_offers: Cell<u32>,
    #[cfg(test)]
    pub offers: Cell<u32>,
    /// What the server offers, and the local changes at that time.
    remote_offer: Cell<Option<((bool, bool), u64)>>,
    pending: Pending,
    pending_image: PendingImage,
    /// What we put into the local clipboard.
    remote_text: RefCell<Option<RemoteContent>>,
    clipboard_handler: RefCell<Option<glib::SignalHandlerId>>,
    inhibiting: Cell<bool>,
    dynamic: Cell<bool>,
    size: Cell<Option<(i32, i32)>>,
    on_status: RefCell<Option<Rc<dyn Fn()>>>,
    on_fullscreen: RefCell<Option<BoolHandler>>,
    /// Whether the settings sign out on "Disconnect", for a session that
    /// does not say it for itself.
    signs_out: RefCell<Option<Rc<dyn Fn() -> bool>>>,
    message: adw::StatusPage,
    again: gtk::Button,
    profile: RefCell<Option<Profile>>,
    /// The question that is open at the moment.
    dialog: RefCell<Option<crate::question::Question>>,
    /// Host and port of the certificate accepted last.
    verified: RefCell<Option<(String, u16)>>,
    /// The keyring was asked already in this connection.
    keyring_used: Cell<bool>,
    /// The previous login was refused.
    refused: Cell<bool>,
    /// Password to be stored once it has proved to be right.
    to_store: RefCell<Option<(Account, Secret)>>,
    on_start: RefCell<Option<Rc<dyn Fn()>>>,
    /// Counts connections, so that late answers do not reach a newer one.
    attempt: Cell<u32>,
    session: RefCell<Option<Rc<Session>>>,
    /// The last error the worker reported.
    error: RefCell<Option<String>>,
    on_end: RefCell<Option<Rc<dyn Fn()>>>,
    frames: Cell<u64>,
    #[cfg(test)]
    last_signal: Cell<Option<i32>>,
}

/// How long reading the local clipboard may take.
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// Size asked for before the view has one.
const DEFAULT_SIZE: (u32, u32) = (1280, 800);

/// Ends a paste that can no longer be served, outside the current call.
fn answer_later<T: Clone + Default + 'static>(pending: &Waiting<T>) {
    let pending = pending.clone();
    glib::idle_add_local_once(move || pending.answer(T::default()));
}

/// The keysym for VNC: what the key meant when it went down, also when it
/// comes up after the modifiers changed (Shift released before "A").
fn keysym_to_send(
    held: &mut std::collections::BTreeMap<u32, u32>,
    keycode: u32,
    keysym: u32,
    pressed: bool,
) -> u32 {
    if pressed {
        held.insert(keycode, keysym);
        keysym
    } else {
        held.remove(&keycode).unwrap_or(keysym)
    }
}

/// Whether the account belongs to the host the user asked for. Only ASCII case
/// is ignored: folding Unicode would merge look-alikes into other hosts.
fn same_place(profile: &Profile, account: &Account) -> bool {
    account.host.eq_ignore_ascii_case(&profile.host) && account.port == profile.port
}

type BoolHandler = Rc<dyn Fn(bool)>;

/// The slim bar above the image.
struct Bar {
    root: gtk::Box,
    fullscreen: gtk::ToggleButton,
    scaling: gtk::ToggleButton,
    shortcuts: gtk::ToggleButton,
    delete: gtk::Button,
    disconnect: gtk::Button,
}

impl Bar {
    fn new() -> Self {
        let root = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        root.add_css_class("rdp-bar");
        let toggle = |icon: &str, label: &str, tooltip: &str, active: bool| {
            let button = widgets::toggle(icon, label);
            button.set_tooltip_text(Some(tooltip).filter(|text| !text.is_empty()));
            button.set_active(active);
            button.add_css_class("flat");
            // Clicking must not take the keyboard away from the image.
            button.set_focus_on_click(false);
            button
        };
        let push = |icon: &str, label: &str| {
            let button = widgets::button(icon, label);
            button.add_css_class("flat");
            button.set_focus_on_click(false);
            button
        };
        let fullscreen = toggle(crate::icons::FULLSCREEN, &gettext("Fullscreen"), "", false);
        let delete = push(crate::icons::LOCK, &gettext("Send Ctrl+Alt+Del"));
        let scaling = toggle(
            crate::icons::ZOOM_FIT,
            &gettext("Scaling: fit"),
            &gettext("Scale the image to the size of the tab"),
            true,
        );
        let shortcuts = toggle(
            crate::icons::KEYBOARD,
            &gettext("System shortcuts: on"),
            &gettext("Send shortcuts such as Alt+Tab or Super to the server"),
            true,
        );
        let disconnect = push(crate::icons::OFFLINE, &gettext("Disconnect"));
        for button in [
            fullscreen.upcast_ref::<gtk::Widget>(),
            delete.upcast_ref(),
            scaling.upcast_ref(),
            shortcuts.upcast_ref(),
        ] {
            root.append(button);
        }
        let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        root.append(&spacer);
        root.append(&disconnect);
        Self {
            root,
            fullscreen,
            scaling,
            shortcuts,
            delete,
            disconnect,
        }
    }
}

impl Drop for RdpTab {
    fn drop(&mut self) {
        self.close();
        if let Some(handler) = self.clipboard_handler.take() {
            self.view.clipboard().disconnect(handler);
        }
    }
}

impl RdpTab {
    pub fn new() -> Rc<Self> {
        let view = RemoteView::default();
        let message = adw::StatusPage::builder()
            .icon_name(crate::icons::OFFLINE)
            .css_classes(["compact"])
            .build();
        let again = gtk::Button::builder()
            .child(&widgets::content(
                crate::icons::REFRESH,
                &gettext("Connect again"),
            ))
            .halign(gtk::Align::Center)
            .css_classes(["pill"])
            .build();
        message.set_child(Some(&again));
        let stack = gtk::Stack::new();
        let bar = Bar::new();
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&bar.root);
        content.append(&view);
        stack.add_named(&content, Some("view"));
        stack.add_named(&message, Some("message"));
        let this = Rc::new(Self {
            stack,
            view,
            bar,
            pressed: RefCell::default(),
            vnc: Cell::new(false),
            through: Cell::new(None),
            on_again: RefCell::default(),
            keysyms: RefCell::default(),
            buttons: RefCell::default(),
            focused: Cell::new(false),
            position: Cell::default(),
            wheel: Cell::default(),
            connected: Cell::new(false),
            reached: Cell::new(false),
            signing_out: Cell::new(false),
            end_note: RefCell::default(),
            ended_well: Cell::new(false),
            clipboard: Cell::new(false),
            changes: Cell::new(0),
            offered: Cell::new(None),
            text_offered: Cell::new(false),
            image_offered: Cell::new(false),
            files_offered: Cell::new(false),
            files_given: Cell::new(false),
            hardware: Cell::new(false),
            answering: Cell::new(None),
            #[cfg(test)]
            empty_offers: Cell::new(0),
            #[cfg(test)]
            offers: Cell::new(0),
            remote_offer: Cell::new(None),
            pending: Pending::default(),
            pending_image: PendingImage::default(),
            remote_text: RefCell::default(),
            clipboard_handler: RefCell::default(),
            inhibiting: Cell::new(false),
            dynamic: Cell::new(false),
            size: Cell::new(None),
            on_status: RefCell::default(),
            on_fullscreen: RefCell::default(),
            signs_out: RefCell::default(),
            message,
            again,
            profile: RefCell::default(),
            dialog: RefCell::default(),
            verified: RefCell::default(),
            keyring_used: Cell::new(false),
            refused: Cell::new(false),
            to_store: RefCell::default(),
            on_start: RefCell::default(),
            attempt: Cell::new(0),
            session: RefCell::default(),
            error: RefCell::default(),
            on_end: RefCell::default(),
            frames: Cell::new(0),
            #[cfg(test)]
            last_signal: Cell::new(None),
        });
        this.connect_input();
        this.connect_bar();
        let weak = Rc::downgrade(&this);
        let handler = this.view.clipboard().connect_changed(move |_| {
            if let Some(this) = weak.upgrade() {
                this.changes.set(this.changes.get() + 1);
                this.forget_files();
                this.offer_clipboard();
            }
        });
        *this.clipboard_handler.borrow_mut() = Some(handler);
        let weak = Rc::downgrade(&this);
        this.stack.connect_map(move |_| {
            // Not inside the map itself.
            let weak = weak.clone();
            glib::idle_add_local_once(move || {
                let Some(this) = weak.upgrade() else { return };
                let dialog = this.dialog.borrow().clone();
                if let Some(dialog) = dialog.filter(|d| d.parent().is_none()) {
                    if this.stack.is_mapped() && this.session.borrow().is_some() {
                        dialog.present(Some(&this.stack));
                    }
                }
            });
        });
        let weak = Rc::downgrade(&this);
        this.again.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                let again = this.on_again.borrow().clone();
                if let Some(again) = again {
                    return again();
                }
                let profile = this.profile.borrow().clone();
                match profile {
                    Some(profile) if this.vnc.get() => this.connect_vnc(&profile),
                    Some(profile) => this.connect(&profile),
                    None => {}
                }
            }
        });
        this
    }

    fn connect_input(self: &Rc<Self>) {
        let keys = gtk::EventControllerKey::new();
        let weak = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, keyval, keycode, _| {
            if let Some(this) = weak.upgrade() {
                this.key(keycode, glib::translate::IntoGlib::into_glib(keyval), true);
            }
            glib::Propagation::Stop
        });
        let weak = Rc::downgrade(self);
        keys.connect_key_released(move |_, keyval, keycode, _| {
            if let Some(this) = weak.upgrade() {
                this.key(keycode, glib::translate::IntoGlib::into_glib(keyval), false);
            }
        });
        self.view.add_controller(keys);

        let focus = gtk::EventControllerFocus::new();
        let weak = Rc::downgrade(self);
        focus.connect_enter(move |_| {
            if let Some(this) = weak.upgrade() {
                this.focused.set(true);
                this.take_remote_offer();
                this.offer_clipboard();
                this.send_locks();
                this.update_shortcuts();
            }
        });
        let weak = Rc::downgrade(self);
        focus.connect_leave(move |_| {
            if let Some(this) = weak.upgrade() {
                this.focused.set(false);
                this.release_keys();
                this.update_shortcuts();
            }
        });
        self.view.add_controller(focus);
        // The window may become active only after the image got the focus.
        let weak = Rc::downgrade(self);
        self.view.connect_state_flags_changed(move |_, _| {
            if let Some(this) = weak.upgrade().filter(|t| t.in_use()) {
                this.take_remote_offer();
                this.offer_clipboard();
            }
        });

        let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
        let weak = Rc::downgrade(self);
        scroll.connect_scroll(move |controller, dx, dy| {
            if let Some(this) = weak.upgrade() {
                this.scroll(controller, dx, dy);
            }
            glib::Propagation::Stop
        });
        self.view.add_controller(scroll);

        let motion = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(self);
        motion.connect_motion(move |_, x, y| {
            if let Some(this) = weak.upgrade() {
                this.move_to(x, y);
            }
        });
        let weak = Rc::downgrade(self);
        motion.connect_enter(move |_, x, y| {
            if let Some(this) = weak.upgrade() {
                this.move_to(x, y);
            }
        });
        self.view.add_controller(motion);

        // A gesture would miss a second button pressed during the first.
        let buttons = gtk::EventControllerLegacy::new();
        let weak = Rc::downgrade(self);
        buttons.connect_event(move |_, event| {
            let pressed = match event.event_type() {
                gtk::gdk::EventType::ButtonPress => true,
                gtk::gdk::EventType::ButtonRelease => false,
                _ => return glib::Propagation::Proceed,
            };
            let button = event.downcast_ref::<gtk::gdk::ButtonEvent>();
            if let (Some(this), Some(event)) = (weak.upgrade(), button) {
                if pressed {
                    this.view.grab_focus();
                }
                this.send_button(event.button(), pressed);
            }
            glib::Propagation::Stop
        });
        self.view.add_controller(buttons);

        // A finger acts as the left button.
        let touch = gtk::GestureClick::builder().touch_only(true).build();
        let weak = Rc::downgrade(self);
        touch.connect_pressed(move |_, _, x, y| {
            if let Some(this) = weak.upgrade() {
                this.view.grab_focus();
                this.move_to(x, y);
                this.send_button(1, true);
            }
        });
        let weak = Rc::downgrade(self);
        touch.connect_released(move |_, _, _, _| {
            if let Some(this) = weak.upgrade() {
                this.send_button(1, false);
            }
        });
        let weak = Rc::downgrade(self);
        touch.connect_cancel(move |_, _| {
            if let Some(this) = weak.upgrade() {
                this.send_button(1, false);
            }
        });
        self.view.add_controller(touch);
    }

    /// Moves the remote pointer to a position in the view.
    fn move_to(&self, x: f64, y: f64) {
        if let Some((x, y)) = self.view.remote_position(x, y) {
            self.position.set((x, y));
            self.send_input(&ToWorker::MouseMove { x, y });
        }
    }

    /// Input is only for a running session: what is typed while it is being
    /// established must not be replayed into it.
    fn send_input(&self, message: &ToWorker) {
        if self.connected.get() {
            self.send(message);
        }
    }

    fn connect_bar(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.bar.delete.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                if this.vnc.get() {
                    // Control_L, Alt_L, Delete as keysyms.
                    let keys = [0xffe3, 0xffe9, 0xffff];
                    for keysym in keys {
                        this.send_input(&ToWorker::KeySym {
                            keysym,
                            pressed: true,
                        });
                    }
                    for keysym in keys.into_iter().rev() {
                        this.send_input(&ToWorker::KeySym {
                            keysym,
                            pressed: false,
                        });
                    }
                    this.grab_focus();
                    return;
                }
                // Left Ctrl, left Alt, Delete.
                let keys = [37, 64, 119];
                for keycode in keys {
                    this.send_input(&ToWorker::Key {
                        keycode,
                        pressed: true,
                    });
                }
                for keycode in keys.into_iter().rev() {
                    this.send_input(&ToWorker::Key {
                        keycode,
                        pressed: false,
                    });
                }
                this.grab_focus();
            }
        });
        let weak = Rc::downgrade(self);
        self.bar.scaling.connect_toggled(move |button| {
            let on = button.is_active();
            let text = if on {
                gettext("Scaling: fit")
            } else {
                gettext("Scaling: off")
            };
            widgets::set_text(button, &text);
            if let Some(this) = weak.upgrade() {
                this.view.set_fit(on);
            }
        });
        let weak = Rc::downgrade(self);
        self.bar.shortcuts.connect_toggled(move |button| {
            let text = if button.is_active() {
                gettext("System shortcuts: on")
            } else {
                gettext("System shortcuts: off")
            };
            widgets::set_text(button, &text);
            if let Some(this) = weak.upgrade() {
                this.update_shortcuts();
            }
        });
        let weak = Rc::downgrade(self);
        self.bar.fullscreen.connect_toggled(move |button| {
            if let Some(this) = weak.upgrade() {
                let handler = this.on_fullscreen.borrow().clone();
                if let Some(handler) = handler {
                    handler(button.is_active());
                }
            }
        });
        let weak = Rc::downgrade(self);
        self.bar.disconnect.connect_clicked(move |_| {
            if let Some(this) = weak.upgrade() {
                this.release_keys();
                let sign_out = !this.vnc.get()
                    && this.connected.get()
                    && !this.signing_out.get()
                    && this.wants_sign_out();
                if sign_out {
                    this.sign_out();
                } else {
                    // A second click while signing out: at once.
                    this.send(&ToWorker::Disconnect);
                }
            }
        });
        // A hidden tab must not keep the shortcuts of the whole desktop.
        let weak = Rc::downgrade(self);
        self.view.connect_unmap(move |_| {
            if let Some(this) = weak.upgrade() {
                this.release_keys();
                this.update_shortcuts();
            }
        });
    }

    /// What the session says, else the settings as they are now.
    fn wants_sign_out(&self) -> bool {
        let own = self.profile.borrow().as_ref().and_then(|p| p.sign_out);
        let settings = self.signs_out.borrow().clone();
        own.unwrap_or_else(|| settings.is_some_and(|settings| settings()))
    }

    /// RDP has no request of the client to sign out: Windows+R opens Run,
    /// "logoff" goes in as Unicode, whatever the layout, and Enter runs it.
    /// The server then ends the session as a logoff, a regular end. If it
    /// does not in time, the tab disconnects and says so (GitHub issue 45).
    fn sign_out(self: &Rc<Self>) {
        self.signing_out.set(true);
        self.bar.disconnect.set_tooltip_text(Some(&gettext(
            "Signing out on the server… Click again to disconnect at once",
        )));
        let attempt = self.attempt.get();
        // Super_L and R as XKB keycodes, as the rest of the input.
        let keys = [(133, true), (27, true), (27, false), (133, false)];
        for (keycode, pressed) in keys {
            self.send_input(&ToWorker::Key { keycode, pressed });
        }
        let still = move |this: &Self| this.attempt.get() == attempt && this.connected.get();
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(RUN_OPENS, move || {
            let Some(this) = weak.upgrade().filter(|this| still(this)) else {
                return;
            };
            this.send_input(&ToWorker::Type {
                text: "logoff".into(),
            });
            for pressed in [true, false] {
                this.send_input(&ToWorker::Key {
                    keycode: 36,
                    pressed,
                });
            }
        });
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(SIGN_OUT_WAIT, move || {
            let Some(this) = weak.upgrade().filter(|this| still(this)) else {
                return;
            };
            this.end_note.replace(Some(gettext(
                "The server did not sign out in time, so Lotse disconnected. The session may still run on the server.",
            )));
            this.send(&ToWorker::Disconnect);
        });
    }

    fn key(&self, keycode: u32, keysym: u32, pressed: bool) {
        if !self.connected.get() {
            return;
        }
        if pressed {
            self.pressed.borrow_mut().insert(keycode);
        } else {
            self.pressed.borrow_mut().remove(&keycode);
        }
        if !self.vnc.get() {
            if let Some(keycode) = crate::platform::rdp_keycode(keycode, pressed) {
                self.send(&ToWorker::Key { keycode, pressed });
            }
            return;
        }
        let keysym = keysym_to_send(&mut self.keysyms.borrow_mut(), keycode, keysym, pressed);
        self.send(&ToWorker::KeySym { keysym, pressed });
    }

    /// Releases keys and buttons whose releases would go elsewhere.
    fn release_keys(&self) {
        let keysyms = self.keysyms.take();
        for keycode in self.pressed.take() {
            let message = match keysyms.get(&keycode) {
                Some(keysym) if self.vnc.get() => ToWorker::KeySym {
                    keysym: *keysym,
                    pressed: false,
                },
                _ => match crate::platform::rdp_keycode(keycode, false) {
                    Some(keycode) => ToWorker::Key {
                        keycode,
                        pressed: false,
                    },
                    None => continue,
                },
            };
            self.send_input(&message);
        }
        let buttons = self.buttons.borrow().clone();
        for button in buttons {
            self.send_button(button, false);
        }
    }

    fn send_locks(&self) {
        let keyboard = self
            .view
            .display()
            .default_seat()
            .and_then(|s| s.keyboard());
        if let Some(keyboard) = keyboard {
            self.send_input(&ToWorker::Locks {
                scroll: keyboard.is_scroll_locked(),
                num: keyboard.is_num_locked(),
                caps: keyboard.is_caps_locked(),
            });
        }
    }

    /// The compositor's shortcuts go to the server while the image has the
    /// focus, if the user wants that.
    fn update_shortcuts(&self) {
        let toplevel = self
            .view
            .native()
            .and_then(|n| n.surface())
            .and_downcast::<gtk::gdk::Toplevel>();
        let Some(toplevel) = toplevel else {
            self.inhibiting.set(false);
            return;
        };
        let wanted = self.bar.shortcuts.is_active()
            && self.connected.get()
            && self.view.is_mapped()
            && self.focused.get();
        // Only undo what this tab did: there may be other RDP tabs.
        if wanted && !self.inhibiting.replace(true) {
            toplevel.inhibit_system_shortcuts(None::<&gtk::gdk::Event>);
        } else if !wanted && self.inhibiting.replace(false) {
            toplevel.restore_system_shortcuts();
        }
    }

    fn scroll(&self, controller: &gtk::EventControllerScroll, dx: f64, dy: f64) {
        // Touchpads report pixels; about 15 of them make one notch.
        let factor = match controller.unit() {
            gtk::gdk::ScrollUnit::Surface => 120.0 / 15.0,
            _ => 120.0,
        };
        let (rest_x, rest_y) = self.wheel.get();
        // GTK counts downwards, RDP upwards.
        let (x, y) = (rest_x + dx * factor, rest_y - dy * factor);
        let whole = |v: f64| v.trunc().clamp(-3600.0, 3600.0);
        self.wheel.set((x - x.trunc(), y - y.trunc()));
        // In range after the clamp.
        let (dx, dy) = (whole(x) as i16, whole(y) as i16);
        if dx != 0 || dy != 0 {
            let (x, y) = self.position.get();
            self.send_input(&ToWorker::Wheel { dx, dy, x, y });
        }
    }

    /// Runs when something the status bar shows has changed.
    pub fn connect_status(&self, handler: impl Fn() + 'static) {
        *self.on_status.borrow_mut() = Some(Rc::new(handler));
    }

    /// What the settings say about signing out, asked on "Disconnect".
    pub fn set_signs_out(&self, settings: impl Fn() -> bool + 'static) {
        *self.signs_out.borrow_mut() = Some(Rc::new(settings));
    }

    /// Runs when the user toggles fullscreen.
    pub fn connect_fullscreen(&self, handler: impl Fn(bool) + 'static) {
        *self.on_fullscreen.borrow_mut() = Some(Rc::new(handler));
    }

    /// Follows the window, which can leave fullscreen by other means.
    pub fn set_fullscreen(&self, on: bool) {
        self.bar.fullscreen.set_active(on);
    }

    /// Whether the local clipboard holds what this session put there.
    fn owns_clipboard(&self) -> bool {
        let content = self.view.clipboard().content();
        let own = self.remote_text.borrow();
        content.is_some() && content.as_ref() == own.as_ref().map(|t| t.upcast_ref())
    }

    /// Whether the user is working in this image right now.
    fn in_use(&self) -> bool {
        let window = self.view.root().and_downcast::<gtk::Window>();
        self.focused.get() && self.view.is_mapped() && window.is_some_and(|w| w.is_active())
    }

    /// Tells the server whether there is local text. Only while the image is in
    /// use: what is copied elsewhere is none of the server's business until the
    /// user turns to it.
    fn offer_clipboard(&self) {
        let news = self.offered.get() != Some(self.changes.get());
        let allowed = self.clip_mode() == ClipMode::Both;
        if !allowed || !news || !self.clipboard.get() || !self.in_use() || self.owns_clipboard() {
            return;
        }
        self.offered.set(Some(self.changes.get()));
        let local = self.view.clipboard();
        let (text, image) = (clipboard::has_text(&local), clipboard::has_image(&local));
        let files = clipboard::has_files(&local);
        let before =
            self.text_offered.get() || self.image_offered.get() || self.files_offered.get();
        // An empty offer takes the clipboard away from the server, so it is only
        // sent to take back an earlier one.
        if text || image || files || before {
            self.text_offered.set(text);
            self.image_offered.set(image);
            self.files_offered.set(files);
            #[cfg(test)]
            self.offers.set(self.offers.get() + 1);
            #[cfg(test)]
            if !text && !image && !files {
                self.empty_offers.set(self.empty_offers.get() + 1);
            }
            self.send(&ToWorker::ClipboardKinds { text, image, files });
        }
    }

    /// What the profile allows. The worker enforces it as well.
    fn clip_mode(&self) -> ClipMode {
        let profile = self.profile.borrow();
        profile.as_ref().map_or(ClipMode::Off, |p| p.clipboard)
    }

    /// Whether the server may read this from the local clipboard.
    fn may_read(&self, kind: Kind) -> bool {
        let offered = match kind {
            Kind::Text => self.text_offered.get(),
            Kind::Image => self.image_offered.get(),
        };
        self.may_pass(offered)
    }

    /// Whether the server may read what it was told of (`offered`).
    fn may_pass(&self, offered: bool) -> bool {
        self.clip_mode() == ClipMode::Both
            && offered
            && self.offered.get() == Some(self.changes.get())
            && self.in_use()
            && !self.owns_clipboard()
    }

    /// The server pastes. It only gets what it was offered, and only as long as
    /// its image is in use: checked before and after reading, which takes time.
    fn answer_clipboard(self: &Rc<Self>, kind: Kind) {
        let attempt = self.attempt.get();
        // The shim passes on one request at a time. A read for an earlier
        // session does not count.
        if self.answering.replace(Some(attempt)) == Some(attempt) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let Some(this) = weak.upgrade() else { return };
            let (mut text, mut picture) = (None, None);
            if this.may_read(kind) {
                let clipboard = this.view.clipboard();
                drop(this);
                match kind {
                    Kind::Text => {
                        let read = clipboard.read_text_future();
                        let read = glib::future_with_timeout(READ_TIMEOUT, read).await;
                        text = read.ok().and_then(Result::ok).flatten();
                    }
                    Kind::Image => {
                        let read = clipboard.read_texture_future();
                        let read = glib::future_with_timeout(READ_TIMEOUT, read).await;
                        picture = read.ok().and_then(Result::ok).flatten();
                    }
                }
            } else {
                drop(this);
            }
            let Some(this) = weak.upgrade() else { return };
            if this.answering.get() == Some(attempt) {
                this.answering.set(None);
            }
            if !this.current(attempt) {
                return;
            }
            let Some(session) = this.session.borrow().clone() else {
                return;
            };
            let allowed = this.may_read(kind);
            let picture = picture.filter(|_| allowed).and_then(|texture| {
                let width = u32::try_from(texture.width()).ok()?;
                let height = u32::try_from(texture.height()).ok()?;
                // Larger ones are not passed on.
                dib::image_size(width, height)?;
                let mut download = gtk::gdk::TextureDownloader::new(&texture);
                download.set_format(gtk::gdk::MemoryFormat::B8g8r8a8);
                let (pixels, stride) = download.download_bytes();
                Some((width, height, pixels, stride))
            });
            match picture {
                Some((width, height, pixels, stride)) => {
                    session.send_image(width, height, pixels, stride);
                }
                // Empty text means that there is nothing, of either kind.
                None => session.send_text(text.filter(|_| allowed).as_deref().unwrap_or_default()),
            }
        });
    }

    /// The server pastes files (GitHub issue 50): it gets their list, as it
    /// gets text, only if they were offered and only while its image is in
    /// use. FreeRDP reads the files in the list when the server asks.
    fn answer_files(self: &Rc<Self>) {
        let attempt = self.attempt.get();
        if self.answering.replace(Some(attempt)) == Some(attempt) {
            return;
        }
        // A list read while something else was copied is not given.
        let changes = self.changes.get();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let Some(this) = weak.upgrade() else { return };
            let mut uris = None;
            if this.may_pass(this.files_offered.get()) {
                let clipboard = this.view.clipboard();
                drop(this);
                let read = clipboard::read_files(clipboard);
                uris = glib::future_with_timeout(READ_TIMEOUT, read)
                    .await
                    .ok()
                    .flatten();
            } else {
                drop(this);
            }
            let Some(this) = weak.upgrade() else { return };
            if this.answering.get() == Some(attempt) {
                this.answering.set(None);
            }
            if !this.current(attempt) {
                return;
            }
            let Some(session) = this.session.borrow().clone() else {
                return;
            };
            let allowed = this.may_pass(this.files_offered.get()) && this.changes.get() == changes;
            let uris = uris.filter(|_| allowed).unwrap_or_default();
            this.files_given.set(!uris.is_empty());
            session.send_files(&uris);
        });
    }

    /// Something else is copied here: the server cannot read the files of
    /// before any more, whether it is in use or not.
    fn forget_files(&self) {
        if !self.files_given.replace(false) {
            return;
        }
        if let Some(session) = self.session.borrow().clone() {
            session.send_files("");
        }
    }

    /// The server has copied something.
    fn on_remote_offer(self: &Rc<Self>, text: bool, image: bool) {
        if self.clip_mode() == ClipMode::Off {
            return;
        }
        // It owns its clipboard now, so ours is not offered there any more.
        self.text_offered.set(false);
        self.image_offered.set(false);
        self.files_offered.set(false);
        self.remote_offer
            .set(Some(((text, image), self.changes.get())));
        self.take_remote_offer();
    }

    /// How a paste gets at what the server has: through the session of now, or
    /// not at all.
    fn source<T: Clone + Default + 'static>(
        self: &Rc<Self>,
        pending: &Waiting<T>,
        ask: fn(&Session),
    ) -> Source<T> {
        let weak = Rc::downgrade(self);
        let attempt = self.attempt.get();
        let waiting = pending.clone();
        Source::new(pending, move || {
            let tab = weak.upgrade().filter(|t| t.current(attempt));
            let session = tab.and_then(|t| t.session.borrow().clone());
            match session {
                Some(session) => ask(&session),
                None => answer_later(&waiting),
            }
        })
    }

    /// Takes the server's content over. A session in the background does not
    /// get hold of the local clipboard; its offer waits until the image is in
    /// use, unless something else is copied before.
    fn take_remote_offer(self: &Rc<Self>) {
        if !self.in_use() {
            return;
        }
        let Some(((text, image), changes)) = self.remote_offer.take() else {
            return;
        };
        if changes != self.changes.get() {
            return;
        }
        let clipboard = self.view.clipboard();
        if text || image {
            let text = text.then(|| self.source(&self.pending, Session::request_text));
            let image = image.then(|| self.source(&self.pending_image, Session::request_image));
            let provider = RemoteContent::new(text, image);
            *self.remote_text.borrow_mut() = Some(provider.clone());
            if clipboard.set_content(Some(&provider)).is_err() {
                self.remote_text.take();
            }
        } else if self.owns_clipboard() {
            let _ = clipboard.set_content(None::<&gtk::gdk::ContentProvider>);
        }
        // Our own change is no news for the server.
        self.offered.set(Some(self.changes.get()));
    }

    fn status_changed(&self) {
        let handler = self.on_status.borrow().clone();
        if let Some(handler) = handler {
            handler();
        }
    }

    /// `user@host`, protocol, resolution and decoding for the status bar.
    pub fn details(&self) -> Option<(String, String)> {
        let label = self.profile.borrow().as_ref()?.label();
        if self.vnc.get() {
            let mut parts = vec![gettext("VNC · not encrypted")];
            if let Some((width, height)) = self.size.get().filter(|_| self.connected.get()) {
                parts.push(format!("{width} × {height}"));
                parts.push(gettext("Clipboard: text"));
            }
            return Some((label, parts.join("     ")));
        }
        if !self.connected.get() {
            return Some((label, "RDP".to_owned()));
        }
        let mut parts = vec!["RDP · NLA".to_owned()];
        if let Some((width, height)) = self.size.get() {
            let size = format!("{width} × {height}");
            parts.push(if self.dynamic.get() {
                format!("{size} · {}", gettext("dynamic"))
            } else {
                size
            });
        }
        match self.clip_mode() {
            ClipMode::Off => parts.push(gettext("Clipboard: off")),
            _ if !self.clipboard.get() => {}
            ClipMode::FromServer => parts.push(gettext("Clipboard: from server only")),
            ClipMode::Both => parts.push(gettext("Clipboard: text and pictures")),
        }
        // What the worker set up, not what the profile asks for. FreeRDP does
        // not tell if its hardware decoder gives up later.
        let wanted = self.profile.borrow().as_ref().map(|p| p.decode);
        parts.push(match (self.hardware.get(), wanted) {
            (true, _) => gettext("GPU decoding (H.264)"),
            (false, Some(Decode::Gpu)) => gettext("CPU decoding (GPU not available)"),
            (false, _) => gettext("CPU decoding"),
        });
        Some((label, parts.join("     ")))
    }

    fn send(&self, message: &ToWorker) {
        let session = self.session.borrow().clone();
        if let Some(session) = session {
            session.send(message);
        }
    }

    fn send_button(&self, number: u32, pressed: bool) {
        let button = match number {
            1 => Button::Left,
            2 => Button::Middle,
            3 => Button::Right,
            8 => Button::Back,
            9 => Button::Forward,
            _ => return,
        };
        // Releases only for what the server believes to be down.
        let changed = if pressed {
            self.connected.get() && self.buttons.borrow_mut().insert(number)
        } else {
            self.buttons.borrow_mut().remove(&number)
        };
        if changed {
            let (x, y) = self.position.get();
            self.send_input(&ToWorker::MouseButton {
                button,
                pressed,
                x,
                y,
            });
        }
    }

    pub fn widget(&self) -> &gtk::Stack {
        &self.stack
    }

    pub fn grab_focus(&self) {
        self.view.grab_focus();
    }

    /// Runs when the worker has ended, for whatever reason.
    pub fn connect_end(&self, handler: impl Fn() + 'static) {
        *self.on_end.borrow_mut() = Some(Rc::new(handler));
    }

    /// Runs when a connection starts (again).
    pub fn connect_start(&self, handler: impl Fn() + 'static) {
        *self.on_start.borrow_mut() = Some(Rc::new(handler));
    }

    /// Connects through an SSH gateway from now on: to this port on
    /// 127.0.0.1, where its forwarding starts. The certificate and the
    /// password stay those of the host of the profile.
    pub fn set_through(&self, port: Option<u16>) {
        self.through.set(port);
    }

    /// What "Connect again" does instead of connecting at once.
    pub fn connect_again(&self, handler: impl Fn() + 'static) {
        *self.on_again.borrow_mut() = Some(Rc::new(handler));
    }

    /// The profile that the tab is for, before anything connects; kind VNC
    /// or RDP.
    pub fn remember(&self, profile: &Profile, vnc: bool) {
        *self.profile.borrow_mut() = Some(profile.clone());
        self.vnc.set(vnc);
    }

    /// Shows the login to the SSH gateway, a terminal, instead of the desktop.
    pub fn show_login(&self, widget: &gtk::Widget) {
        if let Some(old) = self.stack.child_by_name("login") {
            self.stack.remove(&old);
        }
        self.stack.add_named(widget, Some("login"));
        self.stack.set_visible_child_name("login");
    }

    /// Ends the tab with a reason, before or instead of a connection.
    pub fn fail(&self, text: &str) {
        self.show_end(text);
    }

    pub fn is_vnc(&self) -> bool {
        self.vnc.get()
    }

    /// Whether the last attempt reached the desktop.
    pub fn reached(&self) -> bool {
        self.reached.get()
    }

    /// The desktop was reached and the session then ended without an error.
    pub fn ended_well(&self) -> bool {
        self.reached.get() && self.ended_well.get()
    }

    /// Gives the end of the session a better reason than the worker had.
    pub fn explain_end(&self, text: &str) {
        if self.stack.visible_child_name().as_deref() == Some("message") {
            self.message
                .set_description(Some(&glib::markup_escape_text(text)));
        }
    }

    /// Connects to a VNC server. `profile` gives name, host and port; the
    /// rest of it is not used.
    pub fn connect_vnc(self: &Rc<Self>, profile: &Profile) {
        self.vnc.set(true);
        let (width, height) = self.prepare(profile);
        // No certificate: the password is asked for the host as it is named.
        *self.verified.borrow_mut() = Some((profile.host.clone(), profile.port));
        let (host, port) = match self.through.get() {
            Some(local) => ("127.0.0.1".to_owned(), local),
            None => (profile.host.clone(), profile.port),
        };
        let message = ToWorker::ConnectVnc {
            host,
            port,
            width,
            height,
        };
        if let Some(session) = self.start() {
            session.send(&message);
        }
    }

    /// What a new connection starts with; the size to ask for.
    fn prepare(self: &Rc<Self>, profile: &Profile) -> (u32, u32) {
        *self.profile.borrow_mut() = Some(profile.clone());
        self.attempt.set(self.attempt.get() + 1);
        self.end_note.take();
        self.reached.set(false);
        self.ended_well.set(false);
        self.verified.take();
        self.to_store.take();
        self.error.take();
        self.keyring_used.set(false);
        self.stack.set_visible_child_name("view");
        let handler = self.on_start.borrow().clone();
        if let Some(handler) = handler {
            handler();
        }
        let (width, height) = self.view.device_size();
        let range = MIN_SIZE..=MAX_SIZE;
        if range.contains(&width) && range.contains(&height) {
            (width & !1, height)
        } else {
            DEFAULT_SIZE
        }
    }

    pub fn connect(self: &Rc<Self>, profile: &Profile) {
        self.vnc.set(false);
        let (width, height) = self.prepare(profile);
        let (host, port) = match self.through.get() {
            Some(local) => ("127.0.0.1".to_owned(), local),
            None => (profile.host.clone(), profile.port),
        };
        let through = self.through.get().map(|_| ToWorker::Through {
            name: profile.host.clone(),
            port: profile.port,
        });
        let message = ToWorker::Connect {
            host,
            port,
            user: profile.user.clone(),
            domain: profile.domain.clone(),
            width,
            height,
            scale: self.scale(),
            layout: match profile.layout {
                0 => self.keyboard_layout(),
                layout => layout,
            },
            clipboard: profile.clipboard,
            decode: profile.decode,
        };
        if let Some(session) = self.start() {
            if let Some(through) = &through {
                session.send(through);
            }
            session.send(&message);
        }
    }

    fn scale(&self) -> u32 {
        u32::try_from(self.view.scale_factor()).unwrap_or(1) * 100
    }

    fn keyboard_layout(&self) -> u32 {
        let keyboard = self
            .view
            .display()
            .default_seat()
            .and_then(|s| s.keyboard());
        let name = keyboard.and_then(|keyboard| {
            let index = usize::try_from(keyboard.active_layout_index()).unwrap_or(0);
            keyboard.layout_names().get(index).map(|n| n.to_string())
        });
        let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty());
        keymap::windows_layout(&name.unwrap_or_default(), &locale.unwrap_or_default())
    }

    /// Whether answers for this attempt are still wanted.
    fn current(&self, attempt: u32) -> bool {
        self.attempt.get() == attempt && self.session.borrow().is_some()
    }

    fn show_dialog(&self, dialog: crate::question::Question) {
        // In a background tab it waits until the tab is shown, so that it does
        // not take the keyboard away from another one.
        if self.stack.is_mapped() {
            dialog.present(Some(&self.stack));
        }
        *self.dialog.borrow_mut() = Some(dialog);
    }

    fn close_dialog(&self) {
        // Not borrowed during the call, which emits the "cancel" response.
        if let Some(dialog) = self.dialog.take() {
            dialog.force_close();
        }
    }

    fn ask_certificate(self: &Rc<Self>, question: &Certificate) {
        let attempt = self.attempt.get();
        let question = question.clone();
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let (dir, q) = (paths().config(), question.clone());
            let known =
                gio::spawn_blocking(move || known::check(&dir, &q.host, q.port, &q.fingerprint))
                    .await
                    .unwrap_or_else(|_| Err(gettext("internal error")));
            let Some(this) = weak.upgrade().filter(|t| t.current(attempt)) else {
                return;
            };
            match known {
                Ok(Known::Same) => this.accept(&question),
                Ok(known) => {
                    let weak = Rc::downgrade(&this);
                    let asked = question.clone();
                    let dialog = dialogs::certificate(
                        &question,
                        &known,
                        crate::help::CERTIFICATES,
                        move |trust| {
                            if let Some(this) = weak.upgrade().filter(|t| t.current(attempt)) {
                                this.dialog.take();
                                this.on_trust(&asked, trust);
                            }
                        },
                    );
                    this.show_dialog(dialog);
                }
                // Without the list, a changed certificate would look new.
                Err(err) => {
                    this.fail_with(
                        &gettext("The list of trusted certificates cannot be read: {reason}")
                            .replace("{reason}", &err),
                    );
                }
            }
        });
    }

    fn accept(&self, question: &Certificate) {
        *self.verified.borrow_mut() = Some((question.host.clone(), question.port));
        self.send(&ToWorker::CertificateAnswer { accept: true });
    }

    fn on_trust(self: &Rc<Self>, question: &Certificate, trust: Trust) {
        match trust {
            Trust::No => {
                *self.error.borrow_mut() = Some(gettext("The certificate was not accepted."));
                self.send(&ToWorker::CertificateAnswer { accept: false });
            }
            Trust::Once => self.accept(question),
            Trust::Always => {
                let attempt = self.attempt.get();
                let question = question.clone();
                let weak = Rc::downgrade(self);
                glib::spawn_future_local(async move {
                    let (dir, q) = (paths().config(), question.clone());
                    let stored = gio::spawn_blocking(move || {
                        // Two tabs may finish at the same time.
                        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
                        let _guard = LOCK.lock();
                        known::trust(&dir, &q.host, q.port, &q.fingerprint)
                    })
                    .await
                    .unwrap_or_else(|_| Err(gettext("internal error")));
                    let Some(this) = weak.upgrade().filter(|t| t.current(attempt)) else {
                        return;
                    };
                    match stored {
                        Ok(()) => this.accept(&question),
                        Err(err) => this.fail_with(
                            &gettext("The certificate could not be stored: {reason}")
                                .replace("{reason}", &err),
                        ),
                    }
                });
            }
        }
    }

    /// Ends the connection with a message of our own.
    fn fail_with(&self, text: &str) {
        *self.error.borrow_mut() = Some(text.to_owned());
        self.send(&ToWorker::Disconnect);
    }

    /// A stored password is only used for the host of the profile and once per
    /// connection: a server may redirect the client to another host.
    fn ask_credentials(self: &Rc<Self>, user: &str, domain: &str) {
        let attempt = self.attempt.get();
        let (user, domain) = (user.to_owned(), domain.to_owned());
        let verified = self.verified.borrow().clone();
        let profile = self.profile.borrow().clone();
        let (Some((host, port)), Some(profile)) = (verified, profile) else {
            // NLA without a certificate that was checked: never.
            self.send(&ToWorker::NoCredentials);
            return;
        };
        let vnc = self.vnc.get();
        let account = Account {
            service: if vnc { Service::Vnc } else { Service::Rdp },
            host,
            port,
            user,
            domain,
        };
        // Through a gateway the name may be one that other desktops have as
        // well, behind other gateways (decision 259).
        let usable = same_place(&profile, &account)
            && self.through.get().is_none()
            && (!account.user.is_empty() || vnc)
            && !self.refused.get()
            && !self.keyring_used.replace(true);
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let mut stored = None;
            if usable {
                let account = account.clone();
                stored = gio::spawn_blocking(move || passwords().lookup(&account))
                    .await
                    .unwrap_or(None);
            }
            let Some(this) = weak.upgrade().filter(|t| t.current(attempt)) else {
                return;
            };
            if let Some(password) = stored.filter(|p| !p.is_empty()) {
                this.send(&ToWorker::Credentials {
                    user: account.user,
                    domain: account.domain,
                    password,
                });
                return;
            }
            // After a redirection, the server chose the name.
            let place = printable(&format!("{}:{}", account.host, account.port)).replace('\n', " ");
            let (user, domain) = (account.user.clone(), account.domain.clone());
            let failed = this.refused.get();
            // VNC asks for a password only.
            let (user_row, domain_row) = if this.vnc.get() {
                (None, None)
            } else {
                (Some(user.as_str()), Some(domain.as_str()))
            };
            let can_save = this.through.get().is_none();
            let help = if this.vnc.get() {
                crate::help::VNC
            } else {
                crate::help::PASSWORDS
            };
            let dialog = dialogs::login(
                &place,
                user_row,
                domain_row,
                failed,
                can_save,
                help,
                move |login| {
                    if let Some(this) = weak.upgrade().filter(|t| t.current(attempt)) {
                        this.dialog.take();
                        this.on_login(account, login);
                    }
                },
            );
            this.show_dialog(dialog);
        });
    }

    fn on_login(&self, account: Account, login: Option<Login>) {
        let Some(login) = login else {
            *self.error.borrow_mut() = Some(gettext("The login was cancelled."));
            self.send(&ToWorker::NoCredentials);
            return;
        };
        // The next connection finds the password under this user.
        if let Some(profile) = &mut *self.profile.borrow_mut() {
            if same_place(profile, &account) {
                profile.user.clone_from(&login.user);
                profile.domain.clone_from(&login.domain);
            }
        }
        // Replaces what an earlier question of this connection left there.
        let save = login.save && self.through.get().is_none();
        *self.to_store.borrow_mut() = save.then(|| {
            let account = Account {
                user: login.user.clone(),
                domain: login.domain.clone(),
                ..account.clone()
            };
            (account, login.password.clone())
        });
        self.send(&ToWorker::Credentials {
            user: login.user,
            domain: login.domain,
            password: login.password,
        });
    }

    fn on_connected(&self) {
        self.connected.set(true);
        self.reached.set(true);
        self.send_locks();
        self.update_shortcuts();
        self.status_changed();
        self.refused.set(false);
        self.error.take();
        if let Some((account, password)) = self.to_store.take() {
            glib::spawn_future_local(async move {
                let stored = gio::spawn_blocking(move || passwords().store(&account, &password));
                if !matches!(stored.await, Ok(true)) {
                    glib::g_warning!("lotse", "the password could not be stored in the keyring");
                }
            });
        }
    }

    /// Starts a worker that shows the test pattern.
    pub fn start_test(self: &Rc<Self>) {
        if let Some(session) = self.start() {
            session.send(&ToWorker::StartTest {
                width: 640,
                height: 480,
            });
        }
    }

    fn start(self: &Rc<Self>) -> Option<Rc<Session>> {
        // Nothing of an earlier connection may reach this one, or the reverse.
        self.close();
        let attempt = self.attempt.get();
        let weak = Rc::downgrade(self);
        let started = Session::start(move |event| {
            if let Some(this) = weak.upgrade().filter(|t| t.attempt.get() == attempt) {
                this.on_event(event);
            }
        });
        match started {
            Ok(session) => {
                *self.session.borrow_mut() = Some(session.clone());
                self.connect_resize(&session);
                Some(session)
            }
            Err(err) => {
                let text = gettext("The RDP worker could not be started: {reason}");
                self.show_end(&text.replace("{reason}", &err.to_string()));
                None
            }
        }
    }

    /// Passes on the view's size once it has been stable for a moment.
    fn connect_resize(&self, session: &Rc<Session>) {
        let session = Rc::downgrade(session);
        let timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::default();
        let view = self.view.downgrade();
        self.view.connect_size(move |width, height| {
            let range = MIN_SIZE..=MAX_SIZE;
            if !range.contains(&width) || !range.contains(&height) {
                return;
            }
            if let Some(source) = timer.take() {
                source.remove();
            }
            let session = session.clone();
            let slot = timer.clone();
            let factor = view.upgrade().map_or(1, |v| v.scale_factor());
            let scale = u32::try_from(factor).unwrap_or(1) * 100;
            let source = glib::timeout_add_local_once(RESIZE_DELAY, move || {
                slot.take();
                if let Some(session) = session.upgrade() {
                    session.send(&ToWorker::Resize {
                        width,
                        height,
                        scale,
                    });
                }
            });
            *timer.borrow_mut() = Some(source);
        });
    }

    /// Ends the session without a message, because the tab goes away.
    pub fn close(&self) {
        self.to_store.take();
        self.release_keys();
        self.end_clipboard();
        self.connected.set(false);
        self.update_shortcuts();
        if let Some(session) = self.session.take() {
            session.close();
        }
        self.close_dialog();
    }

    fn on_event(self: &Rc<Self>, event: &Event) {
        match event {
            Event::Frame(texture) => {
                self.frames.set(self.frames.get() + 1);
                self.view.set_texture(Some(texture));
                let size = Some((texture.width(), texture.height()));
                if self.size.replace(size) != size {
                    self.status_changed();
                }
            }
            Event::Error(text) => {
                // Our own message says more than FreeRDP's.
                let mut error = self.error.borrow_mut();
                if error.is_none() {
                    *error = Some(text.clone());
                }
            }
            Event::Status(Status::Disconnected) => {}
            Event::Status(Status::Connecting) => {}
            Event::Status(Status::Connected) => self.on_connected(),
            Event::Certificate(question) => self.ask_certificate(question),
            Event::NeedCredentials { user, domain } => self.ask_credentials(user, domain),
            Event::Dynamic(on) => {
                self.dynamic.set(*on);
                // The window may have changed while connecting.
                let (width, height) = self.view.device_size();
                let range = MIN_SIZE..=MAX_SIZE;
                if *on && range.contains(&width) && range.contains(&height) {
                    self.send(&ToWorker::Resize {
                        width,
                        height,
                        scale: self.scale(),
                    });
                }
                self.status_changed();
            }
            Event::LogonFailed => {
                self.refused.set(true);
                *self.error.borrow_mut() = Some(gettext("The server refused the login."));
            }
            Event::ClipboardReady => {
                self.clipboard.set(true);
                // A new server knows of nothing yet.
                self.text_offered.set(false);
                self.image_offered.set(false);
                self.files_offered.set(false);
                self.files_given.set(false);
                self.offered.set(None);
                self.offer_clipboard();
                self.status_changed();
            }
            Event::ClipboardOffer { text, image } => self.on_remote_offer(*text, *image),
            Event::ClipboardText(text) => {
                self.pending.answer(text.as_str().into());
            }
            Event::ClipboardImage(png) => self.pending_image.answer(png.clone()),
            Event::ClipboardRequest => self.answer_clipboard(Kind::Text),
            Event::ClipboardImageRequest => self.answer_clipboard(Kind::Image),
            Event::ClipboardFilesRequest => self.answer_files(),
            Event::Decoding(hardware) => {
                self.hardware.set(*hardware);
                self.status_changed();
            }
            Event::Ended { ending, fault } => {
                #[cfg(test)]
                self.last_signal.set(ending.signal());
                self.session.take();
                self.to_store.take();
                self.close_dialog();
                let error = self.error.take();
                let well = fault.is_none() && error.is_none() && matches!(ending, Ending::Exited);
                self.ended_well.set(well);
                let text = match (ending, error) {
                    _ if fault.is_some() => match fault {
                        Some(Fault::Resources) => gettext("Not enough memory or descriptors."),
                        Some(Fault::Stuck) => gettext("The RDP worker stopped responding."),
                        _ => gettext("The RDP worker sent invalid data and was stopped."),
                    },
                    (_, Some(error)) => error,
                    (
                        Ending::Crashed {
                            signal: Some(signal),
                        },
                        None,
                    ) => gettext("The RDP worker crashed (signal {number}).")
                        .replace("{number}", &signal.to_string()),
                    (Ending::Crashed { signal: None }, None) => gettext("The RDP worker crashed."),
                    (Ending::Exited, None) => gettext("The connection has ended."),
                };
                self.show_end(&text);
            }
        }
    }

    /// Without a session the remote text is gone.
    fn end_clipboard(&self) {
        self.clipboard.set(false);
        self.offered.set(None);
        self.text_offered.set(false);
        self.image_offered.set(false);
        self.files_offered.set(false);
        self.files_given.set(false);
        self.remote_offer.set(None);
        answer_later(&self.pending);
        answer_later(&self.pending_image);
        if self.owns_clipboard() {
            let nothing = None::<&gtk::gdk::ContentProvider>;
            let _ = self.view.clipboard().set_content(nothing);
        }
        self.remote_text.take();
    }

    /// Back to the state before a connection.
    fn reset(&self) {
        if self.signing_out.replace(false) {
            self.bar
                .disconnect
                .set_tooltip_text(Some(&gettext("Disconnect")));
        }
        self.pressed.take();
        self.buttons.take();
        self.position.take();
        self.wheel.take();
        self.end_clipboard();
        self.connected.set(false);
        self.dynamic.set(false);
        self.hardware.set(false);
        self.size.set(None);
        self.update_shortcuts();
        // Also tells the window, through the toggled signal.
        self.bar.fullscreen.set_active(false);
        self.status_changed();
    }

    fn show_end(&self, text: &str) {
        let note = self.end_note.take();
        let text = note.as_deref().unwrap_or(text);
        self.reset();
        self.view.set_texture(None);
        self.again.set_visible(self.profile.borrow().is_some());
        self.message.set_title(&gettext("Session ended"));
        self.message
            .set_description(Some(&glib::markup_escape_text(text)));
        self.stack.set_visible_child_name("message");
        let handler = self.on_end.borrow().clone();
        if let Some(handler) = handler {
            handler();
        }
    }

    #[cfg(test)]
    pub fn owns_remote(&self) -> bool {
        self.owns_clipboard()
    }

    #[cfg(test)]
    pub fn frames(&self) -> u64 {
        self.frames.get()
    }

    #[cfg(test)]
    pub fn worker_pid(&self) -> Option<i32> {
        self.session.borrow().as_ref().map(|s| s.pid())
    }

    #[cfg(test)]
    pub fn texture_size(&self) -> Option<(i32, i32)> {
        self.view.texture().map(|t| (t.width(), t.height()))
    }

    #[cfg(test)]
    pub fn message_text(&self) -> Option<String> {
        (self.stack.visible_child_name().as_deref() == Some("message"))
            .then(|| self.message.description().unwrap_or_default().to_string())
    }

    #[cfg(test)]
    pub fn last_signal(&self) -> Option<i32> {
        self.last_signal.get()
    }

    #[cfg(test)]
    pub fn press(&self, what: &str) {
        match what {
            "fullscreen" => self.bar.fullscreen.emit_clicked(),
            "delete" => self.bar.delete.emit_clicked(),
            "scaling" => self.bar.scaling.emit_clicked(),
            "shortcuts" => self.bar.shortcuts.emit_clicked(),
            "again" => self.again.emit_clicked(),
            _ => self.bar.disconnect.emit_clicked(),
        }
    }

    #[cfg(test)]
    pub fn inhibits_shortcuts(&self) -> bool {
        self.inhibiting.get()
    }

    #[cfg(test)]
    pub fn device_size(&self) -> (u32, u32) {
        self.view.device_size()
    }

    #[cfg(test)]
    pub fn profile_mode(&self) -> Option<ClipMode> {
        self.profile.borrow().as_ref().map(|p| p.clipboard)
    }

    /// Past all checks of the tab, as a faulty tab would.
    #[cfg(test)]
    pub fn send_raw(&self, message: &ToWorker) {
        self.send(message);
    }

    #[cfg(test)]
    pub fn tap(&self, keycode: u32) {
        self.key(keycode, 0, true);
        self.key(keycode, 0, false);
    }

    /// A key as GTK reports it: its keycode and what it means (keysym).
    #[cfg(test)]
    pub fn press_key(&self, keycode: u32, keysym: u32, pressed: bool) {
        self.key(keycode, keysym, pressed);
    }

    #[cfg(test)]
    pub fn test_input(&self) {
        // Letter, the key next to Shift, Right, AltGr, Pause, a key without code.
        for keycode in [38, 94, 114, 108, 127, 101] {
            self.key(keycode, 0, true);
            self.key(keycode, 0, false);
        }
        self.position.set((11, 22));
        self.send_input(&ToWorker::MouseMove { x: 11, y: 22 });
        self.send_button(8, true);
        self.send_input(&ToWorker::Wheel {
            dx: 0,
            dy: -120,
            x: 5,
            y: 6,
        });
        // Two notches of 240 each, in both directions.
        self.send_input(&ToWorker::Wheel {
            dx: 240,
            dy: 480,
            x: 5,
            y: 6,
        });
        // Held when the focus goes away.
        self.key(50, 0, true);
        self.send_button(1, true);
        self.release_keys();
    }

    #[cfg(test)]
    pub fn dialog(&self) -> Option<crate::question::Question> {
        self.dialog.borrow().clone()
    }

    #[cfg(test)]
    pub fn texture(&self) -> Option<gtk::gdk::Texture> {
        self.view.texture()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vnc_key_comes_up_as_it_went_down() {
        let mut held = std::collections::BTreeMap::new();
        let (shift, a) = (50, 38);
        assert_eq!(keysym_to_send(&mut held, shift, 0xffe1, true), 0xffe1);
        assert_eq!(keysym_to_send(&mut held, a, 0x41, true), 0x41);
        assert_eq!(keysym_to_send(&mut held, shift, 0xffe1, false), 0xffe1);
        // GTK reports "a" now that Shift is up; the server gets "A" back.
        assert_eq!(keysym_to_send(&mut held, a, 0x61, false), 0x41);
        assert!(held.is_empty());
        // A release without a press is passed on as it is.
        assert_eq!(keysym_to_send(&mut held, a, 0x61, false), 0x61);
    }

    #[test]
    fn passwords_belong_to_one_host() {
        let profile = Profile {
            host: "srv-k".into(),
            port: 3389,
            ..Profile::default()
        };
        let fits = |host: &str, port: u16| {
            let account = Account {
                service: Service::Rdp,
                host: host.into(),
                port,
                user: String::new(),
                domain: String::new(),
            };
            same_place(&profile, &account)
        };
        assert!(fits("srv-k", 3389) && fits("SRV-K", 3389));
        // The Kelvin sign, another port, the final dot.
        assert!(!fits("srv-\u{212a}", 3389) && !fits("srv-k", 3390) && !fits("srv-k.", 3389));
    }
}

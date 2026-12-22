// SPDX-License-Identifier: GPL-3.0-or-later
//! The remote clipboard as a local one: text and pictures are fetched from the
//! server when somebody pastes them.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};

/// How long a paste waits for the server.
pub const TIMEOUT: Duration = Duration::from_secs(10);
const TEXT: [&str; 2] = ["text/plain;charset=utf-8", "text/plain"];
const PNG: &str = "image/png";

/// Pastes that wait for the server's answer. They share one request.
pub struct Waiting<T>(Rc<WaitingState<T>>);

/// Text; empty if there is none.
pub type Pending = Waiting<Rc<str>>;
/// A picture as PNG, if there is one.
pub type PendingImage = Waiting<Option<glib::Bytes>>;

struct WaitingState<T> {
    /// Grows with each answer (or timeout).
    round: Cell<u64>,
    waiting: Cell<bool>,
    value: RefCell<T>,
    wakers: RefCell<Vec<Waker>>,
}

impl<T> Clone for Waiting<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Default> Default for Waiting<T> {
    fn default() -> Self {
        Self(Rc::new(WaitingState {
            round: Cell::new(0),
            waiting: Cell::new(false),
            value: RefCell::default(),
            wakers: RefCell::default(),
        }))
    }
}

impl<T: Clone + Default + 'static> Waiting<T> {
    /// Delivers the answer, if anybody waits for one.
    pub fn answer(&self, value: T) {
        if !self.0.waiting.replace(false) {
            return;
        }
        *self.0.value.borrow_mut() = value;
        self.0.round.set(self.0.round.get() + 1);
        for waker in self.0.wakers.take() {
            waker.wake();
        }
    }

    /// Waits for the next answer; `request` runs unless one is on its way.
    fn wait(&self, request: &dyn Fn()) -> impl Future<Output = T> + use<T> {
        let round = self.0.round.get();
        if !self.0.waiting.replace(true) {
            request();
            let this = self.clone();
            glib::timeout_add_local_once(TIMEOUT, move || {
                if this.0.round.get() == round {
                    this.answer(T::default());
                }
            });
        }
        let state = self.0.clone();
        std::future::poll_fn(move |context: &mut Context| {
            if state.round.get() == round {
                state.wakers.borrow_mut().push(context.waker().clone());
                return Poll::Pending;
            }
            Poll::Ready(state.value.borrow().clone())
        })
    }
}

type Request = Rc<dyn Fn()>;

/// One kind of content: who waits for it, and how the server is asked.
pub struct Source<T> {
    pub pending: Waiting<T>,
    pub request: Request,
}

impl<T> Source<T> {
    pub fn new(pending: &Waiting<T>, request: impl Fn() + 'static) -> Self {
        Self {
            pending: pending.clone(),
            request: Rc::new(request),
        }
    }
}

impl<T: Clone + Default + 'static> Source<T> {
    fn fetch(&self) -> impl Future<Output = T> + use<T> {
        let request = self.request.clone();
        self.pending.wait(&move || request())
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct RemoteContent {
        pub text: RefCell<Option<Source<Rc<str>>>>,
        pub image: RefCell<Option<Source<Option<glib::Bytes>>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RemoteContent {
        const NAME: &'static str = "LotseRemoteContent";
        type Type = super::RemoteContent;
        type ParentType = gdk::ContentProvider;
    }

    impl ObjectImpl for RemoteContent {}

    impl ContentProviderImpl for RemoteContent {
        fn formats(&self) -> gdk::ContentFormats {
            let mut types = Vec::new();
            if self.text.borrow().is_some() {
                types.extend(TEXT);
            }
            if self.image.borrow().is_some() {
                types.push(PNG);
            }
            gdk::ContentFormats::new(&types)
        }

        fn write_mime_type_future(
            &self,
            mime_type: &str,
            stream: &gio::OutputStream,
            io_priority: glib::Priority,
        ) -> Pin<Box<dyn Future<Output = Result<(), glib::Error>> + 'static>> {
            let nothing = || glib::Error::new(gio::IOErrorEnum::NotFound, "nothing to paste");
            let image = (mime_type == PNG).then(|| self.image.borrow().as_ref().map(Source::fetch));
            let text = TEXT.contains(&mime_type);
            let text = text.then(|| self.text.borrow().as_ref().map(Source::fetch));
            let stream = stream.clone();
            Box::pin(async move {
                let bytes = match (image.flatten(), text.flatten()) {
                    (Some(image), _) => image.await.ok_or_else(nothing)?,
                    (None, Some(text)) => glib::Bytes::from(text.await.as_bytes()),
                    (None, None) => return Err(nothing()),
                };
                match stream.write_all_future(bytes, io_priority).await {
                    Ok((_, _, None)) => Ok(()),
                    Ok((_, _, Some(err))) | Err((_, err)) => Err(err),
                }
            })
        }
    }
}

glib::wrapper! {
    pub struct RemoteContent(ObjectSubclass<imp::RemoteContent>)
        @extends gdk::ContentProvider;
}

impl RemoteContent {
    /// What the server offers. Nothing is fetched before somebody pastes.
    pub fn new(text: Option<Source<Rc<str>>>, image: Option<Source<Option<glib::Bytes>>>) -> Self {
        let this: Self = glib::Object::new();
        *this.imp().text.borrow_mut() = text;
        *this.imp().image.borrow_mut() = image;
        this
    }
}

/// Whether a clipboard holds text. Says nothing about the text itself.
pub fn has_text(clipboard: &gdk::Clipboard) -> bool {
    let formats = clipboard.formats();
    formats.contains_type(glib::types::Type::STRING)
        || formats.contain_mime_type("text/plain;charset=utf-8")
        || formats.contain_mime_type("text/plain")
}

/// Whether a clipboard holds a picture. Says nothing about the picture itself.
pub fn has_image(clipboard: &gdk::Clipboard) -> bool {
    let formats = clipboard.formats();
    formats.contains_type(gdk::Texture::static_type()) || formats.contain_mime_type(PNG)
}

/// Whether a clipboard holds files, which an RDP server can paste (GitHub
/// issue 50). Not on Windows yet: FreeRDP takes the files from a list of
/// file URIs, and how it reads those of Windows (with a drive letter) has
/// not been tried.
pub fn has_files(clipboard: &gdk::Clipboard) -> bool {
    if cfg!(windows) {
        return false;
    }
    let formats = clipboard.formats();
    formats.contains_type(gdk::FileList::static_type())
        || formats.contain_mime_type("text/uri-list")
}

/// The files of a clipboard as a text/uri-list: the file URIs of those on
/// this computer, each in a line of its own. `None` if there are none.
pub async fn read_files(clipboard: gdk::Clipboard) -> Option<String> {
    let value = clipboard
        .read_value_future(gdk::FileList::static_type(), glib::Priority::DEFAULT)
        .await
        .ok()?;
    let list = value.get::<gdk::FileList>().ok()?;
    uri_list(&list.files())
}

/// File URIs of local files with an absolute path, ended by CR LF as
/// text/uri-list asks; others (of a server, of a portal without a path) are
/// left out. `None` if none is left.
pub fn uri_list(files: &[gtk::gio::File]) -> Option<String> {
    let local = files
        .iter()
        .filter(|file| file.path().is_some_and(|path| path.is_absolute()));
    let mut list = String::new();
    for file in local {
        list.push_str(&file.uri());
        list.push_str("\r\n");
    }
    (!list.is_empty()).then_some(list)
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use gtk::gio;

    /// Not on Windows, where these paths are not absolute and Lotse lists no
    /// files yet (`has_files`).
    #[cfg(unix)]
    #[test]
    fn only_local_files_are_listed() {
        let files = [
            gio::File::for_path("/home/me/a b.txt"),
            gio::File::for_uri("sftp://host/etc/passwd"),
            gio::File::for_path("/home/me/ä"),
        ];
        let list = super::uri_list(&files).expect("list");
        assert_eq!(
            list,
            "file:///home/me/a%20b.txt\r\nfile:///home/me/%C3%A4\r\n"
        );
        assert_eq!(super::uri_list(&files[1..2]), None);
        assert_eq!(super::uri_list(&[]), None);
    }
}

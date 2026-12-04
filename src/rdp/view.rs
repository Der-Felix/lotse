// SPDX-License-Identifier: GPL-3.0-or-later
//! Widget that shows the remote image.

use std::cell::{Cell, RefCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk};

/// Where the remote image is drawn inside the widget.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Places an image of `image` pixels in a widget of `area` logical pixels.
/// With `fit` it is scaled to the area keeping its proportions, otherwise one
/// image pixel is one device pixel. The image is centered in both cases.
pub fn place(area: (f32, f32), image: (f32, f32), scale: f32, fit: bool) -> Placement {
    let factor = if fit {
        (area.0 / image.0).min(area.1 / image.1)
    } else {
        1.0 / scale
    };
    let (width, height) = (image.0 * factor, image.1 * factor);
    Placement {
        x: ((area.0 - width) / 2.0).max(0.0).floor(),
        y: ((area.1 - height) / 2.0).max(0.0).floor(),
        width,
        height,
    }
}

/// Remote coordinates for a widget position, clamped to the image.
pub fn to_remote(at: (f64, f64), place: Placement, image: (i32, i32)) -> (u32, u32) {
    let map = |pos: f64, start: f32, length: f32, size: i32| {
        let value = (pos - f64::from(start)) * f64::from(size) / f64::from(length.max(1.0));
        let max = f64::from((size - 1).max(0));
        // In range after the clamp, so the conversion cannot truncate.
        value.floor().clamp(0.0, max) as u32
    };
    (
        map(at.0, place.x, place.width, image.0),
        map(at.1, place.y, place.height, image.1),
    )
}

mod imp {
    use super::*;

    type SizeHandler = Box<dyn Fn(u32, u32)>;

    #[derive(Default)]
    pub struct RemoteView {
        pub texture: RefCell<Option<gdk::Texture>>,
        pub fit: Cell<bool>,
        pub last: Cell<(i32, i32, i32)>,
        pub on_size: RefCell<Option<SizeHandler>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RemoteView {
        const NAME: &'static str = "LotseRemoteView";
        type Type = super::RemoteView;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for RemoteView {
        fn constructed(&self) {
            self.parent_constructed();
            self.fit.set(true);
            let obj = self.obj();
            obj.set_focusable(true);
            obj.set_hexpand(true);
            obj.set_vexpand(true);
            obj.set_overflow(gtk::Overflow::Hidden);
        }
    }

    impl WidgetImpl for RemoteView {
        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let scale = self.obj().scale_factor();
            // GTK allocates far more often than the size changes.
            if self.last.replace((width, height, scale)) == (width, height, scale) {
                return;
            }
            let pixels = |v: i32| u32::try_from(v * scale).unwrap_or(0);
            if let Some(handler) = &*self.on_size.borrow() {
                handler(pixels(width), pixels(height));
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            if let (Some(texture), Some(place)) = (&*self.texture.borrow(), obj.placement()) {
                let bounds = graphene::Rect::new(place.x, place.y, place.width, place.height);
                snapshot.append_scaled_texture(texture, gsk::ScalingFilter::Linear, &bounds);
            }
        }
    }
}

glib::wrapper! {
    pub struct RemoteView(ObjectSubclass<imp::RemoteView>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for RemoteView {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl RemoteView {
    pub fn set_texture(&self, texture: Option<&gdk::Texture>) {
        self.imp().texture.replace(texture.cloned());
        self.queue_draw();
    }

    pub fn texture(&self) -> Option<gdk::Texture> {
        self.imp().texture.borrow().clone()
    }

    /// Runs with the size in device pixels whenever the widget is laid out.
    pub fn connect_size(&self, handler: impl Fn(u32, u32) + 'static) {
        self.imp().on_size.replace(Some(Box::new(handler)));
    }

    /// Whether the image is scaled to the size of the widget.
    pub fn set_fit(&self, fit: bool) {
        self.imp().fit.set(fit);
        self.queue_draw();
    }

    /// Size in device pixels.
    pub fn device_size(&self) -> (u32, u32) {
        let pixels = |v: i32| u32::try_from(v * self.scale_factor()).unwrap_or(0);
        (pixels(self.width()), pixels(self.height()))
    }

    /// Remote coordinates of a position in the widget.
    pub fn remote_position(&self, x: f64, y: f64) -> Option<(u32, u32)> {
        let texture = self.texture()?;
        let size = (texture.width(), texture.height());
        Some(to_remote((x, y), self.placement()?, size))
    }

    pub fn placement(&self) -> Option<Placement> {
        let texture = self.texture()?;
        let float = |v: i32| v as f32;
        Some(place(
            (float(self.width()), float(self.height())),
            (float(texture.width()), float(texture.height())),
            float(self.scale_factor()),
            self.imp().fit.get(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fitting_keeps_proportions() {
        let p = place((1000.0, 500.0), (500.0, 500.0), 1.0, true);
        assert_eq!((p.x, p.y, p.width, p.height), (250.0, 0.0, 500.0, 500.0));
        let p = place((1000.0, 500.0), (4000.0, 1000.0), 2.0, true);
        assert_eq!((p.x, p.y, p.width, p.height), (0.0, 125.0, 1000.0, 250.0));
    }

    #[test]
    fn unscaled_uses_device_pixels() {
        let p = place((1000.0, 500.0), (800.0, 600.0), 2.0, false);
        assert_eq!((p.x, p.y, p.width, p.height), (300.0, 100.0, 400.0, 300.0));
        // Larger than the widget: starts at the top left corner.
        let p = place((100.0, 100.0), (800.0, 600.0), 1.0, false);
        assert_eq!((p.x, p.y), (0.0, 0.0));
    }

    #[test]
    fn positions_are_mapped_and_clamped() {
        let p = place((1000.0, 500.0), (500.0, 250.0), 1.0, true);
        assert_eq!(to_remote((999.0, 499.0), p, (500, 250)), (499, 249));
        assert_eq!(to_remote((-5.0, 9999.0), p, (500, 250)), (0, 249));
        let p = place((1000.0, 500.0), (500.0, 500.0), 1.0, true);
        assert_eq!(to_remote((250.0, 0.0), p, (500, 500)), (0, 0));
        assert_eq!(to_remote((251.0, 1.0), p, (500, 500)), (1, 1));
    }
}

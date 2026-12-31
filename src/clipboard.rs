use gtk::{cairo::ImageSurface, gdk, glib, prelude::*};
use std::cell::RefCell;

// The hold belongs to the clipboard, independently of any capture window.
pub fn track(app: &gtk::Application) {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let app = app.downgrade();
    let hold = RefCell::new(None);
    display.clipboard().connect_changed(move |cb| {
        let mut h = hold.borrow_mut();
        if !cb.is_local() {
            h.take();
        } else if h.is_none() {
            *h = app.upgrade().map(|a| a.hold())
        }
    });
}

pub fn publish(view: &gtk::DrawingArea, mut image: ImageSurface) -> Result<gdk::Texture, String> {
    let (w, h, stride) = (image.width(), image.height(), image.stride() as usize);
    let bytes = glib::Bytes::from_owned(image.data().map_err(|e| e.to_string())?.to_vec());
    let texture = gdk::MemoryTexture::new(
        w,
        h,
        gdk::MemoryFormat::B8g8r8a8Premultiplied,
        &bytes,
        stride,
    );
    let texture = texture.upcast::<gdk::Texture>();
    let content = gdk::ContentProvider::for_value(&texture.to_value());
    view.clipboard()
        .set_content(Some(&content))
        .map_err(|e| e.to_string())?;
    Ok(texture)
}

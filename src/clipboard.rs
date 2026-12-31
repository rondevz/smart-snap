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

fn texture_bytes(image: &mut ImageSurface) -> Result<glib::Bytes, String> {
    let opaque = image.format() == gtk::cairo::Format::Rgb24;
    let mut bytes = image.data().map_err(|e| e.to_string())?.to_vec();
    // On our little-endian X11 path, RGB24 is BGRX. The unused byte can be
    // zero, but the clipboard's BGRA texture requires explicit opacity.
    if opaque {
        for pixel in bytes.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
    }
    Ok(glib::Bytes::from_owned(bytes))
}

pub fn publish(mut image: ImageSurface) -> Result<gdk::Texture, String> {
    let (w, h, stride) = (image.width(), image.height(), image.stride() as usize);
    let bytes = texture_bytes(&mut image)?;
    let texture = gdk::MemoryTexture::new(
        w,
        h,
        gdk::MemoryFormat::B8g8r8a8Premultiplied,
        &bytes,
        stride,
    );
    let texture = texture.upcast::<gdk::Texture>();
    let content = gdk::ContentProvider::for_value(&texture.to_value());
    gdk::Display::default()
        .ok_or("No display")?
        .clipboard()
        .set_content(Some(&content))
        .map_err(|e| e.to_string())?;
    Ok(texture)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::cairo::Format;

    #[test]
    fn x11_padding_is_never_used_as_alpha() {
        let data = vec![10, 20, 30, 0, 40, 50, 60, 127, 70, 80, 90, 255];
        let mut image = ImageSurface::create_for_data(data, Format::Rgb24, 3, 1, 12).unwrap();
        assert_eq!(
            texture_bytes(&mut image).unwrap().as_ref(),
            &[10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255]
        );
    }

    #[test]
    fn editor_alpha_is_preserved() {
        let data = vec![10, 20, 30, 127];
        let mut image = ImageSurface::create_for_data(data, Format::ARgb32, 1, 1, 4).unwrap();
        assert_eq!(
            texture_bytes(&mut image).unwrap().as_ref(),
            &[10, 20, 30, 127]
        );
    }
}

use crate::selection::{Point, Rect};
use gtk::{
    cairo::{Context, ImageSurface},
    gdk, glib,
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

struct Editor {
    image: ImageSurface,
    crop: Option<Rect>,
    start: Option<Point>,
    preview: Option<Rect>,
}
impl Editor {
    fn new(image: ImageSurface) -> Self {
        Self {
            image,
            crop: None,
            start: None,
            preview: None,
        }
    }
    fn drag(&mut self, dx: f64, dy: f64, size: (i32, i32)) {
        if let Some((x, y)) = self.start {
            let p = (x + dx, y + dy);
            self.preview = Rect::drag((x, y), p, size);
        }
    }
    fn finish_selection(&mut self) {
        if let Some(r) = self.preview.take() {
            self.crop = Some(r);
        }
    }
    fn compose(&self, c: &Context, r: Rect) -> Result<(), gtk::cairo::Error> {
        c.set_source_surface(&self.image, -f64::from(r.x), -f64::from(r.y))?;
        c.paint()
    }
    fn draw(&self, c: &Context) -> Result<(), gtk::cairo::Error> {
        c.set_source_surface(&self.image, 0., 0.)?;
        c.paint()?;
        c.set_source_rgba(0.02, 0.04, 0.1, 0.48);
        c.paint()?;
        if let Some(Rect { x, y, w, h }) = self.preview.or(self.crop) {
            c.rectangle(x.into(), y.into(), w.into(), h.into());
            c.save()?;
            c.clip();
            c.translate(x.into(), y.into());
            if self.preview.is_some() {
                c.set_source_surface(&self.image, -f64::from(x), -f64::from(y))?;
                c.paint()?;
            } else {
                self.compose(c, Rect { x, y, w, h })?;
            }
            c.restore()?;
            c.rectangle(x.into(), y.into(), w.into(), h.into());
            c.set_source_rgb(1., 1., 1.);
            c.set_line_width(1.);
            c.stroke()?;
            let label = format!("{w} × {h}");
            let tx = (x as f64).min((self.image.width() - 150) as f64);
            let ty = if y > 32 { y - 30 } else { y + 3 } as f64;
            c.set_source_rgba(0.05, 0.06, 0.1, 0.95);
            c.rectangle(tx, ty, 145., 26.);
            c.fill()?;
            c.set_source_rgb(1., 1., 1.);
            c.move_to(tx + 9., ty + 18.);
            c.set_font_size(15.);
            c.show_text(&label)?;
        }
        Ok(())
    }
}

fn monitors(view: &gtk::DrawingArea) -> Vec<(gdk::Rectangle, i32)> {
    let list = view.display().monitors();
    (0..list.n_items())
        .filter_map(|i| list.item(i)?.downcast::<gdk::Monitor>().ok())
        .map(|m| (m.geometry(), m.scale_factor()))
        .collect()
}

pub fn install(
    window: &gtk::ApplicationWindow,
    image: ImageSurface,
    watch: crate::capture::Layout,
) -> Result<(), String> {
    let view = gtk::DrawingArea::new();
    let layout = monitors(&view);
    let size = (image.width(), image.height());
    if layout.is_empty()
        || layout.iter().any(|(m, s)| {
            *s != 1
                || m.x() < 0
                || m.y() < 0
                || m.x() + m.width() > size.0
                || m.y() + m.height() > size.1
        })
    {
        return Err("Unsupported monitor layout. Use 100% scaling on X11.".into());
    }
    let weak = window.downgrade();
    let watch = Rc::new(watch);
    let screens = watch.monitors.clone();
    if screens.is_empty() || watch.changed() {
        return Err("Display configuration changed. Capture again.".into());
    }
    let v = view.downgrade();
    glib::timeout_add_local(std::time::Duration::from_millis(300), move || {
        let Some(view) = v.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let v = &view;
        if watch.changed()
            || monitors(v) != layout
            || (v.width() > 0 && (v.width(), v.height()) != size)
        {
            if let Some(w) = weak.upgrade() {
                eprintln!(
                    "Display layout changed or could not span the desktop. Please recapture."
                );
                let note = gtk::gio::Notification::new("Display layout changed. Please recapture.");
                if let Some(a) = w.application() {
                    a.send_notification(None, &note)
                }
                w.close();
            }
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
    let state = Rc::new(RefCell::new(Editor::new(image)));
    let s = state.clone();
    view.set_draw_func(move |_, c, _, _| {
        if let Err(e) = s.borrow().draw(c) {
            eprintln!("{e}")
        }
    });
    view.set_cursor_from_name(Some("crosshair"));
    let gesture = gtk::GestureDrag::new();
    let s = state.clone();
    gesture.connect_drag_begin(move |g, x, y| {
        let mut e = s.borrow_mut();
        e.start = Some((x, y));
        g.widget().unwrap().queue_draw();
    });
    let s = state.clone();
    gesture.connect_drag_update(move |g, dx, dy| {
        s.borrow_mut().drag(dx, dy, size);
        g.widget().unwrap().queue_draw();
    });
    gesture.connect_drag_end(move |g, dx, dy| {
        let mut e = state.borrow_mut();
        e.drag(dx, dy, size);
        e.start = None;
        e.finish_selection();
        g.widget().unwrap().queue_draw();
    });
    view.add_controller(gesture);
    window.set_child(Some(&view));
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use gtk::cairo::Format;
    #[test]
    fn empty_reselection_preserves_the_previous_crop() {
        let mut e = Editor::new(ImageSurface::create(Format::Rgb24, 20, 20).unwrap());
        e.crop = Rect::drag((1., 1.), (11., 11.), (20, 20));
        e.start = Some((4., 4.));
        e.drag(0., 0., (20, 20));
        e.finish_selection();
        assert_eq!(e.crop.unwrap().w, 10);
    }
}

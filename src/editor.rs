mod pulse;
use crate::selection::{Point, Rect};
use gtk::{
    cairo::{Context, ImageSurface},
    gdk, glib,
    prelude::*,
};
use pulse::{Dock, button};
use std::{cell::RefCell, rc::Rc};

use crate::marks::{COLORS, Marks};
#[derive(PartialEq, Clone, Copy)]
enum Tool {
    Select,
    Arrow,
    Text,
}
#[derive(Clone, PartialEq)]
struct Snapshot {
    crop: Option<Rect>,
    items: Vec<crate::marks::Mark>,
}
struct Editor {
    history: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    tool: Tool,
    marks: Marks,
    image: ImageSurface,
    crop: Option<Rect>,
    start: Option<Point>,
    resize_anchor: Option<Point>,
    copy_on_release: bool,
    preview: Option<Rect>,
}
impl Editor {
    fn new(image: ImageSurface) -> Self {
        Self {
            image,
            history: vec![],
            redo: vec![],
            tool: Tool::Select,
            marks: Marks::default(),
            crop: None,
            start: None,
            resize_anchor: None,
            copy_on_release: false,
            preview: None,
        }
    }
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            crop: self.crop,
            items: self.marks.items.clone(),
        }
    }
    fn record(&mut self) {
        if self.crop.is_some()
            && self
                .history
                .last()
                .is_none_or(|s| s.crop != self.crop || s.items != self.marks.items)
        {
            self.history.push(self.snapshot());
            self.redo.clear()
        }
    }
    fn commit(&mut self) {
        if self.marks.drafting {
            self.marks.commit();
            self.record();
        }
    }
    fn travel(&mut self, forward: bool) {
        if forward {
            let Some(next) = self.redo.pop() else { return };
            self.history.push(next);
        } else if self.history.len() > 1 {
            self.redo.push(self.history.pop().unwrap());
        } else {
            return;
        }
        let current = self.history.last().unwrap();
        self.crop = current.crop;
        self.marks.restore(&current.items);
        self.tool = Tool::Arrow;
    }
    fn begin(&mut self, p: Point) {
        if let Some(r) = self.crop {
            if let Some((corner, anchor)) = r.handle(p) {
                self.start = Some(corner);
                self.resize_anchor = Some(anchor);
                return;
            }
            if self.tool != Tool::Select && r.contains(p) {
                self.marks.begin(r.local(p));
            }
        }
        self.start = Some(p);
    }
    fn starts_selection(&self, start: Point) -> bool {
        self.tool == Tool::Select || self.crop.is_none_or(|r| !r.contains(start))
    }
    fn drag(&mut self, dx: f64, dy: f64, size: (i32, i32)) {
        if let Some((x, y)) = self.start {
            let p = (x + dx, y + dy);
            if let Some(anchor) = self.resize_anchor {
                self.preview = Rect::drag(anchor, p, size);
            } else if self.starts_selection((x, y)) {
                self.preview = Rect::drag((x, y), p, size);
            } else if let Some(r) = self.crop
                && (self.tool != Tool::Text || self.marks.moving())
            {
                self.marks.drag(r.local(p))
            }
        }
    }
    fn take_drag_copy(&mut self, dx: f64, dy: f64, size: (i32, i32)) -> bool {
        if !std::mem::take(&mut self.copy_on_release) {
            return false;
        }
        let Some(start) = self.start else {
            return false;
        };
        // An empty replacement must never copy the previous crop.
        if self.resize_anchor.is_some() || self.starts_selection(start) {
            let anchor = self.resize_anchor.unwrap_or(start);
            Rect::drag(anchor, (start.0 + dx, start.1 + dy), size).is_some()
        } else {
            self.crop.is_some()
        }
    }
    fn end_drag(&mut self, dx: f64, dy: f64, size: (i32, i32)) -> Option<(String, Point, Rect)> {
        self.drag(dx, dy, size);
        let start = self.start.take()?;
        let selecting = self.resize_anchor.is_some() || self.starts_selection(start);
        if selecting {
            self.finish_selection();
        }
        let r = self.crop?;
        self.marks.finish();
        self.record();
        if !selecting && self.tool == Tool::Text && dx.hypot(dy) < 3. {
            return self
                .marks
                .edit(r.local(start))
                .map(|value| (value, start, r));
        }
        None
    }
    fn resize_crop(&mut self, new: Rect) {
        if let Some(old) = self.crop {
            for mark in &mut self.marks.items {
                mark.at.0 += (old.x - new.x) as f64;
                mark.at.1 += (old.y - new.y) as f64;
            }
        }
        self.crop = Some(new);
    }
    fn finish_selection(&mut self) {
        if self.resize_anchor.take().is_some() {
            if let Some(new) = self.preview.take() {
                self.resize_crop(new);
            }
            return;
        }
        if let Some(r) = self.preview.take() {
            self.crop = Some(r);
            self.marks = Marks::default();

            self.tool = Tool::Arrow
        }
    }
    fn compose(&self, c: &Context, r: Rect) -> Result<(), gtk::cairo::Error> {
        c.set_source_surface(&self.image, -f64::from(r.x), -f64::from(r.y))?;
        c.paint()?;
        self.marks.draw(c)
    }
    fn render(&self) -> Result<ImageSurface, String> {
        let r = self.crop.ok_or("Select an area first")?;
        let out = ImageSurface::create(gtk::cairo::Format::ARgb32, r.w, r.h)
            .map_err(|e| e.to_string())?;
        let c = Context::new(&out).map_err(|e| e.to_string())?;
        self.compose(&c, r).map_err(|e| e.to_string())?;
        Ok(out)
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
                if let Some(old) = self.crop.filter(|_| self.resize_anchor.is_some()) {
                    c.translate((old.x - x) as f64, (old.y - y) as f64);
                    self.marks.draw(c)?;
                }
            } else {
                self.compose(c, Rect { x, y, w, h })?;
                self.marks.handles(c)?;
            }
            c.restore()?;
            c.rectangle(x.into(), y.into(), w.into(), h.into());
            c.set_source_rgb(0.85, 1., 0.43);
            c.set_line_width(1.5);
            c.stroke()?;
            for (u, v) in (Rect { x, y, w, h }).corners() {
                c.rectangle(u - 4., v - 4., 8., 8.);
                c.fill()?
            }
            let label = format!("{w} × {h}");
            c.select_font_face(
                "monospace",
                gtk::cairo::FontSlant::Normal,
                gtk::cairo::FontWeight::Bold,
            );
            c.set_font_size(12.);
            let width = c.text_extents(&label)?.x_advance() + 20.;
            let tx = (x as f64)
                .min(self.image.width() as f64 - width - 6.)
                .max(5.);
            let ty = if y >= 40 { y - 38 } else { y + 10 } as f64;
            c.new_sub_path();
            for (i, (u, v)) in [
                (tx + width - 7., ty + 7.),
                (tx + width - 7., ty + 19.),
                (tx + 7., ty + 19.),
                (tx + 7., ty + 7.),
            ]
            .into_iter()
            .enumerate()
            {
                let a = i as f64 * std::f64::consts::FRAC_PI_2;
                c.arc(u, v, 7., a - std::f64::consts::FRAC_PI_2, a);
            }
            c.close_path();
            c.fill()?;
            c.set_source_rgb(0.08, 0.08, 0.13);
            c.move_to(tx + 10., ty + 17.);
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

pub fn install_style() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let css = gtk::CssProvider::new();
    css.load_from_data(include_str!("toolbar.css"));
    gtk::style_context_add_provider_for_display(
        &display,
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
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
    let check = watch.clone();
    let pointer = watch.clone();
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
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&view));
    let dock = Rc::new(Dock::new(&overlay));
    let bar = &dock.tools;
    let state = Rc::new(RefCell::new(Editor::new(image)));
    let select = button(bar, "Select", "Select a new region (S)");
    let arrow = button(bar, "Arrow", "Draw or move an arrow (A)");
    let text = button(bar, "Text", "Add or edit text (T)");
    let entry = gtk::Entry::builder()
        .placeholder_text("Type a note · Enter")
        .width_request(230)
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .visible(false)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label(
        "Annotation text. Press Enter to finish",
    )]);
    overlay.add_overlay(&entry);
    let v = view.downgrade();
    let s = state.clone();
    entry.connect_changed(move |field| {
        s.borrow_mut().marks.type_text(&field.text());
        if let Some(v) = v.upgrade() {
            v.queue_draw()
        }
    });
    let end_text = {
        let field = entry.downgrade();
        let s = state.clone();
        move || {
            s.borrow_mut().commit();
            if let Some(f) = field.upgrade() {
                f.set_visible(false)
            }
        }
    };

    let divider = || bar.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    divider();
    let color_button = button(bar, "", "Color and size");
    color_button.add_css_class("ink");
    let measure = button(bar, "", "Size");
    measure.add_css_class("measure");
    divider();
    let back = button(&dock.panel, "Back", "Back to tools");
    let palette = pulse::palette(&dock.panel);
    dock.panel
        .append(&gtk::Separator::new(gtk::Orientation::Vertical));
    let sizes = [0, 1, 2].map(|_| button(&dock.panel, "", "Size"));
    let undo = button(bar, "Undo", "Undo (Ctrl+Z)");
    let redo = button(bar, "Redo", "Redo (Ctrl+Shift+Z)");
    divider();
    let copy = button(bar, "Copy", "Copy (Ctrl+C)");

    let refresh = {
        let color = color_button.downgrade();
        let size = measure.downgrade();
        let stack = dock.stack.downgrade();
        let choices = sizes.each_ref().map(|b| b.downgrade());
        let dots = palette.each_ref().map(|b| b.downgrade());
        let u = undo.downgrade();
        let d = redo.downgrade();
        let a = arrow.downgrade();
        let t = text.downgrade();
        let b = select.downgrade();
        let v = view.downgrade();
        move |e: &Editor| {
            if let Some(btn) = u.upgrade() {
                btn.set_sensitive(e.history.len() > 1 || e.marks.drafting)
            }
            if let Some(btn) = d.upgrade() {
                btn.set_sensitive(!e.redo.is_empty())
            }
            let text = e.marks.text_context(e.tool == Tool::Text);
            let ink = e.marks.ink();
            if let Some(b) = color.upgrade() {
                pulse::indicator(&b, ink)
            }
            if let Some(b) = size.upgrade() {
                pulse::measure_button(&b, text, e.marks.size(text))
            }
            if let Some(stack) = stack.upgrade() {
                for i in 0..COLORS.len() {
                    let name = format!("ink-{i}");
                    if i == ink {
                        stack.add_css_class(&name)
                    } else {
                        stack.remove_css_class(&name)
                    }
                }
            }
            for (i, b) in choices.iter().enumerate() {
                if let Some(btn) = b.upgrade() {
                    pulse::size_choice(&btn, text, i, e.marks.size(text) == i)
                }
            }
            for (i, b) in dots.iter().enumerate() {
                if let Some(btn) = b.upgrade() {
                    pulse::active(&btn, i == e.marks.ink())
                }
            }
            for (button, t) in [(&a, Tool::Arrow), (&t, Tool::Text), (&b, Tool::Select)] {
                if let Some(btn) = button.upgrade() {
                    pulse::tool_state(&btn, e.tool == t, ink);
                }
            }
            if let Some(v) = v.upgrade() {
                v.queue_draw()
            }
        }
    };
    let end = end_text.clone();
    let update = refresh.clone();
    let s = state.clone();
    entry.connect_activate(move |_| {
        end();
        update(&s.borrow())
    });
    let show_tools = {
        let weak = Rc::downgrade(&dock);
        move || {
            if let Some(d) = weak.upgrade() {
                d.stack.set_visible_child(&d.tools);
            }
        }
    };
    let weak = Rc::downgrade(&dock);
    let end = end_text.clone();
    color_button.connect_clicked(move |_| {
        end();
        if let Some(d) = weak.upgrade() {
            d.stack.set_visible_child(&d.panel);
        }
    });
    let show = show_tools.clone();
    back.connect_clicked(move |_| show());
    let adjust = {
        let s = state.clone();
        let update = refresh.clone();
        let end = end_text.clone();
        let show = show_tools.clone();
        move |direction: i32| {
            end();
            let mut e = s.borrow_mut();
            let text = e.marks.text_context(e.tool == Tool::Text);
            let i = e.marks.size(text);
            let next = if direction == 0 {
                (i + 1) % 3
            } else {
                (i as i32 + direction).clamp(0, 2) as usize
            };
            e.marks.resize(text, next);
            e.record();
            show();
            update(&e);
        }
    };
    let cycle = adjust.clone();
    measure.connect_clicked(move |_| cycle(0));
    let wheel = gtk::EventControllerScroll::new(
        gtk::EventControllerScrollFlags::VERTICAL | gtk::EventControllerScrollFlags::DISCRETE,
    );
    wheel.connect_scroll(move |_, _, dy| {
        if dy != 0. {
            adjust(if dy < 0. { 1 } else { -1 });
        }
        glib::Propagation::Stop
    });
    dock.stack.add_controller(wheel);
    for (btn, tool) in [
        (&select, Tool::Select),
        (&arrow, Tool::Arrow),
        (&text, Tool::Text),
    ] {
        let s = state.clone();
        let update = refresh.clone();
        let end = end_text.clone();
        let show = show_tools.clone();
        btn.connect_clicked(move |_| {
            end();
            show();
            let mut e = s.borrow_mut();
            if e.start.is_none() && e.crop.is_some() {
                e.marks.deselect();
                e.tool = tool;
                update(&e)
            }
        });
    }
    for (btn, forward) in [(&undo, false), (&redo, true)] {
        let s = state.clone();
        let update = refresh.clone();
        let end = end_text.clone();
        let weak = Rc::downgrade(&dock);
        let screens = screens.clone();
        btn.connect_clicked(move |_| {
            if s.borrow().start.is_some() {
                return;
            }
            end();
            let mut e = s.borrow_mut();
            e.travel(forward);
            if let (Some(dock), Some(r)) = (weak.upgrade(), e.crop) {
                dock.position(&screens, r)
            }
            update(&e)
        });
    }
    for (i, color) in palette.iter().chain(sizes.iter()).enumerate() {
        let s = state.clone();
        let update = refresh.clone();
        let end = end_text.clone();
        let show = show_tools.clone();
        color.connect_clicked(move |_| {
            show();
            end();
            let mut e = s.borrow_mut();
            if i < COLORS.len() {
                e.marks.color(i)
            } else {
                let text = e.marks.text_context(e.tool == Tool::Text);
                e.marks.resize(text, i - COLORS.len())
            }
            e.record();
            update(&e)
        });
    }
    let s = state.clone();
    let weak = window.downgrade();

    let end = end_text.clone();
    copy.connect_clicked(move |button| {
        end();
        let Some(w) = weak.upgrade() else {
            return;
        };
        let Some(area) = s.borrow().crop else { return };
        if check.changed() || s.borrow().start.is_some() {
            return;
        }
        match s.borrow().render().and_then(crate::clipboard::publish) {
            Ok(texture) => {
                if let Some(app) = w.application() {
                    crate::screenshots::save(app, texture, area);
                }
                w.close();
            }
            Err(e) => {
                eprintln!("{e}");
                button.set_label("Retry");
                button.update_property(&[gtk::accessible::Property::Label("Retry copy (Ctrl+C)")]);
                button.set_tooltip_text(Some(&e));
            }
        }
    });
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let field = entry.downgrade();
    let s = state.clone();
    let copy_after_drag = copy.clone();
    let monitor_dock = Rc::downgrade(&dock);
    let update = refresh.clone();
    let end = end_text.clone();
    keys.connect_key_pressed(move |_, key, _, mods| {
        if mods.contains(gdk::ModifierType::CONTROL_MASK) && key.to_lower() == gdk::Key::c {
            if s.borrow().start.is_some() {
                s.borrow_mut().copy_on_release = true;
            } else {
                copy.emit_clicked()
            }
        } else if mods.contains(gdk::ModifierType::CONTROL_MASK) && key.to_lower() == gdk::Key::z {
            if mods.contains(gdk::ModifierType::SHIFT_MASK) {
                redo.emit_clicked()
            } else {
                undo.emit_clicked()
            }
        } else if field
            .upgrade()
            .is_some_and(|f| f.has_focus() || f.focus_child().is_some())
            || mods.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK)
        {
            return glib::Propagation::Proceed;
        } else if key.to_lower() == gdk::Key::f {
            if s.borrow().start.is_none()
                && let Ok(r) = pointer.under_pointer()
                && let Some(dock) = monitor_dock.upgrade()
            {
                end();
                let mut e = s.borrow_mut();
                e.resize_crop(r);
                if e.tool == Tool::Select {
                    e.tool = Tool::Arrow;
                }
                e.record();
                dock.position(&pointer.monitors, r);
                update(&e);
            }
        } else if key == gdk::Key::t {
            text.emit_clicked()
        } else if key == gdk::Key::a {
            arrow.emit_clicked()
        } else if key == gdk::Key::s {
            select.emit_clicked()
        } else {
            return glib::Propagation::Proceed;
        }
        glib::Propagation::Stop
    });
    window.add_controller(keys);
    let s = state.clone();
    view.set_draw_func(move |_, c, _, _| {
        if let Err(e) = s.borrow().draw(c) {
            eprintln!("{e}")
        }
    });
    view.set_cursor_from_name(Some("crosshair"));
    let gesture = gtk::GestureDrag::new();
    let s = state.clone();
    let b = dock.clone();
    gesture.connect_drag_begin(move |g, x, y| {
        end_text();
        let mut e = s.borrow_mut();
        b.hide();
        e.begin((x, y));
        g.widget().unwrap().queue_draw();
    });
    let s = state.clone();
    gesture.connect_drag_update(move |g, dx, dy| {
        s.borrow_mut().drag(dx, dy, size);
        g.widget().unwrap().queue_draw();
    });
    gesture.connect_drag_end(move |_, dx, dy| {
        let mut e = state.borrow_mut();
        let request_copy = e.take_drag_copy(dx, dy, size);
        let pending = e.end_drag(dx, dy, size);
        if let Some(r) = e.crop {
            dock.position(&screens, r)
        }
        refresh(&e);
        drop(e);
        if request_copy {
            copy_after_drag.emit_clicked();
            return;
        }
        if let Some((value, (x, y), r)) = pending {
            dock.place_entry(&entry, &screens, (x, y), r);
            entry.set_text(&value);
            entry.set_visible(true);
            entry.grab_focus();
            entry.select_region(0, -1);
        }
    });
    view.add_controller(gesture);
    window.set_child(Some(&overlay));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::cairo::Format;
    #[test]
    fn early_copy_is_consumed_once_and_skips_empty_replacements() {
        let size = (400, 300);
        let mut e = Editor::new(ImageSurface::create(Format::Rgb24, 400, 300).unwrap());
        e.begin((20., 20.));
        e.copy_on_release = true;
        assert!(e.take_drag_copy(150., 120., size));
        assert!(!e.take_drag_copy(150., 120., size));
        e.end_drag(150., 120., size);
        e.begin((300., 200.));
        e.copy_on_release = true;
        assert!(!e.take_drag_copy(0., 40., size));
        assert!(!e.copy_on_release);
    }
    #[test]
    fn outside_drag_replaces_crop_and_undo_restores_marks() {
        let size = (400, 300);
        for tool in [Tool::Arrow, Tool::Text] {
            let mut e = Editor::new(ImageSurface::create(Format::Rgb24, size.0, size.1).unwrap());
            e.crop = Rect::drag((100., 80.), (300., 220.), size);
            e.tool = tool;
            e.marks.begin((20., 20.));
            e.marks.drag((70., 40.));
            e.marks.finish();
            e.record();
            let before = e.snapshot();
            e.begin((350., 250.));
            assert!(e.end_drag(0., 0., size).is_none());
            assert!(e.snapshot() == before && e.tool == tool);
            e.begin((350., 250.));
            e.drag(-100., -100., size);
            let expected = Rect::drag((350., 250.), (250., 150.), size);
            assert_eq!(e.preview, expected);
            assert!(e.end_drag(-100., -100., size).is_none());
            assert_eq!(e.crop, expected);
            assert!(e.marks.items.is_empty());
            e.travel(false);
            assert!(e.snapshot() == before);
        }
    }
    #[test]
    fn empty_reselection_preserves_the_previous_crop() {
        let mut e = Editor::new(ImageSurface::create(Format::Rgb24, 20, 20).unwrap());
        e.crop = Rect::drag((1., 1.), (11., 11.), (20, 20));
        e.start = Some((4., 4.));
        e.drag(0., 0., (20, 20));
        e.finish_selection();
        assert_eq!(e.crop.unwrap().w, 10);
    }
    #[test]
    fn export_detaches_only_the_selected_pixels() {
        let frame = ImageSurface::create(Format::Rgb24, 3840, 1080).unwrap();
        let c = Context::new(&frame).unwrap();
        c.set_source_rgb(0., 0., 1.);
        c.paint().unwrap();
        c.set_source_rgb(1., 0., 0.);
        c.rectangle(1920., 0., 1920., 1080.);
        c.fill().unwrap();
        let mut editor = Editor::new(frame);
        editor.crop = Rect::drag((1800., 300.), (2100., 500.), (3840, 1080));
        let mut image = editor.render().unwrap();
        assert_eq!((image.width(), image.height()), (300, 200));
        let bytes = image.data().unwrap();
        assert_eq!(&bytes[476..484], &[255, 0, 0, 255, 0, 0, 255, 255]);
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;
    #[test]
    fn resize_keeps_desktop_anchors() {
        let mut e =
            Editor::new(ImageSurface::create(gtk::cairo::Format::Rgb24, 3840, 1080).unwrap());
        e.preview = Rect::drag((1800., 300.), (2100., 500.), (3840, 1080));
        e.finish_selection();
        e.marks.begin((130., 80.));
        e.marks.drag((190., 80.));
        e.marks.finish();
        e.record();
        for (x, y) in [(1850., 320.), (2000., 350.), (1800., 300.)] {
            let r = e.crop.unwrap();
            e.begin((r.x as f64, r.y as f64));
            e.drag(x - r.x as f64, y - r.y as f64, (3840, 1080));
            e.finish_selection();
            e.record();
            assert_eq!(e.marks.items[0].at, (1930. - x, 380. - y));
        }
        e.travel(false);
        assert_eq!(e.marks.items[0].at, (-70., 30.));
        e.travel(true);
        assert_eq!(e.marks.items[0].at, (130., 80.));
    }
    #[test]
    fn text_edits_and_style_changes_are_independent_steps() {
        let mut e = Editor::new(ImageSurface::create(gtk::cairo::Format::Rgb24, 300, 200).unwrap());
        e.preview = Rect::drag((0., 0.), (200., 150.), (300, 200));
        e.finish_selection();
        e.record();
        e.marks.edit((15., 30.));
        e.marks.type_text("First");
        e.commit();
        let first = e.snapshot();
        e.marks.edit((15., 30.));
        e.marks.type_text("Atención");
        e.commit();
        e.commit();
        let second = e.snapshot();
        e.marks.color(2);
        e.record();
        let recolored = e.snapshot();
        e.marks.resize(true, 2);
        e.record();
        e.record();
        let enlarged = e.snapshot();
        for snapshot in [&recolored, &second, &first] {
            e.travel(false);
            assert!(&e.snapshot() == snapshot);
        }
        for snapshot in [&second, &recolored, &enlarged] {
            e.travel(true);
            assert!(&e.snapshot() == snapshot);
        }
    }
    #[test]
    fn replace_move_and_branch() {
        let mut e = Editor::new(ImageSurface::create(gtk::cairo::Format::Rgb24, 300, 200).unwrap());
        e.preview = Rect::drag((0., 0.), (200., 150.), (300, 200));
        e.finish_selection();
        e.record();
        e.marks.begin((10., 10.));
        e.marks.drag((100., 10.));
        e.marks.finish();
        e.record();
        e.marks.edit((20., 60.));
        e.marks.type_text("Atención");
        e.commit();
        let before = e.snapshot();
        e.marks.begin((50., 10.));
        e.marks.drag((50., 30.));
        e.marks.finish();
        e.record();
        let moved = e.snapshot();
        assert!(moved != before);
        e.preview = Rect::drag((100., 80.), (140., 160.), (300, 200));
        e.finish_selection();
        e.record();
        let replaced = e.snapshot();
        assert!(replaced.items.is_empty());
        e.travel(false);
        assert!(e.snapshot() == moved);
        e.travel(false);
        assert!(e.snapshot() == before);
        e.record();
        e.travel(true);
        assert!(e.snapshot() == moved);
        e.travel(true);
        assert!(e.snapshot() == replaced);
        e.travel(false);
        e.marks.begin((12., 30.));
        e.marks.finish();
        e.marks.color(1);
        e.record();
        assert!(e.redo.is_empty());
    }
}

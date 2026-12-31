use super::*;
use crate::marks::{FONTS, STROKES};
use gtk::Orientation::{Horizontal, Vertical};

fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w + 10 && b.x < a.x + a.w + 10 && a.y < b.y + b.h + 10 && b.y < a.y + a.h + 10
}

fn clear_handles(p: Rect, r: Rect) -> bool {
    r.corners().iter().all(|&(x, y)| {
        !overlap(
            p,
            Rect {
                x: x as i32,
                y: y as i32,
                w: 1,
                h: 1,
            },
        )
    })
}

fn place(m: &gdk::Rectangle, r: Rect, (w, h): (i32, i32)) -> Rect {
    let left = m.x() + 8;
    let right = (m.x() + m.width() - w - 8).max(left);
    let top = m.y() + 8;
    let bottom = (m.y() + m.height() - h - 8).max(top);
    let x = (r.x + (r.w - w) / 2).clamp(left, right);
    for y in [r.y + r.h + 16, r.y - h - 48] {
        if (top..=bottom).contains(&y) {
            return Rect { x, y, w, h };
        }
    }
    // Full-height crops need an inset dock. Keep all resize handles reachable.
    for y in [bottom - 8, top + 8, (top + bottom) / 2] {
        for x in [x, left, right] {
            let p = Rect {
                x,
                y: y.clamp(top, bottom),
                w,
                h,
            };
            if clear_handles(p, r) {
                return p;
            }
        }
    }
    Rect { x, y: bottom, w, h }
}

pub(super) struct Dock {
    pub stack: gtk::Stack,
    pub tools: gtk::Box,
    pub panel: gtk::Box,
}
impl Dock {
    pub fn new(overlay: &gtk::Overlay) -> Self {
        let stack = gtk::Stack::new();
        stack.set_halign(gtk::Align::Start);
        stack.set_valign(gtk::Align::Start);
        stack.add_css_class("snap");
        stack.set_visible(false);
        let tools = gtk::Box::new(Horizontal, 2);
        let panel = gtk::Box::new(Horizontal, 2);
        for row in [&tools, &panel] {
            row.set_halign(gtk::Align::Center);
            stack.add_child(row);
        }
        if stack.settings().is_gtk_enable_animations() {
            stack.add_css_class("motion");
            stack.set_transition_type(gtk::StackTransitionType::Crossfade);
            stack.set_transition_duration(95);
        }
        overlay.add_overlay(&stack);
        Self {
            stack,
            tools,
            panel,
        }
    }
    pub fn hide(&self) {
        self.stack.set_visible(false);
        self.stack.set_visible_child(&self.tools);
    }
    pub fn position(&self, screens: &[gdk::Rectangle], r: Rect) {
        let m = screens
            .iter()
            .max_by_key(|m| {
                let width = (m.x() + m.width()).min(r.x + r.w) - m.x().max(r.x);
                let height = (m.y() + m.height()).min(r.y + r.h) - m.y().max(r.y);
                width.max(0) * height.max(0)
            })
            .unwrap();
        let b = &self.stack;
        b.set_margin_start(0);
        b.set_margin_top(0);
        b.set_visible(true);
        let p = place(
            m,
            r,
            (b.measure(Horizontal, -1).1, b.measure(Vertical, -1).1),
        );
        b.set_margin_start(p.x);
        b.set_margin_top(p.y);
    }
    pub fn place_entry(
        &self,
        entry: &gtk::Entry,
        screens: &[gdk::Rectangle],
        (x, y): Point,
        crop: Rect,
    ) {
        let (x, y) = (x as i32, y as i32);
        let screen = screens
            .iter()
            .find(|m| m.contains_point(x, y))
            .unwrap_or(&screens[0]);
        let b = &self.stack;
        let bounds = Rect {
            x: b.margin_start(),
            y: b.margin_top(),
            w: b.measure(Horizontal, -1).1 - b.margin_start(),
            h: b.measure(Vertical, -1).1 - b.margin_top(),
        };
        let left = screen.x() + 8;
        let right = (screen.x() + screen.width() - 250).max(left);
        let top = screen.y() + 8;
        let bottom = screen.y() + screen.height() - 52;
        let field = [y - 52, crop.y - 56, y + 48, y - 114, y + 110, top, bottom]
            .into_iter()
            .flat_map(|v| {
                [x, x - 240].map(|u| Rect {
                    x: u.clamp(left, right),
                    y: v,
                    w: 240,
                    h: 40,
                })
            })
            .find(|p| {
                p.y >= top && p.y <= bottom && clear_handles(*p, crop) && !overlap(bounds, *p)
            });
        entry.set_margin_start(field.map_or(left, |p| p.x));
        entry.set_margin_top(field.map_or(top, |p| p.y));
    }
}

fn icon(label: &str, dark: bool) -> gtk::Image {
    let path = match label {
        "Select" => "M4 9V5h5 M15 5h5v4 M20 15v4h-5 M9 19H4v-4 M9 12h6 M12 9v6",
        "Arrow" => "M5 19 19 5 M7 5h12v12",
        "Text" => "M4 8V5h16v3 M12 5v14 M8 19h8",
        "Undo" => "M9 5 3 11l6 6 M3 11h11q7 0 7 8",
        "Redo" => "M15 5l6 6-6 6 M21 11H10q-7 0-7 8",
        "Back" => "M15 5l-7 7 7 7",
        "Copy" => "M10 8h8q3 0 3 3v7q0 3-3 3h-8q-3 0-3-3v-7q0-3 3-3ZM3 15V6q0-3 3-3h9",
        _ => unreachable!(),
    };
    let stroke = if dark { "#151522" } else { "#f5f5fc" };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24"><path d="{path}" fill="none" stroke="{stroke}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    );
    let loader = gtk::gdk_pixbuf::PixbufLoader::with_type("svg").unwrap();
    loader.write(svg.as_bytes()).unwrap();
    loader.close().unwrap();
    let img = gtk::Image::from_pixbuf(loader.pixbuf().as_ref());
    img.set_pixel_size(20);
    img.set_halign(gtk::Align::Center);
    img.set_valign(gtk::Align::Center);
    img
}
pub(super) fn button(bar: &gtk::Box, label: &str, tip: &str) -> gtk::Button {
    let btn = gtk::Button::new();
    match label {
        "" => (),
        "Copy" => {
            let row = gtk::Box::new(Horizontal, 7);
            row.append(&icon("Copy", true));
            row.append(&gtk::Label::new(Some("Copy")));
            let key = gtk::Label::new(Some("Ctrl C"));
            key.set_valign(gtk::Align::Center);
            key.add_css_class("key");
            row.append(&key);
            btn.set_child(Some(&row));
            btn.add_css_class("copy");
        }
        "Arrow" | "Select" | "Text" => {
            let icons = gtk::Stack::new();
            icons.add_named(&icon(label, false), Some("light"));
            icons.add_named(&icon(label, true), Some("dark"));
            btn.set_child(Some(&icons));
        }
        _ => btn.set_child(Some(&icon(label, false))),
    }
    btn.update_property(&[gtk::accessible::Property::Label(tip)]);
    btn.set_tooltip_text(Some(tip));
    bar.append(&btn);
    btn
}

pub(super) fn tool_state(btn: &gtk::Button, on: bool, ink: usize) {
    active(btn, on);
    if let Some(icons) = btn.child().and_downcast::<gtk::Stack>() {
        icons.set_visible_child_name(if on && !matches!(ink, 4 | 6) {
            "dark"
        } else {
            "light"
        });
    }
}

pub(super) fn indicator(btn: &gtk::Button, ink: usize) {
    let ring = btn.has_css_class("ink");
    let name = format!("color-{ink}");
    if btn.child().is_some_and(|child| child.widget_name() == name) {
        return;
    }
    let dot = gtk::DrawingArea::new();
    dot.set_widget_name(&name);
    dot.set_draw_func(move |_, c, w, h| {
        if ring {
            c.arc(w as f64 / 2., h as f64 / 2., 12., 0., std::f64::consts::TAU);
            c.set_source_rgba(1., 1., 1., 0.85);
            c.set_line_width(1.5);
            let _ = c.stroke();
        }
        let color = gdk::RGBA::parse(COLORS[ink]).unwrap();
        c.arc(w as f64 / 2., h as f64 / 2., 9., 0., std::f64::consts::TAU);
        c.set_source_rgb(
            color.red().into(),
            color.green().into(),
            color.blue().into(),
        );
        let _ = c.fill_preserve();
        c.set_source_rgba(1., 1., 1., 0.28);
        c.set_line_width(1.);
        let _ = c.stroke();
    });
    btn.set_child(Some(&dot))
}
pub(super) fn measure_button(b: &gtk::Button, text: bool, i: usize) {
    let tip = if text {
        format!("Text size {} px", FONTS[i])
    } else {
        format!("Arrow width {} px", STROKES[i])
    };
    let tip = format!("{tip} · Click to cycle or scroll");
    if b.tooltip_text().as_deref() == Some(&tip) {
        return;
    }
    b.set_tooltip_text(Some(&tip));
    b.update_property(&[gtk::accessible::Property::Label(&tip)]);
    let row = gtk::Box::new(Horizontal, 4);
    if text {
        row.append(&gtk::Label::new(Some("Aa")))
    } else {
        let line = gtk::DrawingArea::new();
        line.set_content_width(20);
        line.set_draw_func(move |_, c, _, h| {
            let y = h as f64 / 2.;
            c.move_to(4., y);
            c.line_to(16., y);
            c.set_line_width(STROKES[i]);
            c.set_line_cap(gtk::cairo::LineCap::Round);
            c.set_source_rgb(0.96, 0.96, 1.);
            let _ = c.stroke();
        });
        row.append(&line);
    }
    let value = if text { FONTS[i] } else { STROKES[i] as i32 };
    let label = gtk::Label::new(Some(&value.to_string()));
    label.add_css_class("number");
    row.append(&label);
    row.set_halign(gtk::Align::Center);
    b.set_child(Some(&row))
}
pub(super) fn active(btn: &gtk::Button, on: bool) {
    use gtk::AccessibleTristate::{False, True};
    btn.update_state(&[gtk::accessible::State::Pressed(if on {
        True
    } else {
        False
    })]);
    if on {
        btn.add_css_class("active")
    } else {
        btn.remove_css_class("active")
    }
}
pub(super) fn palette(panel: &gtk::Box) -> [gtk::Button; 7] {
    let names = ["Coral", "Amber", "Lime", "Cyan", "Violet", "White", "Navy"];
    std::array::from_fn(|i| {
        let b = button(panel, "", names[i]);
        b.add_css_class("swatch");
        b.set_valign(gtk::Align::Center);
        indicator(&b, i);
        b
    })
}
pub(super) fn size_choice(b: &gtk::Button, text: bool, i: usize, on: bool) {
    let tip = if text {
        format!("Text size {} px", FONTS[i])
    } else {
        format!("Arrow width {} px", STROKES[i])
    };
    if b.tooltip_text().as_deref() != Some(&tip) {
        b.update_property(&[gtk::accessible::Property::Label(&tip)]);
        b.set_tooltip_text(Some(&tip));
        if text {
            let label = gtk::Label::new(None);
            label.set_markup(&format!(
                "<b><span size='{}'>T</span></b>",
                [10, 13, 16][i] * 1024
            ));
            b.set_child(Some(&label));
        } else {
            let line = gtk::DrawingArea::new();
            line.set_draw_func(move |area, c, w, h| {
                let y = h as f64 / 2.;
                c.move_to(8., y);
                c.line_to(w as f64 - 8., y);
                c.set_line_width(STROKES[i]);
                c.set_line_cap(gtk::cairo::LineCap::Round);
                let color = area.style_context().color();
                c.set_source_rgb(
                    color.red().into(),
                    color.green().into(),
                    color.blue().into(),
                );
                let _ = c.stroke();
            });
            b.set_child(Some(&line));
        }
    }
    active(b, on);
    if let Some(child) = b.child() {
        child.queue_draw()
    }
}

#[test]
fn dock_keeps_handles_free_and_stays_on_display() {
    let m = gdk::Rectangle::new(1920, 0, 1920, 1080);
    for x in [1800, 1920, 2200, 3780] {
        for y in [0, 45, 280, 998] {
            for (w, h) in [(30, 20), (300, 200), (1920, 1080)] {
                let r = Rect { x, y, w, h };
                let p = place(&m, r, (470, 56));
                assert!(p.x >= 1920 && p.y >= 0 && p.x + p.w <= 3840 && p.y + p.h <= 1080);
                assert!(clear_handles(p, r));
            }
        }
    }
}

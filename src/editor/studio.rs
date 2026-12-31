use super::*;
use gtk::Orientation::{Horizontal, Vertical};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bars_share_one_screen_without_colliding() {
        let m = gdk::Rectangle::new(1920, 0, 1920, 1080);
        for x in [1800, 1920, 2200, 3780] {
            for y in [0, 45, 280, 998] {
                for (w, h) in [(30, 20), (300, 200), (1920, 1080)] {
                    let r = Rect { x, y, w, h };
                    let (a, b) = place(&m, r, (48, 194), (440, 48));
                    for p in [a, b] {
                        assert!(p.x >= 1920 && p.y >= 0 && p.x + p.w <= 3840 && p.y + p.h <= 1080);
                    }
                    assert!(!overlap(a, b));
                    for corner in r.corners() {
                        assert!(
                            !a.contains(corner) && !b.contains(corner),
                            "{r:?} {a:?} {b:?}"
                        );
                    }
                }
            }
        }
    }
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w + 10 && b.x < a.x + a.w + 10 && a.y < b.y + b.h + 10 && b.y < a.y + a.h + 10
}

fn place(m: &gdk::Rectangle, r: Rect, (rw, rh): (i32, i32), (pw, ph): (i32, i32)) -> (Rect, Rect) {
    let right = m.x() + m.width();
    let bottom = m.y() + m.height();
    let fit = |x: i32, y: i32, w: i32, h: i32| Rect {
        x: x.clamp(m.x() + 8, (right - w - 8).max(m.x() + 8)),
        y: y.clamp(m.y() + 8, (bottom - h - 8).max(m.y() + 8)),
        w,
        h,
    };
    let end = r.x + r.w;
    let base = r.y + r.h;
    let rail = if end + rw + 20 <= right && r.h >= rh {
        fit(end + 12, r.y + (r.h - rh) / 2, rw, rh)
    } else {
        let y = if r.y >= m.y() + rw + 20 {
            r.y - rw - 12
        } else if r.h < rw + 28 {
            base + 12
        } else {
            r.y + 14
        };
        fit(end - rh - 14, y, rh, rw)
    };
    let x = r.x + (r.w - pw) / 2;
    let clear = |p: &Rect| {
        !overlap(*p, rail)
            && r.corners().iter().all(|&(x, y)| {
                !overlap(
                    *p,
                    Rect {
                        x: x as i32,
                        y: y as i32,
                        w: 1,
                        h: 1,
                    },
                )
            })
    };
    let panel = [
        base + 12,
        r.y - ph - 12,
        rail.y - ph - 12,
        rail.y + rail.h + 12,
    ]
    .into_iter()
    .map(|y| fit(x, y, pw, ph))
    .find(|p| clear(p) && !overlap(*p, r))
    .or_else(|| {
        [bottom - ph - 14, m.y() + 14, m.y() + (m.height() - ph) / 2]
            .into_iter()
            .flat_map(|y| [x, m.x() + 12, right - pw - 12].map(|x| fit(x, y, pw, ph)))
            .find(clear)
    })
    .unwrap_or_else(|| fit(x, bottom - ph - 14, pw, ph));
    (rail, panel)
}

#[derive(Clone)]
pub(super) struct Bars {
    pub tools: gtk::Box,
    pub panel: gtk::Box,
}
impl Bars {
    pub fn new(overlay: &gtk::Overlay) -> Self {
        let make = |orientation| {
            let b = gtk::Box::new(orientation, 2);
            b.set_halign(gtk::Align::Start);
            b.set_valign(gtk::Align::Start);
            b.add_css_class("snap");
            b.set_visible(false);
            overlay.add_overlay(&b);
            b
        };
        Self {
            tools: make(Vertical),
            panel: make(Horizontal),
        }
    }
    pub fn hide(&self) {
        self.tools.set_visible(false);
        self.panel.set_visible(false);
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
        let bounds = [&self.tools, &self.panel].map(|b| Rect {
            x: b.margin_start(),
            y: b.margin_top(),
            w: b.measure(Horizontal, -1).1 - b.margin_start(),
            h: b.measure(Vertical, -1).1 - b.margin_top(),
        });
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
                p.y >= top
                    && p.y <= bottom
                    && crop.corners().iter().all(|&(u, v)| {
                        !overlap(
                            *p,
                            Rect {
                                x: u as i32,
                                y: v as i32,
                                w: 1,
                                h: 1,
                            },
                        )
                    })
                    && bounds.iter().all(|b| !overlap(*b, *p))
            });
        entry.set_margin_start(field.map_or(left, |p| p.x));
        entry.set_margin_top(field.map_or(top, |p| p.y));
    }
    pub fn position(&self, screens: &[gdk::Rectangle], r: Rect) {
        let m = screens
            .iter()
            .find(|m| m.contains_point(r.x + r.w / 2, r.y + r.h / 2))
            .unwrap_or(&screens[0]);
        self.tools.set_orientation(Vertical);
        let measure = |b: &gtk::Box| {
            b.set_margin_start(0);
            b.set_margin_top(0);
            if b.settings().is_gtk_enable_animations() {
                b.add_css_class("motion")
            } else {
                b.remove_css_class("motion")
            }
            b.set_visible(true);
            (b.measure(Horizontal, -1).1, b.measure(Vertical, -1).1)
        };
        let (tools, panel) = place(m, r, measure(&self.tools), measure(&self.panel));
        if tools.w > tools.h {
            self.tools.set_orientation(Horizontal);
        }
        for (b, p) in [(&self.tools, tools), (&self.panel, panel)] {
            b.set_margin_start(p.x);
            b.set_margin_top(p.y);
        }
    }
}

pub(super) fn button(bar: &gtk::Box, label: &str, tip: &str) -> gtk::Button {
    let btn = gtk::Button::new();
    let path = match label {
        "Select" => "M3 9V4h5 M16 4h5v5 M21 15v5h-5 M8 20H3v-5",
        "Arrow" => "M5 19 19 5 M7 5h12v12",
        "Text" => "M4 8V4h16v4 M12 4v16 M8 20h8",
        "Undo" => "M9 5 3 11l6 6 M3 11h11q7 0 7 8",
        "Redo" => "M15 5l6 6-6 6 M21 11H10q-7 0-7 8",
        _ => "",
    };
    if path.is_empty() {
        btn.set_label(label)
    } else {
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24"><path d="{path}" fill="none" stroke="#342b2d" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
        );
        let loader = gtk::gdk_pixbuf::PixbufLoader::with_type("svg").unwrap();
        loader.write(svg.as_bytes()).unwrap();
        loader.close().unwrap();
        let icon = gtk::Image::from_pixbuf(loader.pixbuf().as_ref());
        icon.set_pixel_size(20);
        icon.set_halign(gtk::Align::Center);
        icon.set_valign(gtk::Align::Center);
        btn.set_child(Some(&icon));
    }
    btn.update_property(&[gtk::accessible::Property::Label(tip)]);
    btn.set_tooltip_text(Some(tip));
    bar.append(&btn);
    btn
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
        let dot = gtk::DrawingArea::new();
        dot.set_draw_func(move |_, c, w, h| {
            let color = gdk::RGBA::parse(COLORS[i]).unwrap();
            c.arc(w as f64 / 2., h as f64 / 2., 9., 0., std::f64::consts::TAU);
            c.set_source_rgb(
                color.red().into(),
                color.green().into(),
                color.blue().into(),
            );
            let _ = c.fill_preserve();
            c.set_source_rgba(0., 0., 0., 0.2);
            c.set_line_width(1.);
            let _ = c.stroke();
        });
        b.set_child(Some(&dot));
        b
    })
}
pub(super) fn size_choice(b: &gtk::Button, text: bool, i: usize, on: bool) {
    use crate::marks::{FONTS, STROKES};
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
            line.set_draw_func(move |_, c, w, h| {
                let y = h as f64 / 2.;
                c.move_to(8., y);
                c.line_to(w as f64 - 8., y);
                c.set_line_width(STROKES[i]);
                c.set_line_cap(gtk::cairo::LineCap::Round);
                c.set_source_rgb(0.2, 0.16, 0.17);
                let _ = c.stroke();
            });
            b.set_child(Some(&line));
        }
    }
    active(b, on);
}

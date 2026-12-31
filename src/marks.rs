use crate::selection::Point;
use gtk::cairo::{Context, Error};

pub const COLORS: [&str; 7] = [
    "#ff4639", "#ffba2f", "#d9ff6d", "#52e6ea", "#9476ff", "#ffffff", "#151c32",
];
#[derive(Clone, PartialEq)]
pub struct Mark {
    pub at: Point,
    kind: Kind,
    color: usize,
    size: usize,
}
#[derive(Clone, PartialEq)]
enum Kind {
    Arrow(Point),
    Text(String),
}
pub const STROKES: [f64; 3] = [2., 4., 7.];
pub const FONTS: [i32; 3] = [18, 24, 32];

fn arrow_segments((dx, dy): Point, size: usize) -> [(Point, Point); 3] {
    let length = dx.hypot(dy);
    let scale = (8. + 1.5 * STROKES[size]).min(length * 0.5) / length;
    let wing = |sign: f64| {
        (
            dx - scale * (dx + sign * dy * 0.6),
            dy - scale * (dy - sign * dx * 0.6),
        )
    };
    let tip = (dx, dy);
    [((0., 0.), tip), (tip, wing(1.)), (tip, wing(-1.))]
}

fn layout(text: &str, size: usize) -> gtk::pango::Layout {
    use gtk::pango::{FontDescription, Layout, prelude::*};
    let context = pangocairo::FontMap::default().create_context();
    let layout = Layout::new(&context);
    layout.set_font_description(Some(&FontDescription::from_string(&format!(
        "Sans Bold {}px",
        FONTS[size]
    ))));
    layout.set_text(text);
    layout
}
impl Mark {
    fn contains(&self, (x, y): Point) -> bool {
        let (u, v) = (x - self.at.0, y - self.at.1);
        match self.kind {
            Kind::Text(ref text) => {
                let (w, h) = layout(text, self.size).pixel_size();
                u >= 0. && v >= 0. && u <= w as f64 && v <= h as f64
            }
            Kind::Arrow(delta) => {
                arrow_segments(delta, self.size)
                    .iter()
                    .any(|&((a, b), (x, y))| {
                        let (dx, dy) = (x - a, y - b);
                        let t = (((u - a) * dx + (v - b) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
                        (u - a - t * dx).hypot(v - b - t * dy) <= 5. + STROKES[self.size] / 2.
                    })
            }
        }
    }
    fn draw(&self, c: &Context) -> Result<(), Error> {
        c.save()?;
        c.translate(self.at.0, self.at.1);
        let color = gtk::gdk::RGBA::parse(COLORS[self.color]).unwrap();
        c.set_source_rgb(
            color.red().into(),
            color.green().into(),
            color.blue().into(),
        );
        match self.kind {
            Kind::Text(ref text) => {
                c.move_to(0., 0.);
                let l = layout(text, self.size);
                pangocairo::functions::layout_path(c, &l);
                c.save()?;
                c.set_line_width(2.);
                c.set_source_rgba(0., 0., 0., 0.55);
                c.stroke_preserve()?;
                c.restore()?;
                c.fill()?;
            }
            Kind::Arrow(delta) => {
                c.set_line_width(STROKES[self.size]);
                c.set_line_cap(gtk::cairo::LineCap::Round);
                for ((a, b), (x, y)) in arrow_segments(delta, self.size) {
                    c.move_to(a, b);
                    c.line_to(x, y);
                }
                c.stroke()?;
            }
        }
        c.restore()
    }
}

struct Drag {
    start: Point,
    before: Vec<Mark>,
    moving: Option<usize>,
}
#[derive(Default)]
pub struct Marks {
    pub items: Vec<Mark>,

    selected: Option<usize>,
    drag: Option<Drag>,
    ink: usize,
    sizes: [Option<usize>; 2],
    pub drafting: bool,
}
impl Marks {
    pub fn text_context(&self, tool_is_text: bool) -> bool {
        self.selected.map_or(tool_is_text, |i| {
            matches!(self.items[i].kind, Kind::Text(_))
        })
    }
    pub fn size(&self, text: bool) -> usize {
        self.selected
            .map_or(self.sizes[text as usize].unwrap_or(1), |i| {
                self.items[i].size
            })
    }
    pub fn resize(&mut self, text: bool, size: usize) {
        if let Some(i) = self.selected {
            self.items[i].size = size
        } else {
            self.sizes[text as usize] = Some(size)
        }
    }
    pub fn restore(&mut self, items: &[Mark]) {
        self.items = items.to_vec();
        self.selected = None;
    }
    pub fn edit(&mut self, p: Point) -> Option<String> {
        self.drafting = true;
        if let Some(i) = self.selected {
            if let Kind::Text(ref value) = self.items[i].kind {
                return Some(value.clone());
            }
            self.drafting = false;
            return None;
        }
        self.selected = Some(self.items.len());
        self.items.push(Mark {
            at: p,
            color: self.ink,
            kind: Kind::Text(String::new()),
            size: self.sizes[1].unwrap_or(1),
        });
        Some(String::new())
    }
    pub fn type_text(&mut self, value: &str) {
        if let (true, Some(i)) = (self.drafting, self.selected) {
            self.items[i].kind = Kind::Text(value.into())
        }
    }
    pub fn commit(&mut self) {
        if std::mem::take(&mut self.drafting)
            && let Some(i) = self.selected
            && matches!(&self.items[i].kind,Kind::Text(t) if t.trim().is_empty())
        {
            self.items.remove(i);
            self.selected = None
        }
    }
    pub fn moving(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.moving.is_some())
    }
    fn hit(&self, p: Point) -> Option<usize> {
        self.items.iter().rposition(|m| m.contains(p))
    }
    pub fn begin(&mut self, p: Point) {
        self.selected = self.hit(p);

        self.drag = Some(Drag {
            start: p,
            before: self.items.clone(),
            moving: self.selected,
        });
    }
    pub fn drag(&mut self, p: Point) {
        let Some(d) = &self.drag else { return };
        let delta = (p.0 - d.start.0, p.1 - d.start.1);
        self.items.clone_from(&d.before);
        if let Some(i) = d.moving {
            self.items[i].at.0 += delta.0;
            self.items[i].at.1 += delta.1;
        } else if delta.0.hypot(delta.1) > 3. {
            self.items.push(Mark {
                at: d.start,
                kind: Kind::Arrow(delta),
                size: self.sizes[0].unwrap_or(1),
                color: self.ink,
            });
        }
    }
    pub fn finish(&mut self) {
        self.drag = None;
    }
    pub fn deselect(&mut self) {
        self.selected = None;
    }
    pub fn ink(&self) -> usize {
        self.selected.map_or(self.ink, |i| self.items[i].color)
    }
    pub fn color(&mut self, ink: usize) {
        if let Some(i) = self.selected {
            self.items[i].color = ink
        } else {
            self.ink = ink
        }
    }
    pub fn draw(&self, c: &Context) -> Result<(), Error> {
        for m in &self.items {
            m.draw(c)?;
        }
        Ok(())
    }
    pub fn handles(&self, c: &Context) -> Result<(), Error> {
        if let Some(i) = self.selected {
            let p = self.items[i].at;
            c.arc(p.0, p.1, 5., 0., std::f64::consts::TAU);
            c.set_source_rgb(1., 1., 1.);
            c.fill_preserve()?;
            c.set_source_rgb(0.2, 0.1, 0.7);
            c.set_line_width(2.);
            c.stroke()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn finishing_pending_text_twice_adds_one_note() {
        let mut m = Marks::default();
        m.begin((10., 10.));
        m.finish();
        m.edit((10., 10.));
        m.type_text("Atención");
        m.commit();
        m.commit();
        assert_eq!(m.hit((15., 15.)), Some(0));
        assert_eq!(m.items.len(), 1);
    }
    use super::*;
    #[test]
    fn text_extent_tracks_size() {
        let mut m = Marks::default();
        m.edit((0., 0.));
        m.type_text("Atención");
        m.commit();
        m.resize(true, 0);
        let p = (layout("Atención", 0).pixel_size().0 as f64 + 5., 10.);
        assert_eq!(m.hit(p), None);
        m.resize(true, 2);
        assert_eq!(m.hit(p), Some(0));
        m.deselect();
        assert_eq!(m.size(false), 1);
    }
    #[test]
    fn palette_targets_only_the_selection() {
        let mut m = Marks::default();
        for y in [20., 60.] {
            m.begin((10., y));
            m.drag((90., y));
            m.finish();
        }
        m.begin((30., 20.));
        m.finish();
        m.color(5);
        m.deselect();
        m.color(3);
        assert_eq!((m.items[0].color, m.items[1].color, m.ink), (5, 0, 3));
    }
    #[test]
    fn move_keeps_color_and_prior_arrow() {
        let mut m = Marks::default();
        for y in [30., 90.] {
            m.begin((12., y));
            m.drag((180., y));
            m.finish();
        }
        m.begin((80., 30.));
        m.finish();
        m.color(1);
        m.begin((80., 30.));
        m.drag((90., 50.));
        m.finish();
        assert_eq!(m.hit((80., 50.)), Some(0));

        assert_eq!(m.hit((80., 90.)), Some(1));
        assert_eq!(m.items[0].color, 1);
    }
}

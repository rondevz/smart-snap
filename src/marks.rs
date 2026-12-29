use crate::selection::Point;
use gtk::cairo::{Context, Error};

pub const COLORS: [&str; 5] = ["#ff453c", "#ffe740", "#44f7db", "#ffffff", "#251a48"];
#[derive(Clone, PartialEq)]
struct Mark {
    at: Point,
    kind: Kind,
    color: usize,
}
#[derive(Clone, PartialEq)]
enum Kind {
    Arrow(Point),
    Text(String),
}
fn layout(text: &str) -> gtk::pango::Layout {
    use gtk::pango::{FontDescription, Layout, prelude::*};
    let context = pangocairo::FontMap::default().create_context();
    let layout = Layout::new(&context);
    layout.set_font_description(Some(&FontDescription::from_string("Sans Bold 24px")));
    layout.set_text(text);
    layout
}
impl Mark {
    fn contains(&self, (x, y): Point) -> bool {
        let (u, v) = (x - self.at.0, y - self.at.1);
        match self.kind {
            Kind::Text(ref text) => {
                let (w, h) = layout(text).pixel_size();
                u >= 0. && v >= 0. && u <= w as f64 && v <= h as f64
            }
            Kind::Arrow((dx, dy)) => {
                let t = ((u * dx + v * dy) / (dx * dx + dy * dy).max(1.)).clamp(0., 1.);
                (u - t * dx).hypot(v - t * dy) < 9.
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
                let l = layout(text);
                pangocairo::functions::layout_path(c, &l);
                c.save()?;
                c.set_line_width(2.);
                c.set_source_rgba(0., 0., 0., 0.55);
                c.stroke_preserve()?;
                c.restore()?;
                c.fill()?;
            }
            Kind::Arrow((dx, dy)) => {
                c.set_line_width(4.);
                c.set_line_cap(gtk::cairo::LineCap::Round);
                c.move_to(0., 0.);
                c.line_to(dx, dy);
                c.translate(dx, dy);
                c.rotate(dy.atan2(dx));
                let n = 14f64.min(dx.hypot(dy) * 0.5);
                c.move_to(-n, -n * 0.6);
                c.line_to(0., 0.);
                c.line_to(-n, n * 0.6);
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
    items: Vec<Mark>,
    history: Vec<Vec<Mark>>,
    selected: Option<usize>,
    drag: Option<Drag>,
    pub ink: usize,
    draft: Option<Vec<Mark>>,
}
impl Marks {
    pub fn edit(&mut self, p: Point) -> Option<String> {
        self.draft = Some(self.items.clone());
        if let Some(i) = self.selected {
            if let Kind::Text(ref value) = self.items[i].kind {
                return Some(value.clone());
            }
            self.draft = None;
            return None;
        }
        self.selected = Some(self.items.len());
        self.items.push(Mark {
            at: p,
            color: self.ink,
            kind: Kind::Text(String::new()),
        });
        Some(String::new())
    }
    pub fn type_text(&mut self, value: &str) {
        if let (Some(_), Some(i)) = (&self.draft, self.selected) {
            self.items[i].kind = Kind::Text(value.into())
        }
    }
    pub fn commit(&mut self) {
        if let Some(before) = self.draft.take() {
            if let Some(i) = self.selected
                && matches!(&self.items[i].kind,Kind::Text(t) if t.trim().is_empty())
            {
                self.items.remove(i);
                self.selected = None
            }
            if self.items != before {
                self.history.push(before)
            }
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
        if let Some(i) = self.selected {
            self.ink = self.items[i].color;
        }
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
                color: self.ink,
            });
        }
    }
    pub fn finish(&mut self) {
        if let Some(d) = self.drag.take()
            && self.items != d.before
        {
            self.history.push(d.before)
        }
    }
    pub fn color(&mut self) {
        self.ink = (self.ink + 1) % COLORS.len();
        if let Some(i) = self.selected {
            self.history.push(self.items.clone());
            self.items[i].color = self.ink;
        }
    }
    pub fn undo(&mut self) {
        if let Some(items) = self.history.pop() {
            self.items = items;
            self.selected = None;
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
        m.undo();
        assert!(m.items.is_empty());
    }
    use super::*;
    #[test]
    fn undo_move_keeps_color_and_prior_arrow() {
        let mut m = Marks::default();
        for y in [30., 90.] {
            m.begin((12., y));
            m.drag((180., y));
            m.finish();
        }
        m.begin((80., 30.));
        m.finish();
        m.color();
        m.begin((80., 30.));
        m.drag((90., 50.));
        m.finish();
        assert_eq!(m.hit((80., 50.)), Some(0));
        m.undo();
        assert_eq!(m.hit((80., 30.)), Some(0));
        assert_eq!(m.hit((80., 90.)), Some(1));
        assert_eq!(m.items[0].color, 1);
    }
}

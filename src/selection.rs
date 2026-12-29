pub type Point = (f64, f64);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub fn drag(a: Point, b: Point, (w, h): (i32, i32)) -> Option<Self> {
        let clamp = |(x, y): Point| {
            (
                (x.round() as i32).clamp(0, w),
                (y.round() as i32).clamp(0, h),
            )
        };
        let ((x, y), (u, v)) = (clamp(a), clamp(b));
        (x != u && y != v).then_some(Self {
            x: x.min(u),
            y: y.min(v),
            w: (u - x).abs(),
            h: (v - y).abs(),
        })
    }
}

impl Rect {
    pub fn local(self, p: Point) -> Point {
        (p.0 - self.x as f64, p.1 - self.y as f64)
    }
    pub fn contains(self, p: Point) -> bool {
        let (x, y) = self.local(p);
        x >= 0. && y >= 0. && x < self.w as f64 && y < self.h as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reverse_seam_drag_and_empty_release() {
        for (a, b) in [
            ((1800., 300.), (2100., 500.)),
            ((2100., 500.), (1800., 300.)),
        ] {
            let r = Rect::drag(a, b, (3840, 1080)).unwrap();
            assert_eq!((r.x, r.y, r.w, r.h), (1800, 300, 300, 200));
        }
        assert!(Rect::drag((1., 2.), (1., 3.), (10, 10)).is_none());
        assert_eq!(Rect::drag((-10., 0.), (20., 8.), (10, 10)).unwrap().w, 10);
    }
}

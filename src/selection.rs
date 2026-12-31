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
        // X11 pointer coordinates stop one pixel short of the exclusive desktop bounds.
        let extent = |a: i32, b: i32, limit: i32| (a - b).abs() + i32::from(a.max(b) == limit - 1);
        (x != u && y != v).then_some(Self {
            x: x.min(u),
            y: y.min(v),
            w: extent(x, u, w),
            h: extent(y, v, h),
        })
    }
    pub fn corners(self) -> [Point; 4] {
        let (x, y, u, v) = (
            self.x as f64,
            self.y as f64,
            (self.x + self.w) as f64,
            (self.y + self.h) as f64,
        );
        [(x, y), (u, y), (x, v), (u, v)]
    }
    pub fn handle(self, p: Point) -> Option<(Point, Point)> {
        let distance = |(x, y): Point| (x - p.0).hypot(y - p.1);
        let corners = self.corners();
        let i = (0..4).min_by(|&a, &b| distance(corners[a]).total_cmp(&distance(corners[b])))?;
        (distance(corners[i]) <= 10.).then_some((corners[i], corners[3 - i]))
    }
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
    fn pointer_can_reach_the_last_pixel() {
        let r = Rect::drag((3839., 1079.), (0., 0.), (3840, 1080)).unwrap();
        assert_eq!((r.w, r.h), (3840, 1080));
    }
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

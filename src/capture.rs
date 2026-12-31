use crate::selection::Rect;
use gtk::cairo::{Format, ImageSurface};
use x11rb::{
    connection::Connection,
    protocol::xproto::{ConnectionExt, ImageFormat, ImageOrder},
};

pub struct Frame {
    pub width: i32,
    pub height: i32,
    pixels: Vec<u8>,
}
impl Frame {
    pub fn surface(self) -> Result<ImageSurface, gtk::cairo::Error> {
        ImageSurface::create_for_data(
            self.pixels,
            Format::Rgb24,
            self.width,
            self.height,
            self.width * 4,
        )
    }
}
pub fn capture(region: Option<Rect>) -> Result<Frame, String> {
    read(region).map_err(|e| format!("Unable to capture the X11 desktop: {e}"))
}
fn read(region: Option<Rect>) -> Result<Frame, Box<dyn std::error::Error>> {
    let (conn, n) = x11rb::connect(None)?;
    let setup = conn.setup();
    let root = &setup.roots[n];
    let visual = root
        .allowed_depths
        .iter()
        .flat_map(|d| &d.visuals)
        .find(|v| v.visual_id == root.root_visual)
        .ok_or("missing root visual")?;
    let (w, h) = (root.width_in_pixels, root.height_in_pixels);
    if !cfg!(target_endian = "little")
        || setup.image_byte_order != ImageOrder::LSB_FIRST
        || (visual.red_mask, visual.green_mask, visual.blue_mask) != (0xff0000, 0xff00, 0xff)
        || !setup
            .pixmap_formats
            .iter()
            .any(|f| f.depth == root.root_depth && f.bits_per_pixel == 32)
    {
        return Err("expected a 32-bit BGRX desktop".into());
    }
    let (x, y, w, h) = match region {
        Some(r)
            if r.x >= 0 && r.y >= 0 && r.x + r.w <= i32::from(w) && r.y + r.h <= i32::from(h) =>
        {
            (
                i16::try_from(r.x)?,
                i16::try_from(r.y)?,
                u16::try_from(r.w)?,
                u16::try_from(r.h)?,
            )
        }
        Some(_) => return Err("Monitor outside desktop".into()),
        None => (0, 0, w, h),
    };
    let reply = conn
        .get_image(ImageFormat::Z_PIXMAP, root.root, x, y, w, h, u32::MAX)?
        .reply()?;
    if reply.data.len() != usize::from(w) * usize::from(h) * 4 {
        return Err("incomplete image".into());
    }
    Ok(Frame {
        width: w.into(),
        height: h.into(),
        pixels: reply.data,
    })
}

pub struct Layout {
    connection: x11rb::rust_connection::RustConnection,
    root: u32,
    pub monitors: Vec<gtk::gdk::Rectangle>,
}
impl Layout {
    pub fn watch() -> Result<Self, String> {
        let (connection, n) = x11rb::connect(None).map_err(|e| e.to_string())?;
        let root = connection.setup().roots[n].root;
        let mut layout = Self {
            connection,
            root,
            monitors: vec![],
        };
        layout.monitors = layout
            .current()
            .ok_or("Cannot read XRandR monitor layout")?;
        Ok(layout)
    }
    fn current(&self) -> Option<Vec<gtk::gdk::Rectangle>> {
        use x11rb::protocol::randr::ConnectionExt;
        self.connection
            .randr_get_monitors(self.root, true)
            .ok()?
            .reply()
            .ok()
            .map(|r| {
                r.monitors
                    .into_iter()
                    .map(|m| {
                        gtk::gdk::Rectangle::new(
                            m.x.into(),
                            m.y.into(),
                            m.width.into(),
                            m.height.into(),
                        )
                    })
                    .collect()
            })
    }
    pub fn under_pointer(&self) -> Result<Rect, String> {
        let pointer = self
            .connection
            .query_pointer(self.root)
            .map_err(|e| e.to_string())?
            .reply()
            .map_err(|e| e.to_string())?;
        if !pointer.same_screen || self.changed() {
            return Err("Display configuration changed. Capture again.".into());
        }
        monitor_at(&self.monitors, pointer.root_x.into(), pointer.root_y.into())
            .ok_or_else(|| "No monitor under the pointer".into())
    }
    pub fn changed(&self) -> bool {
        self.current().as_ref() != Some(&self.monitors)
    }
}

fn monitor_at(monitors: &[gtk::gdk::Rectangle], x: i32, y: i32) -> Option<Rect> {
    monitors
        .iter()
        .find(|m| m.contains_point(x, y))
        .map(|m| Rect {
            x: m.x(),
            y: m.y(),
            w: m.width(),
            h: m.height(),
        })
}
#[test]
fn pointer_uses_the_correct_side_of_the_seam() {
    use gtk::gdk::Rectangle;
    let screens = [
        Rectangle::new(0, 0, 1920, 1080),
        Rectangle::new(1920, 100, 1280, 720),
    ];
    assert_eq!(monitor_at(&screens, 1919, 100).unwrap().x, 0);
    assert_eq!(
        monitor_at(&screens, 1920, 100),
        Some(Rect {
            x: 1920,
            y: 100,
            w: 1280,
            h: 720
        })
    );
    assert!(monitor_at(&screens, 1920, 99).is_none());
}

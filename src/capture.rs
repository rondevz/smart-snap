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
pub fn capture() -> Result<Frame, String> {
    read().map_err(|e| format!("Unable to capture the X11 desktop: {e}"))
}
fn read() -> Result<Frame, Box<dyn std::error::Error>> {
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
    let reply = conn
        .get_image(ImageFormat::Z_PIXMAP, root.root, 0, 0, w, h, u32::MAX)?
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
    pub fn changed(&self) -> bool {
        self.current().as_ref() != Some(&self.monitors)
    }
}

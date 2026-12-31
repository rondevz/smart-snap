use crate::selection::Rect;
use gtk::{gdk, gio, glib, prelude::*};
use std::{cell::Cell, path::Path, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::{
        shape::{ConnectionExt as _, SK, SO},
        xproto::*,
    },
    wrapper::ConnectionExt as _,
};

thread_local! {
    static FLASH: Cell<Option<glib::SourceId>> = const { Cell::new(None) };
}

pub fn clear_flash() {
    if let Some(timer) = FLASH.take() {
        timer.remove();
    }
}

pub fn copied(area: Rect) {
    let Some(settings) = gtk::Settings::default() else {
        return;
    };
    if settings.is_gtk_enable_event_sounds() {
        gio::spawn_blocking(|| {
            if let Err(e) = std::process::Command::new("canberra-gtk-play")
                .args(["-i", "camera-shutter", "-V", "-8.0"])
                .status()
            {
                eprintln!("Could not play shutter sound: {e}");
            }
        });
    }
    if settings.is_gtk_enable_animations()
        && gdk::Display::default().is_some_and(|d| d.is_composited())
        && let Err(e) = flash(area)
    {
        eprintln!("Could not flash capture: {e}");
    }
}

fn flash(area: Rect) -> Result<(), Box<dyn std::error::Error>> {
    clear_flash();
    let (conn, screen) = x11rb::connect(None)?;
    let root = &conn.setup().roots[screen];
    let window = conn.generate_id()?;
    // An unmanaged, input-transparent window leaves focus and clicks untouched.
    conn.create_window(
        root.root_depth,
        window,
        root.root,
        area.x.try_into()?,
        area.y.try_into()?,
        area.w.try_into()?,
        area.h.try_into()?,
        0,
        WindowClass::INPUT_OUTPUT,
        root.root_visual,
        &CreateWindowAux::new()
            .background_pixel(root.white_pixel)
            .override_redirect(1),
    )?;
    conn.shape_rectangles(
        SO::SET,
        SK::INPUT,
        ClipOrdering::UNSORTED,
        window,
        0,
        0,
        &[],
    )?
    .check()?;
    let opacity = conn
        .intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?
        .reply()?
        .atom;
    conn.change_property32(
        PropMode::REPLACE,
        window,
        opacity,
        AtomEnum::CARDINAL,
        &[u32::MAX / 5],
    )?;
    conn.map_window(window)?;
    conn.flush()?;
    // Closing this dedicated connection destroys the overlay, even on cancellation.
    FLASH.set(Some(glib::timeout_add_local_once(
        Duration::from_millis(130),
        move || {
            FLASH.take();
            drop(conn);
        },
    )));
    Ok(())
}

pub fn saved(app: &gtk::Application, path: &Path) {
    let uri = gio::File::for_path(path).uri();
    let open = gio::SimpleAction::new("open-screenshot", None);
    open.connect_activate(move |_, _| {
        gio::AppInfo::launch_default_for_uri_async(
            &uri,
            None::<&gio::AppLaunchContext>,
            gio::Cancellable::NONE,
            |result| {
                if let Err(e) = result {
                    eprintln!("Could not open screenshot: {e}");
                }
            },
        );
    });
    app.add_action(&open);
    let note = gio::Notification::new("Screenshot copied and saved");
    note.set_body(Some(&path.file_name().unwrap().to_string_lossy()));
    note.set_default_action("app.open-screenshot");
    note.add_button("Open screenshot", "app.open-screenshot");
    app.send_notification(Some("screenshot"), &note);
}

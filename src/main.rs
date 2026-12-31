mod capture;
mod clipboard;
mod editor;
mod feedback;
mod marks;
mod screenshots;
mod selection;
mod session;
mod shortcut;
use gtk::{gdk, gio, glib, prelude::*};
use std::{cell::RefCell, rc::Rc};

fn main() -> glib::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args != ["shortcut", "disable"]
        && (std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
            || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
            || std::env::var_os("DISPLAY").is_none())
    {
        eprintln!("Smart Snap requires a GNOME on Xorg session.");
        return glib::ExitCode::FAILURE;
    }
    if args == ["shortcut", "disable"] || args == ["shortcut", "enable"] {
        return match shortcut::configure(args[1] == "enable") {
            Ok(()) => glib::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                glib::ExitCode::FAILURE
            }
        };
    }
    if !args.is_empty() && args != ["capture"] && args != ["monitor"] {
        eprintln!("Usage: smart-snap [capture | monitor | shortcut enable | shortcut disable]");
        return glib::ExitCode::FAILURE;
    }
    let app = gtk::Application::builder()
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .application_id("io.github.rondevz.SmartSnap")
        .build();
    app.connect_startup(|a| {
        gtk::Window::set_default_icon_name("io.github.rondevz.SmartSnap");
        editor::install_style();
        clipboard::track(a)
    });
    // The Open action is available only while the clipboard owner is running.
    app.connect_shutdown(|app| app.withdraw_notification("screenshot"));
    let state = Rc::new(RefCell::new(session::Session::default()));
    let session = state.clone();
    app.connect_activate(move |app| start(app, &session, false));
    app.connect_command_line(move |app, line| {
        let quick = line.arguments().get(1).is_some_and(|arg| arg == "monitor");
        start(app, &state, quick);
        glib::ExitCode::SUCCESS.into()
    });
    let action = args.first().map(String::as_str).unwrap_or("capture");
    app.run_with_args(&["smart-snap", action])
}

fn start(app: &gtk::Application, state: &Rc<RefCell<session::Session>>, quick: bool) {
    if let Some(w) = app.active_window() {
        w.present();
        return;
    }
    let Some(id) = state.borrow_mut().begin() else {
        return;
    };
    feedback::clear_flash();
    let app = app.clone();
    let hold = app.hold();
    let state = state.clone();
    glib::spawn_future_local(async move {
        let _hold = hold;
        let layout = capture::Layout::watch();
        let region = if quick {
            layout
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|l| l.under_pointer())
                .map(Some)
        } else {
            Ok(None)
        };
        let frame = gio::spawn_blocking(move || {
            let region = region?;
            capture::capture(region).map(|frame| (frame, region))
        })
        .await
        .unwrap_or_else(|_| Err("Capture failed".into()));
        if !state.borrow().active(id) {
            return;
        }
        if quick {
            state.borrow_mut().cancel();
            let result = frame.and_then(|(frame, region)| {
                if layout?.changed() {
                    return Err("Display configuration changed. Capture again.".into());
                }
                let image = frame.surface().map_err(|e| e.to_string())?;
                let area = region.ok_or("No monitor selected")?;
                clipboard::publish(image).map(|texture| (texture, area))
            });
            match result {
                Ok((texture, area)) => screenshots::save(app, texture, area),
                Err(error) => {
                    eprintln!("{error}");
                    let note = gio::Notification::new("Could not capture monitor");
                    note.set_body(Some(&error));
                    app.send_notification(None, &note);
                }
            }
            return;
        }
        let window = gtk::ApplicationWindow::builder()
            .application(&app)
            .title("Smart Snap")
            .decorated(false)
            .build();
        let s = state.clone();
        window.connect_close_request(move |_| {
            s.borrow_mut().cancel();
            glib::Propagation::Proceed
        });
        let keys = gtk::EventControllerKey::new();
        let weak = window.downgrade();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                if let Some(w) = weak.upgrade() {
                    w.close()
                }
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(keys);
        if let Err(err) = frame.and_then(|(f, _)| show(&window, f, layout?)) {
            eprintln!("{err}");
            window.set_decorated(true);
            window.set_child(Some(&gtk::Label::new(Some(&format!(
                "{err}\nPress Escape and try again."
            )))));
        }
        window.present();
    });
}

fn show(
    window: &gtk::ApplicationWindow,
    frame: capture::Frame,
    layout: capture::Layout,
) -> Result<(), String> {
    let image = frame.surface().map_err(|e| e.to_string())?;
    editor::install(window, image, layout)?;
    window.connect_realize(|w| {
        if let Some(top) = w
            .surface()
            .and_then(|s| s.dynamic_cast::<gdk::Toplevel>().ok())
        {
            top.set_fullscreen_mode(gdk::FullscreenMode::AllMonitors);
        }
    });
    window.fullscreen();
    Ok(())
}

mod capture;
mod clipboard;
mod editor;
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
    if !args.is_empty() && args != ["capture"] {
        eprintln!("Usage: smart-snap [capture | shortcut enable | shortcut disable]");
        return glib::ExitCode::FAILURE;
    }
    let app = gtk::Application::builder()
        .application_id("io.github.rondevz.SmartSnap")
        .build();
    app.connect_startup(|a| {
        gtk::Window::set_default_icon_name("io.github.rondevz.SmartSnap");
        editor::install_style();
        clipboard::track(a)
    });
    let state = Rc::new(RefCell::new(session::Session::default()));
    app.connect_activate(move |app| {
        if let Some(w) = app.active_window() {
            w.present();
            return;
        }
        let Some(id) = state.borrow_mut().begin() else {
            return;
        };
        let app = app.clone();
        let hold = app.hold();
        let state = state.clone();
        glib::spawn_future_local(async move {
            let _hold = hold;
            let layout = capture::Layout::watch();
            let frame = gio::spawn_blocking(capture::capture)
                .await
                .unwrap_or_else(|_| Err("Capture failed".into()));
            if !state.borrow().active(id) {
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
            if let Err(err) = frame.and_then(|f| show(&window, f, layout?)) {
                eprintln!("{err}");
                window.set_decorated(true);
                window.set_child(Some(&gtk::Label::new(Some(&format!(
                    "{err}\nPress Escape and try again."
                )))));
            }
            window.present();
        });
    });
    app.run_with_args(&["smart-snap"])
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

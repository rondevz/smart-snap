use gtk::{gdk, gio, glib, prelude::*};
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

pub fn save(app: gtk::Application, texture: gdk::Texture, area: crate::selection::Rect) {
    crate::feedback::copied(area);
    // Finish writing even if another app takes the clipboard immediately.
    let hold = app.hold();
    let directory = glib::user_special_dir(glib::UserDirectory::Pictures)
        .filter(|path| path != &glib::home_dir())
        .unwrap_or_else(|| glib::home_dir().join("Pictures"))
        .join("Screenshots");
    let timestamp = glib::DateTime::now_local()
        .and_then(|now| now.format("%Y-%m-%d %H-%M-%S"))
        .map(|value| value.to_string())
        .unwrap_or_else(|_| glib::real_time().to_string());
    glib::spawn_future_local(async move {
        let _hold = hold;
        let result = gio::spawn_blocking(move || {
            write_png(&directory, &timestamp, &texture.save_to_png_bytes())
        })
        .await;
        let message = match result {
            Ok(Ok(path)) => return crate::feedback::saved(&app, &path),
            Ok(Err(err)) => err.to_string(),
            Err(_) => "The image encoder stopped unexpectedly.".to_owned(),
        };
        eprintln!("Could not save screenshot: {message}");
        let note = gio::Notification::new("Screenshot copied but not saved");
        note.set_body(Some(&message));
        app.send_notification(None, &note);
    });
}

fn write_png(directory: &Path, timestamp: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(directory)?;
    let mut index = 1;
    loop {
        let suffix = if index == 1 {
            String::new()
        } else {
            format!(" ({index})")
        };
        let path = directory.join(format!("Screenshot {timestamp}{suffix}.png"));
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                index += 1;
                continue;
            }
            Err(e) => return Err(e),
        };
        if let Err(e) = file.write_all(bytes) {
            let _ = fs::remove_file(path);
            return Err(e);
        }
        return Ok(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn captures_in_the_same_second_keep_both_files() {
        let root = std::env::temp_dir().join(format!("smart-snap-{}", glib::uuid_string_random()));
        fs::create_dir(&root).unwrap();
        let dir = root.join("Screenshots");
        write_png(&dir, "now", b"first").unwrap();
        let saved = write_png(&dir, "now", b"second").unwrap();
        assert_eq!(saved, dir.join("Screenshot now (2).png"));
        assert_eq!(fs::read(dir.join("Screenshot now.png")).unwrap(), b"first");
        assert_eq!(
            fs::read(dir.join("Screenshot now (2).png")).unwrap(),
            b"second"
        );
        fs::remove_dir_all(root).unwrap();
    }
}

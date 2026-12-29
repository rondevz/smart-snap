use gtk::{gio::Settings, glib, prelude::*};
use std::fs;
const SHELL: &str = "org.gnome.shell.keybindings";
const MEDIA: &str = "org.gnome.settings-daemon.plugins.media-keys";
const CUSTOM: &str = "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding";
const KEY: &str = "show-screenshot-ui";
const LIST: &str = "custom-keybindings";
const PATH: &str = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/smart-snap/";
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn without_print(keys: &[String]) -> Vec<String> {
    keys.iter()
        .filter(|s| s.as_str() != "Print")
        .cloned()
        .collect()
}
fn write<T: ToVariant>(settings: &Settings, key: &str, value: T) -> Result<()> {
    let v = value.to_variant();
    settings.set_value(key, &v)?;
    Settings::sync();
    if settings.value(key) != v {
        return Err(format!("Could not verify {key}").into());
    }
    Ok(())
}

fn restore_value(
    settings: &Settings,
    key: &str,
    original: &[String],
    was_default: bool,
) -> Result<()> {
    let expected = original.to_variant();
    if was_default && settings.default_value(key).as_ref() == Some(&expected) {
        settings.reset(key);
        Settings::sync();
        if settings.user_value(key).is_some() || settings.value(key) != expected {
            return Err(format!("Could not restore {key}").into());
        }
        Ok(())
    } else {
        write(settings, key, original)
    }
}

fn capture_command() -> Result<String> {
    let exe = std::env::current_exe()?;
    let command = format!(
        "{} capture",
        glib::shell_quote(exe)
            .to_str()
            .ok_or("Expected a UTF-8 path")?
    );
    Ok(command)
}

struct Binding {
    shell: Settings,
    media: Settings,
    custom: Settings,
    original: Vec<String>,
    command: String,
    defaults: (bool, bool),
}
impl Binding {
    fn backup(&self, command: &str) -> glib::GString {
        (&self.original, command, PATH, self.defaults)
            .to_variant()
            .print(true)
    }
    // Relocate a verified binding without releasing Print or recapturing
    // its already-disabled GNOME setting as the original value.
    fn relocate(&self, file: &std::path::Path) -> Result<()> {
        let command = capture_command()?;
        if command == self.command {
            return Ok(());
        }
        // Let Media Keys finish registering a just-created custom shortcut
        // before its command changes and triggers another registration.
        std::thread::sleep(std::time::Duration::from_millis(500));
        let pending = file.with_extension("pending");
        let mut out = fs::File::create_new(&pending)?;
        let result = (|| -> Result<()> {
            use std::io::Write;
            out.write_all(self.backup(&command).as_bytes())?;
            out.sync_all()?;
            if !self.installed() {
                return Err("Shortcut changed during migration".into());
            }
            write(&self.custom, "command", &command)?;
            if let Err(e) = fs::rename(&pending, file) {
                write(&self.custom, "command", &self.command)?;
                return Err(e.into());
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(pending);
        }
        result
    }
    fn fields(&self) -> [(&'static str, &str); 3] {
        [
            ("name", "Smart Snap"),
            ("command", &self.command),
            ("binding", "Print"),
        ]
    }
    fn paths(&self) -> Vec<String> {
        self.media.get(LIST)
    }
    fn native(&self) -> Vec<String> {
        self.shell.get(KEY)
    }
    fn installed(&self) -> bool {
        self.native() == without_print(&self.original)
            && self.paths().iter().any(|p| p == PATH)
            && self
                .fields()
                .iter()
                .all(|(k, v)| self.custom.string(k) == *v)
    }
    fn install(&self) -> Result<()> {
        for (k, v) in self.fields() {
            write(&self.custom, k, v)?;
        }
        write(&self.shell, KEY, without_print(&self.original))?;

        let mut paths = self.paths();
        paths.push(PATH.to_owned());
        write(&self.media, LIST, paths)?;
        if !self.installed() {
            return Err("Shortcut readback failed".into());
        }
        Ok(())
    }
    fn restore(&self) -> Result<()> {
        let native = self.native();
        if native != self.original && native != without_print(&self.original) {
            return Err("GNOME screenshot bindings changed externally. Backup retained.".into());
        }
        let mut paths = self.paths();
        let linked = paths.iter().any(|p| p == PATH);
        for (k, v) in self.fields() {
            let now = self.custom.string(k);
            if now != v && (linked || !now.is_empty()) {
                return Err(format!("Shortcut {k} changed externally. Backup retained.").into());
            }
        }
        if linked {
            paths.retain(|p| p != PATH);
            restore_value(&self.media, LIST, &paths, self.defaults.1)?;
            // Media Keys batches accelerator updates. A synchronous settings
            // write alone leaves the old Shell accelerator active briefly.
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        if native != self.original {
            if self.native() != native {
                return Err("Shortcut changed during restore. Backup retained.".into());
            }
            restore_value(&self.shell, KEY, &self.original, self.defaults.0)?;
        }
        for (k, _) in self.fields() {
            self.custom.reset(k);
        }
        Settings::sync();
        if self
            .fields()
            .iter()
            .any(|(k, _)| self.custom.user_value(k).is_some())
        {
            return Err("Could not clear shortcut. Backup retained.".into());
        }
        Ok(())
    }
}
pub fn configure(enable: bool) -> Result<()> {
    let source = gtk::gio::SettingsSchemaSource::default().ok_or("Missing settings service")?;
    for schema in [SHELL, MEDIA, CUSTOM] {
        source
            .lookup(schema, true)
            .ok_or("GNOME settings are required")?;
    }
    let dir = glib::user_config_dir().join("smart-snap");
    let file = dir.join("shortcut.backup");
    let shell = Settings::new(SHELL);
    let media = Settings::new(MEDIA);
    let custom = Settings::with_path(CUSTOM, PATH);
    if file.try_exists()? {
        let data = fs::read_to_string(&file)?;
        let (original, command, path, defaults) = glib::Variant::parse(None, &data)?
            .get::<(Vec<String>, String, String, (bool, bool))>()
            .ok_or("Invalid backup")?;
        if path != PATH {
            return Err("Unknown shortcut identity".into());
        }
        let b = Binding {
            shell,
            media,
            custom,
            original,
            command,
            defaults,
        };
        if enable {
            if b.installed() {
                return b.relocate(&file);
            }
            return Err(
                "Shortcut changed. Check settings and disable before enabling again.".into(),
            );
        }
        b.restore()?;
        fs::remove_file(file)?;
        return Ok(());
    }
    if !enable {
        return Ok(());
    }
    let command = capture_command()?;
    let original: Vec<String> = shell.get(KEY);
    let b = Binding {
        defaults: (
            shell.user_value(KEY).is_none(),
            media.user_value(LIST).is_none(),
        ),
        shell,
        media,
        custom,
        original,
        command,
    };
    if !b.original.iter().any(|k| k == "Print") {
        return Err("GNOME does not own bare Print. Check your shortcuts first.".into());
    }
    if b.fields()
        .iter()
        .any(|(k, _)| b.custom.user_value(k).is_some())
        || b.paths()
            .iter()
            .any(|p| p == PATH || Settings::with_path(CUSTOM, p).string("binding") == "Print")
    {
        return Err("An existing custom shortcut conflicts with Smart Snap".into());
    }
    fs::create_dir_all(dir)?;
    use std::io::Write;
    let mut out = fs::File::create_new(&file)?;
    out.write_all(b.backup(&b.command).as_bytes())?;
    out.sync_all()?;
    if let Err(err) = b.install() {
        b.restore()?;
        fs::remove_file(file)?;
        return Err(err);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keep_alternate_bindings() {
        assert_eq!(
            without_print(&["Print".into(), "<Super>p".into()]),
            ["<Super>p"]
        );
    }
}

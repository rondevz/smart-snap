use gtk::{gio::Settings, glib, prelude::*};
use std::fs;
const SHELL: &str = "org.gnome.shell.keybindings";
const MEDIA: &str = "org.gnome.settings-daemon.plugins.media-keys";
const CUSTOM: &str = "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding";

const LIST: &str = "custom-keybindings";
struct Shortcut {
    key: &'static str,
    accelerator: &'static str,
    name: &'static str,
    action: &'static str,
    path: &'static str,
    backup: &'static str,
}
const EDIT: Shortcut = Shortcut {
    key: "show-screenshot-ui",
    accelerator: "Print",
    name: "Smart Snap",
    action: "capture",
    path: "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/smart-snap/",
    backup: "shortcut.backup",
};
const QUICK: Shortcut = Shortcut {
    key: "screenshot",
    accelerator: "<Shift>Print",
    name: "Smart Snap — Capture monitor",
    action: "monitor",
    path: "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/smart-snap-monitor/",
    backup: "monitor.backup",
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn without_key(keys: &[String], accelerator: &str) -> Vec<String> {
    keys.iter()
        .filter(|s| s.as_str() != accelerator)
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

fn capture_command(action: &str) -> Result<String> {
    let exe = std::env::current_exe()?;
    let command = format!(
        "{} {action}",
        glib::shell_quote(exe)
            .to_str()
            .ok_or("Expected a UTF-8 path")?
    );
    Ok(command)
}

struct Binding {
    spec: &'static Shortcut,
    file: std::path::PathBuf,
    existing: bool,
    shell: Settings,
    media: Settings,
    custom: Settings,
    original: Vec<String>,
    command: String,
    defaults: (bool, bool),
}
impl Binding {
    fn backup(&self, command: &str) -> glib::GString {
        (&self.original, command, self.spec.path, self.defaults)
            .to_variant()
            .print(true)
    }
    // Relocate a verified binding without releasing Print or recapturing
    // its already-disabled GNOME setting as the original value.
    fn relocate(&self, command: String) -> Result<()> {
        let file = &self.file;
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
            ("name", self.spec.name),
            ("command", &self.command),
            ("binding", self.spec.accelerator),
        ]
    }
    fn paths(&self) -> Vec<String> {
        self.media.get(LIST)
    }
    fn native(&self) -> Vec<String> {
        self.shell.get(self.spec.key)
    }
    fn installed(&self) -> bool {
        self.native() == without_key(&self.original, self.spec.accelerator)
            && self.paths().iter().any(|p| p == self.spec.path)
            && self
                .fields()
                .iter()
                .all(|(k, v)| self.custom.string(k) == *v)
    }
    fn install(&self) -> Result<()> {
        for (k, v) in self.fields() {
            write(&self.custom, k, v)?;
        }
        write(
            &self.shell,
            self.spec.key,
            without_key(&self.original, self.spec.accelerator),
        )?;

        // Shell releases the native accelerator asynchronously. Registering
        // it with Media Keys too soon can leave a valid but inactive binding.
        std::thread::sleep(std::time::Duration::from_millis(500));
        let mut paths = self.paths();
        paths.push(self.spec.path.to_owned());
        write(&self.media, LIST, paths)?;
        if !self.installed() {
            return Err("Shortcut readback failed".into());
        }
        Ok(())
    }
    fn check_restore(&self) -> Result<()> {
        let native = self.native();
        if native != self.original && native != without_key(&self.original, self.spec.accelerator) {
            return Err("GNOME screenshot bindings changed externally. Backup retained.".into());
        }
        let paths = self.paths();
        let linked = paths.iter().any(|p| p == self.spec.path);
        for (k, v) in self.fields() {
            let now = self.custom.string(k);
            if now != v && (linked || !now.is_empty()) {
                return Err(format!("Shortcut {k} changed externally. Backup retained.").into());
            }
        }
        Ok(())
    }
    fn restore(&self) -> Result<()> {
        self.check_restore()?;
        let native = self.native();
        let mut paths = self.paths();
        if paths.iter().any(|p| p == self.spec.path) {
            paths.retain(|p| p != self.spec.path);
            restore_value(&self.media, LIST, &paths, self.defaults.1)?;
            // Media Keys batches accelerator updates. A synchronous settings
            // write alone leaves the old Shell accelerator active briefly.
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        if native != self.original {
            if self.native() != native {
                return Err("Shortcut changed during restore. Backup retained.".into());
            }
            restore_value(&self.shell, self.spec.key, &self.original, self.defaults.0)?;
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

    fn load(spec: &'static Shortcut, enable: bool) -> Result<Option<Self>> {
        let file = glib::user_config_dir().join("smart-snap").join(spec.backup);
        let shell = Settings::new(SHELL);
        let media = Settings::new(MEDIA);
        let custom = Settings::with_path(CUSTOM, spec.path);
        let existing = file.try_exists()?;
        let (original, command, defaults) = if existing {
            let data = fs::read_to_string(&file)?;
            let (original, command, path, defaults) = glib::Variant::parse(None, &data)?
                .get::<(Vec<String>, String, String, (bool, bool))>()
                .ok_or("Invalid backup")?;
            if path != spec.path {
                return Err("Unknown shortcut identity".into());
            }
            (original, command, defaults)
        } else {
            if media
                .get::<Vec<String>>(LIST)
                .iter()
                .any(|p| p == spec.path)
            {
                return Err(format!("Missing backup for {}", spec.name).into());
            }
            if !enable {
                return Ok(None);
            }
            (
                shell.get(spec.key),
                capture_command(spec.action)?,
                (
                    shell.user_value(spec.key).is_none(),
                    media.user_value(LIST).is_none(),
                ),
            )
        };
        let b = Self {
            spec,
            file,
            shell,
            media,
            custom,
            existing,
            original,
            command,
            defaults,
        };
        if !enable {
            b.check_restore()?;
        } else if existing && !b.installed() {
            return Err(format!(
                "{} changed externally. Check your shortcuts first.",
                spec.name
            )
            .into());
        } else if !existing
            && (!b.original.iter().any(|k| k == spec.accelerator)
                || b.fields()
                    .iter()
                    .any(|(k, _)| b.custom.user_value(k).is_some()))
        {
            return Err(format!(
                "Cannot safely replace {}. Check your GNOME shortcuts first.",
                spec.accelerator
            )
            .into());
        }
        if enable
            && b.paths().iter().any(|p| {
                p != spec.path
                    && Settings::with_path(CUSTOM, p).string("binding") == spec.accelerator
            })
        {
            return Err(format!("Another shortcut uses {}", spec.accelerator).into());
        }
        Ok(Some(b))
    }
    fn enable(&self) -> Result<()> {
        if self.existing {
            return self.relocate(capture_command(self.spec.action)?);
        }
        use std::io::Write;
        fs::create_dir_all(self.file.parent().unwrap())?;
        let mut out = fs::File::create_new(&self.file)?;
        out.write_all(self.backup(&self.command).as_bytes())?;
        out.sync_all()?;
        if let Err(err) = self.install() {
            self.disable()?;
            return Err(err);
        }
        Ok(())
    }
    fn disable(&self) -> Result<()> {
        self.restore()?;
        fs::remove_file(&self.file)?;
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

    // Validate both before changing either. Older installs have only the editor backup.
    let edit = Binding::load(&EDIT, enable)?;
    let quick = Binding::load(&QUICK, enable)?;
    if enable {
        let edit = edit.unwrap();
        let quick = quick.unwrap();
        edit.enable()?;
        if let Err(error) = quick.enable() {
            if edit.existing {
                let current = Binding::load(&EDIT, true)?.unwrap();
                current.relocate(edit.command)?;
            } else {
                edit.disable()?;
            }
            return Err(error);
        }
    } else {
        if let Some(b) = quick {
            b.disable()?;
        }
        if let Some(b) = edit {
            b.disable()?;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keep_alternate_bindings() {
        assert_eq!(
            without_key(&["Print".into(), "<Super>p".into()], EDIT.accelerator),
            ["<Super>p"]
        );
    }
}

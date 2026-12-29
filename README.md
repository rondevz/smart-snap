# Smart Snap

Capture a region, annotate it with arrows and text, and paste it into another application. Smart Snap uses Rust, GTK4, Cairo and X11. It keeps the screenshot in memory and does not write a screenshot file.

## Run on Ubuntu 24.04

Use a GNOME on Xorg session at 100% scaling. Wayland and mixed scaling are not supported. Install a recent stable Rust toolchain (Rust 1.88 or later with Cargo), then run from the project directory.

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libpango1.0-dev
cargo run --locked -- capture
```

Drag in either direction to select. Draw an arrow by dragging inside the crop. Press **T**, click inside the crop and type a note. **Ctrl+C** copies the region with any pending text and closes the editor. Paste with **Ctrl+V** in the destination app. The process stays available to serve the clipboard until another copy replaces it.

| Control | Action |
| --- | --- |
| S | Drag a new selection to replace the crop and its annotations |
| A | Draw arrows |
| T | Click to add or edit text, then press Enter to finish |
| Click or drag an annotation | Select or move it |
| Color dot | Cycle colors for the selected annotation or next mark |
| Ctrl+Z | Undo the last annotation change |
| Ctrl+C or Copy | Copy the finished image |
| Esc | Cancel without replacing the clipboard |

## Install or update

Run the following from the project directory as your desktop user in GNOME on Xorg. Ubuntu's Python 3 is used to generate the launcher.

```sh
./install.sh
```

This builds the locked release, installs a stable executable at `~/.local/bin/smart-snap`, adds a Smart Snap launcher and icon to your application menu, and binds bare Print Screen. Run it again after updating the source. A verified shortcut that points to a development binary is migrated without replacing the original GNOME settings backup.

GNOME retains the binding across logins. There is no autostart service. Keeping an image on the clipboard can keep the previous version running after an update. Replace the clipboard when you are done with the image. Press Print Screen again to launch the installed version.

To temporarily switch back to GNOME, run `~/.local/bin/smart-snap shortcut disable`. To re-enable, run `~/.local/bin/smart-snap shortcut enable`.

## Uninstall

```sh
./uninstall.sh
```

This restores the previous shortcut before removing the managed executable, launcher and icon. The source checkout stays intact. If GNOME settings have changed externally, removal stops to protect your changes.

Smart Snap records the original settings in `$XDG_CONFIG_HOME/smart-snap/shortcut.backup` (normally under `~/.config`). If external changes conflict, review GNOME Keyboard settings and the retained backup before retrying. Do not delete the backup while the shortcut is active.

See [verification](docs/agents/project-context.md#verification), the [GNOME walkthrough](docs/design/verification.md) and the [design brief](docs/design/capture-and-annotate.md).

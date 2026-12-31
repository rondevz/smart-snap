<div align="center">
  <img src="packaging/smart-snap.svg" width="72" height="72" alt="">
  <h1>Smart Snap</h1>
  <p>Capture a region or a whole monitor. Annotate it in Pulse or paste it straight into a chat.</p>
  <p><a href="https://github.com/rondevz/smart-snap/releases/tag/v0.5.0"><strong>Download v0.5.0 for Ubuntu</strong></a> · <a href="#install-or-update">Install</a> · <a href="#controls">Controls</a> · <a href="#build-from-source">Build from source</a></p>
</div>

![Smart Snap Pulse with a lime arrow and a “Launch day” note pointing to a spike in a sample traffic chart. A compact toolbar sits below the crop.](docs/smart-snap-pulse.png)

## Take a screenshot

| What you want | How to capture it |
| --- | --- |
| Share one monitor immediately | Move the pointer to that monitor and press **Shift+Print Screen**. Smart Snap copies and saves it without opening Pulse. |
| Annotate a whole monitor | Press **Print Screen**, move the pointer to the monitor and press **F**. |
| Capture a region | Press **Print Screen** and drag in either direction, even across two displays. |

In Pulse, drag to draw an arrow or press **T** and click to add a note. Press **Ctrl+C** to copy, save and close. Paste with **Ctrl+V**. Press **Esc** to cancel silently and keep your previous clipboard contents.

If your keyboard shares the Print Screen key with another function, hold **Fn** as well. While Pulse is open, either global shortcut brings your current edit forward. Use **F** there to select a full monitor.

### What happens after capture

- **Clipboard and PNG.** The clipboard and saved file contain the same image, including your annotations. The editor controls stay out of the image. PNGs go to `Screenshots` in your system Pictures folder (normally `~/Pictures/Screenshots`). Smart Snap creates the folder and adds a suffix when filenames collide.
- **Flash and sound.** A brief flash marks the captured area and the system shutter sound confirms the copy. Smart Snap respects the GTK animation and event sound preferences.
- **GNOME notification.** Click the notification to open the saved PNG. If saving fails, the image remains on the clipboard and the notification reports the error.

## Install or update

The prebuilt package targets **Ubuntu 24.04 on amd64 (x86-64), GNOME on Xorg, at 100% scale**. Wayland and mixed scaling are unsupported. The package uses GTK4, librsvg2-common, GNOME Settings and Python 3. The shutter sound uses `canberra-gtk-play` from `gnome-session-canberra` and the `sound-theme-freedesktop` package.

1. Download the [v0.5.0 archive](https://github.com/rondevz/smart-snap/releases/download/v0.5.0/smart-snap-v0.5.0-ubuntu-24.04-amd64.tar.gz) and [SHA256SUMS](https://github.com/rondevz/smart-snap/releases/download/v0.5.0/SHA256SUMS) into the same folder.
2. Open a terminal in that folder and run the following as your desktop user, without `sudo`.

```sh
sha256sum -c SHA256SUMS &&
tar -xzf smart-snap-v0.5.0-ubuntu-24.04-amd64.tar.gz &&
cd smart-snap-v0.5.0-ubuntu-24.04-amd64 &&
./install.sh
```

The installer updates the app in place at `~/.local/bin/smart-snap`, adds a launcher and assigns **Print Screen** and **Shift+Print Screen** across logins. If either shortcut conflicts with another binding, check GNOME Keyboard settings before retrying. Keep the extracted folder for uninstalling.

**Upgrading from an earlier release?** You can install directly over it. If the previous version is still serving a screenshot, paste it where needed, then copy some text to release the old process. Press Print Screen to launch Pulse.

## Controls

Pulse keeps annotation tools and **Copy** in one floating toolbar. Click the color circle to choose from seven colors and three sizes. Click the size indicator to cycle through the options, or scroll over the toolbar to adjust the arrow width or text size.

Select an annotation to change its style. Press **A** or **T** to style the next one instead.

| Action | Control |
| --- | --- |
| Select the monitor under the pointer in Pulse | **F** outside a text entry. Annotations stay anchored and **Ctrl+Z** restores the previous crop |
| Draw an arrow | **A**, then drag inside the crop |
| Add or edit a note | **T**, click, type, then press **Enter** |
| Select or move an annotation | Click or drag it |
| Resize while keeping annotations in place | Drag a corner. Expand again to reveal hidden marks |
| Start a fresh crop | Drag from outside the current crop, or press **S** and drag |
| Undo or redo an edit, resize or replacement | **Ctrl+Z** or **Ctrl+Shift+Z** |
| Navigate and activate controls | **Tab**, **Shift+Tab** and **Space** |
| Copy, save and close, including unfinished text | **Ctrl+C** or **Copy**. During a drag, copying waits for a valid selection on release |
| Cancel and preserve the clipboard | **Esc** |

## Restore shortcuts or uninstall

To return the managed screenshot shortcuts to GNOME while keeping Smart Snap installed, run `~/.local/bin/smart-snap shortcut disable`. Run `~/.local/bin/smart-snap shortcut enable` to assign them again.

To remove Smart Snap and restore both previous shortcuts, run `./uninstall.sh` from the extracted folder or source checkout. If another app has changed the shortcut, removal stops to protect your settings. Review GNOME Keyboard settings before retrying. Keep `shortcut.backup` and, when present, `monitor.backup` in `$XDG_CONFIG_HOME/smart-snap` (normally `~/.config/smart-snap`) while the bindings are active.

## Build from source

Smart Snap uses Rust, GTK4, Cairo and X11. With Rust 1.88 or newer and Cargo installed, run these commands from the repository root to try the editor without changing Print Screen.

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libpango1.0-dev librsvg2-common gnome-session-canberra sound-theme-freedesktop
cargo run --locked -- capture
```

Use `cargo run --locked -- monitor` to try immediate capture. Run `./install.sh` from the repository root to install the binary and assign Print Screen and Shift+Print Screen. The installer checks both shortcuts before changing either one. Run it again after updating the source to upgrade.

[Development checks](docs/agents/project-context.md#verification) · [Studio walkthrough (v0.2.0)](docs/design/studio-verification.md) · [Capture architecture](docs/design/capture-and-annotate.md)

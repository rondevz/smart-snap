<div align="center">
  <img src="packaging/smart-snap.svg" width="72" height="72" alt="">
  <h1>Smart Snap</h1>
  <p>Capture a region, point out what matters, and paste it straight into a chat.</p>
  <p><a href="https://github.com/rondevz/smart-snap/releases/tag/v0.3.0"><strong>Download v0.3.0 for Ubuntu</strong></a> · <a href="#install-or-update">Install</a> · <a href="#controls">Controls</a> · <a href="#build-from-source">Build from source</a></p>
</div>

![Smart Snap Studio with a lime arrow and a “Launch day” note pointing to a spike in a sample traffic chart. The tool strip sits beside the crop and the color palette below it.](docs/smart-snap-studio.png)

Press **Print Screen** and drag across one or two displays. Draw an arrow, or press **T** and click to add a note. **Ctrl+C** copies the annotated crop and closes the editor. Paste with **Ctrl+V** wherever you need it.

Only the crop and your annotations reach the clipboard. The toolbars and selection handles stay out of the image.

**Automatic saving.** Each successful copy also saves a PNG in the Screenshots folder inside your system Pictures directory (normally `~/Pictures/Screenshots`). Smart Snap creates the folder as needed and keeps both files if two captures share a timestamp. Press **Esc** to cancel without saving. If saving fails, the clipboard still holds the image.

## Install or update

The prebuilt package targets **Ubuntu 24.04 on amd64 (x86-64), GNOME on Xorg, at 100% scale**. Wayland and mixed scaling are unsupported. The package uses GTK4, librsvg2-common, GNOME Settings and Python 3.

1. Download the [v0.3.0 archive](https://github.com/rondevz/smart-snap/releases/download/v0.3.0/smart-snap-v0.3.0-ubuntu-24.04-amd64.tar.gz) and [SHA256SUMS](https://github.com/rondevz/smart-snap/releases/download/v0.3.0/SHA256SUMS) into the same folder.
2. Open a terminal in that folder and run the following as your desktop user, without `sudo`.

```sh
sha256sum -c SHA256SUMS &&
tar -xzf smart-snap-v0.3.0-ubuntu-24.04-amd64.tar.gz &&
cd smart-snap-v0.3.0-ubuntu-24.04-amd64 &&
./install.sh
```

The installer updates the app in place at `~/.local/bin/smart-snap`, adds a launcher and assigns **Print Screen** across logins. Keep the extracted folder for uninstalling.

**Upgrading from an earlier release?** You can install directly over it. If the previous version is still serving a screenshot, paste it where needed, then copy some text to release the old process. Press Print Screen to launch Studio.

## Controls

Studio keeps the tools beside or above your selection. The second toolbar offers seven colors, three arrow widths or text sizes, and **Copy**. Select an annotation to change its style. Press **A** or **T** to style the next one instead.

| Action | Control |
| --- | --- |
| Draw an arrow | **A**, then drag inside the crop |
| Add or edit a note | **T**, click, type, then press **Enter** |
| Select or move an annotation | Click or drag it |
| Resize while keeping annotations in place | Drag a corner. Expand again to reveal hidden marks |
| Start a fresh crop | Drag from outside the current crop, or press **S** and drag |
| Undo or redo an edit, resize or replacement | **Ctrl+Z** or **Ctrl+Shift+Z** |
| Navigate and activate controls | **Tab**, **Shift+Tab** and **Space** |
| Copy, save and close, including unfinished text | **Ctrl+C** or **Copy**. During a drag, copying waits for a valid selection on release |
| Cancel and preserve the clipboard | **Esc** |

## Restore Print Screen

To return Print Screen to GNOME while keeping Smart Snap installed, run `~/.local/bin/smart-snap shortcut disable`. Run `~/.local/bin/smart-snap shortcut enable` to assign it again.

To remove Smart Snap and restore the previous shortcut, run `./uninstall.sh` from the extracted folder or source checkout. If another app has changed the shortcut, removal stops to protect your settings. Review GNOME Keyboard settings before retrying. Keep the backup at `$XDG_CONFIG_HOME/smart-snap/shortcut.backup` (normally `~/.config/smart-snap/shortcut.backup`) while the binding is active.

## Build from source

Smart Snap uses Rust, GTK4, Cairo and X11. With Rust 1.88 or newer and Cargo installed, run these commands from the repository root to try the editor without changing Print Screen.

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libpango1.0-dev librsvg2-common
cargo run --locked -- capture
```

Run `./install.sh` from the repository root to build and install the release binary. Run it again after updating the source to upgrade.

[Development checks](docs/agents/project-context.md#verification) · [Studio walkthrough](docs/design/studio-verification.md) · [Capture architecture](docs/design/capture-and-annotate.md)

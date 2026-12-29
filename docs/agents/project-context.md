# Smart Snap

Smart Snap will help Ubuntu users annotate screenshots quickly.

## First workflow and acceptance criteria

Press **Print Screen**, select a region, add an arrow and text, then press **Ctrl+C**. Pasting into a chat should show only the selected region with both annotations in place, without requiring the user to save a file. Users must be able to restore the original GNOME shortcut.

## Technology

- Initial desktop environment observed during setup — Ubuntu 24.04, GNOME 46, and X11.
- Selected stack for the first version — Rust, GTK4, and Cairo.
- Open decisions — Wayland support and distribution.

## Verification

The project has no application code, launch or reset commands, tests, project hooks, CI, or designated location for test evidence yet. The proposed first test uses a synthetic image to verify crop boundaries and annotation positions.

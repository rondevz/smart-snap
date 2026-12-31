# Smart Snap

Smart Snap helps Ubuntu users annotate screenshots quickly.

## First workflow and acceptance criteria

Press **Print Screen**, select a region, add an arrow and text, then press **Ctrl+C**. Pasting into a chat should show only the selected region with both annotations in place, without requiring the user to save a file. Users must be able to restore the original GNOME shortcut.

## Technology

- Initial desktop environment observed during setup — Ubuntu 24.04, GNOME 46, and X11.
- Selected stack for the first version — Rust, GTK4, and Cairo.
- Open decisions — Wayland support and distribution.

## Verification

Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` from the root. Use `cargo fmt` separately to apply formatting. These are local checks. No Git hooks or CI jobs are configured.

Run `cargo run --locked -- capture` under GNOME X11. Escape cancels the session. Replacing the clipboard releases an idle instance. See [setup and shortcut recovery](../../README.md) and the [integrated walkthrough and evidence](../design/studio-verification.md). Unit tests cover session cancellation, crop geometry, composition, toolbar placement, undo/redo, resize anchors, mark styling, pending text and shortcut filtering. Native GTK behavior and shortcut restoration require the desktop walkthrough.

Run `./tests/install.sh` as a regular user with Python 3 and desktop-file-utils for the installer lifecycle. It uses a temporary home and isolated GSettings keyfile. Separately verify actual Print dispatch, the launcher and shortcut restoration in disposable GNOME sessions.

# Studio verification

Observed on 2026-12-29 in the working tree based on `ab40ecf`. Compare with the [v0.1.0 walkthrough](verification.md) and [approved Studio design](https://github.com/rondevz/smart-snap/blob/3c8969854235ed58bdc5a836f83bd8deefacb2b5/docs/design/studio.md).

## Environment

Ubuntu 24.04.5 LTS, GNOME Shell 46.0, GTK 4.14.5, X11 and the Cairo renderer. Xvfb provided a 3840 × 1080 root with two adjacent 1920 × 1080 XRandR logical monitors at 1×. The shell, Media Keys, Smart Snap and Chrome used a disposable home, private session bus and synthetic content. Xdotool supplied keyboard and pointer input. The installed application and the user's shortcuts were left in place.

## Repeat the checks

1. Build with `cargo build --locked`. In the disposable session, run `target/debug/smart-snap capture`. Select regions on the Code and Browser samples from variant B. Check both toolbar layouts and all four corners. Drag to both outer desktop edges and read the copied PNG dimensions.
2. Draw three arrows with different widths. Click the middle arrow, choose cyan, undo and redo with the buttons. Add “Atención”, try each text size, choose amber and move it by grabbing the enlarged text. Compare the preview with the clipboard. Press S and replace the crop. Use Ctrl+Z and Ctrl+Shift+Z to travel through the change.
3. Drag from (2100, 500) to (1800, 300). Start an arrow at (1930, 380). Move the top left to (1850, 320), exercise the other corners and return to those bounds. Shrink past the arrow and expand. Undo and redo, then use Copy.
4. Navigate from tools to properties with Tab and activate a swatch with Space. Type “sat Atención” into a note. Copy while the entry has focus. Repeat navigation on a short selection with GTK animations disabled. Verify the effective setting with `gtk4-query-settings`.
5. Repeat steps 2–5 of the baseline walkthrough in the isolated session, including the second Print while typing. Paste into an unsent local draft twice, cancel a new capture and paste again. Disable the binding, allow Media Keys to release it and press Print.

## Results

| Issue | Observation |
| --- | --- |
| #9 | The light surfaces, SVG tools, lavender selection and dark Copy matched B on [Code](evidence/studio/code.png) and [Browser](evidence/studio/browser.png). The short crop used horizontal tools. Both groups stayed on one logical monitor in the [desktop view](evidence/studio/desktop.png). The exported desktop measured 3840 × 1080 after correcting the exclusive right and bottom bounds. |
| #10 | Keyboard history restored a replaced crop and arrow. The buttons reversed and reapplied a color change. Automated tests also covered moves, text edits, no-ops, branching and independent style steps. |
| #11–12 | Only the middle arrow changed to cyan. All three widths and the moved 32 px note matched between [editor](evidence/studio/styles-editor.png) and [clipboard](evidence/studio/styles.png). The annotation handle was absent from the PNG. |
| #13 | After clipping and expanding, the arrow returned at local (80, 60) in a 250 × 180 crop. Compare [after redo](evidence/studio/after-redo.png) with the [Copy result](evidence/studio/resized.png). A regression test checks the negative local coordinate while clipped. |
| #14 | Tab and Space reached the palette in both layouts. Typed shortcut letters and accents survived pending copy. GTK reported animations enabled and disabled in separate runs. The isolated session used a GTK settings file to enforce the disabled state because changing GNOME settings alone did not propagate. |
| #15 | Repeated Print preserved [pending text](evidence/studio/editing.png). The draft received three 300 × 200 images, including the paste after cancellation. Compare the [Studio PNG](evidence/studio/pasted.png) with the [baseline PNG](evidence/pasted.png). After shortcut restoration, Print focused GNOME Shell's screenshot UI. |

A temporary copy of the source forced rendering and clipboard publication to fail on consecutive attempts with pending text. Both attempts left Smart Snap open. The next copy produced a byte-identical PNG to the successful control run. These failures were simulated. No fault switches ship in the application.

## Follow-up checks on 2026-12-30

Dragging from outside the crop with Text active replaced the selection. Undo and redo restored the expected bounds and the exported PNG measured 260 × 170. The unit tests also cover an outside click with no movement and the Arrow tool.

On a disposable 1280 × 800 GNOME X11 display, Ctrl+C during a drag previously left the window open without a PNG. The same interaction now copies a 410 × 320 image on release. An empty replacement discards the request. Compare the [final editor with a circular palette ring](evidence/studio/final-editor.png) and [clipboard output](evidence/studio/final-copy.png). Earlier screenshots show the palette before the ring adjustment.

Passing checks included `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (16 tests), `cargo build --locked` and `./tests/install.sh` with an isolated home and GSettings keyfile.

The checks used virtual outputs and an offline draft. Physical monitor behavior, screen reader announcements, animation timing on hardware, Wayland and mixed scaling were not evaluated.

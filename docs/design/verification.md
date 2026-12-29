# Capture and annotate verification

Observed on 2026-12-29 in the working tree based on `7035f52`. Use the [agreed workflow and variant A](capture-and-annotate.md) when repeating this check.

## Environment

Ubuntu 24.04, GNOME Shell 46 on a disposable X11 display, GTK 4.14, Rust 1.96. Xvfb provided a 3840 × 1080 desktop with adjacent 1920 × 1080 XRandR monitors at 1×. GNOME Shell and Media Keys used a private session bus, settings profile and home directory. Keyboard and pointer events came from xdotool. The paste target was a local, unsent Chrome draft in a fresh profile. No account, network chat or production desktop content was used.

## Repeat the walkthrough

1. Start an isolated GNOME Xorg session, with synthetic content. Save the current GNOME screenshot shortcuts and custom shortcut list. Build with `cargo build --locked`. Run `target/debug/smart-snap capture` over a moving clock. Launch again and cancel with Escape.
2. Open a local HTML file containing `<div contenteditable="true" autofocus></div>` in Chrome. Focus the empty draft. Use `target/debug/smart-snap shortcut enable` twice from the same session. Focus the draft again.
3. Press Print. Drag from (1800, 300) to (2100, 500). Draw an arrow from (1830, 385) to (2040, 450). Press T, click (1820, 330) and type “Atención”. Press Print again while the note is pending. Press Ctrl+C.
4. Paste twice into the draft without sending. Press Print, cancel with Escape and paste a third time. Check the image count and natural dimensions. Compare against the preview for unwanted UI, clipping and annotation offsets. Repeat the selection in reverse using the Copy button.
5. Replace the clipboard externally. Disable with `target/debug/smart-snap shortcut disable`. Compare the settings to the original snapshot, then press Print and verify GNOME's own capture controls appear. Cancel.

## Observed results

| Issue | Evidence |
| --- | --- |
| #1 | Clock pixels changed before and after the overlay, and stayed identical across repeat activation. One window remained. A 16-bit display produced an explicit unsupported-format error and preserved the previous clipboard. An intentionally inverted cancellation assertion failed by name in a disposable copy. |
| #2 | Drags on both displays and across the seam worked. The two-color fixture changed from left to right at crop column 120 of 300. Removing a monitor canceled the capture after adding direct XRandR checks. |
| #3 | Toolbar stayed on one monitor at the seam, near opposite corners and for a desktop-sized region. Repeated PNG reads succeeded after dismissal. External clipboard replacement released the idle app and left an active capture open. |
| #4 | Enabling twice preserved the backup. A forced partial write rolled back. An external binding edit was preserved and reported. Immediate restore initially left Print unresponsive despite correct settings. After allowing Media Keys to release the shortcut, three consecutive cycles and the integrated run opened native GNOME capture on disable. Shift+Print and Alt+Print were unchanged. |
| #5 | Two arrows were drawn. Moving, undoing and recoloring one left the other intact. The exported arrow crossed the seam continuously. |
| #6 | Edited and moved text, undid the move and copied pending accented text. Temporary builds forced rendering and publication errors. Both kept the editor open. Retry produced a byte-identical PNG without duplicate text. |
| #7 | Three 300 × 200 images appeared in the unsent draft. Reverse selection plus Copy yielded the same PNG as Ctrl+C. The final local format check, Clippy with warnings denied and all seven tests passed. |

[Editor with pending input](evidence/editing.png) · [Resulting clipboard PNG](evidence/pasted.png)

This is a manual integration record. Hardware-specific compositor behavior, real messaging services and mixed scaling were not verified. Shortcut release timing can vary with desktop load. Always verify dispatch after restoring bindings.

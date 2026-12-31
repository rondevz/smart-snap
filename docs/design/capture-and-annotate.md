# Capture and annotate

**Agreed · 2026-12-28 · inspected revision `daaa142`**

This brief owns the shared design for the [first workflow](../agents/project-context.md). The user chose automatic dismissal after copy and requested cross-monitor selection where practical. Under the user's delegated discretion, preserve active edits on repeated activation and prioritize reliable selection on either monitor if spanning proves impractical.

## Evidence and scope

The [project overview](../../README.md) describes a planned product. There is no implementation or test suite to extend. Reuse GNOME shortcut handling and the chosen Rust, GTK4 and Cairo stack. Target Ubuntu 24.04 with GNOME 46 on X11. Wayland capture, packaging, history and file export are outside this design.

Read-only checks on the target session found two adjacent 1920 × 1080 displays at x=0 and x=1920. XRandR and GDK agreed on geometry and GDK reported scale 1 on both. GNOME binds Print to show-screenshot-ui, Shift+Print to screenshot and Alt+Print to screenshot-window. No X11 CLIPBOARD_MANAGER owner was detected. [GTK clipboard persistence](https://docs.gtk.org/gdk4/method.Clipboard.store_async.html) can depend on a manager. These observations establish the test target. No screen pixels were read and no clipboard or shortcut changes were made.

## Journey and ownership

1. **Desktop integration** exposes a capture command and reversible shortcut setup. Prove direct launch first. On explicit enable, record the original affected bindings and the app's binding identity before modifying them. Transfer only bare Print to the capture command. Preserve unrelated shortcuts and existing custom entries. Verify writes, roll back partial setup, and retain recovery data on failure. Restore only app-owned changes on disable. Report conflicts instead of overwriting later user edits. Repeated setup must preserve the original backup.
2. **Application** routes capture requests to one GTK application instance. Session states are idle, acquiring, selecting, editing and publishing. A repeated request focuses the existing editor or coalesces with pending work. Never photograph the overlay. Escape before publication cancels the session and releases its buffers. Ignore stale completions from canceled sessions. Serialize publication so repeated input cannot publish twice.
3. **X11 acquisition** returns one immutable desktop frame with pixel bounds and monitor mappings before any overlay appears. Hide root-window access, pixel conversion, stride and display discovery here. A failed read or unsupported session returns an actionable error and resets to idle without replacing the clipboard. Keep X11 types out of editing and rendering.
4. **GTK presentation** shows the frozen desktop, dimming outside the drag. Map local logical input to desktop pixels using each viewport's origin and scale. Maintain one drag across the seam. A single spanning surface is the first approach. Synchronized per-monitor views of the same frame are an alternative if GNOME constrains window placement. Keep controls reachable on one monitor. On a display layout change before publication, cancel the active session, explain why and allow recapture.
5. **Editing session** owns the selection and ordered editable arrow and text objects. Normalize reverse drags, clamp to frame bounds and use half-open pixel rectangles. A zero-area release stays in selection. Convert positions to crop-local pixels by subtracting the selection origin once. Use the same coordinates for hit testing and drawing. Finish pending text on image copy. Keep the original pixels unchanged.
6. **Renderer** draws the selected pixels and annotations with the same Cairo composition and text layout for preview and export. Clip to the crop. Draw handles, toolbar, dimming and cursor only in the presentation pass. Ctrl+C requests a detached image exactly the size of the selection. Never retain a subview backed by the whole desktop for the clipboard.
7. **Clipboard owner** offers the image through GDK with PNG interoperability. Only after successful publication close the overlay, release the frame and edits, and return the session to idle. On rendering or publication failure keep the editor and show a retry action. Keep the application alive without a window while it owns the selection, serving repeated paste requests. Release that hold on ownership loss without interrupting a newer capture. A new successful copy replaces the previous payload. Canceling a new capture leaves the previous copy available. Starting with v0.3.0, a successful copy also starts a background PNG write to Pictures/Screenshots. Hold the application until the write completes and notify the user if it fails. No permanent background service.

## Selected interaction — A, floating toolbar

On 2026-12-28 the user selected A. In the reference scene, the floating toolbar leaves the entire crop visible while the side panel and radial menu overlap its right edge. After selection, center a compact horizontal toolbar below the crop. Prefer the space above when there is insufficient room below. For edge, full-screen and spanning selections, keep the entire toolbar reachable on one monitor and minimize overlap. Hide it during a drag and exclude it from the exported pixels.

Keep the reference order of Select, Arrow, Text, Color, Undo and Copy. Indicate the active tool and color, and give Copy a distinct button. The prototype switcher, simulated displays and copy preview are demonstration controls only. Successful copy still dismisses the editor.

The [published comparison](https://github.com/rondevz/smart-snap/blob/310f796613cfc30ea4279385ac662c7e8bd609ff/docs/design/capture-prototype.html) lives on branch `prototype/capture-controls` with `?variant=A` selected by default. Rebuild the interaction in GTK4. Verify placement near every screen edge and across the monitor seam, and confirm that repeated toolbar use never appears in the copied image.

## Implementation handoff

Reviewed against `7035f52` on 2026-12-29. The [approved issues](https://github.com/rondevz/smart-snap/issues) share these boundaries.

- #1 establishes one activation path. Both #2 (selection) and #4 (shortcut dispatch) reuse it. Direct launch must work before binding Print. Verify pointer continuity in #2 before relying on a spanning surface.
- #3 separates session lifetime from clipboard ownership. If capture A is copied, capture B starts and another app replaces A, release A without closing B. If B is canceled before replacement, A must still paste.
- #5 and #6 share crop-local objects, undo and composition. Finish pending text before rendering. If publication fails, retry from the same edits without inserting the text twice.
- #7 verifies the integrated shortcut and editor in a disposable GNOME session after #4 and #6. A simulated toolbar or a synthetic crop alone cannot establish native focus, clipboard lifetime or shortcut restoration.

## Trade-offs and validation

Single-agent comparison. A unified frame costs about 15.8 MiB at 3840 × 1080 with four bytes per pixel, excluding drawing buffers. It removes stitching and duplicate annotation handling. Pointer-monitor-only capture uses less memory but forces users to position the pointer before activation. Keeping a clipboard owner costs memory until replacement but avoids depending on successful handoff at process exit.

- First, test a synthetic two-color desktop. Drag from (1800, 300) to (2100, 500) and in reverse. Expect a 300 × 200 image with 120 columns from the left and 180 from the right. Check a continuous arrow across x=120, text placement, edge clipping, zero-area drags and absence of UI pixels.
- Before committing to overlay mechanics, verify focus, spanning and continuous pointer delivery on GNOME X11 in both directions. Test each monitor alone. If spanning fails, evaluate synchronized views. If still impractical, revisit only spanning and document the fallback of limiting a drag to its starting monitor. Mixed scales and gaps remain unverified. Reject unsupported mappings explicitly rather than exporting incorrect pixels.
- Verify repeated Print during acquisition and editing, Escape, topology changes and forced acquisition and publication failures. Retry without losing annotations on copy failure.
- Paste twice into another application after dismissal with no clipboard manager. Start and cancel a second capture, paste again, then replace the clipboard externally and verify that the idle process exits. Check that only the crop remains referenced after dismissal.
- In an isolated settings profile, test enable twice, rollback, disable, external edits and preservation of Shift+Print and Alt+Print. Verify actual shortcut dispatch in a disposable GNOME session.

The spec and dependent tickets must link this brief and preserve the relevant examples. Explorer should read it before implementation. Crate selection, internal types and widget layout remain local decisions. Reopen affected contracts if runtime tests contradict these assumptions. Maintain this document while dependent work relies on it.

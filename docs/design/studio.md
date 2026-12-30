# Studio · Smart Snap v0.2.0

**Approved design, 2026-12-29.** The design question was how to keep everyday annotation tools and their properties accessible while leaving the crop visible. The user selected **B — Studio** from five alternatives. Separate tool choice from styling so that changing colors or sizes does not require cycling through options.

Download [the standalone prototype](redesign-prototype.html) and open it locally. It starts on Studio. Use `?variant=B` or select B again after comparing alternatives. Try Dashboard, Code, Browser and Terminal. The HTML is disposable design evidence. Implement the behavior in the native GTK4 editor. Exclude the example scenes, variant switcher, file picker, baseline toggle and simulated copy preview.

## Scope and precedence

Studio replaces the single horizontal toolbar described in the [v0.1.0 architecture brief](capture-and-annotate.md#selected-interaction--a-floating-toolbar). Retain its [session, capture, rendering and clipboard contracts](capture-and-annotate.md#journey-and-ownership) with the editing changes below. This note takes precedence over incidental behavior in the demo. Keep the [first workflow](../agents/project-context.md) and [native verification baseline](verification.md). New drawing tools, Wayland support and packaging changes are outside this batch.

## Editing contract

- Use light warm surfaces, dark SVG icons, lavender active tool treatment and a prominent dark Copy action. Place Select, Arrow, Text, Undo and Redo vertically to the right. Switch to a horizontal strip above when space is tight. Place properties below, then above if necessary. Keep both groups reachable on one display, minimize overlap, and keep handles usable. Hide controls during a drag. Never export them.
- Show the seven swatches from B and three contextual choices for stroke width or text size. Selection determines which properties are shown. With no mark selected, apply changes to the next mark. Distinguish selected state beyond color. Keep preview, hit testing and exported pixels aligned.
- Keep one session history for crop bounds and ordered annotations. Undo with Ctrl+Z and redo with Ctrl+Shift+Z or the corresponding buttons. Commit one step per completed change, including a move, completed text edit, style change, resize or fresh selection. Do not record hover, focus, selection of an existing object or no-ops. New edits clear redo. Reuse the immutable desktop frame across history.
- Select starts a fresh crop and clears marks on a valid replacement. Undo restores both. Corner resizing keeps marks anchored to desktop pixels. Rebase crop-local coordinates by the old origin minus the new origin. Clip only for display and export. Reveal hidden content on expansion. An empty drag preserves the previous crop and marks.
- Preserve S, A, T, Escape and Ctrl+C. Keep keyboard focus visible, expose accessible names and hints, and honor reduced motion. Never delay dismissal for animation. Commit pending text exactly once even if copying fails and is retried.

## Verification example

On two adjacent 1920 × 1080 displays at 1×, select (1800, 300) to (2100, 500). The 300 × 200 crop has 120 left and 180 right columns. Place a mark at desktop (1930, 380). Moving the top-left corner to (1850, 320) makes the mark local (80, 60) instead of (130, 80). Verify the same anchor after undo, redo and paste. Test the inverse drag, edge placement, a small crop and full desktop. Compare light and dark samples with B, then repeat the native Print Screen to paste journey in an isolated GNOME X11 session.

Keep this branch available as the visual reference while the linked implementation issues depend on it.

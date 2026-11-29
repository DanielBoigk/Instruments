---
title: "T-006 — Spike: does Rune work as the GUI of a CLAP plugin?"
---
# T-006 — Spike: does Rune work as the GUI of a CLAP plugin?

**Status:** open · **Area:** rust, gui · **Depends on:** T-003 (a clack plugin that loads)

**Read for that:** [[adr-0006-gui-with-rune-egui-as-fallback|ADR-0006]], [[adr-0001-clap-first-with-clack|ADR-0001]], Rune's `crates/rune/README.md` and `crates/rune/src/platform/embed.rs` at the pinned rev, clack's GUI extension (`clack-extensions`, `gui`), baseview.

**What:** A throwaway plugin `spikes/rune-gui` (one gain parameter, one knob) implementing CLAP's `gui` extension: `create` → baseview child window in the host's parent; Rune renders into it; frames on a timer; host events → Rune input; knob drag → `params` change via a lock-free queue; parameter changes from the host (automation) → knob. Linux (X11, which CLAP hosts on Linux embed) first, then macOS (`LayerHost` on the baseview NSView's `CAMetalLayer`), then Windows. Same plugin with egui-baseview as the control.

**Done when:** a row per platform with the result, for each criterion:

1. The GUI shows inside the host's plugin window (Bitwig and Reaper), not as a separate window.
2. Open/close the GUI 20 times, two instances open at once, remove and re-add the plugin: no crash, no leaked windows.
3. Knob → parameter and automation → knob both work; the audio thread never waits on the GUI.
4. Resizing through the host works (CLAP `gui.set_size`, HiDPI scale).
5. Idle CPU of an open GUI (frames only while something moves) and binary size, compared with the egui control.
6. `clap-validator` passes.

Outcome: ADR-0006 accepted (Rune) or superseded by a new ADR (egui); missing Rune features filed upstream as issues.

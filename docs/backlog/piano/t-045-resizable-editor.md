---
title: "T-045 — Resizable editor: host and corner-grip resizing, the size kept in the project, layouts that reflow with the width"
---
# T-045 — Resizable editor: host and corner-grip resizing, the size kept in the project, layouts that reflow with the width

**Status:** open (page written, decisions proposed for the maintainer) · **Area:** rust · **Depends on:** T-044

**Read for that:** [[spec-003-piano-editor|Spec 003]] (*Window*, *Verification*), [[t-044-editor-play-shell|T-044]] (*Decisions*, *Outcome*), [[t-019-state-and-presets|T-019]] (D1: v4 sections), [[t-049-mts-esp-and-scala|T-049]] (the Microtuning group on Edit), `crates/piano/src/{gui.rs,gui/keyboard.rs,gui/tunings.rs,lib.rs}`, `crates/params/src/state.rs` (`EDIT`), `scripts/gui-smoke-test.sh`; the real APIs: `clack-extensions-0.2.0/src/gui/{plugin,host}.rs` (`can_resize`, `get_resize_hints`, `adjust_size`, `set_size`; host `request_resize`), `baseview-0.4.2/src/window.rs` (`Window::resize`) and `platform/x11/sizing.rs`, `egui-baseview-0.9.0/src/window.rs` (`resized`).

**Why:** the editor is fixed at 720 × 400 logical points (T-020 D4). Play is full at that size, so T-049 had to put Microtuning on Edit, and on large screens the controls and keyboard stay small. Spec 003 plans a resizable window with layouts that reflow.

## What

1. **CLAP resizing:** `can_resize` → true; `get_resize_hints` → both axes, no aspect-ratio constraint; `adjust_size` clamps to the limits (D3) in the host's units (physical pixels on Windows/X11, logical points on macOS: the same rule as today's `host_size`); `set_size` resizes the baseview window through `Window::resize` (physical on X11, as `window_size` does today because of baseview's X11 scale handling), and egui reflows on egui-baseview's `resized`. The window is created with `with_resizable(true)` so baseview does not pin X11 size hints to one size. A `set_size` before `set_parent` only stores the size.
2. **Corner grip** (D1): a small drawn grip at the bottom-right of the dock; dragging it calls the host's `request_resize` with the clamped size, and the window follows when the host answers with `set_size`. If the host refuses or lacks the call, the grip does nothing.
3. **Reflow** (D2, D4) from one pure function of the central region's logical width: *narrow* (< 700): one column of control groups, meters below, the middle region scrolling on its own; *standard* (700–999): today's two columns, meters below; *wide* (≥ 1000): two columns of controls, the stereo meters as a vertical pair at the right, and (D5) the Microtuning group on Play. Header and dock keep their height; the keyboard always spans the width (D6).
4. **Size in the project** (D3): the last size in the state's `EDIT` section, used by `get_size` when the editor next opens.

Out of scope: Edit's note list beside or above the inspector (Spec 003; it comes with the inspector in T-047, which reuses the width classes of item 3), octave zoom or scrolling of the keyboard (with T-046, when keys become click targets), a UI zoom setting (D2 b).

## Decisions (proposed, for the maintainer)

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **D1** | Who resizes | (a) **the host's window frame (`set_size`) plus a corner grip in the editor (`request_resize`)**; (b) the host's frame only; (c) (a) plus a menu of fixed sizes | **(a)**: several hosts give plugin windows no frame handle (and the later VST3/AU wrappers vary), so the grip is the one way that always exists; it is a few lines over the same path. (c) adds UI for what dragging already does |
| **D2** | What a larger window does | (a) **reflow: controls keep their ~14 pt size and the layout uses the space** (Spec 003's responsive layouts); (b) zoom: everything scales with the window, layout fixed; (c) both, zoom as a separate setting | **(a)**: what the Spec describes; the host's display scale already handles high-DPI. (b) is easy to add later (egui's zoom factor), but needs care: egui-baseview resizes the window when the zoom changes |
| **D3** | Limits, default, where the size is kept | (a) **default 720 × 400 (unchanged), minimum 480 × 360, maximum 2560 × 1600 logical points, free aspect; kept per project in `EDIT` version 2 `[2, theme, width u16, height u16]` (logical points), version 1 still read (default size); not in presets; a resize marks the state dirty**; (b) the same, size not kept (always opens at 720 × 400); (c) kept in a user-wide config file | **(a)**: a project reopens as it was left, like the theme (T-044 D1); 480 is the narrowest width where one column of controls (label 106 + slider 125 + value 80 + margins) still fits; free aspect because the middle scrolls |
| **D4** | Layout breakpoints | (a) **three width classes of the central region, < 700 / 700–999 / ≥ 1000 logical points, as in What 3; height only changes how much scrolls**; (b) continuous columns (as many as fit) | **(a)**: three tested layouts instead of open-ended ones; the classes are a pure function, unit-tested, and T-047 reuses them |
| **D5** | Microtuning on Play | (a) **in the wide class, Play also shows the Microtuning group (MTS-ESP switch, status, Scala choosers) as a third block under Tuning; Edit keeps it as now**; (b) Microtuning stays on Edit only | **(a)**: [[status|Status]] and T-049 put it on Edit only because Play was full; the same widgets in two tabs get distinct egui ids (`push_id` per tab) |
| **D6** | Keyboard | (a) **fit to the window's width at every size (as now: white-key width = width / 52); zoom and scrolling come with T-046**; (b) octave zoom now | **(a)**: the keyboard is display-only until T-046, so key size matters for reading, not hitting; at 480 points a white key is ~9 points, still readable for held/sounding marks |

## Done when

- The gates of AGENTS.md pass, including bundle, `clap-validator` and the GUI smoke test.
- Tests: `adjust_size` clamps to the limits at scales 1, 1.5, 2 in host units (and in logical points on macOS); `get_size` returns the stored size; `set_size` before `set_parent` is kept; the width-class function at its boundaries; `EDIT` v2 round-trip, v1 loads with the default size, a size outside the limits loads clamped, the size is not in presets; the layout still gives every table entry one control in group order in each class (and Microtuning on Play only in *wide*); a host test (clack-host) sees `can_resize` and the resize hints; `no_alloc` passes.
- The smoke test takes a size (`GUI_SMOKE_SIZE=WxH`) and resizes while a chord sounds; screenshots in light and dark at 720 × 400, 1100 × 600 and 480 × 360, and one at scale 2, attached to the outcome.
- The default sound is unchanged (golden test).

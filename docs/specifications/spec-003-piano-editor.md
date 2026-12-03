---
title: "Spec 003 — The piano's editor: a Play view for playing and watching, an Edit view for the model"
---
# Spec 003 — The piano's editor: a Play view for playing and watching, an Edit view for the model

> [!info] Status
> Written from the maintainer's UI specification and decisions (2026-12-03). **Orientation, not gospel:** build a version that runs first, then change details, experiment with design decisions or add alternatives. The same holds for the model: it is fitted now, not hand-tuned; editing it later (better bass strings, hammer strike point …) extends the fit rather than contradicting [[spec-001-physical-piano|Spec 001]]. The fixed Play shell is implemented in [[t-044-editor-play-shell#Outcome|T-044]].

## Goal

The editor serves two jobs: **playing** the instrument while watching its response, and **editing** its physical model precisely enough to compare small changes. It is built with egui in the plugin's window ([[adr-0006-gui-with-egui|ADR-0006]]), with the pinned egui version and the existing parameter and audio paths ([[t-025-crates-params|T-025]], [[t-016-parameter-changes-and-coefficient-swap|T-016]]).

## Decisions (maintainer, 2026-12-03)

| | Decision |
| --- | --- |
| **Colour** | Monochrome throughout. Chromatic colour, if any, only for the clip warning, which keeps its **CLIP** label. T-020's blue *undamped* bar becomes a monochrome mark. |
| **Name** | The library, bundle and host-visible plugin name stay *Instruments* / *Instruments Piano* (`PLUGIN_NAME`). Inside the opened editor the instrument is **MathStruct Piano**: a small `math𝄞truct` wordmark with *Piano* in a corner. |
| **Theme** | Light and dark. The choice is stored in the plugin state; until the user chooses, the editor follows the system setting where it can read one, else light. egui-baseview 0.9 does not fill egui's `RawInput::system_theme`, so the plugin reads the OS setting itself, when the editor opens and off the audio thread (Linux: the `org.freedesktop.appearance color-scheme` portal setting; macOS and Windows: their appearance settings). |

## Visual identity

- Editorial, monochrome. Light: paper `#F8F8F6`, ink `#171717`, secondary `#575757`, rules `#D6D6D2`. Dark: canvas `#171717`, ink `#F2F2EF`, secondary `#B7B7B1`, rules `#393938`. Contrast checked on the real widget surfaces. Whitespace and fine rules group controls; keyboard focus has an obvious outline.
- **Wordmark:** `math` · G clef (U+1D11E) · `truct`, in Liberation Serif; the clef from a bundled music font (Bravura) if Liberation lacks it. Baselines matched, clef scaled and offset optically, pulled left ~0.06–0.10 em; the gaps after *h* and before *t* judged separately, no touching strokes; checked at 100 %, 150 %, 200 % scale. Metrics local to the logo. A precomposed asset is acceptable if crisp at those scales. It is small, in a corner, not a header banner.
- Controls in a readable sans serif (~14 pt), tabular digits where practical.
- Bundled fonts (Liberation Serif, Bravura: both SIL OFL 1.1) ship with their licence notices, shown in the model/details panel with the model's attribution.
- Musical state is readable through geometry, marks and labels, never colour alone.

## Window

| Region | Contents |
| --- | --- |
| Header | Wordmark in a corner, model (later: preset) name, **Play** and **Edit** tabs |
| Play | Tuning, sound, output level, input status |
| Edit | Scope (Instrument → Note → String), parameter search, override marks, inspector |
| Bottom dock | Pedal states above the A0–C8 keyboard, visible in both tabs |

- At today's fixed **720 × 400** (T-020 D4) the core Play controls and the keyboard stay visible. A **resizable** window (T-045) adds: meters beside the controls when wide; stacked, with the middle region scrolling on its own, when narrow; a fit-to-window keyboard overview with octave zoom or horizontal scrolling for larger key targets; in Edit, note list and inspector side by side when wide, selector above inspector when compact.
- Switching tabs keeps the selected note, string and scroll positions.
- The model's name is in the header; version, source, fit provenance and licences (with the existing attribution) in a details popover or panel.

## Play

- **Controls:** A4 (`440.00 Hz`), **String sustain** (`1.00 ×`; today's *Sustain* parameter, a multiplier on the strings' decay, renamed so it does not read as the pedal; the id stays), Output gain (`0.0 dB`). Bounded sliders plus precise numeric entry, as T-020 already has. Spec 001's later controls (hammer, soundboard, mics, resonance, noises) appear on Play when they are *sound* settings a player adjusts, and in Edit's *Instrument* scope when they are model edits; the parameter table's group decides, so no GUI code per parameter.
- **Meters:** compact stereo, labelled L, R and dBFS; moving level and peak-hold marker distinguishable; a latched **CLIP** with a clear action (today: click). Labelled with what they measure (today: the plugin's output after Gain).
- **Pedals:** Sustain, Sostenuto, Soft side by side in the dock. Each shows Up / Down, a partial value only where the engine supports travel, and **unsupported** or **no input** distinctly from an observed Up. MIDI CC64, CC66, CC67 through the existing input path; the engine's effective state where it reports one, else labelled as raw input. Today the engine has only an on/off sustain (CC64 ≥ 64), so Sostenuto and Soft show as unsupported until T-010 adds them.
- **Keyboard:** held = fill or inset, sounding = dot or intensity mark, undamped = thin bottom bar; the marks coexist on a key and come from distinct runtime states the engine reports ([[t-020-piano-editor|T-020]] D1). A compact legend. In Edit, the selected note has its own outline.

### Keys played from the editor (T-046)

T-020 D5 made the keyboard display-only. When it plays: black keys win overlapping hit tests; notes owned by the editor are released when a gesture ends outside the dock, focus is lost or the view changes; external MIDI stays independent (ownership rules of [[t-043-piano-gain-and-note-ownership|T-043]]). In Edit a click **selects** a note without sound, and a separate **Audition** action plays it. A note picker (name or MIDI number) works without the painted keyboard. External MIDI plays in both tabs.

## Edit

The inspector follows **Instrument → Note → String** and names its target explicitly (*C4 · MIDI 60*, later *· String 2 of 3*). Each parameter shows its scope.

- **Instrument:** shared controls and defaults the engine exposes.
- **Note:** note-level controls and a compact summary; the note list shows name, MIDI number and override status, and jumps by name or number. Hammer and damper controls belong here unless the model has them per string.
- **String:** the selected string's fields grouped by physical meaning (tuning and unison, losses and decay, dispersion, coupling), each with the model's exact meaning and unit. **Deferred:** model format v2 has no physical strings: its string axis holds three *fitted components* per partial (`prompt`, `slow`, `slow_partner`; [[piano-model-file|Piano model file]]), and no per-key string count. The String scope waits for a model with strings (coupled unisons, T-010); it must then handle string counts varying across the keyboard and a change of model.

**Rows** come from parameter metadata (T-025's description, extended by scope): stable id, display name, scope, unit, range or validation rule, precision, step, help text, update behaviour. A row has label, precise value editor, unit, override mark, reset. Logarithmic only where the physical domain warrants it. Search over labels; a filter for modified values.

**Overrides:** where a value inherits (instrument → note → string) the row shows the effective value and its source; reset removes the local override and shows the inherited value. Elsewhere reset restores the loaded model's baseline. An explicit override equal to the inherited value stays an override. Edits are offsets on top of the fit; the factory model stays identifiable.

**Editing behaviour:** widget ids and drafts keyed by model identity, note, string and parameter id. Validation errors next to the field, the draft kept, the engine keeps the last valid value. Enter commits, Escape restores. Changes that are costly get an explicit **Apply** and show as pending until accepted (none is costly today: T-016's recompute takes milliseconds). One drag is one undo step where undo exists (in a plugin: the host's, through T-025's gestures).

**Presets:** saving a user preset keeps the factory model's provenance. Per-note (later per-string) edits go into T-019's state and preset format or a versioned extension keyed to model identity and stable ids; on load, incompatible targets are reported and compatible edits kept.

## egui and audio

- Native widgets for editable controls; custom painting for keyboard and meters. Interactive regions get labels and focus behaviour. egui-baseview 0.9 has no AccessKit bridge, so screen-reader names wait for one upstream; the labels are written now anyway.
- Inspector in a `ScrollArea`; the note list (88 rows) virtualised if needed. Scroll regions have stable ids.
- Meters, pedals and keys from a bounded telemetry snapshot (T-020's `EngineView`); edits through the existing real-time-safe store. No formatting, I/O, allocation-heavy work or model rebuild on the audio thread; continuous slider updates coalesced; rebuilds validated and prepared on a worker and published through T-016's swap. Changes to sounding notes follow the engine's policy, and the editor shows when a change takes effect where that matters.
- **Repaint:** ~30 fps while meters or key states move, a slow poll (~4 Hz) when idle, so no wake-up path from the audio thread is needed (refines T-020 D3).

## Tasks

| Task | Builds | Depends on |
| --- | --- | --- |
| T-044 | **Play shell** at the fixed 720 × 400: theme (light/dark, system default, in state), wordmark, monochrome marks, Play/Edit tabs (Edit a placeholder), dock with the three pedal slots, String sustain label, meter labels, model details panel with font notices, idle repaint | T-020 |
| T-045 | **Resizable editor** (CLAP `gui` resize through baseview and hosts) and the responsive layouts above | T-044 |
| T-046 | **Keys from the editor:** a GUI note queue with ownership, Audition, note picker, select-without-sound in Edit | T-044, T-043 |
| T-047 | **Inspector, Instrument and Note scopes:** a written override design (metadata with scope, per-key recompute, state keyed to model identity), note list, rows, reset and Apply semantics. String scope after T-010 | T-044, T-019 |

## Verification (for each task, as far as it reaches)

Light and dark screenshots at 720 × 400, a wider size (after T-045) and one high-DPI run; logo spacing, focus outline, readable units, independent scrolling. Notes held and released under sustain; half-pedal values once they exist; a note with fewer strings than its neighbour once strings exist. Editing one target changes only that target; invalid input leaves audio unchanged; Apply stalls neither UI nor audio; older presets still load after a format change.

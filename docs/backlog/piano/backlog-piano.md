---
title: "Piano — open tasks"
---
# Piano — open tasks

The physical-model piano.

**Pages:** [[spec-001-physical-piano|Spec 001]] · [[spec-003-piano-editor|Spec 003 (editor)]] · [[piano-00-overview|Piano series]] · [[piano-model-file|Piano model file]]

**Working notes** (drivers, engine, editor, data): [[piano-notes|Piano notes]].

Done tasks: [[done|Done]]. The rules: [[backlog|Backlog]].

| Task | What | Area | Depends on | Status |
| --- | --- | --- | --- | --- |
| T-010 | Piano M4/M5: coupled hammer, pedals, sympathetic resonance, noises (Salamander: key-release noises `rel1–88`, pedal noises), phantom partials; differentiable refinement and MAESTRO validation | julia, rust, piano | T-009 | open |
| T-012 | Spike (P-005): soundboard radiation responses from Salamander's two mics (residual method) vs a designed modal response | julia, piano | T-006 | open |
| T-022 | Evaluation protocol: held-out set, objective metrics, ABX and MUSHRA-style listening tests ([[testing-and-evaluation\|Testing and evaluation]]) | piano | T-007 | open |
| T-024 | Multithreading through CLAP's thread-pool extension — only if T-011 shows one core is not enough | rust | T-011, T-008 | open |
| T-029 | Quality levels and cost settings in the engine (culling, separate low partials, $f_\text{max}$, sympathetic multirate, engine rate cap, adaptive quality, offline Ultra via CLAP `render`) ([[piano-14-computational-cost\|Piano 14]]) | rust, piano | T-008, T-025 | open |
| T-030 | Piano settings export/import: write all user settings to a file and load them back (versioned, validated on load, file I/O off the audio thread), from the GUI | rust, piano | T-019, T-020 | open |
| [[t-035-velocity-timbre\|T-035]] | Piano: velocity dependence of the timbre: below the first layer darker as Salamander's v1–v3 (the layers already hold it above); hammer felt ($K$, $p$) and strike position as an analysis ([[piano-12-fitting-to-recordings\|Piano 12]] step 1 item 4) | julia, rust, piano | T-006 | in progress |
| T-045 | Resizable editor (CLAP `gui` resize through baseview and hosts) with Spec 003's responsive layouts | rust | T-044 | open |
| T-046 | Keys from the editor: GUI note queue with ownership, Audition, note picker, select-without-sound in Edit (Spec 003) | rust | T-044, T-043 | open |
| T-047 | Editor inspector, Instrument and Note scopes: override design (scoped metadata, per-key recompute, state keyed to model identity), note list, rows, reset, Apply; String scope after T-010 (Spec 003) | rust, piano | T-044, T-019 | open |
| T-049 | MTS-ESP microtuning (ODDSound client, per-note retuning at any time) and Scala `.scl` import | rust | T-018 | open |
| [[t-051-soft-layers-refit-experiment\|T-051]] | Experiment: Salamander's v1 and v2 as excitation layers of their own (refit, T-050 D1 c / T-035 D1 c), compared with T-035's tilt law | julia, piano | T-035 | open |

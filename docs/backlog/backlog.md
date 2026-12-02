---
title: "Backlog — all tasks, dependencies, and the flow per item"
---
# Backlog — all tasks, dependencies, and the flow per item

One page per task in this folder, following the [[t-nnn|task template]], and one row per task below; the next free number is **T-044**.

**Session rule:** one task per session, the one [[status|Status]] names. If the next task has only a row and no page yet, the first step is to write its page (template: [[t-nnn|task template]]: *Read for that*, *What*, *Done when*) and stop for the maintainer's review if anything in it is a real decision.

The flow per task: **tests first** → implement until the gates are green (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`; Julia: `julia --project=training -e 'using Pkg; Pkg.test()'`) → **update vault and backlog**; if the task changed the sound (model, engine, plugin DSP), refresh the demo renders ([[t-040-demo-renders|T-040]]): `cargo xtask render-demos`, a line in `demos/CHANGES.md`, and after the commit `scripts/publish-demos.sh` → [[status|Status]].

| Task | What | Area | Depends on | Status |
| --- | --- | --- | --- | --- |
| T-002 | Decide ADR-0002 and 0003 | decisions | — | done |
| [[t-003-cargo-workspace-and-first-clap-plugin\|T-003]] | Cargo workspace, `crates/dsp`, a first CLAP plugin on clack with an egui GUI, `xtask bundle`, `clap-validator` in the flake | rust | — | done (manual DAW check pending) |
| [[t-004-julia-project-and-model-file-export\|T-004]] | Julia project in `training/` with the generic model-file export (safetensors + manifest + golden vectors) | julia | — | done |
| T-005 | Golden-vector test in Rust; optional `ccall` parity test from Julia | rust, julia | T-003, T-004 | open |
| [[t-006-per-note-analysis-of-salamander\|T-006]] | Piano M1: per-note analysis of Salamander in Julia: onset, $f_0$, $B$, two-slope decays with beat rates per partial, both mics; smoothed over the keyboard ([[piano-12-fitting-to-recordings\|Piano 12]] step 1 items 1–3, step 2); results committed (CC BY 4.0) | julia, piano | T-004, T-014 | done |
| [[t-007-modal-reference-piano\|T-007]] | Piano M2: modal reference piano in Julia (offline render), golden vectors | julia, piano | T-037, T-038 | done |
| [[t-008-rust-engine-stage-1\|T-008]] | Piano M3: Rust engine stage 1 in `crates/dsp` for model format v1 (measured modal): 88 key states, delta-form complex one-poles (pulp SIMD), impulse excitation, complex mic gains, dampers and pedal, activity tracking; golden-vector tests. Hammer pulses, soundboard convolution and tuning controls come with format v2, T-017 and T-018 ([[piano-13-real-time-implementation\|Piano 13]]) | rust, piano | T-003, T-007, T-011, T-015 | done |
| [[t-009-piano-clap-plugin\|T-009]] | Piano M3: the piano CLAP plugin plays the v1 engine with the committed Salamander model compiled in; sustain pedal (CC 64); GUI content is T-020 | rust, piano | T-008 | done (manual DAW check pending) |
| T-010 | Piano M4/M5: coupled hammer, pedals, sympathetic resonance, noises (Salamander: key-release noises `rel1–88`, pedal noises), phantom partials; differentiable refinement and MAESTRO validation | julia, rust, piano | T-009 | open |
| [[t-011-spike-cpu-benchmark-of-the-modal-strings\|T-011]] | Spike (P-004): CPU benchmark of complex one-pole banks on 88 key states — `f32` vs `f64` in the bass, auto-vectorised vs `wide` vs `pulp`; precision test at 27.5 Hz; desktop **and Raspberry Pi 5** | rust, piano | T-003 | done (Pi 5 run pending) |
| T-012 | Spike (P-005): soundboard radiation responses from Salamander's two mics (residual method) vs a designed modal response | julia, piano | T-006 | open |
| [[t-013-spike-differentiable-fit-of-one-note\|T-013]] | Spike (P-006): Julia stack (DSP.jl, FFTW.jl, Optimisers.jl, Enzyme.jl) and an end-to-end differentiable fit of one note; recurrence vs closed form | julia, piano | T-004 | done (Salamander C4 pending T-014) |
| [[t-014-dataset-download-scripts\|T-014]] | Data: download scripts with checksums (Salamander, MAPS ISOL, a MAESTRO subset) into gitignored `data/` ([[adr-0007-licences-of-data-and-fitted-parameters\|ADR-0007]]) | julia | T-004 | done (MAPS checksums pending) |
| [[t-015-piano-model-file-v1\|T-015]] | Piano model file v1: Julia writer and Rust reader with full validation ([[piano-model-file\|Piano model file]]) | julia, rust | T-003, T-004 | done |
| [[t-016-parameter-changes-and-coefficient-swap\|T-016]] | Parameter changes while playing: state split from coefficients, recompute on a worker thread, wait-free swap that never frees on the audio thread; first controls *Sustain* and *A4* ([[piano-13-real-time-implementation\|Piano 13]]) | rust, piano | T-008, T-009 | done |
| T-017 | Zero-latency non-uniform partitioned convolution (fallback: reported latency) | rust | T-003 | open |
| T-018 | Velocity mapping (curve, MAESTRO calibration) and tuning (stretch from $B$, temperaments, optional MTS-ESP), built on T-016's recompute path (A4 is done there) | rust, julia | T-008, T-016 | open |
| T-019 | Plugin state and presets: versioned CLAP state, preset format | rust | T-009 | open |
| [[t-020-piano-editor\|T-020]] | GUI content in egui: controls of Spec 001, keyboard, meters | rust | T-009, T-025 | done (maintainer look at screenshot pending) |
| T-021 | CI: gates, golden vectors, `clap-validator`, `cargo deny`, benchmarks (reported), Julia tests; `nix develop .#pure` with Cachix ([[testing-and-evaluation\|Testing and evaluation]]) | ci | T-003, T-004 | in progress (Rust + Julia gates on Actions, without Nix) |
| T-022 | Evaluation protocol: held-out set, objective metrics, ABX and MUSHRA-style listening tests ([[testing-and-evaluation\|Testing and evaluation]]) | piano | T-007 | open |
| T-023 | Packaging and releases: bundles for three platforms, GitHub Releases, Nix package, macOS ad-hoc signing ([[releases\|Releases]]) | ci | T-009 | open |
| T-024 | Multithreading through CLAP's thread-pool extension — only if T-011 shows one core is not enough | rust | T-011, T-008 | open |
| [[t-025-crates-params\|T-025]] | `crates/params`: one parameter description (ids, ranges, units, groups, recompute class, formatting, state format) used by the plugin, the editor and later the standalone app ([[adr-0008-standalone-instrument-with-web-remote\|ADR-0008]]) | rust | T-003 | done |
| T-026 | Standalone app (`crates/standalone`): `cpal` audio, `midir` MIDI, the engine, settings file; Linux first ([[standalone-and-remote-control\|Standalone and remote]]) | rust | T-025, T-008 | open |
| T-027 | Spike, then build: Dioxus web remote over WebSocket served by the standalone app; pairing code; fallback plain HTML/JS | rust, web | T-026 | open |
| T-028 | Raspberry Pi 5: cross-build (Nix), USB audio interface, latency measurements, quality levels, Wi-Fi hotspot mode, Bluetooth LE MIDI | rust, ops | T-026, T-011 | open |
| T-029 | Quality levels and cost settings in the engine (culling, separate low partials, $f_\text{max}$, sympathetic multirate, engine rate cap, adaptive quality, offline Ultra via CLAP `render`) ([[piano-14-computational-cost\|Piano 14]]) | rust, piano | T-008, T-025 | open |
| T-030 | Piano settings export/import: write all user settings to a file and load them back (versioned, validated on load, file I/O off the audio thread), from the GUI | rust, piano | T-019, T-020 | open |
| T-031 | Electric piano: the piano's steps again — own spec, explanatory series, analysis and fitting, reference model, real-time engine, plugin. Starts only when the piano is completely finished | epiano | all piano tasks | open |
| T-032 | Hammond organ: the piano's steps again (spec, series, fitting, reference model, engine, plugin). Starts only when the piano is completely finished | organ | all piano tasks | open |
| T-033 | Pipe organ: the piano's steps again (spec, series, fitting, reference model, engine, plugin). Starts only when the piano is completely finished | organ | all piano tasks | open |
| T-034 | Synthesizer ([[spec-002-synthesizer\|Spec 002]]): the second implementation variant of each instrument from oscillators, modulators and learned SSM blocks, with a UI to edit the blocks. Last priority | synth | T-031, T-032, T-033 | open |
| T-035 | Piano: velocity dependence from Salamander's 16 layers: spectral slope vs velocity → hammer felt ($K$, $p$), comb notches → strike position ([[piano-12-fitting-to-recordings\|Piano 12]] step 1 item 4) | julia, piano | T-006 | open |
| [[t-036-differentiable-fit-on-real-notes\|T-036]] | Piano: the [[t-013-spike-differentiable-fit-of-one-note\|T-013]] differentiable fit on real notes (Salamander C4 first), started from T-006; adds mode pairs (beating), onset, noise floor ([[piano-12-fitting-to-recordings\|Piano 12]] step 3) | julia, piano | T-006 | done |
| [[t-037-keyboard-wide-differentiable-fit\|T-037]] | Piano: the keyboard-wide differentiable fit over curves (Piano 12 step 3): decay laws, $f_0$, $B$ as curves over the keys; both mics jointly with shared frequencies and rates; laws started from each sample's T-006 rates ([[t-036-differentiable-fit-on-real-notes\|T-036]] results) | julia, piano | T-036 | done |
| [[t-038-slow-tail-beyond-six-seconds\|T-038]] | Piano: the slow tail beyond 6 s: fit longer windows (bass and middle have 12–25 s before the fade) to reconcile T-037's slow T60 (~20 s at A0–C3, ~17 s at C4) with T-006's (30–45 s); decide which the curves carry ([[t-037-keyboard-wide-differentiable-fit\|T-037]] results) | julia, piano | T-037 | done |
| [[t-039-release-fit\|T-039]] | Piano: release fit from Salamander's 69 string-release samples (`harmL/S/V3`, 23 keys A0–D#6, 3 layers; `rel1–88` are key noises, for T-010): damped decay rates per partial as a law over the keys; replaces T-007's placeholder (T60 0.3 s) in the reference and the model file ([[piano-12-fitting-to-recordings\|Piano 12]] step 1 item 6, [[t-007-modal-reference-piano\|T-007]] H5) | julia, piano | T-007 | done |
| [[t-040-demo-renders\|T-040]] | Demo renders: 5–6 MIDI pieces in different styles (public-domain repertoire + pieces written in the repo) rendered offline with the plugin's engine and model, Ogg Vorbis on the `listening` branch (current + previous), refreshed by every task that changes the sound | rust, piano, docs | T-009 | done |
| [[t-041-piano-review-fixes\|T-041]] | Fix piano host integration and real-time clone behavior | rust | T-008, T-009 | done |
| [[t-042-hammer-contact-onset\|T-042]] | Piano: hammer contact at the onset: each strike spread over a measured contact time (Hann, 1–5 ms) as a per-mode rise to the fitted amplitude, instead of v1's impulse that clicks; model format v2 (`key.contact_s`), reference, golden vectors, engine | julia, rust, piano | T-007, T-008, T-009 | done |
| [[t-043-piano-gain-and-note-ownership\|T-043]] | Preserve pending Gain edits and overlapping piano note ownership | rust | T-041 | done |

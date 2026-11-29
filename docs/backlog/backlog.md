---
title: "Backlog — all tasks, dependencies, and the flow per item"
---
# Backlog — all tasks, dependencies, and the flow per item

One page per task in this folder, following the [[t-nnn|task template]], and one row per task below; the next free number is **T-011**.

The flow per task: **tests first** → implement until the gates are green (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`; Julia: `julia --project=training -e 'using Pkg; Pkg.test()'`) → **update vault and backlog**, then [[status|Status]].

| Task | What | Area | Depends on | Status |
| --- | --- | --- | --- | --- |
| [[t-001-write-spec-001\|T-001]] | Turn the specification document into Spec 001 | spec | — | open |
| T-002 | Decide ADR-0002 and 0003 | decisions | T-001 | done |
| T-003 | Cargo workspace: `dsp`, `model-format`, one CLAP plugin on clack with an egui GUI (egui-baseview), `xtask bundle`; CI with the gates and `clap-validator` | rust | T-002 | open |
| T-004 | Julia project in `training/`: model-file export (safetensors + manifest + golden vectors); Lux SSM later (Spec 002) | julia | — | open |
| T-005 | Golden-vector test in Rust; optional `ccall` parity test from Julia | rust, julia | T-003, T-004 | open |
| T-006 | Piano M1: download Salamander (and MAPS ISOL for research); per-note analysis in Julia: $f_0$, $B$, two-slope decays, velocity spectra ([[piano-12-fitting-to-recordings\|Piano 12]], steps 1–2) | julia, piano | T-004 | open |
| T-007 | Piano M2: modal reference piano in Julia (offline render), golden vectors | julia, piano | T-006 | open |
| T-008 | Piano M3: Rust modal strings, precomputed hammer, dampers, soundboard convolution in `crates/dsp`; golden-vector tests | rust, piano | T-003, T-007 | open |
| T-009 | Piano M3: the piano CLAP plugin with an egui GUI | rust, piano | T-008 | open |
| T-010 | Piano M4/M5: coupled hammer, pedals, sympathetic resonance, noises, phantom partials; differentiable refinement and MAESTRO validation | julia, rust, piano | T-009 | open |

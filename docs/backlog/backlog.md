---
title: "Backlog — the open tasks, and the flow per task"
---
# Backlog — the open tasks, and the flow per task

The tasks still to do, by category. Read only your category's page (linked in each heading) for the full row; finished tasks are in [[done|Done]]. The next free number is **T-052**.

**Session rule:** one task per session, the one [[status|Status]] names. If the task has no page yet, the first step is to write it (template: [[t-nnn|task template]]) in its category folder and stop for the maintainer's review if anything in it is a real decision.

**Flow per task:** **tests first** → implement until the gates are green (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`; Julia: `julia --project=training -e 'using Pkg; Pkg.test()'`) → **update vault and backlog**; if the task changed the sound (model, engine, plugin DSP), refresh the demo renders ([[t-040-demo-renders|T-040]]): `cargo xtask render-demos`, a line in `demos/CHANGES.md`, and after the commit `scripts/publish-demos.sh` → [[status|Status]].

**When a task is done:** remove it from this page and from its category page, and add it to [[done|Done]].

## [[backlog-platform|Platform (shared by all instruments)]]

- **T-005** Golden-vector test in Rust; optional `ccall` parity test — after T-003, T-004
- **T-017** Zero-latency partitioned convolution — after T-003
- **T-021** CI: remaining gates (`clap-validator`, `cargo deny`, benchmarks, Nix) — after T-003, T-004 (*in progress*)
- **T-023** Packaging and releases — after T-009
- **T-026** Standalone app (`cpal`, `midir`) — after T-025, T-008
- **T-027** Web remote for the standalone app — after T-026
- **T-028** Raspberry Pi 5 — after T-026, T-011

## [[backlog-piano|Piano]]

- **T-010** Coupled hammer, pedals, sympathetic resonance, noises, phantom partials — after T-009
- **T-012** Spike: soundboard radiation responses — after T-006
- **T-022** Evaluation protocol and listening tests — after T-007
- **T-024** Multithreading (only if one core is not enough) — after T-011, T-008
- **T-029** Quality levels and cost settings — after T-008, T-025
- **T-030** Settings export/import from the GUI — after T-019, T-020
- **T-035** [[t-035-velocity-timbre|Velocity dependence of the timbre]] — after T-006 (*in progress*)
- **T-045** Resizable editor — after T-044
- **T-046** Keys from the editor — after T-044, T-043
- **T-047** Editor inspector — after T-044, T-019
- **T-049** MTS-ESP and Scala import — after T-018
- **T-051** [[t-051-soft-layers-refit-experiment|Experiment: v1 and v2 as excitation layers]] — after T-035

## [[backlog-electric-piano|Electric piano]]

- **T-031** Electric piano: spec, series, fitting, model, engine, plugin — after all piano tasks

## [[backlog-hammond-organ|Hammond organ]]

- **T-032** Hammond organ: spec, series, fitting, model, engine, plugin — after all piano tasks

## [[backlog-pipe-organ|Pipe organ]]

- **T-033** Pipe organ: spec, series, fitting, model, engine, plugin — after all piano tasks

## [[backlog-synthesizer|Synthesizer]]

- **T-034** Synthesizer variant of each instrument (Spec 002) — after T-031, T-032, T-033

## Left over from done tasks

- Maintainer: CLAP and GUI gates of [[t-018-velocity-and-tuning|T-018]] (its page still says *in progress*); a look at the screenshots of [[t-020-piano-editor|T-020]] and [[t-044-editor-play-shell|T-044]].
- Maintainer: registration for the MAPS checksums ([[t-014-dataset-download-scripts|T-014]]).
- Raspberry Pi 5 run of the [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] benchmark.

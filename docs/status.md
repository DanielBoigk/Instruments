---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-003-cargo-workspace-and-first-clap-plugin|T-003]] done**: Cargo workspace with `crates/dsp` (the `Processor` trait; placeholder sine voices, one state per key), `crates/piano` (CLAP plugin on clack: notes, stereo out, *Gain* parameter with automation and gestures, versioned state, embedded egui editor) and `crates/xtask` (`cargo xtask bundle piano`). All gates green; clap-validator 0.4.1 (now in the flake) passes 35/35 applicable tests; an X11 GUI smoke test passes on Xvfb (`.#gui-test` shell). Only the manual check in a real DAW is open — the maintainer's step, see the T-003 page. Since then (planning only): [[adr-0008-standalone-instrument-with-web-remote|ADR-0008]] (proposed) — no Android/iOS app; a standalone instrument for PC/Raspberry Pi controlled from a phone through a Dioxus web UI; egui stays for the in-DAW editor; shared `crates/params`; tasks T-025–T-028, Pi 5 added to T-011. [[piano-14-computational-cost|Piano 14]]: living cost model with quality levels Ultra/High/Medium/Low (`tools/piano_cost_model.py`; High ≈ 1 GFLOP/s average, estimates until T-011 measures), task T-029.

## Next task

**[[t-004-julia-project-and-model-file-export|T-004]] — Julia project in `training/` with the generic model-file export.** After it: the spikes [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] (CPU) and [[t-013-spike-differentiable-fit-of-one-note|T-013]] (fitting), then [[t-014-dataset-download-scripts|T-014]] (data).

- **Read for that:** the [[t-004-julia-project-and-model-file-export|T-004 page]] and the pages it lists. Not needed: the piano series, the Rust code.

## Hints for the next session

- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments; GitHub's API is blocked there). It prints "Updated input" notices for the overridden inputs — harmless. First entry builds clap-validator from source (a few minutes, then cached).
- `nix develop .#pure` pins Julia too; T-004's tests should pass in both `default` and `pure`.
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's. See [[toolchain|Toolchain]].
- Plugin gates when touching Rust plugin code: bundle + `clap-validator`; GUI code: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh` (see [[testing-and-evaluation|Testing and evaluation]]).
- `just docs-serve` previews the vault on http://localhost:8080.

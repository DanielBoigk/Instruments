---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

Implementation planning completed for the physical piano: [[piano-13-real-time-implementation|Piano 13]] rewritten (88 key states instead of a voice pool, strings kept separate, complex one-pole resonators for `f32` precision, SIMD options, parameter-change classes, zero-latency convolution, velocity and tuning, threads); new pages [[piano-model-file|Piano model file]], [[testing-and-evaluation|Testing and evaluation]], [[releases|Releases]]; risks P-004–P-006 in the [[problem-log|Problem log]]; tasks T-011–T-024. Data licensing fixed in [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]]. Handover prepared for implementation: task pages for T-003, T-004, T-011, T-013, T-014; session rules, gates and git practice in AGENTS.md; `scripts/nix-develop-git.sh` for cloud sessions (tested). No code yet.

## Next task

**[[t-003-cargo-workspace-and-first-clap-plugin|T-003]] — Cargo workspace, `crates/dsp`, a first CLAP plugin on clack with an egui GUI, bundling, `clap-validator`.** After it: [[t-004-julia-project-and-model-file-export|T-004]], then the spikes [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] and [[t-013-spike-differentiable-fit-of-one-note|T-013]], and [[t-014-dataset-download-scripts|T-014]].

- **Read for that:** the [[t-003-cargo-workspace-and-first-clap-plugin|T-003 page]] and the pages it lists. Not needed: the piano series.
- The maintainer's spec document is still to come ([[t-001-write-spec-001|T-001]]); it does not block T-003.

## Hints for the next session

- `nix develop` (or `direnv allow`) gives the whole toolchain; `nix develop .#pure` pins Julia too. **Cloud sessions:** GitHub's API is blocked there, so use `scripts/nix-develop-git.sh` (same arguments); it fetches the locked inputs over git. The first run takes a few minutes (Rust toolchain, Julia download).
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's (~20 min first time). See [[toolchain|Toolchain]].
- `just docs-serve` previews the vault on http://localhost:8080.
- clack, baseview and egui-baseview are on crates.io (clack-plugin/-extensions 0.2, baseview 0.4, egui-baseview 0.9 as of Nov 2026); check their current versions and examples before writing code.

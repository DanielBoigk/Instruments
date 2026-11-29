---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] done (Pi 5 run pending)**: `spikes/modal-bench` (workspace member, not shipped) measures precision and throughput of complex one-pole banks; results and decision on the T-011 page. In short: `f32` complex one-poles in the **delta form** ($p-1$ stored; the plain form loses up to 5 % amplitude after 20 s at A0), **pulp** runtime dispatch with K = 4 vectors in flight: ~0.07 ns per resonator-sample on AVX-512, Ultra's dense passage 6–8 % of one core. No `f64` and no threads needed on the desktop. FTZ/DAZ is mandatory (subnormals: 130–220× slower). [[piano-13-real-time-implementation|Piano 13]], [[piano-14-computational-cost|Piano 14]], P-004 and `tools/piano_cost_model.py` carry the measured numbers.

## Next task

**[[t-013-spike-differentiable-fit-of-one-note|T-013]] — spike: differentiable fit of one note.** After it: [[t-014-dataset-download-scripts|T-014]] (data); T-005 (golden vectors in Rust) can start too. **For the maintainer:** run `nix develop -c cargo run --release -p modal-bench --bin scenario` on a Raspberry Pi 5 and enter the tables on the T-011 page (item 4).

- **Read for that:** the [[t-013-spike-differentiable-fit-of-one-note|T-013 page]], [[piano-12-fitting-to-recordings|Piano 12]] (steps 1 and 3), [[piano-13-real-time-implementation|Piano 13]] (the resonator the model must match: delta form), [[problem-log|P-006]]. Not needed: the Rust spike code.

## Hints for the next session

- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments; GitHub's API is blocked there). It prints "Updated input" notices for the overridden inputs — harmless. First entry builds clap-validator from source (a few minutes, then cached).
- Julia: `training/Manifest.toml` was resolved with Julia 1.13.4 (manifest format 2.1); on 1.10/1.11 Pkg may warn about the format or re-resolve — not yet tried. The registry and packages are fetched on first `Pkg.test()` (pkg.julialang.org works in cloud sessions).
- The cloud VM (4 vCPU Xeon, AVX-512) is noisy: benchmark numbers vary ±20 % between runs; compare kernels within one run.
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's. See [[toolchain|Toolchain]].
- Plugin gates when touching Rust plugin code: bundle + `clap-validator`; GUI code: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh` (see [[testing-and-evaluation|Testing and evaluation]]).
- `just docs-serve` previews the vault on http://localhost:8080.

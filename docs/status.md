---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-013-spike-differentiable-fit-of-one-note|T-013]] done (Salamander C4 pending T-014)**: `InstrumentsTraining.NoteFit` is a differentiable modal note: stiff-string partials, two-slope decay laws, rendered in closed form or with the delta-form recurrence. It uses Enzyme, FFTW (STFT loss with a hand-written adjoint) and Optimisers (Adam); DSP.jl was not needed. On a synthetic C4 it recovers every parameter ($f_0$ < 0.01 cent, decays < 3 %, amplitudes < 0.2 dB), but only with the partial-frequency term (STFT alone: 0 of 12 starts) and best with $f_0$, $B$ from the peak analysis. Recurrence and closed form give the same gradients to 1e-11 at the same cost (~0.27 s per step for 1.5 s); the **recurrence** is chosen. [[piano-12-fitting-to-recordings|Piano 12]] step 3 and P-006 (rescoped to real recordings) are updated.

## Next task

**[[t-014-dataset-download-scripts|T-014]] — dataset download scripts with checksums.** Then T-006 (per-note analysis, and the T-013 fit on Salamander C4). T-005 (golden vectors in Rust) can also start. **For the maintainer:** the Pi 5 run of T-011 is still open (`nix develop -c cargo run --release -p modal-bench --bin scenario`; tables on the T-011 page, item 4).

- **Read for that:** the [[t-014-dataset-download-scripts|T-014 page]], [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]], [[piano-12-fitting-to-recordings|Piano 12]] (datasets table). Not needed: `NoteFit` code.

## Hints for the next session

- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments; GitHub's API is blocked there). It prints "Updated input" notices for the overridden inputs — harmless. First entry builds clap-validator from source (a few minutes, then cached).
- Julia: `training/Manifest.toml` was resolved with Julia 1.13.4 (manifest format 2.1); on 1.10/1.11 Pkg may warn about the format or re-resolve — not yet tried. The registry and packages are fetched on first `Pkg.test()` (pkg.julialang.org works in cloud sessions).
- `Pkg.test()` now loads Enzyme (first run precompiles for a few minutes; tests ~30 s). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- The cloud VM (4 vCPU Xeon, AVX-512) is noisy: benchmark numbers vary ±20 % between runs; compare kernels within one run.
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's. See [[toolchain|Toolchain]].
- Plugin gates when touching Rust plugin code: bundle + `clap-validator`; GUI code: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh` (see [[testing-and-evaluation|Testing and evaluation]]).
- `just docs-serve` previews the vault on http://localhost:8080.

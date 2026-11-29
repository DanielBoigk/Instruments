---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-004-julia-project-and-model-file-export|T-004]] done**: `training/` is the Julia package `InstrumentsTraining` (Julia ≥ 1.10, `Manifest.toml` committed). `write_model(dir; tensors, manifest, golden)` writes `model.safetensors` (via SafeTensors.jl), `manifest.toml` (with a generated `[tensors]` table), optional `golden.safetensors`, `LICENSE` and `ATTRIBUTION.md`, and refuses a manifest without `license`/`sources`; `read_model` reads it back. 85 tests pass. **Layout rule fixed** in [[model-pipeline|Model pipeline]]: row-major bytes with the *Julia* shape (the task text said "shape reversed", which together with `permutedims` garbles non-square tensors).

## Next task

**[[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] — spike: CPU benchmark of the modal strings.** After it: [[t-013-spike-differentiable-fit-of-one-note|T-013]] (fitting), then [[t-014-dataset-download-scripts|T-014]] (data); T-005 (golden vectors in Rust) can now start too.

- **Read for that:** the [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011 page]], [[piano-13-real-time-implementation|Piano 13]], [[problem-log|P-004]]. Not needed: the Julia code.

## Hints for the next session

- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments; GitHub's API is blocked there). It prints "Updated input" notices for the overridden inputs — harmless. First entry builds clap-validator from source (a few minutes, then cached).
- Julia: `training/Manifest.toml` was resolved with Julia 1.13.4 (manifest format 2.1); on 1.10/1.11 Pkg may warn about the format or re-resolve — not yet tried. The registry and packages are fetched on first `Pkg.test()` (pkg.julialang.org works in cloud sessions).
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's. See [[toolchain|Toolchain]].
- Plugin gates when touching Rust plugin code: bundle + `clap-validator`; GUI code: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh` (see [[testing-and-evaluation|Testing and evaluation]]).
- `just docs-serve` previews the vault on http://localhost:8080.

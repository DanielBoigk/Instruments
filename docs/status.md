---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-050-shaped-velocity-response|T-050]] done**: (D1) the model's level below its first layer (MIDI 40) fitted on Salamander's own soft layers v1–v3: **0.36 dB per velocity step**, model format **v3**, model `salamander-c5/2026-12-03` (tables unchanged, soft notes below 40 louder than with the guessed 40 dB/decade; demos re-rendered). (D2) new parameter **Hardest touch** (id 9, 64–127, default 127): $v = \min(1, x \cdot 127/H)^\gamma$. With both, MAESTRO's shape is followed (per-bin residual flat within ±0.8 dB from u 30 to 94); the MAESTRO preset now holds −62.5 % and H 85.3.

## Next task

**To be chosen by the maintainer.** Unblocked: T-045 (resizable editor), T-046 (keys from the editor), T-047 (inspector), T-030 (export/import from the GUI), T-049 (MTS-ESP).

- **Read for that:** the chosen task's row on its category page ([[backlog|Backlog]]) (write its page first); for T-045–T-047 [[spec-003-piano-editor|Spec 003]] and [[t-044-editor-play-shell|T-044]] (*Decisions*, *Outcome*); for T-030 [[t-019-state-and-presets|T-019]]; for T-049 [[t-018-velocity-and-tuning|T-018]] (D3–D5).

## Hints for the next session

Piano drivers, engine, editor and model files: [[piano-notes|Piano notes]] (read only for piano tasks).

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- CI runs on every push to `main`: check that it is green after pushing (`gh api repos/DanielBoigk/Instruments/commits/<sha>/check-runs`). Julia ≥ 1.13 is required (Project.toml compat, `minJulia` in the flake); a change to `training/Project.toml` changes the manifest's `project_hash`, so run `Pkg.resolve()` and commit the manifest with it.
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.
- **Shared machine:** when told to limit cores, use `CARGO_BUILD_JOBS=2`, `nextest -j 2`, `nice`; for helpers `taskset -c 0,1`.

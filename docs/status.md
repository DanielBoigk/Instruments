---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-049-mts-esp-and-scala|T-049]] done**: the piano follows an **MTS-ESP** master while notes sound (own Rust port of ODDSound's client in the new `crates/tuning`, libMTS loaded at run time; the coefficient worker polls the master every 5 ms; filtered notes are not played) and plays **Scala** `.scl`/`.kbm` files from `…/Instruments/Tunings` (the text is kept in state section `SCAL` and in presets). Both move each key by one ratio. New parameter *MTS-ESP* (id 10, default On) and *Tuning → Scala*; the controls are on the editor's **Edit** tab (Play is full at 720 × 400). The default sound is unchanged (golden test; demos byte-identical, no refresh). Not tried: a real master (MTS-ESP Mini) in a DAW, and the macOS and Windows library paths.

## Next task

**To be chosen by the maintainer.** Unblocked: T-051 (experiment: v1 and v2 as excitation layers, compared with T-035's tilt), T-045 (resizable editor; Play could then show the microtuning row), T-046 (keys from the editor), T-047 (inspector, below Edit's microtuning section), T-030 (export/import from the GUI; a file dialog could also open Scala files).

- **Read for that:** the chosen task's page or row ([[backlog|Backlog]]; write its page first if it has none); for T-051 [[t-035-velocity-timbre|T-035]] (*Outcome*) and [[t-050-shaped-velocity-response|T-050]] D1; for T-045–T-047 [[spec-003-piano-editor|Spec 003]] and [[t-044-editor-play-shell|T-044]] (*Decisions*, *Outcome*); for T-030 [[t-019-state-and-presets|T-019]] and [[t-049-mts-esp-and-scala|T-049]] D6.

## Hints for the next session

Piano drivers, engine, editor and model files: [[piano-notes|Piano notes]] (read only for piano tasks).

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- CI runs on every push to `main`: check that it is green after pushing (`gh api repos/MathStruct/Instruments/commits/<sha>/check-runs`). Julia ≥ 1.13 is required (Project.toml compat, `minJulia` in the flake); a change to `training/Project.toml` changes the manifest's `project_hash`, so run `Pkg.resolve()` and commit the manifest with it.
- The git remote reports that the repository moved to `MathStruct/Instruments`; pushes still work.
- `scripts/test-libmts.sh` (dev shell) runs the MTS-ESP client against ODDSound's real `libMTS.so` (cloned into `target/mts-esp`); it is not in CI.
- **Shared machine:** when told to limit cores, use `CARGO_BUILD_JOBS=2`, `nextest -j 2`, `nice`; for helpers `taskset -c 0,1`.

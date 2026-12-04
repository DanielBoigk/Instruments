---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-049-mts-esp-and-scala|T-049]] done**: the piano follows an **MTS-ESP** master while notes sound (own Rust port of ODDSound's client in the new `crates/tuning`, libMTS loaded at run time; the coefficient worker polls the master every 5 ms; filtered notes are not played) and plays **Scala** `.scl`/`.kbm` files from `…/Instruments/Tunings` (the text is kept in state section `SCAL` and in presets). Both move each key by one ratio. New parameter *MTS-ESP* (id 10, default On) and *Tuning → Scala*; the controls are on the editor's **Edit** tab (Play is full at 720 × 400). The default sound is unchanged (golden test; demos byte-identical, no refresh). Not tried: a real master (MTS-ESP Mini) in a DAW, and the macOS and Windows library paths.

## Next task

**[[t-045-resizable-editor|T-045]] Resizable editor** (chosen by the maintainer, 2026-12-04). Its page is written with decisions D1–D6 proposed; implementation starts once the maintainer has accepted them.

- **Read for that:** [[t-045-resizable-editor|T-045]] (its *Read for that* line), [[spec-003-piano-editor|Spec 003]] (*Window*), [[t-044-editor-play-shell|T-044]] (*Decisions*, *Outcome*).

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

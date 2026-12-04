---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-045-resizable-editor|T-045]] done**: the editor is resizable, from the host's frame (CLAP `adjust_size`/`set_size`) or a corner grip (host `request_resize`), 480 × 360 to 2560 × 1600 logical points; the size is kept per project in `EDIT` v2 (v1 still written while never resized), not in presets. Play reflows in three width classes: narrow one column, standard as before, wide with meters at the right and **Microtuning on Play**. The keyboard spans the width. Resizing checked by the maintainer in Reaper on Linux (2026-12-04); not tried: macOS, Windows; on Xvfb's software OpenGL the first frame at a new size comes ~0.5 s late (see the page's *Outcome*).

## Next task

**[[t-046-keys-from-the-editor|T-046]] Keys from the editor** (chosen by the maintainer, 2026-12-04). Its page is written with decisions D1–D7 (per-key atomics from editor to audio thread, editor notes as their own source in the address table, release rules, hit test, velocity from hit position, selection and Audition, keyboard zoom); **waiting for the maintainer's review** before implementation.

- **Read for that:** [[t-046-keys-from-the-editor|T-046]] (all of it), [[spec-003-piano-editor|Spec 003]] (*Keys played from the editor*, *Window*), [[t-043-piano-gain-and-note-ownership|T-043]] (*Implementation*), [[t-045-resizable-editor|T-045]] (*Outcome*).
- Other unblocked tasks: T-051, T-047 (after T-046 it can use the selected note), T-030.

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

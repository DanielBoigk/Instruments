---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-046-keys-from-the-editor|T-046]] done**: the editor's keyboard plays. In Play a press strikes the key under the pointer (velocity from where it is hit, MIDI 40 at the back to 120 at the front), a drag glides across keys. In Edit a click selects (outlined) and **Audition** plays it while pressed. A note picker (`C#4` or `61`, Enter) and zoom steps 88 / 4 oct / 2 oct sit on the legend row. Editor notes reach the audio thread through per-key atomics (`crates/piano/src/notes.rs`) and own a slot beside the host's addresses: host note-offs never end them, they never end host notes. The X11 smoke test now clicks a drawn key and hears it. Not checked: a real DAW, the host's wake-up call itself, macOS and Windows.

## Next task

**To be chosen by the maintainer.** Unblocked: T-047 (inspector; it can read T-046's selected note, `PianoShared::selected_note`, and reuse T-045's width classes), T-051 (experiment: v1 and v2 as excitation layers, compared with T-035's tilt), T-030 (export/import from the GUI; a file dialog could also open Scala files).

- **Read for that:** the chosen task's page or row ([[backlog|Backlog]]; write its page first if it has none); for T-047 [[spec-003-piano-editor|Spec 003]] (*Edit*), [[t-046-keys-from-the-editor|T-046]] (*Outcome*), [[t-045-resizable-editor|T-045]] (*Outcome*), [[t-019-state-and-presets|T-019]]; for T-051 [[t-035-velocity-timbre|T-035]] (*Outcome*) and [[t-050-shaped-velocity-response|T-050]] D1; for T-030 [[t-019-state-and-presets|T-019]] and [[t-049-mts-esp-and-scala|T-049]] D6.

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

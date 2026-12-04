---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-049-mts-esp-and-scala|T-049]] page written** (chosen by the maintainer, 2026-12-04): MTS-ESP client (single table, note filtering) and Scala `.scl`/`.kbm` import, both as a per-key first-partial target table read by the coefficient worker. Six decisions **proposed**, no code yet. Before that, [[t-035-velocity-timbre|T-035]] done (model format v4, `salamander-c5/2026-12-04`).

## Next task

**T-049, once the maintainer has decided D1–D6** on its page (proposals: D1 a, D2 a: own Rust port in a new `crates/tuning` with `libloading`, D3 a: worker polls every 5 ms, D4 a: *MTS-ESP* parameter id 10 default On, *Tuning* gains *Scala*, D5 a: Scala as defined, D6 a: user tunings directory, text kept in state section `SCAL`).

- **Read for that:** [[t-049-mts-esp-and-scala|T-049]] and the pages its *Read for that* names; ODDSound's client: `git clone https://github.com/ODDSound/MTS-ESP` into the scratchpad (`Client/libMTSClient.cpp`, `Master/libMTSMaster.h` for the test master, `libMTS/Linux/x86_64/libMTS.so`).

## Hints for the next session

Piano drivers, engine, editor and model files: [[piano-notes|Piano notes]] (read only for piano tasks).

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- CI runs on every push to `main`: check that it is green after pushing (`gh api repos/DanielBoigk/Instruments/commits/<sha>/check-runs`). Julia ≥ 1.13 is required (Project.toml compat, `minJulia` in the flake); a change to `training/Project.toml` changes the manifest's `project_hash`, so run `Pkg.resolve()` and commit the manifest with it.
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.
- **Shared machine:** when told to limit cores, use `CARGO_BUILD_JOBS=2`, `nextest -j 2`, `nice`; for helpers `taskset -c 0,1`.

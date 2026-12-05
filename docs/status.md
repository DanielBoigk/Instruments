---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-028-raspberry-pi-3|T-028]] steps 1–2 done, on the maintainer's Pi 3**: the `raspberry` branch was reviewed (one commit, T-028's page + a Pi 5 → Pi 3 rename); the rename had left Pi 5 hardware facts behind (Cortex-A76, a 5×/0.5 ns projection) — all corrected from a **real benchmark run on this Pi** (`target/release/scenario`, ~25 min, ~2.25 ns/resonator-sample, pulp NEON; High fits one core at peak 65 %, Ultra needs 1.4 cores). Tables on [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] §4, T-011 now fully done; P-004, Piano 13/14, `tools/piano_cost_model.py`, standalone page updated. Also: `target/release/build` (299 MB, orphaned, no fingerprints) deleted; benchmark binaries kept. Not checked: clippy/nextest locally (docs-only diff; CI runs them).

## Next task

**To be chosen by the maintainer.** Unblocked: T-051 (experiment: v1 and v2 as excitation layers, compared with T-035's tilt), T-030 (export/import from the GUI; now also carries note edits through the preset format), T-010 (coupled hammer, pedals, sympathetic resonance; it would bring the String scope). T-028 continues with steps 3–6 (USB audio + latency, the quality-level default — **High** per the measured numbers — hotspot, BLE MIDI) once T-026 (standalone) exists; T-024 (multithreading) is needed on the Pi for Ultra.

- **Read for that:** the chosen task's page or row ([[backlog|Backlog]]; write its page first if it has none); for T-051 [[t-035-velocity-timbre|T-035]] (*Outcome*) and [[t-050-shaped-velocity-response|T-050]] D1; for T-030 [[t-019-state-and-presets|T-019]], [[t-047-editor-inspector|T-047]] (*Outcome*: `[notes]`) and [[t-049-mts-esp-and-scala|T-049]] D6.

## Hints for the next session

Piano drivers, engine, editor and model files: [[piano-notes|Piano notes]] (read only for piano tasks).

- **This is the Pi 3 itself** (aarch64, 1 GB RAM): a full `cargo build --release --workspace` OOMs; build only the needed crates with `CARGO_BUILD_JOBS=2`, or cross-build off the Pi (T-028 D1). Heavy gates (clippy, nextest) are best left to CI or a bigger machine.
- `target/release/scenario` and `precision` are the prebuilt modal-bench binaries (runnable here; `scenario` takes ~25 min); `target/release/build` was deleted as unusable (no fingerprints/deps) — do not expect incremental builds.
- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- CI runs on every push to `main` and on PRs — **not** on `raspberry`: after pushing there, run the Rust gates locally (clippy/nextest are heavy on this Pi; see the first hint) or open a PR. Julia ≥ 1.13 is required (Project.toml compat, `minJulia` in the flake); a change to `training/Project.toml` changes the manifest's `project_hash`, so run `Pkg.resolve()` and commit the manifest with it.
- The git remote reports that the repository moved to `MathStruct/Instruments`; pushes still work.
- `scripts/test-libmts.sh` (dev shell) runs the MTS-ESP client against ODDSound's real `libMTS.so` (cloned into `target/mts-esp`); it is not in CI.
- **Shared machine:** when told to limit cores, use `CARGO_BUILD_JOBS=2`, `nextest -j 2`, `nice`; for helpers `taskset -c 0,1`.

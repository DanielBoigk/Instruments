---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-007-modal-reference-piano|T-007]] done.** The fitted Salamander piano as an instrument (`InstrumentsTraining.ReferencePiano`: 88 key states, delta-form modes, note-on/off and pedal at sample offsets; excitation per partial and velocity, complex response per component and mic) and its model directory `models/piano/salamander-c5/2026-12-01/` (format v0, 0.7 MB, golden vectors 0.8 MB, tolerance 1e-4 of the peak). Attack levels fixed by H8/H9: T-038's envelope fit rerun with an attack span (slow T60 in the middle 6–8 % shorter, prompt curve faster), treble started from measured levels, C7 v8 and A7 v8 left out; middle attack −7 → −3 dB. Open: P-007 (fast fundamental C2–F#3), T-039 (release fit; damper is a 0.3 s placeholder).

## Next task

**T-015: Piano model file v1** — Julia writer and Rust reader with full validation; it turns T-007's format v0 into v1 (the stage-1 tensors `partial.excite_db`, `partial.out_gain`, `velocity.layers`, components on the string axis) and unblocks T-008 together with T-017. Its page is written ([[t-015-piano-model-file-v1|T-015]]) with decisions D1–D7 awaiting the maintainer's review; implement once they are decided. (T-039, the release fit, is independent and could come first if the maintainer prefers.)

- **Read for that:** the [[t-015-piano-model-file-v1|T-015 page]], [[piano-model-file|Piano model file]] (incl. *Draft format_version = 0*), [[model-pipeline|Model pipeline]], the [[t-004-julia-project-and-model-file-export|T-004 page]], the [[t-007-modal-reference-piano|T-007 page]] (*Final*), `models/piano/salamander-c5/2026-12-01/manifest.toml`.

## Hints for the next session

- **T-007's driver:** `t007_reference_piano.jl export` (seconds; needs `data/t038/env_b.csv`), `build` (~1.5 min: tables, model directory, renders in `data/t007/`), `check` (~1 min, needs the samples; prints the attack-level table and lists samples > +6 dB). `EXCLUDED` holds left-out layers. Scripts that `include` the T-036–T-038 drivers share `Main` (`render`, `prepare` exist there). `prepare(...; fade = true)` fails on some samples. T-038's `fit` now uses `EDGES = (0.5, 2, 6)`; the previous run is in `data/t038/v2/`.
- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- T-038's driver: `diag` 34 min, `fit` 5 min, `audio [samples…]` ~1 h for 7 samples; `report` rebuilds the tables from `data/t038/` and writes them to `results/`; it reads T-037's `data/t037/stage_b.csv`. `TailFit.fade_start` gives a sample's fade-out; `CurveProblem(...; ndev)` and `Penalised` carry per-partial deviations. Julia: `0.75f0` is a Float32 literal, write `0.75 * f0`.
- T-037's driver `t037_fit_keyboard.jl`: stages A and B take ~7 h with `-t 4`; checkpoints in `data/t037/` (stage A, B0, B progress every 25 steps); modes `B`, `B0B`, `BR` restart from them. **Run long jobs detached** (`nohup setsid … &`): the Bash tool stops background jobs after 2 h, and the container can restart (it did once, mid stage B).
- T-036's driver: `t036_fit_real_note.jl C4v8` (~18 min, both mics in parallel), `--sweep C4` (~76 min); 1.25 s per Adam step for 16 partials over 6 s. Renders land in `data/t036/` to listen to.
- T-006's full run takes ~42 min with `-t 4`; `t006_analyse_salamander.jl C4v8` prints one sample's fits in ~30 s. `partials.csv` has per-partial decay fits (columns in `training/results/salamander/README.md`).
- `Pkg.test()` loads Enzyme (first run precompiles for minutes; tests ~1 min). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.

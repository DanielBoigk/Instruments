---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-007-modal-reference-piano|T-007]] in progress: code done, stopped on the fitted levels.** H1–H7 accepted. `InstrumentsTraining.ReferencePiano` (tables, 88-key event renderer in delta form, export, golden events) with tests (754 green); driver `t007_reference_piano.jl` (`export`, `build`, `check`); `t038_partials.csv` committed. Excitation is per partial and velocity, the complex response per component and mic (forced by one state per mode; per component broke the bass's near-cancelling pairs). The check found the **attack levels** wrong: middle register 5–10 dB quiet (T-038's prompt curve too slow), some treble layers 7–30 dB loud (T-037's STFT loss favours loud partials when there are few), and C2–F#3's fast fundamentals missing. Proposals H8–H10 on the page.

## Next task

**T-007, continued** — **waits for the maintainer's answers to H8–H10** (and a nod to the per-partial factorisation); then H8 (a): rerun T-038's envelope fit with an attack span, regenerate the curves and `t038_partials.csv`, rerun `t007_reference_piano.jl build` and `check`, commit `models/piano/salamander-c5/<date>/`.

- **Read for that:** the [[t-007-modal-reference-piano|T-007 page]] (*Results so far*), the [[t-038-slow-tail-beyond-six-seconds|T-038 page]] (final fit), `training/results/salamander/README.md`.

## Hints for the next session

- **T-007:** `models/` is written by `build` but deliberately not committed yet (levels). `check` takes ~1 min for 119 samples (4 threads); renders land in `data/t007/`. Scripts that `include` the T-036–T-038 drivers share `Main`: `render` and `prepare` already exist there (the reference's renderer is `render_events`). `prepare(...; fade = true)` fails on some samples (window too short for the STFT); `check` uses T-037's 6 s windows.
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

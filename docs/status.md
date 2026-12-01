---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-038-slow-tail-beyond-six-seconds|T-038]] done.** Following the maintainer's G5–G7, the envelope fit now has per-partial deviations of the decay rates (partials 1–8, curves over the key, penalised towards the law), and every window stops at the sample's measured fade-out. 39 of 119 samples had faded inside the old window. The G1 check passes: the level-weighted slow T60 of partials 1–8 agrees within 0.94–1.09 between the audio and envelope domains on 7 samples. Slow T60 at f0 (law): 30–36 s in the bass, 20–22 s in the middle; fundamentals 40–52 s in the low bass, 25 s at C4. Results in `training/results/salamander/t038_curves.toml`, `t038_keys.csv` with README; Piano 12 step 3 updated.

## Next task

**T-007: Piano M2, modal reference piano in Julia (offline render) and golden vectors.** It has no page yet: write it first (template, *Read for that*, *What*, *Done when*) and stop for review if it holds real decisions. It uses T-038's curves (laws + deviations), T-037's per-partial amplitudes and beats, and T-006's tuning and B curves.

- **Read for that:** [[piano-12-fitting-to-recordings|Piano 12]] (steps 1–3), the [[t-038-slow-tail-beyond-six-seconds|T-038 page]] (final fit), `training/results/salamander/README.md`, the [[piano-model-file|Piano model file]] page.

## Hints for the next session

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

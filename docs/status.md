---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-038-slow-tail-beyond-six-seconds|T-038]], G1 check by level-weighted slow T60 over n = 1–8 (maintainer's option (i)).** `weighted_slow_t60` in `t038_slow_tail.jl` takes the mean slow T60 of partials 1–8 under each fit's law, weighted by the recording's peak partial amplitudes. The ratios hardly move from those at f0: C4 v4 1.10, C4 v8 1.16, C4 v16 1.12, D#4 v8 1.29; C2, A4 and C4 v12 agree within 4 %. The two laws differ by about the same factor at every partial, so the gap is not an artefact of f0. With the better minima of restarts: C4 v8 1.03, D#4 v8 1.14. The rule is still exceeded, and the curves stay provisional in `data/t038/`. The cause (previous session): per-partial slow rates scatter ±30 % around the law, the losses weigh partials differently, and both landscapes are flat.

## Next task

**T-038: the maintainer decides again.** Options left (T-038 page, *Level-weighted comparison*): (ii) per-partial deviations in the curves; (iii) an explicit partial weighting for the envelope fit; (iv) a longer EA or several starts; (b) the audio domain as the middle-register reference; (c) accept the envelope curves with the deviation noted. After that: `t038_slow_tail.jl report`, move the tables to `results/` with the README, update Piano 12 step 3, and mark the task done. Then T-007.

- **Read for that:** the [[t-038-slow-tail-beyond-six-seconds|T-038 page]] (*Cause of the gap*, *Level-weighted comparison*), [[piano-12-fitting-to-recordings|Piano 12]] step 3.

## Hints for the next session

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- T-038's driver: `diag` 34 min, `fit` 10 min, `audio [samples…]` ~25 min (3–4 samples in parallel; e.g. `audio C4v4 D#4v8`); `report` rebuilds tables from `data/t038/` and writes them to `results/` (move them back while provisional); it reads T-037's `data/t037/stage_b.csv`. Julia: `0.75f0` is a Float32 literal, write `0.75 * f0`.
- T-037's driver `t037_fit_keyboard.jl`: stages A and B take ~7 h with `-t 4`; checkpoints in `data/t037/` (stage A, B0, B progress every 25 steps); modes `B`, `B0B`, `BR` restart from them. **Run long jobs detached** (`nohup setsid … &`): the Bash tool stops background jobs after 2 h, and the container can restart (it did once, mid stage B).
- T-036's driver: `t036_fit_real_note.jl C4v8` (~18 min, both mics in parallel), `--sweep C4` (~76 min); 1.25 s per Adam step for 16 partials over 6 s. Renders land in `data/t036/` to listen to.
- T-006's full run takes ~42 min with `-t 4`; `t006_analyse_salamander.jl C4v8` prints one sample's fits in ~30 s. `partials.csv` has per-partial decay fits (columns in `training/results/salamander/README.md`).
- `Pkg.test()` loads Enzyme (first run precompiles for minutes; tests ~1 min). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.

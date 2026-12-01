---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-038-slow-tail-beyond-six-seconds|T-038]], G1 check with more samples (maintainer's option (b)).** The audio-domain check was also run on C4 v4/v12/v16 and D#4 v8. Around C4–D#4 the envelope fit's slow T60 is 11–33 % above the audio fit's on 4 of 5 samples (C4 v12 agrees), and its prompt T60 is always longer. C2 and A4 agree to 2 %. C4 v8 is not an outlier: the difference between the domains is systematic in the middle register. The curves stay provisional in `data/t038/`. Settled regardless: the tail decays more slowly than T-037's 6 s show (diagnosis), and three components are enough (G3).

## Next task

**T-038: the maintainer decides how to proceed.** Options (details and candidate causes on the T-038 page): (a) find the cause by comparing both fits' per-partial envelopes on D#4 v8 and C4 v8 (window, ε floor, rate trade-off); (b) take the audio domain as the reference for the middle register (an audio-domain curve fit over full windows, ~5–6 h) and the envelope curves for the bass; (c) accept the envelope curves with the deviation noted. After that: `t038_slow_tail.jl report`, move the tables to `results/` with the README, update Piano 12 step 3, and mark the task done. Then T-007.

- **Read for that:** the [[t-038-slow-tail-beyond-six-seconds|T-038 page]] (results so far, more check samples), [[piano-12-fitting-to-recordings|Piano 12]] step 3.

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

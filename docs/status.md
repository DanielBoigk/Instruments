---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-038-slow-tail-beyond-six-seconds|T-038]] stopped at the G1 check** (decisions G1–G4 accepted as proposed). New: `InstrumentsTraining.TailFit` (envelope-domain fit, T-037's θ layout, works with `CurveProblem`), `STFTLoss(span_edges)`, driver `training/scripts/t038_slow_tail.jl`. Diagnosis: the recording is 2–7 dB above T-037's model after 6 s, and T-006 cut at 6 s lands on T-037 from C3 up. So the tail really decays more slowly (explanation 1). Envelope fit: slow T60 at f0 ~30–33 s in the bass and 20–25 s in the middle; G3 kept three components (≤ 7 % of partials > 3 dB off). **G1 check:** C2 and A4 agree to 2 %, but **C4 v8 differs by 16 %** (envelope 24.1 s, audio 20.7 s; the rule says stop at 10 %). The provisional curves are in `data/t038/`, not in `results/`.

## Next task

**T-038, after the maintainer's call on the C4 check.** The options are on the T-038 page: (a) rerun C4's audio fit from the envelope solution (≈ 30 min), (b) more check samples, (c) accept with the deviation noted. Then `t038_slow_tail.jl report` writes `t038_curves.toml` and `t038_keys.csv` (move them to `results/`, plus the README), update Piano 12 step 3, and mark the task done. After that comes T-007 (reference piano). **For the maintainer:** (0) the C4 call. (1) MAPS download. (2) The Pi 5 run of T-011.

- **Read for that:** the [[t-038-slow-tail-beyond-six-seconds|T-038 page]] (results so far), [[piano-12-fitting-to-recordings|Piano 12]] step 3.

## Hints for the next session

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- T-038's driver: `diag` 34 min, `fit` 10 min, `audio` ~25 min (3 samples in parallel); it reads T-037's `data/t037/stage_b.csv`. Julia: `0.75f0` is a Float32 literal, write `0.75 * f0`.
- T-037's driver `t037_fit_keyboard.jl`: stages A and B take ~7 h with `-t 4`; checkpoints in `data/t037/` (stage A, B0, B progress every 25 steps); modes `B`, `B0B`, `BR` restart from them. **Run long jobs detached** (`nohup setsid … &`): the Bash tool stops background jobs after 2 h, and the container can restart (it did once, mid stage B).
- T-036's driver: `t036_fit_real_note.jl C4v8` (~18 min, both mics in parallel), `--sweep C4` (~76 min); 1.25 s per Adam step for 16 partials over 6 s. Renders land in `data/t036/` to listen to.
- T-006's full run takes ~42 min with `-t 4`; `t006_analyse_salamander.jl C4v8` prints one sample's fits in ~30 s. `partials.csv` has per-partial decay fits (columns in `training/results/salamander/README.md`).
- `Pkg.test()` loads Enzyme (first run precompiles for minutes; tests ~1 min). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.

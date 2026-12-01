---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-007-modal-reference-piano|T-007]] page written, no code yet.** The task holds seven real decisions (H1–H7): what the reference contains (measured modal stage 1 vs physical hammer/soundboard), how prompt + beating slow pair map onto the model file's string × polarisation axis with per-mic complex output gains (`partial.out_gain`), filling the 58 unsampled keys and in-between velocities, which amplitudes match T-038's rates (stage EB's per-sample parameters), a placeholder damper law (release fit split off as T-039), a draft model directory (`format_version = 0`) ahead of T-015, and the golden event list. Before that: [[t-038-slow-tail-beyond-six-seconds|T-038]] done (slow-tail curves with per-partial deviations).

## Next task

**T-007: Piano M2, modal reference piano** — **waits for the maintainer's answers to H1–H7** on its page; then implement as written there (tests first).

- **Read for that:** the [[t-007-modal-reference-piano|T-007 page]] and its *Read for that*.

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

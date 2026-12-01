---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-037-keyboard-wide-differentiable-fit|T-037]] done** (E1–E5 as proposed): `InstrumentsTraining.KeyboardFit` (two-mic model with shared frequencies, rates and beats; decimation; `CurveProblem` with decay laws as piecewise quadratics over the key), driver `training/scripts/t037_fit_keyboard.jl`, results `training/results/salamander/t037_{samples,partials}.csv`, `t037_curves.toml`. Fitted to 30 keys × layers 4/8/12/16 × 2 mics (A0 v4 left out). Findings: **the curves cost nothing** (loss within −3 … +4 % of per-sample laws at every key); **shared rates fit both mics** (better than T-006's per-mic fits everywhere); the slow T60 comes out ~20 s in the bass and ~17 s in the middle vs T-006's 30–45 s (6 s window: open, T-038); the top two octaves fit worst (2–3 partials). T-006's tables had mis-tracked channels and degenerate fits, now guarded (noted on the T-006 page). Piano 12 step 3 updated.

## Next task

**T-038 — the slow tail beyond 6 s.** **Its page is written and waits for the maintainer's review of decisions G1–G4** (fit in the envelope domain with an audio-domain check on three keys, time weighting, a fourth component only by an agreed rule, floor and sympathetic lines); the page carries a proposal for each. Once answered, start with the diagnosis (step 1: T-037's model extrapolated past 6 s, T-006 cut at 6 s), then the tests. It decides the tail the engine plays, so it comes before **T-007** (reference piano, now unblocked; it could start from `t037_curves.toml` and redo the tail later). Alternatives: T-035 (velocity → hammer; `t037_partials.csv` has per-velocity amplitudes), T-005 (golden vectors in Rust). **For the maintainer:** (0) review the T-038 page. (1) MAPS: register, download ENSTDkCl/ENSTDkAm into `data/maps/`, `download.jl record maps`, commit. (2) The Pi 5 run of T-011.

- **Read for that:** the [[t-038-slow-tail-beyond-six-seconds|T-038 page]], the [[t-037-keyboard-wide-differentiable-fit|T-037 page]] (results, method), the [[t-006-per-note-analysis-of-salamander|T-006 page]] (decay model, known issues), [[piano-12-fitting-to-recordings|Piano 12]] step 3. Not needed: `Datasets`, `Wav` code.

## Hints for the next session

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- T-037's driver `t037_fit_keyboard.jl`: stages A and B take ~7 h with `-t 4`; checkpoints in `data/t037/` (stage A, B0, B progress every 25 steps); modes `B`, `B0B`, `BR` restart from them. **Run long jobs detached** (`nohup setsid … &`): the Bash tool stops background jobs after 2 h, and the container can restart (it did once, mid stage B).
- T-036's driver: `t036_fit_real_note.jl C4v8` (~18 min, both mics in parallel), `--sweep C4` (~76 min); 1.25 s per Adam step for 16 partials over 6 s. Renders land in `data/t036/` to listen to.
- T-006's full run takes ~42 min with `-t 4`; `t006_analyse_salamander.jl C4v8` prints one sample's fits in ~30 s. `partials.csv` has per-partial decay fits (columns in `training/results/salamander/README.md`).
- `Pkg.test()` loads Enzyme (first run precompiles for minutes; tests ~1 min). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.

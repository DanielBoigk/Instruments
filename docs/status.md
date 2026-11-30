---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-006-per-note-analysis-of-salamander|T-006]] done**: per-note analysis of all 30 Salamander keys × 16 velocities × 2 mics in Julia (`InstrumentsTraining.Wav`, `.NoteAnalysis`, driver `training/scripts/t006_analyse_salamander.jl`); tables committed in `training/results/salamander/` (CC BY 4.0). Scope split by the maintainer: velocity → hammer is now **T-035**, the real-note fit **T-036**. Findings: stretch −16 → +30 cents, $B$ minimum at A2 (break there), Salamander's **C8 sample is a semitone sharp**; the aftersound **beats** (a prompt component plus a beating slow pair fits 71 % of partials); 430 slow components do not decay at all. Piano 12 and Piano 14 (partial counts from the fitted $B$) updated.

## Next task

**T-036 — the T-013 fit on real notes** (Salamander C4 first). **Its page is written and waits for the maintainer's review of decisions D1–D5** (components per partial, what is shared, time window, which samples, keyboard fit in or out); the page carries a proposal for each. Once answered, start with the tests (synthetic note with a beating slow pair, phases, onset delay, floor). Alternatives that can start: T-035 (velocity → hammer), T-005 (golden vectors in Rust). **For the maintainer:** (1) review the [[t-036-differentiable-fit-on-real-notes|T-036 page]]. (2) MAPS: register, download ENSTDkCl/ENSTDkAm into `data/maps/`, `download.jl record maps`, commit. (3) The Pi 5 run of T-011.

- **Read for that:** the [[t-036-differentiable-fit-on-real-notes|T-036 page]], the [[t-006-per-note-analysis-of-salamander|T-006 page]] (results, decay model), the [[t-013-spike-differentiable-fit-of-one-note|T-013 page]], [[piano-12-fitting-to-recordings|Piano 12]] step 3, [[piano-07-unisons-and-coupled-strings|Piano 07]]. Not needed: `Datasets`, `Wav` code.

## Hints for the next session

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- T-006's full run takes ~42 min with `-t 4`; `t006_analyse_salamander.jl C4v8` prints one sample's fits in ~30 s. `partials.csv` has per-partial decay fits (columns in `training/results/salamander/README.md`).
- `Pkg.test()` loads Enzyme (first run precompiles for minutes; tests ~1 min). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.

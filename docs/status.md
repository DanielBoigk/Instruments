---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-036-differentiable-fit-on-real-notes|T-036]] done** (decisions D1–D5 accepted as proposed): `InstrumentsTraining.PairFit` (per partial a prompt component plus a beating slow pair, phases, decay laws with optional per-partial factors, an onset gate), a noise floor in `NoteFit.STFTLoss`, driver `training/scripts/t036_fit_real_note.jl`; results in `training/results/salamander/t036_fits.csv`. Fitted to Salamander C4 v8 on both mics (400 steps) and all 16 velocities × 2 mics (200 steps). Findings: ~2 dB envelope error per partial after the attack (3–5 dB in the first 0.3 s); the joint fit beats T-006's per-partial fits by only 3–12 %; shared laws converge to nearly the free fit but must start from the sample's T-006 rates (one diverged); **decays differ between the mics**, beat rates do not; the beat rate's basin is narrow. Piano 12 step 3 updated.

## Next task

**T-037 — the keyboard-wide differentiable fit over curves.** **Its page is written and waits for the maintainer's review of decisions E1–E5** (what becomes a curve, joint mics, velocity layers, window and decimation per register, hard curves vs a penalty); the page carries a proposal for each and a cost estimate (~3 h per stage on the VM with decimation). Once answered, start with the tests (two-mic synthetic note, decimation). T-007 (reference piano) now depends on T-037 (maintainer, Nov 2026). Alternatives that can start: T-035 (velocity → hammer), T-005 (golden vectors in Rust). **For the maintainer:** (0) review the T-037 page. (1) MAPS: register, download ENSTDkCl/ENSTDkAm into `data/maps/`, `download.jl record maps`, commit. (2) The Pi 5 run of T-011.

- **Read for that:** the [[t-037-keyboard-wide-differentiable-fit|T-037 page]], the [[t-036-differentiable-fit-on-real-notes|T-036 page]] (results, lessons), [[piano-12-fitting-to-recordings|Piano 12]] steps 2–3, the [[t-006-per-note-analysis-of-salamander|T-006 page]] (curves). Not needed: `Datasets`, `Wav` code.

## Hints for the next session

- **Data in a cloud session:** use the personal environment **`instruments`** (allows freepats.zenvoid.org, archive.org, pkg.julialang.org …). Then `julia --project=training training/scripts/download.jl salamander` (~2 min). Sample names: `data/salamander/samples/SalamanderGrandPianoV3_48khz24bit/48khz24bit/C4v8.wav`; the samples are **faded out** over their last ~1.5 s.
- **Cloud sessions:** use `scripts/nix-develop-git.sh` instead of `nix develop` (same arguments). Run Julia scripts with absolute paths; the wrapper `cd`s to the repo.
- T-036's driver: `t036_fit_real_note.jl C4v8` (~18 min, both mics in parallel), `--sweep C4` (~76 min); 1.25 s per Adam step for 16 partials over 6 s. Renders land in `data/t036/` to listen to.
- T-006's full run takes ~42 min with `-t 4`; `t006_analyse_salamander.jl C4v8` prints one sample's fits in ~30 s. `partials.csv` has per-partial decay fits (columns in `training/results/salamander/README.md`).
- `Pkg.test()` loads Enzyme (first run precompiles for minutes; tests ~1 min). T-013's driver: `julia --project=training -t 4 training/scripts/t013_fit_one_note.jl` (~6 min).
- For plots in a session: a Python venv in the scratchpad with matplotlib works (`python3 -m venv`, `pip install matplotlib`); nothing is installed globally.
- The cloud VM (4 vCPU) is noisy: ±20 % on timings. Plugin gates only when Rust plugin code changes (bundle + `clap-validator`; GUI: `scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh`).
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.

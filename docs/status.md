---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**Plugin fixes from review and first CI merged** (no backlog task of their own): PRs #6–#9 fix the zero-velocity note-on, strict five-byte state, gesture retry and the host-change flag for the gain (recorded on [[t-003-cargo-workspace-and-first-clap-plugin|T-003]] under *Fixes after review*). PR #10 adds `.github/workflows/ci.yml`: Rust and Julia gates on GitHub Actions without Nix, part of [[backlog|T-021]] (now *in progress*; the rest is listed on [[testing-and-evaluation|Testing and evaluation]]). All local gates green incl. bundle + `clap-validator` (35/0/9). Then issue #11: the declared Julia minimum raised from 1.10 to **1.13** (Project.toml, flake `minJulia`, README, toolchain page, ADR-0004). Before that: **[[t-015-piano-model-file-v1|T-015]] done** (piano model file v1, `crates/model-format`, salamander-c5 as v1).

## Next task

**T-008: Rust engine stage 1** against the v1 golden vectors — needs a page first. Note for that page: the backlog row lists T-017 (convolution) as a dependency, but format v1 (measured modal) has no soundboard IR, so the engine for v1 needs no convolution; whether T-008 covers v1 only (and T-017 moves to the physical stage) is a decision for its page. Alternatives the maintainer may prefer first: T-039 (release fit), T-017.

- **Read for that:** [[piano-model-file|Piano model file]] (v1: mechanisms, golden vectors), [[piano-13-real-time-implementation|Piano 13]] (key states, delta-form resonator, structure in `crates/dsp`), [[t-011-spike-cpu-benchmark-of-the-modal-strings|T-011]] (f32/f64, SIMD results), [[plugin-formats|Plugin formats]] (audio-thread rules), `crates/model-format/src/piano.rs`, `training/src/ReferencePiano.jl` (`render_events`, `excitation_db`: the reference to match).

## Hints for the next session

- **Model files:** load with `instruments_model_format::piano::PianoModelV1::load(dir)` and `PianoGolden::load(dir, &model)`; arrays are row-major with the Julia shape (`at(&[k, s, q, p])`, `row(prefix)`). Julia writes through `write_piano_model`; a change of format means bumping `format_version` on both sides and in the page.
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
- CI runs on every push to `main`: check that it is green after pushing (`gh api repos/DanielBoigk/Instruments/commits/<sha>/check-runs`). Julia ≥ 1.13 is required (Project.toml compat, `minJulia` in the flake); a change to `training/Project.toml` changes the manifest's `project_hash`, so run `Pkg.resolve()` and commit the manifest with it.
- The git remote reports that the repository moved to `DanielBoigk/Instruments`; pushes still work.

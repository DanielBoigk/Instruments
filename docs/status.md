---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-039-release-fit|T-039]] done:** the placeholder dampers (T60 0.3 s) are replaced by a damper law fitted to Salamander's string-release samples `harmL/S/V3` (23 keys A0–D#6, 3 layers). `rel1–88`, which the backlog had named, are key noises and now sit under T-010. The damped rate barely depends on the partial's frequency: T60 is 1.1–1.4 s up to B3 and 1.4–2.7 s above, over the first 30 dB, followed by an unmodelled residual. The model moved to `models/piano/salamander-c5/2026-12-01-r2/`; `2026-12-01/` is deleted. Plugin, golden and model-format tests point to r2. All gates are green; clap-validator gives 35/0/9.

## Next task

**[[t-040-demo-renders|T-040]]**: demo renders of 5–6 MIDI pieces with the current piano, Ogg Vorbis on the `listening` branch, refreshed by every task that changes the sound. The page has D1–D4, all accepted. After it, the maintainer picks among T-016, T-025 and T-010.

- **Read for that:** [[t-040-demo-renders|T-040]], [[t-009-piano-clap-plugin|T-009]] (engine and model in the plugin), [[t-008-rust-engine-stage-1|T-008]] (`PianoEngine`), [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]].
- New tools: a MIDI crate (check its real docs in `~/.cargo/registry/src/`) and an Ogg Vorbis encoder in the flake (e.g. `vorbis-tools`). The `listening` branch exists already (an orphan with `t039/` and a README); push it from a worktree.
- Also open: the manual DAW checks of T-003 and T-009.

## Hints for the next session

- **Plugin:** the model is compiled in from `models/piano/salamander-c5/2026-12-01-r2/` (`crates/piano/src/model.rs`); a new model means a new directory and changing that path, the golden test in `crates/dsp/tests/piano.rs` and `crates/model-format/tests/piano_v1.rs`. Plugin tests in `crates/piano/tests/host.rs` render through clack-host in 64-sample blocks; `no_alloc.rs` is its own test binary because of the global allocator.
- **Engine:** `PianoEngine::new(&PianoModelV1)` then `prepare(rate, max_block)` (both allocate; ~ms); `event`/`render` are real-time safe and `render` sets FTZ itself. NoteOn velocity is 0..1 and mapped ×127 to MIDI velocity. Golden margin is ~2× because Julia renders the golden output from `f64` tables while the file holds `f32`; if a new model fails narrowly, render the golden from the `f32`-rounded tables in Julia.
- `cargo nextest run --release` does not build the dsp tests (`assert_no_alloc::AllocDisabler` is debug-only, pre-existing in `processor.rs`); debug runs are the gate. For release timing use a throwaway example.
- **Model files:** load with `instruments_model_format::piano::PianoModelV1::load(dir)` and `PianoGolden::load(dir, &model)`; arrays are row-major with the Julia shape (`at(&[k, s, q, p])`, `row(prefix)`). Julia writes through `write_piano_model`; a change of format means bumping `format_version` on both sides and in the page.
- **T-039's driver:** `t039_release_fit.jl fit` (~1 min; needs the samples) writes `t039_damper.toml`, which T-007's `build` reads for `partial.damped_decay` (`MODEL_VERSION` there names the output directory). Clap-validator and the plugin tests time releases: C4's damped T60 is ~1.5 s now.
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

---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

**[[t-041-piano-review-fixes|T-041]] merged** (PR #17, rebased onto `main`; closes issues #12–#16: choke/wildcard release addressing, zero-velocity CLAP note-on, idle Gain flush, editor show/hide, allocation-free render after clone). All gates green; clap-validator 35/0/9; GUI smoke test passes.

**[[t-042-hammer-contact-onset|T-042]] page written** after the maintainer's listening to the T-040 demos: they sound like a piano, but every note clicks. Cause measured: v1's impulse excitation puts up to 99 % of a note's peak into its first sample (A4), 7–17× the largest later step in the middle register.

## Next task

**[[t-042-hammer-contact-onset|T-042]]** (the maintainer chose the hammer-pulse route over a plain onset gate): **D1–D6 await the maintainer**, no code before they accept. Proposed: each mode rises along a Hann pulse's running integral to its fitted amplitude and phase over the contact time (a physical pulse on top of the fit would filter it twice: Hann 2 ms is −73 dB at 1 kHz); $T_c$ per key and layer measured from the recordings' onset rise; model format v2 with `key.contact_s`; a pending state per mode and an attack kernel in the engine; Julia reference and golden vectors first.

- **Read for that:** [[t-042-hammer-contact-onset|T-042]], [[piano-05-the-hammer|Piano 05]], [[piano-model-file|Piano model file]], [[t-007-modal-reference-piano|T-007]], [[t-008-rust-engine-stage-1|T-008]], `training/src/ReferencePiano.jl`.
- D3's fit needs the Salamander samples (`instruments` environment, `download.jl salamander`).
- Also waiting: [[t-016-parameter-changes-and-coefficient-swap|T-016]] D1–D7; the manual DAW checks of T-003 and T-009.

## Hints for the next session

- **Demo renders (T-040):** a task that changes the sound runs `cargo xtask render-demos`, adds a line to `demos/CHANGES.md`, commits, then `scripts/publish-demos.sh` (`--dry-run` shows the tree; it refuses uncommitted changes in `demos/`, `crates/`, `models/`). Composed pieces: edit `crates/demos/src/compose.rs`, then `cargo run -p instruments-demos -- compose`. Mutopia needs `www.mutopiaproject.org` (allowed in the `instruments` environment).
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

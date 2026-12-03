---
title: "T-048 — Velocity curve calibrated on MAESTRO: Disklavier velocity → attack loudness, fitted to the model's layers"
---
# T-048 — Velocity curve calibrated on MAESTRO: Disklavier velocity → attack loudness, fitted to the model's layers

**Status:** in progress · **Implementation:** Claude · **Area:** julia · **Depends on:** T-018

**Read for that:** [[t-018-velocity-and-tuning|T-018]] (D2: *Velocity curve* $c \in [-1, 1]$, $\gamma = 4^{-c}$, MIDI velocity $127\,x^\gamma$), [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]] (MAESTRO-derived data is CC BY-NC-SA 4.0, never compiled into the plugin), [[t-014-dataset-download-scripts|T-014]] (the MAESTRO subset), [[t-019-state-and-presets|T-019]] (D3 preset format, D4 user preset directory), `training/scripts/t007_reference_piano.jl` (`LAYER_VEL`, `render_events`), `crates/dsp/src/piano/model.rs` (`velocity_weights`).

**Why:** the model's dynamics come from Salamander's four velocity layers (MIDI 40, 60.5, 92.5, 124, with a fixed dB slope below the first). MIDI from a real keyboard, and above all MAESTRO's Disklavier performances, which Piano 12's step 5 renders for validation, assume a different velocity → loudness law. A curve fitted on MAESTRO makes those renders, and a Disklavier-like keyboard, sound at the right dynamics.

## What

1. **Data:** extend the MAESTRO audio subset of `training/data-sources.toml` (D3).
2. **Measurement** (`training/scripts/t048_velocity.jl measure`): read each piece's MIDI (a small SMF reader: note on/off, CC64), pick *isolated onsets* (no other onset within 150 ms before or 100 ms after), and measure the attack level in the key's first harmonic bands (20–80 ms after the onset, pre-onset band energy subtracted as power, harmonic bands overlapping a still-sounding note's harmonics left out); keep an onset only if it rises ≥ 6 dB above the pre-onset level. Output: `data/t048/onsets.csv` (piece, year, key, Disklavier velocity $u$, level dB).
3. **Model levels** (`model`): the same feature on renders of the reference model (Julia, `render_events`) for every key and MIDI velocity on a grid → `data/t048/model.csv`.
4. **Fit** (`fit`): find $\gamma$ minimising $\sum \big(M_k(127\,(u/127)^\gamma) - D(u) - g_{\text{year}} - h_{k\text{-band}}\big)^2$ with a free gain per recording year and per octave band of keys (closed form for the offsets, 1-D search for $\gamma$), Huber loss against outliers; report $c = -\log_4\gamma$, the residual, and the fit per year and per octave as a table and a plot in `training/results/t048/`.
5. **Result** (D1): a preset `presets/maestro/maestro-velocity.inpiano` with the fitted *Velocity curve*, a `LICENSE` (CC BY-NC-SA 4.0) and the MAESTRO attribution beside it; the README there says to copy it into the user preset directory (T-019 D4). Not compiled into the plugin; the default stays 0.

## Decisions (accepted by the maintainer, 2026-12-03)

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **D1** | Where the result goes (the backlog row says "default or factory preset") | (a) **a separate preset file under CC BY-NC-SA 4.0, outside `crates/`, plus the report; the default stays 0**; (b) MAESTRO only as evidence, the default set by hand; (c) amend ADR-0007 | **(a)**: ADR-0007 forbids MAESTRO-derived data in the plugin binary, and factory presets are compiled in; a user preset file is the "separate download" the ADR allows |
| **D2** | Curve shape | (a) **fit T-018's single exponent; if the residual of the shape is large (median per-year RMS > 1.5 dB, or a systematic bend in the residual over $u$), record a follow-up task for a richer curve**; (b) a new multi-point curve parameter now | **(a)**: needs no Rust change; whether one exponent suffices is exactly what the fit shows |
| **D3** | Data | (a) **extend the audio subset to the five shortest test-split recordings of each year (≈ 50 pieces, ≈ 1.5 GB), read by range requests as in T-014**; (b) keep T-014's ten pieces | **(a)**: isolated onsets in polyphonic music are a small fraction of all notes; ten pieces give too few per key and velocity. Test split, so no overlap with later training |

Only the *shape* is matched (how loudness changes with velocity), not absolute level: the per-year and per-octave offsets absorb recording chains and voicing. The 2015 recording from mp3 is used (attack band levels below 5 kHz are unaffected), but checked per year in the report.

## Done when

- `t048_velocity.jl measure | model | fit` run from the downloaded data; the report gives $c$, $\gamma$, the number of onsets per year and octave, the residuals, and a plot of level vs velocity (data and fitted model) per year.
- Tests (in `training/test/`, written from this page): the SMF reader on a hand-made file (running status, tempo change, CC64); isolated-onset selection on a synthetic note list; the band-level feature on a synthetic signal with a known amplitude ratio (±0.5 dB); the fit recovers a known $\gamma$ from synthetic data with random offsets.
- The preset loads in the plugin's preset tests' parser (a test reads `presets/maestro/*.inpiano`), and its value lies within the parameter's range (clamped and reported if the fit leaves it).
- Gates of AGENTS.md (Julia; Rust only for the parser test).

## Outcome

—

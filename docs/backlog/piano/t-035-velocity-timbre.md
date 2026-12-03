---
title: "T-035 — Velocity dependence of the timbre: soft notes below the first layer darker, as Salamander's v1–v3 are; the hammer felt and strike position as an analysis"
---
# T-035 — Velocity dependence of the timbre: soft notes below the first layer darker, as Salamander's v1–v3 are; the hammer felt and strike position as an analysis

**Status:** in progress · **Implementation:** Claude · **Area:** julia, rust, piano · **Depends on:** T-006 (T-050 for the level law below the first layer)

**Read for that:** [[t-050-shaped-velocity-response|T-050]] (*What the samples already say*, D1, *Outcome*), [[t-007-modal-reference-piano|T-007]] H3 (velocity between and below the layers), [[piano-model-file|Piano model file]] (*Excitation*, *Validation*), [[piano-05-the-hammer|Piano 05]], [[piano-12-fitting-to-recordings|Piano 12]] step 1 item 4; code: `training/src/ReferencePiano.jl` (`excitation_db`), `crates/dsp/src/piano/model.rs` (`velocity_weights`), `training/scripts/t050_layers.jl`; data: `training/results/salamander/partials.csv` (T-006: per-partial onset levels of all 16 layers, both mics).

**Why:** the row asked for the velocity dependence of the spectrum. The model already has most of it: `partial.excite_db` holds every partial's level at four layers (v4, v8, v12, v16 = MIDI 40, 60.5, 92.5, 124), linear in dB between them (T-007 H3). Below MIDI 40 it plays **v4's spectrum, only quieter** (T-050's 0.36 dB per velocity step, the same for every partial). Salamander's own v1–v3, which the model does not use, are clearly darker. So a soft note from a keyboard (MIDI 1–39, a sizeable part of real playing, T-048) sounds too bright.

## What the samples already say (probe, 2026-12-04)

From `partials.csv`: onset level of partial $n$ (sum of the fitted components' amplitudes at the onset), relative to v4, regressed on $\log_2 n$ over $n \le 12$; mean of the two mics. **Spectral tilt in dB per octave of partial number, relative to v4:**

| key | v1 (13.5) | v2 (30.5) | v3 (35.5) | v8 (60.5) | v12 (92.5) | v16 (124) |
| --- | --- | --- | --- | --- | --- | --- |
| C2 | −2.7 | +0.2 | −3.5 | −0.7 | 0.0 | +1.7 |
| F#2 | −8.8 | −2.2 | −1.6 | +2.9 | +3.6 | +4.7 |
| C3 | −11.8 | −2.6 | −0.2 | +3.0 | +5.0 | +2.3 |
| F#3 | −6.9 | −3.8 | −1.2 | +2.1 | +3.8 | +3.4 |
| C4 | −6.7 | −4.2 | −2.6 | +3.1 | +5.7 | +7.1 |
| F#4 | −4.4 | −3.7 | −5.2 | +3.5 | +4.4 | +5.3 |
| C5 | −6.6 | −3.9 | −3.9 | +3.9 | +6.9 | +5.6 |
| F#5 | −7.2 | −1.6 | −3.7 | +3.2 | +7.1 | +11.8 |
| C6 | −4.2 | +3.8 | −4.1 | +4.8 | +10.7 | +14.7 |

- **Below v4 the tilt keeps falling**, about **0.25 dB per octave per velocity step** (v1: mean −6.6 dB/oct at 26.5 steps below v4), with the trend in every key from F#2 up; C2's numbers scatter (its partials crowd one another in the fit's window).
- **Between the layers the model's interpolation is unbiased:** the per-partial level of the eight layers between the model's four (v5–v7, v9–v11, v13–v15), predicted dB-linearly from them, misses by a mean of −0.7…+1.2 dB per layer. The scatter per partial is large (RMS 6–20 dB, from T-006's component fits: near-cancelling prompt/slow pairs), so a *per-partial* comparison is noise; the tilt above averages over it.
- The tilt rises from v4 to v16 by 2–5 dB/oct in the middle and up to 15 dB/oct in the treble: the model holds this in its layers already.

So what is missing is below the first layer, and it is about as large as what T-050 fixed for the level: at velocity 13 a C4 partial 8 (3 octaves) is ~20 dB too loud relative to the fundamental.

## What

1. **Measure** (`training/scripts/t035_tilt.jl`): the tilt of all 16 layers against v4, for every sampled key from C2 to C7, both mics, from `partials.csv` (no audio needed), with a robust regression (the per-partial scatter above); table and plot to `training/results/salamander/` (CC BY 4.0). Also the tilt in the audio, from the harmonic bands of T-050's feature (10–110 ms), as a check that does not depend on T-006's component fits.
2. **Law below the first layer** (D1): fit it on v1–v3, jointly with T-050's level slope (D3), and put it into the model: Julia `excitation_db`, Rust `velocity_weights`/the excitation lookup, model format, a new model directory, golden vectors, the Rust paths of [[piano-notes|Piano notes]]' *Plugin* hint; re-render the demos (T-040). The sound changes only below MIDI 40.
3. **Refit T-048/T-050's curve** against the new model (`t048_velocity.jl model | fit`) only if the broadband level below 40 moved (D3 keeps it where it is, so expected: no change; checked, not assumed).
4. **The hammer as an analysis** (D2): fit felt stiffness $p$ (and $K$ relative to it) per sampled key to the tilt over all 16 layers, and the strike position $x_0/L$ to the comb notches of the onset spectra; results and plots only, for the physical stage ([[piano-model-file|Piano model file]], *physical* tables) — not in the model.

## Decisions (accepted by the maintainer, 2026-12-04; D1 (c) to be run later as an experiment, [[t-051-soft-layers-refit-experiment|T-051]])

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **D1** | Timbre below the first layer | (a) **a tilt law: $E(v, n) = E_1(n) + r\,(v - v_1) + s\,(v - v_1)(\log_2 n - c)$ below $v_1$**, one new number $s$ (dB per octave per velocity step, ≈ 0.25 from the probe) beside T-050's $r$, `excitation.below_first_layer_tilt_db_per_octave_per_velocity`, format v3 → v4; keyboard-wide; (b) (a) with $s$ as a curve over the keys (sparse knots, the format's `curve.*`) if step 1 shows a trend over the keyboard; (c) add v1 and v2 as excitation layers (T-050 D1 c: T-037/T-038 refits for those layers, hours; model +25–50 %) | **(a)**, with (b) if step 1's per-key tilts show a trend larger than their scatter (the probe hints at a weaker tilt in the low bass and treble, but within noise). (c) gives the most faithful soft spectrum but at hours of fitting and a larger model for the least-played range; the tilt needs no refit and the tables stay byte-identical |
| **D2** | The physical hammer ($K$, $p$, strike position) | (a) **analysis only, results to `training/results/`**, no model change (the measured model has no hammer to put them into; the physical stage, Piano 13, would use them); (b) drive D1's tilt from a fitted felt law instead of a free $s$; (c) leave it out of T-035 and move it to the physical stage | **(a)**: it is cheap once step 1 is measured, it answers whether the felt law explains the tilt (Piano 12's open question), and it leaves the model on the measured excitation it reproduces to ~2 dB. (b) only if (a) shows the felt law fits v1–v16 at least as well as D1's line; (c) if you want T-035 to be about the sound only |
| **D3** | What the tilt does to the level | (a) **pivot $c$ chosen so T-050's broadband level (harmonics 1–6, 10–110 ms) is unchanged**: $r$ stays 0.36 dB per step, the velocity curve and the MAESTRO preset stay valid; (b) fit $r$ and $s$ jointly on the per-partial levels with $c = 0$ (pivot at the fundamental), then refit T-048/T-050 | **(a)**: T-050 calibrated the level against the recordings and MAESTRO; the tilt should change the colour, not undo that calibration. Step 3 checks that it did not |

## Done when

- Step 1's table covers every sampled key C2–C7, from both sources (component fits and audio bands), and the two agree within their scatter.
- A test written from this page checks the D1 law against a synthetic table (recovers a known $s$ and $c$; level of harmonics 1–6 unchanged per D3), and Julia's `excitation_db` and Rust's excitation agree on the law at generated velocities and partial numbers below, at and above the first layer (both sides).
- Format v4 on both sides (writer, validator, reader; v3 refused with its version named; a negative or non-finite $s$ refused), the new model passes the golden tests; demos re-rendered with a line in `demos/CHANGES.md`.
- Listening check: C4 and C6 at velocities 10, 25 and 40 rendered next to Salamander's v1, v2 and v4 (`data/t035/`), and the tilt of the renders measured like the recordings (within ~1 dB/oct of the recordings' mean).
- D2's results (per-key $p$ and $x_0/L$ with their fit errors) in `training/results/salamander/` with a plot, and a sentence in [[piano-12-fitting-to-recordings|Piano 12]] on whether the felt law explains the tilt.
- Gates of AGENTS.md; bundle + `clap-validator` (the engine changes); no GUI change.

---
title: "T-050 — Shaped velocity response: the model's level below its first layer from Salamander's own soft layers, and a velocity curve that can follow MAESTRO's bend"
---
# T-050 — Shaped velocity response: the model's level below its first layer from Salamander's own soft layers, and a velocity curve that can follow MAESTRO's bend

**Status:** design proposed (decisions below await the maintainer) · **Implementation:** Claude · **Area:** julia, rust · **Depends on:** T-048

**Read for that:** [[t-048-maestro-velocity-calibration|T-048]] (*Outcome*: the measured curve), [[t-018-velocity-and-tuning|T-018]] (D2: *Velocity curve*, $\gamma = 4^{-c}$), [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]] (MAESTRO-derived numbers stay out of the plugin; Salamander-derived ones may go in), `crates/dsp/src/piano/model.rs` (`velocity_weights`), `training/src/ReferencePiano.jl` (`BELOW_FIRST_DB_PER_DECADE`, `excitation_db`), `crates/piano/src/audio.rs` (`shape_velocity`).

**Why:** one exponent barely improves T-048's fit (RMS 3.79 → 3.68 dB) because the measured Disklavier-velocity → model-velocity map is S-shaped: the softest notes ($u < 30$) are louder than the model plays them, the soft range ($u$ 30–65) softer, the top ($u > 85$) louder, reaching the model's last layer near $u \approx 105$. Part of this may be the model rather than the curve.

## What the samples already say (probe, 2026-12-03)

The model uses four of Salamander's 16 layers (v4, v8, v12, v16 at MIDI 40, 60.5, 92.5, 124, the middles of their SFZ ranges); below v4 it extrapolates with a **guessed** 40 dB/decade (T-007 H3). Salamander's own v1–v3 (SFZ ranges 1–26, 27–34, 35–36) are recorded but unused. Broadband attack level 10–110 ms after onset, relative to v4:

| key | v1 (13.5) | v2 (30.5) | v3 (35.5) | v12 (92.5) | v16 (124) |
| --- | --- | --- | --- | --- | --- |
| C2 | −11.5 | −3.8 | −1.3 | +5.8 | +10.2 |
| C4 | −7.6 | −3.6 | −1.7 | +7.8 | +9.8 |
| C6 | −5.6 | −1.7 | +0.7 | +12.4 | +16.5 |
| C7 | −9.3 | −7.9 | −3.3 | +11.8 | +19.0 |
| mean C2–C7 (6 keys) | **−8.6** | **−4.3** | −1.5 | | |
| model (40 dB/decade) | **−18.9** | −4.7 | −2.1 | | |

So at MIDI 13.5 the model is ~10 dB too quiet against the very piano it was fitted to. That is the direction of T-048's bottom bin ($u$ 1–29 needed $v$ 18.6 where the exponent gave 6.0). The intermediate layers (e.g. C4 v9 at 68.5: +4.4 dB, interpolated +4.6) agree with the model's dB-linear interpolation, so between 40 and 124 the model follows its recordings. The top of the bend ($u \gtrsim 100$ needing $v \approx 122$) cannot come from the model: v16 is the loudest recording, so that part belongs to the curve.

## What

1. **Measure** (`training/scripts/t050_layers.jl`): the attack level of all 16 layers of every sampled key, in T-048's feature (harmonic bands 1–6 below 5 kHz, 10–110 ms), relative to v4; table and plot to `training/results/salamander/` (CC BY 4.0).
2. **Model below the first layer** (D1): fit the law on step 1's levels of v1–v3, replace T-007's guess, rebuild the model (new `MODEL_VERSION` directory, golden vectors, the Rust paths listed in [[status|Status]]' *Plugin* hint), and re-render the demos (T-040). The default sound changes only below MIDI 40.
3. **Refit T-048** against the new model (`t048_velocity.jl model | fit`); check the bottom bin for selection bias by repeating the fit with the onset-rise threshold at 6 dB instead of 10.
4. **Curve** (D2): build the curve family, fit it in `t048_velocity.jl fit`, and update `presets/maestro/maestro-velocity.inpiano` (still CC BY-NC-SA, outside the plugin).

## Decisions (proposed)

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **D1** | Level below the first layer | (a) **keep the format's one number, `below_first_layer_db_per_decade`, fitted on v1–v3 of all keys** (least squares through v4; ≈ 20 dB/decade from the probe, but it misses v2 by ~2 dB); (b) **a new law, level linear in velocity below the first layer** (≈ 0.33 dB per MIDI step from the probe; v1 within 0.1 dB, v2 within 1.2 dB), a new `excitation.below_first` field, format v2 → v3; (c) add v1 (and v2) as excitation layers (T-037/T-038 refits, hours; model +25–50 %; also gives their softer spectrum) | **(b)**: it matches the recordings at both soft layers for one number and a small format change; (a) is the fallback if the format bump is unwanted; (c) is the right answer only if a soft note's *timbre* matters, which T-048 does not measure |
| **D2** | Curve family | (a) **two parameters: *Velocity curve* (as now) and a new *Hardest touch* $H$ (MIDI 64–127, default 127): $v = 127\,\min(1, x \cdot 127/H)^{\gamma}$**; (b) T-018 D2 (b): *Softest* and *Hardest* output velocities; (c) a piecewise-linear curve with fixed knots (3–5 new parameters, editor work) | **(a)**: on T-048's measured curve, $H \approx 104$, $\gamma \approx 2$ follows the bins $u \geq 45$ within ~3 MIDI steps (e.g. $u = 80$: 75 vs 74.6 measured; $u = 90$: 95 vs 94.6), where one exponent misses by up to 29; one new id, class `AtStrike`, one more multiply at note-on; default 127 leaves every project unchanged. (b) moves the outputs, but the data need the *input* range compressed. (c) only if (a) leaves a bend after D1 |
| **D3** | Order | (a) **D1 first, refit, then D2 on what is left**; (b) D2 alone | **(a)**: with the bottom fixed in the model, D2's fit is not pulled by a defect the curve should not paper over; the model change also helps every MIDI source, not only the preset's users |

## Done when

- Step 1's table covers every sampled key; a test (written from this page) checks the D1 law against a synthetic level table, and the Rust `velocity_weights` and Julia `excitation_db` agree on the new law at generated velocities (both sides tested).
- The rebuilt model passes the golden tests; demos re-rendered with a line in `demos/CHANGES.md`.
- T-048's refit reported before and after D1 and with the 6 dB threshold; for D2 the RMS residual and the per-bin table against the measured curve; the preset updated and its preset test passing with the new parameter.
- *Hardest touch* (if D2 a): unit test of the curve (identity at defaults, monotone, endpoints), state round-trip; gates of AGENTS.md including bundle + `clap-validator` (plugin code changes); the editor shows the new control without GUI code (T-020), so the GUI smoke test runs once.

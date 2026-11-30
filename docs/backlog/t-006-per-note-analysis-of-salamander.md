---
title: "T-006 — Per-note analysis of Salamander: f0, B and two-slope decays per partial, smoothed over the keyboard"
---
# T-006 — Per-note analysis of Salamander: f0, B and two-slope decays per partial, smoothed over the keyboard

**Status:** open · **Area:** julia, piano · **Depends on:** T-004, T-014 (data), T-013 (peak tracking)

**Read for that:** [[piano-12-fitting-to-recordings|Piano 12]] (step 1 items 1–3, step 2), [[piano-04-stiffness-and-inharmonicity|Piano 04]], [[piano-07-unisons-and-coupled-strings|Piano 07]], [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]] (licence of the results), the [[t-013-spike-differentiable-fit-of-one-note|T-013 page]] (`measure_partials`, `fit_f0_B`).

**Scope** (maintainer, Nov 2026): the old T-006 row was split in three. This task is Piano 12 step 1 items 1–3 and step 2 for those quantities. Velocity spectra → hammer felt and strike position (item 4) are [[backlog|T-035]]; the T-013 fit on real notes is [[backlog|T-036]]; the residual (item 5) stays in T-012; release decays (item 6) come later. MAPS is not used yet (not downloaded).

**What:**

1. **WAV reader** in Julia, hand-written (no new dependency): RIFF/WAVE, PCM 16/24/32 bit and IEEE float, `WAVE_FORMAT_EXTENSIBLE`; a writer for the tests.
2. **Per note, velocity and channel** (all 30 sampled keys × 16 velocities × 2 mics of Salamander V3; channels are analysed **separately** and combined afterwards, because summing a spaced pair comb-filters partials):
   - onset;
   - partial tracking from the equal-tempered guess (T-013's `measure_partials`) and the fit of $f_n = n f_0\sqrt{1+Bn^2}$ → $f_0$, $B$, and the residuals in cents;
   - per-partial amplitude envelope (STFT, window a few periods of $f_0$) and a **two-slope fit** with the noise floor: $|a_p e^{-\sigma_p t} + a_s e^{-\sigma_s t + i(\Delta\omega t + \varphi)}|^2 + \text{floor}^2$ in dB → prompt and slow rates, their amplitudes, the knee, and the beat rate where the beating is visible (a one-slope or no-beat model when the extra terms do not pay off).
3. **Combine:** median over channels and velocities per key; the spread between channels and between velocities is reported as a quality check (these quantities should not depend on either).
4. **Smooth over the keyboard** (step 2): tuning in cents, $\log B$, and per-key decay laws $\sigma(f) = \alpha + \beta f^2$ (as in T-013's model) for the prompt and the slow component, as piecewise polynomials over key number with a break where the data shows one (wound → plain); evaluated at all 88 keys.
5. **Results committed** to `training/results/salamander/` as small CSV/TOML tables, under **CC BY 4.0** with attribution to Salamander (ADR-0007: Salamander-only → CC BY 4.0), with a README of the columns. A driver script regenerates them from `data/`.

**Done when:** tests on synthetic notes recover known $f_0$, $B$, decay rates and beat rates; the tables for all 480 notes are committed with LICENSE and attribution; a results section here (per-key $f_0$ deviation, $B$, decay laws, channel/velocity spread, where the two-slope or the $B$ formula fails); Piano 12 step 1–2 updated with what the data showed.

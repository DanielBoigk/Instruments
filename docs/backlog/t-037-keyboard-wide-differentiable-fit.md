---
title: "T-037 — The keyboard-wide differentiable fit: decay laws as curves over the keys, both mics jointly"
---
# T-037 — The keyboard-wide differentiable fit: decay laws as curves over the keys, both mics jointly

**Status:** open (page written, decisions E1–E5 await the maintainer's review) · **Area:** julia, piano · **Depends on:** T-036

**Read for that:** the [[t-036-differentiable-fit-on-real-notes|T-036 page]] (model `PairFit`, results and lessons), [[piano-12-fitting-to-recordings|Piano 12]] steps 2–3, the [[t-006-per-note-analysis-of-salamander|T-006 page]] (curves, the break at A2, the C8 sample).

**Why:** Piano 12 step 3 asks for the joint fit to run over **curves**, not free per-note values, so the parameters are smooth over the keyboard, fill the keys Salamander lacks (it samples every third key), and cannot overfit one note. T-036 ran the model on one key and left three lessons: (1) **the decays depend on the mic** when each mic is fitted alone, so fit both mics together with shared frequencies and rates; (2) shared decay laws must **start from the sample's own T-006 rates** (from keys.csv one fit diverged); (3) the beat rate's basin is narrow, so beat rates start from T-006. T-007 (the reference piano) builds on this task's curves.

## What

1. **Two-mic model:** `PairFit` with frequencies, rates and beat rates shared by both channels; amplitudes and phases per channel (three per partial each) and the onset per channel (the mics are at different distances). Tests as in T-036 on a synthetic two-channel note.
2. **Stage A, per note:** every chosen sample (E3) fitted alone with its own decay laws, both mics jointly, laws started from the sample's T-006 rates (log-domain fit), beat rates and amplitudes from T-006. This is the best the model does per note, and the start of stage B.
3. **Stage B, curves:** the decay-law coefficients become curves over the keys (E1); all samples are fitted together (their losses add; given the curves they are independent, so they run in parallel). Started from a smooth fit to stage A's laws.
4. **Report:** the cost of the curves (stage B's loss per key vs stage A's), where they fail (keys, registers, the A2 break), the two-mic result (do shared rates fit both mics? the T-036 question), the curves at all 88 keys against T-006's, timings; renders of a few keys to listen to.
5. **Results** committed to `training/results/salamander/` (CC BY 4.0): the curves (TOML, like `curves.toml`) and per-sample parameters (CSV), with the README updated.

## Decisions for the maintainer

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **E1** | What becomes a curve over the keys | (a) only the decay laws ($\alpha_s, \beta_s, \alpha_d, \beta_d$); per note $f_0$, $B$, amplitudes, phases, beat rates, onset; (b) also $B$ (and tuning) as curves; (c) everything that varies smoothly, beat rates included | **(a)**: $f_0$ and $B$ per note are measured to 0.35 cent and 1–2 % (T-006) and the frequency term pins them, and tuning is a property of this instrument's state, not of its design; beat rates scatter over partials with no trend (T-036). The law curves as in T-006: quadratic in octaves, break at A2 (key 45), $\log$ of each coefficient. $B$ stays per note except in the top two octaves, where T-006 could not measure it (there: T-006's curve, held fixed) |
| **E2** | Mics | (a) both jointly, shared frequencies and rates, amplitudes/phases/onset per mic; (b) each mic alone, as T-036 | **(a)**: T-036 lesson 1; the joint fit will show whether three shared components per partial explain both mics (if not, that is the result, and the model needs more components) |
| **E3** | Which velocity layers | (a) all 16; (b) four (v4, v8, v12, v16); (c) one (v8) | **(b)**: the laws should not depend on velocity (linear strings), so four layers suffice to average over and to check that; it cuts the cost 4×. The quietest layers are near the floor in the treble. All 30 keys, C8 included (its $f_0$ is per note, so its semitone-sharp sample does not matter) |
| **E4** | Window and cost per register | (a) 6 s for every key at 48 kHz; (b) window = what the sample allows (≤ 6 s, without the fade: A7 2–3 s, C6 ~4 s), and each key **decimated** to a rate set by its highest fitted partial (8 kHz in the bass, 12–24 kHz in the middle, 48 kHz at the top), STFT sizes scaled to keep their duration | **(b)**: the bass holds most of the work (A0–D#2: ~300 of the ~550 partials per sample set) but its partials end near 1.5–3 kHz. Estimate from T-036's 1.25 s per step (16 partials, 6 s, 48 kHz): (a) ~45 s per step per layer and mic, 400 steps × 4 layers × 2 mics ≈ 40 thread-hours per stage; (b) ~11 s, ≈ 10 thread-hours per stage, ~3 hours per stage on the 4-vCPU VM. Decimation by FFT resampling (FFTW is there; no new dependency) |
| **E5** | Stage B: hard curves or a penalty | (a) hard: the laws are the curves; (b) soft: per-note laws with a penalty pulling them to the curves, fitted jointly | **(a)**: what Piano 12 asks for and what the Rust engine will read; stage A already gives the unconstrained per-note answer to compare with. (b) only if (a) fails badly on some keys, to see whether those keys are real outliers |

## Done when

Tests: the two-mic model recovers a synthetic two-channel note with shared rates and different per-mic amplitudes; gradients of both renderers agree; the decimation is tested (a partial below the new Nyquist survives at its level and frequency). A results section here: stage A and B for 30 keys × the chosen layers × 2 mics, the loss and envelope error per key for both stages, the curves at 88 keys against T-006's, the two-mic answer, timings. The tables in `training/results/salamander/` with README; Piano 12 step 3 updated; follow-ups in the backlog.

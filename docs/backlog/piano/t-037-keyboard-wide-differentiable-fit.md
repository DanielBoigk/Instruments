---
title: "T-037 — The keyboard-wide differentiable fit: decay laws as curves over the keys, both mics jointly"
---
# T-037 — The keyboard-wide differentiable fit: decay laws as curves over the keys, both mics jointly

**Status:** done · **Area:** julia, piano · **Depends on:** T-036

**Read for that:** the [[t-036-differentiable-fit-on-real-notes|T-036 page]] (model `PairFit`, results and lessons), [[piano-12-fitting-to-recordings|Piano 12]] steps 2–3, the [[t-006-per-note-analysis-of-salamander|T-006 page]] (curves, the break at A2, the C8 sample).

**Why:** Piano 12 step 3 asks for the joint fit to run over **curves**, not free per-note values, so the parameters are smooth over the keyboard, fill the keys Salamander lacks (it samples every third key), and cannot overfit one note. T-036 ran the model on one key and left three lessons: (1) **the decays depend on the mic** when each mic is fitted alone, so fit both mics together with shared frequencies and rates; (2) shared decay laws must **start from the sample's own T-006 rates** (from keys.csv one fit diverged); (3) the beat rate's basin is narrow, so beat rates start from T-006. T-007 (the reference piano) builds on this task's curves.

## What

1. **Two-mic model:** `PairFit` with frequencies, rates and beat rates shared by both channels; amplitudes and phases per channel (three per partial each) and the onset per channel (the mics are at different distances). Tests as in T-036 on a synthetic two-channel note.
2. **Stage A, per note:** every chosen sample (E3) fitted alone with its own decay laws, both mics jointly, laws started from the sample's T-006 rates (log-domain fit), beat rates and amplitudes from T-006. This is the best the model does per note, and the start of stage B.
3. **Stage B, curves:** the decay-law coefficients become curves over the keys (E1); all samples are fitted together (their losses add; given the curves they are independent, so they run in parallel). Started from a smooth fit to stage A's laws.
4. **Report:** the cost of the curves (stage B's loss per key vs stage A's), where they fail (keys, registers, the A2 break), the two-mic result (do shared rates fit both mics? the T-036 question), the curves at all 88 keys against T-006's, timings; renders of a few keys to listen to.
5. **Results** committed to `training/results/salamander/` (CC BY 4.0): the curves (TOML, like `curves.toml`) and per-sample parameters (CSV), with the README updated.

## Decisions

All five proposals accepted by the maintainer (Nov 2026).

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **E1** | What becomes a curve over the keys | (a) only the decay laws ($\alpha_s, \beta_s, \alpha_d, \beta_d$); per note $f_0$, $B$, amplitudes, phases, beat rates, onset; (b) also $B$ (and tuning) as curves; (c) everything that varies smoothly, beat rates included | **(a)**: $f_0$ and $B$ per note are measured to 0.35 cent and 1–2 % (T-006) and the frequency term pins them, and tuning is a property of this instrument's state, not of its design; beat rates scatter over partials with no trend (T-036). The law curves as in T-006: quadratic in octaves, break at A2 (key 45), $\log$ of each coefficient. $B$ stays per note except in the top two octaves, where T-006 could not measure it (there: T-006's curve, held fixed) |
| **E2** | Mics | (a) both jointly, shared frequencies and rates, amplitudes/phases/onset per mic; (b) each mic alone, as T-036 | **(a)**: T-036 lesson 1; the joint fit will show whether three shared components per partial explain both mics (if not, that is the result, and the model needs more components) |
| **E3** | Which velocity layers | (a) all 16; (b) four (v4, v8, v12, v16); (c) one (v8) | **(b)**: the laws should not depend on velocity (linear strings), so four layers suffice to average over and to check that; it cuts the cost 4×. The quietest layers are near the floor in the treble. All 30 keys, C8 included (its $f_0$ is per note, so its semitone-sharp sample does not matter) |
| **E4** | Window and cost per register | (a) 6 s for every key at 48 kHz; (b) window = what the sample allows (≤ 6 s, without the fade: A7 2–3 s, C6 ~4 s), and each key **decimated** to a rate set by its highest fitted partial (8 kHz in the bass, 12–24 kHz in the middle, 48 kHz at the top), STFT sizes scaled to keep their duration | **(b)**: the bass holds most of the work (A0–D#2: ~300 of the ~550 partials per sample set) but its partials end near 1.5–3 kHz. Estimate from T-036's 1.25 s per step (16 partials, 6 s, 48 kHz): (a) ~45 s per step per layer and mic, 400 steps × 4 layers × 2 mics ≈ 40 thread-hours per stage; (b) ~11 s, ≈ 10 thread-hours per stage, ~3 hours per stage on the 4-vCPU VM. Decimation by FFT resampling (FFTW is there; no new dependency) |
| **E5** | Stage B: hard curves or a penalty | (a) hard: the laws are the curves; (b) soft: per-note laws with a penalty pulling them to the curves, fitted jointly | **(a)**: what Piano 12 asks for and what the Rust engine will read; stage A already gives the unconstrained per-note answer to compare with. (b) only if (a) fails badly on some keys, to see whether those keys are real outliers |

## Done when

Tests: the two-mic model recovers a synthetic two-channel note with shared rates and different per-mic amplitudes; gradients of both renderers agree; the decimation is tested (a partial below the new Nyquist survives at its level and frequency). A results section here: stage A and B for 30 keys × the chosen layers × 2 mics, the loss and envelope error per key for both stages, the curves at 88 keys against T-006's, the two-mic answer, timings. The tables in `training/results/salamander/` with README; Piano 12 step 3 updated; follow-ups in the backlog.

## Results

Code: `training/src/KeyboardFit.jl` (submodule `InstrumentsTraining.KeyboardFit`, tested in `training/test/keyboardfit.jl`): the two-mic model, a multi-channel `NoteProblem`, the `CurveProblem` and the decimator; `NoteFit.STFTLoss` gained `max_hz`. Driver `training/scripts/t037_fit_keyboard.jl` (checkpoints in `data/t037/`, results in `training/results/salamander/t037_*.{csv,toml}`, CC BY 4.0, columns in its README):

```bash
julia --project=training -t 4 training/scripts/t037_fit_keyboard.jl        # stages A and B (~7 h on the VM)
julia --project=training -t 4 training/scripts/t037_fit_keyboard.jl B      # B from stage A's checkpoint
julia --project=training -t 4 training/scripts/t037_fit_keyboard.jl BR     # resume B (it saves every 25 steps)
julia --project=training -t 4 training/scripts/t037_fit_keyboard.jl time   # cost per register
```

### Method, as it ended up

- **Samples:** 30 keys × layers 4, 8, 12, 16 × both mics; **A0 v4 left out** (T-006 mis-tracked it on both mics, see below): 119 samples.
- **Model per sample:** the two-mic model (E2) with **every partial up to the highest T-006 fitted** at either mic: T-006's gaps (A0: 42–49, C4: 16–19, a mic's missing fundamental) start 6 dB above the floor, so that the loss does not charge the model for partials it does not have. $f_0$, $B$ per note (E1); in the top two octaves (key > 84) $B$ is held at T-006's curve and the frequency term is off.
- **Rate and window (E4):** each sample decimated (windowed sinc, `decimate`) to the lowest of 8, 12, 16, 24 kHz that puts its highest partial below 0.35 of the rate (48 kHz without decimation where nothing lower fits: F#7, C8); window up to 6 s or what the sample has before its fade (C6 4.4 s, A7 2.8 s). The loss only judges the band up to half a partial spacing above the highest partial (`max_hz`).
- **STFT sizes:** T-036's durations (512 … 4096 samples at 48 kHz), but the **largest frame must give 8 bins per partial spacing**: scaled down with the rate, the bass partials (A0: 27 Hz apart) were not resolved, and the fit then traded individual decays for band energy (slow components to −400 dB, envelope errors of 15–25 dB) while the loss went down. A0 now uses 512 … 4096 at 8 kHz (up to 0.5 s).
- **Starts from T-006, guarded:** (1) a mic whose T-006 $f_0$ is > 20 cent off its key's median was mis-tracked (partial numbers shifted; 15 of T-006's 960 channels, all in the bass): its rows are not used (C1 v8, C1 v12 mic 1; both mics of A0 v4: left out). Averaging such a mic's peaks with the other's had pulled C1's $f_0$ by 48 cent and its loss to 490. (2) T-006's envelope fits have **degenerate solutions** that are harmless as envelopes and poison as starts: two components above full scale of one rate in antiphase whose small difference is the partial (they stop cancelling once the rates come from a law: D#2 v16 started at an STFT loss of 50 on one mic), and prompt components of +500 dB decaying in a nanosecond. A row with a component above full scale, a prompt rate above 100/s, or a loudest component 20 dB above the row's level at the onset starts from that level instead; 71 samples have at least one such row (mostly the bass). With both guards every start is within 1–2× the loss of T-006's own fits rendered as they are.
- **Stage A:** each sample alone, decay laws per sample started from a log-domain fit to its own T-006 rates (T-036 lesson), δ held at 0, 400 Adam steps (lr 0.03).
- **Stage B:** initial curves = robust piecewise quadratics (break at A2) through stage A's laws (mean over layers per key). **B0**: every sample re-fitted for 150 steps with its laws held at those curves, from the better of its stage A values and its T-006 start (117 of 119 from stage A), so that notes and curves agree before the joint fit, which then starts at a mean loss of 0.299. (A first attempt built on stage A fits from the unguarded starts began at 6.3: amplitudes fitted to collapsed laws.) Then the joint fit of the 24 curve coefficients and all samples' own parameters, 250 steps (lr 0.02).

**Cost** on the 4-vCPU VM: stage A 3.4 h for 120 samples (about 1000 s per heavy bass sample with four fits sharing the machine, twice the single-thread estimate), B0 1.3 h, stage B 2.2 h (250 steps, ~30 s per step); the whole chain about 7 h. A container restart killed one stage B run near its end, so stage B now saves its state every 25 steps and resumes with `BR`.

### Per key

Medians over the layers; loss = STFT loss, mean of the two mics; T-006 = T-006's per-partial fits of each mic rendered as they are; envelope error over all partials from 0.3 s on; T60 at each key's $f_0$ (A: the median of the samples' own laws, B: the curves).

| key | fs / kHz | window / s | partials | loss T-006 | loss A | loss B | B/A | env. error A / B (dB, 0.3 s on) | T60 slow @ f0 A / B (s) | T60 prompt @ f0 A / B (s) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A0 | 8 | 6.0 | 58 | 0.6884 | 0.5736 | 0.5704 | 0.99 | 4.4 / 4.4 | 18.0 / 20.6 | 11.45 / 13.13 |
| C1 | 8 | 6.0 | 60 | 0.6398 | 0.4517 | 0.4429 | 0.98 | 4.0 / 3.8 | 25.3 / 22.5 | 18.34 / 14.40 |
| D#1 | 8 | 6.0 | 42 | 0.6519 | 0.4919 | 0.4892 | 0.99 | 3.0 / 2.9 | 23.1 / 24.1 | 14.73 / 15.30 |
| F#1 | 8 | 6.0 | 46 | 0.3749 | 0.3245 | 0.3191 | 0.98 | 2.2 / 2.4 | 30.4 / 25.4 | 20.87 / 15.73 |
| A1 | 8 | 6.0 | 39 | 0.4336 | 0.3456 | 0.3436 | 0.99 | 3.0 / 3.0 | 21.7 / 26.2 | 12.13 / 15.65 |
| C2 | 12 | 6.0 | 47 | 0.3585 | 0.2942 | 0.2896 | 0.98 | 3.1 / 3.0 | 27.8 / 26.5 | 15.81 / 15.02 |
| D#2 | 12 | 6.0 | 40 | 0.3276 | 0.2572 | 0.2523 | 0.98 | 2.9 / 2.9 | 22.9 / 26.3 | 12.26 / 13.87 |
| F#2 | 12 | 6.0 | 36 | 0.3050 | 0.2288 | 0.2263 | 0.99 | 3.2 / 2.9 | 28.9 / 25.6 | 15.03 / 12.27 |
| A2 | 8 | 6.0 | 24 | 0.3801 | 0.2788 | 0.2749 | 0.99 | 2.9 / 3.0 | 21.9 / 18.9 | 10.39 / 8.50 |
| C3 | 16 | 6.0 | 31 | 0.2402 | 0.1909 | 0.1854 | 0.97 | 4.7 / 4.1 | 20.1 / 18.9 | 11.14 / 7.54 |
| D#3 | 16 | 6.0 | 27 | 0.1989 | 0.1701 | 0.1696 | 1.00 | 3.1 / 2.8 | 16.9 / 18.7 | 5.46 / 6.61 |
| F#3 | 12 | 6.0 | 20 | 0.2094 | 0.1823 | 0.1834 | 1.01 | 3.7 / 3.0 | 20.2 / 18.4 | 5.48 / 5.74 |
| A3 | 12 | 6.0 | 14 | 0.2066 | 0.1952 | 0.1924 | 0.99 | 3.5 / 3.3 | 20.1 / 18.0 | 6.85 / 4.94 |
| C4 | 12 | 6.0 | 15 | 0.1524 | 0.1326 | 0.1335 | 1.01 | 3.3 / 4.1 | 19.2 / 17.4 | 3.32 / 4.23 |
| D#4 | 12 | 6.0 | 12 | 0.1591 | 0.1481 | 0.1444 | 0.98 | 3.3 / 3.8 | 18.6 / 16.7 | 5.74 / 3.60 |
| F#4 | 12 | 6.0 | 8 | 0.1802 | 0.1524 | 0.1575 | 1.03 | 4.1 / 4.2 | 12.8 / 15.9 | 4.22 / 3.06 |
| A4 | 12 | 6.0 | 8 | 0.1523 | 0.1254 | 0.1261 | 1.01 | 4.2 / 4.8 | 12.3 / 15.0 | 2.71 / 2.59 |
| C5 | 16 | 6.0 | 9 | 0.1450 | 0.1307 | 0.1307 | 1.00 | 3.8 / 4.0 | 13.7 / 14.0 | 2.23 / 2.18 |
| D#5 | 16 | 6.0 | 8 | 0.1561 | 0.1478 | 0.1506 | 1.02 | 5.3 / 4.4 | 15.8 / 12.9 | 3.20 / 1.84 |
| F#5 | 16 | 6.0 | 6 | 0.1073 | 0.1022 | 0.1059 | 1.04 | 4.3 / 6.6 | 16.4 / 11.8 | 1.78 / 1.55 |
| A5 | 16 | 4.9 | 6 | 0.1843 | 0.1782 | 0.1793 | 1.01 | 4.1 / 4.6 | 13.6 / 10.6 | 1.44 / 1.31 |
| C6 | 16 | 3.8 | 4 | 0.2953 | 0.2861 | 0.2862 | 1.00 | 4.9 / 5.2 | 10.8 / 9.3 | 1.37 / 1.10 |
| D#6 | 16 | 4.6 | 4 | 0.2804 | 0.2740 | 0.2730 | 1.00 | 6.0 / 5.2 | 7.1 / 8.1 | 1.05 / 0.93 |
| F#6 | 24 | 3.9 | 4 | 0.2873 | 0.2727 | 0.2674 | 0.98 | 10.5 / 9.8 | 5.9 / 6.8 | 0.84 / 0.79 |
| A6 | 16 | 4.4 | 3 | 0.2518 | 0.2391 | 0.2399 | 1.00 | 5.9 / 4.6 | 6.4 / 5.7 | 0.93 / 0.66 |
| C7 | 24 | 2.8 | 3 | 0.3078 | 0.2892 | 0.2890 | 1.00 | 6.7 / 6.7 | 3.7 / 4.6 | 0.63 / 0.56 |
| D#7 | 24 | 3.4 | 3 | 0.3226 | 0.3058 | 0.3039 | 0.99 | 11.2 / 25.7 | 3.6 / 3.7 | 0.50 / 0.47 |
| F#7 | 48 | 3.3 | 3 | 0.3920 | 0.3635 | 0.3610 | 0.99 | 10.1 / 9.4 | 4.1 / 2.8 | 0.62 / 0.39 |
| A7 | 24 | 2.7 | 2 | 0.3998 | 0.3804 | 0.3751 | 0.99 | 7.5 / 16.3 | 2.2 / 2.1 | 0.39 / 0.33 |
| C8 | 48 | 2.0 | 2 | 0.5207 | 0.4818 | 0.4727 | 0.98 | 21.2 / 28.0 | 1.3 / 1.5 | 0.40 / 0.27 |

### The curves against T-006's laws (T60 at $f_0$)

| key | T-006 slow / prompt (s) | T-037 slow / prompt (s) |
| --- | --- | --- |
| A0 | 40.7 / 19.90 | 20.6 / 13.13 |
| C1 | 43.0 / 16.85 | 22.5 / 14.40 |
| F#1 | 44.8 / 12.65 | 25.4 / 15.73 |
| C2 | 42.2 / 10.08 | 26.5 / 15.02 |
| A2 | 31.7 / 7.09 | 18.9 / 8.50 |
| C3 | 32.0 / 6.97 | 18.9 / 7.54 |
| F#3 | 31.6 / 6.50 | 18.4 / 5.74 |
| C4 | 29.8 / 5.78 | 17.4 / 4.23 |
| A4 | 24.9 / 4.40 | 15.0 / 2.59 |
| C5 | 22.8 / 3.92 | 14.0 / 2.18 |
| F#5 | 18.2 / 2.98 | 11.8 / 1.55 |
| C6 | 13.6 / 2.15 | 9.3 / 1.10 |
| F#6 | 9.3 / 1.48 | 6.8 / 0.79 |
| C7 | 5.8 / 0.98 | 4.6 / 0.56 |
| F#7 | 3.4 / 0.62 | 2.8 / 0.39 |
| C8 | 1.8 / 0.39 | 1.6 / 0.27 |

### What the keyboard fit showed

- **The curves cost nothing measurable.** Stage B (laws as two piecewise quadratics over the key, 24 coefficients for the whole keyboard) ends within −3 … +4 % of stage A's loss at every key (B/A 0.97–1.04, median 0.99); the joint loss went from 0.2988 to 0.2954 over 250 steps. Per-sample decay laws buy nothing that smooth curves do not, so the model file can carry curves (Piano 12 step 3 confirmed).
- **Two mics with shared rates work.** Stage A fits both mics with one set of frequencies, rates and beats and ends below T-006's per-mic fits (each mic with its own per-partial rates) at every key and on both mics: A/T-006 0.88 on average, at most 0.98, 0.6–0.85 in the bass. T-036's mic-dependent decays were the non-uniqueness of per-channel three-component fits, not physics: one string seen by two mics is enough.
- **The slow decay comes out shorter than T-006's.** Slow T60 at $f_0$ is 18–26 s from A0 to C3 and 15–17 s around C4–A4, against T-006's 30–45 s; T-036 saw the same at C4 (22–25 s vs 27 s). The fit sees 6 s, T-006 up to 14 s of envelope, so this is either the fit missing the late tail or T-006's long-window rates carrying the floor and sympathetic ring (430 non-decaying components). It matters for the engine (the tail is what the player hears longest); **T-038** fits longer windows to decide.
- **The two-stage decay is weak in the bass, strong above.** Prompt T60 / slow T60 is about 0.6 from A0 to F#2 (13–16 s vs 19–26 s) and falls to 1/4 at C4, 1/6 at C5 and above: the bass's unisons (two wound strings, few modes coupled to a stiff bridge) barely show a prompt sound.
- **Where it fails:** the top two octaves. Envelope errors grow from 2–4 dB (bass, middle) to 5–11 dB at C6–F#7 and 16–28 dB at D#7, A7 and C8 with the curves: 2–3 partials per note, windows of 2–3 s, $B$ held at T-006's curve, and C8's semitone-sharp sample. Their losses still beat T-006's; the dB errors come from the few partials near the floor.
- **T-006's tables need care as starts:** 15 of 960 channels mis-tracked (all bass; partial numbers shifted), and 376 partial fits in the chosen samples with degenerate decompositions (antiphase pairs above full scale, nanosecond spikes). Both are harmless in T-006's own tables (robust medians, envelopes) and are now guarded in `t037_fit_keyboard.jl`; the T-006 page notes them.
- **Partial gaps matter:** a model without T-006's untracked partials (A0: 42–49) is charged for them by the loss; filling every partial up to the highest is what made the bass fits work, together with STFT frames long enough to resolve 27 Hz spacing.

### Not done here

- The slow tail beyond 6 s: **T-038**. The model file (curves + per-note $f_0$, $B$, amplitudes) is T-015; T-007 builds the reference piano from `t037_curves.toml` and `t037_partials.csv`.

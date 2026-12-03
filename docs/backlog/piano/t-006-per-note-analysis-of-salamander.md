---
title: "T-006 — Per-note analysis of Salamander: f0, B and two-slope decays per partial, smoothed over the keyboard"
---
# T-006 — Per-note analysis of Salamander: f0, B and two-slope decays per partial, smoothed over the keyboard

**Status:** done · **Area:** julia, piano · **Depends on:** T-004, T-014 (data), T-013 (peak tracking)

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

## Results

Code: `training/src/Wav.jl`, `training/src/NoteAnalysis.jl` (tested on synthetic notes in `training/test/noteanalysis.jl`) and the driver `training/scripts/t006_analyse_salamander.jl`, which writes the committed tables of `training/results/salamander/` (CC BY 4.0; columns in its README) and prints the tables below. A full run takes 42 minutes on the 4-vCPU cloud VM; with sample names it only prints the per-partial fits:

```bash
julia --project=training -t 4 training/scripts/t006_analyse_salamander.jl
julia --project=training training/scripts/t006_analyse_salamander.jl C4v8 A0v8
```

### Method, as it ended up

- **Onset:** first 1 ms frame within 30 dB of the loudest, moved back to the foot of the attack. The samples start 1–12 ms before it and are **faded out** over their last ~1.5 s, so the last 2 s (at most 30 %) are never used.
- **Partials:** one zero-padded Hann spectrum of 1.5 s, each partial searched around the running prediction as in T-013, but a peak must stand **10 dB above the median of its search window**, and $B$ enters the prediction only after five partials. Without both, a missing fundamental at one mic (A1, channel 2: the mic sits near a node) let noise peaks derail the track to $B$ = 0.02. Then a robust fit of $f_0$, $B$ (peaks > 3 cents or 4 robust SDs off are dropped).
- **Envelopes:** Blackman–Harris STFT, 12 periods of $f_0$ long (2048–24000 samples), a frame every 20 ms; the floor per partial halfway between partials.
- **Decay model** (`DecayFit`): the plan's two slopes were not enough. In dB, real envelopes show a prompt decay and then **slow beating that persists long after the prompt sound has gone** (C4: beat periods of 2–4 s, 2–14 s after the strike). That is beating *within* the aftersound, between the out-of-phase modes of the unison ([[piano-07-unisons-and-coupled-strings|Piano 07]]), which a prompt-vs-slow beat cannot produce. The fitted model is a prompt component plus a **slow pair** with one rate, the second detuned by $f_b$:
  $A^2 = |a_p e^{-\sigma_p t}e^{i\varphi} + a_s e^{-\sigma_s t} + a_b e^{-\sigma_s t}e^{i(2\pi f_b t+\varphi_b)}|^2 + \text{floor}^2$,
  with one slope, two slopes (coherent: prompt and slow at one frequency interfere, and a power sum biased $\sigma_p$ by 25 % on synthetic notes) and the full model tried in turn, each kept only if it cuts the RMS error to 0.8× the simpler one's. Starts for the full model come from a cost-only grid over beat phase, pair balance and prompt rate; Levenberg–Marquardt alone landed in local minima.
- **Per key:** medians over 16 velocities × 2 channels; decay law $\sigma(f) = \alpha + \beta f^2$ fitted **in the log domain** with robust rejection to the per-partial median rates (a relative-error fit was wrecked by components that do not decay at all).
- **Over the keyboard:** robust piecewise polynomials in octaves from C4: tuning cubic without break; $\log_{10} B$ and the decay-law coefficients quadratic with the break the $B$ data chose.

On synthetic notes (tests) the analysis recovers $f_0$ to < 0.5 cent (peak picking: two components of one partial with different decays and phases make the line asymmetric, worth tenths of a cent), $B$ to < 2 %, decay rates to 3–5 %, beat rates to 3 %. One known weak spot: with a beating slow pair the prompt rate can come out up to 20 % off, because the mirrored pair fits almost as well.

### Per key (medians over 16 velocities × 2 channels)

| key | f0 / Hz | vs ET / cent | curve / cent | B | curve B | partials | resid / cent | T60 slow @ f0 / s | T60 prompt @ f0 / s | two-slope fits | beat fits | median beat / Hz |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A0 | 27.24 | -16.6 | -16.3 | 2.24e-04 | 2.21e-04 | 45 | 4.59 | 46 | 16.5 | 91 % | 66 % | 0.68 |
| C1 | 32.40 | -15.9 | -13.4 | 1.62e-04 | 1.65e-04 | 45 | 4.57 | 36.1 | 18.8 | 85 % | 65 % | 0.74 |
| D#1 | 38.71 | -7.9 | -11.0 | 1.31e-04 | 1.29e-04 | 44 | 4.67 | 36.4 | 16.7 | 91 % | 79 % | 0.12 |
| F#1 | 46.01 | -8.9 | -8.9 | 8.85e-05 | 1.05e-04 | 51 | 2.29 | 59.8 | 15.4 | 81 % | 67 % | 0.94 |
| A1 | 54.81 | -6.1 | -7.2 | 8.92e-05 | 9.00e-05 | 47 | 1.17 | 47.2 | 11.2 | 80 % | 73 % | 0.35 |
| C2 | 65.12 | -7.7 | -5.8 | 8.97e-05 | 8.05e-05 | 44 | 1.54 | 47.9 | 6.88 | 79 % | 75 % | 0.43 |
| D#2 | 77.63 | -3.3 | -4.7 | 7.64e-05 | 7.53e-05 | 37 | 1.35 | 26.5 | 8.24 | 83 % | 70 % | 0.24 |
| F#2 | 92.30 | -3.7 | -3.8 | 7.32e-05 | 7.38e-05 | 27 | 0.86 | 44 | 10.7 | 92 % | 88 % | 0.31 |
| A2 | 109.95 | -0.7 | -3.1 | 7.84e-05 | 7.74e-05 | 25 | 0.83 | 35.1 | 7.44 | 91 % | 86 % | 0.89 |
| C3 | 130.44 | -4.9 | -2.6 | 1.10e-04 | 1.01e-04 | 27 | 0.45 | 25 | 7.44 | 73 % | 72 % | 0.4 |
| D#3 | 155.30 | -2.9 | -2.2 | 1.27e-04 | 1.32e-04 | 25 | 0.63 | 31 | 5.33 | 86 % | 77 % | 0.38 |
| F#3 | 184.45 | -5.1 | -1.9 | 1.72e-04 | 1.73e-04 | 20 | 0.71 | 34.6 | 6.19 | 89 % | 71 % | 0.34 |
| A3 | 219.97 | -0.3 | -1.6 | 2.16e-04 | 2.26e-04 | 16 | 0.56 | 32.8 | 6.71 | 90 % | 73 % | 0.39 |
| C4 | 261.46 | -1.1 | -1.3 | 2.92e-04 | 2.95e-04 | 16 | 0.70 | 26.9 | 4.79 | 84 % | 70 % | 0.49 |
| D#4 | 311.01 | -0.6 | -1.0 | 3.70e-04 | 3.85e-04 | 16 | 0.82 | 35.1 | 6.53 | 90 % | 61 % | 0.66 |
| F#4 | 369.41 | -2.8 | -0.7 | 5.13e-04 | 5.02e-04 | 10 | 0.49 | 30.7 | 5.66 | 86 % | 56 % | 0.59 |
| A4 | 440.16 | +0.6 | -0.2 | 6.44e-04 | 6.55e-04 | 12 | 0.60 | 39.1 | 5.3 | 75 % | 54 % | 0.96 |
| C5 | 524.02 | +2.5 | +0.4 | 8.23e-04 | 8.54e-04 | 9 | 0.68 | 24 | 4.26 | 85 % | 67 % | 1.1 |
| D#5 | 622.76 | +1.4 | +1.1 | 1.14e-03 | 1.11e-03 | 8 | 2.10 | 15.8 | 3.19 | 78 % | 69 % | 0.76 |
| F#5 | 740.84 | +2.0 | +2.1 | 1.43e-03 | 1.45e-03 | 6 | 1.27 | 18.2 | 2.5 | 86 % | 78 % | 1 |
| A5 | 882.18 | +4.3 | +3.3 | 1.84e-03 | 1.89e-03 | 6 | 1.73 | 15.1 | 2.12 | 92 % | 61 % | 1.9 |
| C6 | 1049.19 | +4.4 | +4.9 | 2.58e-03 | 2.46e-03 | 5 | 1.72 | 12.9 | 2.13 | 95 % | 65 % | 2 |
| D#6 | 1248.34 | +5.3 | +6.7 | 3.48e-03 | 3.20e-03 | 4 | 1.56 | 7.63 | 1.89 | 76 % | 57 % | 3.2 |
| F#6 | 1488.63 | +10.1 | +8.9 | 4.17e-03 | 4.16e-03 | 4 | 0.95 | 5.4 | 2.71 | 89 % | 81 % | 2 |
| A6 | 1773.03 | +12.8 | +11.5 | 1.15e-03 | 5.41e-03 | 3 | 3.18 | 6.75 | 2.47 | 91 % | 62 % | 2.5 |
| C7 | 2107.37 | +11.8 | +14.6 | 9.72e-03 | 7.03e-03 | 3 | 3.87 | 4.99 | 1.28 | 90 % | 58 % | 5.8 |
| D#7 | 2502.95 | +9.7 | +18.1 | 9.05e-03 | 9.13e-03 | 3 | 3.53 | 7.97 | 0.726 | 85 % | 55 % | 0.93 |
| F#7 | 2980.33 | +11.9 | +22.1 | 1.21e-02 | 1.19e-02 | 3 | 3.81 | 4 | 1.27 | 77 % | 54 % | 5.9 |
| A7 | 3576.14 | +27.4 | +26.7 | 1.46e-02 | 1.54e-02 | 2 | 0.81 | 2.19 | 0.581 | 85 % | 41 % | 4 |
| C8 | 4426.14 | +96.6 | +31.9 | 1.13e-02 | 2.00e-02 | 4 | 6.19 | 7.83 | 0.418 | 45 % | 16 % | 10 |

T60s are from each key's decay law at its $f_0$; "two-slope fits" counts kinds 2 and 3 among all fitted partials, "beat fits" kind 3. The per-key decay-law coefficients are in `keys.csv` and smoothed in `curves.toml`.

### Consistency

- **Channels:** the two mics agree on $f_0$ to 0.35 cent and on $B$ to 1.2 % (medians over keys); worst C7 (9 cent, 87 %), where only 2–3 partials are above the floor.
- **Velocities:** spread (IQR) of $f_0$ 0.6 cent and of $B$ 2 % (medians); worst A6 ($B$ 39 %) and C7.
- **$B$ = 0** (fewer than 3 partials or a negative fit) in 138 of 960 channels, all in the top two octaves: there $B$ is barely measurable from isolated notes and the curve is the better value.
- **Decay fits** over 17 810 partials: 0.5 % not fitted, 15 % one slope, 14 % two slopes, **71 % prompt + beating slow pair**; RMS error median 2.3 dB, 90th percentile 3.5 dB, most of it in the deep beat notches, where a dB residual is very sensitive.
- **430 slow components that do not decay** within the recording ($\sigma_s < 10^{-3}$). Left out of the decay laws; candidates are sympathetic resonances of other strings and the floor of the room. T-036 should look at them.

### What the data showed

- **Tuning:** a stretch from −16 cent at A0 to about +30 cent at C8 (curve), as tuners do it ([[piano-04-stiffness-and-inharmonicity|Piano 04]]). **The C8 sample is a semitone sharp** (+97 cent in every layer and both channels: the string sounds at 4434 Hz, checked in the raw spectrum). The robust curve ignores it; whoever renders Salamander's C8 should know.
- **$B$:** smallest around A2 ($7.4\cdot10^{-5}$) and rising to both sides: $2.2\cdot10^{-4}$ at A0 (short wound bass strings of a 2 m grand), $2.9\cdot10^{-4}$ at C4 (Piano 04's estimate: $3.9\cdot10^{-4}$), $10^{-2}$ in the top octave. The break chosen by the data is at **A2 (key 45)**, the change of slope where the wound strings end; residuals of the $f_n$ formula are below 1 cent in the middle and 2–5 cent in the bass.
- **Two-stage decay everywhere:** slow T60 at the fundamental 35–60 s in the bass, ~30 s in the middle, 4–8 s in the top octave; prompt T60 4–5× shorter. Beating rates 0.3–1 Hz up to C5 and 2–10 Hz in the top two octaves.
- **Partial counts for the engine** ([[piano-14-computational-cost|Piano 14]]): with the fitted $B$, A0 has 150 partials below 10 kHz (the table there is updated).

### Known issues of the tables (found by T-037)

Harmless for the medians and curves above, but not for using rows as starting values: **15 of 960 channels are mis-tracked** (all in the bass, e.g. A0 v4 both mics, C1 v8 and v12 mic 1: $f_0$ 4–6 semitones low, partial numbers shifted; recognisable as $f_0$ more than 20 cent off the key's median), and some partial fits are **degenerate decompositions** (two components above full scale of one rate in antiphase whose difference is the partial; prompt components of +500 dB that decay in a nanosecond: 376 rows in the 119 samples T-037 used). [[t-037-keyboard-wide-differentiable-fit|T-037]]'s driver guards against both.

### Not done here

- Velocity → hammer and strike position: T-035. The real-note fit: T-036, which should start from `partials.csv` and model the slow pair. Residual: T-012. Release: later. MAPS (all keys) is not downloaded yet.

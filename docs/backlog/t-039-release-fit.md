---
title: "T-039 — Release fit: damped decay rates from Salamander's release samples replace the placeholder dampers"
---
# T-039 — Release fit: damped decay rates from Salamander's release samples replace the placeholder dampers

**Status:** in progress — H1–H5 accepted (maintainer, Dec 2026) · **Area:** julia, piano · **Depends on:** T-007

**Read for that:** [[t-007-modal-reference-piano|T-007]] (H5, *Final*), [[piano-12-fitting-to-recordings|Piano 12]] step 1 item 6, [[piano-09-dampers-pedals-sympathetic|Piano 09]] (dampers and note-off), [[piano-model-file|Piano model file]] (`[damper]`, `partial.damped_decay`), [[t-038-slow-tail-beyond-six-seconds|T-038]] (the free rates the damped ones must exceed), `training/src/ReferencePiano.jl`.

**Why:** T-007 H5 gave every damped key a placeholder: T60 0.3 s at every partial. Since T-009 the plugin plays it, and a released note stops too abruptly and too evenly over the partials. Salamander recorded the release; this task fits it.

## The data (checked before writing this page)

The backlog row named `rel1–88`. **Those are not string decays**: they are 0.46 s key and hammer *release noises*, one per key, which the SFZ plays at −37 dB without pitch tracking (`pitch_keytrack=0`). They belong to the noises of T-010 ([[piano-10-mechanical-noises|Piano 10]]).

The damped string sound is in the **`harm*` samples** ("string resonance releases in minor thirds in three layers", Salamander README): `harmL<note>` (loud, SFZ velocity ≥ 45), `harmS<note>` (soft, < 45), `harmV3<note>` (a third, quieter layer), each at the 23 sampled keys **A0 … D#6** (MIDI 21–87), 69 files of 1.9–2.8 s, stereo, the same two mics. D#6 is the last key with a damper sampled; Yamaha C5 has none from F#6 (MIDI 90) up, as T-007 assumed. Each file starts while the note still rings, 0.05–0.4 s before the decay sets in, and falls 25–40 dB within about 0.5 s.

A first look (Python, one mic, peak per partial in ±2 % of $f_n$, slope over 0.25 s after the peak; not the fit):

| sample | partials 1–8: damped T60 over the first 0.25 s (s) | after 0.4 s |
| --- | --- | --- |
| harmLA0 | 1.1, 3.8, 1.4, 6.4, 1.4, 0.5, 0.4, 0.8 | −1 … −20 dB/s |
| harmLC4 | 1.0, 0.9, 0.4, 1.0, 0.4, 2.7, 0.6, — | −16 … −45 dB/s |
| harmSC4 | 1.8, 1.4, 0.6, 0.9, 1.0, 3.4, 0.9, 0.8 | |
| harmLA5 | 0.6, 1.7, 7.3, 1.0, … (from n = 5 at the noise floor) | |
| harmLD#6 | 1.2, 4.4, 1.0, 0.9, 0.7, … | |

So: damped T60s of **0.4–2 s**, 1.3–7× the placeholder, uneven over the partials; a few partials barely damped (C4 n = 6, D#6 n = 2, A0 n = 2 and 4); and after the first 25–40 dB a **slow residual** of −1 … −45 dB/s. Candidates for both: partials with a node near the damper's contact line (a damper cannot damp them), the other strings of the unison, sympathetic strings without dampers, the room.

## What

1. **Analysis** (`InstrumentsTraining.ReleaseFit`, driver `training/scripts/t039_release_fit.jl`): per `harm*` sample and mic, the partial envelopes at the frequencies of the reference (`ReferencePiano`'s tables at that key) with `NoteAnalysis.partial_envelopes`; the **damping onset** (the time the broadband level starts to fall) and per partial a fit of the damped part (H2) above the noise floor; the level of the residual and when it takes over.
2. **Law over the keyboard** (H3): the damped rates as smooth curves over key and partial frequency, fitted robustly over the three layers and both mics; extended to E6 and F6 (no sample) and never below the free rate.
3. **Reference and model** (H4, H5): `ReferencePiano.expand` takes the fitted damped rates instead of `DAMPED_T60`; the model directory is rebuilt with `[damper] placeholder = false`, its golden vectors regenerated (their releases change); Rust's golden tests and the plugin point to it.
4. **Check:** render each `harm*` situation with the reference (the key at the layer's velocity, released at the sample's damping onset) and compare the per-partial envelopes after the release with the recording; listen.

## Decisions

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **H1** | Which samples | (a) the `harm*` samples (69, 23 keys, 3 layers) for the damped rates; `rel1–88` go to T-010 as release noises; (b) `rel1–88` as the backlog row said | **(a)**: `rel1–88` hold no string decay (above); the backlog row and Piano 12 are corrected |
| **H2** | What the damped decay is in the model | (a) **one damped rate per partial** (format v1 as it is: `partial.damped_decay`, switched at the note-off), fitted to the first 25–30 dB after the damping onset; the residual and the onset delay are measured and reported, not modelled; (b) (a) plus a second, slow damped component per partial for the residual: needs a format change (v2) and Rust; (c) (a) plus a damper delay or ramp (the felt's travel and absorption, tens of ms, [[piano-09-dampers-pedals-sympathetic\|Piano 09]]): a new manifest field and a time-varying rate in the engine (format change) | **(a)**: it is what format v1 and the engine already do, the first 25–30 dB are what a listener hears of a release in a passage, and the residual's cause is open (it overlaps with sympathetic resonance, T-010). The measured delay and residual go into the results and, if they matter when listening, into a problem-log entry |
| **H3** | How the rates are smoothed and filled | (a) per key a law $\log\sigma_d(f) = a(k) + b(k)\log f$ fitted robustly (Huber, like T-006's laws) over the partials of the three layers and both mics, then $a$, $b$ as piecewise-linear curves over the 23 sampled keys (`curve.damper_*` in the model file for documentation), per-partial outliers (barely damped partials) **not** kept; (b) per-partial rates at sampled keys kept exactly (like the amplitudes, T-007 H3), law only between keys; (c) one rate per key for all partials | **(a)**: per-partial damped rates are noisy (one slope over ~0.3 s, partials near the floor), and a barely damped partial kept at one key would ring after release at that key only; (b) if the check shows the law misses audible structure |
| **H4** | Damped rate of the three components and of the free rate | (a) all components of a partial (prompt, slow, partner) get the same damped rate $\max(\sigma_d, \sigma)$, as now; (b) the damper's damping **added**: $\sigma + \sigma_d^\text{extra}$ | **(a)**: the fit measures the total decay after release, and the free rates are 10–100× smaller, so (b) changes nothing measurable |
| **H5** | Where the new model goes | (a) a new version directory `models/piano/salamander-c5/2026-12-01-r2/` (`model_version` the same string), plugin and tests switched to it, the old directory deleted (it stays in Git history); (b) keep both directories in the tree; (c) overwrite `2026-12-01/` in place | **(a)**: a model directory never changes once committed (golden vectors are tied to it), and one model in the tree keeps the plugin, the tests and the vault pointing at the same thing |

All five proposals accepted by the maintainer (Dec 2026).

## Done when

Tests first: on synthetic release envelopes (a free decay that switches to a known damped rate at a known onset, plus a residual and noise) the analysis recovers the onset to 10 ms and the rates to 5 %; the law fit recovers known $a(k)$, $b(k)$ from noisy per-partial rates with outliers; `expand` uses the fitted rates (damped ≥ free, keys without damper unchanged); the reference's release matches the closed form with the fitted rates. Julia tests, Rust gates (golden tests against the new directory), plugin gates (bundle, `clap-validator`) green.

A results section here: per register the damped T60s (law and per-sample spread), the onset delay, the residual's level and slope, the envelope error of the reference's releases against the recordings, notes from listening; `training/results/salamander/t039_damper.csv` (per sample and partial) and the law in `curves`; the new model directory with `[damper] placeholder = false`; Piano 12 (item 6 done), the Piano model file page and the backlog row (`harm*`, not `rel1–88`) updated; `rel1–88` noted under T-010.

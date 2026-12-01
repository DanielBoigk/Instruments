---
title: "T-038 — The slow tail beyond 6 s: which slow decay the curves carry"
---
# T-038 — The slow tail beyond 6 s: which slow decay the curves carry

**Status:** done — curves with per-partial deviations (G5) and fade-aware windows (G7); G1 check passed (G6: 0.94–1.09 on 7 samples). **Rerun by [[t-007-modal-reference-piano|T-007]] (H8, H9):** the committed `t038_*` tables now come from the fit with an attack span (0–0.5 s) and levelled treble starts; slow T60 in the middle 6–8 % shorter, prompt curve faster (C4 4.1 s); the tables below are the G5–G7 run (`data/t038/v2/`) · **Area:** julia, piano · **Depends on:** T-037

**Read for that:** the [[t-037-keyboard-wide-differentiable-fit|T-037 page]] (model, curves, results), the [[t-006-per-note-analysis-of-salamander|T-006 page]] (decay model, envelopes, known issues), [[piano-12-fitting-to-recordings|Piano 12]] step 3, [[piano-07-unisons-and-coupled-strings|Piano 07]].

**Why:** T-037's curves give a slow T60 at $f_0$ of about 18–26 s from A0 to C3 and 15–17 s from C4 to A4; T-006's laws say 30–45 s and about 25–30 s. T-037 sees 6 s of each note, T-006 up to 14 s of envelope. The slow decay is the tail the player hears longest, so the reference piano (T-007) and the engine need the right one. Two explanations, with different consequences:

1. **The tail really decays more slowly than the first 6 s show** (more than one slow mode per partial: the slow decay rate falls over time). Then T-037 is too short-sighted, and the question is whether the three components per partial can follow the whole tail or a fourth is needed.
2. **T-006's long windows picked up what is not the string:** the floor, the room, and the strings above about F6 that have no dampers and ring along with every note (T-006 found 430 slow components that do not decay at all). Then T-037 is right and T-006's laws are biased.

The samples allow the test: before the fade-out there are 18–24 s from A0 to C2, 11–14 s from A2 to C5, about 10 s at F#5; from C6 up the 6 s window already covers everything (2.8–4.4 s), so T-038 concerns 19 keys.

## What

1. **Diagnose first (no fitting, minutes):**
   - render T-037's stage B fit of each sample over the whole usable length and compare its per-partial envelopes with the recording's after 6 s: is the recording above the model's extrapolation (explanation 1), and by how much per register?
   - run T-006's decay fit on the same envelopes **cut at 6 s**: if its slow rates move to T-037's, the window alone explains the difference;
   - look at the spectrum between partials in the tail for lines that do not belong to the note (undamped strings, explanation 2).
2. **Fit the tail** by the method of G1, with the time weighting of G2 and the floor of G4, starting from T-037 (`data/t037/` checkpoints and `t037_*` tables).
3. **Decide what the curves carry** per register (G3), and write them as `training/results/salamander/t038_curves.toml` (CC BY 4.0, same format as `t037_curves.toml`, which stays as it is), with per-key slow and prompt T60 at $f_0$ for 6 s and full windows side by side.
4. **Report:** the diagnosis, the fitted tail against T-006 and T-037 per key, the envelope error after 6 s, timings; T-007 then knows which curves to use.

## Decisions

All four proposals accepted by the maintainer (Dec 2026).

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **G1** | How to fit the long tail | (a) T-037's stage B again (audio, STFT loss) with full windows, warm-started from T-037: windows 2–4× longer in the bass and middle, about 2.7× the cost, ~5–6 h for 250 steps on the VM (half with layers 8 and 16 only); (b) in the **envelope domain**: the decay-law curves fitted to the measured per-partial envelopes over the whole length (T-006's `partial_envelopes`), with T-037's amplitudes, phases and beat rates as the start and the model's envelope in closed form (as T-006's `DecayFit`, but with the shared curves): minutes for the whole keyboard; (c) (b) for the keyboard, (a) on three keys (C2, C4, A4, v8) as the check that both domains agree | **(c)**: the tail is a question about envelopes, and (b) sees all of it at almost no cost; the audio-domain check on three keys keeps it honest (phases and beating between components are seen there, not in envelopes). If (b) and (a) disagree by more than 10 % in slow T60 on the check keys, stop and report |
| **G2** | Weight of the tail against the attack | (a) every frame alike (in 20 s of A0, 70 % of the frames are after 6 s, and the attack that T-037 fits well would hardly count); (b) the spans 0–2 s, 2–6 s and 6 s–end count a third each | **(b)**: the tail gets its say without the attack being given up |
| **G3** | If three components per partial cannot follow the whole tail | (a) keep three; per register, the curves carry the slow rate that fits the tail (the attack's slow rate then comes out a little long); (b) add a **fourth, slower component** per partial (a third decay stage) where needed: up to 33 % more resonators in the engine for those partials ([[piano-14-computational-cost\|Piano 14]]); (c) decide from the diagnosis | **(c) with a rule agreed now**: keep three (a) unless, after the refit, more than a third of the partials of a register still leave the recording more than 3 dB above the model over the tail; in that case stop and bring the numbers before adding a component |
| **G4** | Floor and sympathetic ringing in the tail | (a) the measured floor, as T-037, and envelope errors only where a partial is 10 dB above it (instead of 6 dB) in the tail; lines that are not the note's are reported, not modelled; (b) model the undamped strings' sympathetic lines now | **(a)**: sympathetic resonance belongs to T-010 (pedals, sympathetic strings); here it only must not bias the slow rates, which a stricter floor margin and the diagnosis of step 1 take care of |

Three more, after the G1 check failed (maintainer, Dec 2026):

| | Question | Decision |
| --- | --- | --- |
| **G5** | The per-partial slow rates scatter ±30 % around the law (fundamental and 3rd slow, 2nd fast) | **Per-partial deviations as curves:** for partials n = 1–8, log factors on σ_s and on the prompt difference (T-037's δ_s, δ_p), each a quadratic curve over the key with the laws' segments (`CurveProblem(...; ndev = 8)`, 96 coefficients); partials above 8 follow the law. A penalty λ Σ δ² pulls them towards the law, λ = 0.1 × (the sample's loss at the start) / (number of δ). No cost in the engine (rates are precomputed). |
| **G6** | How to judge G1 with deviations | Both domains fit the deviations of n = 1–8 freely per sample (same penalty); compare the **level-weighted slow T60 over n = 1–8** (weights: the recording's peak partial amplitudes); rule stays 10 %. |
| **G7** | 39 of 119 samples fade out earlier than the 2 s cut assumes (all of A0–D#2 by 1.5–2.5 s, A2, C4 v4, A4 v4/8/16, F#5 by ~0.5 s) | Every window stops where the sample's **measured fade-out** begins (`TailFit.fade_start`: the background noise at 6–16 kHz falls 1.5 dB below its level 10–6 s before the end; one block of 0.25 s earlier). |

## Done when

Tests: the envelope-domain fit recovers known curves from synthetic envelopes with a beating slow pair, a noise floor and a non-decaying line; the time weighting is tested on a case where an unweighted fit would favour the tail. A results section here: the diagnosis (extrapolation vs recording after 6 s, T-006 cut at 6 s), the refitted curves against T-006's and T-037's per key, the audio-domain check on three keys, the G3 outcome, timings; `t038_curves.toml` with README; Piano 12 step 3 updated; follow-ups in the backlog.

## Results so far (interim: stopped by G1's rule)

Code: `training/src/TailFit.jl` (submodule `InstrumentsTraining.TailFit`, tested in `training/test/tailfit.jl`): T-037's joint model seen through per-partial envelopes in closed form, with the measured floor added in power, G2's span weights and G4's margins (6 dB before 6 s, 10 dB after); same θ layout as T-037, so `KeyboardFit.CurveProblem` fits the curves unchanged. `NoteFit.STFTLoss` gained `span_edges` (G2 in the audio domain); `t037_fit_keyboard.jl`'s `prepare` takes `maxdur` and `span_edges`. Driver `training/scripts/t038_slow_tail.jl` (modes `diag`, `fit`, `audio`, `report`; checkpoints and the provisional `t038_curves.toml`, `t038_keys.csv` in `data/t038/`, **not** committed to `results/` until the check is resolved).

Costs on the 4-vCPU VM: envelopes of 119 samples 30 s; envelope fit stage EA (each sample, own laws, 300 steps) 4 min, EB (B0-like 150 steps, then curves + all samples, 300 steps) 6 min; audio check 250 steps: C2 (20 s at 12 kHz) 23 min, C4 (14 s at 16 kHz) 13 min, A4 (11 s at 24 kHz) 11 min; diagnosis 34 min (T-006's decay fit on 83 samples twice).

### Step 1: diagnosis

**T-037 extrapolated past 6 s** (stage B, medians over layers, mics and partials with tail frames): the recording is **above the model after 6 s at every key**, median +0.3 … +6.8 dB, and 19–100 % of the partials are more than 3 dB above (bass 28–62 %, middle 37–77 %). Envelope RMS error 1–4 dB before 6 s, 5–8 dB after.

**T-006's decay fit cut at 6 s** (same 4 layers × 2 mics, T60 at f0, slow / prompt in s):

| key | whole length | cut at 6 s | T-037 curves |
| --- | --- | --- | --- |
| A0 | 39.5 / 14.4 | 47.6 / 8.9 | 20.6 / 13.1 |
| C2 | 59.9 / 6.8 | 37.3 / 5.0 | 26.5 / 15.0 |
| A2 | 35.4 / 7.5 | 49.9 / 7.1 | 18.9 / 8.5 |
| C3 | 24.7 / 9.3 | 16.6 / 6.1 | 18.9 / 7.5 |
| F#3 | 34.7 / 6.1 | 16.2 / 3.9 | 18.4 / 5.7 |
| C4 | 26.0 / 5.1 | 18.6 / 3.7 | 17.4 / 4.2 |
| A4 | 44.4 / 5.1 | 12.7 / 2.9 | 15.0 / 2.6 |
| C5 | 24.0 / 4.3 | 13.8 / 2.9 | 14.0 / 2.2 |
| F#5 | 19.0 / 2.8 | 15.9 / 2.2 | 11.8 / 1.6 |

From C3 up, **cut at 6 s T-006 lands on T-037** (within ~15 %): the window alone explains the difference there. In the bass, T-006's cut fits scatter (24–50 s; the slow pair's beats of 0.1–1 Hz are barely sampled in 6 s, and up to 30 non-decaying components per key appear in the cut fits).

**Foreign lines in the tail** (v8, 6 s to the fade, 15 dB above the local median, away from the partials): 56–241 per key, almost none at the undamped strings' partials (0–6 within 3 cent); the strongest are **mains hum at 50/100 Hz** (in the bass up to +6 dB above the strongest partial in the tail) and lines at 145, 300, 434, 500 Hz, 12–33 dB below in the middle. They do not sit on the partials, so they enter the fits only through the floor estimate.

**Diagnosis: explanation 1.** The tail really decays more slowly than the first 6 s show; T-006's long windows were closer to the truth than T-037, though (see below) still too long.

### Step 2: the envelope-domain fit (provisional)

Slow / prompt T60 at f0 (s), and the median tail excess (recording − model after 6 s, dB):

| key | T-006 | T-037 (6 s) | T-038 per sample (EA) | T-038 curves | tail excess T-037 / T-038 |
| --- | --- | --- | --- | --- | --- |
| A0 | 46.1 / 16.5 | 20.6 / 13.1 | 33.6 / 16.7 | 33.4 / 15.1 | +4.6 / +0.0 |
| C1 | 36.1 / 18.8 | 22.5 / 14.4 | 29.6 / 17.7 | 32.5 / 16.6 | +3.2 / −0.1 |
| F#1 | 59.8 / 15.4 | 25.4 / 15.7 | 30.7 / 19.7 | 31.0 / 17.6 | +2.3 / −0.0 |
| C2 | 47.9 / 6.9 | 26.5 / 15.0 | 28.8 / 17.5 | 29.9 / 16.5 | +1.5 / −0.1 |
| A2 | 35.1 / 7.4 | 18.9 / 8.5 | 25.4 / 9.9 | 24.5 / 7.0 | +2.9 / +0.5 |
| C3 | 25.0 / 7.4 | 18.9 / 7.5 | 23.1 / 8.8 | 25.1 / 7.2 | +1.7 / −0.4 |
| F#3 | 34.6 / 6.2 | 18.4 / 5.7 | 25.2 / 6.5 | 25.2 / 7.1 | +2.5 / −0.1 |
| C4 | 26.9 / 4.8 | 17.4 / 4.2 | 23.4 / 4.0 | 23.9 / 6.5 | +5.0 / +0.7 |
| A4 | 39.1 / 5.3 | 15.0 / 2.6 | 19.8 / 3.5 | 19.7 / 5.0 | +4.8 / +0.7 |
| C5 | 24.0 / 4.3 | 14.0 / 2.2 | 19.3 / 3.5 | 17.9 / 4.4 | +4.0 / +0.4 |
| F#5 | 18.2 / 2.5 | 11.8 / 1.6 | 17.1 / 2.1 | 14.0 / 3.3 | +6.8 / +2.0 |
| C6 | 12.9 / 2.1 | 9.3 / 1.1 | 10.5 / 1.9 | 10.3 / 2.3 | – |
| C7 | 5.0 / 1.3 | 4.6 / 0.6 | 3.6 / 0.4 | 4.5 / 0.9 | – |

Slow T60 comes out **~30–33 s in the bass and 20–25 s in the middle**, between T-037 and T-006. Envelope RMS after 6 s falls from 5–8 dB to 2–4 dB, and before 6 s it does not get worse (1–4 dB). Curves and per-sample laws agree to ~10 %.

**G3:** the share of partials still more than 3 dB above the model after 6 s is 5 % (A0–G#2), 4 % (A2–B3), 7 % (C4–F#5) and 0 % (G5–C8) with the curves (T-037: 44–65 %). Three components are enough, so no fourth one.

**G1 check** (own laws, whole window, G2 weighting, started from T-037; slow / prompt T60 at f0, s):

| sample | audio | envelope | slow: envelope / audio |
| --- | --- | --- | --- |
| C2 v8 | 29.6 / 17.7 | 29.0 / 16.7 | 0.98 |
| C4 v8 | 20.7 / 3.3 | 24.1 / 4.0 | **1.16** |
| A4 v8 | 19.6 / 2.7 | 20.0 / 3.5 | 1.02 |

C4 exceeds the 10 % rule, so the fit stops here. Both domains confirm that the slow decay is longer than T-037's 17.4 s at C4. Open points for the maintainer: the audio fit started at T-037's laws, and its loss had flattened by step 250 (0.1427 at step 100, 0.1420 at step 250). Possible next steps: (a) rerun the C4 audio check from the envelope solution and from T-037, to see whether the gap is a basin or a real difference between the domains (≈ 30 min); (b) add check samples (C4 v4/v12/v16, D#4) to see whether C4 v8 is an outlier; (c) accept the envelope curves with the C4 deviation noted.

### More check samples (maintainer: option (b), Dec 2026)

The same audio check on C4 v4, v12, v16 and D#4 v8 (`t038_slow_tail.jl audio C4v4 C4v12 C4v16 D#4v8`, 4 threads, 6–17 min each):

| sample | audio: slow / prompt (s) | envelope: slow / prompt (s) | slow: envelope / audio |
| --- | --- | --- | --- |
| C2 v8 | 29.6 / 17.7 | 29.0 / 16.7 | 0.98 |
| A4 v8 | 19.6 / 2.7 | 20.0 / 3.5 | 1.02 |
| C4 v4 | 18.5 / 3.6 | 20.4 / 4.4 | **1.11** |
| C4 v8 | 20.7 / 3.3 | 24.1 / 4.0 | **1.16** |
| C4 v12 | 24.7 / 3.2 | 24.5 / 3.9 | 0.99 |
| C4 v16 | 20.1 / 3.2 | 22.6 / 3.6 | **1.13** |
| D#4 v8 | 15.9 / 2.8 | 21.1 / 4.7 | **1.33** |

**C4 v8 is not an outlier.** Around C4–D#4 the envelope domain gives a slow decay longer than the audio domain on 4 of 5 samples (+11 … +33 %), and its prompt decay is always longer too (+15 … +66 %). At C2 and A4 the two agree. Across C4's layers the audio fit's slow T60 spreads from 18.5 to 24.7 s, which is wider than the gap at C4 itself. At D#4 the audio fit hardly moves from T-037 (15.9 s against 16.7 s). The disagreement is therefore systematic in the middle register: the rule is exceeded, and the curves stay provisional.

Candidate causes, not yet examined: (1) the STFT envelope (12-period window, peak within ± f0/4) merges the beating slow pair with the prompt component differently from the audio loss's log-spectrum; (2) the audio loss gives the tail less weight per frame in practice (its ε floor 80 dB below the loudest bin flattens the quiet tail); (3) both fits have flat directions between the prompt and slow rates (T-006 saw prompt rates 20 % off with a beating pair).

### Cause of the gap (maintainer: option (a), Dec 2026)

Both fits of C4 v8 and D#4 v8 compared partial by partial: each θ scored in both domains, the audio loss split by partial and span, envelope-domain refits with other choices, and the audio fit restarted from the envelope solution (ad-hoc scripts, not committed; ~25 min in all).

**1. Each fit wins in its own domain and loses in the other.** In the audio loss, the envelope θ fits the **tail after 6 s better** than the audio θ (−0.0034 at C4, −0.0044 at D#4, mostly partials 2, 3, 5, 7) but loses more in 0–2 s (+0.0096, +0.0137) and 2–6 s. In the envelope domain the audio θ fits 0.3–6 s better on the same partials (e.g. D#4 n = 2: 0.9 against 4.4 dB RMS) and leaves the tail 3–7 dB above the model on n = 3–8. Both domains see **the same conflict between the attack and the tail**, and settle it differently.

**2. The conflict comes from the law, not from the windows or the ε floor.** With free per-partial rates (δ unmasked, envelope domain), the slow T60 is far from smooth in n: C4 26.5 / 16.5 / 28.5 / 18.2 / 21.7 s for n = 1…5, D#4 21.2 / 14.8 / 25.9 / 21.4 / 16.6 s. T-006's per-partial fits (16 layers × 2 mics) show the same from A3 to A4: the fundamental 30–60 s, the 2nd partial 17–20 s, the 3rd longer again. A law σ_s = α_s + β_s f² cannot follow that, so its value at f0 (an intercept, set mostly by n = 1–3) depends on **how each loss weighs the partials**. In the envelope domain the same data give 24.1 (equal per partial, as T-038), 22.9 (L1), 24.5 (no span weights), 24.5 / 23.4 (partials weighted like the audio loss, L2 / L1), **27.6 and 16.8** (weighted by amplitude, C4 / D#4). The audio loss is dominated by the loud partials (D#4: n = 2 carries the most), so it is pulled towards the fast 2nd partial. The window and ε are not the cause: ε sits at −95 … −101 dB (amplitude), close to the envelope fit's floor + 10 dB, and the audio loss still prefers the envelope θ in the tail.

**3. Both landscapes are flat along the slow rate.** The envelope fit started from the audio θ ends **lower** (8.41 against 8.60 at C4, 10.86 against 11.10 at D#4) at 22.4 s and 18.8 s: the 300-step EA fit from T-037 had stopped in a shallow region. The audio fit started from the envelope θ returns to 21.7 s at C4 (loss 0.14232 against 0.14198 at 20.7 s) and to 16.3 s at D#4 (0.15097 against 0.14990 at 15.9 s).

| sample | audio (from T-037 / from envelope θ) | envelope (from T-037 / from audio θ) | best of each: envelope / audio |
| --- | --- | --- | --- |
| C4 v8 | 20.7 / 21.7 | 24.1 / 22.4 | 1.08 |
| D#4 v8 | 15.9 / 16.3 | 21.1 / 18.8 | 1.18 |

**Conclusion.** Part of the gap is convergence and flatness (C4: 16 % → 8 % with the better minima). The rest is real and has one cause: **the per-partial slow rates around C4–D#4 scatter ±30 % around any smooth law (fast even partials, slow 1st and 3rd), and the two losses weigh the partials differently**: equal per partial in the envelope domain, by loudness in the audio domain. Neither domain is "wrong". (The guess that the gap sits mainly in the law's value at f0 did not hold up; see *Level-weighted comparison* below.) Ways forward for the maintainer: (i) compare the two domains by the law over the partials that carry the sound (e.g. the level-weighted mean T60 of n = 1–8) instead of the intercept; (ii) let the curves carry per-partial deviations (T-037 holds δ at 0; a δ per partial number, shared over a register, would take the even/odd pattern); (iii) choose a partial weighting for the envelope fit on purpose (equal or by loudness) and refit; (iv) run EA longer or from several starts, since its slow T60 moved by 7–11 % with the start.

### Level-weighted comparison (maintainer: option (i), Dec 2026)

The G1 check now also compares the laws over the partials that carry the sound: the mean slow T60 of partials n = 1–8 under each fit's law, weighted by the partial's peak measured envelope amplitude (linear, mean over mics). The weights come from the recording, so both fits get the same ones. Function `weighted_slow_t60`; `audio_table` in `t038_slow_tail.jl` prints it next to the value at f0.

| sample | slow at f0: envelope / audio | level-weighted slow T60 n = 1–8: audio / envelope (s) | ratio |
| --- | --- | --- | --- |
| C2 v8 | 0.98 | 29.2 / 28.7 | 0.98 |
| A4 v8 | 1.02 | 17.6 / 18.3 | 1.04 |
| C4 v4 | 1.11 | 17.8 / 19.6 | **1.10** |
| C4 v8 | 1.16 | 19.3 / 22.4 | **1.16** |
| C4 v12 | 0.99 | 22.4 / 22.5 | 1.01 |
| C4 v16 | 1.13 | 18.6 / 20.9 | **1.12** |
| D#4 v8 | 1.33 | 14.9 / 19.4 | **1.29** |

With the better minima of the restarts (C4 v8, D#4 v8): audio 19.3 (from T-037) / 20.2 (from the envelope θ), envelope 22.4 (EA) / 20.9 (from the audio θ); D#4 audio 14.9 / 15.3, envelope 19.4 / 17.5. Best against best: **1.03 at C4 v8, 1.14 at D#4 v8**.

**Outcome:** the ratios hardly change (largest change 0.04). The two laws differ by **nearly the same factor at every partial from 1 to 8**, so the gap is not an artefact of reading the law at f0. Per the rule, the check still fails on 4 of 7 samples (and on D#4 v8 even with the better minima). What remains is what *Cause of the gap* found: the domains weigh partials whose own rates scatter ±30 % differently (the audio loss is pulled by the loud, fast 2nd partial), on top of flat landscapes. Options left: (ii) per-partial deviations in the curves, (iii) a chosen partial weighting for the envelope fit, (iv) a longer EA or several starts (closes C4 v8 to within 3–8 %, not D#4 v8), or (b)/(c) from the status page (audio as the middle-register reference; accept the envelope curves with the deviation noted).

### Final fit: per-partial deviations and fade-aware windows (G5–G7)

Code: `KeyboardFit.CurveProblem(...; ndev)` carries deviation curves for partials 1–`ndev` (`dev_index`, `curve_devs`); `KeyboardFit.Penalised` adds λ Σ δ² to any problem and opens its mask for δ; `TailFit.fade_start` measures where a sample's fade-out begins; T-037's `prepare(...; fade = true)` uses it. Tests: fade detection (fades of 2–4.5 s, none), the penalty's value and gradient, and recovery of known deviation curves (fundamental and 3rd partial slow, 2nd fast) to within 5 % per partial. The earlier provisional checkpoints are in `data/t038/v1/`.

Costs (4-vCPU VM): stage EA 114 s, EB 180 s; audio check 4–20 min per sample (an hour for 7).

**G1 check (G6)**: deviations of partials 1–8 free per sample in both domains, level-weighted slow T60 over n = 1–8:

| sample | slow at f0 (laws): audio / envelope (s) | level-weighted n = 1–8: audio / envelope (s) | ratio |
| --- | --- | --- | --- |
| C2 v8 | 28.5 / 28.1 | 29.1 / 27.3 | 0.94 |
| C4 v4 | 20.6 / 19.9 | 18.6 / 18.0 | 0.97 |
| C4 v8 | 21.8 / 20.2 | 20.6 / 19.9 | 0.97 |
| C4 v12 | 20.6 / 18.7 | 22.0 / 22.0 | 1.00 |
| C4 v16 | 17.6 / 17.7 | 18.5 / 19.2 | 1.04 |
| D#4 v8 | 19.6 / 20.0 | 16.7 / 18.3 | 1.09 |
| A4 v8 | 19.5 / 18.4 | 21.9 / 22.9 | 1.04 |

**All 7 within 10 %: the check passes.** With the deviations the law no longer has to compromise between partials, so the way each loss weighs them stops mattering. (C4 v4's window is now 9.7 s: its fade-out starts 4 s before the end.)

**The curves** (slow T60, s; T-006 and T-037 at f0 for comparison; T-038's law alone at f0 and its fundamental with the deviation; tail excess after 6 s, T-037 / T-038):

| key | T-006 | T-037 (6 s) | T-038 law at f0 | T-038 fundamental (n = 1) | tail excess (dB) |
| --- | --- | --- | --- | --- | --- |
| A0 | 46.1 | 20.6 | 36.0 | 40.1 | +4.0 / −0.0 |
| C1 | 36.1 | 22.5 | 34.7 | 46.7 | +3.0 / −0.0 |
| F#1 | 59.8 | 25.4 | 32.2 | 52.3 | +2.3 / +0.0 |
| C2 | 47.9 | 26.5 | 29.7 | 45.4 | +1.3 / −0.1 |
| A2 | 35.1 | 18.9 | 22.0 | 28.6 | +2.9 / +0.4 |
| C3 | 25.0 | 18.9 | 22.2 | 28.8 | +1.6 / −0.2 |
| F#3 | 34.6 | 18.4 | 22.0 | 28.0 | +2.5 / −0.3 |
| C4 | 26.9 | 17.4 | 20.8 | 25.9 | +4.9 / +0.5 |
| D#4 | 35.1 | 16.7 | 19.9 | 24.5 | +5.8 / +0.6 |
| A4 | 39.1 | 15.0 | 17.5 | 20.9 | +4.8 / +0.9 |
| C5 | 24.0 | 14.0 | 16.1 | 19.0 | +3.8 / +0.3 |
| F#5 | 18.2 | 11.8 | 13.1 | 14.8 | +6.8 / +1.9 |
| C6 | 12.9 | 9.3 | 10.0 | 10.8 | – |
| C7 | 5.0 | 4.6 | 4.7 | 4.6 | – |

The **fundamental** decays much more slowly than the law says: 40–52 s in the low bass, ~29 s at A2–F#3, 25 s at C4, closer to T-006's per-partial values than any law. In the bass, partials 3–5 come out 20–30 % below the law, partial 2 above it up to A1. Envelope RMS after 6 s is 1.5–4 dB (T-037 extrapolated: 4.4–8.5 dB), and before 6 s it does not get worse. **G3**: 3 % (A0–G#2), 3 % (A2–B3), 5 % (C4–F#5) and 17 % (G5–C8, 12 partials) of the partials stay more than 3 dB above the model after 6 s: three components are enough.

What the deviation curves do *not* take: the sharp step from one partial to the next around C4 (2nd partial fast, 3rd slow) is only partly kept (C4: n = 1–3 at 25.9 / 21.3 / 21.1 s; free per-sample fits: 26.5 / 16.5 / 28.5 s), because a quadratic over the key and the penalty smooth it. It no longer biases the laws (G1 passes), but the engine renders partials 2 and 3 alike there.

**Follow-ups:** T-007 uses `t038_curves.toml` (laws + deviations), not `t037_curves.toml`. Open, not scheduled: deviation curves with more freedom in the middle register (per-key or a smaller penalty) if listening tests (T-022) hear the 2nd/3rd partial difference.

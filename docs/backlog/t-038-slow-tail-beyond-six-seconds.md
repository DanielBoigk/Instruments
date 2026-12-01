---
title: "T-038 — The slow tail beyond 6 s: which slow decay the curves carry"
---
# T-038 — The slow tail beyond 6 s: which slow decay the curves carry

**Status:** open (page written, decisions G1–G4 await the maintainer's review) · **Area:** julia, piano · **Depends on:** T-037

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

## Decisions for the maintainer

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **G1** | How to fit the long tail | (a) T-037's stage B again (audio, STFT loss) with full windows, warm-started from T-037: windows 2–4× longer in the bass and middle, about 2.7× the cost, ~5–6 h for 250 steps on the VM (half with layers 8 and 16 only); (b) in the **envelope domain**: the decay-law curves fitted to the measured per-partial envelopes over the whole length (T-006's `partial_envelopes`), with T-037's amplitudes, phases and beat rates as the start and the model's envelope in closed form (as T-006's `DecayFit`, but with the shared curves): minutes for the whole keyboard; (c) (b) for the keyboard, (a) on three keys (C2, C4, A4, v8) as the check that both domains agree | **(c)**: the tail is a question about envelopes, and (b) sees all of it at almost no cost; the audio-domain check on three keys keeps it honest (phases and beating between components are seen there, not in envelopes). If (b) and (a) disagree by more than 10 % in slow T60 on the check keys, stop and report |
| **G2** | Weight of the tail against the attack | (a) every frame alike (in 20 s of A0, 70 % of the frames are after 6 s, and the attack that T-037 fits well would hardly count); (b) the spans 0–2 s, 2–6 s and 6 s–end count a third each | **(b)**: the tail gets its say without the attack being given up |
| **G3** | If three components per partial cannot follow the whole tail | (a) keep three; per register, the curves carry the slow rate that fits the tail (the attack's slow rate then comes out a little long); (b) add a **fourth, slower component** per partial (a third decay stage) where needed: up to 33 % more resonators in the engine for those partials ([[piano-14-computational-cost\|Piano 14]]); (c) decide from the diagnosis | **(c) with a rule agreed now**: keep three (a) unless, after the refit, more than a third of the partials of a register still leave the recording more than 3 dB above the model over the tail; in that case stop and bring the numbers before adding a component |
| **G4** | Floor and sympathetic ringing in the tail | (a) the measured floor, as T-037, and envelope errors only where a partial is 10 dB above it (instead of 6 dB) in the tail; lines that are not the note's are reported, not modelled; (b) model the undamped strings' sympathetic lines now | **(a)**: sympathetic resonance belongs to T-010 (pedals, sympathetic strings); here it only must not bias the slow rates, which a stricter floor margin and the diagnosis of step 1 take care of |

## Done when

Tests: the envelope-domain fit recovers known curves from synthetic envelopes with a beating slow pair, a noise floor and a non-decaying line; the time weighting is tested on a case where an unweighted fit would favour the tail. A results section here: the diagnosis (extrapolation vs recording after 6 s, T-006 cut at 6 s), the refitted curves against T-006's and T-037's per key, the audio-domain check on three keys, the G3 outcome, timings; `t038_curves.toml` with README; Piano 12 step 3 updated; follow-ups in the backlog.

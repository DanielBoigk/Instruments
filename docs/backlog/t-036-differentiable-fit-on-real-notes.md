---
title: "T-036 — The differentiable fit on real notes: Salamander C4 with beating mode pairs, onset and noise floor"
---
# T-036 — The differentiable fit on real notes: Salamander C4 with beating mode pairs, onset and noise floor

**Status:** open (page written, decisions D1–D5 await the maintainer's review) · **Area:** julia, piano · **Depends on:** T-006 (start values), T-013 (fit machinery), T-014 (data)

**Read for that:** the [[t-006-per-note-analysis-of-salamander|T-006 page]] (decay model, results), the [[t-013-spike-differentiable-fit-of-one-note|T-013 page]] (`NoteFit`: renderer, loss, parametrisation), [[piano-12-fitting-to-recordings|Piano 12]] step 3, [[piano-07-unisons-and-coupled-strings|Piano 07]] (mode pairs).

**Why:** T-013 fitted a synthetic note; T-006 fitted each partial's envelope on its own. Neither has run the **model itself** against a **recording**. This task does, on Salamander C4 first, and answers the first question of Piano 12: *how far does a modal model with mode pairs get on isolated notes?* T-007 (the reference piano) builds on its model.

## What

1. **Model** (`NoteFit` extended, recurrence in delta form, closed form as oracle): per partial the components of T-006's `DecayFit` (D1), with relative phases now fitted; $f_0$, $B$ and the decay laws as in T-013; the per-partial beat offsets $f_b$ and amplitudes free (D2).
2. **What a recording adds:** the **onset** (from `find_onset`, plus a fitted sub-sample delay); the **noise floor** (a per-bin floor measured in the target, added in power to the model's magnitude before the log, so the loss ignores what is below it); partials not tracked by T-006 are left out of the model.
3. **Start** from T-006: `notes.csv` ($f_0$, $B$), `keys.csv` (decay laws), `partials.csv` (amplitudes, $f_b$, phases per partial). Then the joint fit (STFT + frequency term, Adam, as T-013).
4. **Report:** recovered vs start values, loss curves, the remaining error per partial and over time (where the model fails: attack, beating, the floor, phantom partials), and a render to listen to (in the scratchpad or `data/`, not committed). Check the non-decaying slow components T-006 found (C4 has some): sympathetic ring, room, or fit artefact?
5. **Then** the other velocities and channels of C4 (D4), and a decision whether the keyboard-wide fit over curves (Piano 12 step 3) is a step of this task or a new one (D5).

## Decisions for the maintainer

| | Question | Options | Proposal |
| --- | --- | --- | --- |
| **D1** | Components per partial | (a) T-006's form: prompt + slow pair, the pair sharing one rate, three sinusoids; (b) two independent mode pairs (prompt pair, slow pair), four sinusoids each with own rate and offset; (c) three free sinusoids per partial (Piano 07: "two or three") | **(a)**: T-006 shows it fits 71 % of partials to a median 2.3 dB, it costs three resonators per partial in the engine, fewer than [[piano-14-computational-cost\|Piano 14]]'s strings × polarisations (up to six on triple-strung keys), and a partial that needs less sets $a_b = 0$. (b)/(c) only if the residual shows (a) failing |
| **D2** | What is shared across partials | (a) decay laws $\sigma(f)$ shared, beat offsets and amplitudes per partial; (b) everything per partial (T-006 again, jointly); (c) beat offsets as a law too | **(a)**: beat offsets are irregular across partials (C4v8: 0.09–3 Hz with no trend), so a law would not fit them; decay laws follow T-013 and Piano 12 |
| **D3** | Time window | (a) 1.5 s as T-013; (b) 6 s; (c) 1.5 s STFT loss + an envelope term per partial over the whole note | **(b)**: C4's beats have periods of 2–4 s and its slow T60 is 27 s, invisible in 1.5 s. Cost: three components and 4× the length make a step ~1.5 s, 400 steps ~10 min per fit on one thread |
| **D4** | Which samples | (a) C4 v8, channel 1 only; (b) C4 v8, both channels as two fits (decays should agree; amplitudes differ by mic); (c) all 16 velocities × 2 channels of C4 | **(b) first, then (c)**: the channel comparison is the cheapest check that the fit finds the string and not the mic; (c) tells T-035 how much of the spectrum moves with velocity |
| **D5** | Keyboard-wide fit over curves (Piano 12 step 3: parameters are curves, not per-note values) | (a) in this task, after C4; (b) a new task after T-036 | **(b)**: it needs the per-note fit to work first and costs ~30 notes × several velocities per step; split once C4 shows what the model is |

## Done when

Tests: the extended model recovers known parameters of a synthetic note with a beating slow pair, random phases, an onset delay and a noise floor (as T-013's tests); the gradients of recurrence and closed form agree. A results section here: C4 v8 fitted on both channels with start vs fitted values, loss curves, the error of the fit vs T-006's per-partial fits, the channel comparison, and where the model fails; Piano 12 step 3 updated with what the real note showed; the follow-up tasks (keyboard fit, model changes) in the backlog.

---
title: "Piano 07 — Unisons and coupled strings: beating and the two-stage decay"
---
# Piano 07 — Unisons and coupled strings: beating and the two-stage decay

> [!tip] Builds on
> [[piano-03-losses|03 Losses]], [[piano-06-bridge-and-soundboard|06 Bridge]]. Next: [[piano-08-nonlinear-string|08 The nonlinear string]].

## Most notes have more than one string

| Range (typical grand) | Strings per note |
| --- | --- |
| lowest ~10 notes | 1, heavily wound |
| rest of the bass | 2, wound |
| tenor to the top | 3, plain steel |

The strings of a note (a *unison*) are struck together by one hammer and tuned to the "same" pitch — in practice never exactly: tuners leave small differences, typically below a cent or a few cents, and even a perfectly tuned unison drifts.

## What two slightly different strings do

**Uncoupled**, two strings at $f$ and $f + \Delta f$ simply **beat**: their sum swells and fades $\Delta f$ times per second. With three strings the pattern is more irregular. That slow shimmer is part of the piano's liveliness; a model with identical strings sounds sterile.

**Coupled through the bridge** (Weinreich 1977) they do something more interesting. Look at two strings of one note moving vertically:

- **In phase** (symmetric mode): both push the bridge the same way; their forces add, the bridge moves a lot, energy flows out quickly. **Fast decay.**
- **Out of phase** (antisymmetric mode): their forces cancel at the bridge; little energy leaves. **Slow decay.**

The hammer strikes all strings almost identically, so at first nearly all energy is in the symmetric mode: a loud, quickly decaying sound, the **prompt sound**. Small differences (mistuning, hammer unevenness) leak energy into the antisymmetric mode, which lingers: the **aftersound**. Plotted in dB, a partial falls steeply for the first second or two and then much more slowly — the **two-stage decay** that every piano recording shows and that a single decay rate per partial ([[piano-03-losses|page 03]]) cannot produce. The amount of mistuning controls the balance: tuners voice a unison partly by how they set it.

## Two polarisations

A string can vibrate **vertically** (towards the soundboard) and **horizontally** (parallel to it). The bridge is much stiffer horizontally, so:

- vertical motion couples strongly → fast decay, loud;
- horizontal motion couples weakly → slow decay, quieter;
- the hammer hits mostly vertically, but bridge geometry and string end conditions transfer some energy to the horizontal polarisation.

The result is another source of two-stage decay and of slow beating, **even on single-string notes**.

## Modelling it

- **Full coupling**: for each note, $2\times$(number of strings) string models (two polarisations each) meeting at a shared bridge junction with the admittance $Y$ of [[piano-06-bridge-and-soundboard|page 06]]. Physically right, and the coupling also brings sympathetic resonance with other notes.
- **Per partial, as mode pairs** (cheap, fits data well): replace each partial by **two or three damped sinusoids** with slightly different frequencies and decay rates and fitted amplitudes. Beating and two-stage decay follow directly. Bank and others use this in real-time modal pianos.

**Plan:** mode pairs first, with parameters fitted from recordings ([[piano-12-fitting-to-recordings|page 12]]); full bridge coupling later together with sympathetic resonance.

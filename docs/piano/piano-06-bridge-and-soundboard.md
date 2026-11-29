---
title: "Piano 06 — Bridge and soundboard: what you actually hear"
---
# Piano 06 — Bridge and soundboard: what you actually hear

> [!tip] Builds on
> [[piano-01-the-ideal-string|01]]–[[piano-05-the-hammer|05]]. Next: [[piano-07-unisons-and-coupled-strings|07 Unisons]].

## A string alone is nearly silent

A 1 mm wire moving back and forth barely pushes air: the air just flows around it (an *acoustic short circuit*). Strung on a rigid steel beam, a piano would be almost inaudible. The sound comes from the **soundboard**: a spruce plate of roughly 2 m² (grand) and 8–10 mm thickness, stiffened by **ribs** across the grain and slightly arched (*crown*). The strings cross a hardwood **bridge** glued onto it; their down-bearing presses the bridge onto the board.

## How the string drives the board

At the bridge the string pulls with the force $F_b(t) = T\,\partial_x y$ (its vertical component). The bridge isn't rigid: it moves with velocity

$$ V_b(\omega) = Y(\omega)\,F_b(\omega), $$

where $Y(\omega)$ is the soundboard's **admittance** (mobility) at the bridge, measured in m/(N·s). It summarises the whole board as seen from that point:

- its **real part** (conductance) is where string energy leaves: it is the **bridge loss** of [[piano-03-losses|page 03]]. Partials that fall on a strong board resonance lose energy fast and decay quickly; partials between resonances ring longer. That makes measured decay rates bumpy across partials, which the smooth $b_1, b_2$ model can't show.
- its **imaginary part** slightly shifts the string's mode frequencies (the end isn't exactly fixed).

$Y$ is small (the board is much heavier than the string), so the coupling is weak — which is exactly what lets the string ring for seconds instead of milliseconds. Piano design is a compromise here: a more mobile board is louder but makes the sound decay faster.

## How the board radiates

The soundboard vibrates in **modes** of its own. Below a few hundred Hz there are few, well-separated modes, each a clear resonance; higher up they become dense and overlap, and the board behaves statistically. The sound pressure at a listener or microphone is, to a very good approximation, a **linear** function of the bridge force:

$$ p(t) = (h_\text{rad} * F_b)(t), $$

where $h_\text{rad}$ is the impulse response from "force on the bridge" to "pressure at the mic": board modes, ribs, case and lid included. It typically rings for a few hundred milliseconds and gives the piano much of its tonal colour (and a different colour at each microphone position — [[piano-11-radiation-and-room|page 11]]).

## Three ways to model it

| Method | What | Cost | Note |
| --- | --- | --- | --- |
| **Convolution** | convolve the summed bridge force with a measured or designed $h_\text{rad}$ | one long convolution for the whole instrument (strings sum at the bridge, so not per note) | needs a partitioned FFT convolution; low latency requires non-uniform partitions |
| **Modal soundboard** | a bank of a few hundred resonators fitted to $h_\text{rad}$ (low modes exact, high range statistical) | ∝ number of resonators | can also feed back into the strings (true coupling) |
| **Commuted synthesis** | because string, board and (linearised) hammer are all linear, swap their order: precompute *excitation ∗ soundboard response* as one signal per velocity and feed it **into the string** | almost free at run time | Smith & Van Duyne (1995); loses the nonlinear hammer and coupling effects |

**Plan:** start with convolution (simplest correct structure, the impulse response can come from [[piano-12-fitting-to-recordings|fitting]]); later a modal soundboard so that the bridge admittance also drives the string losses and the sympathetic coupling of [[piano-09-dampers-pedals-sympathetic|page 09]].

## The bridge couples everything

All strings sit on the same bridge. Whatever one string does moves the bridge, and the bridge drives all the other strings a little. That one fact causes the double decay and beating of unisons ([[piano-07-unisons-and-coupled-strings|07]]) and sympathetic resonance ([[piano-09-dampers-pedals-sympathetic|09]]).

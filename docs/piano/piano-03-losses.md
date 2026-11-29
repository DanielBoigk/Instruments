---
title: "Piano 03 — Losses: why high partials die first"
---
# Piano 03 — Losses: why high partials die first

> [!tip] Builds on
> [[piano-01-the-ideal-string|01]], [[piano-02-digital-waveguide|02]]. Next: [[piano-04-stiffness-and-inharmonicity|04 Stiffness]].

## Where the energy goes

A struck piano string loses energy through three channels:

1. **Air**: viscous drag on the wire. Small, roughly the same for all partials.
2. **The wire itself**: internal friction (visco-elastic and thermo-elastic losses) when the steel bends. Grows with frequency.
3. **The bridge**: the string pushes the bridge, the bridge moves the soundboard, and that energy is gone from the string — it becomes the sound we hear. This is usually the **largest** loss, and it depends on frequency in a complicated way because the soundboard has resonances ([[piano-06-bridge-and-soundboard|page 06]]).

## A damped wave equation

A widely used model (Chaigne & Askenfelt 1994; Bensa et al. 2003) adds two loss terms:

$$
\partial_t^2 y = c^2\,\partial_x^2 y \;-\; 2 b_1\,\partial_t y \;+\; 2 b_2\,\partial_t\,\partial_x^2 y .
$$

- $b_1$ (s⁻¹): frequency-independent damping, like air drag.
- $b_2$ (m²/s): damping that grows with the square of the wave number — the internal losses, and as a first approximation the bridge losses too.

Each mode $n$ then decays as $e^{-\sigma_n t}$ with

$$ \sigma_n \approx b_1 + b_2 \Big(\frac{n\pi}{L}\Big)^2 . $$

Musicians and recordists talk about the **T60**, the time to fall by 60 dB: $T_{60,n} = \ln(1000)/\sigma_n \approx 6.91/\sigma_n$. In a real piano the fundamental of a mid-range note rings for many seconds while its 20th partial is gone in a fraction of a second, and high notes as a whole decay much faster than low notes.

> [!warning] Two-stage decay is not in this model
> Measured piano partials do **not** decay as one straight line in dB: they drop fast first, then slowly (*prompt sound* and *aftersound*). That comes from coupled strings and the two polarisations — [[piano-07-unisons-and-coupled-strings|page 07]]. Here every partial still has one decay rate $\sigma_n$.

## In the waveguide: a loop filter

In the delay loop of length $N$ ([[piano-02-digital-waveguide|page 02]]) a wave meets the loss once per period $1/f_n$. To make partial $n$ decay at rate $\sigma_n$, the loop filter $H_\text{loss}$ needs the gain

$$ \big|H_\text{loss}(e^{j\omega_n/f_s})\big| = e^{-\sigma_n / f_n} $$

at each partial frequency. A **one-pole low-pass** $H(z) = g\,\dfrac{1 - a}{1 - a z^{-1}}$ matches two numbers (the overall decay and how fast it falls with frequency) and is what most waveguide pianos start with; higher-order filters fitted to measured $\sigma_n$ come with [[piano-12-fitting-to-recordings|fitting]]. Keep the filter's **phase delay** in mind: it shifts the pitch slightly, so the fractional delay must compensate.

## In a modal model: one number per partial

If each partial is its own oscillator ([[piano-13-real-time-implementation|page 13]]), losses are trivial: give oscillator $n$ the decay $\sigma_n$ directly. Any measured curve can be used, without filter design. That flexibility is one reason we lean towards modal synthesis.

---
title: "Piano 02 — Digital waveguide: the string as two delay lines"
---
# Piano 02 — Digital waveguide: the string as two delay lines

> [!tip] Builds on
> [[piano-01-the-ideal-string|01 The ideal string]]. Next: [[piano-03-losses|03 Losses]].

## Sampling d'Alembert's solution

The ideal string is two waves, $y_r(x-ct)$ and $y_l(x+ct)$, moving without change. Sample time with step $1/f_s$ and space with the distance a wave travels in one sample, $\Delta x = c/f_s$. Then moving a wave by one step in space is just **delaying it by one sample**: each wave becomes a **delay line**, and the simulation is *exact* at the sample points — no approximation of derivatives at all. That is the *digital waveguide* (J. O. Smith, 1992).

```text
      right-going  y_r  ──▶ z^-M ──▶─┐
  nut (−1)                            bridge (−1)
      left-going   y_l  ◀── z^-M ◀───┘
```

- Each line holds $M = L/\Delta x = L f_s / c$ samples.
- At a **fixed end** the displacement is zero, so the reflected wave is the incoming one **inverted**: multiply by $-1$.
- The loop length is $N = 2M$ samples and the wave returns to where it started every $N$ samples, so the pitch is $f_0 = f_s / N$ — the same $c/2L$ as on page 01.
- The **output** is the force on the bridge, which in waveguide terms is proportional to the difference of the waves arriving and leaving there.
- The **strike** adds the hammer's push into both lines at the position $x_0$, i.e. $M x_0/L$ samples from the end.

Cost: two memory reads and writes per sample, independent of how many partials the string has. That is why waveguides were the first real-time physical models.

## Karplus–Strong, the 1983 shortcut

Because the system is linear, the two lines and the two inversions can be folded into **one delay line of length $N$** with a filter in the loop. Karplus and Strong found (before the theory) that

$$ y[n] = x[n] + g\,\tfrac12\big(y[n-N] + y[n-N-1]\big) $$

sounds like a plucked string: $x$ is a short burst (the excitation), the averaging is a low-pass filter so high partials decay faster ([[piano-03-losses|losses]]), and $g<1$ sets the overall decay.

## Tuning: the fractional delay

$N = f_s/f_0$ is rarely an integer. Rounding it detunes the note; the error grows with pitch. At 44.1 kHz, C7 (2093 Hz) needs $N = 21.07$; using 21 gives 2100 Hz, about **6 cents sharp** — clearly audible. The loop needs a **fractional delay** $d$:

- **First-order allpass** $H(z) = \dfrac{a + z^{-1}}{1 + a z^{-1}}$ with $a = \dfrac{1-d}{1+d}$ for $0 < d < 1$ (approximately $d$ samples at low frequencies). Gain exactly 1, so it adds no damping; good for strings.
- **Lagrange interpolation** (FIR): simple and fast, but it low-passes, which adds unintended damping in high notes.

## What we have now

A tunable, exactly harmonic string with one decay knob. Next we make the losses frequency-dependent and physically meaningful. On [[piano-04-stiffness-and-inharmonicity|page 04]] the waveguide needs extra *dispersion* filters for the sharp partials of a stiff string, and on [[piano-13-real-time-implementation|page 13]] we weigh it against modal synthesis.

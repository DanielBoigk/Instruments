---
title: "Piano 13 — Real-time implementation: from equations to a CLAP plugin"
---
# Piano 13 — Real-time implementation: from equations to a CLAP plugin

> [!tip] Builds on
> all pages before. Cost and quality levels: [[piano-14-computational-cost|Piano 14]]. Code lives in `crates/dsp` ([[adr-0002-dsp-core-independent-of-the-plugin-framework|ADR-0002]]), the plugin on clack ([[adr-0001-clap-first-with-clack|ADR-0001]]), the GUI on egui ([[adr-0006-gui-with-egui|ADR-0006]]). Parameters come from the [[piano-model-file|piano model file]]; how it is tested: [[testing-and-evaluation|Testing and evaluation]].

## Three numerical methods for the strings

| Method | How | Strengths | Weaknesses |
| --- | --- | --- | --- |
| **Digital waveguide** ([[piano-02-digital-waveguide\|02]]) | delay lines + loop filters | cheapest per string; cost independent of partial count | inharmonicity needs dispersion filter cascades; per-partial decays need high-order filters; fitting data to filters is indirect |
| **Modal synthesis** | one damped oscillator per partial, coupled to hammer and bridge through mode shapes | fitted $f_n$, $\sigma_n$ plug in directly; exact inharmonicity; trivially parallel (SIMD); differentiable in Julia with the same structure | cost ∝ number of partials (bass notes have many) |
| **Finite differences** (Bilbao; Chabassier et al.) | discretise the PDEs in space and time | most physical: nonlinear string, full coupling | expensive; stability conditions; hard to fit |

**Choice: modal synthesis** for the strings, as in Bank, Zambon & Fontana (2010). It matches how we fit ([[piano-12-fitting-to-recordings|page 12]]): the Julia model and the Rust model are the same set of resonators, so golden vectors compare like with like.

## 88 key states, not a voice pool

A sample player allocates a *voice* per note-on and steals old ones. A piano has **88 fixed sets of strings**, and that difference is audible: striking a key whose strings still vibrate hits a *moving* string — the new excitation adds to (or partly cancels) the existing vibration, and with the coupled hammer the felt meets a string that is already moving. Repeated notes, trills and pedalled passages depend on it.

So the engine holds **one `KeyState` per key**, created at `activate` and never allocated again:

```text
KeyState
  strings[1..3]        per string: partials (complex states, coefficients) per polarisation
  hammer               position, velocity, in-contact flag (stage 2)
  damper               position 0..1 (key and pedals combined), current damping per partial
  active               false when every partial is below the cut-off → skipped entirely
```

"Voice management" becomes **activity tracking**: a key is computed only while it is audible; a key at rest costs nothing. The worst case is bounded (88 keys) and needs no stealing; the [[testing-and-evaluation|benchmark]] must show it fits the CPU budget in pedalled passages ([[problem-log|P-004]]).

The same key states serve **sympathetic resonance** ([[piano-09-dampers-pedals-sympathetic|page 09]]): when the pedal lifts the dampers, the bridge signal drives the low partials of *all* undamped keys — no separate resonator bank, and a key excited sympathetically and then struck continues from that state.

## Strings are represented separately

A note has one, two or three strings, each with two polarisations ([[piano-07-unisons-and-coupled-strings|page 07]]). Stage 1 could fold them into "mode pairs" per partial, but that loses what later stages need: **una corda** strikes only some strings; bridge coupling acts per string; unison detune is a per-string tuning. So the data and the engine keep the axis **key × string × polarisation × partial** from the start ([[piano-model-file|model file]]); stage 1 simply fills it from the fitted mode pairs.

## One partial as a resonator — and its precision

A damped mode with frequency $f_n$ and decay $\sigma_n$ is computed as a **complex one-pole** (equivalently the *coupled form*): the state is a complex number $z_n$ rotated and shrunk each sample,

$$
z_n[k] = p_n\, z_n[k-1] + g_n\,F[k],\qquad p_n = e^{(-\sigma_n + i\,2\pi f_n)/f_s},
$$

and the mode's displacement is $\operatorname{Re} z_n$. That is 4 multiplies and 4 adds per sample in real arithmetic, and it maps well onto SIMD (real and imaginary parts as separate arrays).

**Why not the textbook two-pole** $y[k] = 2r\cos\theta\,y[k-1] - r^2 y[k-2] + x[k]$? Its frequency hides in $\cos\theta$, which for low notes is extremely close to 1. For A0 (27.5 Hz) at 48 kHz, $\theta \approx 0.0036$, and $2r\cos\theta \approx 1.99998$; in `f32` the nearest representable values near 2 are about $1.2\cdot10^{-7}$ apart, which moves $\theta$ by about $3\cdot10^{-5}$ — **roughly 0.25 Hz, i.e. ~16 cents** at 27.5 Hz. The complex one-pole stores $r\sin\theta \approx 0.0036$ with full relative precision, so the frequency stays exact; the decay ($|p_n| \approx 0.99999$ for a 20 s T60) is accurate to well under 1 % in `f32`.

**Rule:** complex one-pole in `f32`; a unit test checks a 27.5 Hz partial with a 20 s T60 for frequency (≤ 0.1 cent) and decay (≤ 1 %) after 20 s at 44.1, 48 and 96 kHz. If `f32` fails it somewhere (round-off growing in very long notes), the lowest octave switches to `f64` — the [[problem-log|P-004]] benchmark measures the cost.

**Sample-rate independence:** $p_n$ and $g_n$ are computed from the physical $f_n$, $\sigma_n$ at `activate` for the host's sample rate — the same principle as the continuous-time SSMs in the [[model-pipeline|Model pipeline]].

## Cost estimate

- Partials per string: everything below ~10 kHz and above the noise floor — a few in the top octave, up to a few hundred in the lowest bass.
- Typical load in pedalled music: tens of active keys, not 88; dead partials are culled as they fall 90+ dB below their peak.
- Order of magnitude without any savings: 50 active keys × 2 strings × 100 partials × 2 polarisations ≈ 20,000 complex one-poles × 48,000 samples × 8 flops ≈ **8 GFLOP/s** — an upper bound. With culling, merged high partials and a frequency cap the estimate for the *High* quality level is ~1 GFLOP/s average, ~2.4 GFLOP/s peak: see [[piano-14-computational-cost|Piano 14]] for the cost breakdown and the quality levels. Within reach of one modern core only with SIMD (8–16 `f32` lanes) and careful memory layout; this is the project's main performance risk ([[problem-log|P-004]]), measured by a spike before the engine is written. The standalone instrument on a **Raspberry Pi 5** ([[standalone-and-remote-control|Standalone and remote]]) has much less: it needs **quality levels** (a cap on partials per string, fewer sympathetic strings) and multithreading across keys.

## SIMD on stable Rust

`std::simd` is still nightly-only, and the toolchain is pinned to stable ([[toolchain|Toolchain]]). Options, decided by the benchmark spike:

| Option | For | Against |
| --- | --- | --- |
| auto-vectorisation of plain loops over SoA slices | no dependency; often enough for simple recurrences across partials | fragile: a small change can silently de-vectorise; verify in the benchmark |
| `wide` | simple portable `f32x8` types | fixed width; no runtime dispatch |
| `pulp` | runtime dispatch to AVX2/AVX-512/NEON from one source | more abstraction |

Layout regardless of option: **structure of arrays**, partials of a string contiguous, real/imag/coefficients in separate aligned arrays, active partials compacted so loops run over dense ranges.

## Changing parameters while playing

Some controls are cheap to apply per sample; others change thousands of coefficients.

| Class | Examples | How |
| --- | --- | --- |
| **smoothed, per sample** | output gain, mic blend, noise levels, sympathetic amount, pedal and damper positions | parameter smoothing on the audio thread |
| **cheap per key, at the next strike** | hammer hardness, strike position, velocity curve | read at note-on |
| **recompute** | tuning (A4, stretch, unison detune), inharmonicity scale, decay scale, model switch | compute a new coefficient set on a background thread, hand it to the audio thread through a lock-free single-slot exchange; the audio thread swaps pointers between blocks and **never frees** — the old set goes back to the background thread for deallocation |

Recomputing the full set (88 keys × ≤ 3 strings × 2 polarisations × up to a few hundred partials) is milliseconds of work, fast enough for interactive tuning without blocking the audio thread.

## Soundboard convolution without latency

The radiation responses ([[piano-06-bridge-and-soundboard|page 06]], two virtual mics) are a few hundred ms long. Plain FFT convolution adds one block of latency. **Non-uniformly partitioned convolution** (a short direct-form head, growing FFT partitions after it; Gardner 1995) gives zero added latency at modest CPU; it has to be written or adopted. Fallback: uniform partitions with the latency reported to the host through CLAP's latency extension.

## Velocity and tuning

- **Velocity mapping:** MIDI velocity (or the high-resolution CLAP note velocity) → hammer speed in m/s by a curve $v_H = v_\text{min}\,(v_\text{max}/v_\text{min})^{\text{vel}}$ with user-adjustable range and shape. For validation on MAESTRO the curve is calibrated against the Disklavier's velocity-to-loudness behaviour ([[piano-12-fitting-to-recordings|page 12]]).
- **Tuning:** the default is a **stretched equal temperament computed from the model's own $B$ values** (octaves matched on the 2nd partial of the lower note, [[piano-04-stiffness-and-inharmonicity|page 04]]), so octaves don't beat. Options: A4 reference, stretch amount, historical temperaments, and optionally MTS-ESP for microtuning. A tuning change is a *recompute* (table above).

## Threads

The engine is single-threaded at first. If the benchmark shows that dense pedalled passages don't fit one core, keys can be processed in parallel through **CLAP's thread-pool extension** (the host runs our jobs on its audio worker threads); key states are independent within a block except for the bridge sum, which is reduced afterwards.

## Structure in `crates/dsp`

```text
piano/
  model.rs        PianoModel: tables loaded and validated from the model file
  coeffs.rs       CoeffSet: per-sample-rate coefficients; built off the audio thread
  key.rs          KeyState: strings (SoA partials), hammer, damper, activity
  resonator.rs    complex one-pole banks (SIMD), precision tests
  hammer.rs       precomputed pulses (stage 1) → coupled nonlinear hammer (stage 2)
  bridge.rs       sum of string forces; phantom partials (stage 2)
  soundboard.rs   non-uniform partitioned convolution (stage 1) → modal soundboard (stage 3)
  noises.rs       key, hammer, damper, pedal excitations
  tuning.rs       stretch from B, temperaments
  engine.rs       events at sample offsets, pedals, activity tracking, block processing
```

Real-time rules from [[plugin-formats|Plugin formats]] apply: everything preallocated at `activate`, nothing allocated, freed or locked in `process`.

## Stages

1. **Stage 1 — "it sounds like a piano":** 88 key states with separate strings filled from fitted mode pairs; precomputed velocity-dependent hammer pulses; dampers; zero-latency convolution soundboard; stereo virtual mics; stretched tuning.
2. **Stage 2 — "it plays like a piano":** coupled nonlinear hammer; sympathetic resonance and pedals through the key states; noises; phantom partials in the bass.
3. **Stage 3 — refinements:** modal soundboard with feedback into the strings; una corda; half-pedalling; duplex; multithreading if needed.

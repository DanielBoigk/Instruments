---
title: "Piano 13 — Real-time implementation: from equations to a CLAP plugin"
---
# Piano 13 — Real-time implementation: from equations to a CLAP plugin

> [!tip] Builds on
> all pages before. Code lives in `crates/dsp` ([[adr-0002-dsp-core-independent-of-the-plugin-framework|ADR-0002]]), the plugin on clack ([[adr-0001-clap-first-with-clack|ADR-0001]]), the GUI on egui ([[adr-0006-gui-with-egui|ADR-0006]]).

## Three numerical methods for the strings

| Method | How | Strengths | Weaknesses |
| --- | --- | --- | --- |
| **Digital waveguide** ([[piano-02-digital-waveguide\|02]]) | delay lines + loop filters | cheapest per string; cost independent of partial count | inharmonicity needs dispersion filter cascades; per-partial decays need high-order filters; fitting data to filters is indirect |
| **Modal synthesis** | one damped oscillator (2-pole resonator) per partial, coupled to hammer and bridge through mode shapes | fitted $f_n$, $\sigma_n$, mode pairs plug in directly; exact inharmonicity; trivially parallel (SIMD); differentiable in Julia with the same structure | cost ∝ number of partials (bass notes have many) |
| **Finite differences** (Bilbao; Chabassier et al.) | discretise the PDEs in space and time | most physical: nonlinear string, full coupling | expensive; stability conditions; hard to fit |

**Choice: modal synthesis** for the strings, as in Bank, Zambon & Fontana (2010). It matches how we fit ([[piano-12-fitting-to-recordings|page 12]]): the Julia model and the Rust model are the same sum of resonators, so golden vectors compare like with like.

## One partial as a resonator

A damped mode $q_n$ with frequency $f_n$ and decay $\sigma_n$, driven by the force $F$ projected onto its mode shape, is per sample

$$ q_n[k] = 2 r_n \cos\theta_n\, q_n[k-1] - r_n^2\, q_n[k-2] + g_n\, F[k], \qquad r_n = e^{-\sigma_n/f_s},\ \theta_n = 2\pi f_n / f_s , $$

two multiply-adds per sample. Mode pairs ([[piano-07-unisons-and-coupled-strings|07]]) are simply two resonators per partial. The bridge force is the weighted sum of all $q_n$.

**Sample-rate independence:** $r_n$ and $\theta_n$ are computed from the physical $f_n$, $\sigma_n$ at `activate` for the host's sample rate — the same principle as the continuous-time SSMs in the [[model-pipeline|Model pipeline]].

## Cost estimate

- Partials per note: everything below ~10 kHz (and above the noise floor): a few in the top octave, up to a few hundred in the lowest bass; one to three strings, sometimes as mode pairs.
- With **voice management** (a note stops computing partials once they are 90+ dB down; released notes are short-lived) the typical load is tens of sounding notes, not 88.
- Rough order: 50 sounding notes × 100 resonators × 2 ≈ 10,000 resonators × 48,000 samples × ~4 flops ≈ 2 GFLOP/s. That is within one modern core using SIMD (8–16 `f32` lanes), but not with margin to waste: layout as **structure of arrays**, partials of a note contiguous, resonators updated in SIMD blocks, dead partials culled.
- Soundboard convolution and sympathetic resonator bank on top; the hammer only during contact.

## Structure in `crates/dsp`

```text
piano/
  model.rs        PianoModel: per-key curves loaded from the model file (ADR-0003)
  voice.rs        Voice: key, velocity, active partials (SoA), hammer state, damper state
  hammer.rs       precomputed pulses (stage 1) → coupled nonlinear hammer (stage 2)
  bridge.rs       sum of string forces, longitudinal/phantom partials (stage 2)
  soundboard.rs   partitioned convolution (stage 1) → modal soundboard (stage 2)
  sympathetic.rs  resonator bank for undamped strings
  noises.rs       key, hammer, damper, pedal excitations
  engine.rs       note on/off, pedals, voice allocation, block processing
```

Real-time rules from [[plugin-formats|Plugin formats]] apply: everything preallocated at `activate`, nothing allocated or locked in `process`, events applied at their sample offset within the block.

## Stages

1. **Stage 1 — "it sounds like a piano":** modal strings with fitted $f_n$, $B$, mode-pair decays; precomputed velocity-dependent hammer pulses; dampers; convolution soundboard; stereo virtual mics.
2. **Stage 2 — "it plays like a piano":** coupled nonlinear hammer; sympathetic resonance and pedals; noises; phantom partials in the bass.
3. **Stage 3 — refinements:** modal soundboard with feedback into the strings; una corda; half-pedalling; duplex.

---
title: "Piano 00 — How a piano makes sound, and the order in which we model it"
---
# Piano 00 — How a piano makes sound, and the order in which we model it

> [!important] What this series is for
> The first instrument is a **piano made purely by physical modelling**: no samples, only equations whose parameters are measured or fitted. Each page explains one mechanism — the physics, what it does to the sound, and how to compute it — starting with the simplest model that makes a tone and adding one effect at a time. The pages build on each other; read them in order.

## The chain from finger to ear

```text
key ──▶ action ──▶ hammer ──▶ string(s) ──▶ bridge ──▶ soundboard ──▶ air ──▶ room ──▶ ear / mic
         levers     felt,     1–3 per note,   couples    radiates                reverb
         escapement nonlinear  stiff, lossy    strings    nearly all the sound
                       ▲                         │
            dampers ───┘ (stop the string        └──▶ other strings (sympathetic resonance, pedal)
                          when the key is released)
```

1. The **key** lifts the **action**, a lever system that throws the **hammer** freely at the string (the escapement lets it fly the last few millimetres; the pianist controls only the hammer's speed).
2. The felt **hammer** hits **one, two or three strings** (a *unison*) and bounces off after a few milliseconds. How hard it hits sets not only the loudness but the brightness.
3. The **strings** vibrate. They are stiff steel, so their overtones are slightly sharp; they lose energy to air, to their own material, and above all to the **bridge**.
4. The **bridge** passes the strings' force into the **soundboard**, a large thin spruce plate. The strings themselves are far too thin to push air; **almost everything you hear is radiated by the soundboard**.
5. The **dampers** rest on the strings while the key is up and stop them when it is released; the **pedals** lift or shift them.
6. The **room** (and the microphone, in a recording) shapes what reaches the ear.

## The series

| Page | Adds | Why it matters |
| --- | --- | --- |
| [[piano-01-the-ideal-string\|01 The ideal string]] | wave equation, harmonics, strike position | where pitch and the basic spectrum come from |
| [[piano-02-digital-waveguide\|02 Digital waveguide]] | computing the string with two delay lines | the cheapest exact simulation of 01 |
| [[piano-03-losses\|03 Losses]] | frequency-dependent damping | why high partials die first |
| [[piano-04-stiffness-and-inharmonicity\|04 Stiffness]] | inharmonicity, stretched tuning | the "piano-ness" of the tone |
| [[piano-05-the-hammer\|05 The hammer]] | nonlinear felt, contact time | why loud notes are brighter |
| [[piano-06-bridge-and-soundboard\|06 Bridge and soundboard]] | coupling, radiation, body resonance | what you actually hear |
| [[piano-07-unisons-and-coupled-strings\|07 Unisons and coupled strings]] | 2–3 strings per note, polarisations | beating and the two-stage decay |
| [[piano-08-nonlinear-string\|08 The nonlinear string]] | tension modulation, longitudinal waves | phantom partials, the bass "growl" |
| [[piano-09-dampers-pedals-sympathetic\|09 Dampers, pedals, sympathetic resonance]] | note-off, sustain, una corda | the piano as one resonating body |
| [[piano-10-mechanical-noises\|10 Mechanical noises]] | key, action, hammer knock | realism of the attack and release |
| [[piano-11-radiation-and-room\|11 Radiation and room]] | directivity, microphones, reverb | what belongs to the instrument and what doesn't |
| [[piano-12-fitting-to-recordings\|12 Fitting to recordings]] | datasets, analysis, differentiable fitting | turning recordings into parameters |
| [[piano-13-real-time-implementation\|13 Real-time implementation]] | choice of numerical method, CPU budget | from equations to a CLAP plugin |
| [[piano-14-computational-cost\|14 Computational cost]] | where the effort lies, savings, quality levels | high quality on a desktop, a usable piano on a Raspberry Pi |

## Units and symbols used throughout

| Symbol | Meaning | Typical value (middle C, C4) |
| --- | --- | --- |
| $L$ | speaking length of the string | ≈ 0.62 m |
| $T$ | tension | ≈ 650 N |
| $d$ | wire diameter | ≈ 1.0 mm |
| $\mu$ | mass per length, $\rho \pi d^2/4$ for steel ($\rho \approx 7850\,\mathrm{kg/m^3}$) | ≈ 6.2 g/m |
| $c$ | transverse wave speed $\sqrt{T/\mu}$ | ≈ 325 m/s |
| $f_0$ | fundamental | 261.6 Hz |
| $E$ | Young's modulus of steel | ≈ 2·10¹¹ Pa |
| $f_s$ | sample rate | 48 kHz |

The C4 values are a consistent textbook-style set (they satisfy $f_0 = c/2L$), not the measurements of one particular piano; [[piano-12-fitting-to-recordings|page 12]] replaces them with fitted ones.

## Literature

- N. H. Fletcher, T. D. Rossing, *The Physics of Musical Instruments*, ch. 2, 12 (strings and piano).
- J. O. Smith, *Physical Audio Signal Processing* (online, CCRMA) — waveguides, commuted synthesis.
- A. Chaigne, A. Askenfelt, "Numerical simulations of piano strings", JASA 95 (1994).
- J. Chabassier, A. Chaigne, P. Joly, "Modeling and simulation of a grand piano", JASA 134 (2013).
- B. Bank, S. Zambon, F. Fontana, "A modal-based real-time piano synthesizer", IEEE TASLP 18 (2010).
- S. Bilbao, *Numerical Sound Synthesis* (2009) — finite-difference schemes, stability.
- H. A. Conklin, "Design and tone in the mechanoacoustic piano", JASA 99–100 (1996), and "Generation of partials due to nonlinear mixing in a stringed instrument", JASA 105 (1999).
- G. Weinreich, "Coupled piano strings", JASA 62 (1977).

---
title: "Piano 05 — The hammer: why loud notes are brighter"
---
# Piano 05 — The hammer: why loud notes are brighter

> [!tip] Builds on
> [[piano-01-the-ideal-string|01]]–[[piano-04-stiffness-and-inharmonicity|04]]. Next: [[piano-06-bridge-and-soundboard|06 Bridge and soundboard]].

## What the pianist controls

The action throws the hammer and lets go (escapement) a few millimetres before the string. From then on the hammer flies freely: **the pianist controls one number per note, the hammer velocity $v_H$** at impact (roughly 0.5–6 m/s from *pp* to *ff*). MIDI velocity is a mapping of that number. Everything else — loudness *and* timbre — follows from the physics of the impact.

## The felt is a nonlinear spring

A hammer is a wooden core covered with layers of compressed wool felt, mass $m_H$ from about 11 g in the bass to about 5 g in the treble. Felt gets **stiffer the more it is compressed**. The standard model (Hall; Chaigne & Askenfelt) is a power law:

$$
F(t) = K\,\big[\eta(t) - y(x_0,t)\big]_+^{\,p},\qquad
m_H\,\ddot\eta = -F ,
$$

where $\eta$ is the hammer position, $y(x_0,t)$ the string at the strike point, $[u]_+ = \max(u,0)$ (no force once they separate), $K$ the felt stiffness, and the exponent $p$ typically between 2 and 3.5. The force $F$ is applied to the string around $x_0$ (spread over the hammer's width, about a centimetre).

**Hysteresis.** Real felt pushes back less on the way out than on the way in. Stulov's model adds a relaxation term, $F = K\big(u^p + \alpha\,\tfrac{d}{dt}u^p\big)$; it makes the pulse asymmetric and slightly changes the spectrum. Start without it.

## Why velocity changes timbre

- The hammer stays on the string for about **1–4 ms** (longest in the bass). A force pulse of duration $\tau$ has little energy above roughly $1/\tau$: the hammer acts as a **low-pass filter** on the ideal impulse of [[piano-01-the-ideal-string|page 01]].
- Because the felt stiffens with compression ($p > 1$), a **faster** hammer compresses it more, the contact gets **shorter and sharper**, and the cutoff moves **up**. A *ff* note is therefore not a louder *pp* note but a **brighter** one: its spectral centroid rises with velocity. A model where velocity only scales amplitude sounds wrong immediately.
- In the treble the wave reflected from the near end returns to the hammer **while it is still in contact** and can push it off early or cause a second contact; this shapes treble attacks. A coupled simulation gets this for free; a precomputed excitation doesn't.

## Two ways to compute it

1. **Coupled simulation** (accurate). At each sample, solve the hammer ODE together with the string at $x_0$. Because the force depends nonlinearly on the string displacement, which depends on the force, the coupling is *implicit*: either solve the small nonlinear equation per sample (Newton, 1–3 iterations) or accept a one-sample delay with care for stability. Only active during contact (a few hundred samples per note), so the cost is small. In a **modal** string the displacement at $x_0$ is $\sum_n \sin(n\pi x_0/L)\,q_n$, the sum over mode amplitudes — this is how Bank, Zambon & Fontana (2010) couple a nonlinear hammer to a modal piano in real time.
2. **Precomputed excitation** (cheap, first step). Simulate or measure the force pulse for a range of velocities offline, store them, and feed the string the pulse for the played velocity (interpolating between stored ones). Linear afterwards, so it also allows *commuted synthesis* ([[piano-06-bridge-and-soundboard|page 06]]). Loses the treble re-contact effects.

**Order in this project:** the precomputed pulse first, to hear the other mechanisms; then the coupled hammer.

## Parameters to fit

Per key (smooth across the keyboard): $m_H$, $K$, $p$, strike position $x_0/L$, and optionally the hysteresis $\alpha$. They are fitted from how the spectrum changes with velocity on recordings of single notes at several velocities ([[piano-12-fitting-to-recordings|page 12]]).

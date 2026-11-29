---
title: "Piano 01 — The ideal string: where pitch and harmonics come from"
---
# Piano 01 — The ideal string: where pitch and harmonics come from

> [!tip] Simplest model
> A perfectly flexible string, no losses, fixed at both ends, struck at one point. Wrong in many details, but it already explains pitch, the harmonic series and why the strike point matters. Next: [[piano-02-digital-waveguide|02 Digital waveguide]].

## The wave equation

Take a small piece of string of length $dx$. Its mass is $\mu\,dx$. If the string is curved, the tension $T$ pulls the two ends of the piece in slightly different directions; the net vertical force is $T\,\partial_x^2 y\,dx$. Newton's law gives the **wave equation** for the displacement $y(x,t)$:

$$
\mu\,\partial_t^2 y = T\,\partial_x^2 y
\qquad\Longleftrightarrow\qquad
\partial_t^2 y = c^2\,\partial_x^2 y,\quad c = \sqrt{T/\mu}.
$$

Any shape travels along the string at speed $c$ without changing. d'Alembert's solution says the motion is always the sum of a right-going and a left-going wave:

$$ y(x,t) = y_r(x - ct) + y_l(x + ct). $$

## Fixed ends give modes

The string is held at the **agraffe** or capo bar ($x=0$) and at the **bridge** ($x=L$): $y=0$ there (for now; the bridge actually moves — [[piano-06-bridge-and-soundboard|page 06]]). Only standing waves that fit these boundaries survive. They are the **modes**:

$$
y(x,t) = \sum_{n=1}^{\infty} \sin\!\Big(\frac{n\pi x}{L}\Big)\big(a_n \cos \omega_n t + b_n \sin \omega_n t\big),
\qquad \omega_n = 2\pi f_n,\quad f_n = n\,\frac{c}{2L} = n f_0 .
$$

- The **pitch** is $f_0 = c/2L = \frac{1}{2L}\sqrt{T/\mu}$: longer, heavier or slacker strings sound lower. A piano can't make bass strings long enough for this formula alone (A0 at 27.5 Hz with the C4 wire would need ~6 m), so bass strings are **wound** with copper to add mass ($\mu$) without adding stiffness.
- The overtones are **exact integer multiples** — the *harmonic series*. A real piano string is stiff and its overtones are sharp; that comes on [[piano-04-stiffness-and-inharmonicity|page 04]].

## Striking the string

A piano hammer gives the string a short push at the **strike point** $x_0$, roughly at $L/8$ (between about $L/7$ and $L/9$ across the keyboard). Idealise it as an impulse of momentum $I$ at $x_0$: the string starts flat with a velocity concentrated at $x_0$. Projecting that onto the modes gives

$$
a_n = 0,\qquad b_n = \frac{2I}{\mu L\,\omega_n}\,\sin\!\Big(\frac{n\pi x_0}{L}\Big).
$$

Two consequences:

1. **The strike point carves notches.** Mode $n$ is not excited if $x_0$ sits on one of its nodes, i.e. if $n x_0/L$ is an integer. Striking at $L/8$ removes partials 8, 16, 24, … and weakens their neighbours — a comb-filter pattern in the spectrum. Striking near a node of the 7th–9th partials suppresses partials that would otherwise sound harsh; that is one reason piano makers chose this position.
2. **What we hear is the force on the bridge,** not the displacement. That force is $F_b = -T\,\partial_x y\,|_{x=L}$, and the slope brings a factor $n\pi/L$ that cancels the $1/\omega_n$: for an ideal impulse, every mode pushes the bridge with equal strength apart from the $\sin(n\pi x_0/L)$ notches. The real spectrum falls off at high frequencies only because the hammer is **not** an impulse — it stays on the string for 1–4 ms and is soft ([[piano-05-the-hammer|page 05]]).

## What this model gets right and wrong

| Right | Wrong (and which page fixes it) |
| --- | --- |
| pitch from $L$, $T$, $\mu$ | the tone never decays → [[piano-03-losses\|03]] |
| harmonic series, strike-point notches | partials are slightly sharp in a real piano → [[piano-04-stiffness-and-inharmonicity\|04]] |
| | spectrum is too bright and doesn't depend on loudness → [[piano-05-the-hammer\|05]] |
| | a string alone is almost inaudible → [[piano-06-bridge-and-soundboard\|06]] |

## Computing it

Two equivalent ways, both used later:

- **Travelling waves**: simulate $y_r$ and $y_l$ directly with delay lines → [[piano-02-digital-waveguide|digital waveguide]].
- **Modes**: simulate each $\sin$ term as an oscillator with its own frequency (and later its own decay) → modal synthesis, compared on [[piano-13-real-time-implementation|page 13]].

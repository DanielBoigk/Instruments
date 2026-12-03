---
title: "T-051 — Experiment: Salamander's v1 and v2 as excitation layers of their own, compared with T-035's tilt law"
---
# T-051 — Experiment: Salamander's v1 and v2 as excitation layers of their own, compared with T-035's tilt law

**Status:** open · **Area:** julia, piano · **Depends on:** T-035

**Read for that:** [[t-035-velocity-timbre|T-035]] (D1, *Outcome*), [[t-050-shaped-velocity-response|T-050]] (D1 c), [[t-037-keyboard-wide-differentiable-fit|T-037]] and [[t-038-slow-tail-beyond-six-seconds|T-038]] (the refits this needs, their run times), [[t-007-modal-reference-piano|T-007]] H3.

**Why:** T-035 (D1 a) models the soft range below the model's first layer (MIDI 40) with two numbers: a level slope (T-050) and a spectral tilt per velocity step. The more faithful alternative, decided to be run later as an experiment (maintainer, 2026-12-04): fit Salamander's layers v1 (MIDI 13.5) and v2 (30.5) like the four layers the model has, and see how much the tilt law misses.

**What:** refit the excitation of v1 and v2 on the sampled keys (T-037/T-038's pipeline with the rates held at the existing fit; hours, run detached); build an experimental model with six layers (not committed as the shipped model unless the experiment says so); compare per partial and per key against the tilt-law model at v1 and v2 (onset levels per partial, T-035's tilt, T-050's band level) and in the audio (renders next to the recordings); report the model size and engine cost (+25–50 % excitation table, one more layer lookup).

**Done when:** the comparison table (per key: per-partial RMS error of both models at v1 and v2, the tilt and band-level errors) and a listening note are on this page, with a recommendation whether the six-layer model replaces the tilt law (then a follow-up task to ship it) or not.

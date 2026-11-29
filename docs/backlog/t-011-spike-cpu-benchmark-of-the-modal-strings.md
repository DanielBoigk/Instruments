---
title: "T-011 — Spike: can the modal strings run in real time, and with which precision and SIMD?"
---
# T-011 — Spike: can the modal strings run in real time, and with which precision and SIMD?

**Status:** open · **Area:** rust, piano · **Depends on:** T-003

**Read for that:** [[piano-13-real-time-implementation|Piano 13]] (key states, complex one-pole, cost estimate, SIMD options), [[problem-log|P-004]].

**What:** A throwaway benchmark in `spikes/modal-bench/` (workspace member, not shipped) — no fitted data needed, use synthetic partial tables (inharmonic $f_n$ from $B$ curves, plausible decays):

1. **Precision**: the 27.5 Hz / 20 s T60 test in `f32` and `f64`, complex one-pole vs textbook two-pole, at 44.1/48/96 kHz: frequency error (cents) and decay error after 20 s.
2. **Throughput** with criterion: banks of N complex one-poles (N = 1k … 40k) in SoA layout, for (a) plain loops relying on auto-vectorisation, (b) `wide`, (c) `pulp`; `f32`, and `f64` for the lowest octave only.
3. **Scenario**: 88 key states with realistic partial counts, 50 active keys with 2 strings × 2 polarisations, 48 kHz, block 64: real-time factor on one core.

**Done when:** a results table on this page (CPU model, numbers, chosen option); [[piano-13-real-time-implementation|Piano 13]] and P-004 updated with the decision (precision rule, SIMD option, whether T-024 multithreading is needed). The spike code may then be deleted or kept as a benchmark.

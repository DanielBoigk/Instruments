---
title: "T-013 — Spike: fit one piano note end-to-end with a differentiable model in Julia"
---
# T-013 — Spike: fit one piano note end-to-end with a differentiable model in Julia

**Status:** open · **Area:** julia, piano · **Depends on:** T-004 (T-014 for real data; a synthetic target works first)

**Read for that:** [[piano-12-fitting-to-recordings|Piano 12]] (steps 1 and 3), [[piano-13-real-time-implementation|Piano 13]] (the resonator the model must match), [[problem-log|P-006]].

**What:**

1. Choose and pin the Julia stack in `training/`: DSP.jl, FFTW.jl, Optimisers.jl, Enzyme.jl (and Zygote.jl only if Enzyme fails).
2. A modal note model: partials with $f_n = n f_0\sqrt{1+Bn^2}$, two-slope decays, amplitudes; render one note.
3. Loss: multi-resolution STFT log-magnitude on the first 1–2 s, plus partial-frequency error.
4. Fit a **synthetic** target first (known parameters must be recovered), then one Salamander note (C4, mid velocity) if T-014's data is there.
5. Compare gradients through the per-sample recurrence (Enzyme) with the closed-form sum of damped sinusoids: speed, memory, stability.

**Done when:** a results page section here (recovered vs true parameters, loss curves, timings); the chosen approach written into [[piano-12-fitting-to-recordings|Piano 12]] step 3 and P-006 closed or rescoped.

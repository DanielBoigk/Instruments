---
title: "Problem log — open questions and their next steps"
---
# Problem log — open questions and their next steps

One row per problem; the next free number is **P-007**. A problem gets a page (`problems/p-nnn-<slug>.md`, template: [[p-nnn|P template]]) once it needs more than a row.

| P | Problem | Next step |
| --- | --- | --- |
| P-001 | Sample-rate independence of the non-linear parts of a model (continuous SSM layers rediscretise; MLPs between them don't) | Decide per architecture: rate-aware layers, internal fixed-rate resampling, or multi-rate training |
| P-002 | Which SSM variant (S4D, S5, Mamba-style selective) fits the CPU budget per voice | After Spec 001: benchmark state sizes in Rust |
| P-003 | Where large model files and training samples live (Git LFS, release assets, external storage) | Recordings: downloaded, never committed ([[adr-0007-licences-of-data-and-fitted-parameters\|ADR-0007]]); model files: a few MB ([[piano-model-file\|Piano model file]]), Git LFS above that — T-014 |
| P-004 | **Risk: CPU budget** — retired on the desktop by T-011: `f32` delta-form complex one-poles with a pulp SIMD kernel take ~0.07 ns per resonator-sample (AVX-512); Ultra's dense pedalled passage uses 6–8 % of one core, precision at A0 better than 0.01 %. Still open: the Raspberry Pi 5 (projected ~5× slower, all levels on one core) | Maintainer runs `cargo run --release -p modal-bench --bin scenario` on a Pi 5 and enters the tables on the [[t-011-spike-cpu-benchmark-of-the-modal-strings\|T-011 page]]; T-024 (threads) only if it falls short |
| P-005 | **Risk: soundboard response.** No measured radiation response is available; quality of the whole instrument depends on it | Spike T-012: extract from Salamander's stereo pair as the residual after resynthesised partials; compare with a designed modal response |
| P-006 | **Risk: fitting convergence** — rescoped by T-013. On a synthetic C4 the fit recovers every parameter ($f_0$ < 0.01 cent, decays < 3 %, amplitudes < 0.2 dB), as long as it has the partial-frequency term and starts from the step-1 analysis; the STFT loss alone gets stuck. Enzyme through the recurrence works: stable over 480k samples, gradients equal to the closed form's. Still open: **real recordings** (beating pairs, noise, room, model mismatch) and the cost of the keyboard-wide joint fit | T-036: the same fit on Salamander notes, started from T-006's analysis (`training/results/salamander/`); measure loss, parameter spread across velocities, time per note |

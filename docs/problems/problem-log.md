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
| P-004 | **Risk: CPU budget.** ~8 GFLOP/s estimated for dense pedalled music; may not fit one desktop core, and certainly not one Raspberry Pi 5 core (standalone target, ADR-0008); `f32` precision in the low bass unproven | Spike T-011: benchmark complex one-pole banks (f32/f64, wide/pulp/auto-vectorised) on 88 key states, desktop and Pi 5, before writing the engine; define quality levels |
| P-005 | **Risk: soundboard response.** No measured radiation response is available; quality of the whole instrument depends on it | Spike T-012: extract from Salamander's stereo pair as the residual after resynthesised partials; compare with a designed modal response |
| P-006 | **Risk: fitting convergence.** The joint differentiable fit may be slow or stuck in local minima; Enzyme through long recurrences unproven | Spike T-013: fit one note end-to-end; compare Enzyme through the recurrence with the closed-form modal model |

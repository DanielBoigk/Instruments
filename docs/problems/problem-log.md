---
title: "Problem log — open questions and their next steps"
---
# Problem log — open questions and their next steps

One row per problem; the next free number is **P-004**. A problem gets a page (`problems/p-nnn-<slug>.md`, template: [[p-nnn|P template]]) once it needs more than a row.

| P | Problem | Next step |
| --- | --- | --- |
| P-001 | Sample-rate independence of the non-linear parts of a model (continuous SSM layers rediscretise; MLPs between them don't) | Decide per architecture: rate-aware layers, internal fixed-rate resampling, or multi-rate training |
| P-002 | Which SSM variant (S4D, S5, Mamba-style selective) fits the CPU budget per voice | After Spec 001: benchmark state sizes in Rust |
| P-003 | Where large model files and training samples live (Git LFS, release assets, external storage) | After Spec 001: estimate sizes |

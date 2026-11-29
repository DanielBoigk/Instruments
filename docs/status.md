---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

Implementation planning completed for the physical piano: [[piano-13-real-time-implementation|Piano 13]] rewritten (88 key states instead of a voice pool, strings kept separate, complex one-pole resonators for `f32` precision, SIMD options, parameter-change classes, zero-latency convolution, velocity and tuning, threads); new pages [[piano-model-file|Piano model file]], [[testing-and-evaluation|Testing and evaluation]], [[releases|Releases]]; risks P-004–P-006 in the [[problem-log|Problem log]]; tasks T-011–T-024. Data licensing fixed in [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]]. No code yet.

## Next task

**T-003 + T-004** (Cargo workspace with one clack plugin; Julia project), then the three risk spikes **T-011** (CPU), **T-013** (fitting) and, after T-006, **T-012** (soundboard). Fold the maintainer's spec document into Spec 001 when it arrives (T-001).

- **Read for that:** [[backlog|Backlog]], [[problem-log|Problem log]], [[piano-13-real-time-implementation|Piano 13]], [[piano-model-file|Piano model file]].

## Hints for the next session

- `nix develop` (or `direnv allow`) gives the whole toolchain; `nix develop .#pure` pins Julia too.
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's (~20 min first time). See [[toolchain|Toolchain]].
- `just docs-serve` previews the vault on http://localhost:8080.
- `flake.lock` was created in a sandbox where GitHub's API was blocked; if Nix reports a hash mismatch for an input, run `nix flake update` once.

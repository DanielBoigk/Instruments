---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

ADR-0002 and ADR-0003 accepted (all ADRs are now accepted). First project set: a **piano made purely by physical modelling** — [[spec-001-physical-piano|Spec 001]] (draft), [[roadmap|Roadmap]], and the explanatory series [[piano-00-overview|Piano 00–13]] (ideal string → waveguide → losses → stiffness → hammer → soundboard → unisons → nonlinear string → dampers/pedals/sympathetic → noises → room → fitting to recordings → real-time implementation). Datasets chosen: Salamander (CC BY, for shipped parameters), MAPS and MAESTRO (NC, research and validation). Second project, later: [[spec-002-synthesizer|Spec 002]]. No code yet.

## Next task

**T-003 + T-004** (Cargo workspace with one clack plugin; Julia project with model-file export), then **T-006** (piano analysis in Julia). Fold the maintainer's spec document into Spec 001 when it arrives (T-001).

- **Read for that:** [[backlog|Backlog]], [[piano-12-fitting-to-recordings|Piano 12]], [[piano-13-real-time-implementation|Piano 13]], [[model-pipeline|Model pipeline]].

## Hints for the next session

- `nix develop` (or `direnv allow`) gives the whole toolchain; `nix develop .#pure` pins Julia too.
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's (~20 min first time). See [[toolchain|Toolchain]].
- `just docs-serve` previews the vault on http://localhost:8080.
- `flake.lock` was created in a sandbox where GitHub's API was blocked; if Nix reports a hash mismatch for an input, run `nix flake update` once.

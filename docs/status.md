---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

ADR-0001 accepted: **CLAP first, directly with clack** (no nice-plug; C core rejected — no latency gain). ADR-0006 proposed: GUI with **Rune** if a spike shows it embeds in a host's plugin window, else egui; spike planned as [[t-006-spike-rune-in-a-clap-gui|T-006]]. Before that: scaffolding (flake, vault, site, MIT licence), Graphicle optional in the dev shell. No code yet.

## Next task

**Write Spec 001** from the maintainer's specification document ([[t-001-write-spec-001|T-001]]), then decide the proposed ADRs.

- **Read for that:** [[spec-001-instruments|Spec 001]], [[decisions|Decisions]], [[plugin-formats|Plugin formats]], [[model-pipeline|Model pipeline]].
- **Then:** T-003 (workspace with one clack plugin), so the Rune spike [[t-006-spike-rune-in-a-clap-gui|T-006]] has a plugin to embed into.

## Hints for the next session

- `nix develop` (or `direnv allow`) gives the whole toolchain; `nix develop .#pure` pins Julia too.
- Graphicle (code graph for agents) is optional: a system install is used; `INSTRUMENTS_NIX_GRAPHICLE=1` builds the flake's (~20 min first time). See [[toolchain|Toolchain]].
- `just docs-serve` previews the vault on http://localhost:8080.
- `flake.lock` was created in a sandbox where GitHub's API was blocked; if Nix reports a hash mismatch for an input, run `nix flake update` once.

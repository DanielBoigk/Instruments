---
title: "Status — handover: what was last done and what comes next"
---
# Status — handover: what was last done and what comes next

> [!important] What this page is for
> The **handover from one session to the next**. Whoever starts a task reads only this page and the pages under *Read for that*. Whoever finishes a task **overwrites** the three sections below (never appends). About 30 lines at most.

## Last done

Repository scaffolded: Nix flake (Rust from `rust-toolchain.toml`, Node 22 for the site, Julia from the system if ≥ 1.10 else from nixpkgs), this vault, the Quartz site (`site/`) and the Pages deploy workflow. Research on plugin formats and the Julia → Rust model hand-off written down as **proposed** ADRs 0001–0003. No code yet.

## Next task

**Write Spec 001** from the maintainer's specification document ([[t-001-write-spec-001|T-001]]), then decide the proposed ADRs.

- **Read for that:** [[spec-001-instruments|Spec 001]], [[decisions|Decisions]], [[plugin-formats|Plugin formats]], [[model-pipeline|Model pipeline]].

## Hints for the next session

- `nix develop` (or `direnv allow`) gives the whole toolchain; `nix develop .#pure` pins Julia too.
- Graphicle (code graph for agents) is in the dev shell, built from source: the first `nix develop` compiles it for ~20 min (no binary cache). `graphicle setup` connects it per machine; see [[toolchain|Toolchain]].
- `just docs-serve` previews the vault on http://localhost:8080.
- `flake.lock` was created in a sandbox where GitHub's API was blocked; if Nix reports a hash mismatch for an input, run `nix flake update` once.

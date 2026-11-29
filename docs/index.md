---
title: "Instruments"
description: Software instruments as Rust audio plugins, with learned models (state-space models) trained in Julia — specification, architecture, decisions and open problems.
---
# Instruments

**Instruments** builds playable software instruments as **audio plugins in Rust** (CLAP, written directly with clack; VST3 and AU later through clap-wrapper). Some instruments contain a **learned model** — a state-space model (SSM) or similar — that is **trained in Julia** on recorded samples and **run in Rust** inside the real-time audio thread. Julia and Rust share nothing at runtime but a **model file** (weights + manifest) and a set of **golden test vectors**. This vault is the project's design memory: one page per topic.

> [!info] Status
> Scaffolding only: toolchain (Nix flake), vault and site. The specification is still to come. What comes next: **[[status|Status]]**.

## Start here

1. [[status|Status]] — the handover: what was last done, what comes next
2. [[overview|Overview]] — the system and the repository layout in one page
3. [[plugin-formats|Plugin formats]] — CLAP, VST3, AU, LV2, the Rust frameworks, and why not C
4. [[model-pipeline|Model pipeline]] — training in Julia, inference in Rust, and how the two agree
5. [[toolchain|Toolchain]] — the Nix flake, Julia from the system or from Nix
6. [[decisions|Decisions]] — all ADRs with their status

## Areas

| Area | Pages |
| --- | --- |
| Architecture | [[overview\|Overview]] · [[plugin-formats\|Plugin formats]] · [[model-pipeline\|Model pipeline]] · [[toolchain\|Toolchain]] |
| Decisions | [[decisions\|Decisions]] — all ADRs with their status |
| Specification | [[spec-001-instruments\|Spec 001]] (pending) |
| Planning | [[status\|Status]] · [[backlog\|Backlog]] |
| Problems | [[problem-log\|Problem log]] |
| Conventions | [[conventions\|Conventions]] · [[adr-nnnn\|ADR template]] · [[p-nnn\|P template]] · [[t-nnn\|Task template]] |
| Glossary | [[glossary\|Glossary]] |

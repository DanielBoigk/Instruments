---
title: "Decisions — all ADRs with their status"
---
# Decisions — all ADRs with their status

One row per ADR; the next free number is **0007**.

| Status | Meaning |
| --- | --- |
| `accepted` | Holds. Re-opened only by a new ADR. |
| `proposed` | Planning material; ask before building code on it. |
| `superseded` | Replaced by a later ADR, named in its status line. |

| ADR | Decision | Status |
| --- | --- | --- |
| [[adr-0001-clap-first-with-clack\|0001]] | CLAP first, implemented directly with clack; VST3 and AU later through clap-wrapper | accepted |
| [[adr-0002-dsp-core-independent-of-the-plugin-framework\|0002]] | The DSP core is a crate independent of the plugin framework | proposed |
| [[adr-0003-julia-trains-rust-infers-via-safetensors\|0003]] | Julia trains, Rust infers; they share only safetensors + manifest + golden vectors | proposed |
| [[adr-0004-nix-flake-for-the-toolchain\|0004]] | A Nix flake provides the toolchain; Julia from the system if recent enough | accepted |
| [[adr-0005-quartz-vault-for-documentation\|0005]] | Documentation is an Obsidian vault in `docs/`, published with Quartz | accepted |
| [[adr-0006-gui-with-rune-egui-as-fallback\|0006]] | The plugin GUI is written with Rune if a spike shows it embeds in a host; otherwise egui | proposed |

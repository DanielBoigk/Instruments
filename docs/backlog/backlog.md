---
title: "Backlog — all tasks, dependencies, and the flow per item"
---
# Backlog — all tasks, dependencies, and the flow per item

One page per task in this folder, following the [[t-nnn|task template]], and one row per task below; the next free number is **T-007**.

The flow per task: **tests first** → implement until the gates are green (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`; Julia: `julia --project=training -e 'using Pkg; Pkg.test()'`) → **update vault and backlog**, then [[status|Status]].

| Task | What | Area | Depends on | Status |
| --- | --- | --- | --- | --- |
| [[t-001-write-spec-001\|T-001]] | Turn the specification document into Spec 001 | spec | — | open |
| T-002 | Decide ADR-0002, 0003 and 0006 (0001 is accepted) | decisions | T-001 | open |
| T-003 | Cargo workspace: `dsp`, `model-format`, one CLAP plugin on clack, `xtask bundle`; CI with the gates and `clap-validator` | rust | T-002 | open |
| T-004 | Julia project in `training/`: Lux SSM, export to safetensors + manifest + golden vectors | julia | T-002 | open |
| T-005 | Golden-vector test in Rust; optional `ccall` parity test from Julia | rust, julia | T-003, T-004 | open |
| [[t-006-spike-rune-in-a-clap-gui\|T-006]] | Spike: does Rune work as the GUI of a CLAP plugin? (egui as control) | rust, gui | T-003 | open |

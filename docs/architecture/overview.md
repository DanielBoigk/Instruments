---
title: "Overview — Rust plays, Julia learns, a model file sits between them"
---
# Overview — Rust plays, Julia learns, a model file sits between them

```text
samples / recordings
        │
        ▼
Julia  training/  ──export──▶  models/<instrument>/<version>/
                                 model.safetensors · manifest.toml · golden.safetensors
        ▲                               │
        │ ccall (optional parity test)  ▼
        └──────────────────────  Rust  crates/dsp  (inference, allocation-free)
                                        │
                                        ▼
                                 crates/<instrument>  (clack: CLAP; VST3/AU later via clap-wrapper)
                                        │
                                        ▼
                                   host / DAW
```

## Planned repository layout

| Path | What | Language |
| --- | --- | --- |
| `crates/dsp/` | Framework-free DSP and model inference: no allocation in `process`, `no_std`-friendly | Rust |
| `crates/model-format/` | Reads and validates the model file (safetensors + manifest) | Rust |
| `crates/<instrument>/` | One CLAP plugin per instrument on clack: params, state, ports, GUI embedding | Rust |
| `crates/gui/` | Shared GUI widgets behind an `Editor` trait (Rune or egui, [[adr-0006-gui-with-rune-egui-as-fallback\|ADR-0006]]) | Rust |
| `spikes/` | Throwaway experiments (e.g. [[t-006-spike-rune-in-a-clap-gui\|T-006]]) | Rust |
| `crates/xtask/` | Bundling the `.clap` (and later clap-wrapper's VST3/AU) | Rust |
| `training/` | Julia project (`Project.toml` + `Manifest.toml`): data loading, model, training, export | Julia |
| `models/<instrument>/<version>/` | Exported model files and golden vectors (Git LFS if large) | data |
| `docs/` | This vault | Markdown |
| `site/` | Builds the vault with Quartz | shell / TS |

Two seams keep the parts replaceable: the **DSP core** knows nothing about plugin formats ([[adr-0002-dsp-core-independent-of-the-plugin-framework|ADR-0002]]), and Rust and Julia share only the **model file** ([[adr-0003-julia-trains-rust-infers-via-safetensors|ADR-0003]]).

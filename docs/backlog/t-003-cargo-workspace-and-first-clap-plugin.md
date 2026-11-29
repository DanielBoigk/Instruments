---
title: "T-003 — Cargo workspace with the DSP crate and a first CLAP plugin on clack with an egui GUI"
---
# T-003 — Cargo workspace with the DSP crate and a first CLAP plugin on clack with an egui GUI

**Status:** open · **Area:** rust · **Depends on:** —

**Read for that:** [[overview|Overview]] (layout), [[adr-0001-clap-first-with-clack|ADR-0001]], [[adr-0002-dsp-core-independent-of-the-plugin-framework|ADR-0002]], [[adr-0006-gui-with-egui|ADR-0006]], [[plugin-formats|Plugin formats]] (real-time rules), [[testing-and-evaluation|Testing and evaluation]] (gates). The crates' own docs and examples at the versions you pin (AGENTS.md: no framework API from memory): `clack-plugin`, `clack-extensions` (both 0.2 on crates.io in Nov 2026; clack's repository has plugin examples, including a GUI one), `baseview`, `egui-baseview`.

**What:** The skeleton every later task builds on. It proves the whole chain — workspace, DSP crate, CLAP plugin, GUI in the host window, bundling, validation — with a deliberately trivial sound.

1. **Workspace** at the repository root: `Cargo.toml` with `resolver = "3"`, `edition = "2024"`, `rust-version` equal to `rust-toolchain.toml`, members `crates/*`; shared `[workspace.dependencies]`; release profile with `lto = "thin"`, `codegen-units = 1`.
2. **`crates/dsp`** (library, no plugin dependencies): a `Processor` trait in the shape of ADR-0002 (`prepare(sample_rate, max_block)`, `process(&mut self, events, outputs)`, `reset()`), and one implementation, a **placeholder sine voice per held note with gain** — clearly marked as a placeholder until the piano engine (T-008). Events carry a sample offset within the block. No allocation after `prepare`.
3. **`crates/piano`** (`cdylib`, the plugin that will become the piano): CLAP id `io.github.danielboigk.instruments.piano`, name "Instruments Piano", features `instrument`, `stereo`. Extensions: `note-ports` (one input, CLAP and MIDI dialects), `audio-ports` (one stereo output), `params` (one parameter, *Gain* in dB, smoothed), `state` (save/load parameters, with a version number), `gui` (egui through egui-baseview, embedded in the host's parent window; one slider bound to *Gain*). GUI ↔ audio only through atomics; host automation updates the slider.
4. **`crates/xtask`**: `cargo xtask bundle piano [--release]` → `target/bundled/Instruments Piano.clap` (Linux: the `.so` renamed; macOS: the bundle directory with `Info.plist`; Windows: the `.dll` renamed).
5. **Flake**: add `clap-validator` (not in nixpkgs as of Nov 2026: build it from source from `free-audio/clap-validator` at a release tag, the same way as Graphicle in `flake.nix`) to the dev shells.
6. **Tests**: `dsp` unit tests (block-size independence with sizes 1, 64, 513; silence when no notes; `assert_no_alloc` around `process` in debug tests).

**Done when:**

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo nextest run` pass in the dev shell.
- `cargo xtask bundle piano --release` produces the bundle, and `clap-validator validate` on it passes.
- The overview page and this page match what was built (crate names, commands); `docs/toolchain` mentions `clap-validator`.
- Manual check by the maintainer (a cloud session has no DAW): load the bundle in a CLAP host on Linux (Bitwig or Reaper), play notes, move the slider, automate *Gain*, reopen the GUI. Note the result on this page.

Out of scope: CI (T-021), the model file (T-015), the piano engine (T-008).

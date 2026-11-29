# AGENTS.md — start here

**Instruments**: audio plugins in Rust (CLAP written directly with clack; VST3/AU later via clap-wrapper; GUI with egui via egui-baseview), with models trained in Julia and run in Rust. Julia and Rust share only a model file (safetensors + manifest) and golden test vectors.

`docs/` is the **vault**, the design memory of the project (Obsidian, published with Quartz). Maintain it when you change something, but do **not** read it all.

1. **Start:** read `docs/status.md` and exactly the pages it names. Where code contradicts a page, the code wins; then fix the page.
2. **Work** following the flow in `docs/backlog/backlog.md`.
3. **End:** overwrite the handover in `docs/status.md`.

Rules:

- Do not start writing code unprompted; the maintainer decides when implementation begins.
- `proposed` ADRs (`docs/decisions/decisions.md`) are planning material: ask before building on them.
- The toolchain comes from `nix develop`; do not install tools globally. Rust version: `rust-toolchain.toml`.
- No plugin-framework API from memory: check the real crate docs or source (`~/.cargo/registry/src/`).
- The audio thread never allocates, locks, or does I/O (`docs/architecture/plugin-formats.md`).
- Conventions for pages, ADRs and tasks: `docs/templates/conventions.md`.

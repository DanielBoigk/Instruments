---
title: "T-004 — Julia project in training/ with the generic model-file export"
---
# T-004 — Julia project in training/ with the generic model-file export

**Status:** open · **Area:** julia · **Depends on:** —

**Read for that:** [[model-pipeline|Model pipeline]] (the hand-off, row- vs column-major), [[adr-0003-julia-trains-rust-infers-via-safetensors|ADR-0003]], [[adr-0007-licences-of-data-and-fitted-parameters|ADR-0007]] (sources and licence in every manifest), [[toolchain|Toolchain]] (`JULIA_PROJECT=@.`).

**What:**

1. `training/Project.toml` + `Manifest.toml` (committed) for a package `InstrumentsTraining` (`training/src/InstrumentsTraining.jl`), Julia ≥ 1.10 compatible.
2. A generic **model-file writer**: `write_model(dir; tensors::Dict{String,<:AbstractArray}, manifest::Dict, golden=nothing)` writing `model.safetensors`, `manifest.toml` (TOML stdlib), optional `golden.safetensors`, plus `LICENSE`/`ATTRIBUTION.md` from the manifest's `license` and `sources` (refuse to write without them). Use SafeTensors.jl if it is registered and can write; otherwise write the format by hand (8-byte little-endian header length, JSON header with `dtype`, `shape`, `data_offsets`, then raw little-endian bytes) — about 30 lines.
3. **Layout rule**: tensors are written **row-major with the Julia shape reversed** (`permutedims(A, ndims(A):-1:1)`), as the model pipeline requires. A reader `read_model(dir)` that inverts this, for round-trip tests.
4. **Tests** (`training/test/runtests.jl`): round trip of `Float32`, `UInt8`, `UInt16` arrays of 1–4 dimensions; a **non-square** matrix whose bytes are checked by hand against row-major order; manifest without licence is refused.
5. A short `training/README.md`: how to run tests (`julia --project=training -e 'using Pkg; Pkg.test()'`).

**Done when:** the tests pass in the dev shell; the Manifest is committed; [[model-pipeline|Model pipeline]] names the chosen writer.

Out of scope: the piano-specific format (T-015), data downloads (T-014), any training.

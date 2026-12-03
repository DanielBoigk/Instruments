# training — Julia package `InstrumentsTraining`

Training and fitting code. Its only output that Rust sees is a **model directory**
(`model.safetensors`, `manifest.toml`, optional `golden.safetensors`, `LICENSE`,
`ATTRIBUTION.md`), written by `write_model` — see `docs/architecture/model-pipeline.md`.

```julia
using InstrumentsTraining
write_model("models/test/v1";
    tensors  = Dict("layers.0.W" => rand(Float32, 4, 3)),
    manifest = Dict("architecture" => "test-v1", "license" => "CC-BY-4.0",
                    "sources" => [Dict("name" => "Salamander Grand Piano",
                                       "author" => "Alexander Holm", "license" => "CC-BY-3.0")]),
    golden   = Dict("input" => zeros(Float32, 16), "output" => zeros(Float32, 16)))
m = read_model("models/test/v1")   # (; tensors, manifest, golden)
```

A manifest without `license` and `sources` is refused (ADR-0007). Arrays keep their
Julia shape and indices; on disk they are row-major (`A[i, j]` is `[i-1][j-1]` in Rust).

**Piano model file v1** (T-015, `InstrumentsTraining.PianoModelFile`): `write_piano_model(dir;
tensors, manifest, golden)` validates a piano model against format v1 before writing it, and
`validate_piano_model(dir)` checks one on disk; the format and its checks are on
`docs/architecture/piano-model-file.md`. The Rust reader (`crates/model-format`) applies the
same checks. T-007's `piano_tensors`, `piano_manifest` and `golden_tensors` build the inputs.

## Fitting one note (spike T-013)

`InstrumentsTraining.NoteFit`: a differentiable modal note (stiff-string partials, two-slope
decays), rendered in closed form or with the per-sample complex one-pole recurrence of the
Rust engine; a multi-resolution STFT loss with a hand-written adjoint (FFTW); gradients with
Enzyme; Adam from Optimisers.jl. The spike's driver prints the result tables of
`docs/backlog/piano/t-013-spike-differentiable-fit-of-one-note.md`:

```sh
julia --project=training -t 4 training/scripts/t013_fit_one_note.jl
```

## Per-note analysis of Salamander (T-006)

`InstrumentsTraining.Wav` reads and writes WAV files (PCM 8–32 bit, float, extensible).
`InstrumentsTraining.NoteAnalysis` measures one channel of an isolated note: onset, tracked
partials, $f_0$ and $B$, and per partial a decay fit with a prompt component and a (possibly
beating) slow pair; plus robust piecewise curves over key number. The driver analyses all of
Salamander and writes the committed tables of `results/salamander/` (CC BY 4.0, columns in its
README), or prints the per-partial fits of a few samples:

```sh
julia --project=training -t 4 training/scripts/t006_analyse_salamander.jl          # all, ~40 min
julia --project=training training/scripts/t006_analyse_salamander.jl C4v8 A0v8   # look only
```

## Datasets (T-014)

Recordings are never committed (ADR-0007). `data-sources.toml` names each dataset's
official source, licence, attribution, size and the SHA-256 of every file;
`scripts/download.jl` fetches into the gitignored `data/<id>/` and verifies:

```sh
julia --project=training training/scripts/download.jl list
julia --project=training training/scripts/download.jl salamander   # 1.26 GB, then extracted
julia --project=training training/scripts/download.jl maestro      # MIDI + a 10-piece audio subset
julia --project=training training/scripts/download.jl verify maps  # manual: placed by hand
julia --project=training training/scripts/download.jl record maps  # print checksums to commit
```

Downloads resume after an interruption; a file that fails its checksum is kept as
`<file>.bad` and the run fails. MAESTRO's audio subset is read out of the 108 GB release
zip with HTTP range requests. MAPS needs a registration form in a browser, so its files
are placed under `data/maps/` by hand and only verified.

## Tests

From the repository root, inside the dev shell (`nix develop`, or
`scripts/nix-develop-git.sh` in a cloud session):

```sh
julia --project=training -e 'using Pkg; Pkg.test()'
```

`Manifest.toml` is committed; `Pkg.instantiate()` reproduces the environment.

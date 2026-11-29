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

## Tests

From the repository root, inside the dev shell (`nix develop`, or
`scripts/nix-develop-git.sh` in a cloud session):

```sh
julia --project=training -e 'using Pkg; Pkg.test()'
```

`Manifest.toml` is committed; `Pkg.instantiate()` reproduces the environment.

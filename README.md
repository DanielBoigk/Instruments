# Instruments

Software instruments as **Rust audio plugins** (CLAP + VST3, standalone), with learned models (state-space models) **trained in Julia** and run in Rust on the audio thread.

Documentation is the vault in [`docs/`](docs/index.md), published at <https://danielboigk.github.io/Instruments/>.

## Getting started

Requires [Nix](https://nixos.org/download) with flakes enabled.

```bash
nix develop          # Rust, Node, audio/GUI libs; Julia from your system if >= 1.10, else from Nix
nix develop .#pure   # the same, but always the flake's pinned Julia
```

With direnv: `direnv allow` once.

[Graphicle](https://github.com/Graphicle-AI/graphicle) (code graph for coding agents) is optional: an installed `graphicle` is used as it is; `INSTRUMENTS_NIX_GRAPHICLE=1 nix develop` builds the flake's pinned one instead (from source, ~20 min the first time).

```bash
just docs-serve      # preview the vault on http://localhost:8080
```

## Layout

| Path | What |
| --- | --- |
| `flake.nix`, `rust-toolchain.toml` | The toolchain ([docs](docs/architecture/toolchain.md)) |
| `docs/` | Obsidian vault: spec, architecture, decisions, backlog |
| `site/` | Builds the vault with Quartz |
| `crates/`, `training/`, `models/` | Planned: see [Overview](docs/architecture/overview.md) |

## License

[MIT](LICENSE).

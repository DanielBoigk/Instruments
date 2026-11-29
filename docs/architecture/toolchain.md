---
title: "Toolchain — one Nix flake, Julia from the system or from Nix"
---
# Toolchain — one Nix flake, Julia from the system or from Nix

`flake.nix` provides everything ([[adr-0004-nix-flake-for-the-toolchain|ADR-0004]]):

| Tool | Source | Why |
| --- | --- | --- |
| Rust (rustc, cargo, clippy, rustfmt, rust-analyzer, rust-src) | `rust-toolchain.toml` via rust-overlay | One pin for Nix and rustup users alike |
| cargo-nextest, cargo-deny, just | nixpkgs | Tests, licence checks, task runner |
| Node 22 | nixpkgs | Quartz (`site/build.sh`) |
| Julia | **system** if ≥ 1.10, else nixpkgs `julia-bin` | Training |
| ALSA, JACK, X11/xcb, xkbcommon, Wayland, GL, Vulkan (Linux) | nixpkgs, also on `LD_LIBRARY_PATH` | Standalone audio and plugin GUIs |

## Shells

- `nix develop` — the default. Its shell hook looks for a `julia` on the `PATH`. If it is at least 1.10, it is used (juliaup, distro packages and manual installs keep working). Otherwise the flake's Julia is built/fetched on first use and put on the `PATH`. `INSTRUMENTS_NIX_JULIA=1 nix develop` forces the flake's.
- `nix develop .#pure` — Julia from the flake, always: for CI and exact reproduction.
- `nix build .#julia` — just the pinned Julia.
- `direnv allow` (`.envrc` holds `use flake`) loads the default shell on `cd`.

## What is pinned where

| What | Pin |
| --- | --- |
| nixpkgs, rust-overlay | `flake.lock` (`nix flake update` to move) |
| Rust | `rust-toolchain.toml` |
| Julia packages | `training/Manifest.toml` |
| Quartz | `QUARTZ_REF` in `site/build.sh` |
| npm packages for Quartz | Quartz's `package-lock.json` at that ref |

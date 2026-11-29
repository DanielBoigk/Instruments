# `just` lists the recipes.
default:
    @just --list

# Build the vault into site/public
docs:
    site/build.sh

# Live preview of the vault on http://localhost:8080
docs-serve:
    site/build.sh --serve

# Format the Nix files
fmt-nix:
    nix fmt flake.nix

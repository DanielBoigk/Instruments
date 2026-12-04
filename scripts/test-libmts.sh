#!/usr/bin/env bash
# T-049: runs the opt-in test of the MTS-ESP client against ODDSound's real libMTS (Linux x86_64),
# fetched from github.com/ODDSound/MTS-ESP into target/. Run inside the dev shell.
set -euo pipefail
cd "$(dirname "$0")/.."
dir=target/mts-esp
if [ ! -d "$dir" ]; then
  git clone -q --depth 1 https://github.com/ODDSound/MTS-ESP "$dir"
fi
# libMTS is C++; inside the Nix shell libstdc++ is not on the loader path.
libstdcxx="$(dirname "$(cc -print-file-name=libstdc++.so.6)")"
export LD_LIBRARY_PATH="$libstdcxx${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export MTS_ESP_LIBMTS="$PWD/$dir/libMTS/Linux/x86_64/libMTS.so"
cargo nextest run -p instruments-tuning --run-ignored only "$@"

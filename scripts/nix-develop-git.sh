#!/usr/bin/env bash
# `nix develop` for environments where GitHub's API (and archive downloads) are blocked but
# `git clone` from github.com works — e.g. Claude Code cloud sessions. Fetches every `github:`
# input of flake.lock over git+https at exactly its locked revision; flake.lock is not changed.
#
#   scripts/nix-develop-git.sh                 # interactive dev shell
#   scripts/nix-develop-git.sh -c cargo test   # run one command in it
#   scripts/nix-develop-git.sh .#pure -c ...   # another shell (first argument starting with .#)
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
shell=".#default"
if [[ "${1:-}" == .#* ]]; then shell="$1"; shift; fi
mapfile -t overrides < <(python3 - <<'PY'
import json
nodes = json.load(open("flake.lock"))["nodes"]
for name, node in nodes.items():
    lk = node.get("locked", {})
    if lk.get("type") == "github":
        print("--override-input")
        print(name)
        print(f"git+https://github.com/{lk['owner']}/{lk['repo']}?rev={lk['rev']}&shallow=1")
PY
)
exec nix develop "$shell" --no-write-lock-file "${overrides[@]}" "$@"

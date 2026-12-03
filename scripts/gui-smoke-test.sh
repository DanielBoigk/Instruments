#!/usr/bin/env bash
# Runs the ignored X11 GUI smoke test (crates/piano/tests/gui_x11.rs) on a virtual X server.
# Run it in the `gui-test` dev shell, which brings Xvfb and Mesa's software OpenGL from Nix:
#
#   nix develop .#gui-test -c scripts/gui-smoke-test.sh
#   scripts/nix-develop-git.sh .#gui-test -c scripts/gui-smoke-test.sh   # cloud sessions
#
# Extra arguments go to the test binary. For themed captures:
#   GUI_SMOKE_THEME=light GUI_SMOKE_PPM=/tmp/piano-light.ppm scripts/gui-smoke-test.sh
#   GUI_SMOKE_THEME=dark GUI_SMOKE_PPM=/tmp/piano-dark.ppm scripts/gui-smoke-test.sh
# Set GUI_SMOKE_SCALE=1.5 or 2 for a high-DPI capture.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
exec xvfb-run -a -s "-screen 0 1600x1024x24 +extension GLX" \
  cargo test -p instruments-piano --test gui_x11 -- --ignored --nocapture "$@"

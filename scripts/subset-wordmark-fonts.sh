#!/usr/bin/env bash
# Builds the two font subsets the editor's wordmark uses (T-044 D3) and their licence files
# in crates/piano/assets/fonts/. Run from the repository root; needs nix and network.
#
# Both fonts are SIL OFL 1.1 with Reserved Font Names ("Liberation", "Bravura"). A subset is
# a Modified Version under the OFL, so the subsets carry their own family names
# ("MathStruct Wordmark Serif", "MathStruct Wordmark Clef"); the licences ship beside them.
set -euo pipefail

BRAVURA_COMMIT=37b194378b710cc40e406ab6c4b07608bb9548ae
BRAVURA_SHA256=cdf0f893ee1fdb64b7f6713d71ee0dcfc349c0ac01429a8e451b01a9e79f5f3b
BRAVURA_URL=https://raw.githubusercontent.com/steinbergmedia/bravura/$BRAVURA_COMMIT/redist
OUT=crates/piano/assets/fonts

liberation=$(nix build --no-link --print-out-paths nixpkgs#liberation_ttf)
python=$(nix build --no-link --print-out-paths --impure --expr \
  '(builtins.getFlake "nixpkgs").legacyPackages.${builtins.currentSystem}.python3.withPackages (p: [ p.fonttools ])')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir -p "$OUT"
curl -sSfL -o "$work/Bravura.otf" "$BRAVURA_URL/otf/Bravura.otf"
echo "$BRAVURA_SHA256  $work/Bravura.otf" | sha256sum -c --quiet
curl -sSfL -o "$OUT/OFL-Bravura.txt" "$BRAVURA_URL/OFL.txt"
cp "$liberation"/share/doc/liberation-fonts-*/LICENSE "$OUT/OFL-LiberationSerif.txt"
chmod 644 "$OUT"/OFL-*.txt

"$python/bin/python3" - "$liberation/share/fonts/truetype/LiberationSerif-Regular.ttf" \
  "$work/Bravura.otf" "$OUT" <<'PY'
import sys
from fontTools.ttLib import TTFont
from fontTools.subset import Options, Subsetter

serif, bravura, out = sys.argv[1:]

def build(src, dst, family, text=None, unicodes=None):
    opts = Options()
    opts.hinting = False
    opts.layout_features = ["kern"]
    opts.name_IDs = ["*"]
    font = TTFont(src)
    sub = Subsetter(opts)
    sub.populate(text=text or "", unicodes=unicodes or [])
    sub.subset(font)
    name = font["name"]
    for rec in list(name.names):
        if rec.nameID in (1, 3, 4, 6, 16, 17, 21, 22):
            name.removeNames(nameID=rec.nameID)
    ps = family.replace(" ", "")
    for nid, value in ((1, family), (2, "Regular"), (3, ps + "-Regular"),
                       (4, family + " Regular"), (6, ps + "-Regular")):
        name.setName(value, nid, 3, 1, 0x409)
        name.setName(value, nid, 1, 0, 0)
    if "CFF " in font:
        cff = font["CFF "].cff
        cff.fontNames = [ps + "-Regular"]
        top = cff.topDictIndex[0]
        top.FullName = family + " Regular"
        top.FamilyName = family
    font.save(dst)

build(serif, f"{out}/WordmarkSerif.ttf", "MathStruct Wordmark Serif", text="mathtructPiano ")
build(bravura, f"{out}/WordmarkClef.otf", "MathStruct Wordmark Clef", unicodes=[0x1D11E])
PY
ls -l "$OUT"

#!/usr/bin/env bash
# Regenerates the subsetted UI font.
#
# Why: the full DejaVu Sans Bold is 708,920 B -- 41% of the wasm binary -- for the
# ~99 glyphs the HUD actually draws. The subset is 52,876 B (-92.5%).
#
# The ranges below have a deliberate safety margin (Latin-1, punctuation, arrows,
# geometric shapes, stars, ticks) so a new HUD string cannot render as tofu just
# because someone forgot to re-run this. If you need a character outside them, add
# the range here AND re-run; the `font_glyph_coverage` test will fail until you do.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 -m venv .venv-fontsubset 2>/dev/null || true
./.venv-fontsubset/bin/pip install -q fonttools brotli

SRC=${SRC:-assets/fonts/DejaVuSans-Bold.ttf}
OUT=${OUT:-assets/fonts/DejaVuSans-Bold.ttf}
TMP=$(mktemp -d)

# If OUT is already a subset, re-derive from the pristine original in git history
# rather than subsetting a subset (which loses nothing but is confusing).
if ! git show HEAD:assets/fonts/DejaVuSans-Bold.ttf > "$TMP/full.ttf" 2>/dev/null; then
  echo "WARN: no pristine font in HEAD; subsetting $SRC in place" >&2
  cp "$SRC" "$TMP/full.ttf"
fi
# Detect an already-subsetted source (few tables / few glyphs) and prefer the
# pristine copy from the repo's first commit that has the full font.
if [ "$(stat -c%s "$TMP/full.ttf")" -lt 100000 ]; then
  FIRST=$(git log --reverse --format=%H -- assets/fonts/DejaVuSans-Bold.ttf | head -1)
  git show "$FIRST":assets/fonts/DejaVuSans-Bold.ttf > "$TMP/full.ttf"
fi

UNICODES="U+0020-007E,U+00A0-00FF,U+2010-2027,U+2030-205E,U+2190-21FF,U+25A0-25FF,U+2605-2606,U+2713-2717"

./.venv-fontsubset/bin/pyftsubset "$TMP/full.ttf" \
  --output-file="$OUT" \
  --unicodes="$UNICODES" \
  --layout-features='*' \
  --no-hinting \
  --desubroutinize \
  --drop-tables+=DSIG

echo "wrote $OUT ($(stat -c%s "$TMP/full.ttf") -> $(stat -c%s "$OUT") bytes)"
rm -rf "$TMP"

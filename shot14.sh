#!/bin/bash
# v14 screenshot helper: launch app with a demo hook, capture, crop the hub window.
# usage: ./shot14.sh <hook> <outfile>
set -u
export DISPLAY=:0
export XAUTHORITY=/run/user/1000/gdm/Xauthority
HOOK="$1"
OUT="$2"
cd "$(dirname "$(readlink -f "$0")")"
pkill -f 'target/release/banana-calc' 2>/dev/null
sleep 1
BANANA_CALC_DEMO="$HOOK" setsid ./target/release/banana-calc > /tmp/banana-$HOOK.log 2>&1 < /dev/null &
disown
sleep 6
# Find the main window geometry.
GEO=$(xwininfo -root -tree 2>/dev/null | grep -i "banana calc" | head -1)
echo "GEO: $GEO"
# Extract geometry xYwxh from the line like: 0x1a0b003 "Banana Calc" ... : (456x-17; 454) 454x770+456+-17
LINE=$(xwininfo -root -tree 2>/dev/null | grep -i "banana calc" | head -1)
# Parse trailing +X+Y and WxH
GEOM=$(echo "$LINE" | grep -oE '[0-9]+x[0-9]+\+[0-9-]+\+[0-9-]+' | tail -1)
echo "GEOM: $GEOM"
W=$(echo "$GEOM" | sed -E 's/^([0-9]+)x([0-9]+)\+.*/\1/')
H=$(echo "$GEOM" | sed -E 's/^[0-9]+x([0-9]+)\+.*/\1/')
X=$(echo "$GEOM" | sed -E 's/^[0-9]+x[0-9]+\+([0-9-]+)\+.*/\1/')
Y=$(echo "$GEOM" | sed -E 's/^[0-9]+x[0-9]+\+[0-9-]+\+([0-9-]+)/\1/')
echo "W=$W H=$H X=$X Y=$Y"
import -window root /tmp/shot-$HOOK-full.png
python3 - "$HOOK" "$OUT" "$X" "$Y" "$W" "$H" <<'PY'
import sys
from PIL import Image
hook, out, X, Y, W, H = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), int(sys.argv[6])
img = Image.open(f"/tmp/shot-{hook}-full.png")
# Crop the app window frame generously.
x0, y0 = max(0, X), max(0, Y)
x1, y1 = min(img.width, X + W), min(img.height, Y + H)
crop = img.crop((x0, y0, x1, y1))
crop.save(out)
print("saved", out, crop.size)
PY
pkill -f 'target/release/banana-calc' 2>/dev/null
echo DONE_$HOOK

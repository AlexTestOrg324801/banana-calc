#!/bin/bash
# Capture banana-calc HUB demo screenshots. Usage: shot-hub.sh <hook> <outfile> [wait_secs]
set -e
export DISPLAY=:0
export XAUTHORITY=/run/user/1000/gdm/Xauthority
cd "$(dirname "$(readlink -f "$0")")"
HOOK="$1"; OUT="$2"; WAIT="${3:-3.0}"
pkill -x banana-calc 2>/dev/null || true
sleep 0.8
rm -f /tmp/banana-shot.log
BANANA_CALC_DEMO="$HOOK" ./target/release/banana-calc >/tmp/banana-shot.log 2>&1 &
PID=$!
for i in $(seq 1 40); do
  grep -q 'BANANA' /tmp/banana-shot.log 2>/dev/null && break
  sleep 0.25
done
sleep "$WAIT"
python3 raise_banana.py >/dev/null 2>&1 || true
sleep 0.4
python3 raise_banana.py >/dev/null 2>&1 || true
sleep 0.2
import -window root /tmp/v21-shot-$HOOK.png
# Find the hub window geometry BEFORE killing the app (client area coords).
WIN=$(xdotool search --name "BANANA CALC" 2>/dev/null | head -1)
GEO=""
if [ -n "$WIN" ]; then
  GEO=$(xdotool getwindowgeometry "$WIN" 2>/dev/null)
fi
kill $PID 2>/dev/null || true
wait $PID 2>/dev/null || true
if [ -n "$GEO" ]; then
  X=$(echo "$GEO" | awk '/Position/ {print $2}' | cut -d, -f1)
  Y=$(echo "$GEO" | awk '/Position/ {print $2}' | cut -d, -f2)
  W=$(echo "$GEO" | awk '/Geometry/ {print $2}' | cut -dx -f1)
  H=$(echo "$GEO" | awk '/Geometry/ {print $2}' | cut -dx -f2)
  convert /tmp/v21-shot-$HOOK.png -crop "${W}x${H}+${X}+${Y}" +repage "$OUT"
else
  cp /tmp/v21-shot-$HOOK.png "$OUT"
fi
echo "saved $OUT"
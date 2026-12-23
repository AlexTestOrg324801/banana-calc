#!/bin/bash
# Capture banana-calc demo screenshots. Usage: shot.sh <hook> <outfile> [wait_secs]
# Raises the banana-calc window (via raise_banana.py) so a maximized terminal
# can't occlude it, then captures the root and crops to the calc client area.
set -e
export DISPLAY=:0
export XAUTHORITY=/run/user/1000/gdm/Xauthority
cd "$(dirname "$(readlink -f "$0")")"
HOOK="$1"; OUT="$2"; WAIT="${3:-2.5}"
pkill -f 'debug/banana-calc' 2>/dev/null || true
sleep 0.5
rm -f /tmp/banana-shot.log
BANANA_CALC_DEMO="$HOOK" ./target/debug/banana-calc >/tmp/banana-shot.log 2>&1 &
PID=$!
# Wait for the app to apply the hook (or time out).
for i in $(seq 1 40); do
  grep -q '\[demo\] hook applied' /tmp/banana-shot.log 2>/dev/null && break
  sleep 0.25
done
sleep "$WAIT"
# Raise + focus the window, then give the WM a beat to honor it.
python3 raise_banana.py >/dev/null 2>&1 || true
sleep 0.4
python3 raise_banana.py >/dev/null 2>&1 || true
sleep 0.2
import -window root /tmp/shot-$HOOK.png
kill $PID 2>/dev/null || true
wait $PID 2>/dev/null || true
convert /tmp/shot-$HOOK.png -crop 360x677+503+27 +repage "$OUT"
echo "saved $OUT"

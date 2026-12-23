#!/bin/bash
# Position-aware banana-calc screenshot. Usage: shot2.sh <hook> <outfile> [wait_secs]
# Polls for the calc window (by _NET_WM_NAME), raises it, finds the client
# child window inside the WM frame, and crops at its REAL geometry.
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
# Wait for the window to appear (max ~15s).
WID=""
for i in $(seq 1 30); do
  WID=$(python3 findwin.py "banana calc" 2>/dev/null) && [ -n "$WID" ] && break
  sleep 0.5
done
if [ -z "$WID" ]; then
  echo "window not found"; tail -3 /tmp/banana-shot.log; kill $PID 2>/dev/null; exit 1
fi
sleep "$WAIT"
# Re-raise in case the WM shuffled things during the wait.
WID=$(python3 findwin.py "banana calc" 2>/dev/null || echo "$WID")
sleep 0.3
# Find the client child (the biggest named child; skips 1x1 utility windows).
LINE=$(xwininfo -id "$WID" -children 2>/dev/null | grep '"Banana Calc"' | grep -v 'xwininfo:' | grep -v 'has no name' | head -1)
if [ -z "$LINE" ]; then
  echo "no client child found"; kill $PID 2>/dev/null; exit 1
fi
WxH=$(echo "$LINE" | grep -oE '[0-9]+x[0-9]+' | tail -1)
read -r CW CH <<<"${WxH/x/ }"
AX=$(echo "$LINE" | grep -oE '[+-][0-9]+' | tail -2 | head -1 | tr -d '+')
AY=$(echo "$LINE" | grep -oE '[+-][0-9]+' | tail -1 | tr -d '+')
import -window root /tmp/shot2-$HOOK.png
kill $PID 2>/dev/null || true
wait $PID 2>/dev/null || true
convert /tmp/shot2-$HOOK.png -crop ${CW}x${CH}+${AX}+${AY} +repage "$OUT"
echo "saved $OUT (${CW}x${CH}+${AX}+${AY})"

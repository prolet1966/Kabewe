#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
out="${1:-$HOME/Documents/Kabewe-alpha9/evidence}"
mkdir -p "$out"
serial="${ANDROID_SERIAL:-$(adb get-serialno)}"
for i in {1..240}; do
    if adb -s "$serial" shell cat /data/local/tmp/kw-3126-endurance.log > "$out/endurance.tmp" 2>/dev/null && grep -q '^# unplugged' "$out/endurance.tmp"; then
        mv "$out/endurance.tmp" "$out/endurance.txt"
        if grep -Eq '^# (complete|reconnected|low battery)' "$out/endurance.txt"; then
            python3 summarize_endurance.py "$out/endurance.txt" | tee "$out/endurance-summary.txt"
            exit
        fi
    fi
    sleep 60
done

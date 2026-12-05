#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). بنچمارک کد بومی: هر برنامه ساخته و ۳ بار اجرا می‌شود؛ کمترین زمان چاپ می‌شود (D-026).
cd "$(dirname "$0")/../.."
BIN="${QQ_BIN:-./bin/ghoghnoos}"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
for f in language/bench/*.gh; do
    n="$(basename "${f%.gh}")"
    "$BIN" build "$f" -o "$T/$n" > /dev/null || { echo "$n: ساخت ناموفق"; continue; }
    best=""
    for k in 1 2 3; do
        s=$(date +%s%N); out="$("$T/$n")"; e=$(date +%s%N)
        ms=$(( (e - s) / 1000000 ))
        if [ -z "$best" ] || [ $ms -lt $best ]; then best=$ms; fi
    done
    printf '%-10s %6d ms   %s   (%d بایت کد)\n' "$n" "$best" "$out" "$(stat -c %s "$T/$n")"
done

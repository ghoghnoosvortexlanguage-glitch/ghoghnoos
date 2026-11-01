#!/usr/bin/env bash
set -u
cd "$(dirname "$0")"
cargo build --release --quiet || { echo "ساخت ناموفق بود"; exit 1; }
BIN=./target/release/qoqnoos
pass=0
fail=0

for f in tests/ok/*.qq; do
    [ -e "$f" ] || continue
    exp="${f%.qq}.out"
    if [ ! -f "$exp" ]; then
        echo "SKIP  $f (فایل .out ندارد)"
        continue
    fi
    if out="$("$BIN" run "$f" 2>&1)" && [ "$out" == "$(cat "$exp")" ]; then
        echo "PASS  $f"
        pass=$((pass + 1))
    else
        echo "FAIL  $f"
        echo "---- خروجی واقعی ----"
        echo "$out"
        echo "---- خروجی مورد انتظار ----"
        cat "$exp"
        fail=$((fail + 1))
    fi
done

for f in tests/err/*.qq; do
    [ -e "$f" ] || continue
    if "$BIN" check "$f" >/dev/null 2>&1; then
        echo "FAIL  $f (باید خطا می‌داد)"
        fail=$((fail + 1))
    else
        echo "PASS  $f (خطا داد، درست است)"
        pass=$((pass + 1))
    fi
done

echo
echo "موفق: $pass   ناموفق: $fail"
[ "$fail" -eq 0 ]

#!/usr/bin/env bash
set -u
cd "$(dirname "$0")"
[ -x ./bin/ghoghnoos ] || bash scripts/build.sh || { echo "ساخت ناموفق بود"; exit 1; }
BIN=./bin/ghoghnoos
pass=0
fail=0

for f in language/tests/ok/*.qq language/tests/regress/*.qq; do
    [ -e "$f" ] || continue
    exp="${f%.qq}.out"
    if [ ! -f "$exp" ]; then
        echo "SKIP  $f (فایل .out ندارد)"
        continue
    fi
    if out="$("$BIN" interp "$f" 2>&1)" && [ "$out" == "$(cat "$exp")" ]; then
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

for f in language/tests/err/*.qq; do
    [ -e "$f" ] || continue
    if "$BIN" check "$f" >/dev/null 2>&1; then
        echo "FAIL  $f (باید خطا می‌داد)"
        fail=$((fail + 1))
    else
        echo "PASS  $f (خطا داد، درست است)"
        pass=$((pass + 1))
    fi
done

# ماژول‌ها: language/tests/modules/main.qq با خروجی مورد انتظار، و err_*.qq که باید خطا بدهند
for f in language/tests/modules/main*.qq; do
    [ -e "$f" ] || continue
    if out="$("$BIN" interp "$f" 2>&1)" && [ "$out" == "$(cat "${f%.qq}.out")" ]; then
        echo "PASS  $f"
        pass=$((pass + 1))
    else
        echo "FAIL  $f"
        echo "$out"
        fail=$((fail + 1))
    fi
done
for f in language/tests/modules/err_*.qq; do
    [ -e "$f" ] || continue
    if "$BIN" check "$f" >/dev/null 2>&1; then
        echo "FAIL  $f (باید خطا می‌داد)"
        fail=$((fail + 1))
    else
        echo "PASS  $f (خطا داد، درست است)"
        pass=$((pass + 1))
    fi
done

# خطای زمان اجرا (فقط مفسر): کد خروج غیرصفر و پیام مورد انتظار در stderr
for f in language/tests/rt_err_interp/*.qq; do
    [ -e "$f" ] || continue
    exp="$(cat "${f%.qq}.err")"
    if out="$("$BIN" interp "$f" 2>&1)"; then
        echo "FAIL  $f (باید خطای زمان اجرا می‌داد)"
        fail=$((fail + 1))
    elif echo "$out" | grep -qF "$exp"; then
        echo "PASS  $f (خطای زمان اجرا درست است)"
        pass=$((pass + 1))
    else
        echo "FAIL  $f"
        echo "$out"
        fail=$((fail + 1))
    fi
done

echo
echo "موفق: $pass   ناموفق: $fail"
[ "$fail" -eq 0 ]

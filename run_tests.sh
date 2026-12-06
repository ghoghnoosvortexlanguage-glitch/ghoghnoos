#!/usr/bin/env bash
set -u
cd "$(dirname "$0")"
[ -x ./bin/ghoghnoos ] || bash scripts/build.sh || { echo "ساخت ناموفق بود"; exit 1; }
BIN="${GH_BIN:-./bin/ghoghnoos}"
pass=0
fail=0

for f in language/tests/ok/*.gh language/tests/grammar/*.gh language/tests/regress/*.gh; do
    [ -e "$f" ] || continue
    exp="${f%.gh}.out"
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

for f in language/tests/err/*.gh; do
    [ -e "$f" ] || continue
    if "$BIN" check "$f" >/dev/null 2>&1; then
        echo "FAIL  $f (باید خطا می‌داد)"
        fail=$((fail + 1))
    else
        echo "PASS  $f (خطا داد، درست است)"
        pass=$((pass + 1))
    fi
done

# ماژول‌ها: language/tests/modules/main.gh با خروجی مورد انتظار، و err_*.gh که باید خطا بدهند
for f in language/tests/modules/main*.gh; do
    [ -e "$f" ] || continue
    if out="$("$BIN" interp "$f" 2>&1)" && [ "$out" == "$(cat "${f%.gh}.out")" ]; then
        echo "PASS  $f"
        pass=$((pass + 1))
    else
        echo "FAIL  $f"
        echo "$out"
        fail=$((fail + 1))
    fi
done
for f in language/tests/modules/err_*.gh; do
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
for f in language/tests/rt_err_interp/*.gh; do
    [ -e "$f" ] || continue
    exp="$(cat "${f%.gh}.err")"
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

# آزمون‌های @test (G213): کد خروج `ghoghnoos test` با .rc و خروجی با .out (اگر باشد)
for rcf in language/tests/attrs/*.rc; do
    [ -e "$rcf" ] || continue
    f="${rcf%.rc}.gh"
    want="$(cat "$rcf")"
    out="$("$BIN" test "$f" 2>&1)"
    rc=$?
    ok=1
    [ "$rc" -eq "$want" ] || ok=0
    [ ! -f "${f%.gh}.out" ] || [ "$out" == "$(cat "${f%.gh}.out")" ] || ok=0
    if [ "$ok" -eq 1 ]; then
        echo "PASS  $f (آزمون @test، کد $rc)"
        pass=$((pass + 1))
    else
        echo "FAIL  $f (آزمون @test؛ کد $rc، انتظار $want)"
        echo "$out"
        fail=$((fail + 1))
    fi
done

# @inline باید صدا زدن‌های تابع را از درخت بیرون بیندازد
inline_ast="$("$BIN" ast language/tests/attrs/inline.gh 2>&1 | tr -d ' \n')"
if echo "$inline_ast" | grep -q 'Call("sq",\|Call("quad",'; then
    echo "FAIL  language/tests/attrs/inline.gh (صدا زدن پس از @inline مانده است)"
    fail=$((fail + 1))
else
    echo "PASS  language/tests/attrs/inline.gh (@inline صدا زدن‌ها را برداشت)"
    pass=$((pass + 1))
fi

echo
echo "موفق: $pass   ناموفق: $fail"
[ "$fail" -eq 0 ]

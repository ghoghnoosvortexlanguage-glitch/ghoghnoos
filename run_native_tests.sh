#!/usr/bin/env bash
set -u
cd "$(dirname "$0")"
BIN="${QQ_BIN:-./bin/ghoghnoos}"
[ -x "$BIN" ] || { echo "باینری ghoghnoos ساخته نشده است"; exit 1; }
TMP="$(mktemp -d)"
pass=0
fail=0
skip=0

for f in language/tests/ok/*.qq language/tests/grammar/*.qq language/tests/regress/*.qq; do
    name="$(basename "${f%.qq}")"
    exp="${f%.qq}.out"
    "$BIN" build --native-only "$f" -o "$TMP/$name" >"$TMP/$name.log" 2>&1
    rc=$?
    if [ $rc -eq 3 ]; then
        echo "SKIP  $f (ویژگی هنوز در backend بومی نیست)"
        skip=$((skip + 1))
        continue
    fi
    if [ $rc -ne 0 ]; then
        echo "FAIL  $f (ساخت ناموفق، کد $rc)"
        cat "$TMP/$name.log"
        fail=$((fail + 1))
        continue
    fi
    out="$("$TMP/$name" 2>&1)"
    erc=$?
    if [ "$out" == "$(cat "$exp")" ]; then
        echo "PASS  $f (native)"
        pass=$((pass + 1))
    else
        echo "FAIL  $f (native، کد خروج $erc)"
        echo "---- خروجی واقعی ----"
        echo "$out"
        echo "---- خروجی مورد انتظار ----"
        cat "$exp"
        fail=$((fail + 1))
    fi
done

# خطای زمان اجرا: پیام کامل (با خط و ترجمه) و کد خروج باید با مفسر یکی باشد
for f in language/tests/rt_err/*.qq language/tests/rt_err_interp/*.qq; do
    name="$(basename "${f%.qq}")"
    iout="$("$BIN" run "$f" 2>&1)"
    irc=$?
    "$BIN" build --native-only "$f" -o "$TMP/$name" >"$TMP/$name.log" 2>&1
    brc=$?
    if [ $brc -ne 0 ]; then
        echo "FAIL  $f (ساخت ناموفق، کد $brc)"
        cat "$TMP/$name.log"
        fail=$((fail + 1))
        continue
    fi
    nout="$("$TMP/$name" 2>&1)"
    nrc=$?
    if [ $irc -eq 1 ] && [ $nrc -eq 1 ] && [ "$iout" == "$nout" ]; then
        echo "PASS  $f (پیام و کد خروج برابر مفسر)"
        pass=$((pass + 1))
    else
        echo "FAIL  $f (مفسر=$irc، بومی=$nrc)"
        echo "  مفسر: $iout"
        echo "  بومی: $nout"
        fail=$((fail + 1))
    fi
done

rm -rf "$TMP"
echo
echo "بومی: موفق $pass   ناموفق $fail   ردشده $skip"
[ "$fail" -eq 0 ]

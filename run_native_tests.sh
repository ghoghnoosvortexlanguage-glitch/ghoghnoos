#!/usr/bin/env bash
set -u
cd "$(dirname "$0")"
BIN=./target/release/qoqnoos
[ -x "$BIN" ] || { echo "باینری qoqnoos ساخته نشده است"; exit 1; }
TMP="$(mktemp -d)"
pass=0
fail=0
skip=0

for f in tests/ok/*.qq; do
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

for f in tests/rt_err/*.qq; do
    name="$(basename "${f%.qq}")"
    "$BIN" run "$f" >/dev/null 2>&1
    irc=$?
    "$BIN" build --native-only "$f" -o "$TMP/$name" >"$TMP/$name.log" 2>&1
    brc=$?
    if [ $brc -ne 0 ]; then
        echo "FAIL  $f (ساخت ناموفق، کد $brc)"
        cat "$TMP/$name.log"
        fail=$((fail + 1))
        continue
    fi
    "$TMP/$name" >/dev/null 2>&1
    nrc=$?
    if [ $irc -eq 1 ] && [ $nrc -eq 1 ]; then
        echo "PASS  $f (هر دو با کد ۱ تمام شدند)"
        pass=$((pass + 1))
    else
        echo "FAIL  $f (مفسر=$irc، بومی=$nrc؛ هر دو باید ۱ باشند)"
        fail=$((fail + 1))
    fi
done

rm -rf "$TMP"
echo
echo "بومی: موفق $pass   ناموفق $fail   ردشده $skip"
[ "$fail" -eq 0 ]

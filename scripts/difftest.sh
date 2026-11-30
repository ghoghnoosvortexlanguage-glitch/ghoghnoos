#!/usr/bin/env bash
# مقایسه‌ی خروجی مفسر و برنامه‌ی بومی برای همه‌ی language/tests/ok
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || { echo "باینری ساخته نشده است"; exit 1; }
same=0
different=0
skipped=0
for f in language/tests/ok/*.qq; do
    [ -e "$f" ] || continue
    name="$(basename "${f%.qq}")"
    exe="/tmp/ghoghnoos_dt_$name"
    i_out="$("$BIN" run "$f" 2>&1)"
    i_rc=$?
    "$BIN" build "$f" -o "$exe" >"/tmp/ghoghnoos_dt_$name.log" 2>&1
    b_rc=$?
    if [ $b_rc -eq 3 ]; then
        echo "SKIP  $f (ویژگی هنوز در backend بومی نیست)"
        skipped=$((skipped + 1))
        continue
    fi
    if [ $b_rc -ne 0 ]; then
        echo "FAIL  $f (ساخت بومی ناموفق، کد $b_rc)"
        cat "/tmp/ghoghnoos_dt_$name.log"
        different=$((different + 1))
        continue
    fi
    n_out="$("$exe" 2>&1)"
    n_rc=$?
    if [ "$i_out" == "$n_out" ] && [ "$i_rc" -eq "$n_rc" ]; then
        echo "SAME  $f"
        same=$((same + 1))
    else
        echo "DIFF  $f (کد خروج مفسر=$i_rc، بومی=$n_rc)"
        diff <(echo "$i_out") <(echo "$n_out") | head -n 20
        different=$((different + 1))
    fi
done
echo
echo "یکسان: $same   متفاوت: $different   ردشده: $skipped"
[ "$different" -eq 0 ]

#!/usr/bin/env bash
# زبان غغنوس — G306: بررسی محدودهٔ اثبات‌شده در کدساز بومی
# حلقهٔ «for i in 0..len(xs)» که پیکره‌اش تابعی صدا نمی‌زند و xs را عوض نمی‌کند، بررسی محدوده لازم ندارد.
# این آزمون: (۱) درستی نتیجه، (۲) ماندن خطای محدوده در کد غیرقابل‌اثبات، (۳) کوچک‌تر شدن کد ماشین با حذف.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
check() { if eval "$2"; then echo "PASS  bounds: $1"; else echo "FAIL  bounds: $1"; rc=1; fi; }

cat > "$TMP/proven.gh" <<'QQ'
var xs: [Int] = []
for i in 0..8:
    xs.push(i * i)
var s = 0
for i in 0..len(xs):
    s += xs[i]
print(s)
QQ
cat > "$TMP/unproven.gh" <<'QQ'
var xs: [Int] = [1, 2, 3]
var n = 5
var s = 0
for i in 0..n:
    s += xs[i]
print(s)
QQ
# پیکره‌ای که تابع صدا می‌زند: بررسی محدوده باید بماند، نتیجه هم درست باشد
cat > "$TMP/call_body.gh" <<'QQ'
var xs: [Int] = [2, 4, 6]
var s = 0
for i in 0..len(xs):
    s += xs[i]
    print(xs[i])
print(s)
QQ
# ده خواندن اثبات‌شده + یک خواندن غیرقابل‌اثبات، برای سنجش اندازه
{
    echo 'var xs: [Int] = []'
    echo 'for i in 0..32:'
    echo '    xs.push(i)'
    echo 'var s = 0'
    for _ in 1 2 3 4 5 6 7 8 9 10; do
        echo 'for i in 0..len(xs):'
        echo '    s += xs[i]'
    done
    echo 'var n = 3'
    echo 'for i in 0..n:'
    echo '    s += xs[i]'
    echo 'print(s)'
} > "$TMP/size.gh"

on_out="$("$BIN" run "$TMP/proven.gh" 2>&1)"; on_rc=$?
check "خواندن اثبات‌شده درست است" '[ "$on_out" = "140" ] && [ '"$on_rc"' -eq 0 ]'

unproven_out="$("$BIN" run "$TMP/unproven.gh" 2>&1)"; unproven_rc=$?
check "کد غیرقابل‌اثبات هنوز خطای محدوده می‌دهد" '[ '"$unproven_rc"' -eq 1 ] && printf "%s" "$unproven_out" | grep -q "بیرون از محدوده"'

call_out="$("$BIN" run "$TMP/call_body.gh" 2>&1)"; call_rc=$?
check "پیکرهٔ دارای فراخوانی درست اجرا می‌شود" '[ '"$call_rc"' -eq 0 ] && [ "$(printf "%s" "$call_out" | tail -1)" = "12" ]'

"$BIN" build "$TMP/size.gh" -o "$TMP/on" >/dev/null 2>&1
GH_NO_BND=1 "$BIN" build "$TMP/size.gh" -o "$TMP/off" >/dev/null 2>&1
on_sz=$(stat -c %s "$TMP/on" 2>/dev/null || echo 0)
off_sz=$(stat -c %s "$TMP/off" 2>/dev/null || echo 0)
check "حذف بررسی‌ها کد ماشین را کوچک می‌کند ($on_sz < $off_sz)" '[ '"$on_sz"' -gt 0 ] && [ '"$off_sz"' -gt 0 ] && [ '"$on_sz"' -lt '"$off_sz"' ]'

check "خروجی دو حالت یکسان است" '[ "$("$TMP/on")" = "$("$TMP/off")" ]'

if [ "$rc" -eq 0 ]; then echo "همه‌چیز سبز است"; else echo "شکست"; fi
exit "$rc"

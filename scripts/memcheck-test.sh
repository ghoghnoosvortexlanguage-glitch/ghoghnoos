#!/usr/bin/env bash
# زبان ققنوس — G309: حالت debug حافظه — پر کردن حافظهٔ آزادشده با 0xDD و شناسایی double free
# (۱) هر چهار حالت تخصیص (عادی، arena، memcheck، هر دو) خروجی یکسان و درست می‌دهند،
# (۲) پرچم‌ها واقعاً به کدساز می‌رسند: بایت‌های خروجی با حالت عادی فرق دارد،
# (۳) در حالت memcheck، فقط همان یک بار حلقهٔ پرکردن (rep stosd) و پرش double free (exit 70) تولید می‌شود
#     و در حالت عادی هیچ‌کدام نیست.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
check() { if eval "$2"; then echo "PASS  memcheck: $1"; else echo "FAIL  memcheck: $1"; rc=1; fi; }

cat > "$TMP/p.gh" <<'QQ'
import gh.mem
struct P:
    x: Int
    tag: Str

var c = cell(5)
var d = c
cell_set(c, 9)
print(cell_get(c), cell_get(d))
var xs: [P] = []
for i in 0..400:
    xs.push(P(x: i, tag: "p" + str(i)))
var s = 0
for p in xs:
    s += p.x
print(len(xs), s, xs[399].tag)
var m: Map[Str, Int] = {}
for i in 0..200:
    m["k" + str(i)] = i * 2
print(len(m), m["k199"])
var big = ""
for i in 0..1000:
    big = big + "xy"
print(len(big))
QQ
want="$(printf "9 5\n400 79800 p399\n200 398\n2000")"

o0="$("$BIN" run "$TMP/p.gh" 2>&1)"; r0=$?
o1="$("$BIN" run "$TMP/p.gh" --arena 2>&1)"; r1=$?
o2="$("$BIN" run "$TMP/p.gh" --memcheck 2>&1)"; r2=$?
o3="$("$BIN" run "$TMP/p.gh" --arena --memcheck 2>&1)"; r3=$?
o4="$(GH_MEMCHECK=1 "$BIN" run "$TMP/p.gh" 2>&1)"; r4=$?
check "چهار حالت یک خروجی درست می‌دهند (و GH_MEMCHECK هم)" '[ '"$r0$r1$r2$r3$r4"' -eq 0 ] && [ "$o0" = "$want" ] && [ "$o1" = "$want" ] && [ "$o2" = "$want" ] && [ "$o3" = "$want" ] && [ "$o4" = "$want" ]'

"$BIN" build "$TMP/p.gh" -o "$TMP/plain" >/dev/null 2>&1
"$BIN" --arena build "$TMP/p.gh" -o "$TMP/arena" >/dev/null 2>&1
"$BIN" --memcheck build "$TMP/p.gh" -o "$TMP/mc" >/dev/null 2>&1
check "پرچم‌ها به کدساز می‌رسند (بایت‌ها فرق دارند)" '! cmp -s "$TMP/plain" "$TMP/arena" && ! cmp -s "$TMP/plain" "$TMP/mc"'

plain_stosd="$({ xxd -p "$TMP/plain" | tr -d "\n"; } | grep -o 'f3ab' | wc -l)"
plain_exit="$({ xxd -p "$TMP/plain" | tr -d "\n"; } | grep -o 'bf46000000' | wc -l)"
mc_stosd="$({ xxd -p "$TMP/mc" | tr -d "\n"; } | grep -o 'f3ab' | wc -l)"
mc_exit="$({ xxd -p "$TMP/mc" | tr -d "\n"; } | grep -o 'bf46000000' | wc -l)"
check "حالت عادی هیچ پرکردن/نگهبانی ندارد" '[ "$plain_stosd" -eq 0 ] && [ "$plain_exit" -eq 0 ]'
check "حالت memcheck یک rep stosd و یک exit 70 دارد" '[ "$mc_stosd" -eq 1 ] && [ "$mc_exit" -eq 1 ]'

check "خروجی memcheck هم با همان کد درست کار می‌کند" '[ "$("$TMP/mc" 2>&1)" = "$want" ]'

if [ "$rc" -eq 0 ]; then echo "همه‌چیز سبز است"; else echo "شکست"; fi
exit "$rc"

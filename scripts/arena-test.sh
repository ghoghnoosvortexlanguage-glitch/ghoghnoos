#!/usr/bin/env bash
# زبان ققنوس — G308: تخصیص‌دهندهٔ arena/bump
# با `--arena` (یا `QQ_ARENA=1`) هر تخصیص از بالا رفتن اشاره‌گر می‌آید و هیچ بلوکی بازپس داده نمی‌شود؛
# پس برنامه باید همان خروجی حالت عادی را بدهد، حافظهٔ زیادی بگیرد و هرگز crash نکند.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
check() { if eval "$2"; then echo "PASS  arena: $1"; else echo "FAIL  arena: $1"; rc=1; fi; }

cat > "$TMP/a.qq" <<'QQ'
struct P:
    x: Int
    tag: Str

fn build(n: Int) -> [P]:
    var out: [P] = []
    for i in 0..n:
        out.push(P(x: i, tag: "p" + str(i)))
    return out

let xs = build(300)
var s = 0
for p in xs:
    s += p.x
print(len(xs), s, xs[299].tag)
var m: Map[Str, Int] = {}
for i in 0..200:
    m["k" + str(i)] = i * 2
print(len(m), m["k199"])
QQ

cat > "$TMP/b.qq" <<'QQ'
var big = ""
for i in 0..2000:
    big = big + "x"
print(len(big))
var xs: [[Int]] = []
for i in 0..300:
    xs.push([i, i + 1, i + 2])
print(len(xs), xs[299][2])
QQ

want_a="$(printf "300 44850 p299\n200 398")"
want_b="$(printf "2000\n300 301")"

def_n="$("$BIN" run "$TMP/a.qq" 2>&1)"; def_rc=$?
arena_n="$("$BIN" run "$TMP/a.qq" --arena 2>&1)"; arena_rc=$?
env_n="$(QQ_ARENA=1 "$BIN" run "$TMP/a.qq" 2>&1)"; env_rc=$?
check "خروجی arena، --arena و QQ_ARENA یکی و درست است" '[ '"$def_rc"' -eq 0 ] && [ '"$arena_rc"' -eq 0 ] && [ '"$env_rc"' -eq 0 ] && [ "$def_n" = "$want_a" ] && [ "$arena_n" = "$want_a" ] && [ "$env_n" = "$want_a" ]'

def_b="$("$BIN" run "$TMP/b.qq" 2>&1)"; defb_rc=$?
arena_b="$("$BIN" run "$TMP/b.qq" --arena 2>&1)"; arenab_rc=$?
check "رشته‌های پیوسته و آرایه‌های تودرتو در arena" '[ '"$defb_rc"' -eq 0 ] && [ '"$arenab_rc"' -eq 0 ] && [ "$def_b" = "$want_b" ] && [ "$arena_b" = "$want_b" ]'

arena_i="$("$BIN" interp "$TMP/a.qq" --arena 2>&1)"; arenai_rc=$?
check "مفسر هم پرچم --arena را می‌پذیرد و همان خروجی را می‌دهد" '[ '"$arenai_rc"' -eq 0 ] && [ "$arena_i" = "$want_a" ]'

if [ "$rc" -eq 0 ]; then echo "همه‌چیز سبز است"; else echo "شکست"; fi
exit "$rc"

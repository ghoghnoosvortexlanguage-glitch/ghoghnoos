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

plain_tag="$({ xxd -p "$TMP/plain" | tr -d "\n"; } | grep -o '4981faa5000000' | wc -l)"
mc_tag="$({ xxd -p "$TMP/mc" | tr -d "\n"; } | grep -o '4981faa5000000' | wc -l)"
check "برچسب حافظه: بررسی 0xA5 فقط در حالت memcheck هست" '[ "$mc_tag" -eq 1 ] && [ "$plain_tag" -eq 0 ]'

check "خروجی memcheck هم با همان کد درست کار می‌کند" '[ "$("$TMP/mc" 2>&1)" = "$want" ]'

if command -v gdb >/dev/null 2>&1 && command -v objdump >/dev/null 2>&1; then
    objdump -D -b binary -m i386:x86-64 --adjust-vma=0x400000 "$TMP/mc" > "$TMP/mc.dis" 2>/dev/null
    tag_addr="$(grep -m1 'cmp    \$0xa5,%r10' "$TMP/mc.dis" | awk '{print $1}' | tr -d ':')"
    if [ -n "$tag_addr" ]; then
        audit="$TMP/audit.log"
        GH_AUDIT_LOG="$audit" gdb -q -batch -ex 'set debuginfod enabled off' \
            -ex "break *0x$tag_addr" -ex run -ex 'set $r10 = 0' -ex 'disable 1' -ex continue \
            --args "$TMP/mc" > "$TMP/gdb.out" 2>&1
        check "برچسب حافظه: دستکاری برچسب با پیام، خروج 134 و رویداد ممیزی memtag رد می‌شود" \
            'grep -q "برچسب حافظهٔ بلوک مخدوش است" "$TMP/gdb.out" && grep -q "0206" "$TMP/gdb.out" && grep -q " memtag " "$audit" && "$BIN" audit-verify "$audit" >/dev/null 2>&1'
    else
        check "برچسب حافظه: کد بررسی 0xA5 پیدا شد" false
    fi
    # S5/S17: گارد پشته (canary) و پشتهٔ سایه — همهٔ بررسی‌های باینری را break می‌کنیم تا
    # نخستین بررسیِ اجراشده گرفته شود و با تغییر یک بیت از مقدار بررسی‌شده رد شود
    awk '{ a[NR]=$0; ad[NR]=$1 } END { for(i=1;i<=NR;i++) if (a[i] ~ /cmp    %rcx,%rdx/ && a[i+1] ~ /jne/) { c=ad[i]; sub(":","",c); if (a[i-1] ~ /mov    -0x[0-9a-f]+\(%rbp\),%rdx/) print "break *0x" c } }' "$TMP/mc.dis" > "$TMP/can.gdb"
    awk '{ a[NR]=$0; ad[NR]=$1 } END { for(i=1;i<=NR;i++) if (a[i] ~ /cmp    %rcx,%rdx/ && a[i+1] ~ /jne/) { c=ad[i]; sub(":","",c); if (a[i-1] ~ /mov    0x8\(%rbp\),%rcx/) print "break *0x" c } }' "$TMP/mc.dis" > "$TMP/shd.gdb"
    if [ -s "$TMP/can.gdb" ] && [ -s "$TMP/shd.gdb" ]; then
        audit="$TMP/audit-can.log"
        GH_AUDIT_LOG="$audit" gdb -q -batch -ex 'set debuginfod enabled off' -x "$TMP/can.gdb" -ex run \
            -ex 'set $rdx = $rdx ^ 1' -ex disable -ex continue --args "$TMP/mc" > "$TMP/gdb-can.out" 2>&1
        check "گارد پشته: دستکاری canary با پیام، خروج 134 و رویداد ممیزی stack_guard رد می‌شود" \
            'grep -q "گارد پشته" "$TMP/gdb-can.out" && grep -q "0206" "$TMP/gdb-can.out" && grep -q " stack_guard " "$audit" && "$BIN" audit-verify "$audit" >/dev/null 2>&1'
        audit="$TMP/audit-shd.log"
        GH_AUDIT_LOG="$audit" gdb -q -batch -ex 'set debuginfod enabled off' -x "$TMP/shd.gdb" -ex run \
            -ex 'set $rdx = $rdx ^ 1' -ex disable -ex continue --args "$TMP/mc" > "$TMP/gdb-shd.out" 2>&1
        check "پشتهٔ سایه: دستکاری نشانی بازگشت با پیام، خروج 134 و رویداد ممیزی shadow_stack رد می‌شود" \
            'grep -q "دستکاری نشانی بازگشت" "$TMP/gdb-shd.out" && grep -q "0206" "$TMP/gdb-shd.out" && grep -q " shadow_stack " "$audit" && "$BIN" audit-verify "$audit" >/dev/null 2>&1'
    else
        check "گارد پشته و پشتهٔ سایه: کد بررسی پیدا شد" false
    fi
fi

if [ "$rc" -eq 0 ]; then echo "همه‌چیز سبز است"; else echo "شکست"; fi
exit "$rc"

#!/usr/bin/env bash
# زبان ققنوس — G307: مالکیت صریح در `qq.mem` (`Box[T]` و `Cell[T]`)
# (۱) هر دو موتور خروجی یکسان می‌دهند، (۲) `unbox` جعبه را مصرف می‌کند و استفادهٔ بعدی خطای کامپایل است،
# (۳) نوشتن از راه پارامتر `inout` در حافظهٔ خود فراخوان می‌نشیند حتی وقتی نسخهٔ دیگری هم وجود دارد
#     (نوشتن روی کپی نمی‌رود و کالی هم چیزی را آزاد نمی‌کند)، (۴) کپیِ `Cell` از `Cell` جدا می‌شود.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
check() { if eval "$2"; then echo "PASS  mem: $1"; else echo "FAIL  mem: $1"; rc=1; fi; }

cat > "$TMP/basic.gh" <<'QQ'
import qq.mem

var b = box(41)
print(unbox(b))
print(peek(box(7)))
var c = cell(5)
print(cell_get(c))
cell_set(c, 9)
print(cell_get(c))
cell_update(c, (n: Int) => n * 2)
print(cell_get(c))
QQ

cat > "$TMP/alias.gh" <<'QQ'
import qq.mem

# c و d ابتدا یک حافظه را شریک‌اند (کپی هنگام نوشتن)؛ نوشتن از راه inout باید در حافظهٔ c بنشیند
var c = cell(1)
var d = c
cell_set(c, 9)
print(cell_get(c), cell_get(d))
var e = c
cell_update(c, (n: Int) => n + 1)
print(cell_get(c), cell_get(e))
QQ

cat > "$TMP/rebind.gh" <<'QQ'
import qq.mem

var b = box("a")
var old = b
rebind(b, "z")
print(peek(b), peek(old))
QQ

cat > "$TMP/moved.gh" <<'QQ'
import qq.mem

var b = box(1)
print(unbox(b))
print(peek(b))
QQ

cat > "$TMP/struct_inout.gh" <<'QQ'
struct P:
    x: Int

fn setit(inout p: P, v: Int):
    p.x = v

var a = P(x: 1)
var b = a
setit(a, 5)
print(a.x, b.x)
QQ

basic_n="$("$BIN" run "$TMP/basic.gh" 2>&1)"; basic_rc=$?
basic_i="$("$BIN" interp "$TMP/basic.gh" 2>&1)"; basic_irc=$?
check "Box/Cell در هر دو موتور یکسان و درست است" '[ '"$basic_rc"' -eq 0 ] && [ '"$basic_irc"' -eq 0 ] && [ "$basic_n" = "$(printf "41\n7\n5\n9\n18")" ] && [ "$basic_n" = "$basic_i" ]'

alias_n="$("$BIN" run "$TMP/alias.gh" 2>&1)"; alias_rc=$?
alias_i="$("$BIN" interp "$TMP/alias.gh" 2>&1)"
check "نوشتن inout در حافظهٔ خود فراخوان می‌نشیند (کپی جدا می‌ماند)" '[ '"$alias_rc"' -eq 0 ] && [ "$alias_n" = "$(printf "9 1\n10 9")" ] && [ "$alias_n" = "$alias_i" ]'

rebind_n="$("$BIN" run "$TMP/rebind.gh" 2>&1)"; rebind_rc=$?
rebind_i="$("$BIN" interp "$TMP/rebind.gh" 2>&1)"
check "rebind فقط جعبهٔ خودش را عوض می‌کند" '[ '"$rebind_rc"' -eq 0 ] && [ "$rebind_n" = "z a" ] && [ "$rebind_n" = "$rebind_i" ]'

moved_out="$("$BIN" run "$TMP/moved.gh" 2>&1)"; moved_rc=$?
if [ "$moved_rc" -eq 1 ] && printf "%s" "$moved_out" | grep -q "دیگر قابل استفاده نیست"; then
    echo "PASS  mem: استفاده پس از unbox خطای کامپایل است"
else
    echo "FAIL  mem: استفاده پس از unbox خطای کامپایل است"; rc=1
fi

struct_n="$("$BIN" run "$TMP/struct_inout.gh" 2>&1)"; struct_rc=$?
struct_i="$("$BIN" interp "$TMP/struct_inout.gh" 2>&1)"
check "inout روی struct با نسخهٔ هم‌زاد درست است" '[ '"$struct_rc"' -eq 0 ] && [ "$struct_n" = "5 1" ] && [ "$struct_n" = "$struct_i" ]'

if [ "$rc" -eq 0 ]; then echo "همه‌چیز سبز است"; else echo "شکست"; fi
exit "$rc"

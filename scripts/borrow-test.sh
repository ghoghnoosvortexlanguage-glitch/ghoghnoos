#!/usr/bin/env bash
# زبان غغنوس — مجوز غغنوس (LICENSE)
# G305 (فاز ۱): قرض «&x» — نگاهی بی‌کپی به یک جای مشخص، بی‌افزایش rc و بی‌انتقال مالکیت.
#   ۱) قرض فقط از جای مشخص (متغیر، فیلد، اندیس) گرفته می‌شود؛ مقدار موقت رد می‌شود.
#   ۲) قرض را نمی‌توان در متغیر نگه داشت و نمی‌توان از تابع برگرداند (قاعدهٔ محلی، بدون lifetime در امضا).
#   ۳) مالک اصلی سالم می‌ماند و در هر دو موتور نتیجه یکی است.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || bash scripts/build.sh >/dev/null || { echo "ساخت ناموفق بود"; exit 1; }
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
rc=0
pass() { echo "PASS  borrow: $1"; }
fail() { echo "FAIL  borrow: $1"; rc=1; }

cat > "$T/arg.gh" <<'QQ'
fn total(items: [Int]) -> Int:
    var s = 0
    for x in items:
        s += x
    return s

var nums: [Int] = []
nums.push(1)
nums.push(2)
print(total(&nums))
print(total(nums))
print(len(nums))
QQ
cat > "$T/struct.gh" <<'QQ'
struct Point:
    x: Int
    y: Int

fn sum2(p: Point) -> Int:
    return p.x + p.y

var p = Point(x: 3, y: 4)
print(sum2(&p))
print(p.x)
QQ
cat > "$T/index.gh" <<'QQ'
fn show(v: Int) -> Int:
    return v

var xs: [Int] = []
xs.push(9)
print(show(&xs[0]))
print(len(xs))
QQ
cat > "$T/temp.gh" <<'QQ'
fn take(s: Str) -> Int:
    return len(s)

print(take(&("a" + "b")))
QQ
cat > "$T/store.gh" <<'QQ'
var nums: [Int] = []
let r = &nums
print(len(r))
QQ
cat > "$T/escape.gh" <<'QQ'
fn peek(nums: [Int]) -> [Int]:
    return &nums
QQ

if out="$("$BIN" run "$T/arg.gh" 2>&1)" && [ "$out" = "3
3
2" ]; then
    pass "قرض به فراخوانی، مالک سالم می‌ماند (مفسر)"
else
    fail "قرض آرگومان (مفسر)"; echo "$out" | tail -5
fi

if "$BIN" build "$T/arg.gh" -o "$T/argbin" >/dev/null 2>&1 && [ "$("$T/argbin")" = "3
3
2" ]; then
    pass "همان نتیجه در کدساز بومی"
else
    fail "قرض آرگومان (بومی)"
fi

if "$BIN" build "$T/struct.gh" -o "$T/stb" >/dev/null 2>&1 && [ "$("$T/stb")" = "7
3" ]; then
    pass "قرض struct و خواندن فیلد پس از آن"
else
    fail "قرض struct"
fi

if out="$("$BIN" run "$T/index.gh" 2>&1)" && [ "$out" = "9
1" ]; then
    pass "قرض اندیس آرایه"
else
    fail "قرض اندیس"; echo "$out" | tail -5
fi

if out="$("$BIN" run "$T/temp.gh" 2>&1)"; then
    fail "قرض از مقدار موقت باید رد شود"
else
    echo "$out" | grep -q 'قرض' && pass "قرض فقط از جای مشخص" || { fail "پیام قرض موقت"; echo "$out"; }
fi

if out="$("$BIN" run "$T/store.gh" 2>&1)"; then
    fail "نگه‌داشتن قرض در متغیر باید رد شود"
else
    echo "$out" | grep -q 'قرض' && pass "قرض را نمی‌توان در متغیر نگه داشت" || { fail "پیام نگه‌داشتن قرض"; echo "$out"; }
fi

if out="$("$BIN" check "$T/escape.gh" 2>&1)"; then
    fail "برگرداندن قرض باید رد شود"
else
    echo "$out" | grep -q 'قرض' && pass "قرض از تابع بیرون نمی‌رود" || { fail "پیام برگرداندن قرض"; echo "$out"; }
fi

if "$BIN" --lang en check "$T/store.gh" 2>&1 | grep -q 'borrow'; then
    pass "پیام قرض در کاتالوگ انگلیسی ترجمه شده است"
else
    fail "ترجمه‌ی پیام قرض"
fi

cat > "$T/slice.gh" <<'QQ'
var xs: [Int] = []
for i in 0..6:
    xs.push(i * 10)

print(len(xs[2..5]))
print(xs[2..5][0])
print(xs[2..5][2])
print(xs[2..=4][1])
print(len(xs[20..30]))
print(len(xs[5..2]))
QQ
cat > "$T/slice_oor.gh" <<'QQ'
var xs: [Int] = []
xs.push(1)
xs.push(2)
print(xs[0..1][1])
QQ
cat > "$T/slice_copy.gh" <<'QQ'
var xs: [Int] = []
xs.push(1)
xs.push(2)
let part = xs[0..2]
xs.push(3)
print(len(part))
print(len(xs))
QQ

if out="$("$BIN" run "$T/slice.gh" 2>&1)" && [ "$out" = "3
20
40
30
0
0" ]; then
    pass "برش در جای خواندن: len و اندیس (مفسر)"
else
    fail "برش خواندنی (مفسر)"; echo "$out" | tail -5
fi

if "$BIN" build "$T/slice.gh" -o "$T/slicebin" >/dev/null 2>&1 && [ "$("$T/slicebin")" = "3
20
40
30
0
0" ]; then
    pass "برش در جای خواندن، بی‌کپی و همان نتیجه (بومی)"
else
    fail "برش خواندنی (بومی)"
fi

if out="$("$BIN" run "$T/slice_oor.gh" 2>&1)"; then
    fail "اندیس بیرون از برش باید رد شود"
else
    echo "$out" | grep -q 'اندیس' && pass "مرز برش هم بررسی می‌شود" || { fail "پیام اندیس بیرون از برش"; echo "$out"; }
fi

if out="$("$BIN" run "$T/slice_copy.gh" 2>&1)" && [ "$out" = "2
3" ]; then
    pass "برشی که در متغیر می‌ماند کپی است، پس رشد پایه را نمی‌بیند"
else
    fail "برش مادی‌شده"; echo "$out" | tail -5
fi

cat > "$T/slice_perf.gh" <<'QQ'
import gh.time

var xs: [Int] = []
for i in 0..1000:
    xs.push(i)

var t0 = mono_us()
var a = 0
for k in 0..50000:
    a += len(xs[1..999])
var t1 = mono_us()
var b = 0
for k in 0..50000:
    let q = xs[1..999]
    b += len(q)
var t2 = mono_us()
print(t1 - t0)
print(t2 - t1)
print(a + b)
QQ

if "$BIN" build "$T/slice_perf.gh" -o "$T/perfbin" >/dev/null 2>&1 && out="$("$T/perfbin" 2>&1)"; then
    fast="$(echo "$out" | sed -n 1p)"
    slow="$(echo "$out" | sed -n 2p)"
    if [ "$fast" -lt $((slow / 20)) ] && [ "$(echo "$out" | sed -n 3p)" = "99800000" ]; then
        pass "برش خواندنی تخصیص نمی‌دهد ($fastµs در برابر ${slow}µs برای کپی)"
    else
        fail "برش خواندنی بی‌تخصیص نیست (fast=$fast slow=$slow)"
    fi
else
    fail "اجرای سنجش برش"
fi

cat > "$T/slice_call.gh" <<'QQ'
fn one() -> Int:
    return 1

var xs: [Int] = []
for i in 0..6:
    xs.push(i * 10)

print(len(xs[one()..4]))
print(xs[one()..4][2])
print(len(xs[1..5]))
QQ

if "$BIN" build "$T/slice_call.gh" -o "$T/callbin" >/dev/null 2>&1 && [ "$("$T/callbin" 2>&1)" = "3
30
4" ]; then
    pass "مرز دارای فراخوانی به مسیر کپی برمی‌گردد و همان نتیجه را می‌دهد"
else
    fail "برش با مرز فراخوانی‌دار"
fi

exit "$rc"

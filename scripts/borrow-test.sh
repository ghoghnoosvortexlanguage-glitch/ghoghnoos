#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE)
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

cat > "$T/arg.qq" <<'QQ'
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
cat > "$T/struct.qq" <<'QQ'
struct Point:
    x: Int
    y: Int

fn sum2(p: Point) -> Int:
    return p.x + p.y

var p = Point(x: 3, y: 4)
print(sum2(&p))
print(p.x)
QQ
cat > "$T/index.qq" <<'QQ'
fn show(v: Int) -> Int:
    return v

var xs: [Int] = []
xs.push(9)
print(show(&xs[0]))
print(len(xs))
QQ
cat > "$T/temp.qq" <<'QQ'
fn take(s: Str) -> Int:
    return len(s)

print(take(&("a" + "b")))
QQ
cat > "$T/store.qq" <<'QQ'
var nums: [Int] = []
let r = &nums
print(len(r))
QQ
cat > "$T/escape.qq" <<'QQ'
fn peek(nums: [Int]) -> [Int]:
    return &nums
QQ

if out="$("$BIN" run "$T/arg.qq" 2>&1)" && [ "$out" = "3
3
2" ]; then
    pass "قرض به فراخوانی، مالک سالم می‌ماند (مفسر)"
else
    fail "قرض آرگومان (مفسر)"; echo "$out" | tail -5
fi

if "$BIN" build "$T/arg.qq" -o "$T/argbin" >/dev/null 2>&1 && [ "$("$T/argbin")" = "3
3
2" ]; then
    pass "همان نتیجه در کدساز بومی"
else
    fail "قرض آرگومان (بومی)"
fi

if "$BIN" build "$T/struct.qq" -o "$T/stb" >/dev/null 2>&1 && [ "$("$T/stb")" = "7
3" ]; then
    pass "قرض struct و خواندن فیلد پس از آن"
else
    fail "قرض struct"
fi

if out="$("$BIN" run "$T/index.qq" 2>&1)" && [ "$out" = "9
1" ]; then
    pass "قرض اندیس آرایه"
else
    fail "قرض اندیس"; echo "$out" | tail -5
fi

if out="$("$BIN" run "$T/temp.qq" 2>&1)"; then
    fail "قرض از مقدار موقت باید رد شود"
else
    echo "$out" | grep -q 'قرض' && pass "قرض فقط از جای مشخص" || { fail "پیام قرض موقت"; echo "$out"; }
fi

if out="$("$BIN" run "$T/store.qq" 2>&1)"; then
    fail "نگه‌داشتن قرض در متغیر باید رد شود"
else
    echo "$out" | grep -q 'قرض' && pass "قرض را نمی‌توان در متغیر نگه داشت" || { fail "پیام نگه‌داشتن قرض"; echo "$out"; }
fi

if out="$("$BIN" check "$T/escape.qq" 2>&1)"; then
    fail "برگرداندن قرض باید رد شود"
else
    echo "$out" | grep -q 'قرض' && pass "قرض از تابع بیرون نمی‌رود" || { fail "پیام برگرداندن قرض"; echo "$out"; }
fi

if "$BIN" --lang en check "$T/store.qq" 2>&1 | grep -q 'borrow'; then
    pass "پیام قرض در کاتالوگ انگلیسی ترجمه شده است"
else
    fail "ترجمه‌ی پیام قرض"
fi

exit "$rc"

#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE)
# G304: قرارداد انتقال مالکیت با `sink` — همان بررسی در زمان کامپایل، در مفسر و در کدساز بومی.
#   ۱) آرگومان sink فقط متغیر می‌پذیرد؛ متن ثابت رد می‌شود.
#   ۲) متغیری که با sink داده شده، بعد از فراخوانی قابل استفاده نیست؛ نسخه گرفتن پیش از فراخوانی مجاز است.
#   ۳) برنامه‌ی درست در هر دو موتور همان خروجی را می‌دهد و پیام خطا ترجمه‌پذیر است.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || bash scripts/build.sh >/dev/null || { echo "ساخت ناموفق بود"; exit 1; }
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
rc=0

pass() { echo "PASS  params: $1"; }
fail() { echo "FAIL  params: $1"; rc=1; }

cat > "$T/ok.qq" <<'QQ'
fn consume(sink a: Str) -> Str:
    return a

let a = "hello"
let copy = a + ""
let b = consume(a)
print(b)
print(copy)
QQ
cat > "$T/use_after.qq" <<'QQ'
fn consume(sink a: Str) -> Str:
    return a

let a = "hello"
let b = consume(a)
print(a)
QQ
cat > "$T/not_var.qq" <<'QQ'
fn consume(sink a: Str) -> Str:
    return a

print(consume("literal"))
QQ
cat > "$T/scope.qq" <<'QQ'
fn consume(sink a: Str) -> Str:
    return a

fn other() -> Str:
    let a = "safe"
    return a

let a = "x"
let b = consume(a)
print(other())
print(b)
QQ
cat > "$T/inout_ok.qq" <<'QQ'
fn bump(inout n: Int):
    n = n + 1

fn shout(inout s: Str):
    s = s + "!"

var x = 41
bump(x)
print(x)
var t = "hi"
shout(t)
print(t)
QQ
cat > "$T/inout_let.qq" <<'QQ'
fn bump(inout n: Int):
    n = n + 1

let x = 41
bump(x)
QQ
cat > "$T/inout_lit.qq" <<'QQ'
fn bump(inout n: Int):
    n = n + 1

bump(1)
QQ

if out="$("$BIN" run "$T/ok.qq" 2>&1)" && [ "$out" = "hello
hello" ]; then
    pass "مصرف مالکیت با sink و نسخه‌گیری پیش از فراخوانی (مفسر)"
else
    fail "sink در برنامه‌ی درست (مفسر)"
    echo "$out" | tail -5
fi

if "$BIN" build "$T/ok.qq" -o "$T/okbin" >/dev/null 2>&1 && [ "$("$T/okbin")" = "hello
hello" ]; then
    pass "همان برنامه در کدساز بومی برابر مفسر"
else
    fail "sink در برنامه‌ی درست (بومی)"
fi

if out="$("$BIN" run "$T/use_after.qq" 2>&1)"; then
    fail "استفاده پس از sink باید خطا بدهد (مفسر)"
else
    echo "$out" | grep -q 'sink' && pass "استفاده پس از sink در زمان کامپایل رد می‌شود" || { fail "پیام استفاده پس از sink"; echo "$out"; }
fi

if "$BIN" build "$T/use_after.qq" -o "$T/uabin" >/dev/null 2>&1; then
    fail "استفاده پس از sink باید در کدساز بومی هم رد شود"
else
    pass "همان خطا در مسیر بومی"
fi

if out="$("$BIN" run "$T/not_var.qq" 2>&1)"; then
    fail "آرگومان غیرمتغیر برای sink باید خطا بدهد"
else
    echo "$out" | grep -q 'sink' && pass "آرگومان sink باید متغیر باشد" || { fail "پیام آرگومان غیرمتغیر"; echo "$out"; }
fi

if out="$("$BIN" run "$T/scope.qq" 2>&1)" && [ "$out" = "safe
x" ]; then
    pass "دامنه‌ها جدا هستند: sink در یک دامنه دامنه‌ی دیگر را خراب نمی‌کند"
else
    fail "جدایی دامنه‌ها"
    echo "$out" | tail -5
fi

if "$BIN" --lang en check "$T/use_after.qq" 2>&1 | grep -q 'ownership\|sink'; then
    pass "پیام در کاتالوگ انگلیسی هم ترجمه شده است"
else
    fail "ترجمه‌ی پیام sink"
fi

if out="$("$BIN" run "$T/inout_ok.qq" 2>&1)" && [ "$out" = "42
hi!" ]; then
    pass "inout: مقدار تازه به متغیر فراخوان برمی‌گردد (مفسر)"
else
    fail "inout در برنامه‌ی درست (مفسر)"
    echo "$out" | tail -5
fi

if "$BIN" build "$T/inout_ok.qq" -o "$T/inoutbin" >/dev/null 2>&1 && [ "$("$T/inoutbin")" = "42
hi!" ]; then
    pass "inout: همان نتیجه در کدساز بومی"
else
    fail "inout (بومی)"
fi

if "$BIN" run "$T/inout_let.qq" >/dev/null 2>&1; then
    fail "inout روی متغیر تغییرناپذیر باید خطا بدهد"
else
    pass "inout فقط متغیر (var) می‌پذیرد"
fi

if out="$("$BIN" run "$T/inout_lit.qq" 2>&1)"; then
    fail "آرگومان غیرمتغیر برای inout باید خطا بدهد"
else
    echo "$out" | grep -q 'inout' && pass "آرگومان inout باید متغیر باشد" || { fail "پیام آرگومان inout"; echo "$out"; }
fi

if "$BIN" --lang de check "$T/inout_lit.qq" 2>&1 | grep -q 'inout'; then
    pass "پیام inout در کاتالوگ آلمانی هم ترجمه شده است"
else
    fail "ترجمه‌ی پیام inout"
fi

exit "$rc"

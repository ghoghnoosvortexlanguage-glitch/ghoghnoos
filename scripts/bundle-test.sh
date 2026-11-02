#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). تست بسته‌ی خودبسنده (D-056):
# هر برنامه‌ی tests/ok که بومی کامل نمی‌شود با build بسته می‌شود و خروجی‌اش باید با مفسر یکی باشد؛
# بسته از پوشه‌ی دیگری اجرا می‌شود تا وابستگی به فایل منبع نداشته باشد.
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/target/release/qoqnoos"
TMP="$(mktemp -d)"
pass=0
fail=0
check() { # name expected-file program [args]
    local name="$1" exp="$2" exe="$TMP/$1"
    shift 2
    out="$(cd "$TMP" && "$exe" "$@" 2>&1)"
    if [ "$out" == "$(cat "$exp")" ]; then
        pass=$((pass + 1))
    else
        echo "FAIL  $name (بسته)"; echo "$out" | head -5
        fail=$((fail + 1))
    fi
    rm -f "$exe"
}
for f in tests/ok/*.qq; do
    name="$(basename "${f%.qq}")"
    "$BIN" build --native-only "$f" -o "$TMP/n" >/dev/null 2>&1
    [ $? -eq 3 ] || continue
    if ! "$BIN" build "$f" -o "$TMP/$name" >/dev/null 2>&1; then
        echo "FAIL  $f (ساخت بسته)"; fail=$((fail + 1)); continue
    fi
    check "$name" "${f%.qq}.out"
done
# برنامه‌ی چندپیمانه‌ای
"$BIN" build tests/modules/main.qq -o "$TMP/modules" >/dev/null 2>&1 && check modules tests/modules/main.out
# --bundle روی برنامه‌ی ساده
"$BIN" build --bundle tests/ok/hello.qq -o "$TMP/hello_b" >/dev/null 2>&1 && check hello_b tests/ok/hello.out
# خطای زمان اجرا: پیام و کد خروج برابر مفسر
for f in tests/rt_err_interp/*.qq; do
    name="$(basename "${f%.qq}")"
    "$BIN" build "$f" -o "$TMP/$name" >/dev/null 2>&1
    out="$(cd "$TMP" && "./$name" 2>&1)"; rc=$?
    if [ $rc -eq 1 ] && echo "$out" | grep -qF "$(cat "${f%.qq}.err")"; then
        pass=$((pass + 1))
    else
        echo "FAIL  $f (بسته، کد $rc)"; fail=$((fail + 1))
    fi
    rm -f "$TMP/$name"
done
# --native-only باید روی برنامه‌ی غیربومی با کد ۳ شکست بخورد
"$BIN" build --native-only tests/bundle/float_str.qq -o "$TMP/x" >/dev/null 2>&1
if [ $? -eq 3 ]; then pass=$((pass + 1)); else echo "FAIL  --native-only"; fail=$((fail + 1)); fi
# محیط ققنوس (بزرگ‌ترین برنامه) به‌صورت یک فایل اجرایی: تصویرش باید با مفسر بایت‌به‌بایت یکی باشد
mkdir -p "$TMP/proj"
printf 'print("hi")\n' > "$TMP/proj/a.qq"
"$BIN" build ide/main.qq -o "$TMP/ide" >/dev/null 2>&1
QQ_EVENTS="" "$BIN" run ide/main.qq "$TMP/proj" --snapshot "$TMP/r.png" >/dev/null 2>&1
(cd / && QQ_EVENTS="" "$TMP/ide" "$TMP/proj" --snapshot "$TMP/b.png" >/dev/null 2>&1)
if [ -s "$TMP/r.png" ] && cmp -s "$TMP/r.png" "$TMP/b.png"; then pass=$((pass + 1)); else echo "FAIL  ide bundle"; fail=$((fail + 1)); fi
rm -rf "$TMP"
echo "بسته: موفق $pass   ناموفق $fail"
[ "$fail" -eq 0 ]

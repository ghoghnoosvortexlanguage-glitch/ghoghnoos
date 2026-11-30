#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). کامپایلر ققنوس (language/compiler/، نوشته‌شده با خود ققنوس) بعد از کنار رفتن بذر Rust (D-065):
#   - رمزگذار دستورها و نویسنده‌ی ELF در هر سه حالت (مفسر، بومی، مفسرِ درون کامپایلر) بایت‌به‌بایت برابر مرجع
#     language/tests/selfhost/asm_expected.txt (مرجع از بذر Rust گرفته شد)
#   - هر برنامه‌ی آزمون، ابزارها، محیط ققنوس و خود کامپایلر بومی ساخته می‌شوند
#   - کامپایلر ساخته‌شده با خودش همان کامپایلر است (نقطه‌ی ثابت؛ scripts/build.sh هم هر بار بررسی می‌کند)
# توکن‌ها، درخت نحو و پیام‌های خطا: scripts/golden.sh
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/bin/ghoghnoos"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
"$BIN" build language/compiler/asm_script.qq -o "$TMP/asms" > /dev/null 2>&1 || { echo "FAIL  selfhost asm: ساخت"; rc=1; }
for runner in "$BIN run language/compiler/asm_script.qq" "$TMP/asms"; do
    if [ "$($runner language/tests/selfhost/asm_script.txt 2>&1)" == "$(cat language/tests/selfhost/asm_expected.txt)" ]; then
        echo "selfhost asm/elf ($(basename "${runner%% *}")): بایت‌ها برابر مرجع"
    else
        echo "FAIL  selfhost asm/elf: $runner"; rc=1
    fi
done
# `run` (کد ماشین، با کش) و `interp` (مفسر) روی همه‌ی آزمون‌ها همان خروجی، پیام خطا و کد خروج را می‌دهند (D-070)
same=0
for f in language/tests/ok/*.qq language/tests/regress/*.qq language/tests/rt_err/*.qq language/tests/rt_err_interp/*.qq language/tests/modules/main.qq; do
    for mode in "" "--lang en"; do
        a="$("$BIN" $mode run "$f" 2>&1 | od -An -c; echo "rc=${PIPESTATUS[0]}")"
        b="$("$BIN" $mode interp "$f" 2>&1 | od -An -c; echo "rc=${PIPESTATUS[0]}")"
        if [ "$a" == "$b" ]; then same=$((same + 1)); else echo "FAIL  run != interp $mode: $f"; rc=1; fi
    done
done
echo "selfhost run = interp: $same اجرا"
# جدول‌های Unicode از پیش حساب‌شده (D-068) باید با محاسبه‌ی دوباره از توابع خود زبان یکی باشند
if "$BIN" unicode-tables | cmp -s - language/compiler/unicode_tables.txt; then
    echo "selfhost unicode_tables.txt: برابر محاسبه"
else
    echo "FAIL  selfhost unicode_tables.txt با «ghoghnoos unicode-tables» یکی نیست"; rc=1
fi
for mode in "" "--lang en"; do
    n=0
    for f in language/tests/ok/*.qq language/tests/regress/*.qq language/tests/rt_err/*.qq language/tests/rt_err_interp/*.qq language/tests/bundle/*.qq language/tests/modules/main.qq \
        language/tests/native_gfx/*.qq language/tests/native_sys/*.qq language/tools/*.qq ide/main.qq; do
        if "$BIN" $mode build "$f" -o "$TMP/a.bin" > /dev/null 2>&1 && [ -x "$TMP/a.bin" ]; then n=$((n + 1)); else echo "FAIL  build $mode $f"; rc=1; fi
        rm -f "$TMP/a.bin"
    done
    echo "selfhost $mode build: $n برنامه بومی ساخته شد"
done
"$BIN" build language/compiler/qq.qq -o "$TMP/q1" > /dev/null 2>&1
"$TMP/q1" build language/compiler/qq.qq -o "$TMP/q2" > /dev/null 2>&1
if cmp -s "$BIN" "$TMP/q1" && cmp -s "$TMP/q1" "$TMP/q2"; then
    echo "selfhost bootstrap: bin/ghoghnoos = ساخته‌ی خودش = نسل بعد"
else
    echo "FAIL  selfhost bootstrap"; rc=1
fi
exit $rc

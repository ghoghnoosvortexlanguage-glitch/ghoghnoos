#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). کامپایلر خودمیزبان (selfhost/، به خود ققنوس) در برابر بذر Rust، مرحله‌به‌مرحله.
# مرحله‌ی ۱: lexer (tokens)؛ ۲: parser (parse)؛ ۳: بررسی نوع با ماژول‌ها (check، به فارسی، انگلیسی و قالب --diag=lines)؛ ۴: مفسر (run)؛
# خروجی و پیام‌های خطا روی همه‌ی فایل‌های .qq مخزن باید برابر بذر باشد.
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/target/release/qoqnoos"
TMP="$(mktemp -d)"
rc=0
"$BIN" build --native-only selfhost/qq.qq -o "$TMP/qq" > "$TMP/b.log" 2>&1 || { echo "FAIL  selfhost: ساخت"; cat "$TMP/b.log"; exit 1; }
# جدول امضای توابع داخلی باید با بذر یکی باشد
if [ "$("$BIN" builtins-sig)" != "$(sed -n 's/^        "\(.*\)",\{0,1\}$/\1/p' selfhost/builtins.qq)" ]; then
    echo "FAIL  selfhost/builtins.qq با «qoqnoos builtins-sig» هم‌خوان نیست"; rc=1
fi
# مرحله‌ی ۵ (کدساز بومی): رمزگذار دستورها و نویسنده‌ی ELF به ققنوس، بایت‌به‌بایت برابر src/asm.rs و src/elf.rs
# (همان اسکریپت را آزمون Rust بذر هم اجرا می‌کند و با asm_expected.txt مقایسه می‌کند)
"$BIN" build --native-only selfhost/asm_script.qq -o "$TMP/asms" > "$TMP/b2.log" 2>&1 || { echo "FAIL  selfhost asm: ساخت"; cat "$TMP/b2.log"; rc=1; }
for runner in "$BIN run selfhost/asm_script.qq" "$TMP/asms" "$TMP/qq run selfhost/asm_script.qq"; do
    if [ "$($runner tests/selfhost/asm_script.txt 2>&1)" == "$(cat tests/selfhost/asm_expected.txt)" ]; then
        echo "selfhost asm/elf ($(basename "${runner%% *}")): بایت‌ها برابر بذر"
    else
        echo "FAIL  selfhost asm/elf: $runner"; rc=1
    fi
done
for stage in tokens parse check "--lang en check" "--lang ja --diag=lines check"; do
    same=0
    for f in $(find tests ide tools selfhost src/codegen -name "*.qq" | sort); do
        a="$("$BIN" $stage "$f" 2>&1; echo "rc=$?")"
        b="$("$TMP/qq" $stage "$f" 2>&1; echo "rc=$?")"
        if [ "$a" == "$b" ]; then same=$((same + 1)); else echo "FAIL  selfhost $stage: $f"; rc=1; fi
    done
    echo "selfhost $stage: $same فایل با خروجی یکسان"
done
# مرحله‌ی ۴: مفسر — خروجی، خطای زمان اجرا (فارسی و انگلیسی) و کد خروج برابر بذر.
for mode in "" "--lang en"; do
    same=0
    for f in tests/ok/*.qq tests/regress/*.qq tests/rt_err/*.qq tests/rt_err_interp/*.qq tests/modules/main.qq; do
        a="$(timeout 120 "$BIN" $mode run "$f" 2>&1; echo "rc=$?")"
        b="$(timeout 120 "$TMP/qq" $mode run "$f" 2>&1; echo "rc=$?")"
        if [ "$a" == "$b" ]; then same=$((same + 1)); else echo "FAIL  selfhost $mode run: $f"; rc=1; fi
    done
    echo "selfhost $mode run: $same برنامه با خروجی یکسان"
done
# مرحله‌ی ۵: کدساز بومی به ققنوس — فایل اجرایی هر برنامه بایت‌به‌بایت برابر بذر (فارسی و انگلیسی: پیام خطاهای زمان اجرا
# هنگام ساخت ترجمه می‌شوند)؛ مرحله‌ی ۶: کامپایلر خودمیزبان خودش را می‌سازد و حاصل با ساخته‌ی بذر یکی است
for mode in "" "--lang en"; do
    same=0
    for f in tests/ok/*.qq tests/regress/*.qq tests/rt_err/*.qq tests/rt_err_interp/*.qq tests/bundle/*.qq tests/modules/main.qq \
        tests/native_gfx/*.qq tests/native_sys/*.qq tools/*.qq ide/main.qq; do
        "$BIN" $mode build --native-only "$f" -o "$TMP/seed.bin" > /dev/null 2>&1; r1=$?
        timeout 600 "$TMP/qq" $mode build "$f" -o "$TMP/self.bin" > /dev/null 2>&1; r2=$?
        if [ $r1 -eq $r2 ] && cmp -s "$TMP/seed.bin" "$TMP/self.bin"; then same=$((same + 1)); else echo "FAIL  selfhost $mode build: $f"; rc=1; fi
        rm -f "$TMP/seed.bin" "$TMP/self.bin"
    done
    echo "selfhost $mode build: $same فایل اجرایی بایت‌به‌بایت برابر بذر"
done
"$TMP/qq" build selfhost/qq.qq -o "$TMP/qq2" > /dev/null 2>&1
"$TMP/qq2" build selfhost/qq.qq -o "$TMP/qq3" > /dev/null 2>&1
if cmp -s "$TMP/qq" "$TMP/qq2" && cmp -s "$TMP/qq2" "$TMP/qq3"; then
    echo "selfhost bootstrap: qq (بذر) = qq2 (ساخته‌ی qq) = qq3 (ساخته‌ی qq2)"
else
    echo "FAIL  selfhost bootstrap"; rc=1
fi
rm -rf "$TMP"
exit $rc

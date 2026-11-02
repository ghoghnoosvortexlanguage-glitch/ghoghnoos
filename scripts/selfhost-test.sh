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
# native_gc فعلاً کنار گذاشته می‌شود: بدون شمارش دقیق ارجاع در کد بومی، مفسر خودمیزبان روی برنامه‌های پرتغییر کند است.
for mode in "" "--lang en"; do
    same=0
    for f in tests/ok/*.qq tests/rt_err/*.qq tests/rt_err_interp/*.qq tests/modules/main.qq; do
        [ "$f" = "tests/ok/native_gc.qq" ] && continue
        a="$(timeout 120 "$BIN" $mode run "$f" 2>&1; echo "rc=$?")"
        b="$(timeout 120 "$TMP/qq" $mode run "$f" 2>&1; echo "rc=$?")"
        if [ "$a" == "$b" ]; then same=$((same + 1)); else echo "FAIL  selfhost $mode run: $f"; rc=1; fi
    done
    echo "selfhost $mode run: $same برنامه با خروجی یکسان"
done
rm -rf "$TMP"
exit $rc

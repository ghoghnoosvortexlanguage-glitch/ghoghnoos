#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). کامپایلر خودمیزبان (selfhost/، به خود ققنوس) در برابر بذر Rust، مرحله‌به‌مرحله.
# مرحله‌ی ۱: lexer — توکن‌ها؛ مرحله‌ی ۲: parser — درخت نحو؛ با پیام‌های خطا، روی همه‌ی فایل‌های .qq مخزن.
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/target/release/qoqnoos"
TMP="$(mktemp -d)"
rc=0
"$BIN" build --native-only selfhost/qq.qq -o "$TMP/qq" > "$TMP/b.log" 2>&1 || { echo "FAIL  selfhost: ساخت"; cat "$TMP/b.log"; exit 1; }
for stage in tokens parse; do
    same=0
    for f in $(find tests ide tools selfhost src/codegen -name "*.qq" | sort); do
        a="$("$BIN" $stage "$f" 2>&1; echo "rc=$?")"
        b="$("$TMP/qq" $stage "$f" 2>&1; echo "rc=$?")"
        if [ "$a" == "$b" ]; then same=$((same + 1)); else echo "FAIL  selfhost $stage: $f"; rc=1; fi
    done
    echo "selfhost $stage: $same فایل با خروجی یکسان"
done
rm -rf "$TMP"
exit $rc

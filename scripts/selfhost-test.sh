#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). کامپایلر خودمیزبان (selfhost/، به خود ققنوس) در برابر بذر Rust، مرحله‌به‌مرحله.
# مرحله‌ی ۱: lexer — توکن‌ها و پیام‌های خطا روی همه‌ی فایل‌های .qq مخزن باید یکی باشد.
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/target/release/qoqnoos"
TMP="$(mktemp -d)"
rc=0
"$BIN" build --native-only selfhost/qq.qq -o "$TMP/qq" > "$TMP/b.log" 2>&1 || { echo "FAIL  selfhost: ساخت"; cat "$TMP/b.log"; exit 1; }
same=0
for f in $(find tests ide tools selfhost src/codegen -name "*.qq" | sort); do
    a="$("$BIN" tokens "$f" 2>&1; echo "rc=$?")"
    b="$("$TMP/qq" tokens "$f" 2>&1; echo "rc=$?")"
    if [ "$a" == "$b" ]; then same=$((same + 1)); else echo "FAIL  selfhost lexer: $f"; rc=1; fi
done
echo "selfhost lexer: $same فایل با توکن‌های یکسان"
rm -rf "$TMP"
exit $rc

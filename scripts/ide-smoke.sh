#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE)
# آزمون دود محیط ققنوس: بدون پنجره، با رویدادهای اسکریپتی؛ تصویر و رفتار بررسی می‌شود.
set -u
cd "$(dirname "$0")/.."
BIN=./target/release/qoqnoos
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
cp -r ide/sample "$TMP/proj"
rc=0
check() { if eval "$2"; then echo "PASS  ide: $1"; else echo "FAIL  ide: $1"; rc=1; fi; }

out="$("$BIN" run ide/main.qq "$TMP/proj" --snapshot "$TMP/a.png" 2>&1)"
check "رسم اولیه و ذخیره‌ی تصویر" '[ -s "$TMP/a.png" ] && echo "$out" | grep -q "تصویر ذخیره شد"'
check "اندازه‌ی تصویر 1440x880" '[ "$(od -An -tu1 -j16 -N8 "$TMP/a.png" | tr -s " ")" = " 0 0 5 160 0 0 3 112" ]'

# تایپ در ویرایشگر و ذخیره با Ctrl+S
QQ_EVENTS="key:End:-;char:#;char:b;key:s:ctrl" "$BIN" run ide/main.qq "$TMP/proj" --snapshot "$TMP/b.png" >/dev/null 2>&1
check "تایپ و ذخیره" 'head -1 "$TMP/proj/src/hello.qq" | grep -q "language#b$"'

# ساخت فایل جدید با Ctrl+N
QQ_EVENTS="key:n:ctrl" "$BIN" run ide/main.qq "$TMP/proj" --snapshot "$TMP/c.png" >/dev/null 2>&1
check "فایل جدید" '[ -f "$TMP/proj/src/program_1.qq" ]'

# ساخت فایل اجرایی بومی (Ctrl+B) و اجرای آن
QQ_EVENTS="key:b:ctrl" "$BIN" run ide/main.qq "$TMP/proj" --snapshot "$TMP/d.png" >/dev/null 2>&1
check "ساخت بومی از محیط" '[ -x "$TMP/proj/build/hello" ] && "$TMP/proj/build/hello" | grep -q "سلام جهان"'
exit $rc

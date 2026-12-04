#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون مرزبندی و نرمال‌سازی متن یونیکد (G805) با فایل‌های رسمی UCD 18.0.0: GraphemeBreakTest،
# WordBreakTest، SentenceBreakTest و NormalizationTest. مفسر و کد بومی باید هر چهار را کامل
# بگذرانند و خروجی‌شان برابر باشد.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
rc=0

native="$("$BIN" run language/tools/unicode_check.qq 2>&1)"
st="$?"
if [ "$st" -ne 0 ] || echo "$native" | grep -q '^FAIL'; then
    echo "FAIL  unicode (بومی)"; echo "$native"; rc=1
else
    echo "$native" | grep '^PASS'
fi

interp="$("$BIN" interp language/tools/unicode_check.qq 2>&1)"
if [ "$native" == "$interp" ]; then
    echo "PASS  unicode: مفسر = بومی"
else
    echo "FAIL  unicode: خروجی مفسر و بومی یکی نیست"; diff <(echo "$native") <(echo "$interp") | head -20; rc=1
fi
exit $rc

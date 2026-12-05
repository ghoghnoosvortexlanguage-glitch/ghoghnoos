#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون مرزبندی، نرمال‌سازی و دوسویه‌نویسی متن یونیکد (G805) با فایل‌های رسمی UCD 18.0.0:
# GraphemeBreakTest، WordBreakTest، SentenceBreakTest، NormalizationTest، BidiTest و
# BidiCharacterTest.
# کد بومی هر شش فایل را کامل می‌گذراند. مفسر همان برنامه را با QQ_BIDI_LIMIT اجرا می‌کند (چند هزار
# مورد اول فایل‌های دوسویه، از ۸۶۱٬۹۴۸ مورد) چون اجرای کامل در مفسر ساعت‌ها طول می‌کشد؛ خروجی‌اش با
# اجرای بومیِ همان محدودیت سنجیده می‌شود تا برابری دو موتور روی همان نمونه ثابت شود.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
rc=0
INTERP_BIDI_LIMIT=4000

native="$("$BIN" run language/tools/unicode_check.gh 2>&1)"
st="$?"
if [ "$st" -ne 0 ] || echo "$native" | grep -q '^FAIL'; then
    echo "FAIL  unicode (بومی)"; echo "$native"; rc=1
else
    echo "$native" | grep '^PASS'
fi

sample="$(
    QQ_BIDI_LIMIT=$INTERP_BIDI_LIMIT "$BIN" run language/tools/unicode_check.gh 2>&1
)"
interp="$(
    QQ_BIDI_LIMIT=$INTERP_BIDI_LIMIT "$BIN" interp language/tools/unicode_check.gh 2>&1
)"
if [ "$sample" == "$interp" ]; then
    echo "PASS  unicode: مفسر = بومی (دوسویه: $INTERP_BIDI_LIMIT مورد اول)"
else
    echo "FAIL  unicode: خروجی مفسر و بومی یکی نیست"; diff <(echo "$sample") <(echo "$interp") | head -20; rc=1
fi
exit $rc

#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). توابع سیستم/پرونده در کد بومی در برابر مفسر (هر کدام در پوشه‌ی تازه‌ی خودش).
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/bin/ghoghnoos"
TMP="$(mktemp -d)"
rc=0
for lang in fa en; do
    mkdir -p "$TMP/$lang/i" "$TMP/$lang/n"
    QQ_TEST_VAR=val "$BIN" --lang $lang run language/tests/native_sys/sys.qq "$TMP/$lang/i" extra > "$TMP/$lang/i.out" 2>&1
    irc=$?
    "$BIN" --lang $lang build --native-only language/tests/native_sys/sys.qq -o "$TMP/$lang/sys" > /dev/null 2>&1 || { echo "FAIL  sys ($lang): build"; rc=1; continue; }
    QQ_TEST_VAR=val "$TMP/$lang/sys" "$TMP/$lang/n" extra > "$TMP/$lang/n.out" 2>&1
    nrc=$?
    sed -i "s#$TMP/$lang/i#ROOT#g" "$TMP/$lang/i.out"
    sed -i "s#$TMP/$lang/n#ROOT#g" "$TMP/$lang/n.out"
    if [ $irc -eq $nrc ] && cmp -s "$TMP/$lang/i.out" "$TMP/$lang/n.out" && cmp -s "$TMP/$lang/i/z/d1.zip" "$TMP/$lang/n/z/d1.zip"; then
        echo "PASS  sys ($lang): خروجی، کد خروج و بایت‌های zip برابر مفسر"
    else
        echo "FAIL  sys ($lang): مفسر=$irc بومی=$nrc"
        diff "$TMP/$lang/i.out" "$TMP/$lang/n.out" | head -10
        rc=1
    fi
done
rm -rf "$TMP"
exit $rc

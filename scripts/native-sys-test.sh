#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). توابع سیستم/پرونده در کد بومی در برابر مفسر (هر کدام در پوشه‌ی تازه‌ی خودش).
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/bin/ghoghnoos"
TMP="$(mktemp -d)"
rc=0
for tf in language/tests/native_sys/*.gh; do
    name="$(basename "$tf" .gh)"
    for lang in fa en; do
        mkdir -p "$TMP/$lang/$name/i" "$TMP/$lang/$name/n"
        GH_TEST_VAR=val "$BIN" --lang $lang run "$tf" "$TMP/$lang/$name/i" extra > "$TMP/$lang/$name/i.out" 2>&1
        irc=$?
        "$BIN" --lang $lang build --native-only "$tf" -o "$TMP/$lang/$name/bin" > /dev/null 2>&1 || { echo "FAIL  $name ($lang): build"; rc=1; continue; }
        GH_TEST_VAR=val "$TMP/$lang/$name/bin" "$TMP/$lang/$name/n" extra > "$TMP/$lang/$name/n.out" 2>&1
        nrc=$?
        sed -i "s#$TMP/$lang/$name/i#ROOT#g" "$TMP/$lang/$name/i.out"
        sed -i "s#$TMP/$lang/$name/n#ROOT#g" "$TMP/$lang/$name/n.out"
        same=1
        if [ "$name" = sys ] && ! cmp -s "$TMP/$lang/$name/i/z/d1.zip" "$TMP/$lang/$name/n/z/d1.zip"; then
            same=0
        fi
        if [ $irc -eq $nrc ] && [ "$irc" != 139 ] && [ "$irc" != 134 ] && [ -s "$TMP/$lang/$name/i.out" ] && cmp -s "$TMP/$lang/$name/i.out" "$TMP/$lang/$name/n.out" && [ $same -eq 1 ]; then
            echo "PASS  $name ($lang): خروجی و کد خروج برابر مفسر"
        else
            echo "FAIL  $name ($lang): مفسر=$irc بومی=$nrc"
            diff "$TMP/$lang/$name/i.out" "$TMP/$lang/$name/n.out" | head -10
            rc=1
        fi
    done
done
rm -rf "$TMP"
exit $rc

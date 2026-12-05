#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). گرافیک بومی (prelude به ققنوس) در برابر مفسر: خروجی و بایت‌های PNG باید یکی باشد.
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/bin/ghoghnoos"
TMP="$(mktemp -d)"
rc=0
for f in language/tests/native_gfx/*.gh; do
    name="$(basename "${f%.gh}")"
    mkdir -p "$TMP/$name/i" "$TMP/$name/n"
    "$BIN" run "$f" "$TMP/$name/i/a.png" "$TMP/$name/i/b.png" > "$TMP/$name/i.out" 2>&1
    irc=$?
    if ! "$BIN" build --native-only "$f" -o "$TMP/$name/bin" > "$TMP/$name/build.log" 2>&1; then
        echo "FAIL  gfx $name: ساخت"; cat "$TMP/$name/build.log"; rc=1; continue
    fi
    "$TMP/$name/bin" "$TMP/$name/n/a.png" "$TMP/$name/n/b.png" > "$TMP/$name/n.out" 2>&1
    nrc=$?
    same=1
    for p in a b; do
        if [ -e "$TMP/$name/i/$p.png" ] && ! cmp -s "$TMP/$name/i/$p.png" "$TMP/$name/n/$p.png"; then same=0; fi
    done
    if [ $irc -eq $nrc ] && cmp -s "$TMP/$name/i.out" "$TMP/$name/n.out" && [ $same -eq 1 ]; then
        echo "PASS  gfx $name: خروجی و بایت‌های PNG برابر مفسر"
    else
        echo "FAIL  gfx $name (مفسر=$irc بومی=$nrc، PNG برابر=$same)"; rc=1
    fi
done
rm -rf "$TMP"
exit $rc

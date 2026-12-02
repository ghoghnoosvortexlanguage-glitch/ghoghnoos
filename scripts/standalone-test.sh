#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Checks that `ghoghnoos build` produces a standalone ELF: a program that imports qq.json, qq.sha3 and qq.crypto is
# built, the source tree is removed, the binary is copied alone into an empty directory and run with `env -i`
# (no interpreter, no libraries on disk, no environment).
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || { echo "FAIL  standalone: $BIN ساخته نشده است"; exit 1; }
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/src" "$TMP/run"
cat > "$TMP/src/main.qq" <<'QQ'
import qq.json
import qq.sha3
import qq.crypto

match json_parse("{\"n\": 7}"):
    Some(j):
        print("json:", json_num(json_get(j, "n")))
    None:
        print("json: bad")

fn utf8(s: Str) -> [Int]:
    var out: [Int] = []
    var i = 0
    while i < byte_len(s):
        out.push(byte_at(s, i))
        i += 1
    return out

print("sha3-256(abc):", hex(sha3_256(utf8("abc"))))
QQ
if ! "$BIN" build "$TMP/src/main.qq" -o "$TMP/run/main" >"$TMP/build.log" 2>&1; then
    echo "FAIL  standalone: ساخت ناموفق"
    cat "$TMP/build.log"
    exit 1
fi
rm -rf "$TMP/src"
out="$(cd "$TMP/run" && env -i ./main 2>&1)"
want="json: 7.0
sha3-256(abc): 3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
if [ "$out" != "$want" ]; then
    echo "FAIL  standalone: خروجی باینری تنها با انتظار یکی نیست"
    printf '%s\n' "$out"
    exit 1
fi
echo "PASS  standalone: باینری بومی بدون مفسر، بدون کد منبع و بدون محیط اجرا شد ($(wc -c <"$TMP/run/main") بایت)"

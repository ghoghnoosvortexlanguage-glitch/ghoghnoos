#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). بازبینی آموزش (docs/TUTORIAL.md): هر نمونهٔ ```qq باید با کامپایلر واقعی اجرا شود و
# همان خروجی ```text را بدهد، تا آموزش هیچ‌وقت از زبان عقب نماند. خروجی مقایسه‌شده ترکیب stdout و stderr است.
cd "$(dirname "$0")/.."
BIN=bin/ghoghnoos
DOC=docs/TUTORIAL.md
if [ ! -x "$BIN" ]; then
    echo "FAIL  tutorial: $BIN ساخته نشده است (bash scripts/build.sh)"
    exit 1
fi
if [ ! -f "$DOC" ]; then
    echo "FAIL  tutorial: $DOC نیست"
    exit 1
fi
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p /tmp/tut

fence='```'
in_code=0
in_expect=0
pending=0
count=0

while IFS= read -r line || [ -n "$line" ]; do
    if [ $in_code -eq 1 ]; then
        if [ "$line" = "$fence" ]; then
            in_code=0
            pending=1
        else
            printf '%s\n' "$line" >> "$tmp/$count.qq"
        fi
        continue
    fi
    if [ $in_expect -eq 1 ]; then
        if [ "$line" = "$fence" ]; then
            in_expect=0
        else
            printf '%s\n' "$line" >> "$tmp/$count.txt"
        fi
        continue
    fi
    if [ $pending -eq 1 ]; then
        if [ "$line" = "$fence"'text' ]; then
            in_expect=1
            pending=0
            continue
        fi
        if [ -z "$line" ]; then
            continue
        fi
        pending=0
    fi
    if [ "$line" = "$fence"'qq' ]; then
        count=$((count + 1))
        in_code=1
        : > "$tmp/$count.qq"
    fi
done < "$DOC"

if [ $count -eq 0 ]; then
    echo "FAIL  tutorial: هیچ نمونه‌ای پیدا نشد"
    exit 1
fi

rc=0
checked=0
n=1
while [ $n -le $count ]; do
    if [ ! -f "$tmp/$n.txt" ]; then
        echo "FAIL  tutorial: نمونهٔ $n خروجی نوشته‌شده ندارد"
        rc=1
        n=$((n + 1))
        continue
    fi
    got="$("$BIN" run "$tmp/$n.qq" 2>&1)"
    if ! diff -q <(printf '%s\n' "$got") "$tmp/$n.txt" >/dev/null; then
        echo "FAIL  tutorial: نمونهٔ $n با خروجی نوشته‌شده یکی نیست"
        diff -u "$tmp/$n.txt" <(printf '%s\n' "$got") | sed -n '3,12p'
        rc=1
    fi
    checked=$((checked + 1))
    n=$((n + 1))
done

if [ $rc -eq 0 ]; then
    echo "PASS  tutorial: $checked نمونه با کد واقعی برابر است"
fi
exit $rc

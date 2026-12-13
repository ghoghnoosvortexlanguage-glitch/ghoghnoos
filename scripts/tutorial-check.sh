#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). بازبینی آموزش (docs/TUTORIAL.md): هر نمونهٔ ```ghoghnoos باید با کامپایلر واقعی اجرا شود و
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

# قفل مشترک: نمونه‌های آموزش روی مسیرهای ثابت /tmp کار می‌کنند (نمونهٔ ۳۳۲ پویوند نمادین
# می‌سازد و پاک می‌کند)، پس دو اجرای هم‌زمان — مثلاً یک کولون CI و یک اجرای محلی — خروجی هم را
# خراب می‌کنند. هر اجرا پیش از کار این قفل را می‌گیرد و دیگری صبر می‌کند.
exec 9>/tmp/gh-tutorial-check.lock
if command -v flock >/dev/null 2>&1; then
    flock 9
fi

# قاعدهٔ نام‌بردن: هیچ زبان برنامه‌نویسی دیگری در آموزش نام برده نمی‌شود و ادعای «الگوگیری» نمی‌شود.
# مقایسهٔ ققنوس با زبان‌ها و کتابخانه‌های دیگر فقط در صفحهٔ مقایسهٔ سایت و در پایان کار انجام می‌شود.
banned='(Rust|Python|JavaScript|TypeScript|Golang|Go lang|C\+\+|Java\b|Kotlin|Swift|Zig|Elixir|Erlang|Haskell|OCaml|Ruby|PHP|Lua|Julia|Dart|Lisp|Perl|Node\.js|Deno|Bun\b|V8\b|LLVM|CPython|JVM)'
if grep -nE "$banned" "$DOC" > "$tmp/banned.txt"; then
    echo "FAIL  tutorial: نام زبان دیگر یا ادعای الگوگیری در $DOC آمده است"
    sed -n '1,10p' "$tmp/banned.txt"
    exit 1
fi
if grep -nE '(الگوگیری|الگو برداری|الگوبرداری|الهام‌گرفته از|الهام گرفته از|inspired by|modell?ed (on|after)|based on Rust|شبیه (Rust|Python|Go))' "$DOC" > "$tmp/inspired.txt"; then
    echo "FAIL  tutorial: ادعای الگوگیری از زبان دیگر در $DOC آمده است"
    sed -n '1,10p' "$tmp/inspired.txt"
    exit 1
fi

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
            printf '%s\n' "$line" >> "$tmp/$count.gh"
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
    if [ "$line" = "$fence"'ghoghnoos' ] || [ "$line" = "$fence"'qqi' ]; then
        count=$((count + 1))
        in_code=1
        : > "$tmp/$count.gh"
        if [ "$line" = "$fence"'qqi' ]; then
            : > "$tmp/$count.mode"
        fi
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
    if [ -f "$tmp/$n.mode" ]; then
        got="$(timeout 60 "$BIN" interp "$tmp/$n.gh" 2>&1 < /dev/null)"
    else
        got="$(timeout 60 "$BIN" run "$tmp/$n.gh" 2>&1 < /dev/null)"
    fi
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

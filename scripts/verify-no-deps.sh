#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). بررسی می‌کند ساخت ققنوس به هیچ زبان یا بسته‌ی دیگری وابسته نیست (D-065):
# هیچ منبع Rust/C/Python/JS یا فایل ساخت آن‌ها در مخزن نیست (جز پوشه‌ی پشتیبان) و کامپایلر فقط از language/bootstrap/ghoghnoos ساخته می‌شود.
cd "$(dirname "$0")/.."
ok=0
found="$(find . -path ./_backup -prune -o -path ./.git -prune -o -path ./extension/vscode/out -prune -o \( -name "*.rs" -o -name "Cargo.toml" -o -name "Cargo.lock" -o -name "*.c" -o -name "*.h" -o -name "*.py" -o -name "Makefile" -o -name "package.json" \) -print)"
if [ -n "$found" ]; then
    echo "فایل زبان یا ابزار ساخت دیگر:"
    echo "$found"
    ok=1
fi
if grep -nE "cargo|rustc|gcc|python|node " scripts/build.sh; then
    echo "scripts/build.sh به ابزار دیگری نیاز دارد"
    ok=1
fi
[ $ok -eq 0 ] && echo "هیچ وابستگی به زبان یا ابزار دیگری پیدا نشد"
exit $ok

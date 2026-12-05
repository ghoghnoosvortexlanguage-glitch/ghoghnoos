#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE) — G313: هیچ نامی از زبان یا ابزار دیگر، نه در نام مسیرها و نه در متن دیده‌شدنی.
# دامنه‌ی این بازبین همان سطحی است که کاربر می‌بیند: مسیرهای مخزن، متن صفحه‌های سایت (docs/site و خروجی تولیدشده)،
# آموزش، README و CLAUDE. هر بار که بخش تازه‌ای پاک شد، همان بخش به این فهرست اضافه می‌شود.
cd "$(dirname "$0")/.." || exit 2
rc=0
NAMES='Rust|Python|JavaScript|TypeScript|Golang|Java|C\+\+|Lua|Ruby|Haskell|Kotlin|Swift|Zig|PHP|Perl|Node\.js|HTML|CSS'
SITE_ROOT="${SITE_ROOT:-$(cd .. && pwd)}"

pass() { echo "PASS  names: $1"; }
fail() { echo "FAIL  names: $1"; rc=1; }

# ۱) نام پوشه یا فایل: bootstrap و هر بخشی که نام زبان در آن باشد.
if git ls-files | grep -vE '^(_backup|bin)/' | grep -iE '(^|/)(bootstrap|bootstrapping|boot)(/|\.|$)' >/tmp/qq-names-paths.txt && [ -s /tmp/qq-names-paths.txt ]; then
    fail "مسیر با نام ابزار دیگر:"; sed -n 1,10p /tmp/qq-names-paths.txt
    rm -f /tmp/qq-names-paths.txt
else
    rm -f /tmp/qq-names-paths.txt
    pass "نام پوشه‌ها و فایل‌ها فقط از خود ققنوس است"
fi

# ۲) متن صفحه‌های سایت: کاتالوگ‌های docs/site، خروجی تولیدشده، آموزش، README و CLAUDE.
files=(docs/site/*.txt docs/TUTORIAL.md README.md CLAUDE.md)
[ -d "$SITE_ROOT/public/qoqnoos" ] && for f in "$SITE_ROOT"/public/qoqnoos/*.html; do files+=("$f"); done
hits=$(grep -nE "$NAMES" "${files[@]}" 2>/dev/null | grep -vE 'node_modules')
if [ -n "$hits" ]; then
    n=$(printf '%s\n' "$hits" | wc -l)
    fail "$n جای نام زبان یا قالب دیگر در متن دیده‌شدنی"; printf '%s\n' "$hits" | sed -n 1,10p
else
    pass "متن صفحه‌های سایت، آموزش، README و CLAUDE بی‌نام دیگران است ($(printf '%s ' "${files[@]}" | wc -w) فایل)"
fi

if [ "$rc" = 0 ]; then echo "همه‌چیز سبز است"; fi
exit "$rc"

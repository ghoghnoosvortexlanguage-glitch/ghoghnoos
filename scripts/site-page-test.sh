#!/usr/bin/env bash
# زبان ققنوس — صفحه‌های زبان و آموزش در سایت، ساخته‌شده با خود ققنوس (G311، G312)
#   ۱) برای هر ۸ کاتالوگ docs/site یک page.<code>.html و یک page.css ساخته می‌شود و یک learn.fa.html.
#   ۲) هر خروجی یک سند کامل است (doctype، html با lang/dir، head با meta، شیوه‌نامهٔ درون‌خطی).
#   ۳) جای‌نگهدارهای dl.* پر می‌شوند؛ هیچ {v}/{size}/{n} در خروجی نمی‌ماند.
#   ۴) متن خصمانه escape می‌شود: تگ خام و onerror در خروجی نیست.
#   ۵) بخش تمرین (gh-practice) و پاسخ‌ها (gh-ans) و پیوند آموزش در هر صفحه هست.
#   ۶) هر پیوند یک مقصد واقعی دارد: لنگرِ موجود در همان سند، یا مسیری که در پروژهٔ Next
#      (app/<path>/page.tsx یا route.ts) وجود دارد.
#   ۷) صفحهٔ آموزش: هر پله بخش دارد، هر لنگر فهرست به بخشی می‌رسد، هر نمونهٔ ghoghnoos خروجی دارد.
cd "$(dirname "$0")/.." || exit 2
BIN=./bin/ghoghnoos
SITE_ROOT="${SITE_ROOT:-$(cd .. && pwd)}"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
rc=0
pass() { echo "PASS  site-page: $1"; }
fail() { echo "FAIL  site-page: $1"; rc=1; }

[ -x "$BIN" ] || { echo "FAIL  site-page: bin/ghoghnoos ساخته نشده است (bash scripts/build.sh)"; exit 1; }

if ! "$BIN" build language/tools/site_page.gh -o "$T/site-page" >"$T/build.log" 2>&1; then
    fail "ساخت ابزار با کدساز بومی"; tail -5 "$T/build.log"; exit 1
fi
pass "ابزار با کدساز بومی ساخته شد ($(wc -c < "$T/site-page") بایت)"

if ! "$BIN" build language/tools/learn_page.gh -o "$T/learn-page" >"$T/build2.log" 2>&1; then
    fail "ساخت ابزار آموزش با کدساز بومی"; tail -5 "$T/build2.log"; exit 1
fi

mkdir -p "$T/site/public" "$T/repo/docs/site" "$T/repo/docs"
cp docs/site/*.txt "$T/repo/docs/site/"
cp docs/TUTORIAL.md "$T/repo/docs/"

start=$(date +%s%N)
if ! "$T/site-page" "$T/repo" "$T/site" >"$T/run.log" 2>&1; then
    fail "اجرای مولد"; tail -5 "$T/run.log"; exit 1
fi
if ! "$T/learn-page" "$T/repo" "$T/site" >"$T/run2.log" 2>&1; then
    fail "اجرای مولد آموزش"; tail -5 "$T/run2.log"; exit 1
fi
ms=$(( ($(date +%s%N) - start) / 1000000 ))
out="$T/site/public/ghoghnoos"

count=$(find "$out" -name 'page.*.html' | wc -l)
[ "$count" -eq 8 ] && pass "۸ صفحه ساخته شد" || fail "تعداد صفحه‌ها: $count (باید ۸ باشد)"
[ -s "$out/page.css" ] && pass "page.css ساخته شد" || fail "page.css خالی است"
[ -s "$out/learn.fa.html" ] && pass "صفحهٔ آموزش ساخته شد" || fail "learn.fa.html ساخته نشد"
[ "$ms" -lt 4000 ] && pass "زمان تولید: ${ms} میلی‌ثانیه" || fail "زمان تولید: ${ms} میلی‌ثانیه (بیش از ۴ ثانیه)"

# هر پیوند یا لنگر موجود در همان سند است یا مسیری که در پروژهٔ Next وجود دارد
bad_links=""
for f in "$out"/page.*.html "$out/learn.fa.html"; do
    [ -s "$f" ] || continue
    for href in $(grep -ho 'href="[^"]*"' "$f" | sed 's/href="//;s/"$//' | sort -u); do
        case "$href" in
            '#'*) grep -q "id=\"${href#\#}\"" "$f" || bad_links="$bad_links $href(anchor:$f)" ;;
            /downloads/*|/fonts/*|/ghoghnoos/home/*) ;;
            /*)
                p="${href#/}"; p="${p%%\?*}"; p="${p%%#*}"
                if [ -z "$p" ]; then continue; fi
                if [ ! -f "$SITE_ROOT/app/$p/page.tsx" ] && [ ! -f "$SITE_ROOT/app/$p/route.ts" ]; then
                    bad_links="$bad_links $href(no-route)"
                fi
                ;;
            https://www.ghoghnoosvortex.com/*)
                p="${href#https://www.ghoghnoosvortex.com/}"; p="${p%%\?*}"; p="${p%%#*}"
                if [ -z "$p" ]; then continue; fi
                if [ ! -f "$SITE_ROOT/app/$p/page.tsx" ] && [ ! -f "$SITE_ROOT/app/$p/route.ts" ]; then
                    bad_links="$bad_links $href(no-route)"
                fi
                ;;
            *://*) ;;
            *) bad_links="$bad_links $href(relative)" ;;
        esac
    done
done
[ -z "$bad_links" ] && pass "همهٔ پیوندها مقصد واقعی دارند (لنگر یا مسیر موجود)" || fail "پیوندهای بی‌مقصد:$bad_links"

if grep -l '{v}\|{size}\|{n}' "$out"/page.*.html >/dev/null 2>&1; then
    fail "جای‌نگهدار پرنشده در خروجی"; grep -o '{v}\|{size}\|{n}' "$out"/page.*.html | sort -u
else
    pass "جای‌نگهدارهای dl.* پر شدند"
fi

for code in fa en ar tr ru zh-CN es de; do
    f="$out/page.$code.html"
    if [ ! -s "$f" ]; then fail "صفحهٔ $code نیست"; continue; fi
    grep -q '^<!doctype html>' "$f" || fail "$code: سند کامل نیست (doctype)"
    grep -q "<html lang=\"$code\"" "$f" || fail "$code: lang در html نیست"
    grep -q '<style>' "$f" || fail "$code: شیوه‌نامهٔ درون‌خطی نیست"
    grep -q 'id="practice"' "$f" || fail "$code: بخش تمرین نیست"
    grep -q 'class="gh-ans"' "$f" || fail "$code: پاسخ تمرین نیست"
    grep -q 'href="https://www.ghoghnoosvortex.com/ghoghnoos/learn"' "$f" || fail "$code: پیوند آموزش نیست"
    grep -q 'href="/downloads/ghoghnoos/' "$f" || fail "$code: پیوند دانلود نیست"
    size=$(wc -c < "$f")
    [ "$size" -lt 65536 ] || fail "$code: حجم $size بایت"
done
pass "تمرین، پاسخ، آموزش و دانلود در هر ۸ صفحه"

grep -q 'dir="rtl"' "$out/page.fa.html" && grep -q 'dir="rtl"' "$out/page.ar.html" \
    && pass "جهت راست‌به‌چپ برای fa و ar" || fail "جهت rtl"
grep -q 'dir="ltr"' "$out/page.en.html" && pass "جهت چپ‌به‌راست برای en" || fail "جهت ltr"

# صفحهٔ آموزش: پله‌ها، فهرست و خروجی هر نمونه
learn="$out/learn.fa.html"
sections=$(grep -o 'class="gh-step"' "$learn" | wc -l)
[ "$sections" -ge 40 ] && pass "صفحهٔ آموزش: $sections بخش" || fail "صفحهٔ آموزش: تنها $sections بخش"
grep -q 'class="gh-step-no"' "$learn" && pass "نشان پله روی هر بخش" || fail "نشان پله نیست"
grep -q 'class="gh-rail"' "$learn" && pass "فهرست پله‌ها در کنار صفحه" || fail "فهرست پله‌ها نیست"
outs=$(grep -o 'gh-code gh-out' "$learn" | wc -l)
samples=$(grep -c '^```ghoghnoos' "$T/repo/docs/TUTORIAL.md")
[ "$outs" -ge "$samples" ] && pass "خروجی هر نمونه: $outs بلوک برای $samples نمونه" || fail "خروجی نمونه‌ها: $outs برای $samples نمونه"

if grep -q '<!--email_off-->' "$learn" && grep -q '<!--email_on-->' "$learn"; then
    pass "ناحیهٔ محافظت‌شده از مبهم‌سازی ایمیل (email_off)"
else
    fail "email_off نیست: نمونه‌های دارای @ روی سایت عمومی خراب می‌شوند"
fi

hostile='<img src=x onerror=alert(1)>'
sed -i "s|^subtitle=.*|subtitle=$hostile|" "$T/repo/docs/site/fa.txt"
"$T/site-page" "$T/repo" "$T/site" >/dev/null 2>&1
if grep -q '<img src=x' "$out/page.fa.html"; then
    fail "تگ خام متن خصمانه در خروجی ماند"
elif grep -q '&lt;img src=x onerror=alert(1)&gt;' "$out/page.fa.html"; then
    pass "متن خصمانه escape شد"
else
    fail "متن خصمانه نه escape شد و نه پیدا شد"
fi

exit "$rc"

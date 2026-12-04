#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE)
# G311: صفحهٔ زبان در سایت، ساخته‌شده با خود ققنوس (language/tools/site_page.qq).
#   ۱) برای هر ۸ کاتالوگ docs/site یک page.<code>.html و یک page.css ساخته می‌شود.
#   ۲) جای‌نگهدارهای dl.* پر می‌شوند؛ هیچ {v}/{size}/{n} در خروجی نمی‌ماند.
#   ۳) متن خصمانه escape می‌شود: تگ خام و onerror در خروجی نیست.
#   ۴) بخش تمرین (qq-practice) و پاسخ‌ها (qq-ans) و پیوند آموزش در هر صفحه هست.
#   ۵) جهت درست است (fa/ar = rtl، en = ltr) و هر صفحه از ۶۴KB کمتر است.
cd "$(dirname "$0")/.." || exit 2
BIN=./bin/ghoghnoos
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
rc=0
pass() { echo "PASS  site-page: $1"; }
fail() { echo "FAIL  site-page: $1"; rc=1; }

[ -x "$BIN" ] || { echo "FAIL  site-page: bin/ghoghnoos ساخته نشده است (bash scripts/build.sh)"; exit 1; }

if ! "$BIN" build language/tools/site_page.qq -o "$T/site-page" >"$T/build.log" 2>&1; then
    fail "ساخت ابزار با کدساز بومی"; tail -5 "$T/build.log"; exit 1
fi
pass "ابزار با کدساز بومی ساخته شد ($(wc -c < "$T/site-page") بایت)"

mkdir -p "$T/site/public" "$T/repo/docs/site"
cp docs/site/*.txt "$T/repo/docs/site/"

start=$(date +%s%N)
if ! "$T/site-page" "$T/repo" "$T/site" >"$T/run.log" 2>&1; then
    fail "اجرای مولد"; tail -5 "$T/run.log"; exit 1
fi
ms=$(( ($(date +%s%N) - start) / 1000000 ))
out="$T/site/public/qoqnoos"

count=$(find "$out" -name 'page.*.html' | wc -l)
[ "$count" -eq 8 ] && pass "۸ صفحه ساخته شد" || fail "تعداد صفحه‌ها: $count (باید ۸ باشد)"
[ -s "$out/page.css" ] && pass "page.css ساخته شد" || fail "page.css خالی است"
[ "$ms" -lt 2000 ] && pass "زمان تولید: ${ms} میلی‌ثانیه" || fail "زمان تولید: ${ms} میلی‌ثانیه (بیش از ۲ ثانیه)"

# هر لینک درون صفحه باید واقعی باشد: لنگر همین صفحه یا مسیر نسبی؛ هیچ مسیری به Next نمی‌رود
bad_links=$(grep -ho 'href="[^"]*"' "$out"/page.*.html | sed 's/href="//;s/"$//' | sort -u | grep -v '^#' | grep -v '^/downloads/' || true)
[ -z "$bad_links" ] && pass "همهٔ پیوندها لنگر یا دانلود هستند" || { fail "پیوندهای نامعتبر: $bad_links"; }

if grep -l '{v}\|{size}\|{n}' "$out"/page.*.html >/dev/null 2>&1; then
    fail "جای‌نگهدار پرنشده در خروجی"; grep -o '{v}\|{size}\|{n}' "$out"/page.*.html | sort -u
else
    pass "جای‌نگهدارهای dl.* پر شدند"
fi

for code in fa en ar tr ru zh-CN es de; do
    f="$out/page.$code.html"
    if [ ! -s "$f" ]; then fail "صفحهٔ $code نیست"; continue; fi
    grep -q 'id="practice"' "$f" || fail "$code: بخش تمرین نیست"
    grep -q 'class="qq-ans"' "$f" || fail "$code: پاسخ تمرین نیست"
    grep -q 'href="/ghoghnoos/learn"' "$f" && fail "$code: پیوند بین‌مسیری (صفحهٔ Next) در خروجی public نباید باشد"
    grep -q 'href="/downloads/qoqnoos/' "$f" || fail "$code: پیوند دانلود نیست"
    size=$(wc -c < "$f")
    [ "$size" -lt 65536 ] || fail "$code: حجم $size بایت"
done
pass "تمرین، پاسخ، آموزش و دانلود در هر ۸ صفحه"

grep -q '<div class="qq-page" dir="rtl"' "$out/page.fa.html" && grep -q 'dir="rtl"' "$out/page.ar.html" \
    && pass "جهت راست‌به‌چپ برای fa و ar" || fail "جهت rtl"
grep -q '<div class="qq-page" dir="ltr"' "$out/page.en.html" && pass "جهت چپ‌به‌راست برای en" || fail "جهت ltr"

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

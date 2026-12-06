#!/usr/bin/env bash
# زبان غغنوس — بازسازی صفحه‌های زبان سایت با خود غغنوس (G311، G312)
#   bash scripts/site-pages.sh [ریشهٔ سایت]
# پیش‌فرض ریشهٔ سایت، پوشهٔ بالای همین مخزن است (ghoghnoos-lang کنار پروژهٔ Next).
# خروجی: <سایت>/public/ghoghnoos/page.<کد>.html  برای ۸ کاتالوگ، page.css و learn.fa.html
cd "$(dirname "$0")/.." || exit 2
repo="$(pwd)"
site="${1:-$(cd .. && pwd)}"
[ -x ./bin/ghoghnoos ] || { echo "FAIL  site-pages: bin/ghoghnoos ساخته نشده است (bash scripts/build.sh)"; exit 1; }
./bin/ghoghnoos build language/tools/site_page.gh -o bin/site-page || exit 1
./bin/site-page "$repo" "$site" || exit 1
./bin/ghoghnoos build language/tools/learn_page.gh -o bin/learn-page || exit 1
./bin/learn-page "$repo" "$site" || exit 1

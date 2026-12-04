#!/usr/bin/env bash
# زبان ققنوس — بازسازی صفحهٔ زبان سایت با خود ققنوس (G311)
#   bash scripts/site-pages.sh [ریشهٔ سایت]
# پیش‌فرض ریشهٔ سایت، پوشهٔ بالای همین مخزن است (qoqnoos-lang کنار پروژهٔ Next).
# خروجی: <سایت>/public/qoqnoos/page.<کد>.html  برای ۸ کاتالوگ و page.css
cd "$(dirname "$0")/.." || exit 2
repo="$(pwd)"
site="${1:-$(cd .. && pwd)}"
[ -x ./bin/ghoghnoos ] || { echo "FAIL  site-pages: bin/ghoghnoos ساخته نشده است (bash scripts/build.sh)"; exit 1; }
./bin/ghoghnoos build language/tools/site_page.qq -o bin/site-page || exit 1
./bin/site-page "$repo" "$site"

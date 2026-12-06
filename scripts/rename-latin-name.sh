#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# تبدیل نام لاتین پروژه (تصمیم صاحب پروژه، D-112): املای درست «GhOGhNOOS» (نمایشی) و «ghoghnoos» (فنی، حرف کوچک) است؛
# «GhOGhNOOS» و «ghoghnoos» املای قدیمی و اشتباه‌اند. فقط فایل‌های پیگیری‌شده‌ی git را دست می‌زند، پس git پشتیبان است:
# پیش از اجرا همه‌چیز را commit کن (وگرنه اسکریپت می‌ایستد، مگر FORCE=1).
#
#   bash scripts/rename-latin-name.sh 1     مرحله‌ی ۱: «GhOGhNOOS» ← «GhOGhNOOS» (متن‌ها، مستندات، سرتیتر فایل‌ها، پیام‌ها)
#   bash scripts/rename-latin-name.sh 2     مرحله‌ی ۲: «ghoghnoos» ← «ghoghnoos» (فرمان‌ها، اسکریپت‌ها، مسیرهای فایل، بوت‌استرپ)؛
#                                           نام پوشه‌های «ghoghnoos-lang» و «ghoghnoos-site» را نگه می‌دارد
#   bash scripts/rename-latin-name.sh 3     مرحله‌ی ۳: ارجاع‌ها و مسیرهای «ghoghnoos-lang» ← «ghoghnoos-lang» (بعدش خودت پوشه را عوض کن)
#   DRY=1 bash scripts/rename-latin-name.sh N   فقط فهرست فایل‌هایی که تغییر می‌کنند
#
# دست‌نخورده می‌مانند (تصمیم متنشان با صاحب پروژه است): LICENSE، NOTICE، TRADEMARK.md؛ فایل‌های دودویی و تصویری؛
# فایل‌های تولیدی (language/compiler/embedded.gh را build.sh دوباره می‌سازد؛ golden.txt را GH_BLESS=1 scripts/golden.sh)؛ پوشه‌ی بوت‌استرپ فقط جابه‌جا می‌شود.
# بعد از هر مرحله: bash scripts/build.sh --update-seed ; GH_BLESS=1 bash scripts/golden.sh ; bash scripts/ci.sh
# (پیش از ثبت golden، git diff را ببین: باید فقط فایل‌های تغییرکرده‌ی همین اسکریپت باشند.)
set -eu
export LC_ALL=C
cd "$(dirname "$0")/.."

stage="${1:-}"
case "$stage" in
    1|2|3) ;;
    *) echo "استفاده: bash scripts/rename-latin-name.sh 1|2|3   (DRY=1 فقط فهرست می‌دهد)"; exit 2 ;;
esac
dry="${DRY:-0}"

if [ "$dry" != "1" ] && [ "${FORCE:-0}" != "1" ] && [ -n "$(git status --porcelain)" ]; then
    echo "STOP: درخت git تمیز نیست. اول همه‌چیز را commit کن (git add -A && git commit)، یا FORCE=1 بگذار."
    exit 1
fi

EXCLUDE='^(LICENSE|NOTICE|TRADEMARK\.md|scripts/rename-latin-name\.sh|language/seed/.*|language/compiler/embedded\.gh|language/tests/selfhost/golden\.txt|assets/.*|.*\.(png|jpg|jpeg|gif|ico|woff|woff2|ttf|otf|zip|gz|tgz|vsix|wav|mp3|ogg|pdf))$'

case "$stage" in
    1) pat='GhOGhNOOS'
       expr='s/GhOGhNOOS/GhOGhNOOS/g' ;;
    2) pat='ghoghnoos'
       expr='s/ghoghnoos-lang/@@KEEP_LANG@@/g; s/ghoghnoos-site/@@KEEP_SITE@@/g; s/ghoghnoos/ghoghnoos/g; s/@@KEEP_LANG@@/ghoghnoos-lang/g; s/@@KEEP_SITE@@/ghoghnoos-site/g' ;;
    3) pat='ghoghnoos-lang'
       expr='s/ghoghnoos-lang/ghoghnoos-lang/g' ;;
esac

echo "== مرحله‌ی $stage: متن‌ها (dry=$dry)"
changed=0
while IFS= read -r -d '' f; do
    if echo "$f" | grep -Eq "$EXCLUDE"; then continue; fi
    [ -f "$f" ] || continue
    if grep -Iq -- "$pat" "$f" 2>/dev/null; then
        if [ "$dry" = "1" ]; then
            echo "  $f"
        else
            sed -i -e "$expr" "$f"
        fi
        changed=$((changed + 1))
    fi
done < <(git ls-files -z)
echo "فایل‌های متنی تغییرکرده: $changed"

# مرحله‌ی ۲ و ۳: نام خود فایل‌ها و پوشه‌ها (git mv)
if [ "$stage" = "2" ] || [ "$stage" = "3" ]; then
    echo "== مرحله‌ی $stage: نام فایل‌ها"
    moved=0
    while IFS= read -r -d '' f; do
        case "$f" in *"$pat"*) ;; *) continue ;; esac
        if [ "$stage" = "2" ]; then
            new="$(printf '%s' "$f" | sed -e 's/ghoghnoos-lang/@@KEEP_LANG@@/g; s/ghoghnoos-site/@@KEEP_SITE@@/g; s/ghoghnoos/ghoghnoos/g; s/@@KEEP_LANG@@/ghoghnoos-lang/g; s/@@KEEP_SITE@@/ghoghnoos-site/g')"
        else
            new="$(printf '%s' "$f" | sed -e 's/ghoghnoos-lang/ghoghnoos-lang/g')"
        fi
        [ "$new" = "$f" ] && continue
        if [ "$dry" = "1" ]; then
            echo "  $f -> $new"
        else
            mkdir -p "$(dirname "$new")"
            git mv "$f" "$new"
        fi
        moved=$((moved + 1))
    done < <(git ls-files -z)
    echo "فایل‌های جابه‌جاشده: $moved"
fi

echo "== باقی‌مانده‌ی املای قدیمی در فایل‌های پیگیری‌شده (باید فقط LICENSE، NOTICE، TRADEMARK.md، فایل‌های تولیدی و پوشه‌ی بوت‌استرپ بماند)"
git grep -Iil -- 'ghoghnoos' | grep -Ev "$EXCLUDE" | head -40 || true
echo "فایل‌های حقوقی که دست نخوردند و تصمیمشان با صاحب پروژه است: LICENSE NOTICE TRADEMARK.md"
case "$stage" in
    1) echo "بعدی: bash scripts/build.sh --update-seed ; GH_BLESS=1 bash scripts/golden.sh ; bash scripts/ci.sh ; سپس مرحله‌ی ۲" ;;
    2) echo "بعدی: bash scripts/build.sh --update-seed (کامپایلر تازه bin/ghoghnoos می‌شود) ; GH_BLESS=1 bash scripts/golden.sh ; bash scripts/ci.sh" ;;
    3) echo "بعدی: خارج از پوشه، پوشه را عوض کن (cd .. && mv ghoghnoos-lang ghoghnoos-lang)، بعد در پوشه‌ی تازه: bash scripts/build.sh ; bash scripts/ci.sh" ;;
esac

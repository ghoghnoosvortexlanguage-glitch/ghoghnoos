#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). خروجی‌های مرجع کامپایلر روی همه‌ی آزمون‌ها (language/tests/): توکن‌ها، درخت نحو و پیام‌های
# بررسی نوع (فارسی، انگلیسی، ژاپنی با --diag=lines) همراه کد خروج. مرجع از بذر پیشین گرفته شد (پیش از حذفش، D-065) و در
# language/tests/selfhost/golden.txt به‌صورت چکیده‌ی sha256 نگه داشته می‌شود. فایل آزمون تازه: GH_BLESS=1 scripts/golden.sh
set -u
cd "$(dirname "$0")/.."
BIN="${GH_BIN:-./bin/ghoghnoos}"
G=language/tests/selfhost/golden.txt
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
ROOT="$(pwd -P)"
for f in $(find language/tests -name "*.gh" | sort); do
    for mode in tokens parse check "--lang en check" "--lang ja --diag=lines check"; do
        # پیام‌هایی که مسیر فایل را چاپ می‌کنند (مثل ماژول پیدا نشد) باید مستقل از جای نسخه باشند،
        # وگرنه همین golden در هر کپی/شاخهٔ تازه قرمز می‌شود: ریشهٔ نسخه با <repo> جای‌گزین می‌شود.
        h="$( { "$BIN" $mode "$f" 2>&1; echo "rc=$?"; } | sed "s|$ROOT|<repo>|g" | sha256sum | cut -c1-64)"
        printf '%s\t%s\t%s\n' "$mode" "$f" "$h"
    done
done > "$TMP/now.txt"
if [ "${GH_BLESS:-}" != "" ] || [ ! -f "$G" ]; then
    cp "$TMP/now.txt" "$G"
    echo "golden: $(wc -l < "$G") خروجی ثبت شد"
    exit 0
fi
bad=0
same=0
while IFS=$'\t' read -r mode f h; do
    want="$(awk -F'\t' -v m="$mode" -v f="$f" '$1 == m && $2 == f { print $3 }' "$G")"
    if [ -z "$want" ]; then
        echo "NEW   golden: $mode $f (برای ثبت: GH_BLESS=1 scripts/golden.sh)"; bad=1
    elif [ "$want" != "$h" ]; then
        echo "FAIL  golden: $mode $f"; bad=1
    else
        same=$((same + 1))
    fi
done < "$TMP/now.txt"
echo "golden: $same خروجی برابر مرجع"
exit $bad

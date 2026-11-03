#!/usr/bin/env bash
# ساخت یک تست رگرسیون جدید با شماره‌ی خودکار
set -euo pipefail
cd "$(dirname "$0")/.."
[ $# -ge 1 ] || { echo "استفاده: scripts/regress-new.sh <اسم-کوتاه-انگلیسی>"; exit 1; }
mkdir -p language/tests/regress
last="$(ls language/tests/regress 2>/dev/null | sed -n 's/^\([0-9]\{4\}\)-.*/\1/p' | sort | tail -n 1)"
n=$(( 10#${last:-0000} + 1 ))
id="$(printf '%04d' "$n")"
base="language/tests/regress/${id}-$1"
cat > "${base}.qq" <<EOF
# تست رگرسیون ${id}: $1
# علامت: (بنویس)
# علت ریشه‌ای: (بعد از اصلاح بنویس)

EOF
: > "${base}.out"
echo "ساخته شد: ${base}.qq و ${base}.out"
echo "کد مینیمال را در .qq بنویس و خروجی درست را در .out؛ ابتدا باید شکست بخورد."

#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). دروازهٔ سرعت کامپایل (G1307):
# پنج بار سنجش bench-compile را اجرا می‌کند، میانهٔ «check» و «build» هر اندازه را
# با خط پایهٔ bench/compile-gate.txt مقایسه می‌کند و اگر کندی بیش از ۵٪ باشد شکست می‌خورد.
#
# اجرا: bash scripts/bench-gate.sh [--update-baseline]
set -u

cd "$(dirname "$0")/.."
ROOT="$(pwd)"
BASE="$ROOT/bench/compile-gate.txt"
RUNS=5
TOL=5
UPDATE=0

case "${1:-}" in
    --update-baseline) UPDATE=1 ;;
    -h|--help) sed -n '2,7p' "$0"; exit 0 ;;
    "") ;;
    *) echo "آرگومان ناشناخته: $1" >&2; exit 2 ;;
esac

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

extract() {
    awk '
        /^اندازه:/ { n++; next }
        /^  check :/ { c[n] = $3; next }
        /^  build :/ { b[n] = $3; next }
        END { for (i = 1; i <= n; i++) print i, c[i], b[i] }
    ' "$1"
}

for (( r = 1; r <= RUNS; r++ )); do
    if ! bash scripts/bench-compile.sh --reps 1 > "$TMP/run$r.txt" 2> "$TMP/err$r.txt"; then
        echo "FAIL  دروازهٔ سرعت: اجرای bench-compile شکست خورد (اجرای $r)" >&2
        tail -3 "$TMP/err$r.txt" >&2
        exit 1
    fi
    if grep -q 'یکسان نیست' "$TMP/run$r.txt"; then
        echo "FAIL  دروازهٔ سرعت: خروجی بومی و مفسر یکی نیست (اجرای $r)" >&2
        exit 1
    fi
    extract "$TMP/run$r.txt" >> "$TMP/vals$r.txt"
done

median() { sort -n | sed -n "$(( RUNS / 2 + 1 ))p"; }

rc=0
NEW=()
for size in 1 2 3; do
    for col in 2 3; do
        if [ "$col" -eq 2 ]; then metric="check"; else metric="build"; fi
        cur=$(awk -v s="$size" -v c="$col" '$1 == s { print $c }' "$TMP"/vals*.txt | median)
        key="$size.$metric"
        NEW+=("$key $cur")
        if [ "$UPDATE" -eq 0 ] && [ -f "$BASE" ]; then
            old=$(awk -v k="$key" '$1 == k { print $2 }' "$BASE")
            if [ -z "$old" ]; then
                echo "FAIL  دروازهٔ سرعت: خط پایه برای $key نیست (بنویسید: --update-baseline)" >&2
                rc=1
                continue
            fi
            worse=$(awk -v o="$old" -v c="$cur" -v t="$TOL" 'BEGIN { print (c > o * (1 + t / 100)) ? 1 : 0 }')
            pct=$(awk -v o="$old" -v c="$cur" 'BEGIN { printf "%+.1f", (c - o) / o * 100 }')
            if [ "$worse" -eq 1 ]; then
                echo "FAIL  دروازهٔ سرعت: $key میانهٔ $cur ثانیه برابر $pct٪ از خط پایهٔ $old (سقف +$TOL٪)" >&2
                rc=1
            else
                echo "PASS  $key میانهٔ $cur ثانیه (خط پایه $old، $pct٪)"
            fi
        fi
    done
done

if [ "$UPDATE" -eq 1 ] || [ ! -f "$BASE" ]; then
    mkdir -p "$(dirname "$BASE")"
    { echo "# خط پایهٔ دروازهٔ سرعت (G1307): میانهٔ $RUNS اجرا، زمان بر حسب ثانیه"; printf '%s\n' "${NEW[@]}"; } > "$BASE"
    echo "خط پایه نوشته شد: bench/compile-gate.txt"
    exit 0
fi

exit "$rc"

#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). خط پایهٔ سرعت کامپایل.
#
# سه برنامهٔ مصنوعی با ۱٬۰۰۰، ۱۰٬۰۰۰ و ۱۰۰٬۰۰۰ خط می‌سازد، هر یک را با
# `ghoghnoos check` و `ghoghnoos build` می‌سنجد، برنامهٔ ساخته‌شده را اجرا می‌کند و
# خروجی مفسر را با خروجی بومی مقایسه می‌کند. نتیجه را هم روی استاندارد خروجی و هم با
# `--append` به bench/compile-results.txt می‌نویسد.
#
# اجرا: bash scripts/bench-compile.sh [--append] [--reps N]
set -u

cd "$(dirname "$0")/.."
ROOT="$(pwd)"
BIN="$ROOT/bin/ghoghnoos"
RESULTS="$ROOT/bench/compile-results.txt"

APPEND=0
REPS=3
while [ $# -gt 0 ]; do
    case "$1" in
        --append) APPEND=1 ;;
        --reps) shift; REPS="${1:-3}" ;;
        -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
        *) echo "آرگومان ناشناخته: $1" >&2; exit 2 ;;
    esac
    shift
done

[ -x "$BIN" ] || { echo "نبود $BIN — نخست bash scripts/build.sh" >&2; exit 1; }

SIZES="1000 10000 100000"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# make_program <path> <lines> — هر بلوک ۱۰ تابع تازه می‌سازد و در پایان همه را صدا می‌زند.
# خطوط و شمار توابع را در متغیرهای N_LINES و N_FNS می‌گذارد.
make_program() {
    local path="$1" want="$2" fns i
    fns=$(( want / 4 )); [ "$fns" -lt 1 ] && fns=1
    {
        echo "var total = 0"
        echo ""
        for (( i = 0; i < fns; i++ )); do
            echo "fn f$i(x: Int) -> Int:"
            echo "    return x * $(( i % 97 + 1 )) + $i"
            echo ""
        done
        for (( i = 0; i < fns; i++ )); do
            echo "total = total + f$i($i)"
        done
        echo "print(total)"
    } > "$path"
    N_LINES=$(wc -l < "$path")
    N_FNS=$fns
}

# now_ns — زمان کنونی به نانوبایت‌ثانیه (فقط برای سنجش فاصله).
now_ns() { date +%s%N; }

# run_best <reps> <cmd...> — کمینهٔ reps اجرا را در BEST و خروجی را در OUT می‌گذارد
# (کمینه پایدارتر از میانگین است).
run_best() {
    local reps="$1"; shift
    local best="" t0 t1 dt out r
    for (( r = 0; r < reps; r++ )); do
        t0=$(now_ns)
        if ! out=$("$@" 2>"$TMP/err"); then
            echo "شکست: $* " >&2
            head -c 400 "$TMP/err" >&2
            exit 1
        fi
        t1=$(now_ns)
        dt=$(( t1 - t0 ))
        if [ -z "$best" ] || [ "$dt" -lt "$best" ]; then best=$dt; fi
    done
    BEST=$best
    OUT=$out
}

# sec3 <ns> — نانوبایت‌ثانیه به «۰٫۱۲۳» با سه رقم اعشار.
sec3() { awk -v ns="$1" 'BEGIN { printf "%.3f", ns / 1e9 }'; }

# per_sec <count> <ns> — خط بر ثانیه با جداکنندهٔ هزارگان.
per_sec() {
    awk -v n="$1" -v ns="$2" 'BEGIN { v = int(n * 1e9 / ns); s = sprintf("%d", v); o = "";
        while (length(s) > 3) { o = "," substr(s, length(s) - 2) o; s = substr(s, 1, length(s) - 3) }
        printf "%s%s", s, o }'
}

# comma <n> — جداکنندهٔ هزارگان.
comma() {
    awk -v v="$1" 'BEGIN { s = sprintf("%d", v); o = "";
        while (length(s) > 3) { o = "," substr(s, length(s) - 2) o; s = substr(s, 1, length(s) - 3) }
        printf "%s%s", s, o }'
}

GIT_VERSION=$(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null || echo "?")
CPU_CORES=$(nproc 2>/dev/null || echo "?")

OUT_LINES=()
OUT_LINES+=("=== خط پایهٔ سرعت کامپایل ققنوس ===")
OUT_LINES+=("تاریخ: $(date '+%Y-%m-%d %H:%M') | نسخهٔ git: $GIT_VERSION | CPU: $CPU_CORES هسته")
OUT_LINES+=("بدون کامپایل افزایشی و موازی؛ هر ساخت کامل است. هر عدد کمینهٔ $REPS اجرا.")

for n in $SIZES; do
    src="$TMP/prog$n.gh"
    make_program "$src" "$n"
    n_lines=$N_LINES
    fns=$N_FNS
    src_bytes=$(stat -c %s "$src")
    size_mb=$(awk -v b="$src_bytes" 'BEGIN { printf "%.1f", b / 1048576 }')
    n_lines_c=$(comma "$n_lines")
    fns_c=$(comma "$fns")

    run_best "$REPS" "$BIN" check "$src"
    t_check=$BEST

    out_bin="$TMP/prog$n"
    # GH_NO_CACHE=1: سنجش ساخت کامل (سرد)، نه بازگشت از کش ساخت
    run_best "$REPS" env GH_NO_CACHE=1 "$BIN" build "$src" -o "$out_bin"
    t_build=$BEST
    size_kb=$(( $(stat -c %s "$out_bin") / 1024 ))

    run_best 1 "$out_bin";     t_run=$BEST;      out_native=$OUT
    run_best 1 "$BIN" interp "$src";             out_interp=$OUT
    if [ "$out_native" = "$out_interp" ]; then same="یکسان است"; else same="یکسان نیست"; fi

    OUT_LINES+=("")
    OUT_LINES+=("اندازه: $n_lines_c خط ($fns_c تابع، $size_mb مگابایت سورس)")
    OUT_LINES+=("  check : $(sec3 "$t_check") ثانیه  → $(per_sec "$n_lines" "$t_check") خط/ثانیه")
    OUT_LINES+=("  build : $(sec3 "$t_build") ثانیه  → $(per_sec "$n_lines" "$t_build") خط/ثانیه  | خروجی $size_kb کیلوبایت")
    OUT_LINES+=("  اجرا  : $(sec3 "$t_run") ثانیه | خروجی بومی و مفسر $same (${out_native:0:40})")
done

printf '%s\n' "${OUT_LINES[@]}"
if [ "$APPEND" -eq 1 ]; then
    mkdir -p "$(dirname "$RESULTS")"
    { echo ""; echo ""; printf '%s\n' "${OUT_LINES[@]}"; } >> "$RESULTS"
    echo ""
    echo "افزوده شد به bench/compile-results.txt"
fi

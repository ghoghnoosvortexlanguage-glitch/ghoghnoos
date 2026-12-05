#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون شبکه: سرور HTTP ققنوسی (language/tests/net/server.gh) در پس‌زمینه، و کلاینت با مفسر و با کد ماشین؛
# هر دو باید دقیقاً language/tests/net/client.out را بدهند.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
PORT=39418
fail=0
log=$(mktemp)
"$BIN" run language/tests/net/server.gh $PORT 46 > "$log" 2>&1 &
srv=$!
for _ in $(seq 1 100); do
    grep -q ready "$log" && break
    sleep 0.1
done
for mode in interp run; do
    out="$("$BIN" $mode language/tests/net/client.gh $PORT 2>&1)"
    if [ "$out" == "$(cat language/tests/net/client.out)" ]; then
        echo "PASS  net http ($mode)"
    else
        echo "FAIL  net http ($mode)"
        echo "$out"
        fail=1
    fi
    # qq.web: redirect، حلقه‌ی redirect (سقف ۵)، سقف اندازه‌ی بدنه، پاسخ chunked فریبنده (۱۲ درخواست)
    out="$("$BIN" $mode language/tests/net/web_client.gh $PORT 2>&1)"
    if [ "$out" == "$(cat language/tests/net/web_client.out)" ]; then
        echo "PASS  net qq.web ($mode)"
    else
        echo "FAIL  net qq.web ($mode)"
        echo "$out"
        fail=1
    fi
done
# سرور بعد از ۴۰ درخواست (۵ + ۱۵ از هر حالت) خودش تمام می‌شود؛ اگر نشد، فقط همین PID را می‌بندیم
for _ in $(seq 1 50); do
    case "$(ps -o stat= -p $srv 2>/dev/null)" in ""|Z*) break ;; esac
    sleep 0.1
done
case "$(ps -o stat= -p $srv 2>/dev/null)" in ""|Z*) ;; *) kill $srv; echo "FAIL  net server did not stop by itself"; fail=1 ;; esac
wait $srv 2>/dev/null
rm -f "$log"
if ! bash scripts/ipv6-test.sh; then
    fail=1
fi
exit $fail

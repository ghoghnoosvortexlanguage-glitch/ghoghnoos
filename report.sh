#!/usr/bin/env bash
# گزارش یکجا: ساخت فقط با ققنوس و همه‌ی آزمون‌ها؛ خروجی در report.txt
cd "$(dirname "$0")"
{
    echo "=== محیط ==="
    uname -srm
    ./language/bootstrap/ghoghnoos version 2>&1
    echo
    bash scripts/ci.sh 2>&1
} > report.txt 2>&1
tail -n 3 report.txt

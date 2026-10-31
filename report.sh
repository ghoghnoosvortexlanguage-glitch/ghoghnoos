#!/usr/bin/env bash
cd "$(dirname "$0")"
{
    echo "=== محیط ==="
    rustc --version 2>&1
    cargo --version 2>&1
    uname -srm
    echo
    echo "=== cargo build (کامل، با هشدارها) ==="
    cargo build --release 2>&1
    echo "کد خروج ساخت: $?"
    echo
    if [ -x ./target/release/simorgh ]; then
        echo "=== تست مفسر (run_tests.sh) ==="
        ./run_tests.sh 2>&1
        echo
        echo "=== تست backend بومی (run_native_tests.sh) ==="
        ./run_native_tests.sh 2>&1
        echo
        echo "=== تست تفاضلی: مفسر در برابر بومی (scripts/difftest.sh) ==="
        ./scripts/difftest.sh 2>&1
        echo
        echo "=== نمونه: ساخت و اجرای fib بومی ==="
        ./target/release/simorgh build tests/ok/fib.sg -o /tmp/simorgh_fib 2>&1
        /tmp/simorgh_fib 2>&1 | head -n 12
        echo
        file /tmp/simorgh_fib 2>&1
        ls -l /tmp/simorgh_fib 2>&1
    else
        echo "باینری ساخته نشد؛ خطاهای بالا را بفرست."
    fi
} 2>&1 | tee report.txt
echo
echo "گزارش کامل در $(pwd)/report.txt ذخیره شد."

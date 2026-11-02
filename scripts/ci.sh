#!/usr/bin/env bash
# اجرای همه‌ی بررسی‌ها؛ در صورت هر خطا با کد غیر صفر تمام می‌شود
cd "$(dirname "$0")/.."
rc=0
echo "== ساخت =="
cargo build --release 2>&1 || rc=1
[ -x ./target/release/qoqnoos ] || { echo "باینری ساخته نشد"; exit 1; }
if [ -x ./run_tests.sh ]; then echo "== تست مفسر =="; ./run_tests.sh || rc=1; fi
if [ -x ./run_native_tests.sh ]; then echo "== تست بومی =="; ./run_native_tests.sh || rc=1; fi
echo "== تست واحد Rust =="; cargo test --release --quiet 2>&1 | tail -3 || rc=1
if [ -x ./scripts/i18n-test.sh ]; then echo "== آزمون ترجمه‌ی کامپایلر =="; ./scripts/i18n-test.sh || rc=1; fi
if [ -x ./scripts/selfhost-test.sh ]; then echo "== آزمون کامپایلر خودمیزبان =="; ./scripts/selfhost-test.sh || rc=1; fi
if [ -x ./scripts/native-ide-test.sh ]; then echo "== آزمون محیط ققنوس بومی =="; ./scripts/native-ide-test.sh || rc=1; fi
if [ -x ./scripts/native-gfx-test.sh ]; then echo "== آزمون گرافیک بومی =="; ./scripts/native-gfx-test.sh || rc=1; fi
if [ -x ./scripts/native-sys-test.sh ]; then echo "== آزمون توابع سیستم بومی =="; ./scripts/native-sys-test.sh || rc=1; fi
if [ -x ./scripts/bundle-test.sh ]; then echo "== آزمون بسته‌ی خودبسنده =="; ./scripts/bundle-test.sh || rc=1; fi
if [ -x ./scripts/ide-smoke.sh ]; then echo "== آزمون محیط ققنوس =="; ./scripts/ide-smoke.sh || rc=1; fi
if [ -x ./scripts/verify-no-deps.sh ]; then echo "== بررسی صفر وابستگی =="; ./scripts/verify-no-deps.sh || rc=1; fi
echo
[ $rc -eq 0 ] && echo "همه‌چیز سبز است" || echo "خطا وجود دارد (کد $rc)"
exit $rc

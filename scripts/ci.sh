#!/usr/bin/env bash
# اجرای همه‌ی بررسی‌ها؛ در صورت هر خطا با کد غیر صفر تمام می‌شود. فقط ققنوس لازم است (D-065).
cd "$(dirname "$0")/.."
rc=0
echo "== ساخت (فقط با ققنوس، با بررسی نقطه‌ی ثابت) =="
bash scripts/build.sh || { echo "ساخت ناموفق بود"; exit 1; }
echo "== تست مفسر =="; ./run_tests.sh || rc=1
echo "== تست بومی =="; ./run_native_tests.sh || rc=1
echo "== آزمون حالت --no-gc (کامپایلر و محیط بدون جمع‌آور) =="; bash ./scripts/no-gc-test.sh || rc=1
echo "== آزمون قرارداد پارامتر sink (G304) =="; bash ./scripts/params-test.sh || rc=1
echo "== آزمون قرض بی‌کپی (G305) =="; bash ./scripts/borrow-test.sh || rc=1
echo "== آزمون حذف بررسی محدودهٔ اثبات‌شده (G306) =="; bash ./scripts/bounds-test.sh || rc=1
echo "== آزمون مالکیت صریح Box/Cell (G307) =="; bash ./scripts/mem-test.sh || rc=1
echo "== آزمون تخصیص‌دهندهٔ arena/bump (G308) =="; bash ./scripts/arena-test.sh || rc=1
echo "== آزمون حالت debug حافظه: پر کردن و double free (G309) =="; bash ./scripts/memcheck-test.sh || rc=1
echo "== آزمون سند امن وب (G310) =="; bash ./scripts/webdoc-test.sh || rc=1
echo "== آزمون صفحهٔ زبان سایت با ققنوس (G311) =="; bash ./scripts/site-page-test.sh || rc=1
echo "== نام‌ها: هیچ نامی از زبان یا ابزار دیگر (G313) =="; bash ./scripts/names-check.sh || rc=1
echo "== آزمون وابستگی پویای اجرایی (G408) =="; bash ./scripts/elf-test.sh || rc=1
echo "== آزمون باینری تنها (بدون مفسر و بدون کد منبع) =="; bash ./scripts/standalone-test.sh || rc=1
echo "== آزمون ترجمه‌ی کامپایلر =="; ./scripts/i18n-test.sh || rc=1
echo "== آزمون کامپایلر خودمیزبان =="; ./scripts/selfhost-test.sh || rc=1
echo "== خروجی‌های مرجع (توکن، درخت نحو، پیام‌ها) =="; ./scripts/golden.sh || rc=1
echo "== آزمون محیط ققنوس بومی =="; ./scripts/native-ide-test.sh || rc=1
echo "== آزمون گرافیک بومی =="; ./scripts/native-gfx-test.sh || rc=1
echo "== آزمون توابع سیستم بومی =="; ./scripts/native-sys-test.sh || rc=1
echo "== آزمون رمزنگاری با بردارهای رسمی =="; ./scripts/crypto-test.sh || rc=1
echo "== آزمون چهار لایهٔ امنیتی S9/S10/S15/S18 =="; bash ./scripts/security-test.sh || rc=1
echo "== آزمون بازبینی کامل intrinsics (G1707) =="; bash ./scripts/intrinsics-test.sh || rc=1
echo "== آزمون فازر پیوسته (G1705) =="; bash ./scripts/fuzz-test.sh || rc=1
echo "== آزمون مرزبندی متن یونیکد (UAX #29، فایل‌های رسمی UCD) =="; ./scripts/unicode-test.sh || rc=1
echo "== آزمون BLAKE2، BLAKE3، Argon2، KDF و SHA-3 (RFC 7693، 9106، 7914، FIPS 202، بردارهای رسمی BLAKE3) =="; bash ./scripts/blake2-test.sh || rc=1; bash ./scripts/blake3-test.sh || rc=1; bash ./scripts/argon2-test.sh || rc=1; bash ./scripts/kdf-test.sh || rc=1; bash ./scripts/sha3-test.sh || rc=1
echo "== آزمون دوربین (بدون باز کردن دوربین) و JPEG =="; bash ./scripts/camera-test.sh || rc=1; bash ./scripts/jpeg-test.sh || rc=1
echo "== آزمون فشرده‌سازی DEFLATE، gzip و zlib (RFC 1951، 1952، 1950) =="; bash ./scripts/deflate-test.sh || rc=1
echo "== آزمون فشرده‌سازی zstd (RFC 8878) =="; bash ./scripts/zstd-test.sh || rc=1
echo "== آزمون TLS 1.3 =="; ./scripts/tls-test.sh || rc=1
echo "== آزمون DNS =="; ./scripts/dns-test.sh || rc=1
echo "== آزمون شبکه (سرور و کلاینت ققنوسی) =="; ./scripts/net-test.sh || rc=1
echo "== آزمون محیط ققنوس =="; ./scripts/ide-smoke.sh || rc=1
echo "== آزمون گفتگوی سیمرغ در محیط =="; ./scripts/ide-chat-test.sh || rc=1
echo "== آزمون بسته‌ی دانلودی =="; ./scripts/package-test.sh || rc=1
echo "== مستندات: مسیرهای ذکرشده وجود دارند =="; ./bin/ghoghnoos run language/tools/docs_check.gh || rc=1
echo "== طرح اصلی: مسیرهای ذکرشده وجود دارند =="; ./bin/ghoghnoos run language/tools/plan_check.gh || rc=1
echo "== آموزش: نمونه‌های docs/TUTORIAL.md با کد واقعی برابرند =="; ./scripts/tutorial-check.sh || rc=1
echo "== دروازهٔ سرعت کامپایل (G1307: کندی بیش از ۵٪ در میانهٔ ۵ اجرا) =="; ./scripts/bench-gate.sh || rc=1
echo "== بررسی صفر وابستگی =="; ./scripts/verify-no-deps.sh || rc=1
echo
[ $rc -eq 0 ] && echo "همه‌چیز سبز است" || echo "خطا وجود دارد (کد $rc)"
exit $rc

# ادامه از این‌جا (به‌روز: 2026-11-03، کامیت af17b48)
ترک فعال: **T10 — تکمیل HTTPS** (مرحله‌ی M1؛ `prompts/master/tracks/T10-net-tls-https.md`). T00 تمام شد (G001–G009).

قدم بعدی دقیق:
1. G108 DNS: کلاینت UDP در `language/compiler/prelude.qq` (نیاز به syscall های socket/sendto/recvfrom با SOCK_DGRAM)، خواندن
   `/etc/resolv.conf` و `/etc/hosts`، رکورد A؛ آزمون با سرور DNS جانشین ققنوسی روی 127.0.0.1 (مثل `language/tests/net/simorgh_mock.qq`).
2. G112 بردن `language/tests/crypto/{qcrypto,tls13,x509}.qq` به کتابخانه (فعلاً به prelude یا ماژول qq.net.tls) و سپس G110:
   `http_request("https://...")` با بررسی کامل گواهی؛ آزمون زنده: `https://www.karafzardigital.com/api/health` → 200.
3. G103 تأیید امضای RSA (PKCS#1 v1.5 و PSS) برای زنجیره‌هایی که ریشه‌ی RSA دارند؛ G107 AES-GCM؛ G111 آزمون‌های منفی بیشتر.

کار نیمه‌تمام: ندارد (همه‌چیز کامیت شد).
وضعیت شناخته‌شده:
- مفسر برای P-384 بسیار کند است (X.509 در حالت کوتاه 5m53s)؛ `scripts/crypto-test.sh` برای x509 در مفسر فقط حالت کوتاه را اجرا می‌کند.
- فایل خروجی ELF یک بخش RWE دارد (G509، T04).
- `ide/sample/src/hello.qq` را صاحب پروژه تغییر داده (`print ("sadegh")`)؛ دست نخورده و کامیت نشده.

آزمون‌های قرمز شناخته‌شده: ندارد.
سؤال‌های باز از صاحب پروژه: Q1 مدل حافظه (GC یا مالکیت)، Q2 تأیید D-025، Q3 دسترسی به سورس، Q5 سخت‌افزار آزمون
(مک، ویندوز، اندروید) — متن کامل در `prompts/master/MASTER_PROMPT.md` بخش ۸. Q4 با D-078 حل شد.
زبان‌ها (T21): ✓ ۰ از ۲۷۲، ◐ ۰ — برگه‌ها هنوز ساخته نشده‌اند (G2101).
آخرین CI: `bash scripts/ci.sh` → ۲۹۶ PASS؛ golden پس از ثبت نمونه‌های بازنویسی‌شده «1335 برابر»؛ docs_check ۰ گمشده

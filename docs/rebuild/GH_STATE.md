# فاز ۰ — وضعیت زبان ققنوس برای سایت (G3020)

تاریخ: 2026-12-15. فقط خواندن؛ منبع: `ghoghnoos-lang/`.

## آنچه امروز در زبان هست

- `language/lib/gh/` — ۵۴ ماژول، از جمله:
  - `json`, `csv`, `regex`, `strings`, `locale`, `table`, `iteration`-ها (`iter`, `lists`, `collections`, `hashmap`, `sets`, `queue`)
  - `unicode` + `unicode_data` (خوشه، شکست واژه، نرمال‌سازی، bidi)، `time` (شمسی/قمری، منطقهٔ زمانی)
  - `crypto`, `argon2`, `kdf`, `ed25519`, `p256`, `mlkem`, `sha3`, `blake2`, `blake3`, `rand`
  - `tls`, `x509`, `web` (کلاینت HTTP/HTTPS)، `http_server` (سرور HTTP/1.1 پایه، ۱۵۹ خط)
  - `fs`, `process`, `os_linux`, `mem`, `deflate`, `zstd`, `jpeg`, `audio`
  - `page`, `site_style`, `style` (سازندهٔ سند صفحه و شیوه‌نامهٔ سایت)
  - `money`, `units`, `geo`, `matrix`, `graph`, `interval`, `mikhi`, `shared`, `test`
- `language/tools/` — ابزارهای سایت:
  - `site_page.gh` → هشت صفحهٔ `/ghoghnoos` (هر کدام ۲۵–۲۹ کیلوبایت) و شیوه‌نامه (۶٫۳ کیلوبایت)
  - `learn_page.gh` → `learn.fa.html` (۱٫۶ مگابایت، ۴۵۹ نمونهٔ آموزش)
  - `package.gh` → بستهٔ دانلود
- ۳۰ کاتالوگ پیام در `language/i18n/`.

## سنجیده‌شده در همین دور

- `examples/http_server.gh` با `bin/ghoghnoos build` ساخته شد (۱۲۰٬۴۴۰ بایت) و روی
  `127.0.0.1:3999` جواب داد: `/health` → `{"ok":true}` و `/hello?name=ghoghnoos` →
  «سلام ghoghnoos».
- `scripts/names-check.sh`: سبز (۷۳۷ فایل، بی‌نام دیگران).

## کم‌بودن‌ها برای سایت زنده

- سرور فعلی یک اتصال در هر لحظه را پاسخ می‌دهد (بدون هم‌روندی، بدون مسیریاب و کوکی).
- هدف مرورگر (باینری وب، دسترسی به DOM و بوم گرافیکی) وجود ندارد؛ پس صفحه‌های
  تعاملی پشتهٔ فعلی هنوز جایگزین‌شدنی نیستند.
- پایگاه دادهٔ تعبیه‌شده و تراکنش وجود ندارد؛ داده در پرونده‌های JSON است.
- رمزنگاری متقارن (AES/GCM) و پردازش کامل تصویر/گرافیک/صدا باز است.

# فاز ۰ — نقشهٔ دادهٔ سایت (G3020)

تاریخ: 2026-12-15. فقط خواندن.
منبع: `data/`، `lib/db.ts` و جست‌وجوی نام پرونده‌ها در `lib/`.

## شکل ذخیره‌سازی امروز

- مسیر داده: `DATA_DIR` یا `data/` در ریشهٔ اجرا (`lib/db.ts:32`).
- هر «جدول» یک پروندهٔ JSON در `data/` است؛ خواندن با حافظهٔ کوتاه ۵۰۰ میلی‌ثانیه
  (`CACHE_TTL = 500`، `lib/db.ts:44`).
- نوشتن اتمیک است: نوشتن در پروندهٔ موقت و سپس تغییر نام روی پروندهٔ اصلی
  (`lib/db.ts:76-82`)؛ قفل میان‌پردازه‌ای وجود ندارد.
- رازها و پرونده‌های حساس با اجازهٔ ۰۶۰۰ نوشته می‌شوند (`lib/db.ts:277,706`).

## جدول‌های JSON — ۲۹ پرونده در ریشهٔ `data/`

`admins`, `aiLogs`, `aiModels`, `banners`, `categories`, `character-catalog`,
`chatThreads`, `coupons`, `lists`, `media`, `messages`, `model3d-notify`, `orders`,
`pages`, `presence`, `products`, `reviews`, `settings`, `shipping-postex-cache`,
`shipping`, `simorgh-api-keys`, `simorgh-api`, `simorgh-safety`, `simorgh`, `stats`,
`usdtRate`, `users`, `webhooks-state`, `webhooks` (هر کدام `.json`).

بزرگ‌ترین‌ها: `stats.json` ۱۶۰K، `aiLogs.json` ۱۰۰K، `shipping-postex-cache.json` ۹۶K،
`webhooks-state.json` ۷۲K، `character-catalog.json` ۷۲K، `products.json` و `pages.json`
هرکدام ۱۶K.

## رسانه‌ها و پوشه‌های بزرگ (جمع `data/` ≈ ۱۵ گیگابایت)

| پوشه | حجم |
|---|---|
| `data/model3d` | ۹٫۳G |
| `data/simorgh-media` | ۳٫۱G |
| `data/rig-studio` | ۱٫۹G |
| `data/model3d-orphans` | ۶۳۵M |
| `data/simorgh-tts` | ۶۳M |
| `data/uploads` | ۶۲M |
| `data/apps-runtime` | ۱۱M |
| `data/model3d-requests` | ۳٫۲M |
| `data/model3d-deleted` | ۲٫۲M |
| `data/ai-gen`, `simorgh-avatar`, `simorgh-memory`, `simorgh-collect*`, `logs`, `sources-signing` و بقیه | کمتر از ۱M هرکدام |

## آنچه پیاده‌سازی ققنوس باید پوشش دهد

1. خواندن و نوشتن JSON (موجود: `gh.json`).
2. تغییر نام اتمیک روی همان پرونده‌سامانه (موجود: `gh.fs` و فراخوانی‌های سیستمی).
3. قفل برای نوشتن هم‌زمان (باز: G1208 پایگاه داده، G602 هم‌روندی).
4. رمز عبور و نشست (Argon2id موجود؛ توکن/HMAC و رمزنگاری متقارن باز: G1101).
5. بارگذاری پرونده و سقف اندازه (باز: فرم و بدنهٔ چندبخشی).
6. ذخیرهٔ رسانه‌های چند گیگابایتی روی دیسک، نه در حافظه.

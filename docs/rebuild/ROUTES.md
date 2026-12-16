# فاز ۰ — نقشهٔ مسیرهای سایت (G3020)

تاریخ: 2026-12-15. فقط خواندن؛ هیچ پرونده‌ای از کد سایت تغییر نکرد.
منبع: شمارش مستقیم درخت پروژه در `/home/sadegh/karafzar` (پوشه‌های `app/` و `lib/`).

## صفحه‌ها — ۵۴ مسیر (پروندهٔ `page`)

خانوادهٔ بازاریابی و فروشگاه (۹):
`/`, `/about`, `/contact`, `/developers`, `/products`, `/products/[slug]`,
`/compare`, `/wishlist`, `/p/[slug]`.

احراز هویت (۲):
`/auth`, `/auth/reset`.

سه‌بعدی، انیمیشن و عکس (۶):
`/3d`, `/3d/character`, `/animations`, `/model3d/[id]`, `/model3d/[id]/studio`, `/photomix`.

هوش مصنوعی (۴):
`/ai`, `/ai/api`, `/ai/os`, `/ai/sources`.

حساب و پرداخت (۳):
`/dashboard`, `/profile`, `/payment/result`.

پنل (۳۰):
`/[panel]` و بیست‌ونه زیرمسیر:
`ai`, `animations`, `audit`, `banners`, `categories`, `chat`, `coupons`, `edge`,
`inventory`, `lists`, `media`, `messages`, `model3d`, `orders`, `pages`, `pages/[id]`,
`pages/new`, `photomix`, `products`, `products/[id]`, `products/new`, `reviews`, `rig`,
`settings`, `shipping`, `simorgh`, `simorgh-train`, `users`, `webhooks`.

جمع: ۹ + ۲ + ۶ + ۴ + ۳ + ۳۰ = ۵۴.

## میان‌گیرهای پاسخ — ۱۵۹ پرونده (۲۲۹ تابع پاسخ)

از این ۱۵۹، ۱۵۴ زیر `app/api/` و ۵ جای دیگر است:
`app/ghoghnoos`, `app/ghoghnoos/learn`, `app/uploads/[...path]`,
`app/downloads/ghoghnoos`, `app/auth/logout`.

شمار تابع‌ها بر پایهٔ روش درخواست:
GET ۸۹، POST ۹۳ (۹۰ غیرهمگام + ۳ همگام)، PUT ۲۵، DELETE ۲۲.

| گروه زیر `app/api/` | تعداد مسیر |
|---|---|
| `admin` | ۷۲ |
| `simorgh` | ۲۱ |
| `model3d` | ۱۵ |
| `auth` | ۱۴ |
| `internal` | ۳ |
| `chat` | ۳ |
| `banners` | ۳ |
| `ai-gen` | ۳ |
| `shipping` | ۲ |
| `reviews` | ۲ |
| `profile` | ۲ |
| `payment` | ۲ |
| `studio-render`, `stats`, `site-skin`, `products`, `orders`, `health`, `download`, `coupons`, `contact`, `checkout`, `ai`, `3d` | هرکدام ۱ (۱۲) |
| جمع | ۱۵۴ |

## مسیرهایی که امروز سندشان را خود ققنوس ساخته است

- `/ghoghnoos` — صفحهٔ معرفی زبان در ۸ زبان (از `language/tools/site_page.gh`)
- `/ghoghnoos/learn` — صفحهٔ آموزش (از `language/tools/learn_page.gh`)
- شیوه‌نامهٔ مشترک صفحه‌ها (از `language/lib/gh/site_style.gh`)

این دو مسیر هنوز از میان‌گیرهای پشتهٔ فعلی سرو می‌شوند؛ سرو مستقیم با سرور ققنوس
به بستن G602/G607 وابسته است (نگاه کنید به `GAPS.md`).

## ریسک‌ها

- ۳۰ مسیر پنل مدیریت با ۷۲ میان‌گیر `admin`: بیشترین حجم؛ نیازمند نشست، نقش، و
  قفل‌گذاری روی داده.
- ۹۳ تابع POST: نوشتن؛ هر جا فایل بارگذاری می‌شود نیازمند بدنهٔ چندبخشی و سقف
  اندازه است.
- مسیرهای سه‌بعدی و صوتی به هدف مرورگر و گرافیک وابسته‌اند.

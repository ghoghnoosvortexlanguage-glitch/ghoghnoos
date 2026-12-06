# کتابخانه‌ی آذر (Azar) — پرامپت‌ها (منبع اصلی)

**آذر** آتشی است که غغنوس از آن دوباره زاده می‌شود: کتابخانه‌ی یکپارچه و همه‌کاره‌ی زبان غغنوس.
(نام قبلی: همگان / hamegan. بخش بینایی، نام قبلی UniversalVision، حالا **آذر بینا (Azar Bina)** است. «UV» در متن‌های قدیمی = آذر بینا.)

| بخش | پرامپت‌ها (همین‌جا) | پوشه‌ی کد (جدا) |
|---|---|---|
| آذر | `libraries/azar/` | `/home/sadegh/karafzar/azar` |
| آذر بینا | `libraries/azar-bina/` | `/home/sadegh/karafzar/azar-bina` |

## قاعده‌ی مسیر (مهم برای Claude زبان ۱)
پرامپت‌های هر بخش از پوشه‌ی کد به این‌جا منتقل شدند. هر جا در متن پرامپت‌های آن بخش آمده:
- `prompts/...` ← یعنی `/home/sadegh/karafzar/ghoghnoos-lang/prompts/master/libraries/<بخش>/prompts/...`
- `REQUIREMENTS.md`، `PHASES.md`، `START.md` و قواعد کامل `CLAUDE.md` ← در `libraries/<بخش>/`
- بقیه‌ی مسیرها (`docs/`، `benchmarks/`، `tools/`، `datasets/`، `models/`، `documentation/`، کد) ← در پوشه‌ی کد همان بخش.
گام‌های تازه‌ی ممیزی برابری (phase-19 آذر، phase-16 آذر بینا) و خط‌های تازه‌ی `ORDER.txt` در **همین‌جا** نوشته می‌شوند.

## اولویت‌ها
`LIBRARIES_LIST.md` (۶۹ کتابخانه/فریم‌ورک/API نام‌دار صاحب پروژه، B001–B069)، `COVERAGE_MAP.md` (۴۰ دسته‌ی کتابخانه و همه‌ی دسته‌های زبان)، `../OWNER_WISHES.md`، `../tracks/T24-ecosystem-azar.md`.
قدرت، کیفیت، سرعت و گرافیک برای صاحب پروژه بسیار مهم‌اند (W-20)؛ درستی و امنیت شرط ورودند (`_QUALITY.md`).

## تغییر نام پوشه‌های کد (انجام شده، 2026-11-05)
پوشه‌های `azar` و `azar-bina` در `/home/sadegh/karafzar` هستند و پوشه‌های قدیم (hamegan، UniversalVision) نیستند؛ دستور mv دیگر لازم نیست (D-101).

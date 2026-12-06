# شروع کار با Claude زبان ۱ در آذر بینا

آذر بینا روی کتابخانه‌ی آذر ساخته می‌شود. **اول آذر باید جلو برود**: گام‌های پیش‌نیاز (خط‌های `R` در `prompts/ORDER.txt`) باید
در `/home/sadegh/karafzar/azar/docs/design/STATUS.md` به‌صورت `[VERIFIED]` باشند.

```زبان ۲
cd /home/sadegh/karafzar/azar-bina
claude
```

> قاعده‌ی مسیر: پرامپت‌ها این‌جا (`prompts/master/libraries/azar-bina/`) هستند و کد در پوشه‌ی جدا؛ `prompts/master/libraries/README.md` را ببین.

## اولین بار
```
CLAUDE.md، README.md، prompts/_QUALITY.md، prompts/_SELFCHECK.md، prompts/_HARDWARE.md، prompts/_PARITY.md، documentation/cleanroom/POLICY.md و docs/design/STATUS.md را کامل بخوان.
بعد /home/sadegh/karafzar/ghoghnoos-lang/prompts/master/OWNER_WISHES.md و tracks/T24-ecosystem-azar.md را بخوان.
اگر مخزن git نیست، git init و کامیت اولیه بزن. دروازه‌ی زبان (prompts/detail/gate-language.md، LANG_ROOT=/home/sadegh/karafzar/ghoghnoos-lang) را اجرا کن،
بعد پیش‌نیازهای R در prompts/ORDER.txt را بررسی کن و گزارش بده کدام آماده‌اند. اگر آماده نیستند، کد ننویس.
```

## هر نشست بعدی (یا اجرای خودکار)
```زبان ۲
export LANG_ROOT=/home/sadegh/karafzar/ghoghnoos-lang
tools/run-all.sh
```

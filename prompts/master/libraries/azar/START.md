# شروع کار با Claude زبان ۱ در آذر

```زبان ۲
cd /home/sadegh/karafzar/azar
claude
```

> قاعده‌ی مسیر: پرامپت‌ها این‌جا (`prompts/master/libraries/azar/`) هستند و کد در پوشه‌ی جدا؛ `prompts/master/libraries/README.md` را ببین.

## اولین بار
```
CLAUDE.md، REQUIREMENTS.md، PHASES.md، prompts/MASTER.md، prompts/_QUALITY.md، prompts/_SELFCHECK.md، prompts/_HARDWARE.md و docs/design/STATUS.md را کامل بخوان.
بعد /home/sadegh/karafzar/ghoghnoos-lang/prompts/master/OWNER_WISHES.md و tracks/T24-ecosystem-azar.md را بخوان.
اگر مخزن git نیست، git init و کامیت اولیه بزن. سپس دروازه‌ی زبان را اجرا کن: prompts/detail/gate-language.md با LANG_ROOT=/home/sadegh/karafzar/ghoghnoos-lang.
نتیجه را در docs/design/LANGUAGE_GATE.md بنویس. هر بند FAIL را با شناسه‌ی چک‌لیست زبان (جدول T24) گزارش کن و کد کتابخانه ننویس تا GATE: PASS شود.
```

## هر نشست بعدی (یا اجرای خودکار)
```
CLAUDE.md و docs/design/STATUS.md را بخوان، طبق prompts/MASTER.md از اولین گام ناتمام prompts/ORDER.txt ادامه بده، و پایان کار STATUS.md را به‌روز کن.
```
اجرای خودکار همه‌ی گام‌ها (با بازبین مستقل):
```زبان ۲
export LANG_ROOT=/home/sadegh/karafzar/ghoghnoos-lang
tools/run-all.sh
```

## تا وقتی دروازه PASS نشده
کار در مخزن زبان است: آنجا Claude زبان ۱ را با پیام «شروع هر نشست» `prompts/master/SESSION_START.md` اجرا کن تا بندهای FAIL را بسازد.

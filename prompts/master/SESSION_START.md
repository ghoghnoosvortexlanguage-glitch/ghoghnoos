# پیام‌هایی که به Claude Code می‌دهی

> **با VS Code:** File ← Open Folder ← پوشه‌ی پروژه (مثلاً `/home/sadegh/karafzar/qoqnoos-lang`) را باز کن، پنل Claude Code را باز کن و پیام را همان‌جا بفرست. دستورهای bash (مثل تغییر نام پوشه) را در Terminal خود VS Code بزن.

## ۱. اولین بار (فقط یک بار، بعد از کپی پوشه در مخزن)
```
پوشه‌ی prompts/master/ را کامل بخوان: اول MASTER_PROMPT.md، بعد STATE_AUDIT.md، ROADMAP.md، CHECKLIST.md ، tracks/T00-hygiene-docs.md، LANGUAGES_LIST.md و tracks/T21-every-language-capability.md (قابلیت کامل تک‌تک ۲۷۲ زبان فهرست من).
بعد CLAUDE.md و docs/ را طبق MASTER_PROMPT بخوان. سپس:
۱) طبق CLAUDE_MD_ADDITION.md، با پشتیبان، بخش «طرح اصلی» را به CLAUDE.md اضافه کن.
۲) docs/NEXT.md را بساز.
۳) ترک T00 را شروع کن و تا پایانش پیش برو.
در پایان گزارش فارسی طبق بخش ۹ MASTER_PROMPT بده.
```

## ۱ب. یک بار، بعد از به‌روزرسانی طرح در 2026-11-03 (افزوده‌ها: خواسته‌ها، کتابخانه‌ی آذر، سرعت، امنیت بیشتر)
```
طرح اصلی به‌روز شده است. این‌ها را کامل بخوان: prompts/master/OWNER_WISHES.md، prompts/master/LEGACY_PHASES.md، prompts/master/libraries/README.md،
prompts/master/libraries/COVERAGE_MAP.md، tracks/T22-performance-roofline.md، tracks/T24-ecosystem-azar.md، و بخش‌های تازه‌ی CHECKLIST (۲۲ تا ۲۶)، libraries/LIBRARIES_LIST.md،
T17 (S9 تا S16) و T03 (G410 تا G417). سپس:
۱) git status را ببین و تغییرات prompts/master، CLAUDE.md، docs/WORKFLOW.md و language/tools/docs_check.qq را بررسی کن؛ docs_check و ci را اجرا کن و جدا کامیت بزن
   (پرامپت‌های قدیمی ۰۰ تا ۱۹ عمداً به _backup/2026-11-03-old-prompts/ رفته‌اند).
۲) اگر چیزی در این افزوده‌ها با کد یا مستندات تناقض دارد، فهرست کن و در DECISIONS ثبت کن.
۳) docs/NEXT.md را با این افزوده‌ها هماهنگ کن و از همان ترک فعال (T10) ادامه بده.
در پایان گزارش فارسی طبق بخش ۹ MASTER_PROMPT بده.
```

## ۲. شروع هر نشست تازه (همیشه همین)
```
پروتکل «فراموش نکن» در prompts/master/MASTER_PROMPT.md را اجرا کن: MASTER_PROMPT، CLAUDE.md، docs/NEXT.md و CHECKLIST را بخوان،
ترک فعال را از docs/NEXT.md بردار، فایل ترکش را بخوان و از همان قدم بعدی ادامه بده. در پایان نشست NEXT و CHECKLIST و PROGRESS را به‌روز کن و کامیت بزن.
```

## ۳. وقتی می‌خواهی ترک خاصی را جلو بیندازی
```
ترک فعال را به Txx تغییر بده (دلیل: ...). docs/NEXT.md را به‌روز کن، فایل tracks/Txx را بخوان و شروع کن.
```

## ۴. وقتی به سؤال باز پاسخ دادی
```
پاسخ سؤال Q1 (یا Q2...): <پاسخ تو>. این را در docs/REQUIREMENTS.md (بخش تازه) و docs/DECISIONS.md ثبت کن و برنامه‌ی ترک مربوط را با آن هماهنگ کن.
```

## ۵. وقتی حس کردی Claude Code از مسیر خارج شده
```
بایست. MASTER_PROMPT بخش ۳ (قواعد سخت) و ۷ (Definition of Done) را دوباره بخوان. بگو کدام قاعده را رعایت نکردی و اصلاحش کن.
```

## ۶. برای بازبینی دوره‌ای (مثلاً هر ده نشست)
```
STATE_AUDIT.md را از نو بساز: همه‌ی ویژگی‌های CHECKLIST را با اجرای واقعی bin/qoqnoos بررسی کن، تیک‌های نادرست را باز کن،
تناقض‌های تازه‌ی مستندات و کد را فهرست کن، و ROADMAP را اگر لازم است به‌روز کن (تغییر را در DECISIONS ثبت کن).
```

## ۷. کتابخانه‌ی آذر (پیش از اولین بار: `cd /home/sadegh/karafzar && mv hamegan azar && mv UniversalVision azar-bina`) (`/home/sadegh/karafzar/azar`)
در همان پوشه Claude Code را باز کن و پیام «اولین بار» فایل `prompts/master/libraries/azar/START.md` را بده. ترتیب: اول زبان (این مخزن) تا دروازه‌ی G.1 آذر PASS شود.

## ۸. آذر بینا (`/home/sadegh/karafzar/azar-bina`)
بعد از اینکه گام‌های پیش‌نیاز آذر VERIFIED شدند، در همان پوشه Claude Code را باز کن و پیام «اولین بار» فایل `prompts/master/libraries/azar-bina/START.md` را بده.

## ۹. وقتی خواسته‌ی تازه داری
```
این خواسته‌ی تازه‌ی من است: <متن>. آن را با شماره‌ی بعدی (W-xx) و متن خودم در prompts/master/OWNER_WISHES.md ثبت کن،
جایش را در ترک‌ها و CHECKLIST مشخص کن (سطر تازه با شناسه)، و اگر به آذر یا آذر بینا مربوط است CLAUDE.md آن‌ها را هم به‌روز کن.
```

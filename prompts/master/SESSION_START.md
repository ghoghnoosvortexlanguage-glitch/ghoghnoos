# پیام‌هایی که به Claude Code می‌دهی

## ۱. اولین بار (فقط یک بار، بعد از کپی پوشه در مخزن)
```
پوشه‌ی prompts/master/ را کامل بخوان: اول MASTER_PROMPT.md، بعد STATE_AUDIT.md، ROADMAP.md، CHECKLIST.md ، tracks/T00-hygiene-docs.md، LANGUAGES_LIST.md و tracks/T21-every-language-capability.md (قابلیت کامل تک‌تک ۲۷۲ زبان فهرست من).
بعد CLAUDE.md و docs/ را طبق MASTER_PROMPT بخوان. سپس:
۱) طبق CLAUDE_MD_ADDITION.md، با پشتیبان، بخش «طرح اصلی» را به CLAUDE.md اضافه کن.
۲) docs/NEXT.md را بساز.
۳) ترک T00 را شروع کن و تا پایانش پیش برو.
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

# زبان ققنوس

زبان برنامه‌نویسی ققنوس **کاملاً با خود ققنوس** نوشته و ساخته می‌شود: lexer، parser، بررسی نوع، مفسر، کدساز ماشین x86-64،
runtime، جمع‌آوری زباله، گرافیک و پنجره، محیط برنامه‌نویسی و ابزارها. هیچ زبان یا ابزار دیگری برای ساخت لازم نیست (D-065).

## ساخت و اجرا (Linux x86-64)

```bash
bash scripts/build.sh            # bin/qoqnoos و bin/qoqnoos-ide، فقط با ققنوس (از bootstrap/qoqnoos)
bin/qoqnoos run برنامه.qq        # بررسی نوع و اجرا
bin/qoqnoos build برنامه.qq      # فایل اجرایی بومی
bin/qoqnoos-ide [پوشه‌ی پروژه]    # محیط ققنوس
bash scripts/ci.sh               # همه‌ی آزمون‌ها
```

- منبع کامپایلر: `selfhost/` (ورودی: `selfhost/qq.qq`). بعد از تغییرش: `bash scripts/build.sh --update-bootstrap`.
- `bootstrap/qoqnoos` کامپایلر ققنوسِ ازپیش‌ساخته است؛ ساخت هر بار بررسی می‌کند کامپایلر ساخته‌شده با خودش همان باشد.


## هویت و مجوز

- اسم‌های رسمی بخش‌ها: `docs/IDENTITY.md`
- مجوز: استفاده‌ی رایگان برای همه، بدون حق تغییر (`LICENSE`)
- سیاست اسم و لوگو: `TRADEMARK.md`

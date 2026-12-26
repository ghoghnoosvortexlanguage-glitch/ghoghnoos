# زبان ققنوس

زبان برنامه‌نویسی ققنوس **کاملاً با خود ققنوس** نوشته و ساخته می‌شود: lexer، parser، بررسی نوع، مفسر، کدساز ماشین x86-64،
runtime، جمع‌آوری زباله، گرافیک و پنجره، محیط برنامه‌نویسی و ابزارها. هیچ زبان یا ابزار دیگری برای ساخت لازم نیست (D-065).

## ساخت و اجرا (Linux x86-64)

```bash
bash scripts/build.sh            # bin/ghoghnoos و bin/ghoghnoos-ide، فقط با ققنوس (از language/seed/ghoghnoos)
bin/ghoghnoos run برنامه.gh        # بررسی نوع و اجرا
bin/ghoghnoos build برنامه.gh      # فایل اجرایی بومی
bin/ghoghnoos-ide [پوشه‌ی پروژه]    # محیط ققنوس
bash scripts/ci.sh               # همه‌ی آزمون‌ها
```

- `language/seed/ghoghnoos` کامپایلر ققنوسِ ازپیش‌ساخته است؛ ساخت هر بار بررسی می‌کند کامپایلر ساخته‌شده با خودش همان باشد.
  بعد از تغییر کامپایلر: `bash scripts/build.sh --update-seed`.

## دریافت بذر کامپایلر

اگر `language/seed/ghoghnoos` را ندارید، فایل `ghoghnoos` را از Releases مخزن (تگ `seed-v1`) دانلود کنید و در `language/seed/` بگذارید:

```bash
mkdir -p language/seed
chmod +x language/seed/ghoghnoos
sha256sum language/seed/ghoghnoos
```

خروجی باید دقیقاً این باشد:

```text
f4253237c64202a77d16901b502dfdd0a415a43df6f2a2350a9fd970ebc356a3  language/seed/ghoghnoos
```

## بخش‌ها

| پوشه | چیست |
|---|---|
| `language/compiler/` | زبان: کامپایلر (`ghoghnoos.gh` ورودی خط فرمان)، lexer، parser، بررسی نوع، مفسر، کدساز x86-64، runtime (`prelude.gh`) |
| `language/i18n/` | پیام‌های کامپایلر به ۳۰ زبان |
| `language/tests/` | آزمون‌های زبان (خروجی، خطا، کد بومی، گرافیک، سیستم، مرجع‌ها) |
| `language/tools/` | ابزارهای زبان: بررسی ترجمه‌ها، بنچمارک، تولید جدول توابع داخلی |
| `language/seed/` | کامپایلر ازپیش‌ساخته برای نخستین ساخت |
| `ide/` | محیط ققنوس (`main.gh`)، ترجمه‌های رابط، نمونه‌ی پروژه، برگه‌های بازبینی ترجمه، ابزارهایش |
| `extension/vscode/` | اکستنشن VS Code که برنامه‌ی ققنوس `build.gh` می‌سازد |
| `assets/` | نشان ققنوس (مشترک) |
| `scripts/`، `docs/`، `bin/` | ساخت و آزمون، مستندات، خروجی ساخت (در git نیست) |

تازه‌کار هستی؟ از `docs/TUTORIAL.md` شروع کن: آموزش گام‌به‌گام فارسی از صفر، و هر نمونه‌اش با کامپایلر واقعی سنجیده می‌شود (`scripts/tutorial-check.sh` در CI).


## هویت و مجوز

- اسم‌های رسمی بخش‌ها: `docs/IDENTITY.md`
- مجوز: استفاده‌ی رایگان برای همه، بدون حق تغییر (`LICENSE`)
- سیاست اسم و لوگو: `TRADEMARK.md`

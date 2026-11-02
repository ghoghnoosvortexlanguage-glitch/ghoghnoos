# محیط توسعه‌ی ققنوس (Qoqnoos Compiler)

![تصویر محیط](ide-screenshot.png)

- **کد:** `ide/main.qq`، کامل به زبان ققنوس (حدود ۹۰۰ خط، کد انگلیسی، رابط فارسی). آیکون: `assets/qoqnoos-icon.png`.
- **اجرا:** `./target/release/qoqnoos run ide/main.qq [پوشه‌ی پروژه]`. پیش‌فرض پروژه `ide/sample` است.
- **بدون پنجره (آزمون و تصویر):** `qoqnoos run ide/main.qq [پروژه] --snapshot out.png`. رویدادها از متغیر محیطی
  `QQ_EVENTS` با جداکننده‌ی `;` خوانده می‌شوند، مثلاً `QQ_EVENTS="key:F5:-;move:470:184"`.
- **آزمون خودکار:** `scripts/ide-smoke.sh` (در `scripts/ci.sh` هست).

## قابلیت‌ها
| بخش | چه می‌کند |
|---|---|
| نوار عنوان | لوگوی ققنوس، کشیدن پنجره، کوچک/بزرگ/بستن (پنجره بدون قاب سیستم) |
| منوها | فایل، ویرایش، نما، اجرا، ابزارها، تنظیمات، راهنما (فهرست بازشو) |
| نوار ابزار | جدید، باز کردن، ذخیره، کامپایل (`check`)، اجرا (`run`)، اشکال‌زدایی (`tokens`)، توقف، تنظیمات، درباره |
| مدیریت پروژه | درخت پوشه‌ها با باز/بسته شدن، جستجوی نام فایل |
| ویرایشگر | تب‌ها، شماره‌ی خط، رنگ‌آمیزی نحوی (توکن‌ساز به ققنوس)، مکان‌نما، تورفتگی خودکار بعد از `:`، Backspace یک سطح تورفتگی، اسکرول با چرخ موس، متن فارسی درون رشته‌ها با شکل و جهت درست |
| خروجی | تب‌های خروجی، خطاها (n)، هشدارها (n)، پیام‌ها؛ خط خطا در ویرایشگر قرمز می‌شود |
| ابزارهای کمکی | مخزن‌ها، تحلیل کد، گزارش خطا، پیکربندی، راهنمای زبان (`docs/SPEC.md`)، نمونه کدها |
| خروجی‌ها | فهرست فایل‌های اجرایی بومی ساخته‌شده در `build/` |
| نوار وضعیت | وضعیت، UTF-8، سطر و ستون، نوع پایان خط |

کلیدها: `F7` کامپایل، `F5` اجرا، `Ctrl+B` ساخت بومی، `Ctrl+S` ذخیره، `Ctrl+N` فایل جدید، `Ctrl+Q` خروج،
`Ctrl+=`/`Ctrl+-` اندازه‌ی متن، `Esc` بستن منو. برنامه‌ها با مهلت ۱۰ ثانیه اجرا می‌شوند.

## معماری (D-036)
- بذر Rust فقط اولیه‌های سطح پایین را می‌دهد، فقط با std و بدون هیچ crate:
  `src/plat/x11.rs` (پروتکل X11 مستقیم روی سوکت، آیکون `_NET_WM_ICON`)، `src/plat/png.rs` (inflate و PNG)،
  `src/plat/font.rs` (TrueType: cmap، glyf، GSUB، راسترایزر)، `src/plat/text.rs` (شکل اتصال حروف، دوجهته‌سازی)، `src/plat/mod.rs` (بوم و رسم).
- همه‌ی منطق محیط (چیدمان، رویدادها، درخت، ویرایش، رنگ‌آمیزی، کامپایل/اجرا) در `ide/main.qq` است.
- پس‌زمینه‌ی سنگین یک بار کشیده و در لایه‌ی ۰ ذخیره می‌شود؛ هر رویداد فقط لایه‌ی پویا را می‌کشد.

## توابع داخلی جدید (فقط مفسر)
- **رشته:** `substr` `find` `char_at` `char_code` `from_code` `line_at` `line_count` `set_line` `insert_line` `remove_line`
  `part` `part_count` `replace` `starts_with` `ends_with` `contains` `trim` `repeat` `is_letter` `is_digit` `fa_digits` `min` `max` `abs`
- **سیستم:** `read_file` `write_file` `exists` `is_dir` `list_dir` `make_dir` `run_cmd(prog, args_by_newline, timeout_ms)` `exit_code`
  `self_exe` `arg` `arg_count` `env` `time_ms` `sleep_ms` `base_name` `dir_name` `join_path` `abs_path`
- **رابط گرافیکی:** `win_open(title, w, h, icon_png)` `canvas_open` `win_w` `win_h` `next_event(timeout_ms)` `present`
  `fill_rect` `fill_rrect` `stroke_rrect` `glow` `gradient` `fill_circle` `draw_line` `fill_triangle` `load_image` `image_w` `image_h`
  `draw_image` `draw_text(s, x, y, size, color, style)` `draw_text_range` `text_width` `caret_x` `hit_index` `clip` `unclip`
  `layer_save` `layer_restore` `save_png` `win_drag` `win_minimize` `win_maximize`.
  رنگ‌ها `0xAARRGGBB`. سبک متن: ۰ معمولی، ۱ ضخیم، ۲ هم‌عرض (کد).
- **رویدادها (متن):** `""` (مهلت تمام شد)، `close`، `expose`، `resize:W:H`، `move:X:Y`، `down:X:Y:B`، `up:X:Y:B`، `wheel:X:Y:±1`،
  `key:NAME:MODS` (مثل `key:s:ctrl`، `key:Return:-`)، `char:TEXT`.

## محدودیت‌ها و راستی‌آزمایی
- راستی‌آزمایی‌شده روی Linux (Ubuntu 26.04، GNOME Wayland با XWayland): پنجره، عنوان، کلاس و آیکون (با `xprop`)، و رسم با حالت snapshot.
- **راستی‌آزمایی‌نشده:** تایپ واقعی با صفحه‌کلید فارسی در پنجره، کشیدن پنجره و بزرگ‌کردن در mutter، Windows و macOS (پشتیبانی نمی‌شوند).
- هنوز ندارد: انتخاب متن، کپی/چسباندن، undo، اجرای ناهمگام با توقف واقعی، چند پنجره، Wayland بومی.

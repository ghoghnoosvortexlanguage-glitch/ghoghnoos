# جزئیات فاز 4: پلتفرم

## گام 4.1 پنجره روی X11 (پروتکل مستقیم)
تحویلی: اتصال سوکتی به X server (بدون Xlib/XCB)، احراز هویت (MIT-MAGIC-COOKIE)، ساخت پنجره، رویدادها،
extensionهای XInput2، XRandR، XKB، Present، MIT-SHM، DPI.
دقت: پیاده‌سازی از مشخصات رسمی پروتکل X11؛ تست روی Xvfb و X واقعی.
امنیت: اعتبارسنجی همه‌ی پاسخ‌های سرور (طول، اندیس)، بدون اعتماد به داده‌ی سرور؛ حد حافظه.
سرعت: تأخیر رویداد تا برنامه اندازه‌گیری؛ batching درخواست‌ها.

## گام 4.2 پنجره روی Wayland
تحویلی: wire protocol، wl_display/registry/compositor/shm/seat، xdg-shell، decoration، fractional-scale،
viewporter، text-input، primary-selection؛ تولید binding از زبان ۱های رسمی پروتکل با ابزار خودمان.
دقت: تست روی دو compositor (GNOME و KDE یا Sway)؛ مدیریت destroy و حالت‌های مرزی.
امنیت: اعتبارسنجی fd ارسالی، بافر مشترک با حد اندازه؛ بدون اعتماد به شناسه‌ی سرور.
سرعت: frame callback و pacing دقیق.

## گام 4.3 پنجره روی Windows
تحویلی: Win32 مستقیم با FFI: کلاس پنجره، پیام‌ها، DPI per-monitor v2، raw input، تغییر اندازه روان،
تمام‌صفحه‌ی بدون حاشیه، DWM.
دقت: رفتار minimize/restore/DPI change؛ تست روی Windows 10 و 11.
امنیت: هندل‌ها بسته شوند؛ بدون DLL hijacking (بارگذاری از مسیر سیستم).

## گام 4.4 ورودی و IME
تحویلی: صفحه‌کلید (scancode/keycode/متن)، چیدمان فارسی، IME (ibus/fcitx/Wayland text-input، TSF ویندوز)،
ماوس raw/capture، لمس چندنقطه‌ای، قلم، گیم‌پد (evdev/XInput/HID)، haptic.
دقت: تایپ فارسی کامل (ZWNJ، اعداد)، ترکیب کلید مرده؛ جدول انطباق کدهای کلید.
امنیت: بافر متن محدود؛ بدون اجرای دستور از ورودی.
سرعت: تأخیر ورودی < هدف؛ polling گیم‌پد با نرخ بالا.

## گام 4.5 کلیپ‌بورد، drag&drop، دیالوگ‌ها
تحویلی: متن/تصویر/فایل، drag&drop، دیالوگ فایل/پیام (portal در لینوکس)، اعلان، tray.
امنیت: محدودیت اندازه‌ی کلیپ‌بورد، نوع MIME تأییدشده، دیالوگ فایل از طریق portal در sandbox.

## گام 4.6 صدای دستگاه
تحویلی: PipeWire/PulseAudio/ALSA، WASAPI، CoreAudio (اسکلت)؛ enumerate، hotplug، تأخیر کم، resample.
دقت: نمونه‌ی موج سینوسی بدون glitch (تحلیل طیفی)؛ underrun شناسایی.
سرعت: تأخیر خروجی ≤ هدف TARGETS.

## گام 4.7 دسترس‌پذیری
تحویلی: درخت دسترس‌پذیری و اتصال به AT-SPI و UIA (حداقل نقش‌ها، نام، حالت، عمل).
دقت: تست با screen reader (Orca/NVDA) روی نمونه.

## گام 4.8 پذیرش نهایی فاز 4
- برنامه‌ی نمونه روی X11، Wayland و Windows: چندمانیتور، DPI، ورودی فارسی، clipboard، صدا؛ مصرف CPU
  idle < ۰.۵٪؛ ۲۴ ساعت بدون crash/نشت.

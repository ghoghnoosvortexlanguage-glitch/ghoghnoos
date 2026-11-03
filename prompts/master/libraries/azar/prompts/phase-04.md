# فاز 4: پلتفرم (پنجره، ورودی، صدای دستگاه)

پیش‌نیاز: فاز 2.
منابع: پروتکل X11 و پروتکل‌های Wayland (XML رسمی)، مستندات Win32، مستندات Cocoa،
مستندات Android NDK. ارتباط با سرور X/Wayland را خودمان از طریق سوکت پیاده‌سازی کن.

گام‌ها:
1. پنجره: ایجاد، تغییر اندازه، تمام‌صفحه، بدون‌حاشیه، چند پنجره، چند مانیتور، DPI و scale
   کسری، نرخ تازه‌سازی، رویدادها با مدل صف ناهمگام. Linux: X11 و Wayland (xdg-shell،
   decoration، fractional-scale)؛ Windows؛ سپس macOS و Android به‌عنوان اسکلت.
2. ورودی: صفحه‌کلید (scancode و keycode و متن با IME، چیدمان فارسی/چندزبانه)، ماوس (raw،
   capture)، لمس چندنقطه‌ای، قلم با فشار، گیم‌پد (XInput/evdev/HID)، لرزش (haptic)، سنسور حرکت.
3. دسترسی‌پذیری: درخت دسترس‌پذیری و اتصال به AT-SPI و UIA (حداقل اسکلت).
4. کلیپ‌بورد (متن/تصویر)، drag&drop، دیالوگ فایل/پیام، اعلان، آیکن tray.
5. صدای دستگاه (src/platform/audio_device): ALSA/PipeWire/PulseAudio، WASAPI، CoreAudio،
   تأخیر کم، enumerate دستگاه‌ها، hotplug.
6. قابلیت «سطح رندر»: ایجاد native handle برای Vulkan/D3D12 surface (به فاز 5 تحویل می‌شود).

پذیرش:
- برنامه‌ی نمونه: پنجره‌ی چندمانیتوره با ورودی و clipboard روی X11، Wayland و Windows.
- تأخیر ورودی تا رویداد اندازه‌گیری و ثبت؛ مصرف CPU در حالت idle < ۰.۵٪.
- تایپ فارسی با IME درست؛ تغییر DPI زنده بدون خرابی.
- صدا: پخش موج سینوسی با تأخیر خروجی ≤ هدف TARGETS.md.
ریسک: اختلاف رفتار Wayland compositorها؛ روی GNOME و KDE هر دو تست شود.

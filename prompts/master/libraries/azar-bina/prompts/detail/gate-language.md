# دروازه‌ی زبان (قبل از هر فاز کتابخانه)

هدف: تأیید می‌کند که زبان ققنوس واقعاً برای نوشتن این کتابخانه کافی، سریع و امن است.
مخزن زبان: مسیر در متغیر محیطی LANG_ROOT (در پیام شروع داده می‌شود).

## گام G.1 بازرسی قابلیت‌ها با برنامه‌ی واقعی
برای هر مورد یک برنامه‌ی تست کوچک بنویس، با کامپایلر واقعی کامپایل و اجرا کن (نه فقط خواندن کد).
فهرست الزامی (هرکدام: PASS/FAIL با شواهد):
- خودمیزبانی: کامپایلر ققنوس با خودش کامپایل می‌شود و خروجی مرحله‌ی دوم = مرحله‌ی سوم (بیت‌به‌بیت).
- سیستم نوع: struct/enum/union، generics با تخصیص مستقیم (monomorphization)، trait/interface،
  sum types با pattern match کامل، const generics، نوع‌های عدد ۸ تا ۱۲۸ بیتی، f16/bf16.
- مالکیت و امنیت حافظه: بررسی مرز، سرریز checked، مالکیت/قرض‌گیری یا معادل، بدون use-after-free،
  بدون data race در کد امن؛ `unsafe` محدود و قابل‌ممیزی.
- کنترل چینش: repr C، packed، align، آرایه‌ی ثابت در struct، bitfield، offsetof/sizeof زمان‌کامپایل.
- FFI: calling conventionها (C، stdcall، win64، sysv)، اشاره‌گر تابع، callback، dlopen، variadic.
- ماشین‌سطح: atomic با مدل حافظه، intrinsicهای SIMD (SSE/AVX/NEON/WASM)، inline assembly یا
  intrinsic معادل، prefetch، rdtsc/cycle counter، سازوکار cpuid.
- همزمانی: thread، TLS، atomics، (async/coroutine در سطح زبان یا قابل‌ساخت روی کتابخانه).
- اجرای زمان‌کامپایل: const eval قوی، تولید کد (macro/comptime) برای bindingها و جدول‌ها.
- ماژول و بسته‌بندی: ماژول، visibility، import، نسخه‌بندی، ساخت افزایشی.
- ابزار: debug info (DWARF/PDB)، پیام خطای دقیق، formatter، تست‌رانر، بنچمارک، cross-compile
  (حداقل Linux x86-64 و aarch64 و Windows)، WASM هدف (حداقل اسکلت).
- بهینه‌سازی: inlining، constant propagation، DCE، LTO، vectorization حلقه‌ی ساده؛ کدی با سرعت
  هم‌سطح C در ۵ میکروبنچمارک (حلقه‌ی ضرب ماتریس، hash، sort، memcpy، parse رشته) — اعداد ثبت شود.
- سرعت کامپایل: ساخت ۱۰۰ هزار خط کد < هدف (در TARGETS).
- پایداری: ۱۰۰۰ برنامه‌ی تست زبان (بخش conformance زبان) ۱۰۰٪ پاس؛ fuzz کامپایلر ۲ ساعت بدون crash.

## گام G.2 تصمیم دروازه
- اگر همه‌ی موارد PASS: در docs/design/LANGUAGE_GATE.md خط `GATE: PASS` و تاریخ و هش commit کامپایلر بنویس.
- اگر مواردی FAIL: `GATE: FAIL` + فهرست؛ سپس همان‌ها را در مخزن زبان رفع کن (برگشت به G.1)
  تا PASS شود. هرگز با دور زدن (مثلاً انتقال کد به زبان دیگر) عبور نکن.
- هر بار کامپایلر تغییر کرد، هش آن را در فایل gate ثبت کن؛ اگر هش با کامپایلر فعلی نخواند،
  دروازه باید دوباره اجرا شود.

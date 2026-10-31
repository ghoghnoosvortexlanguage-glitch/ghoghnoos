# فاز ۰۵: فرمت‌های اجرایی و هدف‌ها (ELF پویا، PE، Mach-O، ARM64، WebAssembly)

## هدف
تولید فایل اجرایی برای همه‌ی سیستم‌عامل‌ها بدون linker بیرونی، و cross-compile (R-022، R-024، R-033).

## کارها
1. **ELF کامل**: بخش‌های جدا با W^X (کد: خواندن+اجرا، داده: خواندن+نوشتن)، جدول نمادها، و مهم‌تر
   **اتصال پویا**: PT_INTERP، `.dynamic`، `.dynsym`، relocation ها و DT_NEEDED تا برنامه‌های سیمرغ بتوانند
   کتابخانه‌های سیستم و درایور (مثل libvulkan.so.1) را بارگذاری کنند. هم حالت ایستا و هم پویا.
   تولید کتابخانه‌ی مشترک (.so) هم لازم است.
2. **PE/COFF** برای Windows x64: DOS stub، جدول import (kernel32.dll و دیگر DLL ها)، بخش‌ها، relocation، خروجی .exe و .dll،
   قرارداد فراخوانی Windows x64 و shadow space.
3. **Mach-O** برای macOS و iOS (x86-64 و arm64): load commands، dyld info، import از libSystem و frameworks،
   امضای ad-hoc (لازم برای arm64)، خروجی اجرایی و dylib. (راستی‌آزمایی نهایی فقط روی مک ممکن است؛ این را در PROGRESS.md صریح بنویس.)
4. **backend ARM64 (AArch64)**: انکودر، انتخاب دستور، تخصیص ثبات، قرارداد AAPCS64، NEON؛ برای Linux، Android، macOS، iOS، Windows ARM.
5. **backend WebAssembly**: فرمت باینری WASM کامل (types، functions، memory، tables، globals، exports)،
   ساختار کنترلی ساختاریافته (stackifier)، SIMD، و WASI برای اجرا خارج از مرورگر. تولید glue برای JS.
6. گزینه‌ی `--target` (مثلاً x86_64-linux، aarch64-linux، x86_64-windows، aarch64-macos، wasm32) و `simorgh targets`.
7. تست: Linux x86-64 مستقیم؛ ARM64 با qemu-user؛ PE با wine (اگر هست)؛ WASM با اجراکننده‌ی WASM ساده‌ی خودنوشت
   (مفسر کوچک WASM در Rust برای تست) و در صورت وجود node؛ هر چیزی که راستی‌آزمایی نشد در PROGRESS.md علامت بخورد.
8. بیلد تکرارپذیر (reproducible): دو بار ساخت، دو فایل بایت‌به‌بایت یکی؛ تست خودکار.

## تعریف انجام‌شدن
برنامه‌ی نمونه (fib، رشته‌ها) برای ۵ هدف ساخته می‌شود؛ حداقل Linux x86-64، Linux ARM64 و WASM اجرا و تأیید شده‌اند.

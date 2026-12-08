# فاز 14: ابزار، FFI، package manager، WASM

پیش‌نیاز: همه‌ی فازهای قبل (حداقل هسته).
منابع: مشخصات زبان ۱ (core spec)، مشخصات DWARF، DAP و LSP (microsoft spec)،
مشخصات SPDX/CycloneDX، TUF/Sigstore-مفهومی، مشخصات ABI سیستم‌ها (System V، Win64، AAPCS).

گام‌ها:
1. package manager (نام اختصاصی ققنوس): registry، نسخه‌ی معنایی، حل وابستگی (PubGrub-مفهومی)،
   lockfile، امضای بسته، تأیید یکپارچگی، mirror، قابلیت آفلاین، گزارش آسیب‌پذیری.
2. cross-compile: هدف‌ها: Linux/Windows/macOS/Android/iOS/WASM؛ sysroot خودکار؛ تست روی QEMU؛
   ساخت قطعی (reproducible) و گزارش SBOM.
3. FFI: صادرکردن C ABI پایدار، تولید خودکار هدر و bindingهای زبان ۲ (ctypes-سطح)، زبان ۳،
   زبان ۴، WASM؛ مدیریت مالکیت و خطا در مرز.
4. WASM: بک‌اند کامپایلر برای WASM/WASI؛ runtime WASM (interpreter + JIT/AOT) برای افزونه‌ها؛
   sandbox با مدل capability.
5. ابزار توسعه: LSP کامل (تکمیل، رنگ‌آمیزی، رفتن به تعریف، refactor)، DAP debugger، فرمت DWARF،
   formatter، linter، profiler یکپارچه (CPU/GPU/حافظه)، doc generator دوزبانه.
6. مهاجرت: راهنما و مبدل‌های کمکی از C/زبان ۴/زبان ۳/زبان ۵ به ققنوس برای APIهای رایج.
7. تله‌متری اختیاری و محلی؛ feature flag؛ سیستم پیکربندی.
8. record/replay: ضبط ورودی و زمان‌بندی برای بازتولید باگ.

پذیرش:
- نصب/انتشار بسته با امضا؛ ساخت دو بار از یک منبع → هش یکسان.
- فراخوانی کتابخانه از پایتون و C با تست ABI؛ WASM runtime پاس‌کردن testsuite رسمی WASM (spec tests).
- LSP: زمان پاسخ تکمیل < ۵۰ms روی پروژه‌ی بزرگ؛ DAP: breakpoint، step، inspect درست.

# جزئیات فاز 14: ابزار، FFI، package manager، WASM

## گام 14.1 هسته‌ی package manager
تحویلی: مانیفست، semver، حل وابستگی (PubGrub-مفهومی با پیام تعارض روشن)، lockfile، workspace، feature، حالت آفلاین، cache محتوا-محور.
آزمون: ۱۰۰۰ گراف وابستگی تصادفی در برابر حل‌کننده‌ی brute force کوچک؛ سرعت حل.

## گام 14.2 registry، امضا، زنجیره‌ی تأمین
تحویلی: registry خصوصی (فقط شرکت مالک)، انتشار بسته‌های باینری امضاشده (Ed25519) با هش، لاگ شفافیت داخلی، تأیید امضا و هش در نصب و در زمان بارگذاری، mirror داخلی، حالت آفلاین، گزارش آسیب‌پذیری.
امنیت: حمله‌های typosquatting، dependency confusion، rollback attack → کنترل‌ها و تست؛ کلید امضا فقط روی ماشین/سخت‌افزار امن مالک؛ threat model.
مجوز: هر بسته LICENSE اختصاصی را همراه دارد و نصب بدون پذیرش آن ممکن نیست.

## گام 14.3 cross-compile و ساخت قطعی
تحویلی: هدف‌های Linux/Windows/macOS/Android/iOS/WASM، sysroot خودکار، تست روی QEMU، ساخت reproducible (زمان/مسیر/ترتیب حذف)، SBOM (SPDX/CycloneDX).
آزمون: دو ساخت در دو ماشین/مسیر = هش یکسان.

## گام 14.4 C ABI و تولید header
تحویلی: صادرات تابع/ساختار با ABI پایدار، تولید header خودکار، نسخه‌ی ABI، مدیریت مالکیت و خطا در مرز (کد خطا + پیام)، callback.
آزمون: برنامه‌ی C/زبان ۱ مرجع؛ ABI check ابزاری.

## گام 14.5 bindingها (زبان ۲، زبان ۳، WASM/JS)
تحویلی: تولید خودکار از متادیتا؛ زبان ۲ (ctypes-سطح، بدون وابستگی)، زبان ۳ (-sys + wrapper امن)، JS/WASM؛ نمونه و تست هر کدام.
آزمون: تست یکسان سه زبان؛ نشت حافظه در مرز.

## گام 14.6 بک‌اند WASM/WASI
تحویلی: کامپایل غغنوس به زبان ۴ (core 2.0 + SIMD + threads + bulk memory)، WASI، ابزار ارتباط با JS.
آزمون: اجرای تست‌های کتابخانه‌ی اصلی در WASM.

## گام 14.7 runtime WASM
تحویلی: parser/validator مطابق مشخصات، interpreter سریع، AOT/JIT اختیاری، sandbox با capability، حد حافظه/زمان (fuel).
آزمون: testsuite رسمی WASM spec ۱۰۰٪؛ fuzz validator؛ امنیت: هیچ فرار از sandbox (تست مهاجم).

## گام 14.8 LSP
تحویلی: تکمیل، تعریف/ارجاع، rename، رنگ‌آمیزی semantic، diagnostics افزایشی، زبان ۵ action، فرمت.
سرعت: تکمیل < ۵۰ms روی پروژه‌ی بزرگ.

## گام 14.9 دیباگر (DAP + DWARF)
تحویلی: تولید DWARF 5 درست، DAP server، breakpoint/step/inspect/watch، دیباگ چندنخی و coroutine، نمایش نوع‌های غغنوس.
آزمون: سناریوهای دیباگ ۵۰گانه.

## گام 14.10 formatter، linter، docs
تحویلی: formatter قطعی، linter با قوانین امنیتی/سرعتی، تولید مستندات دوزبانه (فارسی/انگلیسی) با تست مثال‌ها (doctest).

## گام 14.11 sandbox و سیستم capability زمان‌اجرا
تحویلی: مدل مجوز (فایل/شبکه/پردازه/GPU)، اجرای افزونه‌ها محدود، seccomp/pledge-مفهومی/AppContainer-مفهومی.
آزمون: تلاش عمدی فرار.

## گام 14.12 record/replay و تله‌متری محلی
تحویلی: ضبط ورودی/زمان‌بندی/شبکه و بازپخش قطعی؛ تله‌متری اختیاری و محلی؛ feature flag.

## گام 14.13 پذیرش فاز 14
- نصب بسته‌ی امضاشده؛ ساخت reproducible؛ فراخوانی از زبان ۲ و C؛ WASM spec-tests؛ LSP/DAP.

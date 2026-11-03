# فاز 7: Render Graph و محاسبات GPU

پیش‌نیاز: فاز 5 و 6.
منابع: مقالات عمومی frame graph و مدیریت barrier؛ مشخصات sync Vulkan؛ مقالات GEMM/reduction/scan.

بخش A: Render Graph (src/gpu/rendergraph)
- تعریف پاس‌ها با اعلام ورودی/خروجی منابع (read/write)، ساخت گراف و حذف پاس‌های بی‌اثر.
- barrier و layout transition خودکار و بهینه (ادغام، split barrier)، مدیریت lifetime، aliasing
  حافظه‌ی transient، تخصیص queue (async compute/transfer) و semaphore خودکار.
- منابع import/export، history (فریم قبل)، بازسازی خودکار با تغییر اندازه.
- ابزار debug: dump گراف (متن/dot)، تایمینگ هر پاس، نمایش barrierها.

بخش B: محاسبات (src/gpu/compute)
- کتابخانه‌ی kernelهای آماده، نوشته‌شده با زبان shader خودمان: reduce، scan (prefix-sum)،
  sort (radix)، histogram، compact، transpose، convolution، GEMM تایل‌شده با shared memory و
  subgroup operations، softmax، layernorm، attention-سطح، FFT.
- بافر pooling، اجرای دسته‌ای، انتخاب خودکار دستگاه (CPU/GPU) و حتی تقسیم کار هر دو.
- API ساده: یک تابع «اجرای kernel روی داده» با upload/download خودکار برای کاربرد عمومی.
- تحلیل roofline: گزارش درصدی از اوج نظری (FLOPs و پهنای باند).

پذیرش:
- barrier اضافی: برای ۱۰ گراف نمونه تعداد barrier ≤ ۱۱۰٪ مقدار بهینه‌ی دستی؛ validation صفر خطا.
- aliasing: مصرف حافظه‌ی transient حداقل ۳۰٪ کمتر از بدون-aliasing در گراف نمونه‌ی deferred.
- GEMM: ≥ هدف TARGETS.md (مثلاً ۶۰٪ اوج FP32 GPU آزمون)، با درستی عددی در برابر مرجع CPU.
- sort/scan/reduce: سرعت ثبت‌شده در برابر محاسبه روی CPU (≥ هدف)؛ درستی ۱۰۰٪ روی ۱۰۰۰ ورودی تصادفی.

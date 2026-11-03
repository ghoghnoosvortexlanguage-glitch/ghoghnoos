# جزئیات فاز 7: Render Graph و محاسبات GPU

## گام 7.1 هسته‌ی Render Graph
تحویلی: تعریف پاس (raster/compute/copy) با اعلام ورودی/خروجی منابع؛ ساخت گراف؛ حذف پاس‌های بی‌اثر (culling)؛ منابع import/export/history؛ بازسازی خودکار با تغییر اندازه؛ dump متنی/dot.
آزمون: ۵۰ گراف نمونه (ساده تا deferred کامل)؛ گراف دارای حلقه خطای واضح بدهد؛ ترتیب اجرا قطعی.
سرعت: ساخت گراف ۱۰۰۰ پاس < ۱ms. امنیت: دسترسی به منبع اعلام‌نشده در پاس خطا.

## گام 7.2 حل‌کننده‌ی barrier/layout
تحویلی: محاسبه‌ی barrier و layout transition کمینه از روی دسترسی‌ها (read/write per subresource)، ادغام barrierها، split barrier، مدیریت aspect/mip/layer.
آزمون: هر گراف نمونه با لایه‌ی Khronos validation و validation خودمان بدون خطا؛ مقایسه‌ی تعداد barrier با نسخه‌ی دستی بهینه (≤ ۱۱۰٪).
سرعت: حل ۱۰۰۰ پاس < ۲ms.

## گام 7.3 lifetime و aliasing حافظه
تحویلی: تحلیل lifetime منابع transient، aliasing حافظه با allocator فاز 5 (heap مشترک)، تضمین عدم تداخل، پاک‌سازی/discard درست محتوا هنگام aliasing.
آزمون: گراف deferred نمونه حداقل ۳۰٪ کاهش حافظه‌ی transient؛ تست تداخل عمدی باید گرفته شود.

## گام 7.4 زمان‌بندی multi-queue
تحویلی: تخصیص پاس به queue (graphics/async compute/transfer)، semaphore خودکار (timeline)، ownership transfer، فشرده‌سازی پاس‌ها، heuristic هزینه.
آزمون: نتیجه‌ی تصویری با/بدون async یکسان؛ مقایسه‌ی زمان فریم.
امنیت: deadlock بین queueها در تست stress دیده نشود (۱ میلیون فریم).

## گام 7.5 کتابخانه‌ی کرنل: reduce/scan/sort/histogram/compact
تحویلی: به زبان shader خودمان؛ subgroup-aware؛ reduce، inclusive/exclusive scan، radix sort (key/key-value، ۳۲ و ۶۴ بیت)، histogram، stream compaction، transpose.
آزمون: تفاضلی با CPU روی ۱۰۰۰ ورودی تصادفی و اندازه‌های مرزی (۰، ۱، غیرتوان‌۲)؛ درستی ۱۰۰٪.
سرعت: sort/scan ≥ هدف TARGETS (درصد پهنای باند حافظه‌ی GPU)؛ ثبت.

## گام 7.6 GEMM
تحویلی: GEMM تایل‌شده با shared memory/subgroup-matrix در صورت وجود، دقت‌های fp32/fp16/bf16/int8، batched، epilogue fusion (bias، فعال‌سازی).
آزمون: درستی در برابر محاسبه‌ی دقت‌بالا روی CPU؛ خطای نسبی مستند به‌ازای dtype.
سرعت: ≥ ۶۰٪ اوج نظری FP32 روی GPU تست؛ مقایسه با مرجع اندازه‌گیری‌شده.

## گام 7.7 کرنل‌های AI/سیگنال
تحویلی: conv (direct/Winograd/implicit GEMM)، softmax، layernorm/rmsnorm، attention (fused)، FFT، pooling، resize، elementwise fused.
آزمون: تفاضلی در برابر CPU؛ gradcheck برای نسخه‌های backward (برای فاز 13).
سرعت: نسبت به GEMM-based baseline ثبت.

## گام 7.8 API یکپارچه‌ی محاسبه
تحویلی: `compute.run(kernel, args)` با upload/download خودکار، pooling بافر، انتخاب خودکار دستگاه (CPU SIMD / GPU)، تقسیم کار هر دو، stream/event، خطای واضح.
آزمون: نتیجه‌ی CPU و GPU یکسان در تلرانس؛ ۱۰۰۰ اجرای هم‌زمان چندنخی.
امنیت: بافر در حال استفاده GPU آزاد نشود؛ حد مصرف حافظه.

## گام 7.9 roofline و پروفایلر GPU
تحویلی: timestamp query، شمارنده‌ها، گزارش درصد اوج FLOPs/پهنای باند هر کرنل، تحلیل bottleneck، dump برای ابزار.

## گام 7.10 پذیرش فاز 7
- همه‌ی گام‌ها [VERIFIED]؛ stress ۱۲ ساعته گراف و compute؛ گزارش benchmarks/results/gpu-compute.md.

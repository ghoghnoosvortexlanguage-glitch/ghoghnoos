# جزئیات فاز 13: هوش مصنوعی و داده

## گام 13.1 هسته‌ی تنسور
تحویلی: dtypeها (fp32/fp16/bf16/fp8/int8/int4/int32/int64/bool)، stride/view بدون کپی، broadcast، حافظه‌ی مشترک CPU/GPU، دستگاه‌های چندگانه، ownership روشن.
آزمون: مدل-محور در برابر آرایه‌ی ساده؛ عملیات view/reshape/transposeدر همه‌ی ترکیب‌ها. امنیت: bounds و overflow اندیس.

## گام 13.2 کرنل‌های CPU
تحویلی: elementwise، reduce، GEMM (cache-blocking + SIMD)، conv، softmax، norm، attention؛ چندنخی با job system.
آزمون: تفاضلی با دقت‌بالا؛ سرعت: ≥ ۷۰٪ اوج نظری CPU برای GEMM بزرگ.

## گام 13.3 ادغام کرنل‌های GPU
تحویلی: اتصال تنسور به compute فاز 7؛ انتقال خودکار؛ fusion elementwise؛ stream.
آزمون: نتیجه‌ی CPU/GPU در تلرانس (به‌ازای dtype مستند).

## گام 13.4 autograd
تحویلی: گراف دینامیک، reverse-mode، checkpointing، grad accumulation، mixed precision با loss scaling، no-grad، higher-order برای عملگرهای اصلی.
آزمون: gradcheck عددی برای همه‌ی عملگرها (۱۰۰٪)؛ مشتق دوم نمونه.

## گام 13.5 لایه‌ها و بهینه‌سازها
تحویلی: linear، conv، norm، attention، embedding، RNN/SSM، فعال‌سازها، loss؛ SGD/Adam/AdamW-سطح/Lion-سطح؛ scheduler؛ clipping؛ EMA.
آزمون: آموزش MLP و CNN کوچک تا دقت مرجع روی دیتاست‌های عمومی با مجوز روشن؛ بازتولیدپذیری با seed.

## گام 13.6 موتور inference
تحویلی: graph optimizer (fusion)، کوانتیزه int8/int4 (PTQ و QAT)، KV-cache، batching، streaming توکن، برنامه‌ریز حافظه‌ی ایستا.
آزمون: افت دقت کوانتیزه در بودجه‌ی تعریف‌شده؛ سرعت: ثبت توکن/ثانیه و latency.

## گام 13.7 فرمت مدل امن
تحویلی: فرمت وزن مشابه safetensors با schema، هدر زبان ۱/باینری، بدون اجرای کد هنگام بارگذاری، امضا و هش، mmap، نسخه‌بندی.
امنیت: بارگذاری فایل مخدوش خطا بدهد؛ حد اندازه‌ی هدر؛ fuzz.

## گام 13.8 موتور ذخیره‌سازی DB
تحویلی: B-tree (copy-on-write یا in-place) و LSM، page cache، WAL، checkpoint، فشرده‌سازی، رمزنگاری at-rest (AEAD)، فایل واحد.
آزمون: ۱۰۰۰ بار kill تصادفی وسط نوشتن → بازیابی بدون ازدست‌رفتن تراکنش تأییدشده؛ مدل-محور.
سرعت: درج/خواندن در برابر مرجع؛ امنیت: checksum صفحه، تشخیص خرابی.

## گام 13.9 تراکنش و MVCC
تحویلی: snapshot isolation و serializable (SSI)، قفل/latch، مدیریت نسخه، GC نسخه‌های قدیمی، deadlock/timeout.
آزمون: تست‌های anomaly شناخته‌شده (write skew، lost update…) و ثابت‌های ACID؛ تست stress چندنخی.

## گام 13.10 لایه‌ی زبان ۲
تحویلی: زیرمجموعه‌ی زبان ۲ (DDL، SELECT با join/aggregate/window/CTE، DML، ایندکس)، planner مبتنی بر هزینه‌ی ساده، executor vectorized.
آزمون: مجموعه‌ی تست زبان ۲ متنوع و تفاضلی با یک DB مرجع (فقط در تست)؛ امنیت: parameterized queries پیش‌فرض، حد منابع query.

## گام 13.11 جست‌وجوی متن
تحویلی: توکنایزر Unicode (فارسی/عربی/لاتین، ZWNJ)، ایندکس معکوس فشرده، BM25، عبارت و prefix، تحلیل‌گر ریشه‌یابی ساده فارسی.
آزمون: کیفیت (NDCG/recall) روی مجموعه‌ی عمومی با مجوز روشن.

## گام 13.12 جست‌وجوی برداری
تحویلی: HNSW و IVF/PQ، فاصله‌های L2/IP/cosine، فیلتر ترکیبی، ایندکس افزایشی/حذف، SIMD/GPU.
آزمون: recall@k در برابر جست‌وجوی دقیق؛ latency و حافظه ثبت.

## گام 13.13 پذیرش فاز 13
- همه‌ی گام‌ها [VERIFIED]؛ آموزش CPU=GPU در تلرانس؛ ACID و crash-recovery؛ گزارش benchmarks/results/ai-data.md.

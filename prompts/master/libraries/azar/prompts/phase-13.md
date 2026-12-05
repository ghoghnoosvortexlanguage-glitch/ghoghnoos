# فاز 13: هوش مصنوعی و داده

پیش‌نیاز: فاز 7 و 3.
نکته: پایه‌ی تنسور و محاسبه‌ی آذر بینا همین‌جاست؛ تکرار نکن، از همین کتابخانه مصرف شود.
منابع: مقالات تنسور/autograd/کوانتیزاسیون؛ مقالات B-tree/LSM/MVCC؛ مقالات HNSW و BM25.

گام‌ها:
1. تنسور: dtypeهای fp32/fp16/bf16/fp8/int8/int4، stride/view بدون کپی، broadcast، حافظه‌ی مشترک
   CPU/GPU، دستگاه‌های چندگانه.
2. autograd: گراف دینامیک، reverse-mode، checkpointing، mixed-precision، gradient accumulation.
3. لایه‌ها و بهینه‌سازها: linear، conv، attention، norm، فعال‌سازها، embedding، RNN/SSM؛
   بهینه‌سازهای SGD/Adam-سطح؛ scheduler؛ loss.
4. inference: fusion کرنل، کوانتیزه، KV-cache، batching، streaming توکن، بارگذاری وزن از فرمت
   ایمن (safetensors-سطح خودمان).
5. DB embedded: B-tree/LSM، تراکنش MVCC، WAL، بازیابی خرابی، ایندکس، زبان ۱-زیرمجموعه (parser،
   planner، executor)، فشرده‌سازی ستونی، رمزنگاری در حالت rest.
6. جست‌وجو: full-text (BM25، توکنایزر فارسی/چندزبانه)، vector (HNSW/IVF)، ترکیب هیبرید.
7. cache و صف: LRU/ARC، صف پایدار، pub/sub محلی.

پذیرش:
- آموزش MLP و CNN کوچک روی MNIST-سطح با دقت مرجع؛ نتیجه‌ی CPU و GPU در تلرانس مشخص یکسان.
- مقایسه‌ی عددی گرادیان با مشتق عددی در تست (gradcheck) برای همه‌ی عملگرها.
- DB: تست ACID و crash-recovery (kill تصادفی ۱۰۰۰ بار)، TPC-سطح بنچمارک؛ Jepsen-سطح ساده‌شده.
- جست‌وجو: recall و latency روی مجموعه‌ی عمومی با مجوز روشن، ثبت اعداد.

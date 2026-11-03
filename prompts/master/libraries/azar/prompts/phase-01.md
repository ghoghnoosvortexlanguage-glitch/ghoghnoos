# فاز 1: Base، ریاضی، حافظه

پیش‌نیاز: فاز 0.
منابع: مقالات و توضیحات عمومی ساختارداده (Swiss table، B-tree، slotmap)، مشخصات IEEE-754،
مستندات رسمی دستورالعمل‌های SIMD (Intel, ARM). از کد کتابخانه‌ها استفاده نکن.

بخش A: حافظه (src/memory)
- allocatorها با رابط مشترک: سیستمی، arena (bump)، stack، pool، slab، free-list، thread-local،
  tracking (شمارنده + stack تخصیص)، guard (صفحه‌ی محافظ برای overflow)، zeroing اختیاری.
- گزارش نشت در پایان تست‌ها، آمار مصرف، حد مصرف (budget) قابل‌تنظیم.
- allocation در زمان کامپایل مشخص‌شونده (allocator به‌عنوان پارامتر ظروف).

بخش B: ظروف (src/base)
- آرایه‌ی پویا، small-vector (inline)، آرایه‌ی ثابت، ring buffer، deque، bitset، slotmap
  (نسل‌دار)، sparse-set، heap/priority queue، intrusive list.
- hashmap/hashset: open addressing با metadata گروهی، SIMD probe، تابع هش قابل‌تعویض، مقاوم در
  برابر hash flooding با seed تصادفی، حفظ ترتیب اختیاری.
- btree map/set، interval tree، trie، rope (برای متن بزرگ).
- iteratorها، slice/view بدون کپی، string و string-view با UTF-8 معتبر، string builder.
- Option/Result، variant، tuple، any با type-id امن.

بخش C: ریاضی (src/math)
- Vec2/3/4، Mat2/3/4، Quat، DualQuat، ترانسفورم، AABB/OBB/Sphere/Frustum/Ray/Plane، تقاطع‌ها.
- SIMD یکپارچه: نوع vector عمومی با backendهای SSE2/AVX2/AVX-512/NEON/WASM-SIMD و fallback اسکالر؛
  انتخاب در زمان کامپایل و dispatch زمان اجرا بر اساس CPU.
- ریاضی قطعی: حالت fixed-point و حالت float با رفتار تعریف‌شده روی همه‌ی هدف‌ها؛ توابع
  sin/cos/exp/log/pow پیاده‌سازی خودمان با دقت مستند (ULP) و تست در برابر محاسبه‌ی دقت‌بالا.
- اعداد: bigint، rational، decimal، half-float، bfloat16، fp8، تبدیل‌های دقیق.
- نویز (Perlin/Simplex/Worley)، RNG (PCG/xoshiro-سطح و CSPRNG جدا)، آمار، منحنی‌ها (Bezier،
  Catmull-Rom، B-spline)، حل‌کننده‌های خطی کوچک (LU, QR, SVD, eigen)، FFT.
- تاریخ و زمان: میلادی، شمسی (الگوریتم دقیق)، قمری، تبدیل‌ها، منطقه‌ی زمانی، فرمت.

پذیرش:
- تست property برای همه‌ی ظروف در برابر یک مدل مرجع ساده (model-based testing).
- صفر نشت و صفر خطای حافظه در تست‌ها با allocator نگهبان.
- hashmap: درج/جست‌وجو/حذف در بنچمارک بهتر یا برابر بهترین پیاده‌سازی مرجع که روی همین
  سخت‌افزار اندازه‌گیری می‌کنی (ثبت عدد).
- SIMD: ضرب ماتریس ۴×۴ و dot/cross دسته‌ای حداقل ۳× سریع‌تر از اسکالر روی AVX2.
- ریاضی قطعی: خروجی یکسان بیت‌به‌بیت روی x86 و ARM در مجموعه‌ی تست قطعیت.
- تقویم شمسی: تبدیل ۱۰۰ هزار تاریخ تصادفی رفت‌وبرگشت بدون خطا؛ تاریخ‌های مرزی کبیسه تست شود.

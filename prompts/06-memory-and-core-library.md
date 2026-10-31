# فاز ۰۶: مدل حافظه‌ی اجرایی و هسته‌ی کتابخانه‌ی استاندارد (sg.std.core)

## هدف
کتابخانه‌ی استاندارد پایه به زبان سیمرغ (نوشته‌شده با کامپایلر فاز ۰۴–۰۵) بدون libc و بدون وابستگی.

## کارها
1. **لایه‌ی syscall** برای Linux (و آماده‌سازی Windows/macOS): پوشش امن read، write، mmap، futex، clone، epoll،
   clock_gettime، getrandom و غیره.
2. **تخصیص‌دهنده‌ها**: bump، arena، pool، و general-purpose با آزادسازی (مثل size-class + page allocator)، رابط allocator قابل تعویض،
   ابزار تشخیص نشت و تخریب (debug allocator) برای تست.
3. **مالکیت و آزادسازی خودکار**: پیاده‌سازی drop در کامپایلر (پایان محدوده، move، حالت panic)؛ Box، Rc/Arc با شمارش مرجع.
4. **مجموعه‌ها**: Vec، String (UTF-8 امن)، HashMap و HashSet (با تابع هش مقاوم مثل SipHash خودنوشت)، BTreeMap، Deque،
   BinaryHeap، آرایه‌ی بیتی؛ همه ژنریک و با iterator.
5. **Option و Result** و ابزارهای کار با آن‌ها؛ panic با پیام فارسی و stack trace.
6. **قالب‌بندی و چاپ** (format) برای همه‌ی نوع‌ها، شامل چاپ اعداد اعشاری دقیق و ارقام فارسی اختیاری.
7. **ریسه و همگام‌سازی**: Thread، Mutex، RwLock، Condvar، Atomic، کانال (SPSC و MPMC) روی futex.
8. **async runtime**: executor تک‌ریسه و چندریسه، reactor روی epoll (و io_uring اختیاری)، timer.
9. **I/O**: فایل، دایرکتوری، مسیر، stdin/stdout/stderr، بافر.
10. **زمان و تصادف**: ساعت، مدت، `getrandom` و تولیدکننده‌ی شبه‌تصادفی (PCG/xoshiro) برای غیررمزنگاری.
11. تست: هر ساختار داده با تست یکا و property-based؛ تست استرس چندریسه؛ تست نشت.

## تعریف انجام‌شدن
برنامه‌ی نمونه‌ی «شمارش کلمات یک فایل بزرگ با چند ریسه» با سیمرغ ساخته و اجرا می‌شود، بدون نشت حافظه.

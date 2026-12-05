# فاز 2: همزمانی و سیستم‌عامل

پیش‌نیاز: فاز 1.
منابع: مستندات رسمی OS (man pages، مستندات Win32/NT)، مقالات lock-free (Michael-Scott،
Chase-Lev work-stealing)، مدل حافظه‌ی C11/زبان ۱ به‌عنوان مرجع مفهومی.

بخش A: همزمانی (src/concurrency)
- thread با نام، affinity، اولویت؛ thread-local؛ mutex، rwlock، condvar، semaphore، barrier،
  once، spinlock تطبیقی (futex/WaitOnAddress)، mutex با تشخیص deadlock در حالت debug.
- atomicها با مدل حافظه‌ی صریح (relaxed/acquire/release/seqcst).
- صف‌های lock-free: MPMC، MPSC، SPSC، deque work-stealing؛ ثابت‌های تصحیح مستند.
- job system: چند اولویت، وابستگی بین کارها (task graph)، parallel-for با chunk خودکار،
  nested parallelism بدون deadlock، پشتیبانی کارهای طولانی جدا از کارهای کوتاه.
- coroutine/async: stackless و fiber؛ executor؛ channel (bounded/unbounded)؛ select؛ timer؛ لغو.
- ابزار تشخیص data race در حالت تست (happens-before tracker ساده یا schedule exploration).

بخش B: سیستم‌عامل (src/os، src/io، src/platform/filesystem)
- لایه‌ی انتزاع: Linux (syscall مستقیم)، Windows (NT/Win32 با بارگذاری پویا)، macOS (syscall/libSystem).
- فایل و دایرکتوری، مسیرها (UTF-8، مسیر طولانی ویندوز)، mmap، قفل فایل، watcher (inotify،
  ReadDirectoryChangesW، FSEvents)، فایل موقت امن، نوشتن اتمیک (rename).
- I/O ناهمگام یکپارچه: io_uring (Linux)، IOCP (Windows)، kqueue (macOS) پشت یک API.
- پردازه: spawn با pipe، متغیر محیطی، کد خروج، سیگنال/کنترل‌کنسول، گروه پردازه.
- ساعت: monotonic، wall، دقت بالا؛ sleep دقیق؛ اطلاعات سخت‌افزار (CPU، هسته‌ها، cache، RAM، GPU).
- مسیرهای استاندارد (config/data/cache/runtime) بر اساس OS، کلیپ‌بورد پایه، لود پویای کتابخانه‌ی
  سیستمی (dlopen/LoadLibrary) برای فاز 5.

پذیرش:
- job system: مقیاس‌پذیری ≥ ۸۵٪ خطی تا تعداد هسته‌ی فیزیکی روی بار موازی خالص؛ overhead هر
  کار کوچک < مقدار هدف TARGETS.md.
- ۱۰۰۰ اجرای stress (با زمان‌بندی تصادفی) صفر خطا؛ تست MPMC با شمارش دقیق تمام پیام‌ها.
- I/O ناهمگام: خواندن ۱۰۰ هزار فایل کوچک و فایل بزرگ ۱GB؛ توان عملیاتی ≥ ۹۰٪ ابزارهای مرجع
  سیستم (مثل dd/fio روی همان دیسک) و ثبت نتایج.
- watcher: رویداد ساخت/تغییر/حذف/rename بدون از دست رفتن در ۱۰ هزار تغییر.
- همه‌ی APIها روی Linux و Windows با یک مجموعه‌ی تست یکسان پاس شوند.

# جزئیات فاز 2: همزمانی و سیستم‌عامل

## گام 2.1 نخ و primitiveهای همگام‌سازی
تحویلی: thread (نام، affinity، اولویت، اندازه‌ی stack)، TLS، mutex (futex/WaitOnAddress)، rwlock،
condvar، semaphore، barrier، once، spinlock تطبیقی، Parker.
دقت: تست رفتار justness: قفل بازگشتی ممنوع/تعریف‌شده، timeout دقیق، بیدارشدن کاذب مدیریت‌شده.
امنیت: تشخیص deadlock در debug (گراف ترتیب قفل)، poisoning یا معادل مستند، بدون UB در حالت destroy-while-locked.
سرعت: mutex بدون رقابت < ۲۰ns؛ تحت رقابت مقایسه با مرجع سیستم.

## گام 2.2 atomic و مدل حافظه
تحویلی: atomic با ordering صریح، fence، atomic پوینتر برچسب‌دار (ABA-safe)، 128-bit CAS در صورت پشتیبانی.
دقت: litmus testهای شناخته‌شده مدل حافظه (message passing، store buffering، IRIW،...) روی x86 و ARM؛
نتیجه‌ی ممنوع هرگز دیده نشود در ≥ ۱۰۰ میلیون اجرا.
امنیت: API پیش‌فرض seq-cst؛ ضعیف‌تر فقط صریح.
سرعت: بدون false sharing (padding به cache-line) در ساختارهای اصلی.

## گام 2.3 صف‌ها و ساختارهای lock-free
تحویلی: SPSC، MPSC، MPMC (bounded و unbounded)، deque Chase-Lev، stack lock-free با بازیافت امن
حافظه (epoch یا hazard).
دقت: اثبات ثابت‌ها در سند (linearizability)، تست stress با تعداد دقیق: هیچ پیامی گم یا تکراری نشود.
امنیت: بازیافت حافظه‌ی بدون use-after-free؛ تست با sanitizer thread.
سرعت: توان عملیاتی در برابر مرجع؛ گزارش تحت رقابت ۱ تا N تولیدکننده.

## گام 2.4 Job system
تحویلی: work-stealing، اولویت‌ها، وابستگی (task graph)، parallel-for با chunk تطبیقی، کارهای طولانی جدا،
nested parallelism بدون deadlock، لغو، مدیریت استثنا/خطا، آمار.
دقت: تست ۱۰ هزار گراف تصادفی وابستگی؛ ترتیب وابستگی هرگز نقض نشود.
امنیت: بدون استارویشن، مرز تعداد کار، پاک‌سازی تمیز در shutdown.
سرعت: مقیاس‌پذیری ≥ ۸۵٪ خطی؛ overhead هر کار < ۲۰۰ns.

## گام 2.5 coroutine، async، channel
تحویلی: coroutine بدون stack و fiber، executor، channel (bounded/unbounded)، select، timer، لغو
ساختاریافته، async mutex/semaphore.
دقت: تست ترتیب و لغو؛ بدون نشت روی لغو.
امنیت: backpressure، بدون صف نامحدود پیش‌فرض.
سرعت: هزینه‌ی ایجاد/سوئیچ coroutine در ns؛ ثبت.

## گام 2.6 تشخیص race و ابزار تست همزمانی
تحویلی: ابزار happens-before در حالت تست، اجرای schedule exploration (کاوش ترتیب‌های اجرا) برای
مدل‌های کوچک ساختارهای lock-free.
دقت: ابزار باید race عمدی در ۲۰ برنامه‌ی نمونه را بگیرد (تست منفی) و در ساختارهای ما صفر یافته.

## گام 2.7 فایل‌سیستم و مسیر
تحویلی: مسیر UTF-8 (مسیر طولانی ویندوز)، فایل/دایرکتوری، mmap، قفل فایل، فایل موقت امن،
نوشتن اتمیک (temp+fsync+rename)، symlink، permission، walk دایرکتوری.
دقت: رفتار یکسان Linux/Windows در مجموعه‌ی تست مشترک؛ موارد مرزی (نام‌های رزرو، مسیر نسبی، ".." ).
امنیت: جلوگیری از path traversal در API استخراج؛ TOCTOU: API مبتنی بر descriptor/handle؛ دسترسی‌ها
(پیش‌فرض ۰600 برای فایل‌های خصوصی)؛ پاک‌سازی فایل موقت.
سرعت: توان خواندن/نوشتن ≥ ۹۰٪ مرجع سیستم؛ listing دایرکتوری با بسته‌های بزرگ.

## گام 2.8 I/O ناهمگام یکپارچه
تحویلی: io_uring (Linux)، IOCP (Windows)، kqueue (macOS) پشت یک API؛ fallback epoll/poll؛ batch submission؛
buffer ثبت‌شده؛ لغو؛ timeout.
دقت: تست ترتیب تکمیل، لغو در میانه، خطاهای OS (EINTR، EAGAIN...) درست مدیریت.
امنیت: مالکیت بافر در I/O ناهمگام (بافر تا پایان عملیات معتبر)، بدون use-after-free هنگام لغو.
سرعت: ۱ میلیون عملیات کوچک/ثانیه؛ مقایسه با مرجع.

## گام 2.9 پردازه، سیگنال، ساعت، اطلاعات سخت‌افزار
تحویلی: spawn با pipe، env، exit زبان ۱، سیگنال/کنترل کنسول، ساعت monotonic/wall، sleep دقیق،
اطلاعات CPU (مدل، هسته‌ها، cache، ویژگی‌ها)، RAM، مسیرهای استاندارد.
دقت: ساعت monotonic هرگز عقب نرود؛ دقت sleep اندازه‌گیری و مستند.
امنیت: بدون shell injection (spawn با آرگومان آرایه‌ای)، env پاک‌سازی‌شده، fd leakage به پردازه‌ی فرزند ممنوع.
سرعت: هزینه‌ی خواندن ساعت < ۵۰ns.

## گام 2.10 watcher و بارگذاری پویا
تحویلی: inotify/ReadDirectoryChangesW/FSEvents، dlopen/LoadLibrary امن.
دقت: ۱۰ هزار تغییر بدون از دست رفتن رویداد (با سرریز بافر مدیریت‌شده).
امنیت: مسیر کتابخانه‌ی پویا از جستجوی مسیر ناامن (DLL hijacking) محافظت‌شده.

## گام 2.11 پذیرش نهایی فاز 2
- همه‌ی گام‌ها [VERIFIED]؛ stress ۱۲ ساعته (job system، صف‌ها، I/O) بدون خطا؛ گزارش نهایی بنچمارک.

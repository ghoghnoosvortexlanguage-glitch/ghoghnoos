# جزئیات فاز 12: موتور

## گام 12.1 ECS
تحویلی: ذخیره‌ی ستونی archetype، queryهای فیلتردار، سیستم‌های موازی با تحلیل خودکار وابستگی داده، رویداد، resource سراسری، snapshot/restore، حالت قطعی، replication-friendly.
آزمون: مدل-محور در برابر ECS ساده؛ تست race (ابزار فاز 2)؛ ۱۰۰ هزار موجودیت.
سرعت: iteration ≥ ۱۰۰ میلیون کامپوننت/ثانیه/هسته؛ cache-miss ثبت.
امنیت: استفاده از entity حذف‌شده خطا (نسل).

## گام 12.2 صحنه، ترنسفورم، culling
تحویلی: سلسله‌مراتب ترنسفورم موازی، پارتیشن فضایی (BVH/grid)، frustum/occlusion culling، LOD، جهان بزرگ (float64 + origin rebasing)، streaming.
آزمون: درستی ترنسفورم تودرتو؛ جهان ۱۰۰۰ کیلومتری بدون لرزش.

## گام 12.3 سیستم asset
تحویلی: GUID، وابستگی، importer، pipeline پس‌زمینه، cache، hot reload، ارجاع شمارنده‌دار، streaming.
آزمون: ۱۰ هزار asset، تغییر هم‌زمان؛ امنیت: asset مخدوش موتور را خراب نکند.

## گام 12.4 انیمیشن
تحویلی: skeletal، blend tree، state machine، IK (FABRIK/CCD/تحلیلی)، retargeting، morph target، فشرده‌سازی انیمیشن، root motion.
آزمون: خروجی انیمیشن در برابر مرجع ریاضی؛ سرعت: ۱۰ هزار کاراکتر.

## گام 12.5 فیزیک: collision
تحویلی: شکل‌های کانوکس/mesh/heightfield، broadphase (BVH دینامیک)، narrowphase (GJK/EPA/SAT)، raycast/shape cast، manifold پایدار، CCD، مجموعه‌ی تست هندسی.
آزمون: ۱۰۰ هزار جفت تصادفی در برابر محاسبه‌ی دقیق؛ سرعت.

## گام 12.6 فیزیک: دینامیک
تحویلی: rigid body (sequential impulse/TGS/XPBD)، مفاصل، sleeping، character controller، ragdoll، soft-body/cloth (XPBD)، سیال ساده روی GPU، حالت قطعی بازپخش‌پذیر.
آزمون: پایداری برج جعبه، پایستگی انرژی/تکانه در حالت‌های ساده؛ بازپخش بیت‌به‌بیت. سرعت: ۵ هزار جسم در ۶۰fps.

## گام 12.7 موتور صدا
تحویلی: sourceها، mixer، busها، reverb zone، occlusion، doppler، موسیقی تطبیقی، streaming.
آزمون: تأخیر و glitch؛ 1000 voice بدون underrun.

## گام 12.8 UI: layout و رندر
تحویلی: retained+immediate، layout flexbox/grid طبق مشخصات زبان ۱ (زیرمجموعه)، تم، انیمیشن، رندر GPU با batch و SDF، RTL کامل، ورودی لمس/ماوس/گیم‌پد، دسترس‌پذیری.
آزمون: ۱۰۰ layout golden از مشخصات؛ سرعت: ۱۰ هزار ویجت ۶۰fps.

## گام 12.9 UI: ویرایش متن و bidi
تحویلی: ویرایشگر متن (انتخاب، caret، undo، IME)، bidi صحیح در ویرایش (حرکت caret منطقی/بصری)، متن فارسی/عربی/ترکیبی.
آزمون: ۵۰ سناریوی golden فارسی؛ امنیت: متن بسیار بزرگ/ZWJ بدخواه.

## گام 12.10 navigation و AI
تحویلی: navmesh (تولید از هندسه)، A* و HPA*، steering، behavior tree، utility AI، query جهان.
آزمون: مسیرهای بهینه در برابر الگوریتم دقیق؛ سرعت.

## گام 12.11 اسکریپت و hot reload
تحویلی: اجرای ققنوس در زمان اجرا، hot reload کد < ۱ ثانیه، VM امن (WASM) برای mod با capability.
امنیت: mod نتواند به فایل/شبکه بدون مجوز دسترسی یابد.

## گام 12.12 netcode بازی
تحویلی: replication، prediction، rollback، lag compensation، interest management، voice (Opus).
آزمون: شبیه‌ساز شبکه (loss/jitter)؛ امنیت: اعتبارسنجی سمت سرور (anti-cheat پایه).

## گام 12.13 ویرایشگر پایه
تحویلی: inspector، scene view، profiler، undo/redo، ذخیره/بارگذاری.

## گام 12.14 پذیرش فاز 12
- بازی نمونه با ۱۰۰ هزار موجودیت ECS و نرخ فریم هدف؛ UI فارسی کامل؛ گزارش benchmarks/results/engine.md.

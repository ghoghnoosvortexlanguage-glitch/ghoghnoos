# فاز 12: موتور (ECS، صحنه، asset، انیمیشن، فیزیک، UI، اسکریپت)

پیش‌نیاز: فاز 1 تا 8، 11 (برای UI و assetها).
منابع: مقالات ECS/archetype، فیزیک (GJK، EPA، sequential impulse، XPBD)، IK (FABRIK، CCD)،
الگوریتم‌های layout (flexbox spec، grid spec) به‌عنوان مشخصات، navmesh (Recast-مفهومی از مقاله).

گام‌ها:
1. ECS: ذخیره‌ی ستونی archetype، query با فیلتر، سیستم‌های موازی خودکار با تحلیل وابستگی داده،
   رویدادها، منابع global، ذخیره/بارگذاری snapshot، replication-friendly، deterministic حالت.
2. صحنه: سلسله‌مراتب ترنسفورم موازی، culling (frustum/occlusion)، LOD، streaming جهان بزرگ،
   پارتیشن فضایی (BVH/octree/grid)، دنیای مختصات float64 با origin rebasing.
3. Asset: GUID، وابستگی، importerها، pipeline پس‌زمینه، cache، hot reload، حافظه‌ی مشترک،
   streaming، استخر ارجاع.
4. انیمیشن: skeletal، blend tree، state machine، IK، retargeting، morph، animation compression،
   motion matching (گام بعدی).
5. فیزیک: rigid body (کانوکس، mesh)، collision با broadphase/narrowphase، مفصل، CCD، raycast،
   character controller، ragdoll، soft-body/cloth (XPBD)، سیال ساده روی GPU؛ حالت قطعی.
6. صدا: mixer 3D، bus، reverb zone، occlusion، موسیقی تطبیقی.
7. UI: هر دو retained و immediate، layout flex/grid، RTL کامل و bidi، تم، انیمیشن، ورودی
   لمسی/ماوس/گیم‌پد، دسترس‌پذیری، رندر روی GPU با batch و SDF، ویرایشگر متن (انتخاب، IME).
8. Navigation/AI: navmesh، A*/HPA*، steering، behavior tree، utility AI، پرسش جهان.
9. اسکریپت: اجرای ققنوس در زمان اجرا (hot reload) و VM امن (WASM-سطح) برای مود.
10. شبکه‌ی بازی: rollback netcode، replication، prediction، lag compensation، voice.
11. ویرایشگر پایه: inspector، scene view، profiler (روی ابزارهای فاز 0)، undo/redo.

پذیرش:
- بازی نمونه‌ی کامل (انتخاب سبک در DECISIONS) با ۱۰۰ هزار موجودیت ECS با نرخ فریم هدف،
  مصرف CPU موازی ≥ ۸۰٪ هسته‌ها.
- فیزیک: ۵ هزار rigid body هم‌زمان با ۶۰fps؛ حالت قطعی ۱۰۰٪ بازپخش‌پذیر.
- UI فارسی/RTL کامل: ۵۰ سناریوی golden؛ تایپ فارسی در ویرایشگر متن.
- hot reload کد و asset بدون خروج از اجرا در < ۱ ثانیه.

# جزئیات فاز 9: Ray Tracing و قابلیت‌های پیشرفته

## گام 9.1 acceleration structure
تحویلی: BLAS/TLAS API در RHI (build/update/refit/compaction)، فرمت‌های هندسه (triangle/AABB)، instance transform، mask، flag؛ مدیریت حافظه‌ی scratch.
آزمون: ساخت و traverse با ray query در compute؛ مقایسه‌ی برخورد با نسخه‌ی CPU روی ۱۰۰۰ پرتو تصادفی.
سرعت: زمان build/refit بر حسب مثلث/ثانیه؛ ثبت.

## گام 9.2 RT pipeline و shader binding table
تحویلی: stageهای raygen/closest/any/miss/intersection/callable در زبان shader و IR؛ SBT خودکار؛ payload و attributes؛ reflection.
آزمون: نمونه‌ی سایه‌ی RT، reflection، path tracer ساده؛ مقایسه‌ی آماری با مرجع CPU.

## گام 9.3 BVH نرم‌افزاری (fallback)
تحویلی: ساخت BVH روی CPU و GPU (SAH/binned، LBVH)، traversal در compute، حالت RT برای software backend.
آزمون: برخورد معادل RT سخت‌افزاری؛ کیفیت SAH cost ثبت.
سرعت: Mrays/s؛ مقایسه با مرجع نظری.

## گام 9.4 mesh/task shader و meshlet
تحویلی: مسیر mesh pipeline با fallback خودکار به vertex pipeline؛ ابزار تولید meshlet (بهینه‌سازی locality، cone culling).
آزمون: تصویر یکسان با/بدون mesh shader؛ ۱ میلیون مثلث.

## گام 9.5 VRS و sampler feedback
تحویلی: VRS per-draw/per-image، ابزار تولید shading-rate image، sampler feedback یا معادل نرم‌افزاری برای streaming.

## گام 9.6 تکسچر sparse/virtual و streaming
تحویلی: residency مدیریت‌شده، page table، streaming ناهمگام از دیسک (I/O ناهمگام)، فیدبک دید، eviction.
آزمون: صحنه‌ی ۱۶K تکسچر بدون پرش بصری؛ مصرف VRAM محدود.

## گام 9.7 GPU-driven rendering
تحویلی: indirect draw/dispatch، culling روی GPU (frustum، occlusion Hi-Z)، instance compaction، multi-draw indirect count.
آزمون: ۱ میلیون instance با culling در ۶۰fps روی سخت‌افزار هدف؛ درستی culling در برابر CPU.

## گام 9.8 multi-GPU
تحویلی: انتخاب/تقسیم کار، انتقال بین‌دستگاهی، AFR/تقسیم تصویر، iGPU+dGPU؛ API ساده؛ وقتی نبود → یک GPU بدون خطا.

## گام 9.9 denoiser
تحویلی: denoiser فضایی-زمانی مستقل (SVGF-مفهومی از مقاله، پیاده‌سازی خودمان)، با فیلتر edge-aware و reprojection.
آزمون: PSNR/SSIM در برابر مرجع با نمونه‌ی زیاد.

## گام 9.10 پذیرش فاز 9
- نمونه‌ی RT کامل روی بک‌اندهای پشتیبان؛ fallback در بقیه؛ گزارش benchmarks/results/gpu-advanced.md.

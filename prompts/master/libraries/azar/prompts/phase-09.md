# فاز 9: Ray Tracing و قابلیت‌های پیشرفته GPU

پیش‌نیاز: فاز 8.
منابع: Vulkan ray tracing extensions (spec)، DXR spec، مقالات acceleration structure،
مقالات رندر (denoising، ReSTIR) صرفاً به‌عنوان الگوریتم.

گام‌ها:
1. Ray tracing API در RHI: BLAS/TLAS، ساخت و بازسازی (build/refit/compaction)، shader binding
   table خودکار، pipeline و ray query، alpha test، instancing، motion blur اختیاری.
2. fallback: BVH نرم‌افزاری روی compute برای GPUهای بدون RT سخت‌افزاری؛ BVH روی CPU برای software.
3. Mesh/task shader با fallback به vertex pipeline با تبدیل خودکار meshlet.
4. VRS، sampler feedback و sparse/virtual textures (streaming تکسچر).
5. Multi-GPU: تقسیم کار، انتقال بین‌دستگاهی، cross-adapter؛ انتخاب خودکار در برابر iGPU/dGPU.
6. Work graphs (اگر موجود)، GPU-driven rendering: indirect، culling روی GPU، occlusion.
7. حافظه: sparse residency، resizable BAR، حافظه‌ی یکپارچه (UMA/mobile).
8. Denoiser مستقل (فضایی-زمانی) به‌عنوان نمونه‌ی RT.

پذیرش:
- نمونه‌ی path-traced ساده + سایه‌ی RT + reflection روی بک‌اندهای پشتیبان؛ مقایسه با تصویر مرجع
  (آماری، نه پیکسلی) و fallback کارآمد.
- ساخت BVH: زمان و کیفیت (SAH cost) در برابر باند مرجع نظری ثبت.
- GPU-driven: ۱ میلیون instance با culling روی GPU در ۶۰fps روی سخت‌افزار هدف (TARGETS).

# جزئیات فاز 8: بک‌اندهای D3D12، Metal، OpenGL و Software
(قانون prompts/_HARDWARE.md برای گام‌های نیازمند ویندوز/macOS/GPU خاص اعمال می‌شود.)

## گام 8.1 ممیزی و فریز رابط بک‌اند
تحویلی: بازبینی RHI با دید «سه بک‌اند دیگر»؛ هر چیز نشت‌کرده‌ی Vulkan حذف؛ سند interface بک‌اند (کدام تابع‌ها الزامی، کدام اختیاری با capability)؛ مجموعه‌ی تست conformance بک‌اند (همان نمونه‌های فاز 5 تا 7 به‌صورت parametrized بر بک‌اند).
پذیرش: Vulkan تمام conformance را پاس؛ فریز API با ثبت در DECISIONS.

## گام 8.2 Software rasterizer (اول، چون اوراکل بقیه است)
تحویلی: اجرای کامل RHI روی CPU: raster تایل‌محور چندنخی، SIMD، depth/stencil، blend، MSAA، تکسچر با filtering صحیح، mip، compute روی CPU، اجرای shader از بایت‌کد فاز 6 (گام 6.9).
آزمون: درستی ریاضی raster (قوانین top-left، پوشش پیکسل) با آزمون‌های هندسی؛ مقایسه‌ی تصویری با Vulkan با تلرانس ثبت‌شده؛ عملیات قطعی بیت‌به‌بیت.
سرعت: FPS صحنه‌های نمونه (مثلث‌ها در ثانیه، fill-rate)؛ ثبت.
امنیت: out-of-bounds shader (index بیرون از مرز) رفتار تعریف‌شده (کلمپ/صفر) نه UB.

## گام 8.3 ابزار COM و binding ویندوز
تحویلی: تولید binding از متادیتای رسمی (فایل‌های winmd عمومی به‌عنوان داده‌ی ورودی) یا هدرهای رسمی با ابزار خودمان؛ COM با vtable دستی، ref-counting امن، QueryInterface، HRESULT→Result.
آزمون: چینش struct/vtable با جدول ABI؛ ایجاد فاکتوری DXGI و شمارش adapterها. (نیازمند ویندوز)
امنیت: بارگذاری DLL فقط از System32؛ هیچ اشاره‌گر COM بدون ref معتبر.

## گام 8.4 D3D12: device، queue، حافظه
تحویلی: انتخاب adapter (امتیازدهی)، feature level و feature support query → Capabilities، queueها (direct/compute/copy)، fence، placed/committed/reserved resource، heap، allocator حافظه (هم‌ارز گام 5.4 با D3D12MA-مفهومی از مستندات رسمی)، debug layer و GBV در debug.
آزمون: نمونه‌های 1–2 فاز 5 روی D3D12؛ OOM کنترل‌شده.

## گام 8.5 D3D12: descriptor، root signature، pipeline
تحویلی: descriptor heap مدیریت‌شده (bindless SM6.6 dynamic resources)، root signature خودکار از reflection، PSO cache روی دیسک، ساخت ناهمگام، mesh/amplification pipeline (اختیاری تا فاز 9).
آزمون: نمونه‌های 3–9 فاز 5؛ golden تصویری برابر با Vulkan در تلرانس.

## گام 8.6 D3D12: command، barrier، swapchain
تحویلی: command allocator/list ring، enhanced barriers (در صورت وجود) یا legacy، تبدیل حالت منبع RHI → D3D12 (جدول تبدیل تست‌شده)، swapchain flip-model، tearing/VRR، HDR، resize/minimize/multi-window.
آزمون: render graph فاز 7 بدون تغییر روی D3D12؛ ۲۴ ساعت stress.

## گام 8.7 backend shader برای D3D12: DXBC/DXIL
ریسک مهم: DXIL نیاز به امضا/اعتبارسنجی معتبر دارد و مستندات عمومی کامل نیست.
تحویلی: (الف) تحلیل سه مسیر در سند طراحی: خروجی DXBC SM5.1 (مستند عمومی بیشتر)، خروجی DXIL با پیاده‌سازی مستقل امضا (فقط اگر الگوریتم از مستندات رسمی/عمومی مستند قابل‌اتکا باشد؛ ریسک حقوقی/فنی را در DECISIONS ثبت)، یا حالت توسعه‌دهنده‌ی ویندوز؛ (ب) پیاده‌سازی مسیر انتخابی از IR فاز 6؛ (ج) reflection مطابق.
آزمون: ۲۰۰ shader تست فاز 6 روی D3D12؛ golden تصویری.
پذیرش: اگر DXIL ممکن نشد، مسیر DXBC کامل و مستند، و محدودیت‌ها (SM، قابلیت‌ها) صریح گزارش شود.

## گام 8.8 Metal
(نیازمند macOS؛ در غیر این صورت طبق _HARDWARE فقط بخش قابل‌تست).
تحویلی: ارتباط Objective-C runtime از FFI (objc_msgSend با انواع درست)، device/queue/command buffer، argument buffers، heap، تولید MSL از IR، CAMetalLayer، مدیریت حافظه‌ی ARC-مانند.
آزمون: نمونه‌های اصلی؛ golden.

## گام 8.9 OpenGL/GLES (اولویت پایین)
تحویلی: GLSL از IR، شبیه‌سازی command list، context و swapchain (EGL/GLX/WGL)، بدون وابستگی.
آزمون: نمونه‌های 1–6.

## گام 8.10 conformance میان‌بک‌اندی
تحویلی: مجموعه‌ی تست یکسان روی همه‌ی بک‌اندها؛ جدول تفاوت‌های مجاز؛ بررسی رفتار قابلیت غایب (خطای صریح)؛ تست fallback.
پذیرش: همه‌ی بک‌اندهای در دسترس پاس؛ گزارش benchmarks/results/backends.md.

## گام 8.11 پذیرش فاز 8
- همه‌ی گام‌ها [VERIFIED] یا [VERIFIED ... PARTIAL] با دلیل سخت‌افزاری؛ ۲۴ ساعت stress روی هر بک‌اند در دسترس.

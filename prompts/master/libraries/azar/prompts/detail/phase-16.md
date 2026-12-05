# جزئیات فاز 16: رندر آماده و APIهای گرافیکی تکمیلی

## گام 16.1 renderer پایه
تحویلی: Forward+، Deferred، Visibility-buffer، مسیر انتخاب خودکار، مدیریت صحنه به رندر، batching/instancing، حالت‌های شفاف (OIT)، چند view (stereo، cube).
آزمون: golden تصویری؛ سرعت: ۱ میلیون مثلث/صحنه‌ی نمونه با ۶۰fps (هدف TARGETS). امنیت: asset مخدوش رندر را خراب نکند.

## گام 16.2 PBR، نور و سایه
تحویلی: مواد PBR (metal-roughness + clearcoat، sheen، transmission، subsurface-مفهومی)، IBL، نورهای نقطه/جهت/spot/area (LTC-مفهومی)، سایه‌ی cascade، سایه‌ی نرم، سایه‌ی RT، تقسیم‌بندی cluster نورها.
آزمون: مقایسه با مرجع ریاضی (furnace test، تاب‌آوری انرژی)؛ سرعت.

## گام 16.3 روشنایی غیرمستقیم
تحویلی: AO (GTAO/RTAO)، GI (probe، screen-space، RT GI، irradiance cache)، بازتاب (SSR، probe، RT).
آزمون: همگرایی به مرجع path tracer؛ پایداری زمانی.

## گام 16.4 post-process و upscaler
تحویلی: TAA، tone mapping (ACES-مفهومی، AgX-مفهومی)، bloom، DOF، motion blur، color grading، auto-exposure، ابزار upscaling مکانی/زمانی اختصاصی (FSR-مفهومی) با sharpening، HDR.
آزمون: PSNR/SSIM نسبت به رندر بومی؛ بدون ghosting در سناریوهای تست.

## گام 16.5 ذرات، terrain، جو
تحویلی: ذرات GPU (شبیه‌سازی compute، مرتب‌سازی)، VFX گراف، terrain (clipmap/virtual/height+splat)، جو فیزیکی (Rayleigh/Mie)، ابر حجمی، آب (FFT اقیانوس)، mesh LOD پیوسته.
آزمون و سرعت: ثبت.

## گام 16.6 گرافیک 2D و وکتور
تحویلی: renderer 2D (sprite، tilemap، batch)، rasterizer مسیر وکتور (fill/stroke/gradient/clip، قوانین even-odd و non-zero، anti-aliasing دقیق)، SVG parser/renderer، رندر متن (معادل Direct2D/DirectWrite با shaping آذر)، PDF-ready primitives.
آزمون: مجموعه‌ی تست SVG/مسیرها در برابر مرجع؛ سرعت: ۱۰۰ هزار مسیر.

## گام 16.7 بک‌اند D3D11 (سازگاری)
تحویلی: پیاده‌سازی RHI روی D3D11 (feature levels)، DXBC از IR، emulate قابلیت‌های جاافتاده با capability. (نیازمند ویندوز؛ طبق _HARDWARE)

## گام 16.8 WebGPU و WGSL
تحویلی: تولید WGSL از IR؛ پیاده‌سازی API سازگار WebGPU (بک‌اند وب با WASM و بومی)؛ بررسی لایه‌ی امنیتی (validation سخت‌گیر طبق مشخصات).
آزمون: نمونه‌ها در مرورگر (WASM)؛ تفاضلی با بک‌اندهای دیگر.

## گام 16.9 Vulkan Video و D3D12 Video
تحویلی: دیکد/انکد سخت‌افزاری AV1/VP9/H.264/H.265 (با ملاحظات پتنت)، zero-copy به RHI، سیستم queue ویدئو.
آزمون: تطبیق با دیکدر نرم‌افزاری فاز 11 (بیت‌به‌بیت یا تلرانس)؛ سرعت.

## گام 16.10 ضبط و بازپخش GPU (معادل RenderDoc)
تحویلی: ضبط فریم (فراخوانی‌های RHI و منابع)، بازپخش روی همان/بک‌اند دیگر، بازرسی منبع/pipeline/shader، diff فریم‌ها، profiler GPU، export.
آزمون: بازپخش فریم‌ها بیت‌به‌بیت.

## گام 16.11 بارگذاری و دیکمپرس GPU (معادل DirectStorage)
تحویلی: خواندن ناهمگام دیسک → دیکمپرس روی GPU (فرمت اختصاصی قابل‌دیکمپرس موازی + سازگاری با zstd/lz4 بلوکی) → مقصد GPU بدون عبور از CPU، صف اولویت، آمار.
سرعت: توان عملیاتی ≥ هدف GB/s روی NVMe تست.

## گام 16.12 API شتاب‌دهنده‌ی زبان ۱ ناوابسته به vendor (معادل DirectML)
تحویلی: واسط عملگرهای زبان ۱ روی RHI (اتصال به کرنل‌های فاز 7 و 13)، انتخاب خودکار دستگاه، حافظه‌ی مشترک.
آزمون: برابری با CPU؛ سرعت.

## گام 16.13 XR (OpenXR) و VR
تحویلی: اتصال OpenXR (loader خودمان از روی مشخصات رسمی)، swapchain stereo، تعقیب سر/دست، reprojection، foveated rendering با VRS.
(نیازمند هدست؛ طبق _HARDWARE)

## گام 16.14 انتزاع‌های ویندوز مکمل (XAudio2/Direct2D معادل‌ها)
تحویلی: استفاده‌ی پلتفرم‌محور از WASAPI/MMCSS برای صدای کم‌تأخیر، Direct Composition/DWM برای ترکیب پنجره، مدیریت HDR سیستم.

## گام 16.15 پذیرش فاز 16
- همه‌ی گام‌ها [VERIFIED] (PARTIAL مجاز طبق _HARDWARE)؛ گزارش benchmarks/results/render.md.

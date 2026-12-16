# جزئیات فاز 5: RHI و Vulkan

قانون کلی: هر گام جدا اجرا، تست و commit می‌شود. گام بعدی فقط بعد از پاس شدن معیارهای گام قبلی.

## گام 5.0 بررسی پیش‌نیازهای زبان (قبل از هر چیز)
کامپایلر ققنوس باید این قابلیت‌های FFI را داشته باشد؛ هرکدام کم بود همین‌جا به زبان اضافه کن:
- اعلام struct با چینش C (repr C): ترتیب فیلد، alignment، padding، union، آرایه‌ی ثابت در struct.
- bitfield و enumهای با اندازه‌ی مشخص (u32/i32)، flagهای ۶۴ بیتی.
- نوع اشاره‌گر خام و تابع‌اشاره‌گر با calling convention استاندارد (stdcall ویندوز).
- فراخوانی تابع از اشاره‌گر پویا (dlsym/GetProcAddress)، تعریف callback برای صدا زدن از بیرون.
- بارگذاری کتابخانه‌ی پویا با dlopen/LoadLibrary و گرفتن آدرس تابع.
- ثابت‌های ۶۴ بیتی بدون سرریز، تبدیل امن بین عدد صحیح و اشاره‌گر.
- سازوکار `unsafe` محدود: فقط در لایه‌ی FFI مجاز، با اعلان صریح.
تست: برنامه‌ای که libc یا یک کتابخانه‌ی سیستمی را dlopen کند، تابعی مثل getpid/qsort(با callback) را
صدا بزند؛ چینش struct با یک struct تست در یک برنامهٔ جداگانه (فقط برای تست) مقایسه شود.
پذیرش: تست‌ها پاس روی Linux و Windows.

## گام 5.1 ابزار تولید binding از vk.زبان ۱ (tools/vkgen)
ورودی: vk.زبان ۱ رسمی Khronos (به‌عنوان داده‌ی مشخصات، در docs/specs/ ذخیره، نسخه و هش ثبت).
مراحل:
1. پارسر زبان ۱ ساده‌ی خودمان (بدون کتابخانه): تگ، attribute، متن، CDATA، entity.
2. مدل داخلی: types (basetype، handle، enum، bitmask، struct، union، funcpointer، alias)، enums با
   مقدار و bitpos و extension-extend، commands (با alias و params)، features (نسخه‌ها)، extensions
   (platform، depends، promoted-to)، structextends (pNext chain)، `successcodes/errorcodes`.
3. تولید کد ققنوس: 
   - handleها به‌صورت نوع مبهم ۶۴ بیتی (dispatchable و non-dispatchable)؛
   - struct با چینش دقیق و فیلد sType با مقدار پیش‌فرض خودکار؛
   - enum و flagها با نام‌گذاری یکدست (حذف پیشوند VK_، سبک ققنوس)؛
   - جدول تابع به تفکیک سطح: global / instance / device، با بارگذار خودکار؛
   - ثابت‌های نسخه و extension name؛
   - جدول «کدام extension چه feature struct را لازم دارد».
4. تولید داده‌ی reflection: فهرست features/properties برای کوئری‌های قابلیت.
5. تست چینش: برای هر struct، جدول مقادیر sizeof/offset مورد انتظار را از قواعد ABI محاسبه کن
   (قانون ساده‌ی alignment C) و با خروجی ابزار مقایسه کن؛ برای ۱۰ struct بزرگ اضافه با درایور واقعی
   (vkGetPhysicalDeviceProperties) درستی سنجیده شود.
پذیرش: تولید کامل ≤ ۲ ثانیه؛ دو اجرا → خروجی یکسان بایت‌به‌بایت؛ خطا در زبان ۱ ناقص با پیام روشن.
تله: aliasها، enum با مقدار منفی، struct با union و آرایه، فیلدهای optional، `len` وابسته به فیلد دیگر.

## گام 5.2 لودر Vulkan (src/gpu/vulkan/loader)
- dlopen(libvulkan.so.1 / vulkan-1.dll)، vkGetInstanceProcAddr، سپس ساخت جدول global، instance،
  device (vkGetDeviceProcAddr برای حذف dispatch اضافه).
- مدیریت نبودن Vulkan: خطای واضح و نه crash؛ پیشنهاد نصب درایور.
- نسخه‌ی instance (vkEnumerateInstanceVersion) و فهرست layer/extension.
- پیاده‌سازی «لایه‌ی بارگذاری اضافی»: مسیر دلخواه برای ICD در حالت تست (متغیر محیطی).
تست: نمونه‌ای که فهرست instance extensionها و layerها را چاپ کند؛ تست بدون libvulkan (شبیه‌سازی با
مسیر نادرست) خطای کنترل‌شده بدهد.

## گام 5.3 Instance و Device (src/gpu/vulkan/device)
- ساخت instance با: application info، extensionهای surface مناسب پلتفرم، debug utils در debug.
- شمارش physical deviceها؛ امتیازدهی: نوع (discrete>integrated)، حافظه‌ی device-local، feature
  لازم، queue family کافی، پشتیبانی present؛ امکان override با متغیر محیطی/پارامتر.
- feature negotiation: برنامه فهرست «لازم» و «ترجیحی» می‌دهد؛ سیستم chain مناسب pNext
  (Vulkan11/12/13 features و extension features) را می‌سازد؛ نتیجه در ساختار Capabilities.
- queue: انتخاب خانواده‌ی graphics+present، compute اختصاصی، transfer اختصاصی؛ اگر نبود → fallback.
- logical device، جدول تابع device، ساخت VkQueue wrapperها با mutex ثبت (submit thread-safe).
- DeviceLost: تشخیص و مسیر بازیابی (بازساخت device) به‌عنوان قابلیت اختیاری.
تست: لیست deviceها با امتیاز؛ ساخت device با/بدون compute queue؛ درخواست feature ناموجود → خطای
دقیق با نام feature؛ اجرای روی حداقل دو درایور (مثلاً Mesa و NVIDIA) و ثبت خروجی.

## گام 5.4 تخصیص‌دهنده‌ی حافظه‌ی GPU (src/gpu/memory)
- شمارش heapها و memory typeها؛ جدول «استفاده → ترجیح type»: GpuOnly، CpuToGpu(upload)،
  GpuToCpu(readback)، Staging، Transient(lazily allocated)، ResizableBAR.
- بلوک‌های بزرگ (مثلاً ۶۴MB) + sub-allocation با TLSF (O(1)) یا buddy؛ pool برای منابع کوچک یکنواخت؛
  dedicated allocation برای منابع بزرگ یا وقتی درایور ترجیح می‌دهد (VK_KHR_dedicated_allocation).
- حدود: bufferImageGranularity، nonCoherentAtomSize، maxMemoryAllocationCount.
- map دائمی برای host-visible، flush/invalidate خودکار وقتی non-coherent.
- budget: VK_EXT_memory_budget؛ پاسخ به کمبود: آزادسازی cache، سپس خطای OOM قابل‌گرفتن.
- aliasing منابع transient با برچسب lifetime (برای render graph).
- defragmentation افزایشی با کپی روی transfer queue؛ تضمین‌ها: هندل‌ها معتبر می‌مانند.
- آمار: مصرف per-heap/per-type، fragmentation، تعداد بلوک، dump متنی.
تست: ۱ میلیون عملیات alloc/free تصادفی با اندازه/alignment تصادفی → عدم هم‌پوشانی (بررسی با مدل
مرجع)، fragmentation < ۱۰٪؛ تست multi-thread؛ تست OOM کنترل‌شده با حد مصنوعی.
تله: granularity بین بافر و تصویر خطی/بهینه، alignment تکسچر، حافظه‌ی lazily allocated.

## گام 5.5 منابع (src/gpu/vulkan/resources)
- Buffer: usage flags، آپلود: staging ring (حلقه‌ی ۳ فریم)، آپلود بزرگ با chunk، sparse اختیاری.
- Image: انواع 1D/2D/3D/Cube/Array، mips، samples، format capability query (ویژگی‌های فرمت)،
  تولید mip با blit یا compute، compression BCn/ASTC با query پشتیبانی.
- ImageView و Sampler با cache و hash (دوباره‌سازی تکراری نشود).
- handleهای نسل‌دار (index + generation) در RHI؛ حذف تاخیری: صف آزادسازی با شماره‌ی frame-in-flight.
- نام‌گذاری debug (VK_EXT_debug_utils) خودکار.
تست: ساخت/حذف ۱ میلیون handle → استفاده از handle حذف‌شده خطای قطعی (نه UB)؛ آپلود تکسچر و
بازخوانی (roundtrip) بیت‌به‌بیت برای فرمت‌های ۸ بیتی، ۱۶ بیتی float، ۳۲ بیتی float.

## گام 5.6 Command recording و همگام‌سازی (src/gpu/vulkan/commands)
- CommandPool per-thread per-frame؛ command buffer ring؛ reset بهینه؛ secondary برای موازی‌سازی ثبت.
- API سطح بالا: begin/end، beginRendering (dynamic rendering)، bind، draw، dispatch، copy، blit،
  clear، pushConstants، query، debug region. ثبت بدون allocation در مسیر داغ.
- همگام‌سازی: fence و timeline semaphore؛ مدل frame-in-flight (۲–۳ فریم)؛ submit دسته‌ای.
- barrier API: در سطح RHI، «حالت منبع» به‌صورت صریح (ShaderRead, RenderTarget, CopySrc...)
  و ترجمه به stage/access/layout Vulkan (جدول تبدیل مستند و تست‌شده). synchronization2 در صورت وجود.
- queue ownership transfer بین خانواده‌ها (graphics ↔ compute ↔ transfer).
تست: ۳ نمونه‌ی روش‌های مختلف barrier (تکسچر نوشته‌شده در یک پاس و خوانده‌شده در پاس بعد)
با لایه‌ی validation رسمی بدون هشدار؛ تست race عمدی در نمونه‌ی منفی که validation خودمان باید بگیرد.

## گام 5.7 Swapchain و Surface (src/gpu/vulkan/swapchain)
- surface از handle پنجره‌ی فاز 4 (xlib/xcb/wayland/win32).
- انتخاب فرمت (sRGB/HDR10/scRGB)، present mode (FIFO/Mailbox/Immediate/relaxed)، تعداد تصویر،
  transform، alpha، پشتیبانی VRR.
- بازسازی خودکار روی out-of-date/suboptimal/resize/minimize (اندازه‌ی صفر).
- نمایش چند پنجره‌ای: swapchain مستقل برای هر پنجره، device مشترک.
- ثبت زمان present (VK_GOOGLE_display_timing/present_timing) در صورت وجود، برای frame pacing.
تست: resize و minimize ۱۰۰۰ بار پشت‌سرهم؛ جابجایی پنجره بین مانیتورها با DPI متفاوت؛ بدون crash.

## گام 5.8 Descriptor، Pipeline، Shader module
- Descriptor: مدل پیش‌فرض bindless (descriptor indexing: update-after-bind، partially-bound،
  runtime array) با یک set بزرگ؛ مدل سنتی (bind group) به‌عنوان fallback وقتی feature نیست.
- مدیریت: pool، تخصیص خطی، آزادسازی با frame، آپدیت دسته‌ای.
- PipelineLayout از reflection شیدر (فاز 6) خودکار؛ تا آن زمان دستی.
- Pipeline: graphics (dynamic rendering، vertex input، blend، depth/stencil، raster، dynamic states)،
  compute، (mesh/RT در فاز 9)؛ cache با VkPipelineCache و ذخیره‌ی دیسک (با اعتبارسنجی هدر)؛
  ساخت ناهمگام روی job system؛ pipeline libraries در صورت وجود.
- ShaderModule: از SPIR-V؛ تا آماده شدن فاز 6، با فایل‌های SPIR-V از پیش ساخته‌شده برای تست‌ها
  (تولیدشده با ابزار رسمی فقط به‌عنوان داده‌ی تست و ثبت‌شده در tests/golden).
تست: ساخت ۱۰۰۰ pipeline با cache گرم و سرد و اندازه‌گیری زمان؛ تغییر state پویا بدون ساخت مجدد.

## گام 5.9 لایه‌ی RHI عمومی (src/gpu/rhi)
هدف: API یکسان برای بک‌اندهای آینده. اصول طراحی:
- مجموعه‌ی کوچک مفاهیم؛ هر چیزی که در Vulkan و D3D12 هر دو معنا دارد → در RHI؛ چیزهای خاص یک
  بک‌اند → extension اختیاری با capability.
- هیچ تایپ بک‌اند در API عمومی نشت نکند.
- خطاها Result هستند؛ هیچ panic در مسیر عادی.
نمونه‌ی شبه‌کد API (سینتکس نهایی را با زبان خودت تطبیق بده):

    let device = rhi.createDevice({ backend: auto, features: { required: [bindless], preferred: [meshShader] } })?
    let swap   = device.createSwapchain(window, { format: sRGB, vsync: true })?
    let tex    = device.createTexture({ size: [1024,1024], format: RGBA8, usage: [Sampled, CopyDst], mips: auto })?
    let buf    = device.createBuffer({ size: 64*KB, usage: [Vertex, CopyDst], memory: GpuOnly })?
    let pso    = device.createGraphicsPipeline({ shader: lit, targets: [swap.format], depth: D32 })?

    loop {
        let frame = swap.acquire()?
        let cl = device.newCommandList(Graphics)
        cl.beginRendering({ color: [frame.view], clear: [0.1,0.1,0.1,1] })
        cl.bindPipeline(pso)
        cl.draw(3)
        cl.endRendering()
        device.submit(cl)
        swap.present(frame)
    }

- Capabilities: ساختار ثابت با فیلدهای: maxTextureSize، bindless، meshShader، rayTracing، vrs،
  timelineSemaphore، subgroupSize، تعداد queue، رزرو حافظه‌ی device، نام و vendor.
- تابع `device.describe()` که گزارش کامل قابل‌خواندن بدهد.
تست: همان نمونه‌های فاز 5 فقط از طریق API عمومی؛ در RHI هیچ import مستقیم از vulkan نباشد
(تست معماری: ابزاری که وابستگی‌های ماژولی را بررسی کند).

## گام 5.10 لایه‌ی validation خودمان (src/gpu/rhi/validation)
فعال در debug، قابل‌خاموش در release با هزینه‌ی صفر.
- ردیابی حالت هر منبع (layout، آخرین نویسنده/خواننده، queue مالک) → هشدار برای hazard (RAW/WAR/WAW).
- بررسی lifetime: استفاده از منبع حذف‌شده، حذف منبع در حال استفاده GPU.
- بررسی bind: pipeline بدون descriptor لازم، mismatch فرمت رنگ با render target، push constants
  بزرگ‌تر از حد، dispatch با اندازه‌ی ۰ یا بیش از حد.
- پیام‌ها دو‌زبانه و با نام debug منبع؛ شمارنده‌ی تکرار برای جلوگیری از اسپم.
- حالت «sync validation» سبک و قابل‌خاموش.
تست: ۳۰ سناریوی عمداً اشتباه؛ هرکدام باید دقیقاً یک خطای مشخص بدهد (تست منفی).

## گام 5.11 نمونه‌ها (examples/gpu)
به ترتیب: ۱) مثلث ۲) مستطیل با index ۳) تکسچر + sampler ۴) uniform/push constant و چرخش
۵) depth + MSAA ۶) offscreen render و نمایش ۷) mipmap generation ۸) compute (تولید تصویر)
۹) bindless با ۱۰۰۰ تکسچر ۱۰) resize/minimize ۱۱) multi-window ۱۲) instancing ۱۰۰ هزار
۱۳) readback و ذخیره‌ی تصویر (برای golden test).
هر نمونه: README کوتاه + تست golden تصویری (ذخیره‌ی تصویر مرجع در tests/golden با هش).

## گام 5.12 پایداری و پذیرش نهایی فاز 5
- اجرای تمام نمونه‌ها با لایه‌ی Khronos validation → صفر هشدار/خطا.
- ۲۴ ساعت stress: ساخت/حذف تصادفی منابع، resize، تغییر pipeline؛ صفر crash، صفر نشت حافظه
  (CPU و GPU: مقایسه‌ی مصرف اول و آخر).
- بنچمارک‌ها (benchmarks/results/gpu-rhi.md): CPU time ثبت ۱۰۰ هزار draw، زمان ساخت منبع،
  throughput آپلود، تأخیر frame.
- گزارش سخت‌افزار: حداقل دو تولیدکننده؛ تفاوت‌های درایور ثبت.
- به‌روزرسانی STATUS.md و DECISIONS.md.

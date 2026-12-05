# فاز 5: RHI و بک‌اند Vulkan، تخصیص‌دهنده‌ی حافظه‌ی GPU

پیش‌نیاز: فاز 2 و 4.
منابع: Vulkan Specification رسمی و vk.زبان ۱ (رجیستری Khronos)، Vulkan Guide رسمی. از کد
loader و ولیدیشن لایه‌ها کپی نکن. bindingها را با ابزار تولید کد خودمان از vk.زبان ۱ بساز.

بخش A: ابزار تولید binding (tools/vkgen)
- پارس vk.زبان ۱ با پارسر زبان ۱ خودمان، تولید: نوع‌ها، enum، struct با چینش دقیق، تابع‌ها، extensionها،
  feature/properties chain، شناسه‌ی نسخه، متادیتای ویژگی‌ها.
- بارگذاری پویا: libvulkan با dlopen، سپس global → instance → device function pointer.
- تست: چینش هر struct (sizeof/offset) در برابر جدول مقادیر مرجع مستخرج از spec.

بخش B: لایه‌ی Vulkan خام ایمن (src/gpu/vulkan)
- instance، انتخاب physical device با امتیازدهی، queue family، logical device، فعال‌سازی
  خودکار feature/extensionها بر اساس نیاز و موجودی، پشتیبانی Vulkan 1.0 تا آخرین نسخه.
- swapchain با بازسازی خودکار، present modes، HDR، surface از فاز 4.
- command buffer pool/ring، ثبت امن، secondary، resetting بهینه.
- ساختار صف‌ها: graphics/compute/transfer مجزا، async، timeline semaphore.

بخش C: RHI یکپارچه (src/gpu/rhi) — سطح عمومی API
- اشیا: Device، Queue، CommandList، Buffer، Texture، TextureView، Sampler، Shader، Pipeline
  (Graphics/Compute/Mesh/RayTracing)، BindGroup/DescriptorSet، Fence، Swapchain، QuerySet.
- طراحی: مقادیر handle نسل‌دار (نه pointer خام)، مالکیت واضح، destruction تاخیری (deferred)
  بعد از اتمام GPU، بدون undefined behavior در API عمومی.
- bindless/descriptor indexing به‌عنوان مسیر اصلی، push constants، dynamic rendering.
- یادداشت قابلیت‌ها: ساختار Capabilities مشترک که هر بک‌اند پر می‌کند؛ قابلیت غایب → خطای
  صریح یا fallback مستند.
- نام‌گذاری منابع برای دیباگ، markers/regions.

بخش D: Allocator حافظه‌ی GPU (src/gpu/memory)
- انتخاب memory type بر اساس استفاده (device-local، staging، readback، host-visible)،
  sub-allocation (TLSF یا buddy + pool)، dedicated allocation، budget (VK_EXT_memory_budget)،
  defragmentation، aliasing، transient resources، آمار و visualizer متنی.
- staging ring برای آپلود، آپلود ناهمگام روی transfer queue.

بخش E: لایه‌ی validation خودمان
- بررسی در حالت debug: وضعیت تصویر/barrier، lifetime، bind نشده، mismatch descriptor،
  استفاده بعد از حذف، تداخل نوشتن/خواندن؛ پیام‌ها به فارسی/انگلیسی با نام منبع.
- (علاوه بر آن، با لایه‌ی رسمی Khronos validation در CI محلی تست شود؛ فقط تست، نه وابستگی.)

نمونه‌های تست/نمایش (examples/gpu):
 1) مثلث ۲) تکسچر و mip ۳) uniform/push constants ۴) depth و MSAA ۵) چندپاس offscreen
 6) compute ساده ۷) bindless ۸) resize/minimize بدون crash ۹) multi-window.

پذیرش:
- همه‌ی نمونه‌ها بدون هیچ هشدار از validation رسمی Khronos و لایه‌ی خودمان.
- تست golden تصویری برای هر نمونه (مقایسه پیکسلی با تلرانس).
- overhead CPU ثبت ۱۰۰ هزار draw (با bindless) ≤ مقدار هدف؛ allocator: fragmentation < ۱۰٪
  پس از ۱ میلیون تخصیص/آزادسازی تصادفی.
- ۲۴ ساعت stress (resize، ساخت/حذف منبع) بدون crash و نشت.
ریسک: تفاوت درایورها (NVIDIA/AMD/Intel/Mesa)؛ روی حداقل دو تولیدکننده تست و ثبت شود.

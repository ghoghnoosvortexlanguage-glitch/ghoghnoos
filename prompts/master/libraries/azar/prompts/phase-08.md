# فاز 8: بک‌اندهای D3D12، Metal، OpenGL و Software

پیش‌نیاز: فاز 5 تا 7.
منابع: مستندات رسمی Direct3D 12 (Microsoft Learn، D3D12 functional spec)، مستندات Metal و
MSL spec رسمی اپل، مشخصات OpenGL/GLES (Khronos)، مستندات DXIL رسمی (در صورت دسترسی)،
مشخصات رسمی COM برای ARM64/x64.

بخش A: D3D12 (src/gpu/d3d12)
- COM را خودمان از صفر روی FFI (vtable دستی، QueryInterface، ref counting امن)، تولید binding
  از هدرهای رسمی/متادیتا با ابزار خودمان (در صورت امکان از متادیتای win32metadata عمومی به‌عنوان
  داده‌ی ورودی مشخصات، نه کد).
- dxgi: enumeration، swapchain flip-model، tearing، HDR.
- root signature، descriptor heap مدیریت‌شده، enhanced barriers، command allocator ring،
  fence، placed resource، heap، mesh shader، DXR، VRS، sampler feedback به‌صورت قابلیت اختیاری.
- مدل نگاشت: RHI → D3D12 بدون نشت انتزاع؛ تفاوت‌ها با capability query مدیریت شود.
- شیدر: خروجی DXIL (SM 6.x) از IR خودمان. تله‌ی مهم: DXIL نیاز به «امضا/اعتبارسنجی» دارد؛
  بدون امضای معتبر، درایورها در حالت عادی قبول نمی‌کنند. مسیرهای ممکن:
   (1) پیاده‌سازی الگوریتم هش/امضای مستند شده‌ی DXIL توسط خودمان؛
   (2) حالت توسعه‌دهنده (experimental shader models)؛
   (3) تا آماده شدن DXIL، خروجی DXBC (SM 5.1) برای D3D12 با محدودیت‌ها.
  در سند طراحی هر سه را بسنج، ریسک حقوقی/فنی را ثبت و تصمیم را در DECISIONS.md بنویس.

بخش B: Metal (src/gpu/metal)
- ارتباط با runtime اپل (Objective-C runtime از طریق FFI)، device/queue/command buffer،
  argument buffers، تولید MSL از IR، heap و منابع.
- (اگر دسترسی سخت‌افزار macOS نیست: اسکلت + تست با شبیه‌ساز مستندات؛ وضعیت را صادقانه ثبت کن.)

بخش C: OpenGL/GLES (src/gpu/gl)
- فقط برای سازگاری قدیمی: مسیر ساده، تولید GLSL، emulate مفاهیم command list. اولویت پایین.

بخش D: Software rasterizer (src/gpu/software)
- اجرای کامل RHI روی CPU با بایت‌کد shader فاز 6: raster تایل‌محور چندنخی، SIMD، تکسچر، depth،
  blend، compute shader روی CPU. هدف: تست در CI بدون GPU، سرور، fallback.

پذیرش:
- همه‌ی نمونه‌ها و golden تصویری فاز 5 تا 7 روی هر بک‌اند فعال بدون تغییر کد برنامه پاس شوند
  (تلرانس تفاوت پیکسلی مشخص در TARGETS).
- software: مثلث/تکسچر/compute با درستی بیت‌به‌بیت با GPU (برای عملیات قطعی) و FPS ثبت‌شده.
- هر قابلیت غایب در بک‌اندی باید خطای صریح بدهد، نه رفتار خاموش اشتباه.

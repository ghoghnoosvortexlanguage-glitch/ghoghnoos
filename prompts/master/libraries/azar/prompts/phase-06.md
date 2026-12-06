# فاز 6: کامپایلر Shader اختصاصی

پیش‌نیاز: فاز 5 (و بخشی از فاز 1 برای ریاضی).
منابع: SPIR-V Specification رسمی (و فهرست instructionها)، GLSL.std.450 spec، مشخصات
Vulkan برای interface، مستندات رسمی HLSL/DXIL (برای فاز 8). زبان shader خودمان را طراحی کن؛
کپی گرامر یا کد کامپایلرهای دیگر ممنوع.

بخش A: زبان shader
- زیرمجموعه‌ی غغنوس با انواع GPU (vec/mat/half/int8، sampler، image، buffer، atomic)،
  توابع، struct، generic ساده، ماژول و import، compile-time constant، permutation/specialization
  (به‌جای #define)، attribute برای stage، binding، workgroup.
- امنیت و سادگی: بدون pointer خام، بررسی دامنه‌ی index به‌صورت اختیاری، پیام خطای فارسی/انگلیسی
  با موقعیت دقیق.

بخش B: فرانت‌اند
- lexer، parser، نمودار نحو، تحلیل معنایی، type check، resolve نام، بررسی stage interface.

بخش C: IR میانی (SSA)
- طراحی IR خودمان با ساختارهای structured control flow (برای سازگاری SPIR-V/MSL/DXIL)،
  تایپ‌ها، decorations، حافظه، تماس‌ها، intrinsicهای GPU.
- پاس‌ها: constant folding، DCE، CSE، inlining، mem2reg، loop-invariant motion، loop unrolling،
  strength reduction، تجزیه‌ی struct، اختصاص ثبات‌-دوست، dead-binding elimination.
- verifier IR بعد از هر پاس (در حالت debug).

بخش D: بک‌اند SPIR-V
- تولید SPIR-V معتبر از IR؛ capabilityها و extensionها به‌طور خودکار؛ reflection کامل
  (bindingها، push constants، specialization constants، ورودی/خروجی، workgroup size)؛
  اعتبارسنج SPIR-V خودمان (قوانین spec).
- cache محتوا-محور shader؛ hot reload؛ خروجی debug info (نام متغیر، خط منبع).
- بک‌اند «بایت‌کد CPU»: اجرای همان shader روی CPU (پایه‌ی rasterizer نرم‌افزاری فاز 8).

پذیرش:
- ۲۰۰ shader تست (vertex/fragment/compute/mesh) کامپایل و اجرا روی Vulkan؛ خروجی با golden.
- اعتبارسنج spirv داخلی ۱۰۰٪ خروجی‌ها را معتبر بداند و با اعتبارسنج رسمی Khronos (فقط در تست)
  توافق داشته باشد.
- fuzz فرانت‌اند ۲ ساعت بدون crash؛ زمان کامپایل shader متوسط < ۵ms (هدف TARGETS).
- بهینه‌ساز: روی بنچمارک‌های shader حداقل برابر با خروجی بدون‌بهینه‌سازی و مثبت در بیشتر موارد؛
  هر پاس تست معادل بودن معنایی (تفاوت خروجی با/بدون بهینه‌سازی).
ریسک: بزرگی کار؛ ابتدا زیرمجموعه‌ی کوچک بساز و گام‌به‌گام بزرگ کن.

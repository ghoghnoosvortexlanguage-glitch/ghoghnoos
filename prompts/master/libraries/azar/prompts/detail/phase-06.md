# جزئیات فاز 6: کامپایلر Shader اختصاصی

اصل: کوچک شروع کن (vertex+fragment ساده → SPIR-V معتبر)، بعد گسترش بده. هر گام یک «ارتباط
کامل انتها به انتها» (از متن تا اجرا روی GPU) دارد، نه فقط یک بخش جداگانه.

## گام 6.0 طراحی زبان shader (سند docs/design/shader-language.md)
تصمیم‌هایی که باید قبل از کد ثبت شوند:
- سبک نحو: همان خانواده‌ی ققنوس (زیرمجموعه) تا یادگیری یکی باشد؛ کلیدواژه‌های مخصوص GPU.
- انواع: bool, i8/i16/i32/i64, u8..u64, f16/f32/f64, vecN/matNxM، آرایه‌ی ثابت، struct،
  sampler/texture/storage-image/buffer، acceleration structure (فاز 9)، atomic انواع.
- stageها: vertex, fragment, compute, mesh, task، RT stages (فاز 9).
- ورودی/خروجی با attribute: @location، @builtin(position)، @binding(set,binding)، @push_constant،
  @workgroup_size، @specialize (specialization constant).
- ماژول و import؛ تابع و inline؛ generic ساده (قبل از کامپایل گسترش یابد)؛ ثابت زمان‌کامپایل؛
  بدون recursion (محدودیت GPU)؛ بدون pointer خام (مرجع/slice امن)، دسترسی buffer با bounds-check
  اختیاری.
- permutation: به‌جای #define، پارامتر زمان‌کامپایل (`shader lit<hasNormalMap: bool>`).
نمونه‌ی شبه‌کد:

    struct VsOut { @builtin(position) pos: vec4, @location(0) uv: vec2 }

    @vertex
    fn زبان ۱(@location(0) p: vec3, @location(1) uv: vec2) -> VsOut {
        return VsOut { pos: mvp * vec4(p, 1.0), uv: uv }
    }

    @fragment
    fn fs(i: VsOut) -> @location(0) vec4 {
        return sample(tex, samp, i.uv)
    }

- سند ثبت تصمیم‌های امنیت/سادگی و لیست «چه چیز عمداً حذف شده» (مثل goto، recursion).

## گام 6.1 Lexer
- توکن‌ها با موقعیت (فایل، خط، ستون، offset)؛ UTF-8 کامل (شناسه فارسی اختیاری)؛ کامنت تودرتو؛
  literal عددی (hex/bin/float/with suffix)؛ رشته (برای attribute).
- خطای لغوی با ادامه (error recovery) و پیام دقیق.
تست: جدول ۲۰۰ ورودی golden، fuzz ۱ ساعت.

## گام 6.2 Parser و AST
- recursive descent با Pratt برای عبارات؛ AST با arena؛ node idهای پایدار برای debug info.
- error recovery: همگام‌سازی روی `;` و `}`؛ حداکثر خطای گزارش‌شده.
- تولید «formatter» اولیه از AST (برای تست رفت‌وبرگشت: parse → print → parse معادل).
تست: ۳۰۰ برنامه‌ی معتبر و ۳۰۰ نامعتبر با پیام مورد انتظار؛ fuzz.

## گام 6.3 تحلیل معنایی
- symbol table و scope، resolve import، type check، تبدیل ضمنی محدود، overload محدود،
  بررسی stage interface (خروجی vertex = ورودی fragment)، بررسی bindingهای تکراری،
  بررسی محدودیت‌ها (اندازه‌ی push constant، تعداد attribute)، بررسی uniform control flow برای
  عملیات derivative/subgroup، تشخیص recursion و حلقه‌ی بی‌نهایت واضح.
- پیام‌های خطا با پیشنهاد اصلاح («منظورت … بود؟»).
تست: مجموعه‌ی خطاهای معنایی با خروجی دقیق.

## گام 6.4 IR (SSA)
- ساختار: module → function → block → instruction؛ نوع‌ها uniqued؛ constants uniqued.
- control flow ساختاریافته: if/loop/switch به‌صورت region (مطابق نیاز SPIR-V: merge block، continue
  target) تا بدون تبدیل پیچیده به SPIR-V برود.
- حافظه: متغیرهای لوکال (alloca) → mem2reg؛ buffer/uniform/shared/private/push با address space.
- intrinsics: ریاضی (از GLSL.std.450 معادل)، ساخت/استخراج vector، sample/load/store، atomic،
  barrier، subgroup، derivative، discard/demote.
- verifier: type consistency، dominance، ساختار merge، استفاده قبل از تعریف.
تست: ساخت IR دستی + verifier؛ print/parse متنی IR (برای تست‌های golden پاس‌ها).

## گام 6.5 Lowering از AST به IR
- ساخت SSA، تبدیل عبارات، short-circuit، swizzle، ساختارها، آرایه‌ها، فراخوانی (inlining اجباری برای
  سادگی نسخه‌ی اول)، specialization constant، entry point و interface.
تست: برنامه‌های نمونه → IR → اجرای مفسر IR (تست‌ها بدون GPU) با نتایج مورد انتظار.
(مفسر IR روی CPU همان پایه‌ی بایت‌کد CPU گام 6.9 است.)

## گام 6.6 بک‌اند SPIR-V
مرجع: SPIR-V spec رسمی. ساختار خروجی:
1. هدر: magic number (0x07230203)، نسخه (1.0..1.6 بسته به هدف)، generator id، bound، schema.
2. ترتیب بخش‌ها (طبق spec): Capability → Extension → ExtInstImport → MemoryModel → EntryPoint →
   ExecutionMode → Debug (Source/Name) → Annotation (Decorate) → Types/Constants/Global vars →
   توابع.
3. تخصیص id (شمارنده)، حذف تکرار type/constant، decorations (Location، Binding، DescriptorSet،
   BuiltIn، Block، Offset، ArrayStride، RelaxedPrecision، NonWritable...).
4. اشاره‌گرها: StorageClass (Input/Output/Uniform/StorageBuffer/PushConstant/Workgroup/Private/
   Function/UniformConstant)، لایه‌ی حافظه std140/std430/scalar طبق قوانین spec.
5. کنترل جریان: OpSelectionMerge/OpLoopMerge و branchهای ساختاریافته؛ Phi.
6. capabilityها و extensionها: خودکار از ویژگی‌های استفاده‌شده (مثلاً Int64، Float16، Shader،
   RuntimeDescriptorArray، GroupNonUniform...)، و کنترل نسخه‌ی هدف Vulkan.
7. debug info اختیاری (OpLine، OpName، NonSemantic.Shader.DebugInfo).
تست: هر خروجی را بایت‌به‌بایت با اعتبارسنج داخلی (گام 6.8) و در CI با اعتبارسنج رسمی Khronos
(فقط ابزار تست) بررسی کن؛ اجرای روی GPU با گام 5.
تله: ترتیب دقیق بخش‌ها، `OpVariable` فقط در ابتدای block اول تابع، layout قوانین alignment،
ساختار merge/continue block، صراحت استفاده‌ی ID قبل از تعریف مجاز نیست (به‌جز موارد spec).

## گام 6.7 Reflection
- خروجی: فهرست stageها، ورودی/خروجی (location، type)، descriptor bindingها (set، binding،
  type، count، stageهای استفاده‌کننده)، push constant range، specialization constantها،
  workgroup size، حافظه‌ی shared، قابلیت‌های لازم.
- ساخت خودکار PipelineLayout و DescriptorSetLayout از reflection (اتصال به گام 5.8).
- فرمت قابل‌ذخیره (زبان ۲/باینری) برای cache.

## گام 6.8 اعتبارسنج SPIR-V داخلی
- قوانین: ساختار ماژول، ترتیب بخش‌ها، type، decoration، StorageClass، capability،
  control-flow، dominance، تعریف قبل از استفاده، محدودیت‌های Vulkan (VUID ساده‌شده).
- ابزار مستقل: `آذر shader بررسی file.spv`.
تست: مجموعه‌ی SPIR-V معتبر و مخدوش (مثبت و منفی) با نتایج مورد انتظار.

## گام 6.9 بایت‌کد CPU (برای software rasterizer فاز 8)
- از همان IR: lowering به بایت‌کد رجیستری ساده + مفسر SIMD دسته‌ای (۸ یا ۱۶ lane)،
  سپس JIT اختیاری (بعداً).
- تضمین: نتیجه‌ی عددی هم‌ارز (تلرانس مشخص) با اجرای GPU برای shaderهای تست.

## گام 6.10 بهینه‌ساز
پاس‌ها به ترتیب اولویت (هرکدام جدا، با تست معادل‌بودن):
1. constant folding و propagation  2. DCE  3. inlining  4. mem2reg  5. CSE/GVN ساده
6. loop-invariant زبان ۳ motion  7. loop unrolling (کوچک و ثابت)  8. strength reduction
9. تجزیه‌ی struct (SROA)  10. dead-binding elimination (حذف binding بی‌استفاده)
11. ادغام عملیات vector.
تست معادل‌بودن: هر shader نمونه با/بدون هر پاس اجرا شود (مفسر CPU) و خروجی یکسان باشد؛
fuzz تفاضلی: تولید برنامه‌ی تصادفی کوچک، اجرا بدون بهینه‌سازی و با بهینه‌سازی، مقایسه.

## گام 6.11 Cache، hot reload، ابزار
- cache محتوا-محور: کلید = هش (سورس + imports + permutation + نسخه‌ی کامپایلر + هدف).
- hot reload: فایل‌های شیدر را watch، کامپایل ناهمگام، جایگزینی pipeline بدون توقف برنامه؛
  در خطا: ادامه با نسخه‌ی قبلی + نمایش خطا.
- ابزار CLI: `آذر shader کامپایل file --target spirv|cpu`، dump IR، dump reflection، timing پاس‌ها.
- LSP سبک برای زبان shader (رنگ‌آمیزی، خطا، رفتن به تعریف) در فاز 14.

## گام 6.12 پذیرش نهایی فاز 6
- ۲۰۰ shader تست (۷۰ fragment، ۳۰ vertex، ۷۰ compute، ۳۰ ویژه) کامپایل و روی GPU اجرا؛
  خروجی تصویری با golden مقایسه (تلرانس ثبت‌شده).
- ۱۰۰٪ SPIR-V خروجی معتبر طبق اعتبارسنج داخلی و رسمی.
- fuzz فرانت‌اند و بک‌اند ۲ ساعت بدون crash/hang.
- زمان کامپایل: میانه < ۵ms، p99 < ۳۰ms (ثبت اعداد).
- بهینه‌ساز: گزارش «تعداد دستور قبل/بعد» و زمان GPU برای ۱۰ shader بنچمارک.

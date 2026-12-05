# نیازمندی‌های کامل کتابخانه آذر

## A. لایه‌ی گرافیک و محاسبه (هدف اصلی: همه‌ی قابلیت‌های Vulkan و DirectX در یک لایه)

### A1. RHI یکپارچه (Render Hardware Interface)
یک API واحد و ایمن که پشتش بک‌اندهای زیر باشند، با انتخاب خودکار بهترین بک‌اند:
- Vulkan (لینوکس/ویندوز/اندروید)، شامل 1.0 تا آخرین نسخه و extensionهای مهم
- Direct3D 12 (ویندوز)، شامل قابلیت‌های D3D12 Ultimate
- Metal (macOS/iOS)
- OpenGL/GLES به‌عنوان بک‌اند سازگاری قدیمی
- Software rasterizer روی CPU (برای تست، سرور بدون GPU و fallback)
قابلیت‌هایی که RHI باید در سطح یکسان بپوشاند:
- دستگاه و صف‌ها: graphics, compute, transfer, صف‌های ناهمگام
- منابع: بافر، تکسچر (1D/2D/3D/Cube/Array)، sampler، تکسچر sparse/virtual
- Pipeline: graphics، compute، mesh shader، ray tracing pipeline
- Bindless / descriptor indexing، push constants، root signature معادل
- Dynamic rendering، render pass حذف‌شونده، subpass
- Synchronization: barrier، fence، semaphore، timeline semaphore با مدل ساده‌ی خودکار
- Multi-GPU، memory aliasing، async compute، async copy
- Ray tracing (acceleration structure، ray query، SBT)
- Variable rate shading، mesh/task shader، work graphs اگر موجود بود
- Present/swapchain، HDR، VRR، چند مانیتور
- Query و پروفایل GPU: timestamp، pipeline statistics، occlusion
- Debug: لایه‌ی validation خودمان، نام‌گذاری منابع، capture hook
- Capability query یکسان: هر بک‌اند فهرست قابلیت‌هایش را به یک ساختار مشترک گزارش کند

### A2. GPU Memory Allocator اختصاصی
sub-allocation، defragmentation، budget، residency، suballocation خطی/pool/buddy.

### A3. کامپایلر Shader اختصاصی (یک زبان shader برای همه)
- یک زبان shader به سبک ققنوس (یا زیرمجموعه‌ی ققنوس) که به همه‌ی بک‌اندها کامپایل شود:
  SPIR-V (Vulkan)، DXIL یا DXBC (D3D12)، MSL (Metal)، GLSL (GL)، و بایت‌کد CPU
- IR میانی خودمان، بهینه‌ساز (constant folding، DCE، inlining، loop opts)، reflection
- hot reload، cache پایدار شیدر، تشخیص خطا با پیام روشن
- مشخصات فرمت خروجی را فقط از مشخصات رسمی بگیر (SPIR-V spec و ...)

### A4. Render Graph
گراف خودکار پاس‌ها، مدیریت خودکار barrier و lifetime منابع، aliasing، multi-queue scheduling،
فشرده‌سازی پاس‌ها، debug visualizer.

### A5. محاسبات GPU عمومی (جایگزین Compute/OpenCL/CUDA-سطح-عمومی)
kernel به زبان shader خودمان، reduction/scan/sort آماده، BLAS/GEMM بهینه، memory pooling،
اجرای هم‌زمان روی CPU و GPU، انتخاب خودکار دستگاه.

### A6. رندر آماده (اختیاری روی RHI)
Forward+/Deferred/Visibility buffer، PBR، سایه‌ها (cascade، RT)، GI، تونمپ، TAA/upscaler،
particles، terrain، sky/atmosphere، 2D renderer، vector graphics (مسیر، متن)، UI renderer.

## B. پایه‌ی زبان و سیستم

### B1. Base و ریاضی
- انواع پایه، Option/Result، ظروف: آرایه‌ی پویا، hashmap (Swiss-table-like)، btree، heap،
  ring buffer، bitset، small-vector، arena، intrusive list، slotmap
- ریاضی: بردار/ماتریس/کواترنیون، SIMD عمومی (SSE/AVX/NEON/WASM-SIMD با API یکسان)،
  هندسه، نویز، آمار، اعداد بزرگ، fixed-point، decimal، تاریخ شمسی/میلادی/قمری
- ریاضی قطعی (deterministic) برای شبیه‌سازی و آنلاین

### B2. حافظه
allocatorها: arena، pool، slab، stack، thread-local، tracking، leak detection، حفاظت از overflow.

### B3. همزمانی
thread، mutex، atomic، lock-free queue، job system با work-stealing، fiber/coroutine،
async/await، channel، task graph، parallel-for، thread pool با affinity و اولویت.

### B4. سیستم‌عامل
فایل و مسیر، فایل‌های memory-mapped، مانیتور تغییر فایل، پردازه‌ها، pipe، سیگنال،
متغیر محیطی، اطلاعات سخت‌افزار، ساعت با دقت بالا، دایرکتوری‌های استاندارد، کلیپ‌بورد،
واگذاری به io_uring/IOCP/kqueue با یک API ناهمگام یکسان.

### B5. شبکه
TCP/UDP/Unix socket، DNS، TLS 1.3 اختصاصی، HTTP/1.1/2/3 (QUIC)، WebSocket، gRPC-سبک،
سرور و کلاینت، پروکسی، rate limit، mDNS، NAT traversal (STUN/ICE)، WebRTC-سطح، QoS.

### B6. رمزنگاری (فقط الگوریتم‌های استاندارد، با تست بردارهای رسمی)
SHA-2/3، BLAKE3، HMAC، HKDF، AES-GCM، ChaCha20-Poly1305، Ed25519، X25519، ECDSA، RSA،
Argon2/scrypt، CSPRNG، X.509، مقایسه‌ی ثابت-زمان. هر الگوریتم با بردارهای تست رسمی تأیید شود.

### B7. فشرده‌سازی و سریال‌سازی
deflate/gzip، zstd-سطح، lz4-سطح، brotli-سطح، zip/tar؛ زبان ۱، TOML، زبان ۲، زبان ۳، CSV،
MessagePack، Protobuf-سطح، فرمت باینری اختصاصی با schema و نسخه‌بندی، reflection خودکار.

### B8. متن
UTF-8/16/32، Unicode کامل (normalization، segmentation، collation، case)، regex اختصاصی
(خطی-زمان و امن در برابر ReDoS)، text shaping کامل شامل فارسی/عربی (اتصال حروف، RTL، bidi)،
چیدمان متن، فرمت‌دهی، i18n/l10n، تقویم‌های شمسی و میلادی.

### B9. تشخیص و ابزار توسعه
logging ساختاریافته، tracing توزیع‌شده، پروفایلر (CPU/GPU/حافظه)، crash reporter با stack،
assertion، فریم‌ورک تست، fuzzing، property testing، golden test، بنچمارک آماری.

## C. رسانه
- تصویر: PNG, JPEG, WebP, AVIF/HEIF-سطح, GIF, BMP, TIFF, EXR/HDR, KTX2/DDS، فشرده‌سازی
  تکسچر (BCn/ASTC)، mip generation، color management
- صدا: WAV, MP3, AAC, Opus, FLAC, Ogg؛ mixer، DSP، 3D audio، resampling، پخش و ضبط
- ویدئو: دیکد/انکد H.264, H.265, AV1, VP9 (با سرعت GPU در صورت امکان)، mux/demux
- فونت: TTF/OTF/WOFF، rasterizer، SDF/MSDF، color fonts، variable fonts
- فرمت 3D: glTF, OBJ, FBX-سطح، USD-سطح

## D. پلتفرم
پنجره و ورودی (صفحه‌کلید، ماوس، لمس، قلم، گیم‌پد، haptic)، چند مانیتور، DPI، کلیپ‌بورد،
drag&drop، دیالوگ‌های بومی، اعلان، منو/تری، دسترسی‌پذیری (screen reader)،
صدای دستگاه، سنسورها، دوربین. هدف‌ها: Linux (X11+Wayland)، Windows، macOS، Android، iOS، Web(WASM).

## E. موتور (لایه‌ی بالاتر، ماژولار و اختیاری)
ECS با ذخیره‌ی ستونی و موازی، صحنه‌ی سلسله‌مراتبی، سیستم asset با pipeline و cache و hot reload،
انیمیشن (اسکلتی، blend، IK)، فیزیک (rigid body، collision، ray cast، مفصل، soft-body)،
navigation/AI، UI (retained+immediate، layout flex/grid، theming، RTL)، اسکریپت‌نویسی با ققنوس،
شبکه‌ی بازی (rollback، replication)، ذخیره/بارگذاری، mod support.

## F. هوش مصنوعی و داده
تنسور و autograd و کرنل‌های GPU (هم‌پوشان با پروژه آذر بینا؛ از طریق همین کتابخانه
مصرف شود، نه تکرار)، استنتاج کوانتیزه، پایگاه داده‌ی embedded (B-tree/LSM، تراکنش، زبان ۴-سطح)،
موتور جست‌وجو (full-text و vector)، caching.

## G. قابلیت‌هایی که معمولاً فراموش می‌شوند (حتماً بساز)
- باندل/بسته‌بندی و package manager اختصاصی با امضا و ورژن‌بندی معنایی
- cross-compilation آسان به همه‌ی هدف‌ها، ساخت افزایشی و cache توزیع‌شده
- hot reload کد، debugger-friendly، فرمت symbol، DAP/LSP اتصال
- FFI: C ABI صادرات/ورودی، bindingهای خودکار (C, زبان ۵, زبان ۶, WASM)
- ساخت قطعی (reproducible builds) و SBOM
- sandbox و سیستم مجوزهای زمان‌اجرا (capability-based)
- ماشین مجازی/WASM runtime برای افزونه‌ها
- پشتیبانی ویژه‌ی کم‌مصرف: حالت موبایل/باتری، thermal throttling
- هم‌زمانی قطعی و ضبط/بازپخش (record/replay) برای دیباگ
- قابلیت مشاهده: دیتای تله‌متری اختیاری و محلی
- سیستم پیکربندی و feature flag
- ابزار مهاجرت: نمونه‌ها و راهنمای تبدیل از ++C/زبان ۶/زبان ۷

## H. معیارهای کیفیت
- پوشش تست بالای ۹۰٪ در ماژول‌های هسته؛ fuzz برای همه‌ی parserها
- هیچ allocation در مسیر داغ (hot path) بدون ثبت
- زمان راه‌اندازی هر ماژول < مقدار هدف در benchmarks/TARGETS.md
- سازگاری با conformance testهای عمومی (مثل مجموعه‌های تست استاندارد هر فرمت/پروتکل)

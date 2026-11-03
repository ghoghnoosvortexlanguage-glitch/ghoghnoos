# فاز 11: رسانه (تصویر، صدا، ویدئو، فونت، 3D)

پیش‌نیاز: فاز 3 و 7 (و ترجیحاً 8).
منابع: مشخصات رسمی هر فرمت: PNG (ISO/W3C)، JPEG (ITU T.81)، WebP، AVIF/AV1 (AOMedia)،
GIF، TIFF، OpenEXR، KTX2، DDS، WAV، MP3، AAC، Opus (RFC 6716)، FLAC، Ogg، H.264/H.265/VP9/AV1،
MP4/ISO-BMFF، Matroska/WebM، OpenType/TrueType، glTF 2.0. توجه: بعضی کدک‌ها (H.264/H.265/AAC/MP3)
پتنتی بودند یا هستند؛ ریسک را در سند طراحی ثبت کن و AV1/VP9/Opus/FLAC را اولویت بده.

گام‌ها:
1. تصویر: دیکد/انکد با streaming و چندنخی، SIMD، color management (ICC، sRGB، Display-P3،
   HDR/PQ/HLG)، تبدیل فرمت پیکسل، mip، resize با کیفیت (Lanczos و …)، تکسچر فشرده BCn/ASTC با
   انکودر کیفیت‌بالای GPU.
2. صدا: دیکد/انکد، resampling با کیفیت، mixer، DSP (EQ، reverb، compressor)، 3D/HRTF،
   streaming، انکد Opus/FLAC.
3. ویدئو: demux/mux (MP4، MKV/WebM)، دیکد AV1/VP9 (و H.264 با ملاحظه حقوقی)، انکد AV1،
   شتاب سخت‌افزاری از طریق Vulkan Video/D3D12 Video در صورت وجود، sync صدا/تصویر.
4. فونت: parser کامل OpenType (glyf/CFF/CFF2، variable، color)، rasterizer کیفیت‌بالا،
   atlas/SDF/MSDF، اتصال به shaping فاز 3 (فارسی/عربی/اعراب‌گذاری درست)، fallback فونت.
5. 3D: glTF/GLB کامل، OBJ، FBX-سطح، USD-سطح، تبدیل به meshlet، تولید tangent/LOD، فشرده‌سازی
   (quantization/meshopt-سطح)، animation/skin/morph.
6. ابزار pipeline asset: تبدیل دسته‌ای، cache، مشخصه‌ی محتوا.

پذیرش:
- هر دیکدر: ۱۰۰٪ مجموعه‌ی conformance رسمی/عمومی آن فرمت؛ fuzz بدون crash؛ تصویر دیکدشده
  بیت‌به‌بیت برای فرمت‌های lossless.
- سرعت دیکد PNG/JPEG/AV1 در محدوده‌ی هدف؛ تصویر 4K JPEG در < هدف ms.
- فونت: متن فارسی نمونه با اتصال و اعراب صحیح (golden)؛ rasterization زیرپیکسلی؛ ۱۰۰۰ فونت واقعی
  پارس شوند بدون crash.
- ویدئو: پخش AV1 1080p روی CPU با FPS ≥ هدف؛ sync A/V با خطای < ۲۰ms.

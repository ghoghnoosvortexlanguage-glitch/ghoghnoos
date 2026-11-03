# جزئیات فاز 11: رسانه

نکته‌ی حقوقی: H.264/H.265/AAC/MP3 پتنت‌دارند یا داشتند؛ اولویت با AV1، VP9، Opus، FLAC، Vorbis. گام‌های پتنتی اختیاری و پشت feature flag.

## گام 11.1 PNG و JPEG
تحویلی: PNG (همه‌ی color typeها، interlace، APNG، chunkهای کمکی، gamma/ICC)، JPEG (baseline، progressive، arithmetic اختیاری، CMYK، EXIF orientation، SIMD IDCT)، انکودر هر دو.
آزمون: مجموعه‌ی تست استاندارد PNG (PngSuite-سطح) و JPEG؛ PNG بیت‌به‌بیت؛ JPEG در تلرانس IDCT استاندارد؛ fuzz ۲ ساعت.
سرعت: JPEG 4K دیکد < ۲۵ms؛ PNG در MB/s مقایسه با مرجع.
امنیت: حد ابعاد/حافظه (decompression bomb)، رد chunk مخدوش.

## گام 11.2 فرمت‌های دیگر تصویر
تحویلی: WebP (lossy+lossless)، GIF، BMP، TIFF (زیرمجموعه‌ی رایج)، OpenEXR، Radiance HDR، QOI، ICO.
آزمون و امنیت مثل 11.1.

## گام 11.3 مدیریت رنگ و resize
تحویلی: ICC v2/v4، sRGB/P3/Rec.2020، HDR (PQ/HLG)، تبدیل خطی/gamma، resize با Lanczos/Mitchell/box با prefilter صحیح (بدون aliasing)، premultiplied alpha، dithering.
آزمون: تبدیل رفت‌وبرگشت در تلرانس، تصاویر مرجع (zone plate)؛ سرعت SIMD.

## گام 11.4 فشرده‌سازی تکسچر و کانتینرها
تحویلی: انکودر/دیکودر BC1–BC7 و ASTC با کیفیت بالا (کدگذار خودمان، حالت سریع/کیفی)، KTX2 (با Basis-مفهومی supercompression اختیاری)، DDS، تولید mipmap.
آزمون: PSNR/SSIM در برابر مرجع؛ دیکد بیت‌به‌بیت طبق مشخصات؛ سرعت GPU encoder.

## گام 11.5 دیکد صدا
تحویلی: WAV، FLAC (RFC 9639)، Ogg + Vorbis + Opus (RFC 6716)، (اختیاری پشت flag: MP3/AAC)، seek دقیق، streaming.
آزمون: FLAC بیت‌به‌بیت؛ Opus با بردارهای تست رسمی (compliance در تلرانس)؛ fuzz.
سرعت: بار CPU برای پخش real-time چندین جریان.

## گام 11.6 انکد، DSP، mixer، 3D
تحویلی: انکد FLAC/Opus، resampler با کیفیت، EQ/compressor/limiter/reverb، mixer با bus، 3D audio (HRTF/ambisonic ساده)، ضبط.
آزمون: تحلیل طیفی (THD+N، aliasing)، تأخیر.

## گام 11.7 کانتینرهای ویدئو/صدا
تحویلی: ISO-BMFF (MP4/MOV)، Matroska/WebM (RFC 9559)، Ogg؛ demux و mux، seek، فرگمنتد (fMP4/DASH/HLS-مفهومی).
آزمون: فایل‌های مرجع؛ fuzz؛ امنیت: حد اندازه‌ی box/element، رد حلقه‌ی ارجاع.

## گام 11.8 دیکدر AV1 و VP9
تحویلی: دیکد کامل طبق مشخصات AOMedia (AV1) و VP9: entropy decoding، inverse transforms، prediction، loop filter، CDEF، loop restoration، film grain؛ چندنخی/SIMD؛ مسیر GPU اختیاری (Vulkan Video/D3D12 Video).
آزمون: بردارهای تست رسمی conformance (Argon-سطح/مجموعه‌ی استاندارد) ۱۰۰٪؛ تصویر بیت‌به‌بیت.
سرعت: AV1 1080p روی CPU ≥ هدف fps؛ ثبت.

## گام 11.9 انکودر AV1
تحویلی: انکودر با rate control (CRF/CBR)، انتخاب mode با جست‌وجو، SIMD، چندنخی، preset سرعت/کیفیت.
آزمون: خروجی با دیکدر رسمی/ما معتبر؛ PSNR/SSIM/VMAF-مفهومی در برابر مرجع.

## گام 11.10 H.264/H.265 (اختیاری، پشت flag حقوقی)
تحویلی: دیکدر H.264 (baseline/main/high) و در صورت زمان H.265؛ مسیر سخت‌افزاری سیستم.
آزمون: بردارهای conformance؛ سند ریسک پتنت و تصمیم در DECISIONS.

## گام 11.11 فونت: پارس و rasterizer
تحویلی: TrueType/OpenType (glyf, CFF, CFF2, gvar/HVAR، COLR/CPAL، SVG-in-OT، sbix)، WOFF/WOFF2، hinting خودکار/بدون، rasterizer ضدنام‌گذاری کیفیت بالا، SDF/MSDF، atlas، اتصال به shaping فاز 3.
آزمون: ۱۰۰۰ فونت واقعی بدون crash؛ مقایسه‌ی rasterization با مرجع (تلرانس)؛ متن فارسی golden.
امنیت: حد ایندکس/اندازه‌ی جدول، fuzz بخصوص روی فونت (سطح حمله‌ی شناخته‌شده).

## گام 11.12 فرمت‌های 3D
تحویلی: glTF 2.0/GLB کامل (اکستنشن‌های رایج)، OBJ، PLY، STL، (اختیاری) FBX/USD-زیرمجموعه؛ فشرده‌سازی mesh (quantization)، tangent/LOD/meshlet.
آزمون: نمونه‌های رسمی Khronos؛ fuzz؛ امنیت: حد اندازه‌ی accessor و بررسی bounds.

## گام 11.13 pipeline assetها
تحویلی: تبدیل دسته‌ای، cache محتوا-محور، متادیتا، تولید خودکار mip/BC/LOD، گزارش.

## گام 11.14 پذیرش فاز 11
- conformance همه‌ی فرمت‌ها؛ fuzz ≥ ۲ ساعت هر دیکدر؛ گزارش سرعت؛ benchmarks/results/media.md.

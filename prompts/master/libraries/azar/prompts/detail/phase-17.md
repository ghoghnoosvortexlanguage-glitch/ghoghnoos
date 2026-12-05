# جزئیات فاز 17: فرمت‌ها، پروتکل‌ها، ابزار و محاسبه‌ی ناهمگن

## گام 17.1 PDF
تحویلی: خواندن (xref، stream، رمزنگاری استاندارد، فونت‌های embedded)، رندر صفحه (با rasterizer فاز 16.6)، ساخت و ویرایش، فرم‌ها، امضا، استخراج متن با ترتیب خواندن RTL.
آزمون: مجموعه‌ی PDFهای تست متنوع؛ fuzz؛ امنیت: ورودی مخدوش، اسکریپت غیرفعال، حد منابع.

## گام 17.2 فشرده‌سازی تکمیلی
تحویلی: xz/lzma/lzma2، bzip2، brotli کامل، 7z (خواندن/نوشتن)، zstd کامل (فاز 3)، rar (فقط خواندن اگر مجوز اجازه دهد، در غیر این صورت استثنا مستند).
آزمون و امنیت: مثل 3.6 (bomb، slip).

## گام 17.3 MIDI و سینتی‌سایزر
تحویلی: MIDI (SMF 0/1/2، real-time)، سینتی‌سایزر (wavetable/sampler با فرمت soundfont اختصاصی + خواندن SF2)، sequencer، موسیقی تطبیقی (اتصال به 12.7).
آزمون: بازتولید فایل‌های استاندارد؛ طیف.

## گام 17.4 SSH و SFTP
تحویلی: SSH2 client و server (کلید ed25519/ecdsa/rsa، AEAD، چندکاناله، port forwarding، agent)، SFTP، scp؛ بر پایه‌ی crypto فاز 3.
امنیت: تأیید host key، حمله‌ی downgrade، حد منابع؛ مجموعه‌ی interoperability با کلاینت/سرور مرجع.

## گام 17.5 ایمیل و MIME
تحویلی: SMTP (STARTTLS، SMTPUTF8، AUTH)، IMAP4rev2، POP3، MIME و RFC 5322 کامل، DKIM/SPF/DMARC تأیید و امضا، پوشه‌بندی.
آزمون: مجموعه‌ی پیام‌های ویژه؛ امنیت: header injection، MIME bomb.

## گام 17.6 پروتکل‌های IoT/پیام‌رسانی
تحویلی: MQTT 3.1.1/5، CoAP (+DTLS-مفهومی)، AMQP 1.0 سبک، NATS-مانند ساده، gRPC کامل (روی HTTP/2 و 3 فاز 10)، زبان ۱ server/client، WebTransport.
آزمون: interoperability.

## گام 17.7 URL، IDN و وب
تحویلی: URL/URI/IRI طبق مشخصات WHATWG/RFC 3986، IDN/Punycode، public suffix، cookie jar، CORS/CSP کمک‌کننده، parser HTML5 کامل (tokenizer+tree builder مطابق مشخصات)، زبان ۲ parser، DOM ساده، موتور اجرای سبک پشت UI.
آزمون: تست‌های رسمی html5lib-سطح (فقط به‌عنوان داده‌ی تست)؛ fuzz؛ امنیت: sanitizer.

## گام 17.8 CLI/TUI
تحویلی: parser آرگومان، ANSI/terminfo، readline با RTL و bidi، رنگ/استایل، progress، جدول، TUI widgets، ورودی ماوس ترمینال.
آزمون: روی ترمینال‌های رایج.

## گام 17.9 تبادل مدل
تحویلی: خواندن/نوشتن زیرمجموعه‌ی ONNX (protobuf خودمان) و فرمت‌های وزن رایج (به‌صورت فقط‌خواندنی)، اعتبارسنجی و تبدیل عملگرها؛ هیچ وزن شخص ثالثی همراه پروژه نمی‌شود.
آزمون: تبدیل رفت‌وبرگشت مدل‌های نمونه‌ی خودمان؛ fuzz parser. امنیت: بدون اجرای کد از مدل، حد اندازه.

## گام 17.10 آموزش توزیع‌شده
تحویلی: collectiveها (all-reduce، all-gather، reduce-scatter، broadcast) روی TCP/RDMA-مفهومی/NVLink-مفهومی، data/tensor/pipeline parallel، fault tolerance با checkpoint، elastic ساده.
آزمون: نتیجه‌ی توزیع‌شده = تک‌ماشین (در تلرانس)؛ مقیاس‌پذیری ثبت. (نیازمند چند ماشین؛ طبق _HARDWARE)

## گام 17.11 بک‌اند CUDA
تحویلی: بارگذاری پویا‌ی driver API (cuda)، تولید PTX از IR، مدیریت حافظه/stream/event، انتخاب خودکار با Vulkan، کرنل‌های سطح بالا (GEMM tensor-core).
آزمون: برابری نتایج با Vulkan؛ سرعت در برابر مرجع روی همان کارت. (نیازمند NVIDIA؛ طبق _HARDWARE)

## گام 17.12 بک‌اند ROCm/HIP
تحویلی: بارگذاری پویا‌ی HIP runtime، تولید کد از IR (مسیر SPIR-V/ISA در صورت امکان و مستندات)، تطبیق با rocBLAS-مانند کرنل‌های خودمان.
(نیازمند AMD؛ طبق _HARDWARE)

## گام 17.13 JIT کامل
تحویلی: JIT برای CPU (x86-64 و aarch64) از IR کرنل‌ها و گراف‌ها، caching، W^X، امن‌سازی (بدون RWX ثابت)، پروفایل-محور، fallback به مفسر.
آزمون: برابری با مفسر روی fuzz تفاضلی؛ speedup ثبت. امنیت: جلوگیری از زبان ۳ injection، تست CFI-مفهومی.

## گام 17.14 تنسور sparse و complex
تحویلی: dtypeهای complex64/128، sparse (COO/CSR/CSC/BSR)، SpMM/SpMV، عملگرهای autograd برای آن‌ها.
آزمون: تفاضلی با dense؛ gradcheck.

## گام 17.15 پذیرش فاز 17
- همه‌ی گام‌ها [VERIFIED] (PARTIAL مجاز با دلیل سخت‌افزاری)؛ گزارش benchmarks/results/formats-protocols.md.

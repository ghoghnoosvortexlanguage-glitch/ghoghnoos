# T12 — داده، فشرده‌سازی، رسانه، پایگاه داده (M8)

همه از روی مشخصات رسمی؛ هر تجزیه‌گر ورودی نامطمئن را تحمل کند (fuzz در T17)؛ سقف حافظه و عمق قابل تنظیم.

| G | کار | منبع/نکته |
|---|---|---|
| G1201 | DEFLATE رمزگذاری (Huffman پویا، سطح‌ها)، gzip، zlib؛ zstd، brotli | RFC 1951/1952/1950، RFC 8878، RFC 7932. inflate موجود را با encoder جفت کن؛ zip نوشتن با فشرده‌سازی واقعی |
| G1202 | JSON در `qq.std.json` با `@derive`؛ جریانی؛ JSON5 | RFC 8259؛ از `ide/json.qq` شروع کن و محیط را به کتابخانه مهاجرت بده |
| G1203 | CSV، INI، XML، YAML 1.2 (امن) | RFC 4180، XML 1.0 (بدون entity بیرونی، سقف گسترش)، YAML بدون نوع‌های اجرایی |
| G1204 | Protobuf، MessagePack، CBOR، Avro | مشخصات رسمی؛ protobuf با تولید نوع از `.proto` در comptime |
| G1205 | TOML 1.0 | برای `par.toml` (پیش‌نیاز آشیان) — زودتر از بقیه |
| G1206 | JPEG، WebP، GIF، BMP، QOI؛ PNG رمزگذاری فشرده | ITU T.81، مشخصات WebP/VP8L؛ آزمون پیکسل‌به‌پیکسل با تصاویر مرجع ساخته‌شده |
| G1207 | WOFF2، فونت متغیر، GPOS/mark/kern کامل | OpenType؛ بهبود موتور متن موجود |
| G1208 | پایگاه داده‌ی تعبیه‌شده `qq.db` | B+tree روی صفحه، WAL، تراکنش ACID، قفل فایل، SQL زیرمجموعه (CREATE/INSERT/SELECT/JOIN/INDEX)، آزمون crash با کشتن پروسه در لحظه‌ی تصادفی و بررسی سازگاری |
| G1209 | پرس‌وجوی نوع‌دار | با T18 (comptime) |
| G1210 | PostgreSQL، MySQL، Redis کلاینت | فقط پروتکل سیمی؛ TLS از T10 |
| G1211 | safetensors، GGUF، ONNX (خواندن) | بدون pickle (R-042)؛ سرآیند با سقف اندازه |

## معیار پایان
هر قالب: آزمون رفت‌وبرگشت، آزمون فایل‌های مرجع، fuzz؛ سرعت فشرده‌سازی و JSON در BENCHMARKS؛ `qq.db` آزمون crash سبز.

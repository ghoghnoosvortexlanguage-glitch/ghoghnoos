# فاز 3: متن، سریال‌سازی، فشرده‌سازی، رمزنگاری

پیش‌نیاز: فاز 1 و 2.
منابع: استانداردهای رسمی: Unicode (UAX#9 bidi، UAX#15، UAX#29، UAX#14)، RFC 8259 (زبان ۱)،
RFC 1951/1952 (deflate/gzip)، RFC 8878 (zstd)، FIPS 180-4 (SHA-2)، FIPS 202 (SHA-3)،
RFC 8439 (ChaCha20-Poly1305)، NIST SP 800-38D (GCM)، RFC 7748، RFC 8032 (Ed25519)،
RFC 9106 (Argon2)، مشخصات BLAKE3، مشخصات OpenType برای shaping.
هرگز کد پیاده‌سازی‌های موجود را مرجع قرار نده.

بخش A: متن (src/text)
- UTF-8/16/32 با اعتبارسنجی سخت‌گیر و سریع (SIMD)، Unicode data خودکار تولیدشده از فایل‌های
  رسمی UCD با ابزار ما، normalization (NFC/NFD/NFKC/NFKD)، segmentation (گرافم، کلمه، جمله)،
  case mapping، collation، bidi کامل (UAX#9)، شکستن خط.
- regex: موتور اختصاصی با تضمین زمان خطی (NFA/DFA لازم‌الاجرا، بدون backtracking فاجعه‌بار)،
  پشتیبانی Unicode، گروه‌های نام‌دار، lookahead محدود با تضمین، کامپایل به DFA lazy.
- فرمت‌دهی و i18n: جایگزینی متغیر، جمع، جنسیت، ارقام فارسی/عربی/لاتین، تقویم شمسی.
- text shaping (پایه‌ی فاز 11): GSUB/GPOS اولیه برای فارسی/عربی (اتصال، لیگچر، mark positioning)،
  RTL، ترکیب متن چندجهته. این‌جا فقط موتور shaping روی داده‌ی فونت؛ خواندن فونت در فاز 11.

بخش B: سریال‌سازی (src/serialize)
- زبان ۱ (parser با SIMD، streaming، خطای موقعیت‌دار)، TOML، زبان ۲-زیرمجموعه‌ی امن، زبان ۳، CSV،
  MessagePack، CBOR، فرمت باینری اختصاصی با schema، نسخه‌بندی و سازگاری عقب‌رو، zero-copy.
- reflection خودکار: derive سریال‌سازی از تعریف نوع در ققنوس.

بخش C: فشرده‌سازی (src/compress)
- deflate/gzip/zlib، zstd-سطح (دیکشنری، سطح‌ها)، lz4-سطح، brotli-سطح (اگر زمان شد)، zip/tar
  با جلوگیری از zip-slip و zip-bomb؛ streaming API.

بخش D: رمزنگاری (src/crypto)
- SHA-1 (فقط سازگاری)، SHA-2، SHA-3/SHAKE، BLAKE2/BLAKE3، HMAC، HKDF، PBKDF2، Argon2id، scrypt.
- AES (با دستورالعمل AES-NI/ARM-CE و fallback ثابت-زمان)، AES-GCM، ChaCha20-Poly1305، XChaCha.
- X25519، Ed25519، ECDSA/ECDH روی P-256/P-384، RSA-PSS/OAEP با padding امن، زبان ۴-KEM اگر زمان شد.
- CSPRNG از OS، مقایسه‌ی ثابت-زمان، پاک‌سازی امن حافظه‌ی کلید، X.509 parser، ASN.1/DER.
- قانون: هیچ شاخه یا دسترسی حافظه وابسته به داده‌ی محرمانه؛ تست ثابت-زمانی آماری.

پذیرش:
- تمام بردارهای تست رسمی (NIST CAVP، Wycheproof-سطح، RFC) پاس؛ ۱۰۰٪.
- Unicode: مجموعه‌ی تست رسمی normalization/segmentation/bidi ۱۰۰٪ پاس.
- regex: ورودی بدخواه کلاسیک (aaaa…!) در زمان خطی؛ اندازه‌گیری گزارش شود.
- زبان ۱: توان عملیاتی ≥ مقدار هدف GB/s؛ fuzz ۲ ساعت بدون crash؛ مجموعه‌ی تست JSONTestSuite-سطح.
- فشرده‌سازی: رفت‌وبرگشت ۱۰۰٪ بدون خطا؛ نسبت و سرعت در برابر استاندارد مرجع اندازه‌گیری شود.
- shaping فارسی: ۲۰۰ جمله‌ی golden با اتصال صحیح حروف و اعراب.

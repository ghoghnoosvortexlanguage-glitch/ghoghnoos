# T10 — شبکه‌ی کامل: HTTPS، DNS، IPv6، UDP (M1)

## وضعیت
TCP IPv4، HTTP/1.1 کلاینت (همگام و غیرمسدود)، TLS 1.3 کلاینت با ChaCha20-Poly1305 و X25519 (RFC 8448 + Cloudflare زنده)،
**بدون بررسی گواهی** (پس https خاموش است). کار کامیت‌نشده: `x509.qq`، `vectors_x509.qq`، `vectors_ecdsa.qq`، `data/`.

## قاعده‌ی رمزنگاری (CLAUDE.md ۴)
فقط از روی متن استاندارد؛ بردار رسمی؛ constant-time برای هر داده‌ی محرمانه (تأیید امضا عمومی است ولی مقایسه‌ها همچنان ثابت‌زمان).
بردارها را **از فایل رسمی** بخوان یا کپی دقیق کن، نه از حافظه (درس D-075: یک رقم جاافتاده).

## کارها (به ترتیب)
1. **G101** DER/ASN.1 کامل و سخت‌گیر (طول تعریف‌شده، بدون BER)، X.509 v3: نسخه، سریال، الگوریتم، نام‌ها، زمان (UTCTime/GeneralizedTime)،
   کلید عمومی، پسوندها (SAN، basicConstraints، keyUsage، extKeyUsage، nameConstraints، critical ناشناخته = رد). fuzz تجزیه‌گر.
2. **G104** SHA-384/512 (FIPS 180-4) با بردارها.
3. **G102** ECDSA P-256/P-384: حساب میدان constant-time، نقطه با مختصات تصویری، تأیید (SEC 1 v2، FIPS 186-5)؛ بردارهای NIST CAVP.
4. **G103** RSA: BigInt (G804 یا نسخه‌ی کوچک در `qq.crypto`)، PKCS#1 v1.5 و PSS تأیید، حداقل ۲۰۴۸ بیت.
5. **G105** Ed25519 (RFC 8032) تأیید و امضا.
6. **G106** زنجیره: خواندن CA های سیستم (`/etc/ssl/certs/ca-certificates.crt` یا پوشه)، ساخت مسیر، بررسی امضا/زمان/محدودیت‌ها/نام میزبان (RFC 6125،
   بدون wildcard چندسطحی). بعداً در Windows/macOS: مخزن گواهی سیستم (T09/T14).
7. **G107** TLS 1.3 کامل‌تر: CertificateVerify، رمزهای TLS_AES_128_GCM_SHA256 و AES_256_GCM (G1101)، گروه secp256r1، HRR، تکه‌تکه، alert، KeyUpdate،
   بستن تمیز. TLS 1.2 **پیاده نشود** مگر صاحب پروژه بخواهد (ثبت).
8. **G108** DNS stub resolver (UDP، سپس TCP برای پاسخ بزرگ)، `/etc/resolv.conf` و `/etc/hosts`، کش با TTL؛ نیازمند UDP (`udp_*` در qq.net).
9. **G109** IPv6 و الگوریتم انتخاب نشانی ساده (Happy Eyeballs سبک، از روی RFC 8305).
10. **G110** `http_request` با `https://`، redirect محدود، gzip (پس از G1201)، سقف بدنه، مهلت کلی؛ محیط ققنوس پیش‌فرض را به `https://www.karafzardigital.com` ببرد
    (کلید همچنان فقط در settings).
11. **G111** آزمون منفی: با `openssl s_server` و گواهی‌های آزمون ساخته‌شده با openssl (فقط تست): منقضی، نام غلط، CA ناشناس، امضای خراب،
    زنجیره‌ی ناقص، کلید ضعیف — همه با پیام فارسی رد شوند.
12. **G112** انتقال به کتابخانه: `qq.crypto.*` و `qq.net.{tcp,udp,dns,tls,http}`.

## طرح فنی PCLMULQDQ برای GHASH (D-103؛ قدم بعدی دقیق T10 بعد از AES-NI)
هدف: گلوگاه AES-GCM (۲ms در هر ۱۶KB) با ضرب بدون حمل و زمان‌ثابت در سخت‌افزار. این طرح از روی مقاله‌ی اینتل
«Carry-Less Multiplication and Its Usage for Computing the GCM Mode» (Gueron، Kounavis) نوشته شده و **هنوز آزموده نشده**؛
ملاک درستی فقط بردارهای رسمی است (آزمون GCM در NIST SP 800-38D، Wycheproof)، نه این متن.

**کدگذاری دستورها در `language/compiler/asm.qq`** (همه با پیشوند `66`، REX با `rex(false, x1, 0, x2)` مثل `aesenc`):
- `pclmulqdq xmm1, xmm2, imm8`: `66 0F 3A 44 /r ib` (imm بیت ۰: نیمه‌ی بالای/پایین منبع ۱، بیت ۴: مقصد)
- `pshufb xmm1, xmm2`: `66 0F 38 00 /r` (معکوس‌کردن بایت‌ها با ماسک `0F 0E 0D … 00`)
- `psrld xmm, imm8`: `66 0F 72 /2 ib`، `pslld xmm, imm8`: `66 0F 72 /6 ib`، `psrldq xmm, imm8`: `66 0F 73 /3 ib`، `pslldq xmm, imm8`: `66 0F 73 /7 ib`، `por`: `66 0F EB /r`
آزمون انکودر: بایت‌ها را با `objdump -d` مقایسه کن (فقط برای تست)، و به `language/tests/selfhost/asm_script.txt` اضافه کن.

**گام‌های تابع `ghash_mul(a, b)`** (هر دو ورودی پیش از آن با pshufb معکوس می‌شوند، خروجی بعد از آن دوباره):
1. `t3 = clmul(a,b,0x00)`، `t4 = clmul(a,b,0x10)`، `t5 = clmul(a,b,0x01)`، `t6 = clmul(a,b,0x11)`؛ `t4 ^= t5`؛ `t5 = t4 << 64` (pslldq 8)؛
   `t4 = t4 >> 64` (psrldq 8)؛ `t3 ^= t5`؛ `t6 ^= t4` (ضرب ۲۵۶بیتی در `t6:t3`).
2. شیفت به چپ ۱ بیت برای جبران بازتاب بیتی: `t7 = t3 >> 31` (psrld)، `t8 = t6 >> 31`، `t3 <<= 1` (pslld)، `t6 <<= 1`،
   `t9 = t7 >> 96` (psrldq 12)، `t8 <<= 32` (pslldq 4)، `t7 <<= 32`، `t3 |= t7`، `t6 |= t8`، `t6 |= t9`.
3. کاهش با چندجمله‌ای x^128+x^7+x^2+x+1: `t7 = t3 << 31`، `t8 = t3 << 30`، `t9 = t3 << 25`، `t7 ^= t8 ^ t9`،
   `t8 = t7 >> 32` (psrldq 4)، `t7 <<= 96` (pslldq 12)، `t3 ^= t7`، `t2 = (t3 >> 1) ^ (t3 >> 2) ^ (t3 >> 7) ^ t8`، `t3 ^= t2`، `t6 ^= t3` ← نتیجه `t6`.

**کجا وصل می‌شود:** ذاتی تازه در `language/compiler/gen_calls.qq` مثل `aes_ctr_hw` (همان سبک: رشته‌های بایتی؛ پیشنهاد امضا:
`ghash_hw (Str, Str, Str) -> Str` = H، حالت قبلی Y، داده به مضرب ۱۶ بایت)، و در جدول `language/compiler/builtins.qq` (و `builtin_calls.qq` از راه
`language/tools/gen_selfhost_builtins.qq`، دستی ویرایش نشود)؛ جایگزین نرم‌افزاری زمان‌ثابت در `qq.crypto` باقی می‌ماند، و مسیر سخت‌افزاری فقط با
`aes_hw()` (با cpuid شامل بیت PCLMULQDQ: leaf 1، ecx بیت ۱) فعال می‌شود. این تغییرها سه‌مرحله‌ای بوت‌استرپ است
(مثل aes_ctr_hw، D-097).
**آزمون:** همه‌ی بردارهای `scripts/crypto-test.sh` در هر دو مسیر («software path = AES-NI path») و به‌علاوه ۱۰۰۰ ورودی تصادفی
با طول‌های مختلف (صفر تا ۱۶هزار بایت، داده‌ی ناهم‌تراز) که خروجی مسیر نرم‌افزاری و سخت‌افزاری باید یکسان باشد؛ بنچمارک قبل و بعد
(هدف: کمتر از ۰٫۲ms در هر ۱۶KB).

## معیار پایان
`scripts/tls-test.sh` شامل آزمون‌های منفی سبز؛ `bin/qoqnoos run` نمونه‌ای که `https://www.karafzardigital.com/api/health` را با بررسی کامل گواهی می‌گیرد → 200؛
CAPABILITY_MATRIX ردیف ۶۶ و ۶۷ ✓.

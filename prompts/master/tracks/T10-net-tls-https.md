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

## معیار پایان
`scripts/tls-test.sh` شامل آزمون‌های منفی سبز؛ `bin/qoqnoos run` نمونه‌ای که `https://www.karafzardigital.com/api/health` را با بررسی کامل گواهی می‌گیرد → 200؛
CAPABILITY_MATRIX ردیف ۶۶ و ۶۷ ✓.

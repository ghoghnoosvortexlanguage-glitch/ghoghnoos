# T10 — شبکه‌ی کامل: HTTPS، DNS، IPv6، UDP (M1)

## وضعیت
TCP/UDP IPv4 و IPv6، DNS با A/AAAA، HTTP/1.1 کلاینت (همگام و غیرمسدود، redirect، سقف بدنه)، TLS 1.3 کلاینت با ChaCha20-Poly1305، AES-128-GCM و AES-256-GCM
(AES-NI و PCLMULQDQ)، X25519، زنجیره‌ی CA و CertificateVerify (ECDSA P-256/P-384، RSA PKCS#1 و PSS). **X.509 هنوز کامل RFC 5280 نیست**: DNS nameConstraints پیاده شده، اما GeneralNameهای غیر-DNS و maximum/minimum غیرصفر fail-closed رد می‌شوند؛ قواعد کامل Name/extension و fuzz هدایت‌شده هنوز نمانده‌اند. https زنده
(`qq.web`، محیط ققنوس). P-256/HRR، KeyUpdate، و مدیریت `close_notify`/alertهای fatal پیاده‌سازی و آزموده شده‌اند؛ G107 با ۲۵ بردار NIST CAVS 14.1،
۳۳۰ مورد معتبر و ۱۶ نقطه‌ی حمله‌ی منحنی نامعتبر Wycheproof، و آزمون زنده‌ی fatal alert تکمیل شد. این بردارها آزمون درستی‌اند، نه گواهی اعتبارسنجی رسمی NIST.

## قاعده‌ی رمزنگاری (CLAUDE.md ۴)
فقط از روی متن استاندارد؛ بردار رسمی؛ constant-time برای هر داده‌ی محرمانه (تأیید امضا عمومی است ولی مقایسه‌ها همچنان ثابت‌زمان).
بردارها را **از فایل رسمی** بخوان یا کپی دقیق کن، نه از حافظه (درس D-075: یک رقم جاافتاده).

## کارها (به ترتیب)
1. **G101** DER/ASN.1 کامل و سخت‌گیر (طول تعریف‌شده، بدون BER)، X.509 v3: نسخه، سریال، الگوریتم، نام‌ها، زمان (UTCTime/GeneralizedTime)،
   کلید عمومی، پسوندها (SAN، basicConstraints، keyUsage، extKeyUsage، nameConstraints، critical ناشناخته = رد). fuzz تجزیه‌گر.
   پیشرفت 2026-11-14: طول‌های DER کانونی و درخت کامل، INTEGER/BOOLEAN/BIT STRING/OID، ترتیب کانونی SET، نسخه و فیلدهای اختیاری TBSCertificate، قواعد critical/default برای keyUsage و basicConstraints، ساختار RDN/AttributeTypeAndValue، الزام SAN بحرانی برای subject خالی، ساختار گواهی، الگوریتم امضا، تاریخ، RSA ≥2048، SAN و critical ناشناخته آزموده‌اند؛ نحو dNSName در SAN با wildcard تک‌برچسبی نیز سنجیده می‌شود. EKU برای leaf و issuer و pathLen برای ریشه/CA میانی اعمال می‌شود. DNS nameConstraints با permitted/excluded، تقدم exclusion، چند CA در مسیر، root/intermediate، suffix boundary و wildcard آزموده و اعمال می‌شود؛ minimum پیش‌فرض صفر باید در DER حذف شده باشد، و GeneralNameهای غیر-DNS و maximum پشتیبانی نشده و fail-closed رد می‌شوند. harness قطعیِ mutation، ۸۸۲۷ ورودی prefix، تک‌بایتی، چندبایتی و تصادفی را در CI بدون crash گذراند؛ fuzz هدایت‌شده و بررسی کامل قواعد Name/extension هنوز باقی‌اند.
2. **G104** SHA-384/512 (FIPS 180-4) با بردارها.
3. **G102** ECDSA P-256/P-384: حساب میدان constant-time، نقطه با مختصات تصویری، تأیید (SEC 1 v2، FIPS 186-5)؛ بردارهای NIST CAVP.
4. **G103** RSA: BigInt (G804 یا نسخه‌ی کوچک در `qq.crypto`)، PKCS#1 v1.5 و PSS تأیید، حداقل ۲۰۴۸ بیت.
5. **G105** Ed25519 (RFC 8032) تأیید و امضا.
6. **G106** زنجیره: خواندن CA های سیستم (`/etc/ssl/certs/ca-certificates.crt` یا پوشه)، ساخت مسیر، بررسی امضا/زمان/محدودیت‌ها/نام میزبان (RFC 6125،
   بدون wildcard چندسطحی). بعداً در Windows/macOS: مخزن گواهی سیستم (T09/T14).
7. **G107** TLS 1.3 کامل‌تر: CertificateVerify، رمزهای TLS_AES_128_GCM_SHA256 و AES_256_GCM (G1101)، گروه secp256r1، HRR، تکه‌تکه، alert، KeyUpdate،
   بستن تمیز. TLS 1.2 **پیاده نشود** مگر صاحب پروژه بخواهد (ثبت).
8. **G108** DNS stub resolver (UDP، سپس TCP برای پاسخ بزرگ)، `/etc/resolv.conf` و `/etc/hosts`، کش با TTL؛ نیازمند UDP (`udp_*` در qq.net). **تکمیل 2026-11-14**؛ آزمون‌های `dns-test.sh` و `ipv6-test.sh`.
9. **G109** IPv6 و الگوریتم انتخاب نشانی ساده (Happy Eyeballs سبک، از روی RFC 8305). **تکمیل 2026-11-14**؛ انتخاب IPv6-first با مهلت اتصال ۲۵۰ms و fallback ترتیبی، نه race هم‌زمان کامل.
10. **G110** `http_request` با `https://`، redirect محدود، gzip (پس از G1201)، سقف بدنه، مهلت کلی؛ محیط ققنوس پیش‌فرض را به `https://www.ghoghnoosvortex.com` ببرد
    (کلید همچنان فقط در settings).
11. **G111** آزمون منفی: با `openssl s_server` و گواهی‌های آزمون ساخته‌شده با openssl (فقط تست): منقضی، نام غلط، CA ناشناس، امضای خراب،
    زنجیره‌ی ناقص، کلید ضعیف — همه با پیام فارسی رد شوند.
12. **G112** انتقال به کتابخانه: `qq.crypto.*` و `qq.net.{tcp,udp,dns,tls,http}`.

## طرح فنی PCLMULQDQ برای GHASH (D-103؛ قدم بعدی دقیق T10 بعد از AES-NI)
هدف: گلوگاه AES-GCM (۲ms در هر ۱۶KB) با ضرب بدون حمل و زمان‌ثابت در سخت‌افزار. این طرح از روی مقاله‌ی اینتل
«Carry-زبان ۱ Multiplication and Its Usage for Computing the GCM Mode» (Gueron، Kounavis) نوشته شده و **هنوز آزموده نشده**؛
ملاک درستی فقط بردارهای رسمی است (آزمون GCM در NIST SP 800-38D، Wycheproof)، نه این متن.

**کدگذاری دستورها در `language/compiler/asm.gh`** (همه با پیشوند `66`، REX با `rex(false, x1, 0, x2)` مثل `aesenc`):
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

**کجا وصل می‌شود:** ذاتی تازه در `language/compiler/gen_calls.gh` مثل `aes_ctr_hw` (همان سبک: رشته‌های بایتی؛ پیشنهاد امضا:
`ghash_hw (Str, Str, Str) -> Str` = H، حالت قبلی Y، داده به مضرب ۱۶ بایت)، و در جدول `language/compiler/builtins.gh` (و `builtin_calls.gh` از راه
`language/tools/gen_selfhost_builtins.gh`، دستی ویرایش نشود)؛ جایگزین نرم‌افزاری زمان‌ثابت در `qq.crypto` باقی می‌ماند، و مسیر سخت‌افزاری فقط با
`aes_hw()` (با cpuid شامل بیت PCLMULQDQ: leaf 1، ecx بیت ۱) فعال می‌شود. این تغییرها سه‌مرحله‌ای بوت‌استرپ است
(مثل aes_ctr_hw، D-097).
**آزمون:** همه‌ی بردارهای `scripts/crypto-test.sh` در هر دو مسیر («software path = AES-NI path») و به‌علاوه ۱۰۰۰ ورودی تصادفی
با طول‌های مختلف (صفر تا ۱۶هزار بایت، داده‌ی ناهم‌تراز) که خروجی مسیر نرم‌افزاری و سخت‌افزاری باید یکسان باشد؛ بنچمارک قبل و بعد
(هدف: کمتر از ۰٫۲ms در هر ۱۶KB).

## طرح فنی P-256 (key_share) و HelloRetryRequest (یادداشت طراحی 2026-11-11؛ پیاده‌سازی D-105 انجام شده)
**وضعیت آزمون:** RFC 5903 §8.1 در `language/tests/crypto/vectors_p256.gh`؛ تمام ۳۳۰ مورد `valid` از Wycheproof در
`language/tests/crypto/vectors_p256_wycheproof.gh`؛ ۱۶ مورد InvalidCurveAttack با نقطه‌ی P-256 خام در
`language/tests/crypto/vectors_p256_wycheproof_invalid.gh`؛ و ۲۵ رکورد P-256 از NIST CAVS 14.1 در
`language/tests/crypto/vectors_p256_cavp.gh` اجرا می‌شوند. NIST CAVS بردار منبع است و این اجرا به معنی گواهی رسمی NIST نیست.
پیش‌نویس طراحی حذف شد (کد زنده و آزموده در `language/lib/qq/p256.gh` و `language/tests/crypto/vectors_p256.gh` است).

**چرا کد حساب میدان موجود کافی نیست:** `qq.crypto` (بخش «big numbers») خودش می‌گوید فقط برای داده‌ی عمومی است؛ `mont_mul` و `mod_add`
و `mod_sub` و `bn_cmp` روی مقدارها شاخه می‌زنند و `pt_add` / `pt_double` حالت‌های خاص (نقطه‌ی بی‌نهایت، دو نقطه‌ی برابر) را با `if` می‌گیرند.
در ECDH مقیاس خصوصی است، پس باید حساب ثابت‌زمان جدا نوشت (قاعده‌ی CLAUDE.md ۴).

**گام‌ها:**
1. میدان: جمع، تفریق و ضرب مونتگومری با ۱۶ لیمب ۱۶بیتی مثل کد فعلی ولی بدون شاخه (کم‌کردن نهایی با انتخاب حسابی `a + (b-a)*bit`).
2. نقطه: فرمول‌های جمع و دو برابر کردن خودمان، استخراج‌شده از قانون وتر و مماس منحنی (مختصات ژاکوبی، a = -3؛ استخراج کامل در کامنت‌های `p256.gh`،
   بدون وابستگی به مقاله یا کتابخانه‌ی دیگر). حالت‌های خاص (بی‌نهایت، دو نقطه‌ی برابر، نقطه و قرینه‌اش) با شاخه نیست: هر دو نتیجه همیشه حساب می‌شود
   و با انتخاب حسابی برمی‌گردد. ثابت b از روی مولد حساب می‌شود (b = gy² − gx³ + 3gx) تا رقم اشتباه نتواند پنهان بماند.
3. ضرب اسکالر: نردبان مونتگومری، همیشه ۲۵۶ گام، جابه‌جایی R0/R1 با انتخاب حسابی (نه شاخه، نه اندیس با بیت محرمانه).
4. ECDH: کلید تصادفی در ۱..n-1 (رد و تکرار)، کلید عمومی `04‖X‖Y` (۶۵ بایت)، اعتبارسنجی نقطه‌ی سرور (SP 800-56A 5.6.2.3.3: مختصات < p و روی منحنی؛
   RFC 8446 بند 4.2.8.2)، راز مشترک = مختصات X (۳۲ بایت، بند 7.4.2).
5. TLS: `supported_groups` = [x25519, secp256r1]، key_share اول فقط x25519. HRR (random برابر SHA-256 از «HelloRetryRequest»، بند 4.1.3):
   فقط درخواست گروه ۲۳ و فقط یک بار؛ رونوشت بند 4.4.1 = `message_hash(ClientHello1) ‖ HRR ‖ ClientHello2` (هش بسته‌ی همان HRR)؛
   کوکی (پسوند 44) تکرار شود؛ بسته‌ی رمز پس از HRR نباید عوض شود.

**نتایج آزمون:** ۲۵ بردار NIST CAVS 14.1، همه‌ی ۳۳۰ مورد معتبر Wycheproof، ۱۶ مورد InvalidCurveAttack tcId 332–347، RFC 5903 §8.1،
مقایسه‌ی نردبان با double-and-add برای ۲۵ اسکالر؛ زنده با
`openssl s_server -groups P-256` (HRR)، `-groups X25519` (بدون HRR) و `-groups P-384` (شکست تمیز) سبز هستند.
موارد Wycheproof که فقط پارامترهای منحنی/ترتیب نامعتبر را در SPKI تغییر می‌دهند از API نقطه‌ی خام `p256_shared` قابل آزمون نیستند؛ آزمون منفی در این سطح
محدود به ورودی‌های SEC1 قابل اعمال است. مفسر برای P-256 کند است (یادداشت D-077 برای P-384: ۵m۵۳s)، آزمون‌های سنگین فقط بومی.
**اتصال:** فایل تازه در `language/lib/qq/` را `gen_embedded.gh` خودکار برمی‌دارد (`scripts/build.sh`)؛ تغییر `tls.gh` هم همان‌جا در `embedded.gh` بازتولید می‌شود.

## TLS 1.3 KeyUpdate و بستن اتصال (2026-11-13)
- `tls.gh` نگه‌داری traffic secretهای کاربردی را اضافه می‌کند؛ `tls_key_update` پیام درخواست/بدون‌درخواست می‌فرستد، secret/key/IV همان جهت را می‌چرخاند و شمارنده را صفر می‌کند.
- پیام‌های KeyUpdate دریافتی حتی در حالت تکه‌تکه پردازش می‌شوند؛ در صورت درخواست همتا پاسخ با کلید قبلی فرستاده می‌شود. درخواست دوم تا پاسخ همتا رد می‌شود.
- `tls_recv`، `close_notify` را تمیز پاسخ می‌دهد، alertهای دیگر را خطا می‌کند و EOF خام را بدون `close_notify` به‌عنوان قطع ناامن گزارش می‌دهد؛ `qq.web` خطا را در مسیر ناهمگام حفظ می‌کند.
- بردار مستقل traffic-update، تجزیه‌ی تکه‌تکه، alertهای malformed/fatal و آزمون زنده‌ی دو مسیر KeyUpdate و `close_notify` در `scripts/tls-test.sh` اضافه شده‌اند.
- `scripts/crypto-test.sh` در CI اکنون CAVS 14.1 و تمام ۳۳۰/۱۶ بردارهای قابل‌اعمال Wycheproof را اجرا می‌کند؛ `scripts/p256-check.sh` نیز کل مسیر را پوشش می‌دهد.

## DNS و IPv6 (G108/G109، 2026-11-14)
- `prelude.gh` اکنون A و AAAA را جداگانه با کش مثبت TTL حل می‌کند، پاسخ NODATA را از timeout جدا می‌کند، nameserverهای IPv4/IPv6 را از `resolv.conf` می‌خواند و DNS را با UDP IPv4/IPv6 می‌فرستد؛ پاسخ بریده‌شده همچنان به TCP می‌رود.
- TCP، UDP، `sockaddr_in6`، listener و authorityهای `[IPv6]:port` اضافه شدند. `qq.web` و `http_begin` هر دو authority براکت‌دار را می‌پذیرند؛ HTTPS نام اصلی را برای SNI و بررسی گواهی حفظ می‌کند.
- `dns_lookup_all` پاسخ‌های IPv6 و IPv4 را به‌ترتیب interleave می‌کند (IPv6 نخست). برای تلاش مستقیم چندآدرسی، اتصال نامزد نخست در `qq.web` حداکثر ۲۵۰ms فرصت می‌گیرد و سپس fallback ترتیبی انجام می‌شود؛ این پیاده‌سازی race هم‌زمان کامل RFC 8305 نیست.
- آزمون‌های `scripts/dns-test.sh` و `scripts/net-test.sh` در مفسر و بومی سبز شدند؛ `scripts/ipv6-test.sh` شامل DNS AAAA روی UDP IPv6 و HTTP روی listener IPv6 است. `scripts/tls-test.sh` نیز HTTPS زنده روی IPv6 با گواهیِ نام میزبان و fallback از AAAA ناموفق به A را پوشش می‌دهد.
- وضعیت جدید G108/G109 جایگزین یادداشت تاریخیِ پایین فایل درباره‌ی باقی‌ماندن AAAA و IPv6 است؛ آن یادداشت فقط سابقه‌ی پیش از تکمیل شبکه را توصیف می‌کند.

## G101/G106: سخت‌گیری DER و محدودیت X.509 (2026-11-14)
- `der` اندازه‌های BER نامعین، طول‌های بلند غیرکانونی، تگ high-tag بدشکل و تجاوز از محدوده را رد می‌کند؛ `der_tree_valid` کل درخت را تا عمق محدود مصرف می‌کند، ترتیب کانونی SET را enforce می‌کند و INTEGER/BOOLEAN/BIT STRING/NULL/OID کانونی را می‌سنجد.
- `parse_cert` انتهای دقیق DER، ترتیب فیلدهای اصلی، serial مثبت، الگوریتم یکسان در TBS و بیرونی، زمان UTC/GeneralizedTime با تقویم و SPKI سازگار را می‌سنجد. RSA زیر ۲۰۴۸ بیت رد می‌شود.
- SAN، basicConstraints، keyUsage و extendedKeyUsage تفسیر می‌شوند؛ KU سرور TLS باید digitalSignature و KU صادرکننده باید keyCertSign داشته باشد؛ EKU محدودکننده‌ی serverAuth اعمال می‌شود؛ pathLen در intermediate و ریشه‌ی مورداعتماد بررسی می‌شود؛ افزونه‌ی تکراری یا critical پشتیبانی‌نشده رد می‌شود.
- `vectors_x509.gh`: ۵۶ بررسی در مفسر و بومی PASS؛ `tls-test.sh`: آزمون‌های CA/نام/تاریخ/امضای خراب/زنجیره‌ی ناقص، DER SET-order، قواعد version/optional و critical/default، ساختار Name و شرط SAN بحرانی، نحو DNS SAN، کلید RSA ضعیف، pathLen ریشه، nameConstraints و critical ناشناخته PASS.
- هنوز **تکمیل G101/G106 نیست**: nameConstraints فقط برای dNSName پشتیبانی می‌شود و GeneralNameهای دیگر/maximum/minimum غیرصفر fail-closed رد می‌شوند؛ قواعد کامل همه‌ی Nameها/extensionها و fuzz هدایت‌شده/طولانی‌مدت مانده‌اند؛ پیام خطاهای G111 هنوز فارسی‌سازی نشده است. mutation smoke-fuzz با ۸۸۲۷ ورودی در CI سبز است. اجرای CI پس از همین تغییرات باید دوباره تأیید شود؛ آزمون نصب جداگانه‌ی package فقط به‌علت نبود `unshare` در اجرای قبلی رد شد (SKIP).

## معیار پایان
`scripts/tls-test.sh` شامل آزمون‌های منفی سبز؛ `bin/ghoghnoos run` نمونه‌ای که `https://www.ghoghnoosvortex.com/api/health` را با اعتبارسنجی زنجیره‌ی کامل طبق دامنه‌ی G101/G106 می‌گیرد → 200؛
جزئیات TLS و رمزنگاری آزموده‌شده در ردیف ۶۷ `CAPABILITY_MATRIX.md` ثبت شده‌اند. ردیف ۶۶ به‌دلیل قابلیت‌های شبکه‌ی باقی‌مانده ◐ می‌ماند؛ ردیف ۶۷ نیز تا Ed25519 و دیگر موارد برنامه‌ریزی‌شده ◐ است. تکمیل G107 یا G109 به‌تنهایی به‌معنی تکمیل کل T10 نیست.

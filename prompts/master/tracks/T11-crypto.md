# T11 — رمزنگاری کامل `qq.crypto` (M8)

R-050: AES-GCM، ChaCha20-Poly1305 ✓، SHA-2 (۲۵۶ ✓)، SHA-3، Ed25519، X25519 ✓، Argon2 — با بردارهای رسمی، constant-time، بدون ابداع.

| G | کار | منبع | نکته |
|---|---|---|---|
| G1101 | AES-128/256 + GCM | FIPS 197، SP 800-38D | مسیر AES-NI + PCLMULQDQ با inline asm/intrinsic (T03)؛ جایگزین نرم‌افزاری bitsliced (بدون جدول وابسته به کلید) |
| G1102 | SHA-3، SHAKE | FIPS 202 | |
| G1102 | BLAKE2b/s، BLAKE3 | RFC 7693، مشخصات BLAKE3 | |
| G1103 | Argon2id، PBKDF2، scrypt | RFC 9106، RFC 8018، RFC 7914 | پیش‌فرض گذرواژه: Argon2id |
| G1104 | زبان ۱-KEM، زبان ۱-DSA | FIPS 203، FIPS 204 | و ترکیب X25519MLKEM768 در TLS پس از پایداری |
| G1105 | آزمون ثابت‌زمان | روش آماری مقاله‌ی dudect (پیاده‌سازی خودمان) | در CI برای مقایسه، AEAD، اسکالر ضرب |
| G1106 | `Secret[T]` | — | با T17: بدون Show، مقایسه‌ی ثابت‌زمان، پاک کردن در Drop (نوشتن volatile) |
| G1107 | آماده‌سازی بازبینی | — | `docs/CRYPTO_REVIEW.md`: فهرست الگوریتم‌ها، منبع، بردارها، تصمیم‌های constant-time، محدودیت‌ها |

## قواعد
- API سطح بالا امن پیش‌فرض (`seal/open`، `sign/verify`، `hash_password/verify_password`)؛ سطح پایین در `qq.crypto.raw` با هشدار.
- هیچ تابع رمزنگاری بدون بردار رسمی ادغام نشود. فایل بردار با منبع و نسخه در سرآیند.
- بعد از تکمیل: سرعت AEAD و هش در BENCHMARKS (GB/s).

## معیار پایان
همه‌ی الگوریتم‌های R-050 ✓ با بردار؛ آزمون ثابت‌زمان در CI؛ سند بازبینی آماده.

# جزئیات فاز 10: شبکه

مراجع: RFC 793/768، 1035 (DNS)، 8446 (TLS 1.3)، 5280 و 6125 (X.509 و تطبیق نام)، 9110–9112 (HTTP)، 9113 (HTTP/2)، 7541 (HPACK)، 9000–9002 (QUIC)، 9114 (HTTP/3)، 9204 (QPACK)، 6455 (WebSocket)، 8489 (STUN)، 8445 (ICE)، 8656 (TURN)، 6762 (mDNS).

## گام 10.1 سوکت و DNS
تحویلی: TCP/UDP/Unix، dual-stack، گزینه‌ها، non-blocking روی I/O ناهمگام؛ DNS client (UDP/TCP، cache، TTL، DoH/DoT)، happy eyeballs.
آزمون: سناریوهای قطع، timeout، بسته‌های ناقص. امنیت: random source port/ID برای DNS، اعتبارسنجی پاسخ (ID، سوال)، حد اندازه.
سرعت: ۱۰۰ هزار اتصال idle بدون نشت.

## گام 10.2 TLS 1.3 (record + handshake)
تحویلی: handshake کامل (ECDHE X25519/P-256، AEAD)، key schedule HKDF، resumption (PSK)، ALPN، SNI، client و server؛ TLS 1.2 حداقل برای سازگاری (فقط AEAD+ECDHE)؛ پیام‌های alert.
آزمون: interoperability با کلاینت/سرور مرجع روی ماشین تست؛ بردارهای RFC 8448؛ تست‌های حمله (پیام تغییر‌یافته، ترتیب غلط، downgrade).
امنیت: پیش‌فرض سخت‌گیرانه (فقط الگوریتم‌های امن)، 0-RTT خاموش پیش‌فرض (replay)، ثابت-زمانی، پاک‌سازی کلیدها.
سرعت: handshake/s و MB/s؛ مقایسه با مرجع.

## گام 10.3 تأیید گواهی
تحویلی: ساخت مسیر زنجیره، بررسی انقضا/استفاده‌ی کلید/قید نام/basicConstraints، تطبیق hostname (RFC 6125)، trust store سیستم، pinning اختیاری، OCSP stapling (اختیاری)، CRL اختیاری.
آزمون: مجموعه‌ی گواهی‌های معتبر/نامعتبر/مرزی؛ امنیت: رد پیش‌فرض در شک (fail-closed)، حد عمق زنجیره.

## گام 10.4 HTTP/1.1
تحویلی: parser سخت‌گیر، chunked، keep-alive، pipelining امن، range، compression، پیام‌های خطا.
آزمون: مجموعه‌ی حملات request smuggling و header injection (CL/TE)، fuzz ≥ ۲ ساعت.
سرعت: درخواست/ثانیه روی یک هسته؛ مقایسه با مرجع.

## گام 10.5 HTTP/2
تحویلی: frame parser، HPACK، stream state machine، flow control، priority (ساده)، GOAWAY، SETTINGS.
آزمون: مجموعه‌ی تست انطباق h2 (ابزار تست)؛ امنیت: حمله‌های rapid reset، CONTINUATION flood، HPACK bomb → حدود و محافظ.

## گام 10.6 QUIC
تحویلی: بسته‌ها/فریم‌ها، handshake روی TLS 1.3 (RFC 9001)، loss recovery و congestion control (NewReno + Cubic/BBR-مفهومی)، flow control، migration، 0-RTT اختیاری، anti-amplification، stateless reset، retry.
آزمون: interoperability با پیاده‌سازی‌های مرجع؛ شبیه‌ساز شبکه (loss/reorder/delay) در تست.
امنیت: محافظ تقویت، حدود حافظه‌ی جریان‌ها، معیارهای timing.

## گام 10.7 HTTP/3 و QPACK
تحویلی: فریم‌های HTTP/3، QPACK، stream control/unidirectional، GOAWAY، datagram (اختیاری).
آزمون: interoperability؛ امنیت مشابه گام 10.5.

## گام 10.8 WebSocket و SSE
تحویلی: handshake، فریم‌ها، masking، فشرده‌سازی (permessage-deflate)، ping/pong، بستن تمیز؛ SSE.
آزمون: مجموعه‌ی تست انطباق (Autobahn-سطح)؛ امنیت: حد اندازه‌ی پیام، اعتبارسنجی UTF-8.

## گام 10.9 فریم‌ورک سرور
تحویلی: router، middleware، static، streaming، فشرده‌سازی، rate limit، timeout، graceful shutdown، TLS termination، HTTP/1.1+2+3 هم‌زمان، reload گواهی بدون قطع.
آزمون: بار ۱۰۰ هزار اتصال؛ ضد slowloris. سرعت: p99 تأخیر؛ مقایسه با مرجع.

## گام 10.10 کلاینت
تحویلی: pool اتصال، retry/backoff، redirect امن، cookie، proxy (HTTP/SOCKS)، multipart، حالت streaming.
امنیت: حذف هدرهای حساس در redirect بین مبدأ، حد redirect.

## گام 10.11 P2P: STUN/ICE/TURN
تحویلی: STUN client/server، ICE (candidate gathering، connectivity checks)، TURN، mDNS discovery، لایه‌ی قابل‌اعتماد روی UDP (برای بازی).
آزمون: NATهای شبیه‌سازی‌شده (چهار نوع)؛ امنیت: احراز STUN/TURN، جلوگیری از سوءاستفاده‌ی relay.

## گام 10.12 سخت‌سازی و پذیرش فاز 10
- fuzz ≥ ۴ ساعت هر parser؛ تست interoperability کامل؛ سند threat model شبکه؛ گزارش benchmarks/results/net.md.

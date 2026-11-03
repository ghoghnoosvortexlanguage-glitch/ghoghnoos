# فاز 10: شبکه

پیش‌نیاز: فاز 2 و 3.
منابع: RFC 793/768، 9110/9111/9112 (HTTP)، 9113 (HTTP/2)، 9114 (HTTP/3)، 9000-9002 (QUIC)،
8446 (TLS 1.3)، 6455 (WebSocket)، 8484 (STUN)، 8445 (ICE)، 6762 (mDNS)، 1035 (DNS)،
5280 (X.509).

گام‌ها:
1. سوکت‌ها: TCP/UDP/Unix، dual-stack، گزینه‌ها، non-blocking روی موتور I/O فاز 2.
2. DNS: client با cache، DoH/DoT، resolver ناهمگام، happy eyeballs.
3. TLS 1.3 کامل (و 1.2 حداقل برای سازگاری): handshake، session resumption، 0-RTT (با احتیاط)،
   ALPN، SNI، تأیید زنجیره‌ی گواهی با trust store سیستم، pinning اختیاری، حالت امن پیش‌فرض.
4. HTTP/1.1، HTTP/2 (multiplexing، HPACK، flow control)، HTTP/3 + QUIC (loss recovery، congestion
   control، 0-RTT، connection migration).
5. WebSocket، SSE، gRPC-سطح (framing)، RPC اختصاصی مبتنی بر schema.
6. سرور: router، middleware، static، streaming، compression، rate-limit، timeout، graceful shutdown.
7. کلاینت: connection pool، retry با backoff، proxy (HTTP/SOCKS)، cookie، redirect، multipart.
8. P2P: STUN/ICE/TURN، mDNS/discovery، NAT traversal، قابلیت قابل‌اعتماد روی UDP (لایه‌ی بازی).
9. امنیت: محدودیت اندازه/زمان همه‌جا، ضد slowloris، اعتبارسنجی سخت‌گیر هدر، fuzz پروتکل‌ها.

پذیرش:
- interoperability با پیاده‌سازی‌های مرجع (سرور/کلاینت‌های شناخته‌شده روی ماشین تست) برای TLS،
  HTTP/1.1/2/3، WebSocket؛ مجموعه‌ی تست خودکار h2spec/autobahn-سطح (فقط ابزار تست).
- توان: درخواست/ثانیه و تأخیر p99 مطابق TARGETS؛ ۱۰۰ هزار اتصال هم‌زمان idle بدون نشت.
- fuzz هر parser ≥ ۲ ساعت؛ صفر crash/hang.

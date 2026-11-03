#!/usr/bin/env bash
# Qoqnoos language — Qoqnoos license (LICENSE)
# آزمون TLS 1.3 (D-076): زمان‌بندی کلید در برابر RFC 8448 (مفسر و بومی)، و دست‌دهی واقعی با سرور آزمون openssl روی همین
# رایانه (openssl فقط ابزار آزمون است؛ اگر نبود، آن بخش «راستی‌آزمایی نشد»). حالت خطا: سروری که رمز ما را ندارد.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/qoqnoos
TMP="$(mktemp -d)"
srv=""
cleanup() {
    [ -n "$srv" ] && case "$(ps -o stat= -p $srv 2>/dev/null)" in ""|Z*) ;; *) kill $srv ;; esac
    rm -rf "$TMP"
}
trap cleanup EXIT
rc=0
check() { if eval "$2"; then echo "PASS  tls: $1"; else echo "FAIL  tls: $1"; rc=1; fi; }
n="$("$BIN" run language/tests/crypto/vectors_tls13.qq | grep -c PASS)"
i="$("$BIN" interp language/tests/crypto/vectors_tls13.qq | grep -c PASS)"
check "RFC 8448 key schedule ($n/14 native, $i/14 interp)" '[ "$n" = 14 ] && [ "$i" = 14 ]'
if ! command -v openssl > /dev/null; then
    echo "SKIP  tls: openssl نیست؛ دست‌دهی زنده راستی‌آزمایی نشد"
    exit $rc
fi
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/k.pem" -out "$TMP/c.pem" -days 1 -subj "/CN=localhost" -addext "subjectAltName=DNS:localhost" 2>/dev/null
serve() {
    openssl s_server -accept 39445 -tls1_3 -ciphersuites "$1" -groups X25519 -key "$TMP/k.pem" -cert "$TMP/c.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
    srv=$!
    for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && break; sleep 0.1; done
}
# the test server's own certificate is the only trusted root (checking is never switched off)
serve TLS_CHACHA20_POLY1305_SHA256
out="$(QQ_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 localhost 2>&1)"
check "live handshake (certificate + CertificateVerify checked) + HTTP" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 localhost 2>&1)"
check "untrusted certificate refused" 'echo "$out" | grep -q "handshake failed: certificate: no trusted issuer"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(QQ_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 other.test 2>&1)"
check "name mismatch refused" 'echo "$out" | grep -q "certificate is not for other.test"'
wait $srv 2>/dev/null
# qq.web: https request with the full checks (G110), and the same request without the test root (must fail)
serve TLS_CHACHA20_POLY1305_SHA256
out="$(QQ_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/net/https_client.qq 39445 2>&1)"
check "qq.web https GET (status 200, TLS 1.3)" 'echo "$out" | grep -q "status: 200" && echo "$out" | grep -q "tls 1.3 page: true"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(timeout 60 "$BIN" run language/tests/net/https_client.qq 39445 2>&1)"
check "qq.web https with an untrusted certificate: refused" 'echo "$out" | grep -q "status: -1" && echo "$out" | grep -q "error: certificate: no trusted issuer"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(QQ_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/net/https_async.qq 39445 2>&1)"
check "qq.web without waiting (web_begin/web_done/web_finish)" 'echo "$out" | grep -q "status: 200" && echo "$out" | grep -q "did other work meanwhile: true"'
wait $srv 2>/dev/null
# an RSA certificate (RSA-PSS CertificateVerify, PKCS#1 v1.5 certificate signature), G103
openssl req -x509 -newkey rsa:2048 -nodes -keyout "$TMP/rk.pem" -out "$TMP/rc.pem" -days 1 -subj "/CN=localhost" -addext "subjectAltName=DNS:localhost" 2>/dev/null
openssl s_server -accept 39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/rk.pem" -cert "$TMP/rc.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
srv=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && break; sleep 0.1; done
out="$(QQ_TLS_ROOTS="$TMP/rc.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 localhost 2>&1)"
check "RSA certificate and RSA-PSS CertificateVerify" 'echo "$out" | grep -q "signature scheme: 2052" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
# a name with two addresses, the first one dead (silent server on 127.0.0.2): qq.web uses the second (G110)
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/tk.pem" -out "$TMP/tc.pem" -days 1 -subj "/CN=two.qoqnoos" -addext "subjectAltName=DNS:two.qoqnoos" 2>/dev/null
"$BIN" run language/tests/net/dns_mock.qq 39553 50 > "$TMP/dns.log" 2>&1 &
dns=$!
"$BIN" run language/tests/net/silent_server.qq 127.0.0.2 39445 20 > "$TMP/silent.log" 2>&1 &
silent=$!
openssl s_server -accept 127.0.0.1:39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/tk.pem" -cert "$TMP/tc.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
srv=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/silent.log" && grep -q ready "$TMP/dns.log" && break; sleep 0.1; done
out="$(QQ_DNS_SERVER=127.0.0.1:39553 QQ_TLS_ROOTS="$TMP/tc.pem" timeout 60 "$BIN" run language/tests/net/https_two.qq 39445 2>&1)"
check "two addresses, first dead: answer from the second" 'echo "$out" | grep -q "status: 200" && echo "$out" | grep -q "tls 1.3 page: true"'
kill $dns $silent 2>/dev/null
wait $srv 2>/dev/null
n="$("$BIN" run language/tests/crypto/vectors_x509.qq | grep -c PASS)"
check "X.509 chain tests on the saved real chain ($n/10)" '[ "$n" = 10 ]'
n="$("$BIN" run language/tests/crypto/vectors_ecdsa.qq | grep -c PASS)"
check "ECDSA RFC 6979 P-256/P-384 ($n/7)" '[ "$n" = 7 ]'
serve TLS_AES_128_GCM_SHA256
out="$(timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 localhost 2>&1)"
check "server without our cipher: clean failure" 'echo "$out" | grep -q "handshake failed"'
exit $rc

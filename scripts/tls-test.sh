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
# the system's proxy settings must not change these tests; the proxy has its own tests below
unset https_proxy HTTPS_PROXY http_proxy HTTP_PROXY no_proxy NO_PROXY
rc=0
check() { if eval "$2"; then echo "PASS  tls: $1"; else echo "FAIL  tls: $1"; rc=1; fi; }
n="$("$BIN" run language/tests/crypto/vectors_tls13.qq | grep -c PASS)"
i="$("$BIN" interp language/tests/crypto/vectors_tls13.qq | grep -c PASS)"
check "RFC 8448 key schedule and AES-GCM records ($n/18 native, $i/18 interp)" '[ "$n" = 18 ] && [ "$i" = 18 ]'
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
# the system proxy (https_proxy, CONNECT): a name no DNS knows is reached only through the stand-in proxy; the TLS
# checks still run end to end (the proxy only passes bytes). Then: the proxy refuses; no_proxy sends it direct.
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/pk.pem" -out "$TMP/pc.pem" -days 1 -subj "/CN=proxied.qoqnoos" -addext "subjectAltName=DNS:proxied.qoqnoos" 2>/dev/null
openssl s_server -accept 127.0.0.1:39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/pk.pem" -cert "$TMP/pc.pem" -www -naccept 2 > "$TMP/srv.log" 2>&1 &
srv=$!
"$BIN" run language/tests/net/proxy_mock.qq 127.0.0.1 39446 2 39445 ok "$TMP/proxy.log" > "$TMP/proxy.out" 2>&1 &
prx=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/proxy.out" && break; sleep 0.1; done
out="$(https_proxy=http://127.0.0.1:39446 QQ_TLS_ROOTS="$TMP/pc.pem" timeout 60 "$BIN" run language/tests/net/https_proxy.qq https://proxied.qoqnoos:39445/ 2>&1)"
check "through the proxy, waiting and without waiting (CONNECT + full TLS checks)" '[ "$(echo "$out" | grep -c "status 200 error:  tls 1.3 page: true")" = 2 ] && echo "$out" | grep -q "other work: true" && [ "$(grep -c "^CONNECT proxied.qoqnoos:39445 HTTP/1.1" "$TMP/proxy.log")" = 2 ]'
wait $srv $prx 2>/dev/null
"$BIN" run language/tests/net/proxy_mock.qq 127.0.0.1 39446 2 39445 refuse "$TMP/proxy.log" > "$TMP/proxy.out" 2>&1 &
prx=$!
for _ in $(seq 1 50); do grep -q ready "$TMP/proxy.out" && break; sleep 0.1; done
out="$(https_proxy=http://127.0.0.1:39446 timeout 60 "$BIN" run language/tests/net/https_proxy.qq https://proxied.qoqnoos:39445/ 2>&1)"
check "the proxy refuses: a clear error, nothing sent around it" '[ "$(echo "$out" | grep -c "status -1 error: the proxy refused: HTTP/1.1 403 Forbidden")" = 2 ]'
wait $prx 2>/dev/null
out="$(https_proxy=http://127.0.0.1:39447 no_proxy=.qoqnoos QQ_DNS_SERVER=127.0.0.1:39554 timeout 60 "$BIN" run language/tests/net/https_proxy.qq https://proxied.qoqnoos:39445/ 2>&1)"
check "no_proxy: the name goes direct (and is not found here)" '[ "$(echo "$out" | grep -c "error: name not found: proxied.qoqnoos")" = 2 ]'
for m in run interp; do
    out="$(https_proxy="http://user:secret@proxy.test:8118/" no_proxy=".inside.test, .local" "$BIN" $m language/tests/net/proxy_env.qq 2>&1)"
    check "proxy choice per name ($m)" '[ "$out" = "$(cat language/tests/net/proxy_env.out)" ]'
done
out="$(https_proxy="socks5://127.0.0.1:9050" "$BIN" run language/tests/net/proxy_env.qq 2>&1 | head -1)"
check "a socks proxy is not spoken: direct" '[ "$out" = "www.example.org -> []" ]'
# a server that thinks long before its first byte is not a stalled path (stall limit 300 ms, answer after 1.5 s)
openssl s_server -accept 127.0.0.1:39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/pk.pem" -cert "$TMP/pc.pem" -www -naccept 2 > "$TMP/srv.log" 2>&1 &
srv=$!
"$BIN" run language/tests/net/proxy_mock.qq 127.0.0.1 39446 2 39445 slow "$TMP/proxy.log" > "$TMP/proxy.out" 2>&1 &
prx=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/proxy.out" && break; sleep 0.1; done
out="$(https_proxy=http://127.0.0.1:39446 QQ_TLS_ROOTS="$TMP/pc.pem" timeout 60 "$BIN" run language/tests/net/https_stall.qq GET https://proxied.qoqnoos:39445/ 300 2>&1)"
check "slow first byte is waited for, not taken as a stall" '[ "$(echo "$out" | grep -c "status 200 error:  tls 1.3 page: true")" = 2 ] && [ "$(grep -c "holding the answer" "$TMP/proxy.log")" = 2 ]'
wait $srv $prx 2>/dev/null
# a path that stops in the middle of the answer: GET goes on to the next address. A POST that went out is never sent
# again: the test server does not answer POST, so it ends at its time limit, and the second address sees no connection.
# Both addresses are relays with their own log (127.0.0.2 cuts the answer, 127.0.0.1 passes it) to the server on 39447.
for M in GET POST; do
    "$BIN" run language/tests/net/dns_mock.qq 39553 50 > "$TMP/dns.log" 2>&1 &
    dns=$!
    openssl s_server -accept 127.0.0.1:39447 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/tk.pem" -cert "$TMP/tc.pem" -www -naccept 3 > "$TMP/srv.log" 2>&1 &
    srv=$!
    : > "$TMP/a.log"; : > "$TMP/b.log"
    "$BIN" run language/tests/net/proxy_mock.qq 127.0.0.2 39445 1 39447 cut "$TMP/a.log" > "$TMP/a.out" 2>&1 &
    pa=$!
    "$BIN" run language/tests/net/proxy_mock.qq 127.0.0.1 39445 2 39447 relay "$TMP/b.log" > "$TMP/b.out" 2>&1 &
    pb=$!
    for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/a.out" && grep -q ready "$TMP/b.out" && grep -q ready "$TMP/dns.log" && break; sleep 0.1; done
    if [ $M = GET ]; then
        out="$(QQ_DNS_SERVER=127.0.0.1:39553 QQ_TLS_ROOTS="$TMP/tc.pem" timeout 60 "$BIN" run language/tests/net/https_stall.qq GET https://two.qoqnoos:39445/ 300 2>&1)"
        check "stalled in the middle: GET answered by the next address" '[ "$(echo "$out" | grep -c "status 200 error:  tls 1.3 page: true")" = 2 ] && grep -q "went silent" "$TMP/a.log" && [ "$(grep -c relay "$TMP/b.log")" = 2 ]'
    else
        out="$(QQ_DNS_SERVER=127.0.0.1:39553 QQ_TLS_ROOTS="$TMP/tc.pem" timeout 60 "$BIN" run language/tests/net/https_stall.qq POST https://two.qoqnoos:39445/ 300 once 3000 2>&1)"
        check "a POST that went out is not sent again" 'echo "$out" | grep -q "status -1" && grep -q relay "$TMP/a.log" && [ ! -s "$TMP/b.log" ]'
    fi
    kill $dns $srv $pa $pb 2>/dev/null
    wait $srv $pa $pb $dns 2>/dev/null
done
n="$("$BIN" run language/tests/crypto/vectors_x509.qq | grep -c PASS)"
check "X.509 chain tests on the saved real chain ($n/10)" '[ "$n" = 10 ]'
n="$("$BIN" run language/tests/crypto/vectors_ecdsa.qq | grep -c PASS)"
check "ECDSA RFC 6979 P-256/P-384 ($n/7)" '[ "$n" = 7 ]'
# a server that has only AES-128-GCM (no ChaCha20): the handshake and the page with AES (D-095)
serve TLS_AES_128_GCM_SHA256
out="$(QQ_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 localhost 2>&1)"
check "server with only AES-128-GCM: handshake + HTTP" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
# a server that has only AES-256-GCM with SHA-384 (the whole key schedule with SHA-384, D-099)
serve TLS_AES_256_GCM_SHA384
out="$(QQ_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 localhost 2>&1)"
check "server with only AES-256-GCM-SHA384: handshake + HTTP" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
serve TLS_AES_128_CCM_SHA256
out="$(timeout 60 "$BIN" run language/tests/crypto/tls_live.qq 127.0.0.1 39445 localhost 2>&1)"
check "server without our cipher (AES-CCM only): clean failure" 'echo "$out" | grep -q "handshake failed"'
exit $rc

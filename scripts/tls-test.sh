#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون TLS 1.3 (D-076): زمان‌بندی کلید در برابر RFC 8448 (مفسر و بومی)، و دست‌دهی واقعی با سرور آزمون openssl روی همین
# رایانه (openssl فقط ابزار آزمون است؛ اگر نبود، آن بخش «راستی‌آزمایی نشد»). حالت خطا: سروری که رمز ما را ندارد.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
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
n="$("$BIN" run language/tests/crypto/vectors_tls13.gh | grep -c PASS)"
i="$("$BIN" interp language/tests/crypto/vectors_tls13.gh | grep -c PASS)"
check "RFC 8448 key schedule, AES-GCM records, ServerHello session id, KeyUpdate, and alerts ($n/30 native, $i/30 interp)" '[ "$n" = 30 ] && [ "$i" = 30 ]'
if ! command -v openssl > /dev/null; then
    echo "SKIP  tls: openssl نیست؛ دست‌دهی زنده راستی‌آزمایی نشد"
    exit $rc
fi
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/k.pem" -out "$TMP/c.pem" -days 1 -subj "/CN=localhost" -addext "subjectAltName=DNS:localhost" 2>/dev/null
# an expired self-signed server certificate, when openssl can date a certificate (G111)
EXPIRED_OK=""
if openssl req -help 2>&1 | grep -q -- '-not_before'; then
    EXPIRED_OK=1
    openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/expired.key" -out "$TMP/expired.pem" -not_before 20200101000000Z -not_after 20200201000000Z -subj "/CN=localhost" -addext "subjectAltName=DNS:localhost" 2>/dev/null
fi
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/uk.pem" -out "$TMP/uc.pem" -days 1 -subj "/CN=unknown.ghoghnoos" -addext "subjectAltName=DNS:unknown.ghoghnoos" -addext "1.2.3.4=critical,DER:05:00" 2>/dev/null
out="$("$BIN" run language/tests/crypto/x509_reject_critical.gh "$TMP/uc.pem" 2>&1)"
check "X.509 rejects an unsupported critical extension" 'echo "$out" | grep -q "PASS unsupported critical extension refused"'
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/nck.pem" -out "$TMP/ncc.pem" -days 1 -subj "/CN=constrained.ghoghnoos" -addext "subjectAltName=DNS:constrained.ghoghnoos" -addext "2.5.29.30=DER:3011300f300d820b6578616d706c652e636f6d" 2>/dev/null
out="$("$BIN" run language/tests/crypto/x509_reject_nameconstraints.gh "$TMP/ncc.pem" 2>&1)"
check "X.509 rejects noncritical nameConstraints" 'echo "$out" | grep -q "PASS unsupported name constraints refused"'
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/ncip.pem" -out "$TMP/ncip.pem.crt" -days 1 -subj "/CN=IP-constraint.ghoghnoos" -addext "basicConstraints=critical,CA:TRUE" -addext "nameConstraints=critical,permitted;DNS:.example.com,permitted;IP:192.0.2.0/255.255.255.0" 2>/dev/null
out="$("$BIN" run language/tests/crypto/x509_nc_ip.gh "$TMP/ncip.pem.crt" 2>&1)"
check "X.509 accepts and enforces IP nameConstraints" 'echo "$out" | grep -q "PASS IP nameConstraints parsed and enforced"'
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/ek.pem" -out "$TMP/ec.pem" -days 1 -subj "/CN=signing-only.ghoghnoos" -addext "basicConstraints=critical,CA:FALSE" -addext "subjectAltName=DNS:signing-only.ghoghnoos" -addext "keyUsage=critical,digitalSignature" -addext "extendedKeyUsage=codeSigning" 2>/dev/null
out="$("$BIN" run language/tests/crypto/x509_reject_eku.gh "$TMP/ec.pem" 2>&1)"
check "X.509 rejects a codeSigning-only certificate for TLS server authentication" 'echo "$out" | grep -q "PASS codeSigning EKU refused for TLS server authentication"'
mkdir -p "$TMP/ca"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/ca/root.key" -out "$TMP/ca/root.pem" -days 1 -subj "/CN=GhOGhNOOS pathlen root" -addext "basicConstraints=critical,CA:TRUE,pathlen:0" -addext "keyUsage=critical,keyCertSign,cRLSign" 2>/dev/null
openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/ca/intermediate.key" -out "$TMP/ca/intermediate.csr" -subj "/CN=GhOGhNOOS pathlen intermediate" 2>/dev/null
printf 'basicConstraints=critical,CA:TRUE,pathlen:0\nkeyUsage=critical,keyCertSign,cRLSign\nsubjectKeyIdentifier=hash\nauthorityKeyIdentifier=keyid,issuer\n' > "$TMP/ca/intermediate.ext"
openssl x509 -req -in "$TMP/ca/intermediate.csr" -CA "$TMP/ca/root.pem" -CAkey "$TMP/ca/root.key" -CAcreateserial -out "$TMP/ca/intermediate.pem" -days 1 -extfile "$TMP/ca/intermediate.ext" 2>/dev/null
openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/ca/leaf.key" -out "$TMP/ca/leaf.csr" -subj "/CN=leaf.ghoghnoos" 2>/dev/null
printf 'basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nsubjectAltName=DNS:leaf.ghoghnoos\n' > "$TMP/ca/leaf.ext"
openssl x509 -req -in "$TMP/ca/leaf.csr" -CA "$TMP/ca/intermediate.pem" -CAkey "$TMP/ca/intermediate.key" -CAcreateserial -out "$TMP/ca/leaf.pem" -days 1 -extfile "$TMP/ca/leaf.ext" 2>/dev/null
cat "$TMP/ca/leaf.pem" "$TMP/ca/intermediate.pem" > "$TMP/ca/chain.pem"
out="$("$BIN" run language/tests/crypto/x509_reject_root_pathlen.gh "$TMP/ca/chain.pem" "$TMP/ca/root.pem" 2>&1)"
check "X.509 enforces root pathLenConstraint" 'echo "$out" | grep -q "PASS root path length constraint rejects an intermediate CA"'
mkdir -p "$TMP/nc"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/nc/root.key" -out "$TMP/nc/root.pem" -days 1 -subj "/CN=GhOGhNOOS name constraints root" -addext "basicConstraints=critical,CA:TRUE,pathlen:1" -addext "keyUsage=critical,keyCertSign,cRLSign" -addext "nameConstraints=critical,permitted;DNS:.example.com,permitted;DNS:.example.org" 2>/dev/null
openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/nc/intermediate.key" -out "$TMP/nc/intermediate.csr" -subj "/CN=GhOGhNOOS constrained intermediate" 2>/dev/null
printf 'basicConstraints=critical,CA:TRUE,pathlen:0\nkeyUsage=critical,keyCertSign,cRLSign\nnameConstraints=critical,permitted;DNS:.example.com,permitted;DNS:.example.org,excluded;DNS:bad.example.com\n' > "$TMP/nc/intermediate.ext"
openssl x509 -req -in "$TMP/nc/intermediate.csr" -CA "$TMP/nc/root.pem" -CAkey "$TMP/nc/root.key" -CAcreateserial -out "$TMP/nc/intermediate.pem" -days 1 -extfile "$TMP/nc/intermediate.ext" 2>/dev/null
for host in www.example.com www.example.org example.com bad.example.com www.example.net wild.example.com; do
    openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/nc/leaf.key" -out "$TMP/nc/leaf.csr" -subj "/CN=$host" 2>/dev/null
    san="$host"
    if [ "$host" = "wild.example.com" ]; then san="*.example.com"; fi
    printf 'basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nsubjectAltName=DNS:%s\n' "$san" > "$TMP/nc/leaf.ext"
    openssl x509 -req -in "$TMP/nc/leaf.csr" -CA "$TMP/nc/intermediate.pem" -CAkey "$TMP/nc/intermediate.key" -CAcreateserial -out "$TMP/nc/leaf.pem" -days 1 -extfile "$TMP/nc/leaf.ext" 2>/dev/null
    cat "$TMP/nc/leaf.pem" "$TMP/nc/intermediate.pem" > "$TMP/nc/chain.pem"
    expected=reject
    if [ "$host" = "www.example.com" ] || [ "$host" = "www.example.org" ]; then expected=allow; fi
    out="$("$BIN" run language/tests/crypto/x509_nameconstraints.gh "$TMP/nc/chain.pem" "$TMP/nc/root.pem" "$host" "$expected" 2>&1)"
    check "X.509 DNS nameConstraints ($host)" 'echo "$out" | grep -q "PASS .* DNS name "'
done
openssl req -x509 -newkey rsa:1024 -nodes -keyout "$TMP/wk.pem" -out "$TMP/wc.pem" -days 1 -subj "/CN=weak.ghoghnoos" -addext "subjectAltName=DNS:weak.ghoghnoos" 2>/dev/null
out="$("$BIN" run language/tests/crypto/x509_reject_weak.gh "$TMP/wc.pem" 2>&1)"
check "X.509 rejects an RSA key below 2048 bits" 'echo "$out" | grep -q "PASS weak RSA key refused"'
serve() {
    local trace=()
    if [ "${3:-}" = "msg" ]; then trace=(-msg); fi
    openssl s_server -accept 39445 -tls1_3 -ciphersuites "$1" -groups "${2:-X25519}" "${trace[@]}" -key "$TMP/k.pem" -cert "$TMP/c.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
    srv=$!
    for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && break; sleep 0.1; done
}
# the test server's own certificate is the only trusted root (checking is never switched off)
serve TLS_CHACHA20_POLY1305_SHA256
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "live handshake (certificate + CertificateVerify checked) + HTTP" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
# The client only supports TLS 1.3; a TLS 1.2-only peer must be rejected with protocol_version.
openssl s_server -accept 39445 -tls1_2 -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -groups X25519 -key "$TMP/k.pem" -cert "$TMP/c.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
srv=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && break; sleep 0.1; done
out="$(timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "TLS 1.2 downgrade rejected with protocol_version" 'echo "$out" | grep -q "handshake failed: هشدار TLS 70"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256 X25519 msg
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live_keyupdate.gh 127.0.0.1 39445 localhost request 2>&1)"
check "live KeyUpdate request and peer response, then HTTP with rotated keys and close_notify" 'echo "$out" | grep -q "KeyUpdate: true HTTP: HTTP/1.0 200 ok close_notify: true" && grep -q "<<< TLS 1.3, Alert \[length 0002\], warning close_notify" "$TMP/srv.log"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live_invalid_keyupdate.gh 127.0.0.1 39445 localhost 2>&1)"
check "malformed encrypted KeyUpdate is rejected with a peer fatal alert" 'echo "$out" | grep -q "peer fatal alert: هشدار TLS "'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live_keyupdate.gh 127.0.0.1 39445 localhost no-request 2>&1)"
check "live KeyUpdate without peer request, then HTTP with rotated keys and close_notify" 'echo "$out" | grep -q "KeyUpdate: false HTTP: HTTP/1.0 200 ok close_notify: true"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "untrusted certificate refused" 'echo "$out" | grep -q "handshake failed: گواهی: صادرکنندهٔ مورد اعتماد یافت نشد"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 other.test 2>&1)"
check "name mismatch refused" 'echo "$out" | grep -q "گواهی برای other.test صادر نشده است"'
wait $srv 2>/dev/null
if [ -n "$EXPIRED_OK" ]; then
    openssl s_server -accept 39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/expired.key" -cert "$TMP/expired.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
    srv=$!
    for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && break; sleep 0.1; done
    out="$(GH_TLS_ROOTS="$TMP/expired.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
    check "expired certificate refused with a Persian reason" 'echo "$out" | grep -q "handshake failed: گواهی: گواهی بیرون از بازهٔ اعتبار است"'
    wait $srv 2>/dev/null
else
    echo "SKIP  tls: openssl بدون -not_before؛ آزمون گواهی منقضی راستی‌آزمایی نشد"
fi
# gh.web: https request with the full checks (G110), and the same request without the test root (must fail)
serve TLS_CHACHA20_POLY1305_SHA256
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/net/https_client.gh 39445 2>&1)"
check "gh.web https GET (status 200, TLS 1.3)" 'echo "$out" | grep -q "status: 200" && echo "$out" | grep -q "tls 1.3 page: true"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(timeout 60 "$BIN" run language/tests/net/https_client.gh 39445 2>&1)"
check "gh.web https with an untrusted certificate: refused" 'echo "$out" | grep -q "status: -1" && echo "$out" | grep -q "error: گواهی: صادرکنندهٔ مورد اعتماد یافت نشد"'
wait $srv 2>/dev/null
serve TLS_CHACHA20_POLY1305_SHA256
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/net/https_async.gh 39445 2>&1)"
check "gh.web without waiting (web_begin/web_done/web_finish)" 'echo "$out" | grep -q "status: 200" && echo "$out" | grep -q "did other work meanwhile: true"'
wait $srv 2>/dev/null
# an RSA certificate (RSA-PSS CertificateVerify, PKCS#1 v1.5 certificate signature), G103
openssl req -x509 -newkey rsa:2048 -nodes -keyout "$TMP/rk.pem" -out "$TMP/rc.pem" -days 1 -subj "/CN=localhost" -addext "subjectAltName=DNS:localhost" 2>/dev/null
openssl s_server -accept 39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/rk.pem" -cert "$TMP/rc.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
srv=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && break; sleep 0.1; done
out="$(GH_TLS_ROOTS="$TMP/rc.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "RSA certificate and RSA-PSS CertificateVerify" 'echo "$out" | grep -q "signature scheme: 2052" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
# a name with two addresses, the first one dead (silent server on 127.0.0.2): gh.web uses the second (G110)
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/tk.pem" -out "$TMP/tc.pem" -days 1 -subj "/CN=two.ghoghnoos" -addext "subjectAltName=DNS:two.ghoghnoos" 2>/dev/null
"$BIN" run language/tests/net/dns_mock.gh 39553 50 > "$TMP/dns.log" 2>&1 &
dns=$!
"$BIN" run language/tests/net/silent_server.gh 127.0.0.2 39445 20 > "$TMP/silent.log" 2>&1 &
silent=$!
openssl s_server -accept 127.0.0.1:39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/tk.pem" -cert "$TMP/tc.pem" -www -naccept 1 > "$TMP/srv.log" 2>&1 &
srv=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/silent.log" && grep -q ready "$TMP/dns.log" && break; sleep 0.1; done
out="$(GH_DNS_SERVER=127.0.0.1:39553 GH_TLS_ROOTS="$TMP/tc.pem" timeout 60 "$BIN" run language/tests/net/https_two.gh 39445 2>&1)"
check "two addresses, first dead: answer from the second" 'echo "$out" | grep -q "status: 200" && echo "$out" | grep -q "tls 1.3 page: true"'
kill $dns $silent 2>/dev/null
wait $srv 2>/dev/null
# an AAAA-only hostname reaches an IPv6-only TLS server; certificate validation uses the DNS name, not the address
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/v6k.pem" -out "$TMP/v6c.pem" -days 1 -subj "/CN=ipv6.ghoghnoos" -addext "subjectAltName=DNS:ipv6.ghoghnoos" 2>/dev/null
"$BIN" run language/tests/net/dns6_mock.gh 39555 2 > "$TMP/dns6.log" 2>&1 &
dns=$!
openssl s_server -6 -accept 39448 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/v6k.pem" -cert "$TMP/v6c.pem" -www -naccept 1 > "$TMP/v6srv.log" 2>&1 &
srv=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/v6srv.log" && grep -q ready "$TMP/dns6.log" && break; sleep 0.1; done
out="$(GH_DNS_SERVER="[::1]:39555" GH_TLS_ROOTS="$TMP/v6c.pem" timeout 120 "$BIN" run language/tests/net/https_ipv6.gh 39448 2>&1)"
check "HTTPS over IPv6 with AAAA and hostname verification" 'echo "$out" | grep -q "status: 200" && echo "$out" | grep -q "tls 1.3 page: true"'
wait $srv 2>/dev/null
kill $dns 2>/dev/null
wait $dns 2>/dev/null
# the system proxy (https_proxy, CONNECT): a name no DNS knows is reached only through the stand-in proxy; the TLS
# checks still run end to end (the proxy only passes bytes). Then: the proxy refuses; no_proxy sends it direct.
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -keyout "$TMP/pk.pem" -out "$TMP/pc.pem" -days 1 -subj "/CN=proxied.ghoghnoos" -addext "subjectAltName=DNS:proxied.ghoghnoos" 2>/dev/null
openssl s_server -accept 127.0.0.1:39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/pk.pem" -cert "$TMP/pc.pem" -www -naccept 2 > "$TMP/srv.log" 2>&1 &
srv=$!
"$BIN" run language/tests/net/proxy_mock.gh 127.0.0.1 39446 2 39445 ok "$TMP/proxy.log" > "$TMP/proxy.out" 2>&1 &
prx=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/proxy.out" && break; sleep 0.1; done
out="$(https_proxy=http://127.0.0.1:39446 GH_TLS_ROOTS="$TMP/pc.pem" timeout 60 "$BIN" run language/tests/net/https_proxy.gh https://proxied.ghoghnoos:39445/ 2>&1)"
check "through the proxy, waiting and without waiting (CONNECT + full TLS checks)" '[ "$(echo "$out" | grep -c "status 200 error:  tls 1.3 page: true")" = 2 ] && echo "$out" | grep -q "other work: true" && [ "$(grep -c "^CONNECT proxied.ghoghnoos:39445 HTTP/1.1" "$TMP/proxy.log")" = 2 ]'
wait $srv $prx 2>/dev/null
"$BIN" run language/tests/net/proxy_mock.gh 127.0.0.1 39446 2 39445 refuse "$TMP/proxy.log" > "$TMP/proxy.out" 2>&1 &
prx=$!
for _ in $(seq 1 50); do grep -q ready "$TMP/proxy.out" && break; sleep 0.1; done
out="$(https_proxy=http://127.0.0.1:39446 timeout 60 "$BIN" run language/tests/net/https_proxy.gh https://proxied.ghoghnoos:39445/ 2>&1)"
check "the proxy refuses: a clear error, nothing sent around it" '[ "$(echo "$out" | grep -c "status -1 error: the proxy refused: HTTP/1.1 403 Forbidden")" = 2 ]'
wait $prx 2>/dev/null
out="$(https_proxy=http://127.0.0.1:39447 no_proxy=.ghoghnoos GH_DNS_SERVER=127.0.0.1:39554 timeout 60 "$BIN" run language/tests/net/https_proxy.gh https://proxied.ghoghnoos:39445/ 2>&1)"
check "no_proxy: the name goes direct (and is not found here)" '[ "$(echo "$out" | grep -c "error: name not found: proxied.ghoghnoos")" = 2 ]'
for m in run interp; do
    out="$(https_proxy="http://user:secret@proxy.test:8118/" no_proxy=".inside.test, .local" "$BIN" $m language/tests/net/proxy_env.gh 2>&1)"
    check "proxy choice per name ($m)" '[ "$out" = "$(cat language/tests/net/proxy_env.out)" ]'
done
out="$(https_proxy="socks5://127.0.0.1:9050" "$BIN" run language/tests/net/proxy_env.gh 2>&1 | head -1)"
check "a socks5 proxy is kept as a socks5 proxy" '[ "$out" = "www.example.org -> [socks5://127.0.0.1:9050]" ]'
# a server that thinks long before its first byte is not a stalled path (stall limit 300 ms, answer after 1.5 s)
openssl s_server -accept 127.0.0.1:39445 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/pk.pem" -cert "$TMP/pc.pem" -www -naccept 2 > "$TMP/srv.log" 2>&1 &
srv=$!
"$BIN" run language/tests/net/proxy_mock.gh 127.0.0.1 39446 2 39445 slow "$TMP/proxy.log" > "$TMP/proxy.out" 2>&1 &
prx=$!
for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/proxy.out" && break; sleep 0.1; done
out="$(https_proxy=http://127.0.0.1:39446 GH_TLS_ROOTS="$TMP/pc.pem" timeout 60 "$BIN" run language/tests/net/https_stall.gh GET https://proxied.ghoghnoos:39445/ 300 2>&1)"
check "slow first byte is waited for, not taken as a stall" '[ "$(echo "$out" | grep -c "status 200 error:  tls 1.3 page: true")" = 2 ] && [ "$(grep -c "holding the answer" "$TMP/proxy.log")" = 2 ]'
wait $srv $prx 2>/dev/null
# a path that stops in the middle of the answer: GET goes on to the next address. A POST that went out is never sent
# again: the test server does not answer POST, so it ends at its time limit, and the second address sees no connection.
# Both addresses are relays with their own log (127.0.0.2 cuts the answer, 127.0.0.1 passes it) to the server on 39447.
for M in GET POST; do
    "$BIN" run language/tests/net/dns_mock.gh 39553 50 > "$TMP/dns.log" 2>&1 &
    dns=$!
    openssl s_server -accept 127.0.0.1:39447 -tls1_3 -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -groups X25519 -key "$TMP/tk.pem" -cert "$TMP/tc.pem" -www -naccept 3 > "$TMP/srv.log" 2>&1 &
    srv=$!
    : > "$TMP/a.log"; : > "$TMP/b.log"
    "$BIN" run language/tests/net/proxy_mock.gh 127.0.0.2 39445 1 39447 cut "$TMP/a.log" > "$TMP/a.out" 2>&1 &
    pa=$!
    "$BIN" run language/tests/net/proxy_mock.gh 127.0.0.1 39445 2 39447 relay "$TMP/b.log" > "$TMP/b.out" 2>&1 &
    pb=$!
    for _ in $(seq 1 50); do grep -q ACCEPT "$TMP/srv.log" && grep -q ready "$TMP/a.out" && grep -q ready "$TMP/b.out" && grep -q ready "$TMP/dns.log" && break; sleep 0.1; done
    if [ $M = GET ]; then
        out="$(GH_DNS_SERVER=127.0.0.1:39553 GH_TLS_ROOTS="$TMP/tc.pem" timeout 60 "$BIN" run language/tests/net/https_stall.gh GET https://two.ghoghnoos:39445/ 300 2>&1)"
        check "stalled in the middle: GET answered by the next address" '[ "$(echo "$out" | grep -c "status 200 error:  tls 1.3 page: true")" = 2 ] && grep -q "went silent" "$TMP/a.log" && [ "$(grep -c relay "$TMP/b.log")" = 2 ]'
    else
        out="$(GH_DNS_SERVER=127.0.0.1:39553 GH_TLS_ROOTS="$TMP/tc.pem" timeout 60 "$BIN" run language/tests/net/https_stall.gh POST https://two.ghoghnoos:39445/ 300 once 3000 2>&1)"
        check "a POST that went out is not sent again" 'echo "$out" | grep -q "status -1" && grep -q relay "$TMP/a.log" && [ ! -s "$TMP/b.log" ]'
    fi
    kill $dns $srv $pa $pb 2>/dev/null
    wait $srv $pa $pb $dns 2>/dev/null
done
n="$("$BIN" run language/tests/crypto/vectors_x509.gh | grep -c PASS)"
check "X.509 chain tests on the saved real chain ($n/111)" '[ "$n" = 111 ]'
n="$("$BIN" run language/tests/crypto/vectors_ecdsa.gh | grep -c PASS)"
check "ECDSA RFC 6979 + Wycheproof P-256/P-384 ($n/51)" '[ "$n" = 51 ]'
# a server that has only AES-128-GCM (no ChaCha20): the handshake and the page with AES (D-095)
serve TLS_AES_128_GCM_SHA256
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "server with only AES-128-GCM: handshake + HTTP" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
# a server that has only AES-256-GCM with SHA-384 (the whole key schedule with SHA-384, D-099)
serve TLS_AES_256_GCM_SHA384
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "server with only AES-256-GCM-SHA384: handshake + HTTP" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
serve TLS_AES_128_CCM_SHA256
out="$(timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "server without our cipher (AES-CCM only): fatal TLS alert" 'echo "$out" | grep -q "handshake failed: هشدار TLS "'
wait $srv 2>/dev/null
# G107: a server with only P-256 must answer our x25519 key share with a HelloRetryRequest; the handshake then goes on with
# a P-256 key share (transcript of RFC 8446 4.4.1), for each of the three suites
for s in TLS_CHACHA20_POLY1305_SHA256 TLS_AES_128_GCM_SHA256 TLS_AES_256_GCM_SHA384; do
    serve $s P-256
    out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 120 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
    check "HelloRetryRequest to P-256 ($s): handshake + HTTP" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
    wait $srv 2>/dev/null
done
# a server with only X25519 (no HelloRetryRequest): the old path, unchanged
serve TLS_CHACHA20_POLY1305_SHA256 X25519
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "server with only X25519: handshake + HTTP, no retry" 'echo "$out" | grep -q "handshake: ok" && echo "$out" | grep -q "first line: HTTP/1.0 200 ok"'
wait $srv 2>/dev/null
# a server whose only group we do not offer (P-384): a clean failure, not a hang
serve TLS_CHACHA20_POLY1305_SHA256 P-384
out="$(GH_TLS_ROOTS="$TMP/c.pem" timeout 60 "$BIN" run language/tests/crypto/tls_live.gh 127.0.0.1 39445 localhost 2>&1)"
check "server with only P-384: clean failure" 'echo "$out" | grep -q "handshake failed"'
wait $srv 2>/dev/null
exit $rc

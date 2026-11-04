#!/usr/bin/env bash
# Qoqnoos language — Qoqnoos license (LICENSE)
# آزمون رمزنگاری (D-075) با بردارهای رسمی: SHA-256 (FIPS 180-4)، HMAC (RFC 4231)، HKDF (RFC 5869)، ChaCha20-Poly1305 (RFC 8439)،
# X25519 (RFC 7748)، AES (FIPS 197) و AES-GCM (Wycheproof، D-095). کد بومی همه‌ی بردارها (با میلیون a و ۱۰۰۰ تکرار)؛ مفسر در حالت کوتاه و خروجی‌اش برابر کد بومی همان حالت.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/qoqnoos
rc=0
for v in sha chacha x25519 ecdsa x509 rsa aes; do
    f=language/tests/crypto/vectors_$v.qq
    full="$("$BIN" run "$f" 2>&1)"
    if echo "$full" | grep -q FAIL || ! echo "$full" | grep -q PASS; then
        echo "FAIL  crypto $v (native)"; echo "$full" | grep -v PASS; rc=1
    else
        echo "PASS  crypto $v: $(echo "$full" | grep -c PASS) vectors (native)"
    fi
    qn="$(QQ_CRYPTO_QUICK=1 "$BIN" run "$f" 2>&1)"
    qi="$(QQ_CRYPTO_QUICK=1 "$BIN" interp "$f" 2>&1)"
    if [ "$qn" == "$qi" ] && ! echo "$qi" | grep -q FAIL; then
        echo "PASS  crypto $v: interp = native"
    else
        echo "FAIL  crypto $v: interp differs"; diff <(echo "$qn") <(echo "$qi") | head; rc=1
    fi
done
# AES-GCM goes through the processor's AES instructions when it has them (D-097): the table-free software path is
# tested too, with the same vectors, and both must agree
sw="$(QQ_NO_AESNI=1 "$BIN" run language/tests/crypto/vectors_aes.qq 2>&1)"
hw="$("$BIN" run language/tests/crypto/vectors_aes.qq 2>&1)"
if [ "$sw" == "$hw" ] && echo "$sw" | grep -q "PASS aes-gcm wycheproof"; then
    echo "PASS  crypto aes: software path = AES-NI path (all vectors)"
else
    echo "FAIL  crypto aes: software and AES-NI paths differ"; diff <(echo "$sw") <(echo "$hw") | head; rc=1
fi
exit $rc

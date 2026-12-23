#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون رمزنگاری (D-075) با بردارهای رسمی: SHA-256 (FIPS 180-4)، HMAC (RFC 4231)، HKDF (RFC 5869)، ChaCha20-Poly1305 (RFC 8439)،
# X25519 (RFC 7748)، Ed25519 (RFC 8032 §7.1)، AES (FIPS 197) و AES-GCM (Wycheproof، D-095). کد بومی همه‌ی بردارها (با میلیون a و ۱۰۰۰ تکرار)؛ مفسر در حالت کوتاه و خروجی‌اش برابر کد بومی همان حالت.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
rc=0
for v in sha chacha x25519 ecdsa x509 rsa aes blake3 mlkem krypto; do
    f=language/tests/crypto/vectors_$v.gh
    full="$("$BIN" run "$f" 2>&1)"
    if echo "$full" | grep -q FAIL || ! echo "$full" | grep -q PASS; then
        echo "FAIL  crypto $v (native)"; echo "$full" | grep -v PASS; rc=1
    else
        echo "PASS  crypto $v: $(echo "$full" | grep -c PASS) vectors (native)"
    fi
    qn="$(GH_CRYPTO_QUICK=1 "$BIN" run "$f" 2>&1)"
    qi="$(GH_CRYPTO_QUICK=1 "$BIN" interp "$f" 2>&1)"
    if [ "$qn" == "$qi" ] && ! echo "$qi" | grep -q FAIL; then
        echo "PASS  crypto $v: interp = native"
    else
        echo "FAIL  crypto $v: interp differs"; diff <(echo "$qn") <(echo "$qi") | head; rc=1
    fi
done
fuzz_output="$(timeout 60s "$BIN" run language/tests/crypto/fuzz_x509.gh 2>&1)"
if echo "$fuzz_output" | grep -q '^FAIL' || ! echo "$fuzz_output" | grep -q '^PASS x509 parser fuzz'; then
    echo "FAIL  crypto x509 parser fuzz"
    echo "$fuzz_output"
    rc=1
else
    echo "$fuzz_output"
fi
# AES-GCM goes through the processor's AES instructions when it has them (D-097): the table-free software path is
# tested too, with the same vectors, and both must agree
sw="$(GH_NO_AESNI=1 "$BIN" run language/tests/crypto/vectors_aes.gh 2>&1)"
hw="$("$BIN" run language/tests/crypto/vectors_aes.gh 2>&1)"
if [ "$sw" == "$hw" ] && echo "$sw" | grep -q "PASS aes-gcm wycheproof"; then
    echo "PASS  crypto aes: software path = AES-NI path (all vectors)"
else
    echo "FAIL  crypto aes: software and AES-NI paths differ"; diff <(echo "$sw") <(echo "$hw") | head; rc=1
fi
# the same with random inputs (D-104): GHASH by PCLMULQDQ and by software, AES by AES-NI and by software, must print the same lines
sw="$(GH_NO_AESNI=1 "$BIN" run language/tests/crypto/random_gcm.gh 2>&1)"
hw="$("$BIN" run language/tests/crypto/random_gcm.gh 2>&1)"
if [ "$sw" == "$hw" ] && echo "$hw" | grep -q "round-trip failures 0"; then
    echo "PASS  crypto aes: random inputs, software path = hardware path ($(echo "$hw" | head -1))"
else
    echo "FAIL  crypto aes: random inputs differ"; diff <(echo "$sw") <(echo "$hw") | head; rc=1
fi
# ECDH on P-256 (G107): native only, the interpreter is far too slow for 256-step ladders; every line must be PASS
full="$("$BIN" run language/tests/crypto/vectors_p256.gh 2>&1)"
if echo "$full" | grep -q FAIL || ! echo "$full" | grep -q PASS; then
    echo "FAIL  crypto p256 (native)"; echo "$full" | grep -v PASS; rc=1
else
    echo "PASS  crypto p256: $(echo "$full" | grep -c PASS) checks (native)"
fi
run_p256_vectors() {
    local name="$1" file="$2" expected="$3"
    local output
    output="$("$BIN" run "$file" 2>&1)"
    if echo "$output" | grep -q FAIL || ! echo "$output" | grep -Fq "$expected"; then
        echo "FAIL  crypto $name (native)"
        echo "$output" | grep -v PASS
        rc=1
    else
        echo "PASS  crypto $name (native)"
    fi
}
# Ed25519 (G105, RFC 8032 §7.1): native only, the interpreter is far too slow for the scalar ladders
full="$("$BIN" run language/tests/crypto/vectors_ed25519.gh 2>&1)"
if echo "$full" | grep -q FAIL || ! echo "$full" | grep -q "PASS ed25519"; then
    echo "FAIL  crypto ed25519 (native)"; echo "$full" | grep -v PASS; rc=1
else
    echo "PASS  crypto ed25519: $(( $(echo "$full" | grep -c PASS) - 1 )) checks (native)"
fi
run_p256_vectors "NIST CAVS 14.1 P-256 CDH" language/tests/crypto/vectors_p256_cavp.gh "all 25 NIST CAVP P-256 CDH cases"
run_p256_vectors "Wycheproof P-256 valid ECDH (330 cases)" language/tests/crypto/vectors_p256_wycheproof.gh "all 330 Wycheproof valid P-256 ECDH cases"
run_p256_vectors "Wycheproof P-256 invalid-curve attacks (16 cases)" language/tests/crypto/vectors_p256_wycheproof_invalid.gh "all 16 Wycheproof invalid-curve attacks rejected"
exit $rc

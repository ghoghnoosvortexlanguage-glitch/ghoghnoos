#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.kdf (PBKDF2-HMAC-SHA256, scrypt) with the vectors of RFC 7914. Native only (the interpreter is far too slow).
#   bash scripts/kdf-test.sh                    (without the 128 MB vector N = 16384)
#   QQ_KDF_FULL=1 bash scripts/kdf-test.sh      (with it)
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/crypto/vectors_kdf.qq 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS || echo "$out" | grep -q "^خطا"; then
    echo "FAIL  kdf"
    exit 1
fi
echo "PASS  kdf: $(echo "$out" | grep -c PASS) checks (native)"

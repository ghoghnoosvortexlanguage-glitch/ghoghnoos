#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.blake3 (hash, extended output, keyed hash, derive_key) with all 35 official vectors of the BLAKE3
# repository (language/tests/crypto/blake3_test_vectors.json). Native only.
#   bash scripts/blake3-test.sh        (QQ_CRYPTO_QUICK=1 keeps to inputs of at most 129 bytes)
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/crypto/vectors_blake3.gh 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS || echo "$out" | grep -q "^خطا"; then
    echo "FAIL  blake3"
    exit 1
fi
echo "PASS  blake3: $(echo "$out" | grep -c PASS) checks (native)"

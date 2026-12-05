#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.sha3 (SHA3-224/256/384/512, SHAKE128, SHAKE256; FIPS 202). Native only.
#   bash scripts/sha3-test.sh
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/crypto/vectors_sha3.gh 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS || echo "$out" | grep -q "^خطا"; then
    echo "FAIL  sha3"
    exit 1
fi
echo "PASS  sha3: $(echo "$out" | grep -c PASS) checks (native)"

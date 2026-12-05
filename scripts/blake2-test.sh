#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.blake2 (BLAKE2b, BLAKE2s) with the vectors of RFC 7693. Native only.
#   bash scripts/blake2-test.sh
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/crypto/vectors_blake2.gh 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS || echo "$out" | grep -q "^خطا"; then
    echo "FAIL  blake2"
    exit 1
fi
echo "PASS  blake2: $(echo "$out" | grep -c PASS) checks (native)"

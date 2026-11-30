#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.argon2 (Argon2d, Argon2i, Argon2id) with the vectors of RFC 9106 section 5. Native only.
#   bash scripts/argon2-test.sh
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/crypto/vectors_argon2.qq 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS || echo "$out" | grep -q "^خطا"; then
    echo "FAIL  argon2"
    exit 1
fi
echo "PASS  argon2: $(echo "$out" | grep -c PASS) checks (native)"

#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.deflate: round trips of deflate (RFC 1951), gzip (RFC 1952) and zlib (RFC 1950) at every level,
# the known CRC-32 and Adler-32 answers, streams written by the system gzip and zlib, and the refusal of damaged
# input. Native only.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/compress/deflate_test.qq 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS || echo "$out" | grep -q "^خطا"; then
    echo "FAIL  deflate"
    exit 1
fi
echo "PASS  deflate: $(echo "$out" | grep -c PASS) checks (native)"

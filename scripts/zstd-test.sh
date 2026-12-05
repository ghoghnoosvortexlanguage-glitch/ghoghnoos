#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.zstd: frames written by the system zstd (RFC 8878) carrying raw and Huffman literals, FSE-compressed
# sequences, repeated offsets, several blocks and concatenated/skippable frames, and the refusal of damaged input.
# Native only.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/compress/zstd_test.gh 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS || echo "$out" | grep -q "^خطا"; then
    echo "FAIL  zstd"
    exit 1
fi
echo "PASS  zstd: $(echo "$out" | grep -c PASS) checks (native)"

#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# Tests of qq.jpeg (baseline JPEG decoder). Needs a build that knows the library: bash scripts/build.sh first.
#   bash scripts/jpeg-test.sh
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
out="$("$BIN" run language/tests/jpeg/vectors_jpeg.gh 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS; then
    echo "FAIL  jpeg"
    exit 1
fi
echo "PASS  jpeg: $(echo "$out" | grep -c PASS) checks"

#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# G107: ساخت و آزمون ECDH روی P-256 و HelloRetryRequest (gh.p256 + tls.gh). هر گام که شکست بخورد، همان‌جا می‌ایستد.
#   bash scripts/p256-check.sh
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
step() {
    local name="$1"; shift
    echo "== $name"
    "$@"
    local r=$?
    if [ $r -ne 0 ]; then echo "STOP: شکست در «$name» (کد $r)"; exit $r; fi
}
# 1. the compiler and the data built into it (the new library file language/lib/gh/p256.gh is picked up by gen_embedded)
step "build (three-stage fixed point, embeds gh.p256)" bash scripts/build.sh
# 2. the P-256 tests (native; the interpreter is too slow for 256-step ladders)
echo "== vectors_p256 (native)"
out="$("$BIN" run language/tests/crypto/vectors_p256.gh 2>&1)"
echo "$out"
if echo "$out" | grep -q FAIL || ! echo "$out" | grep -q PASS; then
    echo "STOP: vectors_p256 شکست خورد یا کامپایل نشد؛ خروجی بالا را ببین (README: _drafts/2026-11-11-p256-hrr/README.md، گام ۳)"
    exit 1
fi
# 3. the older crypto vectors and the TLS tests, including the new HelloRetryRequest cases
step "crypto-test (includes NIST CAVP and Wycheproof P-256)" bash scripts/crypto-test.sh
step "tls-test" bash scripts/tls-test.sh
# 4. everything
step "ci" bash scripts/ci.sh
echo "همه‌چیز سبز است: P-256، Wycheproof، CAVP و HelloRetryRequest"

#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# G109: IPv6 sockets, bracketed HTTP authority and DNS AAAA lookup on both backends.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
TMP="$(mktemp -d)"
dns=""
srv=""
cleanup() {
    for pid in "$srv" "$dns"; do
        [ -n "$pid" ] || continue
        case "$(ps -o stat= -p "$pid" 2>/dev/null)" in ""|Z*) ;; *) kill "$pid" ;; esac
        wait "$pid" 2>/dev/null || true
    done
    rm -rf "$TMP"
}
trap cleanup EXIT
rc=0
PORT=39554
"$BIN" run language/tests/net/dns6_mock.qq "$PORT" 6 > "$TMP/dns.log" 2>&1 &
dns=$!
for _ in $(seq 1 100); do grep -q ready "$TMP/dns.log" && break; sleep 0.1; done
for mode in interp run; do
    "$BIN" run language/tests/net/ipv6_server.qq 39419 2 > "$TMP/server.log" 2>&1 &
    srv=$!
    for _ in $(seq 1 100); do grep -q ready "$TMP/server.log" && break; sleep 0.1; done
    out="$(QQ_DNS_SERVER="[::1]:$PORT" timeout 30 "$BIN" "$mode" language/tests/net/ipv6_client.qq 39419 2>&1)"
    expected="$(printf 'literal: ipv6 200\nAAAA: ::1\nDNS TCP: ipv6 200')"
    if [ "$out" = "$expected" ]; then
        echo "PASS  IPv6 HTTP and AAAA ($mode)"
    else
        echo "FAIL  IPv6 HTTP and AAAA ($mode)"
        echo "$out"
        rc=1
    fi
    wait "$srv" 2>/dev/null || true
    srv=""
done
exit "$rc"

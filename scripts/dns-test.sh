#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون DNS (G108، D-081): سرور جانشین روی UDP/TCP و کلاینت با مفسر و کد ماشین.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
PORT=39553
TMP="$(mktemp -d)"
srv=""
cleanup() {
    [ -n "$srv" ] && case "$(ps -o stat= -p $srv 2>/dev/null)" in ""|Z*) ;; *) kill $srv ;; esac
    wait 2>/dev/null
    rm -rf "$TMP"
}
trap cleanup EXIT
rc=0
for mode in run interp; do
    "$BIN" run language/tests/net/dns_mock.gh $PORT 100 > "$TMP/srv.log" 2>&1 &
    srv=$!
    for _ in $(seq 1 100); do grep -q ready "$TMP/srv.log" && break; sleep 0.1; done
    out="$(GH_DNS_SERVER="127.0.0.1:$PORT" timeout 120 "$BIN" $mode language/tests/net/dns_client.gh 2>&1)"
    if [ "$out" == "$(cat language/tests/net/dns_client.out)" ]; then
        echo "PASS  dns ($mode)"
    else
        echo "FAIL  dns ($mode)"; echo "$out"; rc=1
    fi
    extended="$(GH_DNS_SERVER="127.0.0.1:$PORT" timeout 120 "$BIN" $mode language/tests/net/dns_extended_client.gh 2>&1)"
    if [ "$extended" == "$(cat language/tests/net/dns_extended_client.out)" ]; then
        echo "PASS  dns extended ($mode)"
    else
        echo "FAIL  dns extended ($mode)"; echo "$extended"; rc=1
    fi
    kill $srv 2>/dev/null; wait $srv 2>/dev/null; srv=""
done
exit $rc

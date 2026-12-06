#!/usr/bin/env bash
# زبان غغنوس — مجوز غغنوس (LICENSE)
# G303: پذیرش حالت --no-gc — کامپایلر و محیط غغنوس بدون جمع‌آور ساخته می‌شوند و همه‌ی آزمون‌ها با آن سبز می‌شوند.
#   ۱) bin/ghoghnoos با --no-gc سه بار خودش را می‌سازد؛ مرحله‌ی ۲ و ۳ باید بایت‌به‌بایت یکی باشند.
#   ۲) همان کامپایلر (GH_NO_GC=1 تا هر برنامه‌ای هم بدون جمع‌آور ساخته شود) آزمون‌های مفسر و بومی را می‌گذراند.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || bash scripts/build.sh >/dev/null || { echo "ساخت ناموفق بود"; exit 1; }
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
rc=0

"$BIN" build --no-gc language/compiler/ghoghnoos.gh -o "$T/s1" >/dev/null || rc=1
"$T/s1" build --no-gc language/compiler/ghoghnoos.gh -o "$T/s2" >/dev/null || rc=1
"$T/s2" build --no-gc language/compiler/ghoghnoos.gh -o "$T/s3" >/dev/null || rc=1
if [ "$rc" -ne 0 ]; then
    echo "FAIL  no-gc: ساخت کامپایلر بدون جمع‌آور"
    exit 1
fi
if ! cmp -s "$T/s2" "$T/s3"; then
    echo "FAIL  no-gc: نقطه‌ی ثابت بدون جمع‌آور برقرار نیست (مرحله‌ی ۲ و ۳ یکی نیستند)"
    exit 1
fi
cp "$T/s2" bin/ghoghnoos-nogc
chmod 755 bin/ghoghnoos-nogc
echo "PASS  no-gc: کامپایلر بدون جمع‌آور، نقطه‌ی ثابت برقرار ($(stat -c %s bin/ghoghnoos-nogc) بایت)"

export GH_BIN=./bin/ghoghnoos-nogc
export GH_NO_GC=1

if out="$(bash run_tests.sh 2>&1)" && echo "$out" | grep -q 'ناموفق: 0'; then
    echo "PASS  no-gc: $(echo "$out" | grep 'موفق:' | tail -1)"
else
    echo "FAIL  no-gc: run_tests.sh"
    echo "$out" | tail -20
    rc=1
fi

if out="$(bash run_native_tests.sh 2>&1)" && echo "$out" | grep -q 'ناموفق 0'; then
    echo "PASS  no-gc: $(echo "$out" | grep 'بومی:' | tail -1)"
else
    echo "FAIL  no-gc: run_native_tests.sh"
    echo "$out" | tail -20
    rc=1
fi

exit $rc

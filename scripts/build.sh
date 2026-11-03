#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). ساخت کامپایلر و محیط ققنوس فقط با خود ققنوس (D-065): هیچ زبان یا ابزار دیگری لازم نیست.
#   مرحله‌ی ۰: language/bootstrap/qoqnoos (کامپایلر ققنوسِ ازپیش‌ساخته در مخزن)
#   مرحله‌ی ۱ = مرحله‌ی ۰(language/compiler/qq.qq)، مرحله‌ی ۲ = مرحله‌ی ۱(همان)، مرحله‌ی ۳ = مرحله‌ی ۲(همان)؛ مرحله‌ی ۲ و ۳ باید
#   بایت‌به‌بایت یکی باشند (نقطه‌ی ثابت). نتیجه: bin/qoqnoos و bin/qoqnoos-ide.
#   --update-bootstrap: کامپایلر تازه جای language/bootstrap/qoqnoos را هم می‌گیرد (بعد از تغییر language/compiler/).
set -eu
cd "$(dirname "$0")/.."
mkdir -p bin
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
STAGE0=./language/bootstrap/qoqnoos
[ -x "$STAGE0" ] || { echo "language/bootstrap/qoqnoos پیدا نشد"; exit 1; }
# the data built into the compiler (D-073), regenerated only when a data file changed
QQ_BIN="$STAGE0" "$STAGE0" run language/tools/gen_embedded.qq > /dev/null
"$STAGE0" build language/compiler/qq.qq -o "$T/s1" > /dev/null
"$T/s1" build language/compiler/qq.qq -o "$T/s2" > /dev/null
"$T/s2" build language/compiler/qq.qq -o "$T/s3" > /dev/null
if ! cmp -s "$T/s2" "$T/s3"; then
    echo "نقطه‌ی ثابت برقرار نیست: مرحله‌ی ۲ و ۳ یکی نیستند"
    exit 1
fi
# replaced atomically (mv): a compiler or IDE that is running keeps its old file
cp "$T/s2" bin/qoqnoos.new
chmod 755 bin/qoqnoos.new
mv -f bin/qoqnoos.new bin/qoqnoos
bin/qoqnoos build ide/main.qq -o bin/qoqnoos-ide.new > /dev/null
chmod 755 bin/qoqnoos-ide.new
mv -f bin/qoqnoos-ide.new bin/qoqnoos-ide
if [ "${1:-}" = "--update-bootstrap" ]; then
    cp bin/qoqnoos language/bootstrap/qoqnoos
    echo "language/bootstrap/qoqnoos به‌روز شد"
fi
echo "ساخته شد: bin/qoqnoos ($(stat -c %s bin/qoqnoos) بایت، نقطه‌ی ثابت برقرار) و bin/qoqnoos-ide"

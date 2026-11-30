#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). ساخت کامپایلر و محیط ققنوس فقط با خود ققنوس (D-065): هیچ زبان یا ابزار دیگری لازم نیست.
#   مرحله‌ی ۰: language/bootstrap/ghoghnoos (کامپایلر ققنوسِ ازپیش‌ساخته در مخزن)
#   مرحله‌ی ۱ = مرحله‌ی ۰(language/compiler/qq.qq)، مرحله‌ی ۲ = مرحله‌ی ۱(همان)، مرحله‌ی ۳ = مرحله‌ی ۲(همان)؛ مرحله‌ی ۲ و ۳ باید
#   بایت‌به‌بایت یکی باشند (نقطه‌ی ثابت). نتیجه: bin/ghoghnoos و bin/ghoghnoos-ide.
#   --update-bootstrap: کامپایلر تازه جای language/bootstrap/ghoghnoos را هم می‌گیرد (بعد از تغییر language/compiler/).
set -eu
cd "$(dirname "$0")/.."
mkdir -p bin
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
STAGE0=./language/bootstrap/ghoghnoos
[ -x "$STAGE0" ] || { echo "language/bootstrap/ghoghnoos پیدا نشد"; exit 1; }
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
cp "$T/s2" bin/ghoghnoos.new
chmod 755 bin/ghoghnoos.new
mv -f bin/ghoghnoos.new bin/ghoghnoos
bin/ghoghnoos build ide/main.qq -o bin/ghoghnoos-ide.new > /dev/null
chmod 755 bin/ghoghnoos-ide.new
mv -f bin/ghoghnoos-ide.new bin/ghoghnoos-ide
if [ "${1:-}" = "--update-bootstrap" ]; then
    cp bin/ghoghnoos language/bootstrap/ghoghnoos
    echo "language/bootstrap/ghoghnoos به‌روز شد"
fi
echo "ساخته شد: bin/ghoghnoos ($(stat -c %s bin/ghoghnoos) بایت، نقطه‌ی ثابت برقرار) و bin/ghoghnoos-ide"

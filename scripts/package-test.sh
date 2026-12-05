#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون بسته‌ی دانلودی (D-073): بسته ساخته و با unzip باز می‌شود؛ سپس در یک فضای نام جدا پوشه‌ی منبع با پوشه‌ی خالی
# پوشانده می‌شود تا کامپایلر و محیط فقط با داده‌ی درون خودشان و lib بسته کار کنند (مثل رایانه‌ی دیگری).
set -u
cd "$(dirname "$0")/.."
REPO="$PWD"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
check() { if eval "$2"; then echo "PASS  package: $1"; else echo "FAIL  package: $1"; rc=1; fi; }
./bin/ghoghnoos run extension/vscode/build.gh > /dev/null 2>&1
./bin/ghoghnoos run language/tools/package.gh "$TMP/site" > "$TMP/p.out" 2>&1
check "ساخت بسته و داده‌ی سایت" 'grep -q "^package:" "$TMP/p.out" && [ -s "$TMP/site/downloads/ghoghnoos/site.json" ]'
ZIP="$(ls dist/ghoghnoos-*-linux-x86_64.zip | head -1)"
mkdir -p "$TMP/inst" "$TMP/empty" "$TMP/home"
(cd "$TMP/inst" && unzip -q "$REPO/$ZIP")
P="$(ls -d "$TMP"/inst/ghoghnoos-* | head -1)"
check "مجوز اجرا پس از unzip" '[ -x "$P/bin/ghoghnoos" ] && [ -x "$P/bin/ghoghnoos-ide" ]'
check "بدون کد منبع کامپایلر و محیط" '[ -z "$(find "$P" -name "*.gh" -not -path "*/examples/*")" ]'
if ! unshare -rm true 2>/dev/null; then
    echo "SKIP  package: unshare در دسترس نیست (آزمون نصب جدا راستی‌آزمایی نشد)"
    exit $rc
fi
cat > "$TMP/t.sh" <<EOT
mount --bind "$TMP/empty" "$REPO"
export HOME="$TMP/home" QQ_SETTINGS="$TMP/home/s.txt"
cd "$P"
bin/ghoghnoos run examples/hello.gh > "$TMP/run.txt" 2>&1
bin/ghoghnoos interp examples/types.gh > "$TMP/interp.txt" 2>&1
bin/ghoghnoos --lang en check examples/types.gh > "$TMP/check.txt" 2>&1
printf 'let x: Int = "a"\n' > "$TMP/bad.gh"
bin/ghoghnoos --lang ja check "$TMP/bad.gh" > "$TMP/bad.txt" 2>&1
bin/ghoghnoos build examples/hello.gh -o "$TMP/hello" > /dev/null 2>&1 && "$TMP/hello" > "$TMP/built.txt"
QQ_EVENTS="key:i:alt+ctrl" bin/ghoghnoos-ide examples --lang de --snapshot "$TMP/ide.png" > "$TMP/ide.txt" 2>&1
printf 'import qq.crypto\nprint(hex(sha256(text_bytes("abc"))))\n' > "$TMP/lib.gh"
bin/ghoghnoos run "$TMP/lib.gh" > "$TMP/lib.txt" 2>&1
EOT
unshare -rm bash "$TMP/t.sh"
check "run (کد ماشین) بدون پوشه‌ی منبع" 'grep -q "Hello from GhOGhNOOS" "$TMP/run.txt"'
check "interp بدون پوشه‌ی منبع" 'grep -q "first > 10: 15" "$TMP/interp.txt"'
check "پیام انگلیسی و ژاپنی از داده‌ی درونی" 'grep -q "no errors" "$TMP/check.txt" && grep -q "エラー" "$TMP/bad.txt"'
check "build و اجرای فایل ساخته‌شده" 'grep -q "Hello from GhOGhNOOS" "$TMP/built.txt"'
check "محیط ققنوس از بسته" 'grep -q "snapshot:" "$TMP/ide.txt" && [ -s "$TMP/ide.png" ]'
check "کتابخانه‌ی qq.* از داده‌ی درونی" 'grep -q "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" "$TMP/lib.txt"'
exit $rc

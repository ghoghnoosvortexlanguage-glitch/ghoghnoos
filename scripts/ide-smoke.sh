#!/usr/bin/env bash
# زبان غغنوس — مجوز غغنوس (LICENSE)
# آزمون دود محیط غغنوس (چیدمان VS Code): بدون پنجره، با رویدادهای اسکریپتی GH_EVENTS.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
# under `run` the environment is its own machine code, so the compiler is looked up on PATH; give it this build
export PATH="$PWD/bin:$PATH"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
export GH_SETTINGS="$TMP/settings.txt"
rc=0
check() { if eval "$2"; then echo "PASS  ide: $1"; else echo "FAIL  ide: $1"; rc=1; fi; }
fresh() {
    rm -rf "$TMP/proj"; mkdir -p "$TMP/proj/src"
    printf '# test\nprint("hello")\n' > "$TMP/proj/src/hello.gh"
    printf 'fn f(n: Int) -> Int:\n    return n * 2\n\nprint(f(21))\n' > "$TMP/proj/src/fibonacci.gh"
}
run() { GH_EVENTS="$1" "$BIN" run ide/main.gh "$TMP/proj" ${2:-} --snapshot "$TMP/s.png" >/dev/null 2>&1; }

fresh
out="$("$BIN" run ide/main.gh "$TMP/proj" --snapshot "$TMP/a.png" 2>&1)"
check "رسم اولیه" '[ -s "$TMP/a.png" ] && echo "$out" | grep -q "snapshot:"'
check "اندازه‌ی پنجره‌ی تازه 1280x768" '[ "$(od -An -tu1 -j16 -N8 "$TMP/a.png" | tr -s " ")" = " 0 0 5 0 0 0 3 0" ]'

# موس: کلیک روی پوشه‌ی src بازش می‌کند، کلیک روی ردیف بعدی فایل را باز می‌کند و تایپ در همان فایل ذخیره می‌شود
# (ناحیه‌ی کلی پنل فایل‌ها پیش‌تر روی ردیف‌ها می‌نشست و کلیک بی‌اثر بود)
# (پروژه‌ای بدون src/hello.gh تا هیچ فایلی خودکار باز نشود؛ ردیف‌ها: src، a.gh، b.gh)
fresh; rm -rf "$TMP/proj/src"; mkdir -p "$TMP/proj/src"; printf 'x\n' > "$TMP/proj/a.gh"; printf 'y\n' > "$TMP/proj/b.gh"
run "move:108:147;down:108:147:1;up:108:147:1;char:#;key:s:ctrl"
check "موس: باز کردن فایل با کلیک در درخت" '[ "$(head -1 "$TMP/proj/b.gh")" = "#y" ] && [ "$(head -1 "$TMP/proj/a.gh")" = "x" ]'

fresh; run "key:End:-;char:#;char:b;key:s:ctrl"
check "تایپ و ذخیره (Ctrl+S)" 'head -1 "$TMP/proj/src/hello.gh" | grep -q "# test#b$"'

fresh; run "key:End:-;char:x;char:y;key:z:ctrl;key:s:ctrl"
check "واگرد (Ctrl+Z)" '[ "$(head -1 "$TMP/proj/src/hello.gh")" = "# test" ]'

fresh; run "key:Down:-;key:End:-;char:(;key:s:ctrl"
check "بستن خودکار پرانتز" 'sed -n 2p "$TMP/proj/src/hello.gh" | grep -qF "print(\"hello\")()"'

fresh; run "key:/:ctrl;key:s:ctrl"
check "توضیح‌گذاری خط (Ctrl+/)" '[ "$(head -1 "$TMP/proj/src/hello.gh")" = "test" ]'

fresh; run "key:Down:-;key:Down:alt;key:s:ctrl"
check "جابه‌جایی خط (Alt+Down)" '[ "$(sed -n 3p "$TMP/proj/src/hello.gh")" = "print(\"hello\")" ]'

fresh; run "key:h:ctrl;char:h;char:e;char:l;char:l;char:o;key:Tab:-;char:b;char:y;char:e;key:Return:alt+ctrl;key:s:ctrl"
check "جایگزینی همه (Ctrl+H)" 'grep -q "print(\"bye\")" "$TMP/proj/src/hello.gh"'

fresh; run "key:n:ctrl"
check "فایل جدید (Ctrl+N)" '[ -f "$TMP/proj/src/program_1.gh" ]'

fresh; run "key:b:ctrl+shift"
check "ساخت بومی (Ctrl+Shift+B)" '[ -x "$TMP/proj/build/hello" ] && "$TMP/proj/build/hello" | grep -q hello'

fresh; run "key:p:ctrl;char:f;char:i;char:b;key:Return:-;char:#;key:s:ctrl"
check "رفتن به فایل (Ctrl+P)" 'head -1 "$TMP/proj/src/fibonacci.gh" | grep -q "^#fn"'

fresh; run "key:p:ctrl+shift;char:t;char:o;char:g;char:g;char:l;char:e;char:_;char:c;char:o;char:m;key:Return:-;key:s:ctrl"
check "فهرست فرمان‌ها (Ctrl+Shift+P)" '[ "$(head -1 "$TMP/proj/src/hello.gh")" = "test" ]'

fresh
for l in fa ar zh-CN ja ko hi th he ru; do
    GH_EVENTS="" "$BIN" run ide/main.gh "$TMP/proj" --lang $l --snapshot "$TMP/l.png" >/dev/null 2>&1 || rc=1
done
check "رسم با ۹ زبان نمونه (فارسی، عربی، چینی، ژاپنی، کره‌ای، هندی، تایلندی، عبری، روسی)" '[ $rc -eq 0 ]'

check "کامل بودن ۳۰ فایل ترجمه" '"$BIN" run language/tools/i18n_check.gh >/dev/null'
check "ساخت اکستنشن VS Code با غغنوس" '"$BIN" run extension/vscode/build.gh >"$TMP/vsix.log" 2>&1 && f="$(sed -n "s/^built: //p" "$TMP/vsix.log")" && [ -s "$f" ]'
# زمان کامپایل (درخواست صاحب پروژه): `run --time-file` بار اول «compiled <ms>» و بار دوم بی‌تغییر «cached <ms>» می‌نویسد؛ خروجی برنامه
# همان می‌ماند؛ محیط پس از F5 فایل زمانش را پاک می‌کند
printf 'print("t1")\n' > "$TMP/timed.gh"
o1="$(HOME="$TMP" "$BIN" --time-file "$TMP/t1.txt" run "$TMP/timed.gh" 2>&1)"
o2="$(HOME="$TMP" "$BIN" --time-file "$TMP/t2.txt" run "$TMP/timed.gh" 2>&1)"
check "زمان کامپایل: compiled سپس cached" '[ "$o1" = "t1" ] && [ "$o2" = "t1" ] && grep -qE "^compiled [0-9]+$" "$TMP/t1.txt" && grep -qE "^cached [0-9]+$" "$TMP/t2.txt"'
mkdir -p "$TMP/home"
HOME="$TMP/home" GH_EVENTS="key:F5:-" timeout 60 "$BIN" run ide/main.gh "$TMP/proj" --snapshot "$TMP/r.png" > /dev/null 2>&1
check "زمان کامپایل: محیط فایل زمان را پاک کرد" '[ -s "$TMP/r.png" ] && [ -z "$(ls "$TMP/home/.cache/ghoghnoos" 2>/dev/null | grep ide-run-time)" ]'

exit $rc

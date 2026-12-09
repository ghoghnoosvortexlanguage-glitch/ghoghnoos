#!/usr/bin/env bash
# زبان غغنوس — مجوز غغنوس (LICENSE). G408: هر چه کامپایلر می‌سازد — خودش، محیط توسعه و برنامهٔ کاربر — هیچ
# کتابخانهٔ پویا لازم ندارد، و ابزار زبان فایل پویا و غیر ELF را درست تشخیص می‌دهد.
set -u
cd "$(dirname "$0")/.."
BIN="bin/ghoghnoos"
rc=0
[ -x "$BIN" ] || { echo "FAIL  elf: $BIN ساخته نشده است (bash scripts/build.sh)"; exit 1; }

say_static() { # $1 = عنوان، $2 = مسیر
    got=$("$BIN" run language/tools/elf_deps.gh "$2" 2>&1)
    if [ "$got" != "static" ]; then echo "FAIL  elf: $1 وابستگی پویا دارد: $got"; rc=1; fi
}

say_static "کامپایلر" "$BIN"
[ -x bin/ghoghnoos-ide ] && say_static "محیط توسعه" bin/ghoghnoos-ide

TMP="$(mktemp -d)"
printf 'print("hi")\n' > "$TMP/h.gh"
if "$BIN" build --native-only "$TMP/h.gh" -o "$TMP/h" > /dev/null 2>&1 && [ -x "$TMP/h" ]; then
    say_static "برنامهٔ کاربر" "$TMP/h"
    out=$("$TMP/h" 2>&1)
    [ "$out" = "hi" ] || { echo "FAIL  elf: برنامهٔ ساخته‌شده «hi» نداد: $out"; rc=1; }
else
    echo "FAIL  elf: ساخت برنامهٔ نمونه شکست خورد"; rc=1
fi
rm -rf "$TMP"

got=$("$BIN" run language/tools/elf_deps.gh /bin/true 2>&1)
case "$got" in dynamic*) ;; *) echo "FAIL  elf: اجرایی پویا درست تشخیص داده نشد: $got"; rc=1;; esac
"$BIN" run language/tools/elf_deps.gh README.md > /dev/null 2>&1
code=$?
if [ "$code" -ne 2 ]; then echo "FAIL  elf: فایل غیر ELF باید کد ۲ بدهد، داد $code"; rc=1; fi
[ "$rc" -eq 0 ] && echo "PASS  elf: کامپایلر، محیط توسعه و برنامهٔ کاربر بی‌نیاز از کتابخانهٔ پویا؛ تشخیص پویا/غیر ELF درست"
exit "$rc"

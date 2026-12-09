#!/usr/bin/env bash
# زبان غغنوس — مجوز غغنوس (LICENSE). G408: اجراییِ ساخته‌شده هیچ کتابخانهٔ پویا لازم ندارد و ابزار زبان
# فایل پویا و غیر ELF را درست تشخیص می‌دهد.
set -u
cd "$(dirname "$0")/.."
BIN="bin/ghoghnoos"
rc=0
[ -x "$BIN" ] || { echo "FAIL  elf: $BIN ساخته نشده است (bash scripts/build.sh)"; exit 1; }
got=$("$BIN" run language/tools/elf_deps.gh "$BIN" 2>&1)
if [ "$got" != "static" ]; then echo "FAIL  elf: bin/ghoghnoos وابستگی پویا دارد: $got"; rc=1; fi
got=$("$BIN" run language/tools/elf_deps.gh /bin/true 2>&1)
case "$got" in dynamic*) ;; *) echo "FAIL  elf: اجرایی پویا درست تشخیص داده نشد: $got"; rc=1;; esac
"$BIN" run language/tools/elf_deps.gh README.md > /dev/null 2>&1
code=$?
if [ "$code" -ne 2 ]; then echo "FAIL  elf: فایل غیر ELF باید کد ۲ بدهد، داد $code"; rc=1; fi
[ "$rc" -eq 0 ] && echo "PASS  elf: اجرایی بی‌نیاز از کتابخانهٔ پویا و تشخیص درست پویا/غیر ELF"
exit "$rc"

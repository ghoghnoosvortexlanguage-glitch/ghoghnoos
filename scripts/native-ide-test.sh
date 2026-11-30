#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). محیط ققنوس (ide/main.qq) به‌صورت کد ماشین بومی در برابر مفسر:
# برای هر سناریوی رویداد و هر زبان رابط، تصویر، خروجی و پرونده‌های پروژه باید یکی باشند.
set -u
cd "$(dirname "$0")/.."
BIN="$PWD/bin/ghoghnoos"
TMP="$(mktemp -d)"
rc=0
# compile and run times differ between the two runs: shown as a fixed number here
export QQ_IDE_FIXED_MS=7
"$BIN" build --native-only ide/main.qq -o "$TMP/ghoghnoos-ide" > "$TMP/build.log" 2>&1 || { echo "FAIL  native ide: ساخت"; cat "$TMP/build.log"; exit 1; }
# کامپایلر کنار فایل اجرایی محیط پیدا می‌شود (بدون QQ_BIN)
ln -s "$BIN" "$TMP/ghoghnoos"
# `run` executes the environment from its cache, so the compiler is found by the documented
# fallback, ghoghnoos from PATH; give both modes the same one as production has.
export PATH="$TMP:$PATH"
one() { # events lang
    for m in i n; do
        rm -rf "$TMP/proj" "$TMP/set.txt"; mkdir -p "$TMP/proj/src"
        printf '# test\nprint("hello")\nlet x = 1\n' > "$TMP/proj/src/hello.qq"
        printf 'fn f(n: Int) -> Int:\n    return n * 2\n\nprint(f(21))\n' > "$TMP/proj/src/fibonacci.qq"
        if [ $m = i ]; then
            QQ_SETTINGS="$TMP/set.txt" QQ_EVENTS="$1" "$BIN" run ide/main.qq "$TMP/proj" --lang "$2" --snapshot "$TMP/$m.png" > "$TMP/$m.out" 2>&1
        else
            QQ_SETTINGS="$TMP/set.txt" QQ_EVENTS="$1" "$TMP/ghoghnoos-ide" "$TMP/proj" --lang "$2" --snapshot "$TMP/$m.png" > "$TMP/$m.out" 2>&1
        fi
        echo "rc=$?" >> "$TMP/$m.out"
        sed -i "s#$TMP/$m.png#S#g" "$TMP/$m.out"
        rm -rf "$TMP/files_$m"; cp -r "$TMP/proj" "$TMP/files_$m"; [ -f "$TMP/set.txt" ] && cp "$TMP/set.txt" "$TMP/files_$m/settings"
    done
    if cmp -s "$TMP/i.png" "$TMP/n.png" && cmp -s "$TMP/i.out" "$TMP/n.out" && diff -r "$TMP/files_i" "$TMP/files_n" > /dev/null; then
        echo "PASS  native ide [$1] $2"
    else
        echo "FAIL  native ide [$1] $2"; rc=1
    fi
}
for ev in "" "key:End:-;char:#;char:b;key:s:ctrl" "key:End:-;char:x;char:y;key:z:ctrl;key:s:ctrl" "key:Down:-;key:End:-;char:(;key:s:ctrl" \
          "key:/:ctrl;key:s:ctrl" "key:Down:-;key:Down:alt;key:s:ctrl" "key:n:ctrl" "key:p:ctrl+shift;char:l;char:a;char:n;char:g" \
          "key:b:ctrl+shift;key:f:ctrl+shift;char:p;char:r" "key:f5:-"; do
    one "$ev" en
done
for l in fa ar he hi ja ko; do one "" $l; done
rm -rf "$TMP"
exit $rc

#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE)
# آزمون ترجمه‌ی پیام‌های کامپایلر (۳۰ زبان) و حالت خروجی ماشینی.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
unset GH_LANG
rc=0
check() { if eval "$2"; then echo "PASS  i18n: $1"; else echo "FAIL  i18n: $1"; rc=1; fi; }
printf 'print(1 / 0)\n' > "$TMP/div.gh"

check "پیش‌فرض انگلیسی" '[ "$("$BIN" check language/tests/err/undefined.gh 2>&1)" = "error [line 1]: Variable «y» is not defined" ]'
check "فارسی با --lang fa" '[ "$("$BIN" --lang fa check language/tests/err/undefined.gh 2>&1)" = "خطا [خط 1]: متغیر «y» تعریف نشده است" ]'
check "متغیر محیطی GH_LANG" '[ "$(GH_LANG=de "$BIN" check language/tests/err/undefined.gh 2>&1)" = "Fehler [Zeile 1]: Die Variable «y» ist nicht definiert" ]'
check "ترجمه‌ی تودرتو (انتظار … بود)" '"$BIN" --lang fr check language/tests/err/missing_return.gh 2>&1 | grep -q "doit renvoyer une valeur Int"'
check "خروجی ماشینی --diag=lines" '[ "$("$BIN" --lang ja --diag=lines check language/tests/err/undefined.gh 2>&1)" = "error:1: 変数 «y» は定義されていません" ]'
check "خطای زمان اجرا (مفسر)" '[ "$("$BIN" --lang es run "$TMP/div.gh" 2>&1)" = "error en tiempo de ejecución [línea 1]: división por cero" ]'
"$BIN" --lang en build "$TMP/div.gh" -o "$TMP/div" >/dev/null 2>&1
check "خطای زمان اجرا در فایل اجرایی بومی (برابر مفسر)" '[ "$("$TMP/div" 2>&1)" = "runtime error [line 1]: division by zero" ]'
check "زبان ناشناخته رد می‌شود" '! "$BIN" --lang xx check language/tests/err/undefined.gh >/dev/null 2>&1'
check "آرگومان‌های برنامه دست نمی‌خورند" '[ "$(printf "print(arg(1))\n" > "$TMP/a.gh"; "$BIN" run "$TMP/a.gh" --lang)" = "--lang" ]'
ok=0
for c in en fa ar zh-CN zh-TW ja ko hi es fr de ru pt it tr ur id vi th pl uk nl sv el he cs ro hu az sw; do
    out="$("$BIN" --lang $c check language/tests/err/wrong_arg_count.gh 2>&1)"
    def="$("$BIN" check language/tests/err/wrong_arg_count.gh 2>&1)"
    [ -n "$out" ] || continue
    if [ "$c" = en ]; then
        [ "$out" = "$def" ] && ok=$((ok + 1))
    elif [ "$out" != "$def" ]; then
        ok=$((ok + 1))
    fi
done
check "هر ۳۰ زبان پیام ترجمه‌شده می‌دهند ($ok/30)" '[ $ok -eq 30 ]'
check "کامل بودن ۳۰ کاتالوگ پیام کامپایلر (همه‌ی کلیدها و جای‌نگهدارها)" '"$BIN" run language/tools/i18n_check.gh compiler >/dev/null'
check "پوشش: هر پیام کد منبع در کاتالوگ" '"$BIN" run language/tools/i18n_compiler_check.gh >/dev/null'
exit $rc

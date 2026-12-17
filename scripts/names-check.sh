#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE) — G313: هیچ نامی از زبان یا ابزار دیگر، نه در نام مسیرها و نه در متن‌ها.
# دامنه: نام مسیرها + متن دیده‌شدنی سایت (docs/site و صفحه‌های تولیدشده) + آموزش + README + CLAUDE +
#        همه‌ی docs/ + prompts/ + توضیحات و متن language/ (جز embedded.gh که ساخته می‌شود) + scripts/ +
#        ai/ + examples/ + ide/ + extension/.
# استثنا (فهرست مجاز): اعلان‌های مجوز/مالکیت شخص ثالث، دو فایل خودِ صاحب پروژه، خودِ دو بازبین،
#        و embedded.gh ساخته‌شده.
cd "$(dirname "$0")/.." || exit 2
rc=0
WORDS='Rust|Python|JavaScript|TypeScript|Golang|Java|C\+\+|C#|Lua|Ruby|Haskell|Kotlin|Swift|Zig|PHP|Perl|Node\.js|OCaml|Scala|Clojure|Elixir|Erlang|Dart|Julia|Nim|Crystal|Odin|Fortran|COBOL|Smalltalk|Scheme|Lisp|Prolog|Forth|Awk|Tcl|Solidity|WebAssembly|CoffeeScript|QML|Bootstrap|HTML|CSS|SQL|Next\.js|Nuxt|Django|Flask|Rails|Laravel|Spring|ASP\.NET|Express|Kubernetes|Docker|Terraform|Ansible|Helm|TensorFlow|PyTorch'
# ارجاع مستقیم یا غیرمستقیم به «C» (نه متغیر C_، نه C(n,k) ریاضی، نه واژه‌های اسپانیایی).
C_REFS='C[[:space:]]+(string|program|code|source|compiler)|(زبان|رشتهٔ|برنامهٔ|کد)[[:space:]]+C([^A-Za-z0-9]|$)'
NAMES="(^|[^A-Za-z0-9])($WORDS)([^A-Za-z0-9]|$)|($C_REFS)"
SITE_ROOT="${SITE_ROOT:-$(cd .. && pwd)}"

pass() { echo "PASS  names: $1"; }
fail() { echo "FAIL  names: $1"; rc=1; }

allowed() {
    case "$1" in
        LICENSE|NOTICE|TRADEMARK.md) return 0 ;;
        docs/legacy/*) return 0 ;;
        prompts/master/OWNER_LANGUAGE_LIST.txt|prompts/master/owner/*) return 0 ;;
        scripts/names-check.sh|scripts/tutorial-check.sh) return 0 ;;
        language/compiler/embedded.gh) return 0 ;;
    esac
    return 1
}

# ۱) نام پوشه یا فایل: هیچ فایل یا پوشه‌ای به نام زبان یا ابزار دیگر (bootstrap، html، css).
bad=$(git ls-files | grep -vE '^(_backup|bin)/' | grep -iE '(^|/)(bootstrap|html|css|site_css)(/|\.|$)')
if [ -n "$bad" ]; then
    fail "مسیر با نام زبان یا ابزار دیگر (bootstrap/html/css)"; printf '%s\n' "$bad" | sed -n 1,10p
else
    pass "نام پوشه‌ها و فایل‌ها فقط از خود ققنوس است"
fi

# ۲) متن‌ها.
files=(docs/site/*.txt docs/TUTORIAL.md README.md CLAUDE.md)
while IFS= read -r f; do
    allowed "$f" || files+=("$f")
done < <(git ls-files 'docs/*.md' 'prompts/*.md' 'prompts/*.txt' 'language/*.gh' 'language/**/*.gh' 'scripts/*.sh' 'ai/*.gh' 'examples/*.gh' 'ide/*.gh' 'ide/i18n/*.txt' 'extension/*.gh' 'extension/**/*.gh')
[ -d "$SITE_ROOT/public/ghoghnoos" ] && for f in "$SITE_ROOT"/public/ghoghnoos/*.html; do files+=("$f"); done
hits=$(grep -nE "$NAMES" "${files[@]}" 2>/dev/null)
if [ -n "$hits" ]; then
    n=$(printf '%s\n' "$hits" | wc -l)
    fail "$n جای نام زبان دیگر در متن"; printf '%s\n' "$hits" | sed -n 1,10p
else
    pass "متن سایت، آموزش، docs/، prompts/، language/، scripts/، ai/، examples/، ide/ و extension/ بی‌نام دیگران است (${#files[@]} فایل)"
fi

if [ "$rc" = 0 ]; then echo "همه‌چیز سبز است"; fi
exit "$rc"

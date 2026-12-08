#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE)
# G310: کتابخانهٔ gh.page — ساخت سند امن وب از داخل ققنوس.
#   ۱) همهٔ متن‌ها escape می‌شوند (& < > " ') و خروجی در دو موتور یکی است.
#   ۲) نام ویژگی فقط از فهرست مجاز؛ onerror و هر رویداد دیگر رد می‌شود.
#   ۳) نام تگ اجراپذیر (script/iframe/object/style/embed) رد می‌شود.
#   ۴) نشانی ناامن (javascript:) رد می‌شود.
#   ۵) نمونهٔ کد با < و & بی‌خطر در <pre><code> می‌نشیند.
cd "$(dirname "$0")/.." || exit 2
BIN=./bin/ghoghnoos
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
rc=0
pass() { echo "PASS  page: $1"; }
fail() { echo "FAIL  webdoc: $1"; rc=1; }

[ -x "$BIN" ] || { echo "FAIL  webdoc: bin/ghoghnoos ساخته نشده است (bash scripts/build.sh)"; exit 1; }

cat > "$T/esc.gh" <<'QQ'
import gh.page

print(esc("<b>a & b</b> \"x\" 'y'"))
print(el_text("h2", attr("class", "t"), "سلام <دنیا>"))
print(code_block("let x = 1 < 2", "lang-ghoghnoos"))
print(list([esc_text("یک"), esc_text("دو")], "items"))
print(link("/ghoghnoos/learn", "آموزش", "btn"))
QQ
want='&lt;b&gt;a &amp; b&lt;/b&gt; &quot;x&quot; &#39;y&#39;
<h2 class="t">سلام &lt;دنیا&gt;</h2>
<pre class="lang-ghoghnoos"><code>let x = 1 &lt; 2</code></pre>
<ul class="items"><li>یک</li><li>دو</li></ul>
<a href="/ghoghnoos/learn" class="btn">آموزش</a>'

if out="$("$BIN" run "$T/esc.gh" 2>&1)" && [ "$out" = "$want" ]; then
    pass "escape و ساخت عنصر (مفسر)"
else
    fail "escape (مفسر)"; echo "$out" | tail -5
fi

if "$BIN" build "$T/esc.gh" -o "$T/escbin" >/dev/null 2>&1 && [ "$("$T/escbin" 2>&1)" = "$want" ]; then
    pass "همان خروجی در کدساز بومی"
else
    fail "escape (بومی)"
fi

cat > "$T/attr.gh" <<'QQ'
import gh.page

fn bad() -> Str:
    return attr("onerror", "alert(1)")

print(bad())
QQ
if out="$("$BIN" run "$T/attr.gh" 2>&1)"; then
    fail "ویژگی رویدادی باید رد شود"; echo "$out"
else
    echo "$out" | grep -q 'نام ویژگی نامعتبر' && pass "ویژگی onerror رد می‌شود" || { fail "پیام ویژگی نامعتبر"; echo "$out"; }
fi

cat > "$T/tag.gh" <<'QQ'
import gh.page

fn bad() -> Str:
    return el_text("script", "", "alert(1)")

print(bad())
QQ
if out="$("$BIN" run "$T/tag.gh" 2>&1)"; then
    fail "تگ script باید رد شود"; echo "$out"
else
    echo "$out" | grep -q 'نام تگ نامعتبر' && pass "تگ script رد می‌شود" || { fail "پیام تگ نامعتبر"; echo "$out"; }
fi

cat > "$T/href.gh" <<'QQ'
import gh.page

fn bad() -> Str:
    return link("javascript:alert(1)", "کلیک", "b")

print(bad())
QQ
if out="$("$BIN" run "$T/href.gh" 2>&1)"; then
    fail "نشانی javascript: باید رد شود"; echo "$out"
else
    echo "$out" | grep -q 'نشانی ناامن' && pass "نشانی javascript: رد می‌شود" || { fail "پیام نشانی ناامن"; echo "$out"; }
fi

cat > "$T/data.gh" <<'QQ'
import gh.page

print(attr("data-x", "a\" onmouseover=\"x"))
print(attr("aria-label", "سلام"))
QQ
if out="$("$BIN" run "$T/data.gh" 2>&1)" && [ "$out" = ' data-x="a&quot; onmouseover=&quot;x"
 aria-label="سلام"' ]; then
    pass "مقدار ویژگی هم escape می‌شود و پیشوندهای data-/aria- مجازند"
else
    fail "escape مقدار ویژگی"; echo "$out"
fi

cat > "$T/doc.gh" <<'QQ'
import gh.page

print(document("سلام", "fa", "rtl", "", el("p", "", esc_text("x"))))
QQ
if out="$("$BIN" run "$T/doc.gh" 2>&1)" && echo "$out" | grep -q '<!doctype html>' && echo "$out" | grep -q 'dir="rtl"'; then
    pass "سند کامل وب با کدگذاری و جهت"
else
    fail "document"; echo "$out"
fi

exit "$rc"

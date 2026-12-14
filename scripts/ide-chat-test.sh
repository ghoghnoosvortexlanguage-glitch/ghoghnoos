#!/usr/bin/env bash
# GhOGhNOOS language — GhOGhNOOS license (LICENSE)
# آزمون گفتگوی سیمرغ در محیط ققنوس: یک سرور جانشین ققنوسی (language/tests/net/simorgh_mock.gh) به‌جای API سایت،
# و محیط بدون پنجره با رویدادهای اسکریپتی. گفتگو، حالت کد (فایل باز همراه درخواست)، تصویر (صف، پیگیری، دریافت و
# ذخیره در پوشه‌ی simorgh پروژه)، بی‌کلید (هیچ درخواستی نرود) و بی‌سرور (بدون گیر کردن).
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
TMP="$(mktemp -d)"
PORT=39431
PNG=language/tests/native_gfx/img/rgb.png
export GH_SETTINGS="$TMP/settings.txt"
export GH_CHAT_POLL_MS=50
# the online check is tested on its own below; the other tests count requests exactly
export GH_CHAT_ASSUME_ONLINE=1
# a voice conversation ends after this much silence (8 s for people)
export GH_VOICE_IDLE_MS=1000
rc=0
srv=""
cleanup() {
    if [ -n "$srv" ]; then
        case "$(ps -o stat= -p $srv 2>/dev/null)" in ""|Z*) ;; *) kill $srv ;; esac
        wait $srv 2>/dev/null
    fi
    rm -rf "$TMP"
}
trap cleanup EXIT
check() { if eval "$2"; then echo "PASS  ide chat: $1"; else echo "FAIL  ide chat: $1"; rc=1; fi; }
fresh() {
    rm -rf "$TMP/proj"; mkdir -p "$TMP/proj/src"
    printf 'fn double(n: Int) -> Int:\n    return n * 2\n' > "$TMP/proj/src/hello.gh"
}
mock() {
    : > "$TMP/log.txt"
    "$BIN" run language/tests/net/simorgh_mock.gh $PORT "$1" "$TMP/log.txt" "$PNG" > "$TMP/mock.out" 2>&1 &
    srv=$!
    for _ in $(seq 1 100); do grep -q ready "$TMP/mock.out" && break; sleep 0.1; done
}
ide() {
    GH_EVENTS="$1" GH_SIMORGH_URL="http://127.0.0.1:$PORT" timeout 60 "$BIN" run ide/main.gh "$TMP/proj" --lang fa --snapshot "$TMP/s.png" > "$TMP/ide.out" 2>&1
}
# kill nothing else: wait for the mock to finish by itself
mock_done() {
    for _ in $(seq 1 50); do case "$(ps -o stat= -p $srv 2>/dev/null)" in ""|Z*) break ;; esac; sleep 0.1; done
}

# ۱. گفتگو: Ctrl+Alt+I، نوشتن، Enter → یک درخواست chat/completions با پیام کاربر
fresh; mock 1
GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;char:س;char:ل;char:ا;char:م;key:Return:-"
mock_done
check "گفتگو: درخواست با پیام کاربر" 'grep -q "^POST /api/simorgh/v1/chat/completions" "$TMP/log.txt" && grep -q "\"role\":\"user\",\"content\":\"سلام\"" "$TMP/log.txt"'
check "گفتگو: تصویر محیط ساخته شد" '[ -s "$TMP/s.png" ] && grep -q "snapshot:" "$TMP/ide.out"'
# کد پاسخ مستقیم در فایل پروژه نوشته می‌شود (W-29) و متن قبلی در .ghoghnoos/history می‌ماند
check "کد پاسخ در فایل پروژه، با پشتیبان" '[ "$(cat "$TMP/proj/src/hello.gh")" = "print(\"from simorgh\")" ] && ls "$TMP/proj/.ghoghnoos/history/" | grep -q "^hello.gh\."'

# ۲. فایل باز همراه پیام سیستم می‌رود (بی‌دکمه: فایل باز = درخواست کد)
fresh; mock 1
GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;char:x;key:Return:-"
mock_done
check "کد: فایل باز همراه درخواست" 'grep -q "\"role\":\"system\"" "$TMP/log.txt" && grep -q "hello.gh" "$TMP/log.txt" && grep -q "return n \* 2" "$TMP/log.txt"'

# ۳. «عکس بساز»: صف ← در حال ساخت ← آماده ← دریافت از همان سرور و ذخیره در proj/simorgh
fresh; mock 4
GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;char:ع;char:ک;char:س;char: ;char:ب;char:س;char:ا;char:ز;key:Return:-"
mock_done
check "تصویر: چهار درخواست به ترتیب" '[ "$(grep -c "^POST /api/simorgh/v1/images/generations" "$TMP/log.txt")" = 1 ] && [ "$(grep -c "^GET /api/simorgh/v1/jobs/j1?t=tok" "$TMP/log.txt")" = 2 ] && grep -q "^GET /uploads/simorgh/pic.png" "$TMP/log.txt"'
check "تصویر: فایل ذخیره‌شده بایت‌به‌بایت برابر" 'cmp -s "$PNG" "$TMP/proj/ghoghnoos/pic.png"'

# ۴. بی‌کلید: هیچ درخواستی نمی‌رود (سرور تا مهلتش منتظر نمی‌ماند: یک درخواست بی‌کلید خودمان می‌فرستیم تا تمام شود)
fresh; mock 1
GH_SIMORGH_KEY= ide "key:i:alt+ctrl;char:a;key:Return:-"
check "بی‌کلید: درخواستی نرفت" '[ ! -s "$TMP/log.txt" ]'
"$BIN" run language/tests/net/client.gh $PORT > /dev/null 2>&1
mock_done
check "بی‌کلید: سرور جانشین پاسخ 401 داد" 'grep -q "^GET /plain" "$TMP/log.txt"'

# ۶. بررسی آنلاین بودن (W-28): اول GET /api/health، بعد عکس کاراکتر (این‌جا 404)، بعد پیام
fresh; mock 3
env -u GH_CHAT_ASSUME_ONLINE GH_SIMORGH_KEY=smk_test GH_EVENTS="key:i:alt+ctrl;char:a;key:Return:-" GH_SIMORGH_URL="http://127.0.0.1:$PORT" timeout 60 "$BIN" run ide/main.gh "$TMP/proj" --snapshot "$TMP/o.png" > "$TMP/ide.out" 2>&1
mock_done
check "آنلاین: health، کاراکتر، سپس پیام" '[ "$(grep -E "^(GET|POST) " "$TMP/log.txt" | head -3 | tr "\n" "|")" = "GET /api/health|GET /api/simorgh/avatar|POST /api/simorgh/v1/chat/completions|" ]'

# ۷. آفلاین: هیچ پیامی نمی‌رود و محیط گیر نمی‌کند
fresh
env -u GH_CHAT_ASSUME_ONLINE GH_SIMORGH_KEY=smk_test GH_EVENTS="key:i:alt+ctrl;char:a;key:Return:-" GH_SIMORGH_URL="http://127.0.0.1:1" timeout 60 "$BIN" run ide/main.gh "$TMP/proj" --snapshot "$TMP/f.png" > "$TMP/ide.out" 2>&1
check "آفلاین: تصویر ساخته شد، بدون گیر" '[ -s "$TMP/f.png" ]'

# ۸. صدا (G2908): میکروفون (Ctrl+Alt+M دو بار؛ به‌جای میکروفون یک WAV آزمون) ← گفتار به متن ← پرسش ← پاسخ (کد در
#    فایل) ← صدای سیمرغ فقط برای متن، بی‌کد. پخش در آزمون خاموش است (GH_AUDIO_OFF).
"$BIN" run language/tests/net/make_wav.gh "$TMP/mic.wav" 1000
"$BIN" run language/tests/net/make_wav.gh "$TMP/short.wav" 100
fresh; mock 3
GH_MIC_FILE="$TMP/mic.wav" GH_AUDIO_OFF=1 GH_SIMORGH_KEY=smk_test ide "key:m:alt+ctrl;key:m:alt+ctrl"
mock_done
check "صدا: گفتار به متن، پرسش، صدای پاسخ به ترتیب" '[ "$(grep -E "^(GET|POST) " "$TMP/log.txt" | tr "\n" "|")" = "POST /api/simorgh/asr?lang=fa|POST /api/simorgh/v1/chat/completions|POST /api/simorgh/tts|" ]'
check "صدا: فایل WAV کامل فرستاده شد" 'grep -q "^RIFF 32044$" "$TMP/log.txt"'
check "صدا: متن شنیده‌شده همان پرسش است" 'grep -q "\"role\":\"user\",\"content\":\"سلام سیمرغ\"" "$TMP/log.txt"'
check "صدا: سیمرغ متن را می‌خواند، نه کد را" 'grep -q "^{\"text\":\"سلام! این کد:\"}$" "$TMP/log.txt" && [ "$(cat "$TMP/proj/src/hello.gh")" = "print(\"from simorgh\")" ]'

# ۹. صدای خیلی کوتاه: هیچ درخواستی نمی‌رود (پیام «صدایی شنیده نشد»)
fresh; mock 1
GH_MIC_FILE="$TMP/short.wav" GH_AUDIO_OFF=1 GH_SIMORGH_KEY=smk_test ide "key:m:alt+ctrl;key:m:alt+ctrl"
check "صدای کوتاه: درخواستی نرفت" '[ ! -s "$TMP/log.txt" ] && [ -s "$TMP/s.png" ]'
"$BIN" run language/tests/net/client.gh $PORT > /dev/null 2>&1
mock_done

# ۱۱. گفتگوی پیوسته (G2909): یک بار زدن میکروفون؛ پایان جمله از سکوت (بی زدن دوم)؛ پس از سخن سیمرغ میکروفون خودش باز
#     می‌شود و جمله‌ی دوم هم می‌رود؛ وقتی دیگر چیزی گفته نشد، گفتگو تمام می‌شود
"$BIN" run language/tests/net/make_wav.gh "$TMP/s1.wav" 700 1600
"$BIN" run language/tests/net/make_wav.gh "$TMP/s2.wav" 900 1600
"$BIN" run language/tests/net/make_wav.gh "$TMP/quiet.wav" 0 2000
fresh; mock 6
GH_MIC_FILE="$TMP/s1.wav:$TMP/s2.wav" GH_AUDIO_OFF=1 GH_SIMORGH_KEY=smk_test ide "key:m:alt+ctrl"
mock_done
check "گفتگوی پیوسته: دو نوبت با یک بار زدن" '[ "$(grep -E "^(GET|POST) " "$TMP/log.txt" | tr "\n" "|")" = "POST /api/simorgh/asr?lang=fa|POST /api/simorgh/v1/chat/completions|POST /api/simorgh/tts|POST /api/simorgh/asr?lang=fa|POST /api/simorgh/v1/chat/completions|POST /api/simorgh/tts|" ]'
# پایان جمله با سکوت: فقط بخش گفته‌شده تا پایان جمله می‌رود، نه همه‌ی سکوت بعدش (۷۰۰ms صدا + ۱۲۰۰ms سکوت ≈ ۱۹۰۰ms ≈ ۶۰KB، نه ۷۲KB)
check "پایان جمله از سکوت: فقط تا پایان جمله" 'n=$(grep "^RIFF " "$TMP/log.txt" | head -1 | cut -d" " -f2); [ "$n" -gt 50000 ] && [ "$n" -lt 70000 ]'

# ۱۲. سکوت از ابتدا: گوش دادن پس از مهلت تمام می‌شود و درخواستی نمی‌رود
fresh; mock 1
GH_MIC_FILE="$TMP/quiet.wav" GH_AUDIO_OFF=1 GH_SIMORGH_KEY=smk_test ide "key:m:alt+ctrl"
check "سکوت: بدون درخواست" '[ ! -s "$TMP/log.txt" ] && [ -s "$TMP/s.png" ]'
"$BIN" run language/tests/net/client.gh $PORT > /dev/null 2>&1
mock_done

# ۱۳. فایل تازه فقط با «بله» ساخته می‌شود (G2906): پاسخ کد برای src/extra.gh که هنوز نیست ← پرسش؛ «بله» ← ساخته شد،
#     بی هیچ درخواست دیگری؛ «نه» ← ساخته نشد
NEWQ="char:N;char:E;char:W;char:F;char:I;char:L;char:E;key:Return:-"
fresh; mock 1
GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;$NEWQ;wait;char:ب;char:ل;char:ه;key:Return:-"
mock_done
check "فایل تازه: با «بله» ساخته شد" '[ "$(cat "$TMP/proj/src/extra.gh")" = "print(\"extra\")" ] && [ "$(grep -c "^POST " "$TMP/log.txt")" = 1 ]'
fresh; mock 1
GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;$NEWQ;key:Return:-"
mock_done
check "فایل تازه: بی پاسخ ساخته نمی‌شود" '[ ! -e "$TMP/proj/src/extra.gh" ]'
fresh; mock 1
GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;$NEWQ;wait;char:ن;char:ه;key:Return:-"
mock_done
check "فایل تازه: با «نه» ساخته نشد" '[ ! -e "$TMP/proj/src/extra.gh" ]'

# ۱۴. مسیر بیرون از پروژه (../ و مسیر مطلق) هرگز نوشته نمی‌شود، حتی با «بله»
rm -f /tmp/gh-outside-test.gh
fresh; mock 1
GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;char:O;char:U;char:T;char:S;char:I;char:D;char:E;key:Return:-;wait;char:ب;char:ل;char:ه;key:Return:-"
mock_done
check "بیرون از پروژه: نوشته نشد" '[ ! -e "$TMP/outside.gh" ] && [ ! -e /tmp/gh-outside-test.gh ]'

# ۱۰. پرسش تایپی پاسخ صوتی نمی‌گیرد (فقط پرسش صوتی)
fresh; mock 1
GH_AUDIO_OFF=1 GH_SIMORGH_KEY=smk_test ide "key:i:alt+ctrl;char:a;key:Return:-"
mock_done
check "پرسش تایپی: بدون درخواست صدا" '! grep -q "^POST /api/simorgh/tts" "$TMP/log.txt" && grep -q "^POST /api/simorgh/v1/chat/completions" "$TMP/log.txt"'

# ۵. بی‌سرور: محیط گیر نمی‌کند و تصویرش ساخته می‌شود
fresh; srv=""
start=$(date +%s)
GH_SIMORGH_KEY=smk_test GH_EVENTS="key:i:alt+ctrl;char:a;key:Return:-" GH_SIMORGH_URL="http://127.0.0.1:1" timeout 60 "$BIN" run ide/main.gh "$TMP/proj" --snapshot "$TMP/n.png" > "$TMP/ide.out" 2>&1
check "بی‌سرور: بدون گیر کردن" '[ -s "$TMP/n.png" ] && [ $(( $(date +%s) - start )) -lt 30 ]'

# ۱۵. دوربین زنده در گفتگو: دکمهٔ دوربین در ردیف ورودی، ۳۰px چپ‌تر از میکروفون است. بدون دستگاه، پیام «دوربین
#     روشن نشد» به گفتگو می‌رود و محیط گیر نمی‌کند. چهار نقطه برای دو عرض/ارتفاع رایج پنجرهٔ آزمون (1280×768 و 1280×800).
fresh; srv=""
start=$(date +%s)
GH_CAMERA=/dev/gh-no-camera GH_EVENTS="key:i:alt+ctrl;move:1181:698;down:1181:698:1;up:1181:698:0;move:925:698;down:925:698:1;up:925:698:0;move:1181:728;down:1181:728:1;up:1181:728:0;move:925:728;down:925:728:1;up:925:728:0;wait" timeout 60 "$BIN" run ide/main.gh "$TMP/proj" --lang fa --snapshot "$TMP/cam-a.png" > "$TMP/ide.out" 2>&1
GH_CAMERA=/dev/gh-no-camera GH_EVENTS="key:i:alt+ctrl;wait" timeout 60 "$BIN" run ide/main.gh "$TMP/proj" --lang fa --snapshot "$TMP/cam-b.png" > "$TMP/ide.out" 2>&1
check "دوربین: کلیک بدون دستگاه گیر نمی‌کند و تصویر می‌سازد" '[ -s "$TMP/cam-a.png" ] && [ $(( $(date +%s) - start )) -lt 40 ]'
check "دوربین: کلیک، گفتگو را عوض کرد" '! cmp -s "$TMP/cam-a.png" "$TMP/cam-b.png"'
check "دوربین: کلیدهای پیام و برچسب در همهٔ زبان‌ها" 'for f in ide/i18n/*.txt; do case "$f" in *languages.txt) continue;; esac; grep -q "^chat.cam_fail=" "$f" && grep -q "^chat.live=" "$f" || exit 1; done'
exit $rc

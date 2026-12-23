#!/usr/bin/env bash
# زبان ققنوس — مجوز ققنوس (LICENSE). آزمون چهار لایهٔ امنیتی S9/S10/S15/S18.
# هر آزمون هم با مفسر و هم با باینری بومی ساخته‌شده اجرا می‌شود؛ کمک‌های خطای صفحه
# و سندباکس هم به‌صورت برنامهٔ واقعی ساخته و از راه gh.biruni اجرا می‌شوند.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || { echo "کامپایلر ساخته نشده است"; exit 1; }
TMP="$(mktemp -d /tmp/gh-sec-XXXXXX)"
trap 'rm -rf "$TMP"' EXIT
rc=0

run_one() {
    local label="$1"
    shift
    local out r npass nfail last
    out=$("$@" 2>&1)
    r=$?
    npass=$(printf '%s\n' "$out" | grep -c '^PASS')
    nfail=$(printf '%s\n' "$out" | grep -c '^FAIL')
    last=$(printf '%s\n' "$out" | tail -1)
    if [ "$r" -eq 0 ] && [ "$nfail" -eq 0 ] && [ "$npass" -gt 0 ] && [ "$last" = "ALL PASS" ]; then
        echo "PASS  security: $label ($npass بررسی)"
    else
        echo "FAIL  security: $label (کد $r، $npass PASS، $nfail FAIL)"
        printf '%s\n' "$out" | grep '^FAIL' | head -12
        printf '%s\n' "$out" | tail -3
        rc=1
    fi
}

build_prog() {
    local src="$1" dst="$2"
    if ! "$BIN" build "$src" -o "$dst" > "$TMP/build.log" 2>&1; then
        echo "FAIL  security: ساخت $src"
        tail -5 "$TMP/build.log"
        rc=1
        return 1
    fi
    chmod +x "$dst"
}

cat > "$TMP/h_sandbox.gh" <<'GH'
# کمک سندباکس: سوکت، فرزند، و دو فایل بیرون پوشه‌های مجاز باید بسته باشند.
import gh.os_linux

unsafe:
    let s = __syscall(41, 2, 1, 0, 0, 0, 0)
    let f = __syscall(57, 0, 0, 0, 0, 0, 0)
    let h = __syscall(2, __ptr(cstr("/etc/hostname")), 0, 0, 0, 0, 0)
    let p = __syscall(2, __ptr(cstr("/proc/self/maps")), 0, 0, 0, 0, 0)
    print("S=" + str(s))
    print("F=" + str(f))
    print("H=" + str(h))
    print("P=" + str(p))
GH

cat > "$TMP/mh_fault.gh" <<'GH'
# کمک خطای صفحه: پس از ورود به محفظهٔ دوم، محفظهٔ نخست مهروموم است؛ دسترسی خام
# به آن باید با SIGSEGV بمیرد. arg(1) = r خواندن، w نوشتن.
import gh.mohafez

unsafe:
    let mode = arg(1)
    match mohafez_create(1):
        Ok(m1):
            match mohafez_create(1):
                Ok(m2):
                    match mohafez_enter(m1):
                        Ok(a):
                            match mohafez_enter(m2):
                                Ok(b):
                                    let addr = mohafez_address(m1)
                                    if mode == "w":
                                        __poke(addr, 7)
                                    else:
                                        print(str(__peek(addr)))
                                    print("NOT REACHED")
                                Err(e):
                                    print("SETUP FAIL 2")
                        Err(e):
                            print("SETUP FAIL 1")
                Err(e):
                    print("SETUP FAIL 0")
        Err(e):
            print("SETUP FAIL 0")
GH

cat > "$TMP/biruni_test.gh" <<'GH'
import gh.biruni
import gh.blake3
import gh.crypto
import gh.os_linux

global failures = 0
fn check(name: Str, ok: Bool):
    if ok:
        print("PASS", name)
    else:
        print("FAIL", name)
        failures += 1

unsafe fn test_sandbox_helpers(root: Str):
    let ro = [root, "/usr", "/bin", "/lib", "/lib64"]
    let helper = join_path(root, "h_sandbox")
    match biruni_run_checked(helper, [], "", ro, [], 4096, 5000):
        Ok(o):
            check("helper ran sandboxed", o.code == 0 and contains(o.output, "S=-1") and contains(o.output, "F=-1") and contains(o.output, "H=-1") and contains(o.output, "P=-1"))
        Err(e):
            check("helper ran sandboxed", false)
    match biruni_run_checked(helper, [], "", ["/usr", "/bin", "/lib", "/lib64"], [], 4096, 5000):
        Ok(o):
            check("helper outside ro denied", o.code == 127)
        Err(e):
            check("helper outside ro denied", false)
    let fault = join_path(root, "mh_fault")
    match biruni_run_checked(fault, ["r"], "", ro, [], 4096, 5000):
        Ok(o):
            check("raw read sealed faults", o.signal == 11 and not contains(o.output, "NOT REACHED"))
        Err(e):
            check("raw read sealed faults", false)
    match biruni_run_checked(fault, ["w"], "", ro, [], 4096, 5000):
        Ok(o):
            check("raw write sealed faults", o.signal == 11 and not contains(o.output, "NOT REACHED"))
        Err(e):
            check("raw write sealed faults", false)

unsafe fn test_biruni(root: Str):
    let ro = [root, "/usr", "/bin", "/lib", "/lib64"]
    check("limits sane", biruni_limits()[0] == 64 and biruni_limits()[4] == 60000)
    match biruni_run("/bin/echo", ["hello", "world"], "", 4096, 5000):
        Ok(o):
            check("echo ok and digest", o.code == 0 and o.signal == 0 and contains(o.output, "hello world") and not o.timed_out and not o.truncated and biruni_digest_matches(o, hex_encode(blake3(text_bytes(o.output)))))
        Err(e):
            check("echo ok and digest", false)
    match biruni_run("/bin/cat", ["/etc/passwd"], "", 4096, 5000):
        Ok(o):
            check("etc/passwd blocked", o.code != 0 and not contains(o.output, "root:"))
        Err(e):
            check("etc/passwd blocked", false)
    match biruni_run("/bin/sleep", ["10"], "", 4096, 300):
        Ok(o):
            check("timeout kills with 9", o.timed_out and o.signal == 9)
        Err(e):
            check("timeout kills with 9", false)
    match biruni_run("/bin/cat", [], repeat("y", 5000), 100, 5000):
        Ok(o):
            check("output truncated", o.truncated and bytes_len(bytes(o.output)) == 100)
        Err(e):
            check("output truncated", false)
    var oversize = false
    match biruni_run("/bin/cat", [], repeat("y", 1048576) + "z", 100, 5000):
        Ok(o):
            oversize = false
        Err(e):
            oversize = true
    check("oversize input rejected", oversize)
    var rel_err = false
    match biruni_run_checked("bin/echo", [], "", ro, [], 100, 100):
        Ok(o):
            rel_err = false
        Err(e):
            rel_err = true
    check("relative program rejected", rel_err)
    var dd_err = false
    match biruni_run_checked("/bin/../bin/echo", [], "", ro, [], 100, 100):
        Ok(o):
            dd_err = false
        Err(e):
            dd_err = true
    check("dotdot program rejected", dd_err)
    var arg_err = false
    match biruni_run_checked("/bin/echo", [repeat("a", 4097)], "", ro, [], 100, 100):
        Ok(o):
            arg_err = false
        Err(e):
            arg_err = true
    check("oversize arg rejected", arg_err)
    var dir_err = false
    match biruni_run_checked("/bin/echo", [], "", ["/no-such-dir"], [], 100, 100):
        Ok(o):
            dir_err = false
        Err(e):
            dir_err = true
    check("bad ro dir rejected", dir_err)
    var lim_err = false
    match biruni_run_checked("/bin/echo", [], "", ro, [], 0, 100):
        Ok(o):
            lim_err = false
        Err(e):
            lim_err = true
    check("bad max_out rejected", lim_err)
    test_sandbox_helpers(root)

unsafe:
    let root = arg(1)
    if root == "":
        print("FAIL missing root")
        exit_now(1)
    test_biruni(root)

if failures == 0:
    print("ALL PASS")
else:
    print("FAILURES", failures)
    unsafe:
        exit_now(1)
GH

cat > "$TMP/mohafez_test.gh" <<'GH'
import gh.mohafez
import gh.biruni
import gh.os_linux

global failures = 0
fn check(name: Str, ok: Bool):
    if ok:
        print("PASS", name)
    else:
        print("FAIL", name)
        failures += 1

unsafe fn test_second(m1: Mohafez, m2: Mohafez, root: Str):
    match mohafez_enter(m2):
        Ok(b):
            check("switch compartment", b and mohafez_active() == m2.id and not mohafez_is_active(m1))
        Err(e):
            check("switch compartment", false)
    match mohafez_put(m2, 0, 7):
        Ok(b):
            match mohafez_get(m2, 0):
                Ok(v):
                    check("m2 value is 7", v == 7)
                Err(e):
                    check("m2 value is 7", false)
        Err(e):
            check("m2 value is 7", false)
    match mohafez_leave(m2):
        Ok(b):
            check("leave clears active", b and mohafez_active() == -1)
        Err(e):
            check("leave clears active", false)
    var put_err = false
    match mohafez_put(m2, 0, 9):
        Ok(b):
            put_err = false
        Err(e):
            put_err = true
    check("put after leave rejected", put_err)
    match mohafez_enter(m2):
        Ok(b):
            var destroy_active = false
            match mohafez_destroy(m2):
                Ok(x):
                    destroy_active = false
                Err(e):
                    destroy_active = true
            check("destroy active rejected", destroy_active)
        Err(e):
            check("destroy active rejected", false)
    match mohafez_leave(m2):
        Ok(b):
            var d2 = false
            match mohafez_destroy(m2):
                Ok(x):
                    d2 = true
                Err(e):
                    d2 = false
            check("destroy m2", d2)
        Err(e):
            check("destroy m2", false)
    var d1 = false
    match mohafez_destroy(m1):
        Ok(x):
            d1 = true
        Err(e):
            d1 = false
    check("destroy m1", d1)
    let ro = [root, "/usr", "/bin", "/lib", "/lib64"]
    let fault = join_path(root, "mh_fault")
    match biruni_run_checked(fault, ["r"], "", ro, [], 4096, 5000):
        Ok(o):
            check("sealed read SIGSEGV", o.signal == 11 and not contains(o.output, "NOT REACHED"))
        Err(e):
            check("sealed read SIGSEGV", false)
    match biruni_run_checked(fault, ["w"], "", ro, [], 4096, 5000):
        Ok(o):
            check("sealed write SIGSEGV", o.signal == 11 and not contains(o.output, "NOT REACHED"))
        Err(e):
            check("sealed write SIGSEGV", false)

unsafe fn test_mohafez(root: Str):
    check("page size 4096", mohafez_page_size() == 4096)
    match mohafez_create(2):
        Ok(m1):
            check("created and sealed", mohafez_count() >= 1 and not mohafez_is_active(m1))
            var put_err = false
            match mohafez_put(m1, 0, 5):
                Ok(b):
                    put_err = false
                Err(e):
                    put_err = true
            check("put before enter rejected", put_err)
            match mohafez_enter(m1):
                Ok(b):
                    check("enter m1", b and mohafez_is_active(m1))
                Err(e):
                    check("enter m1", false)
            match mohafez_put(m1, 0, 42):
                Ok(b):
                    match mohafez_get(m1, 0):
                        Ok(v):
                            check("put/get 42", v == 42)
                        Err(e):
                            check("put/get 42", false)
                Err(e):
                    check("put/get 42", false)
            var mis_err = false
            match mohafez_put(m1, 1, 1):
                Ok(b):
                    mis_err = false
                Err(e):
                    mis_err = true
            check("misaligned rejected", mis_err)
            var range_err = false
            match mohafez_put(m1, 8192, 1):
                Ok(b):
                    range_err = false
                Err(e):
                    range_err = true
            check("out of range rejected", range_err)
            let txt = "سلام ققنوس"
            match mohafez_put_text(m1, 64, txt):
                Ok(b):
                    match mohafez_get_bytes(m1, 64, bytes_len(bytes(txt))):
                        Ok(bs):
                            check("persian text roundtrip", bytes_from(bs) == txt)
                        Err(e):
                            check("persian text roundtrip", false)
                Err(e):
                    check("persian text roundtrip", false)
            match mohafez_zero(m1):
                Ok(b):
                    match mohafez_get(m1, 0):
                        Ok(v):
                            check("zero wipes", v == 0)
                        Err(e):
                            check("zero wipes", false)
                Err(e):
                    check("zero wipes", false)
            match mohafez_create(1):
                Ok(m2):
                    test_second(m1, m2, root)
                Err(e):
                    check("create m2", false)
        Err(e):
            check("created and sealed", false)

unsafe:
    let root = arg(1)
    if root == "":
        print("FAIL missing root")
        exit_now(1)
    test_mohafez(root)

if failures == 0:
    print("ALL PASS")
else:
    print("FAILURES", failures)
    unsafe:
        exit_now(1)
GH

cat > "$TMP/aman_test.gh" <<'GH'
import gh.aman
import gh.blake3
import gh.crypto
import gh.os_linux

global failures = 0
fn check(name: Str, ok: Bool):
    if ok:
        print("PASS", name)
    else:
        print("FAIL", name)
        failures += 1

unsafe fn test_aman():
    let tag = str(getpid())
    let n1 = "aman-one-" + tag
    let n2 = "aman-two-" + tag
    let s1 = "راز-یک"
    let s2 = "راز-دو"
    let s3 = "راز-سه"
    let s4 = "راز-چهار"
    match aman_store(n1, s1):
        Ok(k):
            check("verify stored secret", aman_verify(k, s1) and not aman_verify(k, s2))
            match aman_load(k):
                Ok(v):
                    check("load returns secret", v == s1)
                Err(e):
                    check("load returns secret", false)
            match aman_fingerprint(k):
                Ok(fp):
                    check("fingerprint is blake3", fp == hex_encode(blake3(text_bytes(s1))))
                Err(e):
                    check("fingerprint is blake3", false)
            match aman_store(n1, s2):
                Ok(k2):
                    check("same name updates same key", k2.id == k.id and aman_verify(k, s2) and not aman_verify(k, s1))
                Err(e):
                    check("same name updates same key", false)
            match aman_rotate(k, s3):
                Ok(b):
                    check("rotate replaces secret", b and aman_verify(k, s3) and not aman_verify(k, s2))
                Err(e):
                    check("rotate replaces secret", false)
            match aman_store(n2, s4):
                Ok(k2):
                    let cp = fork_child()
                    if cp == 0:
                        if aman_verify(k2, s4):
                            exit_now(43)
                        exit_now(42)
                    let w = wait_child(cp)
                    check("fork child cannot read key", w[0] == 42)
                    match aman_revoke(k):
                        Ok(b):
                            check("revoke hides key", b and not aman_verify(k, s3))
                        Err(e):
                            check("revoke hides key", false)
                    match aman_unlink(k2):
                        Ok(b):
                            check("unlink removes key", b and not aman_verify(k2, s4))
                        Err(e):
                            check("unlink removes key", false)
                Err(e):
                    check("second store", false)
        Err(e):
            check("verify stored secret", false)
    check("hw backend list is honest", len(aman_hw_backends()) == 0 and not aman_hw_available())
    var seal_err = false
    match aman_seal_hardware("aman-hw", "راز"):
        Ok(x):
            seal_err = false
        Err(e):
            seal_err = true
    check("hardware seal refuses explicitly", seal_err)

unsafe:
    test_aman()

if failures == 0:
    print("ALL PASS")
else:
    print("FAILURES", failures)
    unsafe:
        exit_now(1)
GH

cat > "$TMP/aghaz_test.gh" <<'GH'
import gh.aghaz
import gh.ed25519

global failures = 0
fn check(name: Str, ok: Bool):
    if ok:
        print("PASS", name)
    else:
        print("FAIL", name)
        failures += 1

fn verify_err(pub: [Int], c: AghazChain, m: Int) -> Bool:
    match aghaz_verify(pub, c, m):
        Ok(p):
            return false
        Err(e):
            return true

fn sign_err(seed: [Int], stages: [Str], v: Int) -> Bool:
    match aghaz_sign_chain(seed, stages, v):
        Ok(c):
            return false
        Err(e):
            return true

fn zero64() -> [Int]:
    var z: [Int] = []
    var i = 0
    while i < 64:
        z.push(0)
        i = i + 1
    return z

unsafe fn test_aghaz():
    var seed: [Int] = []
    var i = 1
    while i <= 32:
        seed.push(i)
        i = i + 1
    var seed2: [Int] = []
    var j = 33
    while j <= 64:
        seed2.push(j)
        j = j + 1
    let pub = ed_public_key(seed)
    let pub2 = ed_public_key(seed2)
    let stages = ["هسته", "آغازگر", "سرویس"]
    check("bad seed rejected", sign_err([1, 2, 3], stages, 1))
    check("bad version rejected", sign_err(seed, stages, 0))
    check("empty stages rejected", sign_err(seed, [], 1))
    match aghaz_sign_chain(seed, stages, 3):
        Ok(c):
            check("chain count 3", aghaz_count(c) == 3)
            check("pcr matches expected", c.pcr == aghaz_expected_pcr(stages))
            match aghaz_verify(pub, c, 3):
                Ok(p):
                    check("verify ok returns pcr", p == c.pcr)
                Err(e):
                    check("verify ok returns pcr", false)
            let stag2 = ["هسته", "آغازگر!", "سرویس"]
            check("tampered stage rejected", verify_err(pub, AghazChain(stag2, c.hashes, c.sigs, c.pcr, c.version), 3))
            var hb: [Str] = []
            for h in c.hashes:
                hb.push(h)
            hb[1] = repeat("0", 64)
            check("tampered hash rejected", verify_err(pub, AghazChain(c.stages, hb, c.sigs, c.pcr, c.version), 3))
            var sb: [[Int]] = []
            for s in c.sigs:
                sb.push(s)
            sb[0] = zero64()
            check("tampered signature rejected", verify_err(pub, AghazChain(c.stages, c.hashes, sb, c.pcr, c.version), 3))
            let rev = ["سرویس", "آغازگر", "هسته"]
            check("reordered stages rejected", verify_err(pub, AghazChain(rev, c.hashes, c.sigs, c.pcr, c.version), 3))
            let short = ["هسته", "آغازگر"]
            check("dropped stage rejected", verify_err(pub, AghazChain(short, c.hashes, c.sigs, c.pcr, c.version), 3))
            let more = ["هسته", "آغازگر", "سرویس", "اضافه"]
            check("appended stage rejected", verify_err(pub, AghazChain(more, c.hashes, c.sigs, c.pcr, c.version), 3))
            check("wrong pcr rejected", verify_err(pub, AghazChain(c.stages, c.hashes, c.sigs, repeat("0", 64), c.version), 3))
            check("version rollback rejected", verify_err(pub, c, 4))
            check("wrong key rejected", verify_err(pub2, c, 3))
            var tpm_err = false
            match aghaz_tpm_extend(c):
                Ok(x):
                    tpm_err = false
                Err(e):
                    tpm_err = true
            check("tpm extend refuses without device", tpm_err)
        Err(e):
            check("chain count 3", false)

unsafe:
    test_aghaz()

if failures == 0:
    print("ALL PASS")
else:
    print("FAILURES", failures)
    unsafe:
        exit_now(1)
GH

for h in h_sandbox mh_fault; do
    build_prog "$TMP/$h.gh" "$TMP/$h" || exit 1
done

for t in biruni mohafez aman aghaz; do
    run_one "$t (مفسر)" "$BIN" run "$TMP/${t}_test.gh" "$TMP"
    if build_prog "$TMP/${t}_test.gh" "$TMP/${t}_bin"; then
        run_one "$t (باینری)" "$TMP/${t}_bin" "$TMP"
    fi
done

exit $rc

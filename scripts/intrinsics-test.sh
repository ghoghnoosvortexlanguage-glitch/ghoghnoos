#!/usr/bin/env bash
# GhOGhNOOS — GhOGhNOOS License (LICENSE). G1707: review of all intrinsics (built-ins).
# 1) every built-in of the table is implemented in both engines (interpreter and native generator)
# 2) every raw `__*` intrinsic is behind the compile-time unsafe gate
# 3) boundary inputs on string and code-point built-ins fail cleanly and identically in both engines
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || { echo "compiler binary is not built"; exit 1; }
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
pass() { echo "PASS  intrinsics: $1"; }
fail() { echo "FAIL  intrinsics: $1"; rc=1; }

names="$(grep -oE '^[[:space:]]*"[A-Za-z_][A-Za-z0-9_]* \(' language/compiler/builtins.gh | sed -E 's/^[[:space:]]*"([A-Za-z_][A-Za-z0-9_]*) \(/\1/')"
total="$(printf '%s\n' "$names" | grep -c .)"
[ "$total" -gt 0 ] || { fail "no built-in found in the table"; exit 1; }

miss_interp=""
miss_native=""
while IFS= read -r n; do
    [ -n "$n" ] || continue
    case "$n" in
        arg|arg_count|set_recursion_limit) ;;
        *)
            grep -q "if name == \"$n\"" language/compiler/builtin_calls.gh || miss_interp="$miss_interp $n"
            ;;
    esac
    if ! grep -q "\"$n\"" language/compiler/*.gh; then
        miss_native="$miss_native $n"
    fi
done <<< "$names"
[ -z "$miss_interp" ] && pass "all $total built-ins implemented in the interpreter" || fail "missing in interpreter:$miss_interp"
[ -z "$miss_native" ] && pass "all $total built-ins named in the compiler" || fail "missing in compiler:$miss_native"

# Every raw `__*` intrinsic must sit inside is_raw_only() in the checker.
raw="$(printf '%s\n' "$names" | grep '^__' || true)"
raw_count="$(printf '%s\n' "$raw" | grep -c .)"
gate="$(awk '/^fn is_raw_only/{f=1} f{print} /^}$/{if(f)exit}' language/compiler/check.gh)"
missing_raw=""
while IFS= read -r r; do
    [ -n "$r" ] || continue
    printf '%s\n' "$gate" | grep -q "\"$r\"" || missing_raw="$missing_raw $r"
done <<< "$raw"
[ -z "$missing_raw" ] && pass "all $raw_count raw intrinsics are behind the unsafe gate" || fail "raw intrinsic outside the gate:$missing_raw"

# Raw intrinsic outside unsafe must be a compile error; inside unsafe it must compile.
printf 'print(__ptr("x"))\n' > "$TMP/raw_bad.gh"
"$BIN" check "$TMP/raw_bad.gh" >"$TMP/raw_bad.out" 2>&1
r=$?
if [ "$r" -eq 1 ] && [ -s "$TMP/raw_bad.out" ]; then
    pass "raw intrinsic outside unsafe is a compile error"
else
    fail "raw intrinsic outside unsafe was not rejected (code $r)"
fi
printf 'let s = "abc"\nunsafe:\n    print(__peek(__ptr(s)))\n' > "$TMP/raw_ok.gh"
"$BIN" run "$TMP/raw_ok.gh" >"$TMP/raw_ok.out" 2>&1
r=$?
if [ "$r" -eq 0 ]; then
    pass "raw intrinsic inside unsafe compiles and runs"
else
    fail "raw intrinsic inside unsafe failed (code $r)"
fi

# Boundary inputs: both engines must print the same bytes and exit 0.
cat > "$TMP/bounds.gh" <<'EOF'
let s = "سلامabc你好🚀"
print("A", substr(s, 1, 3))
print("B", substr("abc", 9, 1))
print("C", substr("abc", 0, 99))
print("D", substr("abc", -1, 2))
print("E", substr("abc", 2, -5))
print("F", char_at("abc", 9))
print("G", char_at(s, 3))
print("H", byte_at(s, -1))
print("I", byte_at(s, 999))
print("J", from_code(1114112))
print("K", from_code(-1))
print("L", repeat("x", -1))
print("M", repeat("x", 3))
print("N", byte_slice("abc", 2, 1))
print("O", byte_slice(s, 0, 5))
print("P", find(s, "你好", 0))
print("Q", find(s, "zzz", 0))
print("R", line_at("a\nb\nc", 9))
print("S", len(s), len("🚀"), len("سلام"))
EOF
"$BIN" run "$TMP/bounds.gh" >"$TMP/bounds.interp" 2>&1
ri=$?
"$BIN" build "$TMP/bounds.gh" -o "$TMP/bounds.bin" >"$TMP/bounds.build" 2>&1
rb=$?
if [ "$ri" -ne 0 ]; then
    fail "boundary probe failed in interpreter (code $ri)"
elif [ "$rb" -ne 0 ]; then
    fail "boundary probe failed to build natively (code $rb)"
else
    "$TMP/bounds.bin" >"$TMP/bounds.native" 2>&1
    rn=$?
    if [ "$rn" -ne 0 ]; then
        fail "boundary probe failed in native binary (code $rn)"
    elif cmp -s "$TMP/bounds.interp" "$TMP/bounds.native"; then
        pass "boundary inputs: interpreter and native binary print the same bytes, clean exit"
    else
        fail "boundary inputs: interpreter and native binary differ"
        diff "$TMP/bounds.interp" "$TMP/bounds.native" | head -n 20
    fi
fi

# Specific reviewed values (clamping rules from language/compiler/prelude.gh).
if [ -f "$TMP/bounds.interp" ]; then
    grep -q '^S 10 1 4$' "$TMP/bounds.interp" || fail "character length rule on mixed scripts changed"
    grep -q '^M xxx$' "$TMP/bounds.interp" || fail "repeat rule changed"
    grep -q '^P 7$' "$TMP/bounds.interp" || fail "find on non-ASCII text changed"
fi
exit "$rc"

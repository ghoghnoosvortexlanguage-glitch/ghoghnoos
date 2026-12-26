#!/usr/bin/env bash
# GhOGhNOOS — GhOGhNOOS License (LICENSE). G1705: continuous deterministic fuzzer.
# Part 1: generated valid programs must print the same in interpreter and native binary.
# Part 2: mutated source inputs must get a clean answer from the compiler; no crash, no hang.
set -u
cd "$(dirname "$0")/.."
BIN=./bin/ghoghnoos
[ -x "$BIN" ] || { echo "compiler binary is not built"; exit 1; }
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
rc=0
pass() { echo "PASS  fuzz: $1"; }
fail() { echo "FAIL  fuzz: $1"; rc=1; }

# --- Part 1: random valid programs, interpreter against native binary ---
mkdir -p "$TMP/p"
awk 'BEGIN {
    srand(1705)
    for (n = 0; n < 50; n++) {
        a = int(rand() * 2000) - 1000
        b = int(rand() * 41) - 20
        d = int(rand() * 9) + 1
        w = (n % 7) + 1
        file = ARGV[1] "/p" n ".gh"
        printf "let a = %d\nlet b = %d\nprint(a + b * 3 - 5)\nprint(a / %d)\nprint(a %% %d)\nif a > b:\n    print(\"gt\")\nelse:\n    print(\"le\")\nvar s = 0\nvar i = 0\nwhile i < %d:\n    s = s + i * b\n    i = i + 1\nprint(s)\n", a, b, d, d, w > file
        close(file)
    }
}' "$TMP/p"
same=0
diffn=0
skipped=0
for f in "$TMP/p"/p*.gh; do
    nm="$(basename "$f" .gh)"
    i_out="$("$BIN" run "$f" 2>&1)"
    i_rc=$?
    "$BIN" build "$f" -o "$TMP/p/$nm.bin" >"$TMP/p/$nm.log" 2>&1
    b_rc=$?
    if [ "$b_rc" -eq 3 ]; then
        skipped=$((skipped + 1))
        continue
    fi
    if [ "$b_rc" -ne 0 ]; then
        fail "native build failed for $nm (code $b_rc)"
        diffn=$((diffn + 1))
        continue
    fi
    n_out="$("$TMP/p/$nm.bin" 2>&1)"
    n_rc=$?
    if [ "$i_out" = "$n_out" ] && [ "$i_rc" -eq "$n_rc" ]; then
        same=$((same + 1))
    else
        fail "interpreter and native binary differ on $nm (codes $i_rc/$n_rc)"
        diffn=$((diffn + 1))
    fi
done
[ "$diffn" -eq 0 ] && [ "$same" -gt 0 ] && pass "random programs: $same same, $skipped skipped, 0 different"

# --- Part 2: mutated source inputs, compiler must answer 0 or 1 ---
mkdir -p "$TMP/m"
SEEDS=()
for f in language/tests/ok/*.gh; do
    [ -e "$f" ] || continue
    if [ "$(wc -c < "$f")" -lt 900 ]; then
        SEEDS+=("$f")
    fi
    [ "${#SEEDS[@]}" -ge 4 ] && break
done
if [ "${#SEEDS[@]}" -eq 0 ]; then
    fail "no seed file for mutated inputs"
else
    total=200
    n=0
    while [ "$n" -lt "$total" ]; do
        seed="${SEEDS[$((n % ${#SEEDS[@]}))]}"
        awk -v seedfile="$seed" -v seedval="$((1706 + n))" 'BEGIN {
            srand(seedval)
            tok[1] = "("; tok[2] = ")"; tok[3] = "{"; tok[4] = "}"; tok[5] = "\""
            tok[6] = "\\"; tok[7] = "0x"; tok[8] = "let "; tok[9] = "fn "; tok[10] = "::"
            tok[11] = "«"; tok[12] = "🚀"; tok[13] = "\n"; tok[14] = ":"; tok[15] = ","
            tok[16] = "]"; tok[17] = "["; tok[18] = "1e999"; tok[19] = "-"; tok[20] = "@"
            tok[21] = "\001"; tok[22] = "if "; tok[23] = "else:"; tok[24] = "return "
            lines = 0
            while ((getline line < seedfile) > 0) {
                lines++
                a[lines] = line
            }
            close(seedfile)
            cut = int(rand() * (lines + 1)) + 1
            for (j = 1; j <= cut && j <= lines; j++) print a[j]
            k = int(rand() * 12) + 1
            for (j = 0; j < k; j++) printf "%s", tok[int(rand() * 24) + 1]
            printf "\n"
        }' > "$TMP/m/m$n.gh"
        n=$((n + 1))
    done
    ok0=0
    ok1=0
    bad=0
    for f in "$TMP/m"/m*.gh; do
        timeout 5 "$BIN" check "$f" >"$TMP/m.out" 2>&1
        r=$?
        if [ "$r" -eq 0 ]; then
            ok0=$((ok0 + 1))
        elif [ "$r" -eq 1 ] && [ -s "$TMP/m.out" ]; then
            ok1=$((ok1 + 1))
        else
            bad=$((bad + 1))
            echo "  bad mutant $(basename "$f"): code $r"
            head -c 200 "$TMP/m.out"
            echo
        fi
    done
    if [ "$bad" -eq 0 ] && [ $((ok0 + ok1)) -eq "$total" ]; then
        pass "mutated inputs: $total inputs, only 0 ($ok0) or 1 ($ok1), no crash or hang"
    else
        fail "mutated inputs: $bad bad of $total"
    fi
fi
exit "$rc"

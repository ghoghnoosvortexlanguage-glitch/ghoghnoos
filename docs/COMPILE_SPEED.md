# Compile speed (R-084, D-026)

**Problem:** a few seconds in a small project becomes minutes and hours in a large one. So the goal is not just «a fast compiler» but
**a rebuild cost proportional to the size of the change**, not to the size of the project.

## Measurable goals (not claims yet)
| Criterion | Goal |
|---|---|
| Front end (lex + parse + type check) | more than 1 million lines per second per core |
| Full native debug build | more than 500 thousand lines per second per core, scaling with the number of cores |
| Incremental rebuild after changing one function in a 1-million-line project | under 100 milliseconds |
| Full build of 1 million lines (debug, 8 cores) | under 3 seconds |
| Release build | multi-stage: a fast level roughly as fast as debug; the full level in the background |
**Superiority over other languages is claimed only when it is proven with a reproducible benchmark (a similar program, the same machine).**

## Techniques
1. **Data-oriented structure:** AST and IR as flat arrays with a `u32` index in an arena; strings interned; no separate allocation per node.
2. **Byte-oriented UTF-8 lexer** (not a `char` array), later with SIMD.
3. **Module = file with explicit import; no headers.** The dependency graph can be compiled in parallel.
4. **Module interface by hash (early cutoff):** each module makes an interface file with a hash; dependents are recompiled only when the interface hash changes.
5. **Function-level cache:** the IR and machine code of each function are stored with the content hash and the interface hashes; no linker, the symbol table is patched (even in-place patching and hot reload).
6. **Type system constraints for speed:** local inference only (D-027); no global inference; bounded search for interface implementations; a type system that is itself Turing-complete is forbidden.
7. **Generics:** monomorphization with deduplication across modules and caching; in debug mode an optional «shared generic» (passing a table) to reduce code size.
8. **Ownership and borrow checking:** function-scoped and linear, on the scale of a function (the D-016 rule: no lifetime in signatures).
9. **comptime:** bytecode interpreter with a result cache and a step limit.
10. **Backend:** a single-pass, linear debug path; an optimised path with **budgeted** passes (only linear or near-linear algorithms; no quadratic analysis).
11. **Parallelism:** our own thread pool with work stealing; every module and every function is independent.
12. **Memory:** bump allocation and releasing everything at once.
13. **A persistent compile server** (`ghoghnoos watch`) that keeps caches hot.
14. **Feature cost budget:** every new feature's RFC declares its compile complexity class; a feature that makes checking superlinear is rejected.
15. **Regression gate in CI:** a slowdown of more than 5% in the `bench/` benchmarks stops the merge.

## The real state today (the language A bootstrap compiler)
- The bootstrap is deliberately simple (a `char` array, a tree with Box, no cache and no parallelism). **It is not expected to be faster**; it only gives a **real baseline**.
- `language/tools/bench_compile.gh` (written in GhOGhNOOS itself; the old version written in another language was removed by D-065) generates synthetic programs of 1 thousand to 1 million lines, measures `check` and `build` time, runs the native program and
  compares its output with the interpreter. Run: `bin/ghoghnoos run language/tools/bench_compile.gh` (optional: `--big` for 1 million lines).
- Incremental rebuild does not exist yet; every build is a full build. This is stated explicitly in the baseline report.
- **Comparison with other languages:** later we will write the equivalent program in language B, language A, language B and language P and measure on the same machine; until then we make no comparative claim.

## Revised goal: a hundredth of a second (R-088)
The owner's meaning: if the language succeeds, every edit and run should take on the order of **a hundredth of a second**, and heavy projects should be built in a short time instead of hours.
| Scenario | Committed goal | Stretch goal | What is needed |
|---|---|---|---|
| Edit one function, build and run (any project size) | ≤ 50 milliseconds | ≈ 10 milliseconds | function-level cache, in-place patching in memory (hot reload), no linker, a persistent compile server |
| Edit one module with an interface change | ≤ 500 milliseconds | ≤ 100 milliseconds | interface hash and early cutoff, parallel rebuild of dependents |
| Full build of 1 million lines | ≤ 3 seconds (8 cores) | ≤ 1 second | single-pass debug path, parallelising modules |
| Full build of 10 million lines | ≤ 30 seconds | ≤ 10 seconds | team and CI shared cache with content addressing; near zero on repeated builds |
| Full release build (with optimisation) | multi-stage | — | a fast level as fast as debug; full optimisation in the background |

**Honestly:**
- «a hundredth of a second» is realistic for an **incremental rebuild** (other languages are heading the same way). It is not realistic for a **cold first build** of a ten-million-line project,
  because just reading and parsing those files from disk takes time. The hours in language P and language A come mostly from **repeated parsing of headers, monomorphization,
  LTO and the linker**; we remove or shrink all four in the design.
- The **run** speed of a program is separate from its **compile** speed: debug mode gives the fastest build and release is more optimised.
- None of these numbers is a result yet; they are claimed only after reproducible measurement (`bench/`).

## 2026-12-22 improvement (self-hosted compiler)
- Cause of the non-scaling slowness: `rl_map_find` in `language/compiler/rt.gh` merged buffer B into the main array before every search; each `has` and out-of-order insertion became O(n), making the build quadratic in n (check on 25,000 functions with descending names: 5.55 seconds versus 0.78 seconds with sorted names).
- `rl_map_find_ro` was added: binary search in the main array and then B, without merging; `__map_has` and the `Map.has` method use it, and `remove` keeps the merging path (it needs the main-array marker).
- Result (`bash scripts/bench-compile.sh --reps 3`, a 12-core machine; minimum of 3 runs; recorded in `bench/compile-results.txt`):
  | Size | check before | check after | build before | build after |
  |---|---|---|---|---|
  | 1,000 lines | 0.015 s | 0.015 s | 0.187 s | 0.205 s |
  | 10,000 lines | 0.152 s | 0.125 s | 0.647 s | 0.492 s |
  | 100,000 lines | 5.251 s | 1.382 s | 25.128 s | 4.021 s |
  For 100 thousand lines: check 72,354 lines/second (3.8× faster), build 24,871 lines/second (6.25× faster).
- Cost of the stack guard (canary, layer S5) at 100,003 lines: check 1.411 s (70,884 lines/second) and build 4.095 s (24,418 lines/second) — about 1 to 2 percent slower than the row above; the new row was recorded in `bench/compile-results.txt`.
- Open: the front end is still about 72 thousand lines per second, not 1 million; there is no incremental cache and no parallelism; the goals in the rows above are not met yet.

## 2026-12-22 improvement (byte lexer)
- The lexer (`language/compiler/lexer.gh`) previously built an array of all source characters with `for c in src` (a separate heap string for every character) and built tokens and numbers character by character with `+` (quadratic copying). Now it reads directly over UTF-8 bytes (`byte_len`/`byte_at`), for ASCII uses a 128-entry table of one-character strings, and takes identifier, number and simple-string slice text at once with `byte_slice`; the global keyword-map variables are also built once. Decoding the length of non-ASCII characters is local (because `__cp_len` is not available in the compiler source).
- `GH_TIME=1` on a 100,002-line program: load from 1063 to 686 milliseconds (lexing 611→about 250), check about 300–370, generate about 2200 (code generation is now the main bottleneck). A full build with `scripts/build.sh` reached a fixed point.
- Result in `bench/compile-results.txt` (minimum of 3 runs): 100,003 lines: check 1.126 s (88,821 lines/second, previously 1.411 s) and build 3.449 s (28,995 lines/second, previously 4.095 s); 10,003 lines: check 0.105 s and build 0.430 s; 1,003 lines: check 0.014 s and build 0.167 s; native and interpreter output are equal for all three sizes. Gates after this change: `run_tests` 214/0, `golden` 1920 equal, `tutorial-check` 677 samples, `selfhost-test` 110 programs.
- Open: the goals of «more than 1 million lines per second in the front end» and «under 3 seconds for 1 million lines» are not met yet; the next bottleneck is code generation (about 65% of the time) and there is no incremental cache and no parallelism.

## 2026-12-23 improvement (fixing the free-mask bug and the safety guards)
- The alignment bug of the free-path mask in `language/compiler/rt.gh` was fixed (block mask = block size minus 1); now the `0xA5` memory label check and double free detection really run in `--memcheck` mode.
- Result of `bash scripts/bench-compile.sh --append --reps 3` (minimum of 3 runs; date 2026-12-23 00:30, 12 cores; native and interpreter output equal at all three sizes; recorded in `bench/compile-results.txt`):
  | Size | check | check (lines/second) | build | build (lines/second) | run |
  |---|---|---|---|---|---|
  | 1,003 lines | 0.013 s | 77,117 | 0.150 s | 6,670 | 0.004 s |
  | 10,003 lines | 0.094 s | 106,979 | 0.386 s | 25,946 | 0.004 s |
  | 100,003 lines | 1.030 s | 97,133 | 3.145 s | 31,792 | 0.006 s |
- Stack guards, the shadow stack and the memory label were tested in `scripts/memcheck-test.sh` (9 tests) with gdb and a real binary; the cost of the guards is included in these numbers.
- Open: the goals of «more than 1 million lines per second in the front end», «building 1 million lines under 3 seconds», and «an incremental/parallel cache under 50 milliseconds» are not met by these numbers; code generation is still the main bottleneck and there is no incremental cache and no parallelism.

## R-088 scenario (G1308): a 100,003-line project, editing one function, build+run — 2026-12-23
- A 100,003-line program with 25,000 small functions and 25,000 call lines (the same shape as the baseline in `scripts/bench-compile.sh`).
- Build before the edit: 3,480 milliseconds; run: 6 milliseconds (output 15620907384).
- One number in the body of `f12345` was changed (`+ 12345` → `+ 999999`). Build again: 3,431 milliseconds (repeats: 3,208 and 3,225); run: 6 milliseconds; the output was correct and exactly 987,654 larger (999999 − 12345).
- Stage breakdown on the same program (`GH_TIME=1`): load 757, check 339, generate 2,095, elf+write 142 milliseconds; on 10,003 lines: parse prelude 114, generate 290, total 0.414 seconds (fixed prelude and setup overhead of about 0.15 seconds in every build).
- Result: after editing one function, the rebuild is still full (about 3.3 seconds on 100,000 lines, not ≤50 milliseconds); there is only a whole-program cache for a repeated `run` (14 milliseconds), and a function-level cache (G1304) and parallelism (G1305) do not exist yet.

## Measuring the run path (2026-12-01)
- `ghoghnoos build language/tests/ok/hello.gh -o /tmp/qqhello` → a static ELF 64-bit x86-64, 9200 bytes, no section header; the output is correct and the exit code is 0.
- Minimum of 100 runs with external timing (language T3, `subprocess`, `perf_counter`): the native GhOGhNOOS binary **178.7 microseconds**, `/bin/true` on the same machine **348.6 microseconds**, `bin/ghoghnoos version` **235.3 microseconds**, `ghoghnoos run` on a cached file **under 1 centisecond (0.00 s in /usr/bin/time)**.
- That is, the startup overhead of the built binary is even lower than an empty operating-system process; what remains is reaching the «less than 1 millisecond» goal for each **build** (the baseline above).

## The speed CI gate (G1307) — 2026-12-23
- `scripts/bench-gate.sh` runs `scripts/bench-compile.sh --reps 1` five times, compares the median of `check` and `build` at all three sizes with the baseline in `bench/compile-gate.txt`, and fails with code 1 if the slowdown is more than 5%; unequal native and interpreter output is also a failure. `--update-baseline` rewrites the baseline.
- Current baseline (median of 5 runs): 1,003 lines check 0.013 s and build 0.150 s; 10,003 lines check 0.093 s and build 0.387 s; 100,003 lines check 1.045 s and build 3.162 s.
- A real test: on the baseline 6 PASS and code 0; with the baseline halved 6 FAIL and code 1; after restoring the baseline again 6 PASS. It is wired into `scripts/ci.sh` after `tutorial-check.sh`.

## The 1-million-line size (G1301) — 2026-12-23
- `bin/ghoghnoos run language/tools/bench_compile.gh 1000000` (12 cores): 1,000,202 lines; `check` 11.731 seconds (85,261 lines/second); `build` 13.302 seconds (75,191 lines/second, binary 819 kilobytes); run 0.007 seconds; native and interpreter output identical (632327); 0 failures.

## Lexer optimisation (G1301/G1303) — 2026-12-23
- In `language/compiler/lexer.gh`, a fast path for ASCII-based identifiers and internal accumulation of integer values were added (a string for a number is built only for decimal/exponent); token output and error messages are identical.
- Measurement on `bin/bench/b1000000.gh` (1 million lines, 20 megabytes): `GH_TIME=1 build` total 12.17 seconds (previously 13.302 seconds, about 8.5% faster); breakdown: load 6,545, check 3,369, generate 1,974, elf+write 9 milliseconds. Binary 839,112 bytes.
- The speed gate `scripts/bench-gate.sh`: 6 PASS, rc=0; median check 1,000 lines −7.7%, 10,000 lines −12.9%, 100,000 lines −11.9% against the baseline; build at the three sizes −12.7%, −7.2%, +0.5% (within the 5% limit).
- Still open: a function-level cache (G1304), parallelism (G1305) and watch (G1306) are not implemented.

## Build cache and watching (G1303/G1304/G1306) — 2026-12-23
- Build cache in `language/compiler/ghoghnoos.gh`: for a simple `build` (no extra options and no `caps`), the fingerprint of all input files (main file, modules, compiler version and stamp) and the output path are kept in `~/.cache/ghoghnoos/build/`. If nothing has changed, the same binary is copied byte for byte; if any file changes, a full build runs and the cache is refreshed.
- Measurement: the small program 100 to 3 milliseconds with identical bytes; `bin/bench/b1000000.gh` (20 megabytes) 11.99 to 0.42 seconds with identical bytes. `GH_NO_CACHE=1` turns the cache off, and `scripts/bench-compile.sh` uses it to measure a cold build.
- The command `ghoghnoos watch f.gh -o out`: every 200 milliseconds it checks for changes to the main file and the modules and re-runs `build` on every change; it was tested on a temporary file (the first build, then a rebuild after a change and running the fresh output).
- Still open: the function/statement-level cache (the main part of G1304) and parallelism (G1305) are not implemented; the current cache is at program level, and the build after an edit is still full.

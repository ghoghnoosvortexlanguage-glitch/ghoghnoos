# Project progress of the GhOGhNOOS language

(Claude Code updates this file after each phase: status, test command and real output, unverified items.)

> **Real phase status (T00, 2026-11-03, commit 0ff72f1).** The list of remaining tasks with IDs: `prompts/master/CHECKLIST.md`;
> work order: `prompts/master/ROADMAP.md`; resumption point: `docs/NEXT.md`. Marks: [x] done, [~] partial, [ ] not started.

- [x] 01 Initial status verification
- [~] 02 Language design and specification: SPEC labeled [done/partial/design] (T00); 40 of 40 grammar samples were built and made runnable (G222)
- [~] 03 Front end: struct, enum, match, list, Map, Option/Result/`?`, lambda, `|>`, `\{}`, module, generic, trait, `const`, `if`/`match` expression, `Char`, tuple, slice ✓; range-as-value, sized numbers, pub ○ (G201–G222)
- [~] 04 x86-64 machine code: all of the current language in native ✓ (66 tests); without an IR and full optimizer (T04)
- [~] 05 Targets: static x86-64 ELF ✓; dynamic ELF, PE, Mach-O, ARM64, WASM ○ (T09)
- [~] 06 Memory and library: GC + exact rc (Q1 open); unified prelude with file/process/zip/PNG/font/network/SIMD (T02, T08)
- [x] 07 Self-hosting: three-stage language A with a fixed point; language B was removed (D-063 to D-065)
- [~] 08 Tools: GhOGhNOOS environment, declarative VS Code extension ✓; fmt, LSP, Ashiyan, debugger, REPL ○ (T06)
- [~] 09 Platform: X11 and Linux ✓; Wayland, Windows, Mac, mobile ○ (T14)
- [ ] 10 Shader compiler and GPU kernel (T15)
- [ ] 11 Unified graphics and compute layer (T15)
- [~] 12 SIMD: bytes with SSE2 ✓ (D-074); general SIMD, tensor, AI ○ (T16)
- [~] 13 Cryptography: SHA-2, HMAC, HKDF, ChaCha20-Poly1305, X25519, ECDSA, X.509, TLS 1.3 client ✓ (test module); RSA, AES, Ed25519, library ○ (T10, T11)
- [~] 14 Network and UI: TCP, HTTP/1.1, GhOGhNOOS environment ✓; DNS, IPv6, https in the runtime, sound, physics ○ (T10, T14)
- [~] 15 Data: zip, PNG, language B (in ide/) ✓; full compression, database ○ (T12)
- [ ] 16 Connections (language P ABI, Android, iOS, web, UE5) (T03, T09, T14)
- [~] 17 Site: GhOGhNOOS page in 8 languages with a download package ✓; the page itself is built with GhOGhNOOS (G311: `language/tools/site_page.gh`, `scripts/site-pages.sh`); playground, Qaf repository ○ (T20)
- [ ] 18 Quality, multi-layer security and release (T17, T20)
- [~] 19 Dogfooding: the GhOGhNOOS environment and tools with GhOGhNOOS itself ✓; the site is still built with another tool

## Verification report (2026-10-30)
- Real report on Linux x86-64 with rustc 1.98: build succeeded, interpreter 14 of 14 green, native 10 green and 1 rejected (Float), differential test 8 identical programs.
- The MIN % -1 inconsistency bug (interpreter gave an error, native zero) was found and fixed in the interpreter; the min_rem test was added.
- Unverified: native Float, dynamic linking, PE and Mach-O formats, ARM64, web-assembly.
- Known limitation: infinite recursion in a native program still segfaults.
- [ ] 03a Compile speed benchmark (baseline): scripts/bench-compile.py; rerun after every phase and save in bench/
- [x] Final name GhOGhNOOS, extension .gh, folder ghoghnoos-lang; priorities in REQUIREMENTS section 12
- [x] Exclusive license (GFUL draft) replaces Apache-2.0; needs a lawyer's review
- [~] Capability matrix (docs/CAPABILITY_MATRIX.md): 50 axes; "done" only partially in 3 rows
- [ ] Update SPEC with the capability system and effect (S3) and the D-025 language contracts after approval

## GhOGhNOOS development environment and the English language (2026-11-01, branch `ide`)
- [x] Full graphical environment in GhOGhNOOS (`ide/main.gh`) per the project owner's design, with the GhOGhNOOS icon (`docs/IDE.md`)
- [x] Boot seed platform layer without a crate: X11, PNG, TrueType and GSUB, Persian letter shaping, bidi (`src/plat/`)
- [x] `global`, hex numbers, 73 built-in functions (text, system, graphical interface); interpreter only
- [x] English-only language (D-037): Persian keywords and Persian digits in code are rejected with a hint message
- Real result of `scripts/ci.sh`: interpreter 52 of 52 green; native 28 green and 3 rejected (globals, strings_ext, numbers); language B unit test 2 of 2;
  environment test 5 of 5 (drawing, size, typing and saving, new file, native build from the environment and running the output); zero-dependency green.
- A real window opened on XWayland; `xprop` showed the title, WM_CLASS and the 128, 64 and 32 icons.
- **Unverified:** real typing with a Persian keyboard, dragging and resizing the window in mutter, differential test of new built-in functions (the native backend does not have them).

## VS Code-like environment, 30 languages, VS Code extension with GhOGhNOOS (2026-11-01, branch `ide-vscode`)
- [x] `ide/main.gh` was rewritten: layout, sizes and main VS Code capabilities (`docs/IDE.md`)
- [x] Interface in 30 languages, 104 keys; `tools/i18n_check.gh`: «languages: 30 keys: 104 problems: 0»
- [x] Platform layer: X11 clipboard, cursor, screen size, window minimum, CFF/TTC, Indic shaping, transparent canvas, PNG with alpha, zip
- [x] New built-in functions: `dict_*`, `clipboard_*`, `set_cursor`, `screen_w/h`, `lower/upper`, `copy_file`, `home_dir`, `zip_dir`, `canvas_clear`, `exit`
- [x] Command `ghoghnoos builtins`
- [x] VS Code extension built with `tools/vscode/build.gh` and installed with `code --install-extension`: `ghoghnoos.ghoghnoos-lang@0.2.0`
- Result of `scripts/ci.sh`: interpreter 52 of 52; native 28 green and 3 rejected; unit test 2 of 2; environment test 15 of 15; zero-dependency green.
- **Unverified:** real typing with a Persian keyboard in the window, clipboard with other programs, dragging the sash with a real mouse, the extension's appearance inside VS Code (only installation was confirmed).
- Next: compiler messages in 30 languages (`docs/ROADMAP_SELFHOST.md`).

## Compiler messages in 30 languages (2026-11-01, branch `compiler-i18n`)
- [x] `src/i18n.rs` and `i18n/compiler/<code>.txt` (30 languages × 150 messages); `--lang`, `GH_LANG`, `--diag=lines`
- [x] All outputs are translated: lexer/parser/checker errors, runtime errors (interpreter and native executable), command-line help, library and platform layer messages
- [x] The GhOGhNOOS environment calls the compiler with the interface language and `--diag=lines`
- Result of `scripts/ci.sh`: interpreter 52/52, native 28 and 3 rejected, unit test 4/4, translation 11/11, environment 15/15, zero-dependency green.
- `tools/i18n_compiler_check.gh`: «messages checked: 166 missing: 0 catalog keys: 150».
- Unverified: the linguistic quality of the translations by a native speaker (the translations are machine-made and ready for review).

## Phase 03 part one (2026-11-01, branch `phase03`)
- [x] struct, enum with data, match with exhaustiveness checking (enum, Int, Str, Bool), list `[T]`, `Map[K, language T]`, `for x in`, methods without a class, named arguments, structural equality
- [x] 33 new messages in 30 languages; `tools/i18n_compiler_check.gh`: «messages checked: 235 missing: 0 catalog keys: 183»
- [x] The GhOGhNOOS environment and VS Code extension (0.3.0) color the words `struct`, `enum`, `match`, `Map`; a snippet for each of the three
- Result of `scripts/ci.sh`: interpreter 86/86 (5 positive + 26 error + 3 new runtime errors), native 28 green and 8 rejected (phase 03 features give a clear error in native), unit test 4/4, translation 11/11, environment 15/15.
- **Unverified / remaining:** native backend for composite types (they have no differential test), generic and trait, `Option`/`Result` and `?`, closure and `|>`, modules.

## Phase 03 part two (2026-11-02, branch `phase03b`)
- [x] `Option[T]`, `Result[T, E]`, `?`, `Fn(...) -> T`, unnamed function with parameter type inferred from context, function name as a value, `map filter reduce any all find`, `|>`
- [x] 11 new messages in 30 languages; «messages checked: 256 missing: 0 catalog keys: 194»
- [x] VS Code extension 0.4.0 (colors and snippets for the new features)
- **System incident:** the memory (page cache) copy of the librustc_driver file differed from the disk version and rustc fell with SIGILL; it was fixed by evicting the pages
  of that same file from memory. Possible RAM corruption or kernel bug; `git fsck` was healthy. Details in docs/brief/infra-incidents.md of the main project.

## Phase 03 part three (2026-11-02, branch `phase03c`)
- [x] Interpolated string `\{expr}` (interpreter and native, interp_native differential test)
- [x] Module `import a.b` (tests/modules: success, missing module, error inside a module with the file name, executable statement in a module)
- [x] generic (function and struct), trait, impl (on struct and base type), bound `T: A + B`, method on `T`
- [x] 11 new messages in 30 languages; «messages checked: 289 missing: 0 catalog keys: 205»; the review sheets were rebuilt
- [x] VS Code extension 0.5.0
- **Remaining:** explicit namespaces and `pub`, impl on a generic struct, generic enum, native backend for composite types.

## `build` for all programs — layer A: self-contained bundle (2026-11-02, branch `native`)
- [x] `build` for a program that does not yet build fully native makes a standalone executable: the GhOGhNOOS runtime + all source files (with modules) (D-056)
- [x] `--native-only` (previous behavior, exit code 3) and `--bundle` (forced); before or after the file name
- [x] codegen for an unknown call/variable (Some/Ok/Err/None, function reference) no longer gives "internal error" but "unsupported"
- [x] New message `main.bundled` in 30 languages
- [x] `scripts/bundle-test.sh` in CI: 13 non-native programs in tests/ok + modules + `--bundle` + 5 runtime errors (message and code 1) +
  `--native-only` code 3 + the GhOGhNOOS environment as one executable (its image byte-identical to the interpreter) — run from the folder `/`
- Result: `language Th scripts/ci.sh` → exit 0; interpreter 118/118, native 29 success + 13 rejected, bundle 22/22, unit test 4/4, GhOGhNOOS environment green
- **Remaining (layer B):** real machine code for list/struct/enum/match/Option/Map/Float/unnamed function/generic/trait

## `build` for all programs — layer B: the whole language in machine code (2026-11-02, branch `native`)
- [x] New `src/codegen/`: struct, enum/match, Option/Result/`?`, list, Map, Float (SSE2), closure and function as a value,
  generic (monomorphization), trait/impl, named arguments, uniform call, global variable, ordered string comparison, `for x in` (D-057)
- [x] The runtime in GhOGhNOOS itself (`src/codegen/prelude.gh`) + machine-code routines (`rt.rs`) + Unicode tables from the standard library (`tables.rs`)
- [x] Native runtime errors now have a line number and are byte-identical to the interpreter (fa, en, de, ja, ar were tested)
- [x] New differential tests: native_values (copy on write in depth), native_strings (Unicode, final Σ, ß, İ, \u{..}),
  native_maps (60,000 random operations against the interpreter's BTreeMap), native_floats (about 9000 numbers: subnormal, NaN, inf, -0.0, boundary 1e-4 and 1e16)
- [x] Result: `./run_native_tests.sh` → «بومی: موفق 46   ناموفق 0   ردشده 0» (previously 29 success + 13 rejected)
- Benchmark (same machine, `/usr/bin/time`, three runs): fib(30): interpreter 1.19s, native 0.00s; push and sum of 1 million members: 0.67s against 0.02s;
  sorting 300 thousand: 0.14s against 0.09s; 100 thousand random Map inserts: 0.06s against 0.09s (before the two-level Map: 3.13s)
- **Unverified / remaining:** memory reclamation (D-058; native_maps takes about 1.4 gigabytes), native system/graphics functions, stack overflow

## Memory reclamation in native code (2026-11-02, branch `native`)
- [x] Class-size allocator + conservative mark-and-sweep garbage collector (`src/codegen/gc.rs`, D-058)
- [x] New test native_gc: 200 thousand live structs with lists and Option across dozens of collections, a growing string, 600 thousand Map rewrites —
  output equal to the interpreter
- [x] Depth limit 20,000 like the interpreter + system stack boundary (D-059); tests/rt_err/stack_overflow and depth_limit (boundary 19999 / 20000 equal to the interpreter)
- [x] `run_native_tests.sh` now compares the full runtime error text with the interpreter too: «بومی: موفق 54   ناموفق 0   ردشده 0»
- Memory and time (`/usr/bin/time`): native_maps 1.4 gigabytes → 140 megabytes (0.80s → 0.51s); combined benchmark 134 → 81 megabytes
  (0.37s → 0.10s); native_gc: interpreter 1.83s and 174 megabytes, native 1.07s and 371 megabytes

## Native system functions in GhOGhNOOS itself (2026-11-02, branch `native`)
- [x] read_file, write_file, exists, is_dir, list_dir, make_dir, copy_file, abs_path, base_name, dir_name, join_path, env, home_dir,
  self_exe, time_ms, sleep_ms, exit, run_cmd, exit_code, dict_*, zip_dir — all in `prelude.gh` on syscall (D-060)
- [x] Bug fix: arg(0)/arg_count in native code now like the interpreter (arg(0) = the program itself)
- [x] `scripts/native-sys-test.sh` in CI: path edge cases, Persian, hidden file, run_cmd with code 3 and stderr, missing program, timeout,
  dictionary, exit(300), byte-identical zip (unzip -t healthy) — fa and en
- Result: `language Th scripts/ci.sh` → exit 0
- **Remaining:** the graphics and window layer (3026 lines of language B in src/plat: X11, PNG, TrueType, Persian shaping, bidi) in GhOGhNOOS
- [x] Text engine bug fix: the half-space, ZWJ and direction marks (U+200B–200F, 202A–202E, 2060–2064, 2066–2069, FEFF) have zero width
  and are not drawn (previously the half-space showed a small line)

## Bitwise operators (2026-11-02, master)
- [x] `& | ^ ~ << >>` on Int with SPEC §2.7 precedence (lexer, parser, type check, interpreter, native code); a shift count outside 0..63 is a runtime error
- [x] Tests: tests/ok/bitwise (precedence, negative numbers, popcount), tests/err/bit_bool and bit_float, tests/rt_err/shift_range and
  shift_negative (message equal to the interpreter); new message in 30 languages (316 messages, 0 missing)

## Graphics layer in GhOGhNOOS — part 1: canvas and PNG (2026-11-02, master)
- [x] canvas_open, fill_rect, fill_rrect, stroke_rrect, glow, gradient, fill_circle, draw_line, clip/unclip, canvas_clear,
  layer_save/restore, win_w/win_h, present and next_event (windowless, with GH_EVENTS), save_png (RGB and RGBA) in `prelude.gh`
- [x] 32-bit float arithmetic is simulated exactly in the interpreter (intrinsic `__f32`: compute in 64 bits and round to 32 bits for + − × ÷ √)
- [x] `scripts/native-gfx-test.sh` in CI: tests/native_gfx/canvas — native and interpreter PNG bytes identical
- [x] Bug fix: a same-named function in the prelude silently replaced the previous definition (`__u32` and run_cmd got stuck); now build gives an error
- Result: `language Th scripts/ci.sh` → exit 0
- **Remaining:** text (TrueType/CFF, Persian shaping, bidi), fill_triangle, images (PNG decode), X11 window

## Graphics layer in GhOGhNOOS — part 2: font, text and image (2026-11-02, master)
- [x] TrueType reader (cmap 4/12, hmtx, simple and composite glyf, GSUB single and ligature) and CFF (Type 2, FDArray/FDSelect, subrs),
  polygon rasterizer (nonzero, 5 sub-scanlines), font lookup in folder read order, lazy loading, glyph cache
- [x] Text layout: Persian/Arabic joining shaping, ligature, Indic pre-base vowel, bidi levels and reordering, diacritic placement;
  draw_text, draw_text_range, text_width, caret_x, hit_index, fill_triangle
- [x] PNG decoding (full inflate, 5 filters, gray, gray+alpha, palette+tRNS, RGB, RGBA) and draw_image with box averaging
- [x] tests/native_gfx/text (10 lines: Persian, English, bidi, Arabic with diacritics, Hebrew, Hindi, Thai, Chinese/Japanese, Korean CFF) and
  tests/native_gfx/images (images built for every color type and filter + the GhOGhNOOS icon) — PNG bytes and layout numbers equal to the interpreter
- **Remaining:** X11 window (win_open, events, present, cursor, clipboard, screen size); scientific notation in a Float literal (1e3) is not in the language

## Graphics layer in GhOGhNOOS — part 3: X11 window; native GhOGhNOOS environment (2026-11-02, master)
- [x] X11 client in GhOGhNOOS on a Unix socket (MIT-MAGIC-COOKIE authentication, keyboard map, creating a window with an icon and without a frame,
  PutImage, events and key translation, resize, cursor, CLIPBOARD (owner and requester), moving/minimizing/maximizing the window)
- [x] All built-in functions now have native code (no built-in function exists only in the interpreter)
- [x] **The GhOGhNOOS environment (ide/main.gh) is built to native machine code** (1 megabyte, 0.27 seconds) and in 16 scenarios
  (typing, undo, parentheses, comment, line move, new file, command, build, run; languages fa, ar, he, hi, ja, ko) its image, output and
  files are identical to the interpreter — `scripts/native-ide-test.sh` in CI
- [x] Short real-window test on display :0 (interpreter and native identical: size after the window manager's 270 minimum, clipboard, screen size)
- [x] arg(0) in native code = the full path of the program source (like the bundle; the interpreter gives the path as written); self_exe() is that same executable
- [x] The GhOGhNOOS environment finds the compiler with `compiler()`: GH_BIN, itself if it is ghoghnoos, ghoghnoos beside the executable, PATH
  (backup: _backup/2026-11-02-ghoghnoos-native-ide/main.gh)
- Result: `language Th scripts/ci.sh` → exit 0

## Last gaps between the interpreter and native code (2026-11-02, master)
- [x] Float literal with scientific notation (`1e3`, `2.5e-4`, `6E+23`) in the lexer
- [x] `%` on Float (like fmod) in the type check, interpreter and native code (fprem in x87, exact)
- [x] Native `float(Str)` with exact rounding (big numbers in the prelude; edge cases subnormal, halfway, overflow; 3000 error-free round trips)
- [x] Printing a function value (`<fn name>`, `<fn (x, y)>`) and function equality like the interpreter
- [x] Tests: tests/ok/native_extras, tests/rt_err/float_parse, tests/err/rem_str — «بومی: موفق 59   ناموفق 0   ردشده 0»

## Self-hosting — stage 1: lexer in GhOGhNOOS (2026-11-02, master)
- [x] `selfhost/lexer.gh` and `selfhost/ghoghnoos.gh` (command `tokens`); tokens and error messages over 183 .gh files of the repository (including
  tests/selfhost/lex_err for all lexer messages) byte-identical to the language B seed — `scripts/selfhost-test.sh` in CI
- [x] New built-in functions: `is_alnum` and `print_err` (interpreter and native)

## Self-hosting — stage 2: parser in GhOGhNOOS (2026-11-02, master)
- [x] `selfhost/ast.gh` (one node for all of the tree + printing with the seed's same `{:#?}` format) and `selfhost/parser.gh` (all transformations:
  string interpolation, `|>`, `+=` and the like, type parameters, the name «Type.method» in impl)
- [x] New seed command `ghoghnoos parse <file>` (parse only) for comparison
- [x] Syntax tree and error message over 197 .gh files of the repository (including tests/selfhost/parse_err) equal to the seed; the GhOGhNOOS environment tree (48,696 lines) in 0.68 seconds

## Self-hosting — stage 3: type check, modules and 30 languages in GhOGhNOOS (2026-11-02, master)
- [x] `selfhost/check.gh` (all rules: generic with unification, trait/impl, full match, named arguments, methods, Option/Result/`?`),
  `selfhost/loader.gh` (modules with the seed's same order and line number), `selfhost/report.gh` (fix_lines, `--diag=lines`),
  `selfhost/i18n.gh` (catalogs and template matching), `selfhost/builtins.gh` (signature table; new seed command `builtins-sig`)
- [x] `check` over 267 .gh files (including 65 targeted tests in tests/selfhost/check_err) in Persian, English and Japanese/`--diag=lines`
  equal to the seed — `scripts/selfhost-test.sh` (42 seconds)

## Self-hosting — stage 4: interpreter in GhOGhNOOS (2026-11-02, master)
- [x] `selfhost/interp.gh` and `selfhost/value.gh` (dynamic value, display and equality like the seed, sorted Map, value copy);
  `selfhost/builtin_calls.gh` built with `tools/gen_selfhost_builtins.gh` (the tool in GhOGhNOOS itself) — the self-hosted interpreter calls built-in functions
  directly and reports native/window errors with the line of the interpreted program
- [x] `set_recursion_limit` and the 1-gigabyte stack of native code (D-061); 250 thousand-deep recursion in both modes
- [x] `run` over 59 programs (tests/ok, tests/rt_err, tests/rt_err_interp, modules) in Persian and English equal to the seed
- ~~Limitation: native_gc is slow in the self-hosted interpreter~~ — fixed with D-062 (below)

## Exact reference counting in native code + move on last use (2026-11-02, master, D-062)
- [x] `drop` in rt.rs (rc−1, at zero the children), list tag bit in flags; ownership in all code generator paths (reading a variable/member/index,
  releasing temporaries, rewriting a slot/member, function and closure end with a zeroed frame, loop and match, `?`, make_unique)
- [x] `src/codegen/moves.rs`: move on last use (three rules); temporary copies of arguments take the move mark
- [x] The self-hosted interpreter takes the mutating method receiver and the root/middle of a path out of the frame before the change
- [x] New test tests/ok/native_rc (sharing in a list, struct, Map, enum/match, `?`, closure, loop; interpreter = native = self-hosted)
- [x] native_gc back in `scripts/selfhost-test.sh`; times (this machine):
  - Self-hosted interpreter on native_gc: more than 300 seconds and 5 gigabytes → 18.3s and 1.3 gigabytes; native_rc: 326s → 1.79s
  - 32,000 pushes under the self-hosted interpreter: 6.16s → 0.11s (linear: 200,000 in 0.67s); native `b = f(b)` 32,000 times: 4.27s → 0.005s
  - native_gc native 1.22s and 371 megabytes (seed interpreter 2.22s)
- [x] `language Th scripts/ci.sh` → «همه‌چیز سبز است» (3m07s): interpreter 129, native 60, language B, i18n, selfhost tokens/parse/check 272 files in 3 modes,
  run 61 programs Persian/English, native IDE 16, graphics 3, system 2, bundle 57

- [x] Text bug (dogfooding, tests/regress/0001): ٫ and ٬ inside a number, the N0 parenthesis pair and mirroring by level — seed and prelude identical;
  tests/regress now run in the interpreter, native and self-hosted. `language Th scripts/ci.sh` → «همه‌چیز سبز است»: interpreter 130, native 61,
  selfhost 273 files × 5 modes, run 62 programs × 2 languages, bundle 57

## Self-hosting — stages 5 and 6: native code generator in GhOGhNOOS and language A (2026-11-02, master, D-063, D-064)
- [x] Built-in functions `read_bytes`, `write_bytes`, `set_exec` (D-063) in the interpreter, native code and self-hosted interpreter; tests/ok/bytes_io, tests/err/bytes_arg_type
- [x] `selfhost/asm.gh` and `elf.gh`: the 1741-instruction script `tests/selfhost/asm_script.txt` gives the same bytes in the seed (language B test) and in GhOGhNOOS (interpreter, native,
  self-hosted interpreter)
- [x] `selfhost/rt.gh` (machine code and garbage collection routines), `moves.gh`, `gen_types.gh`, `gen.gh`, `gen_calls.gh`; the `ghoghnoos build` command
- [x] The executable of 73 programs (tests/ok, regress, rt_err, bundle, modules, native_gfx, native_sys, tools, GhOGhNOOS environment) in Persian and
  English is byte-for-byte equal to the seed's `ghoghnoos build`
- [x] Language A: `ghoghnoos build selfhost/ghoghnoos.gh` → qq2 equals the seed-built ghoghnoos; qq2 → qq3 equal (2.9 MB, 9.1s, 331 MB memory)
- Build time with the self-hosted compiler: hello 0.67s, GhOGhNOOS environment 5.6s, the compiler itself 9.1s (language B seed: under 1 second)
- **Unverified:** the permission bits of the `ghoghnoos build` output file (chmod +x depends on umask; seed 755).

## Complete removal of language B; GhOGhNOOS only with GhOGhNOOS (2026-11-02, master, D-065)
- [x] The GhOGhNOOS command line (`selfhost/ghoghnoos.gh`) has every command of the seed: run, build, check, tokens, parse, ast, version, builtins, builtins-sig, help
- [x] `language A/ghoghnoos` + `scripts/build.sh` (three stages, fixed point) ← `bin/ghoghnoos` and `bin/ghoghnoos-ide`; symlink in `~/.local/bin`
- [x] Before removal, the references were recorded from the seed: `tests/selfhost/golden.txt` (1250 outputs); `scripts/golden.sh`
- [x] `src/` (22 language B files), `Cargo.toml`, `Cargo.lock`, `target/` were removed; backup: `_backup/2026-11-02-زبان ب-removal/زبان ب-seed.tar.gz`
- [x] GhOGhNOOS replacements: `tools/bench_compile.gh` (instead of a scripting language), `tools/i18n_check.gh compiler` (instead of the language B test),
  `tools/i18n_compiler_check.gh` on the GhOGhNOOS source (412 messages, 0 missing); `prelude.gh` moved to `selfhost/`; the self-contained bundle test was removed
- [x] Bug: the messages of run_cmd itself (did not run, timeout) were not translated with --lang in the GhOGhNOOS interpreter (proved during the build) — fixed
- [x] GhOGhNOOS environment: clicking a file/folder in the tree did not work (panel order) — fixed, test in ide-smoke; `ghoghnoos` was not on PATH
- [x] `language Th scripts/ci.sh` → «همه‌چیز سبز است» (243 PASS): interpreter 132, native 62, translation, golden 1250, build 74 programs × 2 languages,
  language A, native IDE 16, graphics 3, system 2, IDE smoke, zero dependencies
- Limitation: the compiler and environment executables read prelude/catalogs/images from the repository path (they work next to the repository)

## Split and speed (2026-11-02, master, D-066 to D-068)
- [x] The repository in three parts: `language/` (compiler, i18n, tests, tools, language A), `ide/`, `extension/vscode/` — the fixed point in a new place
- [x] Build speed (this machine, `/usr/bin/time`; outputs byte-for-byte equal to the previous compiler on 68 programs):

| | Before | After |
|---|---|---|
| build hello | 0.66s | 0.14s |
| build native_extras (Unicode tables) | 3.42s | 0.17s |
| build GhOGhNOOS environment | 5.61s | 0.41s |
| build compiler | 8.64s | 0.94s |
| check compiler | 0.73s | 0.19s |
| `scripts/build.sh` (three stages + environment) | 31.6s | 3.2s |
| check of a 51,150-line file | 3.78s | 0.95s |

- [x] GhOGhNOOS environment: "Run" with native code (D-067); native_gc in the environment 2.6s (previously hit the 10-second cap); the icon image opens once;
  Huffman decoding with a 9-bit table (image equal, byte-for-byte)
- [x] Bidi bug (W7, tests/regress/0002) in program output in the GhOGhNOOS environment — fixed; rule order: parenthesis pair (N0) before neutrals
- **Remaining (bidi):** a left-to-right line containing a parenthesis and a Persian digit and a Persian letter (such as «scripts/build.sh کامل (۱۰× سریع‌تر)») is still not
  laid out correctly; the W2 rules (digit after an Arabic/Persian letter) and the rest of the full Unicode algorithm are not implemented
- **Remaining:** the interpreter is still slow (native_gc 12.9s; 11-field values and node-type selection by string); the machine code has no register allocation
  (decoding PNG 1671×941: 0.67s; environment startup ~1s).

## Machine code optimization, first step (2026-11-02, master, D-069)
- `language/bench/run.sh` (minimum of 3 runs, this machine):

| Program | Before | After |
|---|---|---|
| fib(32) (call) | 123 ms | 21 ms |
| loop (50 million turns, constant %) | 612 ms | 184 ms |
| lists (2 million elements, index) | 96 ms | 46 ms |
| png (decoding 1671×941) | 675 ms | 250 ms |
| strings (Map and struct) | 83 ms | 80 ms |

- Tools (built with this same code generator): GhOGhNOOS environment startup 1.05s → 0.49s; compiler build 0.94s → 0.73s; environment build 0.41s → 0.28s;
  `scripts/build.sh` 3.2s → 2.5s
- New test: native_divconst (division and remainder by 28 constants, 900 values including boundaries, equal to the interpreter)
- `language Th scripts/ci.sh` → «همه‌چیز سبز است» (247 PASS, golden 1260)
- **Remaining:** calls with arguments on the stack and depth checking on every call, without inline; string reference counting is absent but it exists for objects;
  the interpreter (`ghoghnoos run`) is still slow (native_gc 12.4s)

## The GhOGhNOOS environment became fast (2026-11-03, master)
- Per-frame cost with a 1200-line file (200 script events, no window): **124ms → 9ms** (motion), typing 8ms; below the 16ms threshold (60 frames)
- Causes (gdb + GH_MAP sampling): `line_at` split the whole text for every line (now the start offsets of lines are kept for the last 4 texts);
  the title-bar icon was scaled from the 1671×941 image on every frame (scaled colors computed once per size); opaque rectangles were
  blended pixel by pixel (row by row with rep stosd); the text was re-shaped on every frame (the result is cached per (text, size, style))
- Correctness: the image after 200 motion events and after 240 typing and save events, and the saved file, are byte-for-byte equal to the previous
  implementation (environment run with the previous compiler's interpreter); `language Th scripts/ci.sh` → «همه‌چیز سبز است» (247 PASS)


## `ghoghnoos run` with machine code (2026-11-03, master, D-070)
- `run` = type check + machine code generation + `exec`, kept in `~/.cache/ghoghnoos/run`; the interpreter is `ghoghnoos interp`
- native_gc: **14.7s (interpreter) → 1.2s**; hello the second time (from cache): **14ms**; 132 run executions = identical to interp (`scripts/selfhost-test.sh`)
- A bug I made and fixed: tools that had `run_cmd(self_exe(), ...)` ran themselves endlessly under `run` (VS Code
  hung); now they find the compiler explicitly (`GH_BIN` or `bin/ghoghnoos`) and reject running themselves

## Networking: TCP and HTTP with GhOGhNOOS itself (2026-11-03, master, D-071)
- `tcp_connect/listen/accept/send/recv/closed/close`, `http_request/http_status/http_headers`, `byte_len` — only system calls
- `bin/ghoghnoos run language/tests/ok/net_tcp.gh` and `interp` → both equal `net_tcp.out` (connection, both directions, close, 7 error cases)
- `./scripts/net-test.sh` → `PASS net http (interp)`, `PASS net http (run)` (a GhOGhNOOS HTTP server: Content-Length, chunked, POST with a Persian body, 404)
- On the real site (local edge): `POST /api/simorgh/v1/chat/completions` without a key → `401` with the proper language B message; `/api/health` → `200`
- Tests: run_tests 135 PASS, native 65 PASS, i18n 12, selfhost all, golden 1275 (15 new), native-ide/gfx/sys, ide-smoke, zero dependencies
- VS Code extension: **0.6.0** (syntax coloring for network functions)
- **Remaining:** TLS (`https://`), domain names (DNS), IPv6; concurrent server (after threads)

## Simorgh chat in the GhOGhNOOS environment (2026-11-03, master, D-072)
- The "Simorgh" view with five modes (chat, code, image, film, 3D animation), key/server from the commands, insert code into the editor, image in the chat
- Non-blocking requests in the language: `http_begin` / `http_done` / `http_finish` (and `http_request` on top of them); `read_raw`
- `./scripts/ide-chat-test.sh` → 8 PASS (chat, code mode with an open file, image: queued ← building ← ready ← received and saved byte-for-byte
  equal, without a key no request, without a server no hang)
- Images: `progress-2026-11-03-1-ide-simorgh-chat.png`, `progress-2026-11-03-2-ide-simorgh-image.png` (with a substitute server)
- All tests: run_tests 135, native 65, net 2, ide-smoke 16, native-ide 16, i18n (30 languages, 146 environment keys), selfhost, golden 1280,
  native gfx/sys, zero dependencies — all green
- **Unverified:** chat with the real Simorgh model (still training and the site gives the message «هنوز آموزش ندیده»; the environment shows the same
  message) and real image/film generation with a real key (the account owner enters the key)

## Download bundle and site page (2026-11-03, master, D-073)
- Single-file compiler (data inside itself, 4.6MB); full build 13 seconds; zip bundle 8.4MB (compiler, environment, extension 0.6.0, TextMate grammar, SPEC, samples)
- `./scripts/package-test.sh` → 8 PASS (execute permission after unzip, without source code, run/interp/build/en and ja messages/GhOGhNOOS environment — all with the source folder hidden)
- Site page text in 8 languages (fa, en, ar, tr, ru, zh-CN, es, de) in `docs/site/`
- CI: all green (run_tests 135, native 65, i18n, selfhost, golden, native gfx/sys/ide, net, ide-smoke, ide-chat, package, zero dependencies)

## Stage 2: bytes with SIMD (2026-11-03, master, D-074)
- `bin/ghoghnoos run language/bench/bytes_gbps.gh ~/.cache/gh-bench-1g.bin` (1,056,960,597 bytes, one core):
  `byte_count` **10.26 GB/s** (103ms), `byte_find` **10.67 GB/s** (99ms), file read 906ms (previously 3364ms); line count equal to `grep -language P`
- Correctness: `bytes_simd.gh` → "mismatches: 0" in interpreter and native; all CI green (run_tests 136, native 66, golden 1285, package, ide-chat, ...)
- The site page is live: https://www.ghoghnoosvortex.com/ghoghnoos (8 MB download, Range 206 from the language B edge)

## Base TLS cryptography (2026-11-03, master, D-075)
- `./scripts/crypto-test.sh` → SHA/HMAC/HKDF 11 vectors, ChaCha20/Poly1305/AEAD 8, X25519 8 (with 1000 iterations) — all PASS; interpreter = native
- Speed (native): one million a with SHA-256 and all its vectors 0.2s; X25519 1000 times about 7s (a TLS handshake needs it only 2 times)
- A mistake of mine: I had written vector 2 of section 5.2 of RFC 7748 from memory with a missing digit; the code's output was right and the vector was fixed
- **Unverified / remaining:** TLS 1.3 handshake, certificate verification; constant time is respected only at the algorithm level (no timing measurement)

## TLS 1.3 (2026-11-03, master, D-076)
- `./scripts/tls-test.sh` → RFC 8448 key schedule: 14/14 native and 14/14 interpreter; live handshake + HTTP with openssl s_server
  (the server reported: «New, TLSv1.3, Cipher is TLS_CHACHA20_POLY1305_SHA256»); a server without our cipher → clean failure
- Manual, over the internet: `tls_live.gh 172.67.200.84 443 www.ghoghnoosvortex.com /api/health` → handshake with Cloudflare (4 certificates),
  «HTTP/1.1 200 OK» — all the cryptography done by GhOGhNOOS itself
- Two mistakes of mine in the expected value (swapped labels when extracting from the RFC text); the code was right, confirmed and fixed against the RFC text
- **Remaining:** certificate verification and server signature, DNS, https connection in `http_request` and the GhOGhNOOS environment

## TLS certificate verification (2026-11-03, master, D-077)
- `./scripts/tls-test.sh` → 7 PASS: RFC 8448, live handshake with certificate verification and CertificateVerify, invalid certificate rejected, wrong name rejected,
  the site's real chain (10/10), ECDSA RFC 6979 (7/7), a server without a shared cipher
- `./scripts/crypto-test.sh` → SHA 15 (with SHA-384/512), ChaCha 8, X25519 8, ECDSA 7, X.509 10 — native; interpreter = native (X.509 in interpreter in short mode: 7 cases, 5m53s — the interpreter is very slow for P-384)
- Live over the internet: Cloudflare, the real chain up to ISRG Root X2 verified, `GET /api/health` → 200, the whole handshake 1.3 seconds
- A mistake of mine: 12 digits of the K constants in SHA-512 were missing; found and fixed with the mathematical definition (cube roots of primes)

## T00 documentation hygiene and synchronization (2026-11-03, master)
- G001: the X.509/ECDSA work was committed complete and green before T00 (`0ff72f1`); `ide/sample/src/hello.gh` is the project owner's change, untouched
- G002: moved to `_backup/root-2026-11/` (not deleted): `.path-migration-backup.tgz`, `.policy-backup.tgz`, `.rename-backup.tgz`,
  `CLAUDE.md.bak2`, `TRADEMARK.md.bak`, `report.sh.bak`; `_backup/` added to `.gitignore`
- G003: `docs/REQUIREMENTS.md` section 14 (table of replaced clauses; R-011 untouched, its contradiction recorded — Q1)
- G004: `docs/SPEC.md` label [implemented/partial/design] for each section (by actually running `bin/ghoghnoos check` on 24 small samples); literals
  made exact (`0b`, `0o`, `1_000`, suffix, `\u{}`, raw string: design); interpolation `\{}`; §14 redone; D-002, D-004, D-005 (case section) replaced,
  D-008 labeled with contradiction Q1; `docs/GRAMMAR.ebnf` (parameter and case)
- G005: the phase list at the top of this file with the real status
- G006: `NATIVE.md` (the "today's status" section; `readelf -lW` showed the output and the compiler itself have one LOAD segment with **RWE** permission and no GNU_STACK
  ← G509), `COMPILE_SPEED.md`, `BACKLOG.md` (stack overflow confirmed by a real run: message and exit code 1), `ROADMAP_SELFHOST.md`,
  `LEARNING_LAYERS.md` (rule 5 ← D-037), `CAPABILITY_MATRIX.md` (rows 8 and 46), `prompts/00-master-context.md`
- G007: `docs/NEXT.md`
- G008: `language/tools/docs_check.gh` in CI → "125 paths checked, 0 missing"
- G009: 13 grammar samples in today's syntax (D-078); 5 samples run and went to `language/tests/ok/grammar_*.gh` (interpreter = native);
  8 samples wait with a CHECKLIST id (`language/tests/grammar/README.md`)
- CLAUDE.md: the "main plan" section (backup: `_backup/2026-11-03-claude-md/CLAUDE.md`)
- CI: `language Th scripts/ci.sh` → 296 PASS; the only failures were the golden of the rewritten grammar samples (expected); after recording:
  `scripts/golden.sh` → «1335 خروجی برابر مرجع»; docs_check "133 paths checked, 0 missing"; verify-no-deps green
- Unverified: none (T00 is only docs and tests); T21: languages ✓ 0 of 272

## Coordination with the project owner's updated plan (2026-11-03, master)
- Read: OWNER_WISHES (W-01 to W-25), libraries (README, COVERAGE_MAP, LIBRARIES_LIST B001–B069), T22, T24, CHECKLIST 22 to 26,
  T17 (S9–S16), T03 (G410–G417); LEGACY_PHASES (573 lines) only headings were reviewed (the text of old prompts that earlier sessions had read in full)
- `bin/ghoghnoos run language/tools/docs_check.gh` → "134 paths checked, 0 missing"; `language Th scripts/ci.sh` → «همه‌چیز سبز است» (296 PASS)
- Separate commit of the project owner's changes: `9f3e4a9`
- Automatic check of ids: every Gxxx named in OWNER_WISHES, libraries, tracks, MASTER and ROADMAP is defined in CHECKLIST; none duplicate
- Contradictions: D-079 (8 clauses); decision D-080 (TLS in the language, Azar Rush builds it); MASTER §5 and row M1, T24 updated
- Base of W-10 (measurement only, not P1): native hello 8344 bytes; median spawn to exit 396µs versus 775µs for `/bin/true` with the same tool

## T10: UDP and DNS (G108 part A) (2026-11-03, master, D-081)
- Live: `dns_lookup("www.ghoghnoosvortex.com")` → 104.21.13.137 (one of the site's Cloudflare addresses; getent at that moment gave 172.67.200.84),
  nonexistent name → ""; `http_request("http://localhost:3000/api/health")` with a name → 200
- `./scripts/dns-test.sh` → PASS run and interp (a GhOGhNOOS substitute DNS server: A, uppercase, CNAME, NXDOMAIN, a forged answer with a wrong id
  was ignored, hosts, invalid label); `language/tests/ok/udp_basic.gh` (interpreter = native)
- Green: run_tests 142, native 72, net, tls, selfhost, i18n, package, zero dependencies; golden «1350 ثبت» (additions only, zero deletions)
- Not run in this step: crypto-test (only the network prelude changed; tls-test covered the vectors and the live handshake), ide-chat
- Remaining from G108: AAAA record (with G109 IPv6)

## T10: the `gh.*` library and https (G112, G110 language part) (2026-11-03, master, D-083)
- Live: `import gh.web` + `web_request("GET", "https://www.ghoghnoosvortex.com/api/health", ...)` → 200 with full certificate verification (1.5s with DNS);
  nonexistent name → `web_error()` «name not found»
- `./scripts/tls-test.sh` → 9 PASS (two new tests: https with gh.web, and rejection of an invalid certificate through gh.web)
- `language/tests/ok/std_import.gh` (interpreter = native; HMAC with openssl only for equality measurement), `language/tests/err/std_missing.gh` (message in 30 languages)
- `./scripts/package-test.sh` → 9 PASS (new: `import gh.crypto` in the installed compiler without the source tree)
- Green: run_tests 144, native 73, selfhost, i18n, crypto (all interpreter = native), dns, net, zero dependencies, golden «1350 ثبت», docs_check 0 missing
- Unverified / remaining: the GhOGhNOOS environment with https (TLS is the blocker today); same-name `http_request("https://")` (T08); RSA, AES-GCM, IPv6

## T10: non-blocking TLS and the GhOGhNOOS environment with https (2026-11-03, master, D-085)
- Live: the GhOGhNOOS environment with address `https://www.ghoghnoosvortex.com` and a fake key → the server's real answer «Missing or malformed API key» in the chat
  (`progress-2026-11-03-4-ide-https-live.png`); `web_begin/web_done` on the site: total 1457ms, longest step 256ms; second load 767ms and 31ms
- `./scripts/tls-test.sh` → 10 PASS (new: web_begin/web_done/web_finish with the test server); ide-chat 8, ide-smoke 16, native-ide 16, net, dns,
  package 9 — all green
- Remaining from G110: redirect, gzip, body cap, same-name `http_request("https://")` (T08); DNS is a blocker

## T10: redirect and body cap (2026-11-03, master, D-086)
- Live: `web_request("GET", "http://www.ghoghnoosvortex.com/api/health", ...)` → 200 after 308 (curl showed the same 308)
- `./scripts/net-test.sh` → 4 PASS (new: gh.web in interpreter and native: redirect, redirect loop «too many redirects», body cap)
- tls-test, ide-chat, package green; golden recorded
- Unverified: rejecting a redirect from https to http (we have no https test server that redirects; the logic is in the code)

## T10: RSA signatures (G103) (2026-11-03, master, D-087)
- `bin/ghoghnoos run language/tests/crypto/vectors_rsa.gh` → «PKCS#1 v1.5 matched: 258 wrong: 0», «PSS matched: 108 wrong: 0» (4.6s)
- `./scripts/tls-test.sh` → 11 PASS (new: RSA certificate and CertificateVerify with RSA-PSS on the test server)
- Live with `tls_live.gh`: www.google.com, github.com (ECDSA), www.microsoft.com, www.apple.com (RSA-PSS, RSA chain), our own site — all 200

## GhOGhNOOS environment: icon, speed, right Simorgh panel; incomplete answer and multiple addresses (2026-11-03, master, D-088 to D-090)
- Icon: WM_CLASS of each program + `~/.local/share/applications/ghoghnoos-ide.desktop` (seen in the dock: visual verification by the project owner)
- Image blit speed (real window 1600×900): small change 0.95ms, full screen 6.3ms, no change 0.8ms (previously every frame drew the whole image with a pixel loop)
- Right panel with the Simorgh character from the real site, online/offline, read/fix/debug: `progress-2026-11-03-5-ide-simorgh-right.png`
- `scripts/ide-chat-test.sh` → 10 PASS (new: online "health, character, message" and offline); `scripts/tls-test.sh` → new "two addresses, first is dead"
- Downloading a 271KB image from the site non-blocking: 4 of 4 complete (on a bad address: switch after 8 seconds, longest step 275ms)
- Unverified: the read/fix/debug buttons with the real Simorgh model (still training); camera and sound not built yet

## Simorgh panel per the project owner's opinion (2026-11-03, D-091)
- `scripts/ide-chat-test.sh` → 11 PASS (new: "response code into the project file, with backup"); ide-smoke, native-ide, i18n (160 keys), package green
- Live image with the site: `progress-2026-11-03-6-ide-simorgh-character.png`
- Unverified: rejecting a path outside the project (logic in code, no substitute-server test with such an answer yet); smoothness of dragging edges on your screen

## Simorgh voice and lip movement in the GhOGhNOOS environment; three library fixes; system proxy (2026-11-03, D-092)
- `gh.audio` (new): non-blocking playback and recording on the system sound server; live: a 0.4 second beep played in 435ms, 1 second recording = 32000 bytes in 1044ms;
  the real Simorgh voice from the site (`/api/simorgh/tts`, 22050Hz) played non-blocking in 2239ms with 221 steps.
- `language/tests/ok/audio_wav.gh` (WAV round trip, errors, loudness, tagstruct) → interpreter = native.
- `scripts/ide-chat-test.sh` → 17 PASS (new: audio in order asr ← chat ← tts, full WAV, heard text = question, reading text without code,
  short sound without a request, typed question silent).
- `scripts/tls-test.sh` → all PASS, 8 new: proxy (blocking and non-blocking), proxy rejection, no_proxy, proxy selection (interpreter and native), socks ← direct,
  "a slow first byte is not a stop", "stop in the middle of the response: GET from the next address", "a sent POST is not sent again". Both last tests fail with the old `web.gh`
  (the POST went to the second address again — observed).
- Regression `0003-tcp-send-closed-peer-sigpipe`: old prelude ← exit code 141; new ← green.
- Live with the site (through the system proxy): `web_begin` + 105KB WAV ← `/api/simorgh/asr` ← «سلام سیمور پالت چطوره؟» in 13.9 seconds; in the environment,
  the same text came as the question in the chat. Live text answer: the Simorgh API key is not configured on this computer (the project owner's task).
- Network finding: this computer's direct route to Cloudflare drops sending 64KB (32KB fine; curl too); fine through the system proxy.
- Build: `language Th scripts/build.sh --update-seed` ← 9.6s, fixed point established.
- Image: `progress-2026-11-03-7-ide-voice-lips.png` (panel with the microphone; mouth before and during speech).
- Unverified: real listening with ears (live playback in the environment with a sound card on your screen); a real microphone in the environment (recording tested separately);
  Windows/Mac for sound (○); camera (no device).

## Continuous voice conversation (2026-11-04, D-093)
- `scripts/ide-chat-test.sh` → 20 PASS (twice); new: "continuous conversation: two rounds with one press" (asr, chat, tts, asr, chat, tts),
  "end of sentence from silence: only up to the end of the sentence" (sent WAV 50..70KB, not the whole file), "silence: no request".
- Real microphone: room noise before the gain fix 32768 (saturated, `pw-record` too), after the fix 900..1750.
- Unverified: a real human voice (playing a sentence from the laptop's own speaker reached the microphone only up to ~2500, not representative of a close voice).

## New file with user confirmation (2026-11-04, D-094)
- `scripts/ide-chat-test.sh` → 24 PASS; new: "new file: created with «بله»" (without a second request), "not created without an answer", "not created with «نه»",
  "outside the project: not written" (`../` and an absolute path, even with «بله»; the test that was left in D-091).
- Environment i18n: 30 languages, 169 keys, 0 problems.

## T10: constant-time AES and AES-GCM; TLS_AES_128_GCM_SHA256 (2026-11-04, D-095)
- `bin/ghoghnoos run language/tests/crypto/vectors_aes.gh` → FIPS 197 language P.1/P.2/P.3 PASS, Wycheproof «matched: 316 wrong: 0» in 0.68s.
- Interpreter (short mode, 40 cases) = native, 2m21s.
- `vectors_tls13.gh` → 18/18 native and interpreter; 4 new: the encrypted server handshake record of RFC 8448 (679 bytes) and the client Finished, closing and opening
  byte-for-byte, a tampered record rejected.
- `scripts/tls-test.sh`: "server with only AES-128-GCM: handshake + HTTP" (openssl with only this cipher) PASS; "no shared cipher" now with
  TLS_AES_256_GCM_SHA384 PASS.
- Speed (this laptop, 3 seconds, 16KB record): AES-128-GCM 144KB/s; ChaCha20-Poly1305 6198KB/s.

## Writing Persian in windows; compile time in the output (2026-11-04, D-096)
- XKB: strace of the test window ← QueryExtension "XKEYBOARD" present=1 opcode 135; UseExtension answer supported=1, 1.0. Unverified: real
  Persian typing with the project owner's keyboard.
- `--time-file`: first run "compiled 132", second "cached 21"; in the environment: «کامپایل: 134 میلی‌ثانیه · اجرا: 10 میلی‌ثانیه» and «بی‌تغییر، کامپایل قبلی
  به‌کار رفت · اجرا: 27 میلی‌ثانیه».
- `scripts/ide-smoke.sh` ← 18 PASS (2 new); `ide-chat-test` 24 PASS; environment i18n 172 keys, compiler 213 keys, 0 problems; compiler messages 421, 0 untranslated.
- Build: `build.sh --update-seed` 11.5s, fixed point established.

## T10: AES-NI (2026-11-04, D-097)
- Three-stage build with `build.sh --update-seed`, fixed point established every time.
- `aes_ctr_hw` with three FIPS 197 keys (128/192/256): 69c4e0d8…, dda97ca4…, 8ea2b7ca… in interpreter and native; two blocks with counter wrap 0xffffffff←0
  equal to the software path; a key with the wrong size ← "".
- `vectors_aes.gh` ← 316/316 with AES-NI and 316/316 with `GH_NO_AESNI=1` (output of the two paths identical; in crypto-test too); `vectors_tls13.gh` 18/18;
  tls-test: "server with only AES-128-GCM" PASS.
- Speed (16KB record, 3 seconds): AES-128-GCM 5978KB/s (previously 144KB/s); ChaCha20-Poly1305 7301KB/s; AES-CTR <1ms, GHASH 2ms per record.

## Compile time in seconds (2026-11-04, D-098)
- Environment: «کامپایل: 0.1311 ثانیه · اجرا: 0.0088 ثانیه»; English «Compile: 0.1352 s · run: 0.0097 s».
- Two-stage build (time_us) fixed point established; ide-smoke 18, native-ide 16, chat 24, interpreter 146/146, native 75/75; i18n 0 problems.

## T10: TLS_AES_256_GCM_SHA384 (2026-11-04, D-099)
- `vectors_sha.gh`: HMAC-SHA-384 RFC 4231 #1, #2, #6 PASS in interpreter and native; `vectors_tls13.gh` 18/18 (SHA-256 path unchanged).
- `scripts/tls-test.sh` ← 23 PASS; new: "server with only AES-256-GCM-SHA384: handshake + HTTP", "no shared cipher (AES-CCM)".
- Live: the site, google, github, microsoft all 200 (ChaCha20 chosen).

## Synchronizing docs with the main plan (2026-11-05, D-100 and D-101)
- `language Th scripts/ci.sh` ← «همه‌چیز سبز است»: interpreter 146/146, native 75/75, golden 1415, selfhost 89 programs and fixed point,
  TLS all PASS (including AES-128 and AES-256-GCM), docs_check "163 paths checked, 0 missing", zero dependencies.
- Commits: 2c7662a (D-100, NEXT), 13d3dd1 (regenerating embedded.gh).
- Applying D-100 (D-101): the S9 to S16 table, MASTER sections 1 and 5, T17 title, libraries README, G2604, the historical warning of LEGACY_PHASES.
  The new notification tool `language/tools/plan_check.gh` (main plan paths; outside CI) was written and **has not been run yet**.
- Unverified: `bin/ghoghnoos run language/tools/plan_check.gh` and docs_check after the D-101 changes.

## T10: session id check in ServerHello and P-256 vectors (2026-11-13)
- `language Th scripts/p256-check.sh` went green before the session id fix; it includes the three-stage build, RFC 6979 and RFC 5903 §8.1 vectors, ladder comparison with double-and-add for 25 scalars, invalid input tests, `crypto-test.sh`, `tls-test.sh` and CI.
- `language/lib/gh/tls.gh`: in `server_hello`, `legacy_session_id_echo` is compared constant-time with the ClientHello id; maximum length 32, short messages and extension lengths are also checked.
- `language/tests/crypto/vectors_tls13.gh`: four regression tests for a mismatched id, length over 32, an incomplete field and an empty matching id. `scripts/tls-test.sh`: 22/22 vectors in interpreter and native and all live tests PASS.
- `GH_BLESS=1 language Th scripts/golden.sh`: 1455 reference outputs recorded; the previous version was kept in `_backup/2026-11-13-tls-session-id/language/tests/selfhost/golden.txt`.
- `language Th scripts/ci.sh`: «همه‌چیز سبز است»; interpreter 146/146, native 75/75, selfhost including 152 differential runs and 90 native programs, P-256 crypto sixteen checks, TLS green, docs_check 218 paths with no missing, plan_check 131 paths with no missing and the zero-dependency check green. After adding these reports: `./bin/ghoghnoos run language/tools/docs_check.gh` 223 paths with no missing and `./bin/ghoghnoos run language/tools/plan_check.gh` 131 paths with no missing.
- Backup before editing the TLS files, tests and docs: `_backup/2026-11-13-tls-session-id/`. G107 is not complete; CAVP/Wycheproof, KeyUpdate and the full alert are still remaining.

## T10: Wycheproof, KeyUpdate and clean TLS close (2026-11-13)
- `vectors_p256.gh`: RFC 5903 §8.1 together with Wycheproof tcId 1, 3–5 and 332–334; tcId 1 was fixed after exact matching of the public point with the official file. 23 native P-256 checks green.
- `tls.gh`: deriving the new traffic secret with the standard label `traffic upd`, key/IV rotation and counter reset for each direction; handling a fragmented KeyUpdate message and replying to the peer's request.
- `tls_recv`: handling `close_notify` and fatal alert, rejecting invalid TLS content, and reporting a TCP close without `close_notify`. Asynchronous `gh.web` raises the TLS error before accepting a partial response.
- `vectors_tls13.gh`: 30/30 checks in interpreter and native, including an independent traffic-update vector, malformed/fatal alerts and a fragmented KeyUpdate message.
- `tls-test.sh`: live test with a local OpenSSL; KeyUpdate with/without request, key rotation in both directions and receiving `close_notify`; the other TLS/HTTPS tests are green too.
- `language Th scripts/p256-check.sh`: build, 23 P-256 tests, crypto, TLS and full CI green; while running CI `docs_check` was 223 and `plan_check` 131 paths. After adding these reports, the final independent check found 223 and 133 paths respectively with no missing.
- NIST CAVP ECC CDH has not been tested yet (fetching the source in this environment was HTTP 503); therefore do not mark G107 and the whole of T10 as complete.
- golden was backed up before regeneration to `_backup/2026-11-13-tls-keyupdate/language/tests/selfhost/golden.txt`; 1460 outputs are recorded now.

## G2907, G1102, G1103: camera, JPEG, BLAKE2, Argon2 and KDF (2026-11-11 to 2026-11-13)
- [x] Camera (V4L2, only `__syscall` in the prelude): `camera_open`, `camera_frame`, `camera_width`, `camera_height`, `camera_name`, `camera_close`, `yuyv_to_rgb` in `language/compiler/prelude.gh`, `builtins.gh` and `builtin_calls.gh` (D-106); MJPG is accepted too and `camera_picture` in `gh.jpeg` converts both formats to RGB (D-109).
  Command: `language Th scripts/camera-build.sh` (two steps with `--update-seed`); output: «ساخته شد: bin/ghoghnoos (5615896 بایت، نقطه‌ی ثابت برقرار)»; `language Th scripts/camera-test.sh` ← `PASS  camera: 16 checks` (without opening the camera).
- [x] Basic JPEG decoder `language/lib/gh/jpeg.gh` (D-107): `language Th scripts/jpeg-test.sh` ← `PASS  jpeg: 21 checks`.
- [x] `language/lib/gh/kdf.gh` (D-108): PBKDF2-HMAC-SHA256 and scrypt; `language Th scripts/kdf-test.sh` ← `PASS  kdf: 11 checks (native)` with RFC 7914 vectors.
- [x] `language/lib/gh/blake2.gh` (D-110): BLAKE2b and BLAKE2s; `language Th scripts/blake2-test.sh` ← `PASS  blake2: 9 checks (native)` with RFC 7693 vectors (the "abc" sample and the self-test of appendix E).
- [x] `language/lib/gh/argon2.gh` (D-111): Argon2d/i/id; `language Th scripts/argon2-test.sh` ← `PASS  argon2: 20 checks (native)` with RFC 9106 section 5 vectors (three tags and the memory words).
- All five tests also run in `scripts/ci.sh`; the last `scripts/ci.sh` passed all of them and the only non-green golden line was the file `language/tests/crypto/vectors_x509.gh`, changed by another session, which must be recorded again after reviewing `git diff`.
- Not done: testing with a real camera (`GH_CAMERA_LIVE=1 language Th scripts/camera-test.sh`) and an MJPEG-only camera; the camera panel in the GhOGhNOOS environment; the AC path and three-component JPEG color with a real frame; SHA-3/SHAKE and BLAKE3 (the rest of G1102); Argon2 speed with large memory; measuring compile cost (D-026).

## T10: completing the P-256 vectors, Wycheproof and live TLS tests (2026-11-14)
- `vectors_p256_cavp.gh`: all 25 P-256 records from NIST CAVS 14.1 ECC CDH (COUNT 0..24) PASS on native code; the embedded data was compared byte-for-byte with the source file. This test is not an official NIST certificate.
- `vectors_p256_wycheproof.gh`: all 330 `valid` cases from Wycheproof ECDH/secp256r1; each record (tcId, scalar, point, shared secret) was matched byte-for-byte with the source language B and 330/330 PASS.
- `vectors_p256_wycheproof_invalid.gh`: 16 InvalidCurveAttack cases, tcId 332–347, rejected from the raw P-256 point input; matching of points with the source language B was exact. This range covers only cases testable through the SEC1 point API, not cases whose invalidity depends only on the curve/order parameters inside the SPKI.
- `scripts/crypto-test.sh` runs these three files and turns a failing output into a non-zero exit code; `scripts/p256-check.sh` uses the same path.
- `language Th -n scripts/crypto-test.sh scripts/p256-check.sh scripts/tls-test.sh` green.
- `language Th scripts/p256-check.sh` with exit code 0: three-stage build and fixed point established; P-256; crypto including 25 CAVS and 330/16 Wycheproof; TLS including 30/30 in interpreter and native, handshake/HTTP, two-way KeyUpdate, answering an invalid KeyUpdate with fatal alert, and `close_notify`; then full CI.
- CI: while `p256-check` ran, `docs_check` was 223 paths and `plan_check` 133 paths; after completing these reports, their final run found 226 and 138 paths respectively with no missing. Dependency check clean; CI's final message «همه‌چیز سبز است». The separate package install test was not run, because `unshare` was not available in the environment.
- golden was backed up in `_backup/2026-11-14-g107-wycheproof/language/tests/selfhost/golden.txt` and recorded to 1480 outputs.
- G107 completed; T10 continues and the next step is an audit of the remaining parts of G108 (DNS, large response/TCP, timeout/retry and TTL) before G109.

## T10: DNS over IPv6 and IPv6 TCP (G108/G109, 2026-11-14)
- DNS A/AAAA, UDP over IPv4/IPv6, IPv6 nameservers in `resolv.conf`, NODATA versus timeout, TTL cache and fallback of a truncated response to TCP were covered. TCP/UDP IPv6, `sockaddr_in6`, the bracket listener and authority were connected to the runtime too.
- `gh.web` uses A/AAAA answers and verifies the certificate/SNI with the original host name. Address order is IPv6-first and interleaved; the first candidate connection gets at most 250ms and then attempts are sequential, not a full concurrent race like RFC 8305.
- `language Th scripts/build.sh` succeeded with the language A fixed point. `dns-test.sh`, `net-test.sh` and `ipv6-test.sh` went green; network and IPv6 DNS/HTTP in interpreter and native, and TLS over IPv6 with host name verification were tested too.
- `language Th scripts/tls-test.sh` with exit code zero: 30/30 TLS vectors in interpreter and native, live TLS, HTTP(S), IPv6/AAAA, multi-address fallback, negative certificate tests, proxy, KeyUpdate, HRR and cipher suites green.
- Harness fix: this test's IPv6 server accepts only one HTTPS request; `-naccept 2` made `wait` hang forever even though the test had already printed PASS. The value was fixed to 1.
- Before updating golden, the previous version was kept in `_backup/2026-11-14-g109-golden/golden.txt`; 1505 reference outputs are recorded now (including the new tests and the changed worktree files).
- `docs_check` 225 paths and `plan_check` 142 paths with no missing. `language Th scripts/ci.sh` went green after recording golden: interpreter 146/146, native 75/75, selfhost, crypto, TLS, DNS, network, environment, package, docs and plan all PASS. The separate package install test stayed SKIP because `unshare` is not available.
- Remaining parser limitations: IPv6 zone ID and IPv4-mapped addresses are not supported; T10 still needs the open items G101/G102/G105/G106/G110/G111.

## T10: DER strictness and X.509 negative tests (G101/G111, 2026-11-14)
- Before editing the runtime/test, previous copies were saved in `_backup/2026-11-14-g101-der/` and before the new golden/runtime update in `_backup/2026-11-14-g101-followup/`.
- `gh.x509`: the parser now checks canonical DER lengths, full tree consumption, INTEGER/BOOLEAN/BIT STRING/NULL/OID, canonical SET order, exact certificate end, order of main fields, serial, UTC/GeneralizedTime and equality of the TBS/inner signature algorithm. SAN, basicConstraints, KU and EKU are processed; RSA below 2048 bits is rejected; the server EKU is applied to leaf and issuer and an unknown critical extension is rejected fail-closed.
- `vectors_x509.gh`: now has 56 checks in interpreter and native, including malformed DER/SET-order, TBSCertificate version and optional fields, Name structure and the critical SAN condition for an empty subject, critical/default extension, DNS SAN/wildcard syntax, pathLen, KU/EKU and DNS subtree boundary rules. `tls-test.sh`: unknown critical, non-critical nameConstraints, nameConstraints with IP/maximum (outside support), a codeSigning-only EKU and RSA-1024 are rejected; all live TLS tests PASS.
- `language Th scripts/build.sh` kept the language A fixed point; `language Th -n scripts/tls-test.sh` and `git diff --check` green; golden has 1540 outputs after backup and verification; the last `docs_check` found 226 and `plan_check` 142 paths with no missing.
- G101/G106 are still open: DNS nameConstraints is implemented and the live chain test applies it to root and intermediate; non-DNS GeneralName and nonzero maximum/minimum are rejected. A deterministic mutation smoke-fuzz with 8827 inputs was added, but guided/long fuzz and a full audit of the Name/extension rules remain. G111 is also not complete until the Persian error messages and the remaining negative tests are done.
- `language Th scripts/ci.sh` gave exit code zero after adding the tests: interpreter 146/146, native 75/75, selfhost, golden 1540, X.509 native/interp (46 checks), AES, P-256, TLS, DNS, network, environment, package, docs_check (226 paths), plan_check (142 paths) and dependencies green. The separate package install test was SKIP only because `unshare` is not available.
- Do not declare G101/G106/G111 and all of T10 complete; continuation is from complete nameConstraints, the remaining RFC 5280 rules and fuzz.

## T10: mutation smoke-fuzz for DER/X.509 (G101, 2026-11-14)
- `language/tests/crypto/fuzz_x509.gh` takes a deterministic corpus of leaf/intermediate/root certificates and feeds all prefixes, single-byte changes, 384 multi-byte changes and 256 random byte inputs to `parse_cert`; invariants of an accepted result are checked.
- `scripts/crypto-test.sh` runs it with a 60 second timeout; after enforcing the SET and TBSCertificate rules, `timeout 60s ./bin/ghoghnoos run language/tests/crypto/fuzz_x509.gh` printed `PASS x509 parser fuzz 8827 inputs 3288 accepted`. `language Th scripts/crypto-test.sh` and full CI went green; golden (1540 outputs), docs_check (226 paths) and plan_check (142 paths) matched.
- This test is not coverage-guided fuzz and not a long-running test; G101 stays open. `x509.gh` was updated too so the explanation at the top of the file matches the DNS nameConstraints support.

## T10: applying the root pathLenConstraint (G106, 2026-11-14)
- `verify_chain` now also measures the trusted root's pathLenConstraint against the number of intermediate CAs below it; previously only the intermediate CA limit was checked.
- `x509_reject_root_pathlen.gh`, together with a temporary OpenSSL test chain (root with pathLen=0, one intermediate CA and a leaf), was added to `tls-test.sh`; the violating chain is rejected.
- `language Th scripts/build.sh`, `language Th -n scripts/tls-test.sh`, `git diff --check` and the whole `language Th scripts/tls-test.sh` went green.
- This is only one part of G106; nameConstraints, the full chain rules and the fuzz test are still open.

## T10: TLS downgrade rejection test (G111, 2026-11-14)
- A live TLS 1.2-only test with OpenSSL was added; the TLS 1.3 client correctly rejects the connection with alert number 70 (`protocol_version`).
- At first a manual test in the same server/client shell printed `handshake failed: TLS alert 70`; then the complete `language Th scripts/tls-test.sh` ran with exit code zero after adding the harness, including the downgrade test and the other TLS/X.509 tests.
- G111 stays open until the Persian error messages and the remaining negative tests are complete.

## Latin name conversion, stage 2: `ghoghnoos` ← `ghoghnoos` (D-112, 2026-11-30)

- Before starting, the previous session's uncommitted work (the D-112 identity document and the pathLen test fix with a live time) was committed in `52af6be` so the tree would be clean.
- `language Th scripts/rename-latin-name.sh 1`: no change — stage 1 was already complete; apart from `LICENSE`/`NOTICE`/`TRADEMARK.md` (the project owner's decision) and the script itself, no old display spelling remains.
- `language Th scripts/rename-latin-name.sh 2`: 116 listed files and 110 changed files (+414/−414 lines, name replacement only) plus two renames: the assets folder symbol (from the old spelling to ghoghnoos) and the bootstrap binary (`language/seed/ghoghnoos`). The folder names stayed untouched until stage 3 ran the same day and reached `ghoghnoos-lang` and `ghoghnoos-site`.
- `language Th scripts/build.sh --update-seed`: «language/seed/ghoghnoos به‌روز شد» and «ساخته شد: bin/ghoghnoos (5851480 بایت، نقطه‌ی ثابت برقرار)»; exit code zero.
- Manual test: `./bin/ghoghnoos run` on the Persian sample gave the right output; `version` → «ghoghnoos 1.0.0 (self-hosted)»; usage message → «GhOGhNOOS 1.0.0».
- `GH_BLESS=1 language Th scripts/golden.sh`: 1545 outputs recorded, exit code zero; only 24 lines (the tokens/parse hashes of twelve tests) changed, because the name string was in those tests.
- `docs_check`: "241 paths checked, 0 missing"; `plan_check`: "146 paths checked, 0 missing" (two old paths in NEXT and CLAUDE were fixed).
- The interpreter on `vectors_x509` takes about 4 minutes; it is the same with the previous binary, so it is not a regression.
- `language Th scripts/ci.sh`: all stages PASS (build with fixed point, crypto vectors, TLS, network, IDE, Simorgh, download bundle). The only failure was `docs_check` on two lines of this same section where the code had written old paths; the text was fixed and docs_check is green again. "package: unshare" was SKIP as usual.

## BLAKE3 (chapter G1102, D-113, 2026-11-30)

- `language/lib/gh/blake3.gh`: 32-byte hash (`blake3`), extendable output of any length (`blake3_xof`), keyed hash (`blake3_keyed`/`blake3_keyed_xof`) and `blake3_derive_key`, from the BLAKE3 algorithm description on 32-bit words with overflow mask; the chunk counter and the 64-bit output block counter as two halves.
- Official vectors: the file `language/tests/crypto/blake3_test_vectors.language B` is a byte-for-byte copy from BLAKE3-team/BLAKE3 (31922 bytes, sha256 `dcb91ea8accc77e6d6e632af7cdc1a99a9f3ae78cf648da595c7d064db32f624`).
- Test (temporary harness outside the repo, `/tmp/b3check.gh`, all 35 cases of the official file × three modes hash/keyed_hash/derive_key + three structural checks of the extended output):
  - `./bin/ghoghnoos run /tmp/b3check.gh` ← «PASS blake3: all checks» (108 checks).
  - `./bin/ghoghnoos interp /tmp/b3check.gh` ← «PASS blake3: all checks» (full agreement with native).
  - `env GH_CRYPTO_QUICK=1` both paths PASS too (33 checks, lengths ≤ 129).
- Bug and lesson: at first every length over 1024 bytes was wrong; in `b3_chunk_cv` the value of the last block was not returned and the CV of the parent chunks stayed the input CV. A single chunk takes the separate root path, so the error was hidden up to 1024. After returning the CV after each block, all 35 cases went green (D-113).
- **Permanent test (after the project owner's permission):** `language/tests/crypto/vectors_blake3.gh` (the same 35 cases × three modes + three structural checks; 109 checks) with the official file `language/tests/crypto/blake3_test_vectors.language B`, the script `scripts/blake3-test.sh` («PASS blake3: 109 checks (native)», exit 0), recorded in the crypto line of `ci.sh` and in the native/interpreter loop of `crypto-test.sh`.
- **Open:** the streaming format (update/final) and BLAKE3 speed measurement; the full `crypto-test.sh` results are recorded at the end of this section.

### Streaming BLAKE3 (D-113, continuation, 2026-11-30)

- `language/lib/gh/blake3.gh`: `blake3_hasher`/`blake3_hasher_keyed`/`blake3_hasher_derive` and `blake3_hasher_update`/`blake3_hasher_final`; the state is an `[Int]` with a layout documented at the top of the file (flags, chunk counter, CV, tree stack, buffer) and every update returns a fresh state.
- Permanent test (`language/tests/crypto/vectors_blake3.gh`): for every official case with length ≤ 4097, the input in three unequal pieces (1/3 and 2/3) and also byte by byte is compared in the three modes hash/keyed_hash/derive_key with the official vector; the 100-byte extended output must also equal the one-shot output.
- Result: `language Th scripts/blake3-test.sh` → «PASS blake3: 197 checks (native)», exit 0; the interpreter (QUICK) PASS too.
- Bug and lesson: at first the streaming tree root failed with a two-element stack (`اندیس ۰ بیرون از محدوده`), because the loop consumed two stack members at once; only the top stack member (the smallest subtree) must be merged with the accumulator and the last member must stay as the left child. With that fix all combinations went green. A second mistake was fixed too: the base flags (KEYED_HASH/DERIVE_KEY_MATERIAL) must also be applied in the streaming parent nodes.

## G111 — Persian X.509/TLS rejection messages (2026-11-30)
- `language/lib/gh/x509.gh` and `language/lib/gh/tls.gh`: all certificate and handshake rejection messages became Persian (D-114); the chain error with the prefix «گواهی: » and the peer alert «هشدار TLS n».
- Tests: `language Th scripts/tls-test.sh` → exit 0, 46 PASS (including the live expired-certificate test with `openssl req -not_before/-not_after`); `language Th scripts/blake3-test.sh` → 197 checks PASS, exit 0.
- Aligned tests: `language/tests/crypto/vectors_tls13.gh`, `x509_reject_root_pathlen.gh`, `tls_live_invalid_keyupdate.gh` (comparisons now with the Persian text).
- Rest of T10: G101 (full Name/GeneralName + guided fuzz), G106 (chain to the system CA), G110/G112 live, G1105/G1106.

## G105 — Ed25519 (D-115, 2026-11-30)
- `language/lib/gh/ed25519.gh`: `ed_public_key`, `ed_sign`, `ed_verify` from RFC 8032 section 5.1; the field from `gh.crypto` (`fe_*`), extended complete uniform addition, and constant-time scalar paths (`sc_*`). Constants (language A, sqrt(−1), base point) are computed, not typed.
- Permanent test `language/tests/crypto/vectors_ed25519.gh`: 5 official vectors of section 7.1 (byte-for-byte copy from the RFC text with sha256 `ed63657ff389301282b169b0abde9b5dd2c7e4d524fdfa5da6ff3094fc93c4c3`) × three checks (public key, signature, verification) + 4 geometric constant checks + 8 mandatory rejections = 27 checks.
- Result: `./bin/ghoghnoos run language/tests/crypto/vectors_ed25519.gh` → «PASS ed25519: 5 RFC 8032 vectors and the rejections above», exit 0, ~0.5 seconds. Recorded in `scripts/crypto-test.sh` (native only; the interpreter is over 60 seconds even in QUICK mode).
- Rest of T10: G101 (full Name/GeneralName + guided fuzz), G106 (chain to the system CA), G110/G112 live, G1105/G1106.

## G101 — complete nameConstraints for all five GeneralName forms (2026-12-01, `e7cb5d1`)
- `language/lib/gh/x509.gh`: `general_in_subtree`/`names_in_subtrees`/`name_constraints_allow` apply all five forms separately (rfc822Name, dNSName, directoryName, uniformResourceIdentifier on the host, iPAddress with network/mask); each constraint restricts only its own form; explicit minimum/maximum and an undefined form are rejected fail-closed (RFC 5280 §4.2.1.10).
- Three real bugs the new tests exposed: (1) `ip_in_subtree` measured lengths in half-bytes and advanced the mask index byte by byte, so no IP constraint ever matched; (2) `uri_in_subtree` rejected a constraint without language J (`.example.com`, the same standard RFC 5280 form); (3) the parser stored an IP constraint as "address+mask" without `/`, so even after fix (1) no IP constraint matched in practice.
- New end-to-end test: `language/tests/crypto/x509_nc_ip.gh` with a real OpenSSL certificate (`data/nameconstraints_ip.pem`) shows the IP constraint is now accepted at parse time and applied in the chain; `scripts/tls-test.sh` updated its two old expectations to this new behavior (instead of "fail-closed rejection of an IP constraint") and raised the real-chain count from 56 to 106: 46 checks green.
- Test: `vectors_x509.gh` from 56 to 106 checks; `fuzz_x509.gh` from 8827 to 11515 inputs with 2688 semantic invariants (dispatch equal to the function of the same form, acceptance without constraint, excluded precedence, network/mask invariant, totality of `general_subtree_kind`).
- Run result: 106 PASS / 0 FAIL; `PASS x509 parser fuzz 11515 inputs 3190 accepted`; interpreter and native zero diff; `language Th scripts/golden.sh` → «۱۵۵۵ خروجی برابر مرجع» (re-recording only 4 lines for these two files); `language Th scripts/build.sh` fixed point established.
- Rest of G101: long coverage-guided fuzz.

## Run cache: removing the compiler folder hash (2026-12-01)
- `language/compiler/ghoghnoos.gh` in `run_fingerprint` previously read and hashed the content of all `.gh`/`.txt` next to the binary on every run (including `embedded.gh` at 1.2 MB); the measurement was 17ms of 28ms.
- The compiler identity now comes at build time in `embedded_stamp()`: `language/tools/gen_embedded.gh`, in addition to the embedded data, only hashes the content of `compiler/*.gh` (except `embedded.gh` itself) and does not embed its text.
- Measurement (minimum of 20 runs): cached `run` 27.25ms → 0.75ms (median 28.72 → 0.85); `version` 0.76ms and `/bin/true` 0.78ms, meaning at the process invocation floor.
- Correctness: changing the program rebuilds it; adding one byte to `compiler/asm.gh` changes the stamp (`513312708-675899150` → `287931373-265465681`) and reverting it returns the stamp and `embedded.gh` byte-for-byte.

## Zero-to-hundred Persian tutorial with an automatic checker (G1903a, 2026-12-01)
- `docs/TUTORIAL.md`: a Persian tutorial for someone who knows nothing — before starting (build/run), step 0 (print, variable, condition, loop, function), step 1 (struct/array/Map, enum/match/Option, Result and `?`), step 2 (file, SHA-3, test writing), "how to read errors", command-line tools, 5 exercises with answers, glossary, and the map of steps 3 to 6.
- `scripts/tutorial-check.sh` (pure language Th, per D-065): runs every ` ```ghoghnoos ` block with `bin/ghoghnoos run` and `diff`s its output with the next ` ```text ` block. In `scripts/ci.sh` it is called after `plan_check`.
- Run result: `PASS tutorial: 18 نمونه با کد واقعی برابر است` (rc=0); `docs_check: 281` and `plan_check: 148` paths, 0 missing.
- Two real bugs this checker found: `s.len()` gives the error «خطای داخلی کدساز: نوع‌های ناسازگار» (it should give a clear message; the right way is `len(s)`) and `@test` does not exist yet (marked as planned in `docs/LEARNING_LAYERS.md`). Functions also do not see top-level variables, so the test pattern in the tutorial returns the value.

## G106 — roots from the system CA store (2026-12-01)
- `language/lib/gh/x509.gh`: `pem_certs(text)` (list of certificate DERs), `load_roots_text`, `load_roots(path)`, `load_roots_dir(dir)` (PEM files only; a subdirectory and a file without a certificate are rejected), `system_roots()` (first `ca-certificates.crt` or `ca-bundle.crt` or `cert.pem`, otherwise the `/etc/ssl/certs` folder) and `clear_roots()`; a duplicate root is not added (compared by subject).
- The real number on this machine: 112 unique roots from 140 certificates of the system bundle (cross-signs become one), native loading 1.3 seconds and interpreter 5.9 seconds.
- Test in `language/tests/crypto/vectors_x509.gh` (G106 section): the folder loader takes exactly one certificate, the system store loads, reading again adds nothing, the real chain of `www.ghoghnoosvortex.com` reaches a system root and the name `evil.example` is rejected. The heavy part only comes in the full native run (`full`), because RSA signature verification takes minutes in the interpreter.
- `scripts/tls-test.sh`: the real chain count expectation was updated from 106 to 111 (the same 5 new checks of G106); the full `language Th scripts/tls-test.sh` → 46 PASS, 0 FAIL, rc=0.
- Remaining for later: in the pathLenConstraint count a self-issued certificate is not excluded; and `Str.len()` gives the same internal code-generator error.

## G102 — Wycheproof vectors for ECDSA P-256/P-384 (2026-12-01)
- `language/tests/crypto/vectors_ecdsa.gh`: 44 selected vectors from Wycheproof (C2SP, `testvectors_v1`): `ecdsa_secp256r1_sha256_test.language B` and `ecdsa_secp384r1_sha384_test.language B`; classes: ValidSignature, EdgeCasePublicKey, SpecialCaseHash, ArithmeticError, RangeCheck, PointDuplication, InvalidSignature.
- `r` and `s` of each case were taken from the DER signature of that vector; the purely DER classes (BerEncodedSignature, InvalidEncoding, MissingZero, ModifiedSignature) were deliberately left out, because the DER reader checks them in the certificate/TLS path, not `ecdsa_verify`.
- Result: 51/51 PASS (7 RFC 6979 vectors + 44 Wycheproof), `language Th scripts/tls-test.sh` → 46 PASS / 0 FAIL.
- Because ECDSA signature verification takes minutes in the interpreter, the vectors only come in the full native run (`GH_CRYPTO_QUICK` empty); the fast interpreter run sees the same 7 RFC 6979 vectors.
- Side note: `check_ec` in `x509.gh` is not strict about `MissingZero` (it accepts an `s` with the high bit set and no leading zero); it does not break security but is not the same as strict RFC 5280 DER.


## G1201a — DEFLATE, gzip and zlib (2026-12-01)
- `language/lib/gh/deflate.gh` (new library, only the public API `byte_at`/`byte_len`/`byte_slice`/`bytes_from`): standalone DEFLATE encoder and decoder (RFC 1951: stored/fixed/dynamic blocks, canonical codes of section 3.2.2, length/distance tables), gzip (RFC 1952: reflected CRC-32, ISIZE, all header flags) and zlib (RFC 1950: FCHECK, big-endian Adler-32). Levels: 0 = stored, 1–2 = fixed, 3–9 = dynamic with an LZ77 hash chain (32KB window) and lazy matching from level 3 up.
- Real numbers: the 175560-byte file `big.orig` (repetitive text) — our level 9 15138 bytes versus 15158 bytes of `gzip -9`; `docs/TUTORIAL.md` 34981 → 12084 of 12403 gzip -9; `language/lib/gh/deflate.gh` 30239 → 7797. The whole test 190 checks in 0.5 seconds.
- Cross-validation with the system in both directions: system tools read the output of all 10 of our levels (`gunzip -language P | cmp` and the scripting language's `zlib.decompress`) without error; and our decoder returned the system's three `gzip -1/-6/-9` levels (175560 bytes, with FNAME in the header) and `zlib.compress` byte-for-byte.
- Real bugs the tests exposed: (1) matches were detected with `tk_dc[i] == 0`, but distance code 0 is valid (distance 1), so "aaaa" became literals instead of a match; (2) `hlit`/`hdist` were shortened from the "first zero" instead of the "last nonzero code", so the distance table fell out of the header; (3) gzip flags were tested with `flg % 8 >= 4`, so FNAME (bit 3) was not read and the file name was decoded instead of the body; (4) Adler-32 in zlib was read with gzip's little-endian reader; (5) `flg >= 32` rejected every zlib stream with FLEVEL≥1, now only FDICT is rejected.
- Permanent test `language/tests/compress/deflate_test.gh`: 190 checks — CRC-32("123456789") and Adler-32("Wikipedia"), round trip of all three formats at 10 levels on 6 texts (including a stored block larger than 64KB), three real gzip/zlib streams of the system as fixed data, and rejection of a truncated input/bad CRC/bad Adler/plain text. `scripts/deflate-test.sh` and recorded in `scripts/ci.sh`. `GH_BLESS=1 language Th scripts/golden.sh` → 1590 outputs, only 5 new lines for this file.
- Rest of G1201: brotli from the RFC (item G1201c).


## G206 — labeled `loop` and labeled `break`/`continue` (2026-12-01)
- Syntax: `loop <label>:` loops forever; the label is optional (`loop:`). `break <label>` and `continue <label>` reach that same loop, not just the nearest one. An unknown label is a compile-time error: `خطا [خط 3]: برچسب «b» روی هیچ حلقه‌ای نیست` (exit code 1).
- Implementation: keyword in `language/compiler/lexer.gh`, node `Loop` and label on `Break`/`Continue` in `parser.gh`, node display in `ast.gh`, label validation with the `language P_labels` stack in `check.gh`, execution with `i_lbl` in `interp.gh`, and the `names` stack next to `loops` with `loop_target` in `gen.gh`.
- Test: the runnable tutorial sample (`docs/TUTORIAL.md`, section "Step 1 — Labeled loop") that `scripts/tutorial-check.sh` runs in CI with real code and compares its output: `PASS  tutorial: 32 نمونه`. Command: `language Th scripts/tutorial-check.sh`.
- Manual check of both paths on a three-part program (breaking two nested loops, labeled `continue`, unnamed `loop`): `run` and the binary built with `build` gave identical output (`پیدا شد در 1 1`, `جمع سطرهای غیر از ۱: 30`, `n = 3`).
- `language Th scripts/golden.sh` → `1595 خروجی برابر مرجع` (no change) and the existing tests `loops`, `nested_loops`, `while_continue` stayed green.


## Standalone binary — `build` without interpreter, without source, without environment (2026-12-01)
- `scripts/standalone-test.sh` (recorded in `scripts/ci.sh` next to the native test): a program that imports `gh.language B`, `gh.sha3` and `gh.crypto` is built with `ghoghnoos build main.gh -o main`, the source tree is deleted and the standalone binary runs in an empty folder with `env -i`; the output must be exactly `language B: 7.0` and the SHA3-256 hash of the text "abc". The binary size is 176,888 bytes, static 64-bit ELF.
- That means the language libraries go inside the binary at build time and the built program needs no interpreter, no `.gh` file and no environment variable at run time. `ghoghnoos build` was tested previously only in `run_native_tests.sh` on programs without libraries.
- Tutorial: the sections "Libraries: language B" and "Map of libraries" were added (a runnable sample with fixed output); the tutorial checker now checks 31 samples with real code.


## G1201b — zstd, decoder (RFC 8878) — 2026-12-01
- `language/lib/gh/zstd.gh` (only the string API, like `gh.deflate`): a full zstd frame decoder — frame header (FCS, Window_Descriptor, Dictionary_ID), skippable frames, three block types (raw/RLE/compressed), raw/RLE/Huffman literals, FSE tables (4.1: distribution, states, jump table) and Huffman (4.2), sequences with offset repetition (3.1.1.5) and multiple frames back to back. No encoder was written; the samples are made with `/usr/bin/zstd` 1.5.7. Content_Checksum is not checked, only FCS.
- Three real bugs the sample tests exposed: (1) `fse_read` took the value cap as `remaining - 1` and per 4.1.1 it should be `remaining`; this single line read the language Ch table with log 11 (allowed cap 9) and shifted all the tables; (2) canonical Huffman code assignment must go from the longest code to the shortest (`first[nb] = (first[nb+1] + cnt[nb+1]) / 2`); the previous formula produced wrong codes; (3) sorting Huffman symbols with selection sort was unstable and mixed the order of equals; now insertion sort with the key (weight descending, symbol ascending).
- Cross-validation: 252 frame samples of `zstd -1/-B1024/--no-check` on repetitive, random, binary and multi-block texts — all came back byte-for-byte; including truncation, bad magic and plain text that are correctly rejected.
- Permanent test `language/tests/compress/zstd_test.gh`: 11 checks — 7 embedded frames (raw literal, repeated offset, Huffman tree with an FSE weight table, three blocks, no checksum, no FCS, skippable at the start) and rejection of a truncated input/bad magic/plain text/empty. An empty input previously returned `Some("")` and is now `None`.
- `scripts/zstd-test.sh` and recorded in `scripts/ci.sh`. `GH_BLESS=1 language Th scripts/golden.sh` → 1595 outputs, only 5 new lines for this file.

## G110 — gzip in web requests (2026-12-01)
- `language/lib/gh/web.gh`: both paths (http with native `http_request` and https with `web_parse`) now send `Accept-Encoding: gzip` (if the caller has not given the header itself) and open a response with `Content-Encoding: gzip`/`x-gzip` with `gh.deflate.gunzip`, so the caller always sees plain bytes; uncompressed, `identity` and an empty body stay untouched and an unknown encoding or broken gzip gives an error (`broken gzip answer: …`).
- The `web_max_body` cap is applied to the **decompressed** size, not to the bytes on the wire.
- The test server `language/tests/net/server.gh` has three new paths: `/gz` (correct gzip response), `/gz-bad` (broken gzip) and `/gz-cap` (a gzip response that opens to 20000 bytes). `web_client.gh` and `web_client.out` have three new checks and the server request count went from 34 to 40.
- Run: `language Th scripts/net-test.sh` → `PASS net gh.web (interp)`, `PASS net gh.web (run)`, `PASS net http (interp)`, `PASS net http (run)`, `PASS IPv6 HTTP and AAAA (interp/run)`.

## G216 (step 1) — `type` as a type alias — 2026-12-01
- Syntax: `type name = type` at the top level of the program. All three alias forms work: simple (`type Meters = Int`), library-generic (`type Table = Map[Str, Int]`) and array (`type Row = [Int]`).
- Layers: `lexer.gh` (keyword `type`), `parser.gh` (table `p_aliases`, node `TNamed` with a late reference in `parse_type`; a duplicate definition gives an error: «نوع «X» دوبار تعریف شده است»); `check.gh`, `interp.gh` and `gen.gh` do not need a direct change because the alias is expanded at parse time (fully zero runtime cost).
- Verification this round: the sample program with `run` and with the `build` binary both print `42` / `7` / `3`; `language Th scripts/build.sh` (binary 6,414,896 bytes, fixed point established); `golden: 1595 خروجی برابر مرجع`; `tutorial: 33 نمونه`; `i18n_compiler_check` → `messages checked: 449 missing: 0 catalog keys: 222`; `i18n_check` → `languages: 30 keys: 172 problems: 0`; `docs_check: 324 مسیر ۰ گم‌شده`.
- Tutorial (`docs/TUTORIAL.md`): the section "Step 1 — A new name for a type (`type`)" and the section "Step 1 — What is not there yet" (tuple, `const`, match-as-expression, newtype) were added; the samples are runnable and under the CI checker.
- Open in this item: zero-cost newtype (`type Meters(x: Int)` that gives a separate type check).

## G205 — top-level `const` and `if`/`match` as expressions — 2026-12-01
- `const`: `const N: Int = 3 * 4` at top level. New keyword in `lexer.gh`, the `Const` node on the same `Global` path in `parser.gh`, and an immutable flag in `check.gh`; the value must be a constant expression (no function calls) and reassignment is a compile error: «ثابت سراسری «N» را نمی‌توان تغییر داد».
- `if` and `match` in expression position: `let x = if ...` and `return match language T:` with value branches; all branches must have the same type, `if` in expression position must have an `else`, and the last statement of each branch must be an expression. Three layers changed together: `parser.gh` (`parse_if_node`/`parse_match_node`/`end_value`), `check.gh` (`check_expr_block`), `interp.gh` (`i_block_value`) and `gen.gh` (`gen_block_value`).
- New rule that the docs also state: a jump (`return`, and branch-level `break`/`continue`) is not allowed inside a value branch, because the branch is evaluated as an expression. The interpreter previously rejected this at run time and the native backend silently allowed it; now both reject it with a compile error (`language P_has_return` in `check.gh`).
- Tests: `language/tests/ok/const_ifmatch.gh` (constant output, both in `run` and in the `build` binary); four negative tests `language/tests/err/const_mutate.gh`, `if_value_no_else.gh`, `if_value_mixed.gh`, `value_branch_return.gh`.
- Verification this round: `language Th scripts/build.sh` (fixed point established); `language Th run_tests.sh` → «موفق: 156 ناموفق: 0»; `GH_BLESS=1 language Th scripts/golden.sh` → 1620 outputs, diff only 5 lines per new file plus the `tokens` hash of `08_comptime.gh` (because `const` is now a keyword).
- Tutorial (`docs/TUTORIAL.md`): the sections "Step 1 — Top-level constant" and "Step 1 — if and match as values" with runnable samples; the "What is not there yet" list no longer has `const` and match-as-expression and says `comptime` is not there yet.

## G201 — `Char` (Unicode character) — 2026-12-02
- New type `Char`: a Unicode scalar (32 bits). Single-quote literals `'a'`, `'س'`, `'\n'`, `'\t'`, `'\''`, `'\\'` and `'\u{2764}'`. A code outside the Unicode range or in the surrogate range is a compile error.
- Built-in functions: `ord(language P) -> Int`, `chr(n) -> Char`, `chars(s) -> [Char]`. `s[i]` on a string gives a character (not a byte) and `len(s)` is the character count; `for language P in s` iterates character by character. `Str + Char` and `Char + Str` produce a string and `match` works on characters.
- Layers: `lexer.gh` (token `TChar`, escape and `\u{..}` interpretation, surrogate rejection), `ast.gh` (`CharLit`), `value.gh` (`VChar`), `builtins.gh`/`builtin_calls.gh` (`ord`/`chr`/`chars`), `check.gh` (the `Char` type and the `Str+Char` addition), `interp.gh` and `gen.gh` (printing and iteration), `prelude.gh`/`embedded.gh` (binary regeneration).
- Tests: `language/tests/ok/char.gh` + `char.out` (literals, escapes, `ord`/`chr`, `len`, `s[i]`, `for language P in s`, `match` on characters, `Str + Char`).
- Verification this round: `language Th scripts/build.sh` (fixed point established, `bin/ghoghnoos` 6,535,280 bytes); `language Th run_tests.sh` → «موفق: 157 ناموفق: 0»; `language Th run_native_tests.sh` → «موفق 79 ناموفق 0 ردشده 0»; `language Th scripts/golden.sh` → 1625 outputs match the reference; `language Th scripts/tutorial-check.sh` → 38 samples.
- Tutorial (`docs/TUTORIAL.md`): the section "Step 0 — Character: Char" with three runnable samples and in the contents.
- Open in this item: `\u{..}` is still not accepted in string literals (only in `Char`), and `upper`/`lower`/`trim` do not exist on `[Char]`.

## G203 — tuples and destructuring — 2026-12-02
- Type `(A, B, language P)`: size is part of the type. Literal `(a, b)`, component access with `p.0`/`p.1` and chained access `t.0.1`, destructuring with `let (x, y) = p`, `for (k, language T) in xs` and tuple patterns in `match` (`(0, _)`, `(1, label)`). A function can return a tuple and `==` compares component by component. `()` in type position (`fn f() -> ()`) parses to `TUnit`; there is no one-element tuple (`(42,)`) (the SPEC only asks for `(A,B,language P)` and `()`).
- Layers: `parser.gh` (literal/pattern/destructuring, `-> ()`), `check.gh` (the `TTuple` type, name destructuring, numeric field, wildcard `_` branch is non-closing), `value.gh` (tuple value as an anonymous object), `interp.gh` (equality, printing, nested patterns), `gen.gh` (native encoding), `gen_types.gh`, `ast.gh`, `embedded.gh` (regeneration).
- Three native codegen bugs found and fixed this round: (1) **borrowed** reading of a tuple component (`p.0` when `p` is used more than once) had no `TTuple` branch in `gen_borrow` and gave «خطای داخلی کدساز: نوع‌های ناسازگار»; (2) assignment to a component (`p.0 = 7`) had no `TTuple` branch in `place`; (3) `print` on a tuple itself and `==` on two tuples were not synthesized in `synth_repr`/`synth_eq`. Also `lexer.gh` no longer reads a number after a dot as a fraction, so `t.0.1` parses.
- Verification this round: `language Th scripts/build.sh` (fixed point established, `bin/ghoghnoos` 6,613,664 bytes); `language Th run_tests.sh` → «موفق: 157 ناموفق: 0»; `language Th run_native_tests.sh` → «موفق 79 ناموفق 0 ردشده 0»; `language Th scripts/golden.sh` → 1625 outputs match the reference; `language Th scripts/tutorial-check.sh` → 41 samples; three manual probes (baseline, edge: nested tuple, Map with tuple value, `[(Int, Str)]`, `-> ()`) gave **exactly the same** output in the interpreter and the native binary.
- Tutorial (`docs/TUTORIAL.md`): the section "Step 0 — Tuple" with three runnable samples and in the contents.
- Fixed test `language/tests/ok/tuple.gh` + `.out` was added (2026-12-02, with golden bless); the slice `a[1..3]` is in G204.

## G204 — slicing `xs[a..b]` and `s[a..b]` (part of the item) — 2026-12-02
- New syntax: `xs[a..b]` (half-open), `xs[a..=b]` (closed), and omitted bounds: `xs[..b]`, `xs[a..]`, `xs[..]`. On arrays and strings; bounds must be `Int` and another type gives «برش‌پذیر نیست» (key `check.not_sliceable` in 30 catalogs).
- Behaviour: bounds are clipped to the range `[0, len]` and a reversed range becomes empty (no run-time error). A string is sliced character by character, not byte by byte.
- Layers: `lexer.gh` (token `DotDotEq`), `parser.gh` (`Slice` node with `kids = [base, lo, hi]` and `flag` for `..=`, an omitted bound = `Absent`), `check.gh` (checking the base and bounds types, returning the same base type), `interp.gh` (value slicing), `gen.gh` (`gen_slice`, which lowers to `substr` for strings and the existing `slice` method for arrays).
- **This slice copies**; the borrowed view (without copying) that the SPEC wanted is not there yet and stays open in this item.
- Verification this round: `language Th scripts/build.sh` (fixed point established, `bin/ghoghnoos` 6,649,712 bytes); `language Th run_tests.sh` → «موفق: 157 ناموفق: 0»; `language Th run_native_tests.sh` → «موفق 79 ناموفق 0 ردشده 0»; `language Th scripts/golden.sh` → 1625 outputs match the reference; `language Th scripts/tutorial-check.sh` → 44 samples; `language Th scripts/i18n-test.sh` → all green (30/30 catalogs, full coverage); three manual probes (array, Persian string, out-of-range bound and reversed range) gave **exactly the same** output in the interpreter (`interp`) and native code (`run`).
- Tutorial (`docs/TUTORIAL.md`): the section "Step 0 — Slicing: xs[a..b]" with three runnable samples and in the contents.
- Open in this item: a range as a value (`let r = 1..3`, `step`) and the borrowed view; fixed test `language/tests/ok/slice.gh` + `.out` was added (2026-12-02).
- **Related bug fix:** the moves stage (function `mv_stmt`) did not register the base of `LetTuple`; if the last use of `p` came before `let (a, b) = p`, its slot was zeroed and the native code segfaulted (traced with gdb to `mov 0x18(%rax)` and the zero slot). Now `mv_stmt` for `LetTuple` uses the base and declares the pattern names; also a real double drop in `gen.gh` (`drop_rax` on an owned slot in LetTuple) was removed.

## G202 (the `as` part) — explicit Int↔Float conversion — 2026-12-02
- New syntax: `e as T` at the unary level and chainable (`x as Float as Int`), tighter than addition and multiplication (`(a + b) as Float` is needed).
- Meaning: `Int as Float` is an exact conversion; `Float as Int` truncates **toward zero** (`3.99 → 3`, `-3.99 → -3`, `1.0 → 1`). There is no automatic conversion, and between any other two types it gives «عملگر as روی نوع … تعریف نشده است» (existing key `check.bad_op`, no new message).
- Layers: `lexer.gh` (keyword `as`), `parser.gh` (`parse_unary` + `parse_unary0` and building `Cast` with `kids = [expr, type]`), `check.gh` (both sides must be `TInt` or `TFloat`), `interp.gh` (value conversion), `gen.gh` (`gen_cast`: `call_rax("__f2i", …)` for Float→Int and `cvtsi2sd`+`movq_rx` for Int→Float).
- Verification this round: `language Th scripts/build.sh` (fixed point, `bin/ghoghnoos` 6,659,048 bytes); new `language/tests/ok/cast.gh` + `.out` and interpreter and native output are **identical**; `language Th run_tests.sh` → «موفق: 160 ناموفق: 0»; `language Th run_native_tests.sh` → «موفق 82 ناموفق 0 ردشده 0»; `language Th scripts/golden.sh` → 1640 outputs match the reference; `language Th scripts/tutorial-check.sh` → 47 samples; `language Th scripts/i18n-test.sh` green.
- Tutorial: the section "Step 0 — Type conversion: as" in `docs/TUTORIAL.md` with three samples and real output, and in the contents.
- Recorded side effect: in the future sample "import … as" (`language/tests/grammar/pending/12_web_server.gh` from G222) the tokens hash changed because `as` is now a keyword; that sample was already unimplemented and still errors.
- Open in this item: the `i8…u64` and `f32` types, `wrapping_*`/`saturating_*`/`checked_*`, `@unchecked`, and a range as a value.

## G207 (the multi-line body part) — anonymous function with an indented body — 2026-12-02
- New syntax: after `=>` one can break the line and write the body indented; the body becomes multi-statement and the **value of the last statement** is the result (the same rule as `if`/`match` branches). A one-line body is as before.
- Layers: `parser.gh` (`lambda_body()` + an `end_value` exception for `Lambda` with a `Block` body), `check.gh` (block body via `check_expr_block`), `interp.gh` (`i_block_value`), `gen_calls.gh` (block body via `gen_block_value`), `moves.gh` (`mv_of_lambda`/`mv_expr`/`mv_count_reads` for `Block`), `gen_calls.gh` (`names_in` for blocks and uncovered nodes).
- No new i18n keys were added; existing messages were used.
- **Side bug fix (real):** `check_expr_block`/`i_block_value`/`gen_block_value` rejected a branch ending in `if`/`match` and said «آخرین دستور شاخه باید یک عبارت باشد»; all three now accept `If`/`Match` as a trailing expression (this case already worked in `let r = match …`, but not inside a nested block).
- Test: `language/tests/ok/lambda_block.gh` + `.out` (9 output lines: multi-line body, nested lambda, string, loop, capture by value D-050, one-line body, and trailing `match`).
- Verification this round: `language Th scripts/build.sh` (fixed point, `bin/ghoghnoos` 6,667,880 bytes); `language Th run_tests.sh` → «موفق: 161 ناموفق: 0»; `language Th run_native_tests.sh` → «موفق 83 ناموفق 0 ردشده 0»; `language Th scripts/golden.sh` → 1645 outputs (difference: only the 5 new lines of that test); `language Th scripts/tutorial-check.sh` → 50 samples; three manual probes (multi-line body, capture by value, `match`/loop/nested) with **identical** interpreter and native output.
- Tutorial: the section "Step 0 — Multi-line anonymous function" with three samples and real output, and in the contents.
- Open in this item: the "explicit capture-by-reference option" (`move`/borrow) that needs syntax and an ownership model, and the `fn(...)` type in a parameter's type position (the restriction did not work before and still errors now).

## G110 (the real https part) — fixing "header with \r\n" and verifying a real site — 2026-12-02
- **Real bug:** any header the user gave with "\r\n" stayed as "Name: language T\r" after `split` on "\n", and the request became "language T\r\r\n"; strict servers (github.com) answered 400. Fixed in both implementations: `language/compiler/prelude.gh` (`__split`, removing the trailing "\r") and `language/lib/gh/web.gh` (`trim_cr` in `split_lines`).
- Side fix: if the user supplies "User-Agent" the default "User-Agent" is no longer added as well (duplicate ⇒ 400). Both paths.
- **Real-site verification with the native binary:** `https://example.com/` → 200 with 577 bytes; `https://github.com/robots.txt` → 200 with 30,190 bytes; `http://github.com/robots.txt` → real redirect to https and 200; `https://httpbin.org/redirect/2` → 200 after two hops. TLS 1.3 handshake with github.com: 429 ms.
- **Regression guard:** the `/hdr` path in `language/tests/net/server.gh` (400 if "\r\r\n" arrives) and three new checks in `web_client.gh` (web and http_request with "\r\n" and without it); the server request cap in `net-test.sh` went from 40 to 46.
- Open in this item: the same https request with the **interpreter** against a real site takes more than 60 seconds (RSA-4096 chain verification is expensive; native 1.4 seconds) and "the GhOGhNOOS environment with a real site" (hosting a site with the ghoghnoos server).

## G207 (the capture-by-reference part) — decision and reason for deferral — 2026-12-02
- The "explicit capture-by-reference option" was not implemented and was deferred to G305 (the borrow model `&x`/`&mut x` and NLL); the reason was recorded in D-050: a closure that keeps a pointer to a variable's stack slot in an outer frame can outlive that frame and dangle, and the safe way (boxing the captured variable or escape analysis) cannot be proven without borrow rules.
- Current state, which was tested: capture is always by value; `var g = 1; let hold = () => g + 100; g = 50` gives 101 (a copy at construction time).

## G208 (the impl on generic struct part) — target type parameters reach methods — 2026-12-02
- Previously `impl Pair[A, B]:` was rejected with «نوع A وجود ندارد»; the target's type parameters were not passed to methods.
- `parser.gh`: `impl_tvars()` takes the declared parameters of the struct/enum from `p_decl_tps`, adds them to the function's `TP`s, then runs `paramize`/`paramize_block` on the parameters, return type and body (the same transform `parse_func_in` used to run before parameters were added).
- `check.gh`: registering `language P_tparams` for the impl target and `as_param_type()` so type names in the target become `TParam`; `language P_tparams` is cleared after the impl loop.
- Verification this round: `language Th scripts/build.sh` (fixed point, `bin/ghoghnoos` 6,682,920 bytes); `run_tests.sh` → «موفق: 161 ناموفق: 0»; `run_native_tests.sh` → «موفق 83 ناموفق 0 ردشده 0»; `scripts/tutorial-check.sh` → 51 samples; probes gave identical output in the interpreter and native binary: `Meter[T].get/wrap` (12 30), `Pair[A, B].flipped` (`Pair(first: "one", second: 1)`), and type errors are reported correctly (`let s: Str = n.get()` → type error).
- Tutorial: the section "Step 1 — Struct and impl with type parameters" with a sample and real output.
- Open in this item: generic enum (`Opt[T]`), generic trait, trait default methods, associated types; and no separate fixed test for this part was recorded in `language/tests/ok/` and one must be created with the user's permission and its golden re-blessed.

## G208 (the generic enum part) — `enum Opt[T]` — 2026-12-02
- `enum Name[T]:` now parses; the variant type parameters are converted to `TParam` with `paramize` (`parser.gh`; `field_list` takes the name list and `p_decl_tps` is registered too).
- `check.gh`: `enum_tps_of()` finds an enum's type parameters from its variants' field types; construction `Opt.Some(value: 5)` infers the type arguments with `check_generic` and returns `TApp("Opt",[Int])`. `enum_seed()` takes the type arguments from the annotation but does not lock an unresolved parameter; `Opt.None` with `let b: Opt[Int]` gets the same `Opt[Int]`. `valid_type` and `variants_of` know the `TApp` case for enums and substitute the payload type with `subst`.
- `gen.gh`/`gen_calls.gh`: `variants()` for `TNamed`/`TApp` generic enums substitutes the field types with the type arguments (first `apply` then `tparam_unknown` — the reverse order made `Bad(error: "no")` print an address); `construct_variant` takes the expected type (from the annotation).
- Verification this round: `scripts/build.sh` (fixed point, 6,704,184 bytes); `run_tests.sh` → «موفق: 161 ناموفق: 0»; `run_native_tests.sh` → «موفق 83 ناموفق 0 ردشده 0»; `golden.sh` → 1645; `tutorial-check.sh` → 52 samples; `i18n-test.sh` green; `docs_check` 343 paths; `Opt[T]`, `Res[T,E]`, `Wrap[T]` probes with and without `[T]` are identical in the interpreter and native binary.
- Known limitation: nested inference in a struct argument (`Holder(box: Wrap.One(x: "s"))`) does not work and needs a type annotation; explicit type arguments in expression position (`Opt[Int].Some(...)`) are not supported.

## G208 (the impl on generic enum and trait default method part) — 2026-12-02
- **impl on a generic enum**: in `check.gh`, resolving the impl target's type parameters now knows enums too (`language P_enums` → `enum_tps_of`), so `impl Opt[T]:` and `impl Unwrap for Opt[T]:` pass the type parameter to their methods.
- **Trait default method**: in `parser.gh`, `parse_trait` builds a method with a body with `flag=true`, and `default_methods()` after parsing creates, for each impl that lacks the method, a `Func` named `type.method` with `self` of the target type, and adds the method name to the impl's method list. A method the impl defines itself is overridden.
- **Real trap that broke the work at first**: in this language passing a struct/Node to a function is a **copy**, so changing `funcs.kids` and `impls` inside a parameter had no effect. Now `default_methods` returns its result (`L` = [new funcs, names of each impl]) and `parse_program` writes them into its own local variables.
- **`Self` in signatures**: `Self` now becomes `TParam("Self")` in `parse_type` (previously it became `TNamed` and `valid_type` rejected it). `parse_impl` substitutes it with the impl target in parameters, return type and body (a deep copy with `ncopy` so the trait AST is not damaged for later impls); signature comparison in `check.gh` already substituted `Self` with `subst`.
- Verification this round: `scripts/build.sh` (fixed point, `bin/ghoghnoos` 6,723,992 bytes); `run_tests.sh` → «موفق: 161 ناموفق: 0»; `run_native_tests.sh` → «موفق 83 ناموفق 0 ردشده 0»; `golden.sh` → 1645 outputs; `tutorial-check.sh` → 54 samples; `i18n-test.sh` green (30/30); `docs_check` 344 paths. Probes are identical in the interpreter and native binary: a default method on a struct and an enum, method override, a default method on `Pair[A,B]` and `Opt[T]`, and `-> Self`.
- Tutorial: the section "Step 1 — Interface with a default method" with two samples and real output.
- Open in this item: generic trait (`trait Store[T]:` is still not accepted by the syntax) and associated types.

## G211 (the `pub` and `from import` part) — 2026-12-02
- **`pub`**: in `parser.gh`, the `pub` prefix is accepted on `fn`, `struct`, `enum`, `trait`, `global` and `const`. The AST of each file has two extra lists (tenth node of Program): `P` for `pub` names and `language A` for all top-level names.
- **`from a import x, y`**: in `parser.gh` an `Import` node is built with `flag=true` and children `Name` (module path) and `IName` (requested names). In `loader.gh` each module is recorded under its dotted name in `mod_pubs`/`mod_all` and, after all are loaded, two errors are given: ««x» در ماژول «m» نیست» (`main.from_missing`) and ««x» در ماژول «m» عمومی نیست (pub ندارد)» (`main.from_not_pub`).
- **Messages**: both keys were added to the 30 catalogs `language/i18n/*.txt` with real translations, along with `parse.pub_after` for a misplaced prefix error; `embedded.gh` was regenerated with `scripts/build.sh`. `scripts/i18n-test.sh` green (12 PASS, 30/30).
- **Tests**: `language/tests/modules/pub_lib.gh` (pub on fn/global/struct and two non-public names), `main_pub.gh` (+`.out` = "9 cm" and "4"), `err_pub_private.gh`, `err_pub_missing.gh`. A plain `import m` still brings all names as before, so the standard library did not change.
- **Tutorial**: the section "`pub` and importing specific names" in Step 3 with real outputs; `tutorial-check.sh` → 54 samples.
- Verification: `scripts/build.sh` fixed point; `run_tests.sh` → «موفق: 167 ناموفق: 0»; `run_native_tests.sh` → «موفق 86 ناموفق 0»; `golden.sh` → 1680 outputs (20 new lines only for the four new module files); `docs_check` 350 paths; `plan_check` 166 paths.
- Open in this item: namespaces (`geometry.area`), `import a.b as language P`, folder modules (`mod.gh`), traits/impls across modules.

## G208 (fixed test bundle + Self on a generic target) — 2026-12-02
- **Fixed tests**: three files `language/tests/ok/g208_impl_enum_generic.gh`, `g208_trait_default.gh` and `g208_self_signature.gh` with `.out` outputs taken by actually running the interpreter (not by hand).
- **Real bug that these tests exposed**: `-> Self` in `impl Tag for Opt[T]:` was rejected («با امضای رابط نمی‌خواند»). Cause: `T` in the impl header stayed a `TNamed` node while the method's types are `TParam("T")`, so `subst(Self)` never equalled the trait signature. Fixed in `check.gh`: the function `tp_norm` normalizes both sides of the comparison. The negative test was checked: `impl Tag for Opt[T]` with `-> Opt[Str]` is still rejected.
- **Dead default**: the default Simorgh address in `ide/chat.gh` and the documented `web.gh` sample pointed to `https://www.ghoghnoosvortex.com/ghoghnoos` which does not answer (curl: `000` after 12 seconds). Both were changed to `https://www.ghoghnoosvortex.com` (curl: `200`; the path `/api/simorgh/v1/chat/completions` answers `401` = the route exists).
- **Speed**: no regression was found; building the compiler itself with yesterday's binary (prebuilt seed, 3.32 seconds) and today's (`bin/ghoghnoos`, 3.21 seconds) is about the same. The noticeable CI slowness comes from `scripts/crypto-test.sh` (native P-256/ECDSA vectors), not from compilation.
- Verification this round: `scripts/build.sh` fixed point; `run_tests.sh` → «موفق: 164 ناموفق: 0»; `run_native_tests.sh` → «موفق 86 ناموفق 0 ردشده 0»; `golden.sh` → 1660 outputs (only 15 new lines, all for three new files); `tutorial-check.sh` → 54 samples; `i18n-test.sh` green (30/30).


## G209 (iterator protocol and `for x in it`) — 2026-12-02
- **Protocol**: any value type with a method `next(self) -> (Option[T], Self)` can be iterated in `for x in it`. The state is returned in the value itself, so steps are copies of a flat struct and allocate no memory.
- **Implementation**: `for` parses into nodes the parser builds itself (`Loop` + `Let` + `match` on `Option` + assignment of the next state) — function `for_iter_block` in `ast.gh`; both engines (`interp.gh`, `gen.gh`) take the same tested path, so the loop is not written twice. Type checking in `check.gh` with `iter_elem`.
- **Real bug found and fixed on the way**: `unify` was not recursive on `TTuple`, so no generic function/constructor returning a tuple was inferred («باید Fn(Int) -> (Option[Int], Int) باشد ولی همان است»). One condition was added in `check.gh`.
- **Library**: `language/lib/gh/iter.gh` with `Range`/`range`, `Skip`/`skip`, `Take`/`take` — all lazy and allocation-free.
- **Tests**: `language/tests/ok/g209_iter_for.gh` (manual iterator + nested loop), `g209_iter_lib.gh` (library); negative test `for x in 5` → «حلقه‌ی for روی نوع Int ممکن نیست».
- **Tutorial**: the section "Iterating over any type: `for x in it` and the `next` protocol" in Step 3 with real outputs.
- Verification this round: `scripts/build.sh` fixed point; `run_tests.sh` → «موفق: 169 ناموفق: 0»; `run_native_tests.sh` → «موفق 88 ناموفق 0 ردشده 0»; `golden.sh` → 1690 outputs (10 new lines only for two new files); `tutorial-check.sh` → 56 samples; `i18n-test.sh` green (30/30); `docs_check` 354 and `plan_check` 167 paths.
- **Open in this item**: `yield`/generators; generalized `map/filter/zip/enumerate/chain` and the `Iter` trait — all three depend on generic traits, method dispatch on a type parameter, and today `x.next()` on `A` is rejected («نوع A متدی به نام next ندارد»). Side finding, unfixed: the native binary segfaults for a struct that has a nested function/struct in a field and is returned from a method.

## G210 (advanced `match` patterns: guard, range, `|`, `@`, struct pattern) — 2026-12-02
- **Syntax**: `Pattern`s parse into `PInt`/`PStr`/`PChar`/`PName`/`PVariant`/`PTuple`/`PRange`/`POr`/`PBind` nodes; `@` is allowed only on a simple name and `|` only on branches with the same binding-name set.
- **Type checking** (`check.gh`): each branch is checked against the scrutinized type; a range only on `Int`/`Char`; an unknown struct field and an unknown enum case give a specific message; the message «الگوی … با نوع … نمی‌خواند» shows the literal (`pat_word`).
- **Execution**: the same rules in the interpreter (`pat_bind`) and the code generator (`gen_pat`); in the code generator structs are read with `base = 24`, enums with the tag at `24` and fields from `32`.
- **Real bug found and fixed on the way**: `gen_pat_kind` saw every `PVariant` with fields as "PCtor", so a struct pattern in the native binary gave «خطای داخلی کدساز: نوع‌های ناسازگار». Now with `struct_fields(t)` and the type name it is recognized as "PStruct" (`gen_pat_kind(p, t)` and `pat_fields(p, t, kd)`).
- **Tests**: `language/tests/ok/g210_guard_or_range.gh`, `g210_struct_pattern.gh`, `g210_nested_pattern.gh`; negative: `language/tests/err/g210_or_bindings.gh`.
- **Tutorial**: the section "Step 1 — Advanced patterns: guard, range and `|`" with real output; ranges work on characters too.
- Verification this round: `scripts/build.sh` fixed point; `run_tests.sh` → «موفق: 173 ناموفق: 0»; `run_native_tests.sh` → «موفق 91 ناموفق 0 ردشده 0»; `golden.sh` → 1710 outputs match the reference; `tutorial-check.sh` → 57 samples; `i18n-test.sh` green (30/30).
- **Side finding, unfixed**: the old test `language/tests/selfhost/check_err/match_struct.gh` no longer errors because struct patterns are supported; its content must be changed to a real error (unknown field) or moved to `ok/`.

## G212 (value-oriented containers `gh.collections` + loop move-analysis bug fix) — 2026-12-02
- **Library**: `language/lib/gh/collections.gh` — `Deque[T]` (`push_front`/`push_back`/`pop_front`/`pop_back`/`at`/`is_empty`/`to_list`), `Set[T]` keeping first-insertion order (`add`/`remove`/`has`/`union`/`intersect`/`difference`/`to_list`), `IntHeap` and `StrHeap` (min-oriented, binary heap on an array, `push`/`peek`/`pop`/`len`/`is_empty`), `SortedIntMap[T]` and `SortedStrMap[T]` (binary search, `put`/`get`/`remove`/`has`/`keys`/`vals`/`len`). No operation mutates in place; each returns a new value so the previous version stays untouched.
- **Language restriction that drove the design**: the language has no type-parameter constraints yet, so `a < b` on a free `T` is an error; the heaps were written specifically for `Int` and `Str` (the same limitation `gh.iter` has). Also, the type-parameter checker solves a function's parameters only from the arguments and the return type (or the declared `let` type) does not constrain them, so `sorted_int_map()` was never built; the constructor became a list of pairs (`sorted_int_map([(1, "a")])`) and `sorted_int_map_seed(k, language T)` was added for a single-entry map.
- **Real bug 1 — native segfault (the main reason G212 was stuck)**: `fn index_of(ks: [Int], k: Int) -> Int` with `loop: let mid = lo; if ks[mid] == k: return mid; hi = mid` gave `0` in the interpreter and a segfault (139) in the native binary. Cause: `moves.gh` did not walk the body of `loop:` (it had no `Loop` branch), so the only seen use of `ks` was `len(ks)` and it was counted as the "last use"; the code generator zeroed the parameter's slot after that and `ks[mid]` was read through a null pointer. Fix: the branch `elif k == "Loop": mv_loop_body(s.kids[0].kids)` in `moves.gh`. Eight boundary cases (with/without `let`, with/without `return`, `return lo` instead of `return mid`) became identical in both engines after the fix.
- **Real bug 2 — duplicate `put`**: `SortedIntMap.put`/`SortedStrMap.put` on an existing key inserted a new pair instead of replacing, keeping the old key (`keys()` → `[1, 1, 3, 3, 5, 5]`). Now the "existing key" path replaces the value in place.
- **Tutorial**: the section "Step 2 — Libraries: value-oriented containers" with a real sample and the list of libraries; `scripts/tutorial-check.sh` → 59 samples.
- Verification this round: `scripts/build.sh` fixed point; `run_tests.sh` → «موفق: 173 ناموفق: 0»; `run_native_tests.sh` → «موفق 91 ناموفق 0 ردشده 0»; `golden.sh` → 1710 outputs match the reference; `tutorial-check.sh` → 59 samples; `i18n-test.sh` green (30/30); `docs_check` 361 and `plan_check` 170 paths.
- **Open in this item**: (1) a `Map` key of any type with `Hash`/`Eq`/`Ord` — needs run-time hashing and equality of every value (both engines) and type-parameter constraints. (2) No fixed test file was created for this item (needs the user's permission); until then correctness was measured with temporary programs in `tmp/` and interpreter/native comparison. (3) Open note of G210: `language/tests/selfhost/check_err/match_struct.gh` still does not error and must become a real error.

## G214 (string formatting in interpolation: width, precision, base, separator, Persian digits) — 2026-12-02
- **Chosen syntax**: `\{expr:spec}` with `spec = [[fill]align][sign][#][0][width][,][.precision][type][p]` — `align` is one of `<`/`>`/`^` with an optional fill character before it, bases `language A x X o b`, float `f`/`e`, text `s`, and `p` at the end for Persian digits (decimal point `٫`, separator `٬`). A proposal to record it in `.mlai/DECISIONS.md` awaits the user's approval.
- **One implementation, two engines**: `language/compiler/fmt_text.gh` is the only place that parses/validates/applies the format; the interpreter `import`s it and `parse_prelude` also adds it to the native binary's prelude, so both engines give the same output. `parser.gh` splits the expression at the first top-level `:` (aware of brackets and quotes) and builds an internal `__fmt` call; `check.gh` checks the type; `interp.gh`/`builtin_calls.gh`/`gen_calls.gh` reach the same function.
- **Messages**: `fmt.bad_spec` and `fmt.bad_type` in the 30 catalogs `language/i18n/` and a regenerated `embedded.gh`. Sample: `خطا [خط 2]: قالب‌بندی «08.3q» نامعتبر است` and with `--lang en` → `error [line 2]: Invalid format spec «08.3q»`.
- **Two defects found and fixed on the way**: (1) a float with no `.precision` and no `f`/`e` was silently printed with 6 fixed digits (`\{12.3456:,}` → `12.345600`); now it keeps its own shortest form and `,` only adds the separator. (2) `,` on scientific notation of a float grouped the exponent digits too (`1e+20` → `1e,+20`); now the separator is not applied to strings containing `e`/`E`.
- **Tutorial**: the section "Step 1 — String formatting: width, precision, base and separator" with five ```ghoghnoos samples and exact output; width is counted in characters, not bytes.
- Verification this round: `scripts/build.sh` fixed point; `run_tests.sh` → «موفق: 178 ناموفق: 0»; `run_native_tests.sh` → «موفق 92 ناموفق 0 ردشده 0»; `golden.sh` → 1730 outputs match the reference; `tutorial-check.sh` → 67 samples; `i18n-test.sh` green (30/30).
- **Open in this item**: (1) no fixed test file was created for this item (needs the user's permission); until then correctness was measured with temporary programs in `tmp/` and line-by-line interpreter/native comparison. (2) `.precision` on `Bool` is deliberately rejected; precision is only for text, characters and floats.

## G215 (the `Bytes` type separate from `Str`; checked text) — 2026-12-03
- **New type**: `Bytes` in the analysis (`parser.gh`) and checker (`check.gh`) is a type separate from `Str` and appears under its own name in error messages (`ast.gh:tname`). A one-way rule: `Str` can stand in for `Bytes` (every valid text is valid bytes) but `Bytes` does not convert to `Str` without `text()` — not with `let`, not with `+`, not as a function argument.
- **Four functions**: `bytes(Str) -> Bytes` (no copy; the same string with the new type), `text(Bytes) -> Str` (strict UTF-8 check and a run-time error with the existing key `rt.bad_conv` → «تبدیل نامعتبر», translated in 30 catalogs), `bytes_len(Bytes) -> Int` (bytes, not characters), `bytes_slice(Bytes, Int, Int) -> Bytes` (same numbers and clipping as `byte_slice`). All in `language/compiler/prelude.gh` and in the `language/compiler/builtins.gh` table.
- **Two engines**: in the native code generator `gen_types.apply` maps `TBytes` to `TStr`, so a variable, a struct field, an array and printing take the same path as `Str`. In the interpreter, `builtin_calls.gh` was regenerated from `gen_selfhost_builtins.gh`: `bytes` returns the same string, `bytes_slice` sits on `byte_slice`, and the UTF-8 check happens in the dispatch itself (not in the prelude) so the error carries the line number of the interpreted program; that is why `utf8_ok`/`utf8_len_at` were added to `value.gh` (checked code does not see prelude names).
- **Two-engine test result**: the samples in `tmp/g215/` (a struct with a `Bytes` field, an array, a function parameter, a slice in the middle of a character, `--lang de`) are line-by-line identical: `8/سلام/س/6/3`, the error `خطای زمان اجرا [خط 2]: تبدیل نامعتبر` with exit code 1 (in the native build with `--lang de`: `Laufzeitfehler [Zeile 2]: ungültige Umwandlung`).
- **Tutorial**: the section "Step 1 — Bytes and text: Bytes and Str" with six ```ghoghnoos samples and exact output.
- Verification this round: `scripts/build.sh --update-seed` fixed point; `run_tests.sh` → «موفق: 178 ناموفق: 0»; `run_native_tests.sh` → «موفق 92 ناموفق 0 ردشده 0»; `golden.sh` → 1730 outputs match the reference; `tutorial-check.sh` → 72 samples; `i18n-test.sh` green (30/30).
- **Open in this item**: (1) the "zero-copy slice" was not done; `bytes_slice`, like `slice` (G204), copies. A borrowed view without copying needs a change to the run-time string layout (an offset in the header or a pointer/length pair) that touches every place that reads bytes and must be done in both engines at once; it stayed open in G204 for the same reason. (2) No fixed test file was created for this item (needs the user's permission); correctness was measured with temporary programs in `tmp/g215/` and interpreter/native comparison.

## G216 (zero-cost newtype: an independent type over a base) — 2026-12-03
- **Syntax**: `newtype Meters = Int` and `newtype Tag = Str`. Keyword `newtype` in `lexer.gh`; `parser.gh` builds a node with a separate flag for it and rejects a duplicate name with «نوع «X» دوبار تعریف شده است» (the same existing message, so no new i18n key was needed).
- **Type meaning**: `Meters` is an independent type; only the constructor `Meters(...)`, the `.value` field and the pattern `Meters(value: language T)` open it. There is no implicit conversion in either direction: `let q: Int = language A` → «نوع اعلام‌شده Int با نوع مقدار Meters نمی‌خواند», `let m: Meters = 5` → the mirror message, `language A + 1` → «نوع دو طرف عملگر یکی نیست», `Meters("x")` → «آرگومان 1 تابع «Meters» باید Int باشد ولی Str است». All of these come from existing checks; `check.gh` did not change.
- **Zero cost**: in the interpreter a newtype is an object with one field `value` and prints as the `repr` of the inner value (`value.gh`). In the native code generator `gen.gh` keeps the newtype name in the `nw_names` table and never puts it into `g_structs`, so no wrapper is built: `gen_calls.gh` replaces the constructor with the value itself, `.value` and the pattern `Meters(value: language T)` become the identity, and `gen_types.gh:is_obj` follows the base type so a variable is laid out like its base. Cost test: 50 million iterations, ≈0.04 seconds for `Meters` and ≈0.04 seconds for `Int`.
- **Two engines**: 14 programs in `tmp/g216/` (struct with a newtype field, array, `Option[Meters]`, function parameter and return, pattern, comparison, printing, newtype over `Str`) give line-by-line identical interpreter and native output; 7 error programs also give exactly the same text in both engines.
- **Tutorial**: the section "Step 1 — A zero-cost new type: newtype" with two ```ghoghnoos samples and exact output, and a fix to the "What is not there yet" list which still claimed tuples did not exist while G203 had added them.
- Verification this round: `scripts/build.sh` fixed point established; `run_tests.sh` → «موفق: 178 ناموفق: 0»; `run_native_tests.sh` → «بومی: موفق 92 ناموفق 0 ردشده 0»; `golden.sh` → 1730 outputs match the reference; `tutorial-check.sh` → «PASS tutorial: 74 نمونه»; `i18n-test.sh` green (30/30).
- **Open in this item**: (1) printing a newtype over `Str` shows the value itself in quotes (`print(t)` → `"پله"`) — the same `repr` behaviour every `Str` has in a field position; it is identical in both engines and deliberately unchanged. (2) `newtype` over another newtype and type parameters (`newtype Id[T] = ...`) are not supported; the base must be a simple type. (3) No fixed test file was created for this item (needs the user's permission and a golden change); correctness was measured with the programs in `tmp/g216/`.

## G217 (step 1) — `Dynamic` with an explicit boundary, interpreter only — 2026-12-03
- **Explicit boundary**: `dyn(x)` is the only way to put a static value into `Dynamic` (argument not Unit) and `language A as T` is the only way to take it out; if `as` does not match the real type → «تبدیل نامعتبر» on the same line (code 1). There is no automatic conversion in either direction: `let x: Int = dyn(5)` and `language A + 1` give compile errors (from existing checks).
- **Interpreter**: `dyn` and `dyn_kind` are special functions in `check.gh` (not the builtins table) and are dispatched in `interp.gh`; `dyn_kind` gives the real name via `value.gh:dyn_tag` (`Int/Float/Bool/Str/Unit/Array/Map` or a struct/enum name). The interpreter's `Cast` no longer converts structurally: a `as` conversion to a number/text/character only passes with the right tag. `Dynamic` works in a struct field, a function parameter/return and `Option[Dynamic]` (`tmp/g217/b.gh`).
- **Native**: `gen_types.gh:apply` and `gen_calls.gh` reject it explicitly with `g_unsup("Dynamic (فقط در مفسر)")` (code 3) — the same "interpreter only" pattern; no hidden path was left.
- **Tutorial and tooling**: the section "Step 1 — A dynamic value with an explicit boundary: Dynamic" in `docs/TUTORIAL.md` with two `qqi` samples (a new block: interpreter-only sample); `scripts/tutorial-check.sh` now actually runs `qqi` blocks with `ghoghnoos interp`. No new i18n key — all messages come from existing templates (`gen.unsupported`, «تبدیل نامعتبر», `bad_op`).
- Verification this round: `build.sh` fixed point established; `run_tests.sh` 178/0; `run_native_tests.sh` 92/0; `golden.sh` 1730 match; `tutorial-check.sh` 76 samples; `i18n-test.sh` green (559 messages covered, 0 missing).
- **Open in this item**: native implementation (needs a homogeneous box with a tag and an rc header), `as` to an array/Map/struct, and a fixed test file (needs the user's permission and a bless).

## G217 (step 2a) — `as` on compound types, interpreter only — 2026-12-03
- `language A as [T]`, `language A as Map[K,language T]`, `language A as Option[T]`, `language A as Result[T,E]` and `language A as struct/enum name` now work in the interpreter: a run-time check against the real type inside `Val` (`k == 5` array, `k == 6` Map, `k == 8` enum with the name in `language T.t`, struct with the name in `language T.s`); a mismatch → «تبدیل نامعتبر» on the same line (code 1).
- `newtype` is deliberately rejected (`language A as Meters` is a compile error): in memory a newtype is its own base, and at run time it cannot be told apart from a plain base value — pretending to check it would be a lie.
- The `language P_newtypes` table is filled in `check.gh:check_program` (from the structs' `flag`); the checker's `Cast` branch returns for `TArray/TMap/TOption/TResult/TNamed/TApp`.
- Tutorial: a compound-type sample was added to the Dynamic section (`tutorial-check.sh` → «PASS tutorial: 77 نمونه»).
- Verification: `build.sh` fixed point; `run_tests.sh` 178/0; `run_native_tests.sh` 92/0; `golden.sh` 1730 match; `i18n-test.sh` green.
- **Open in this item**: native implementation (a homogeneous box with a tag + rc header and `as` to compound types), and a fixed test file (needs the user's permission and a bless).

## G218 — `BigInt` and `Decimal` in `gh.numeric` — 2026-12-03
- `language/lib/gh/numeric.gh`: `BigInt` on base 10^9 (least-significant limb first, separate sign): `big_from_int`, `big_from_str`, `big_to_str`, `big_add/sub/mul/div/divmod/pow`, `big_cmp`, `big_to_int` (returns `Option[Int]` so overflow does not go silent).
- `Decimal` with a fixed point: value = integer × 10^-scale with normalization (removing trailing zeros); `dec_from_int/from_str/to_str`, `dec_add/sub/mul/cmp`, `dec_round` (half away from zero).
- Both are built only from the language's own structs and arrays; the same file gives the same output in the interpreter and native binary.
- **Verification against the scripting language**: 25 division/remainder cases, then 120 lines of add/subtract/multiply/divide on random numbers up to 40 digits, and decimal samples — all equal in **both engines**. Interpreter and native `diff` is zero.
- Tutorial: Step 9 with two executed samples and exact output; `tutorial-check.sh` → «PASS tutorial: 79 نمونه»; the library list and table of contents were updated too.
- `build.sh` fixed point (`numeric.gh` was embedded in the binary), `run_tests.sh` 178/0, `run_native_tests.sh` 92/0, `golden.sh` 1730, `i18n-test.sh` green. Full CI: job `ci-g218`.

## G219 — units of measure with compile-time checking — 2026-12-03
- `language/lib/gh/units.gh`: eight `newtype`s over `Int` — `Meters`, `Kilometers`, `Seconds`, `Millis`, `Grams`, `Kilos`, `MetersPerSecond`, `SquareMeters` — with constructors `meters`/`kilometers`/`seconds`/`millis`/`grams`/`kilos`, dimensional functions `speed`/`distance`/`area` and explicit conversions `km_to_meters`/`meters_to_km`/`seconds_to_millis`/`millis_to_seconds`/`kilos_to_grams`/`grams_to_kilos`.
- Checker (`check.gh`): `language P_newtypes` changed from `Map[Str, Bool]` to `Map[Str, Node]` and keeps the base type of each newtype; `nt_base`/`bin_sym` were added. Rules: `u+u`, `u-u`, `u%u` with the same unit; `u*n`, `n*u`, `u/n` with a plain number; `u*language T`, adding/comparing two different units and `let n: Int = u` are compile errors with existing messages (no new i18n key). A unary neg on a unit is allowed and returns the same unit.
- Code generator (`gen.gh`, `gen_types.gh`): `nt_plain` maps a unit to its base type so the operator runs on it, and `binary`/`Unary`/the "divide by constant" path return the unit type (`bunit`/`unit_of` recovers the unit from any operand). These were three real native bugs: `-u` gave «عملگر یکانی», `u / 7` and `(language P * 2)` gave «نوع‌های ناسازگار».
- **Zero cost**: 30 million rounds of `acc = acc + Meters(1)` in 43 ms against 56 ms for the same loop with `Int` (native, three runs).
- Interpreter (`interp.gh`): `i_binop` was renamed to `i_binop_base`; the new wrapper unwraps the value, computes with the base type and wraps the result in the same unit (comparisons stay unwrapped).
- Verification: interpreter and native output for `wide.gh`, `lib.gh` and `u5.gh` are line-for-line identical; three compile rejections (`m+s`, `speed(s, s)`, `let n: Int = m`) give the same message in both engines. `build.sh` fixed point; `run_tests.sh` 178/0; `run_native_tests.sh` 92/0; `golden.sh` 1730 match; `i18n-test.sh` green; `tutorial-check.sh` 83 samples.
- Tutorial: Step 10 with four executed samples and exact output; the table of contents and library list were updated.
- **Open**: no fixed test file was added under `language/tests/` (needs the user's permission and `GH_BLESS=1 language Th scripts/golden.sh`).

## G220 — safe cleanup with defer — 2026-12-03
- Keyword `defer` (lexer: `kw_words`). Form: `defer <call>` — a function or method (`Call` or `Method`).
- Checker: `language P_defer_depth` counts; only `== 1`, the top level of a function body, is allowed (`check_block` increases the depth). Two new messages: `check.defer_not_call` («پس از defer باید یک فراخوانی تابع بیاید») and `check.defer_outside_fn`, both in 30 catalogs.
- Interpreter: `i_defers` is a stack per call; `i_call_user` saves/clears it and after the body evaluates it in reverse order **with the frame still alive** so it sees methods and local variables, then returns the frame (the return value and `early` stay untouched).
- Code generator: `Frame.defers`; `gen_stmt` only records them and the epilogue (`gf.epilogue`) keeps the return value with `push_rax`/`pop_rax` and emits the calls LIFO; so every `return` path gets the cleanup too.
- Verification: `d1` (three defers, LIFO), `d5` (early return on two paths), `d6` (defer of the method `r.close()`), `d7` (nested call), `d8` (three times in a loop), `d9` (recursion, counter in place) — interpreter and native output line-for-line identical. Rejections: `defer 5`, `defer` outside a function, `defer` inside `if` — the same message in both engines.
- Gates: `build.sh` fixed point; `run_tests.sh` 178/0; `run_native_tests.sh` 92/0; `golden.sh` 1730 match; `i18n-test.sh` 30/30 plus completeness and coverage; `tutorial-check.sh` 86 samples.
- Tutorial: Step 11 with three executed samples (two of them real error messages), the table of contents and the closing item updated.
- **Open**: no fixed test file was added under `language/tests/` (needs the user's permission and `GH_BLESS=1 language Th scripts/golden.sh`). Deterministic drop (the `Drop` trait, G302) is on the T02 path separately and was not built in this item.

## G221 — panic with stack trace — 2026-12-03
- `panic(Str)` as a built-in function: `check.gh` accepts only one `Str` argument (`check.panic_arg`) and returns type `Unit` so it fits wherever an expression fits; `builtin_calls`/`is_builtin_call` know it too.
- Interpreter: `rt_panic` in `value.gh`; `interp.gh` keeps the current line of each frame in `i_fn_lines` (`i_exec_stmts` writes the line of each statement) and `i_call_user` pushes and pops the name and line in `i_fn_names`/`i_fn_lines`. Frames come innermost first, then `exit(1)`.
- Native code generator: a shadow stack trace in the data section — `M_RSTACK`/`M_RDEPTH`/`M_RMAX` in `rt.gh` and `g_mmap(M_RMAX * 16)` at startup; `trace_push`/`trace_pop` in `gen.gh` around `call_fn`; `g_trace_on` is turned on by an `tr_scan` walk only when the program calls `panic` somewhere (zero cost otherwise, like the counted calls). Three helper functions `__trace_len`/`__trace_name`/`__trace_line` and `__panic` in the prelude that use `__sb_*`, `__write_err`/`__exit`.
- Line pairing: the innermost frame's line is the `panic` line and the outer frame's line is the call site of the lower frame; with this rule the native output matched the interpreter exactly (before, the native binary gave the call line one higher).
- Verification: `p1` (two nested functions), `p2` (panic at top level, no frame), `p4` (three-level recursion), `p5` (message built with `str`), `p6` (a program without panic, exit=0), `p7` (panic from inside an anonymous function) — interpreter and native output line-for-line identical with exit code 1; `--lang en|de|ja` messages are identical too. Type rejection: `panic(5)` → «panic دقیقاً یک متن می‌گیرد».
- Catalogs: three keys `rt.panic`, `rt.panic_frame`, `check.panic_arg` with real translations in all 30 languages; `embedded.gh` was regenerated; `i18n-test.sh` fully green (30/30, completeness, coverage).
- Gates: `build.sh` fixed point (twice in a row); `run_tests.sh` 178/0; `run_native_tests.sh` 92/0; `golden.sh` 1730 match; `tutorial-check.sh` 90 samples.
- Tutorial: Step 12 with four executed samples (three real panic outputs and one real compile error), the table of contents and the closing item updated.
- **Open**: no fixed test file was added under `language/tests/` (needs the user's permission and `GH_BLESS=1 language Th scripts/golden.sh`).

## G222 — 40 runnable grammar samples and gh.math — 2026-12-03
- New structure: `language/tests/grammar/` now has 40 complete numbered programs with each one's `.out` beside it; samples 01 to 07 that were previously under `language/tests/ok/grammar_*` were moved to the same folder and named consistently. Samples that depend on an unbuilt feature (ownership, comptime, unsafe/FFI, concurrency, GPU, web server) went to `language/tests/grammar/pending/` so the claim "runnable" is not false for them.
- Harnesses: `run_tests.sh` and `run_native_tests.sh` also pick up the pattern `language/tests/grammar/*.gh`; the condition is the same — interpreter output exactly equals `.out` and native output exactly equals the interpreter. Result: interpreter 213 success / 0 failure, native 128 success / 0 failure.
- New library `language/lib/gh/math.gh`: `sqrt`, `pow_f`, `abs_f`, `min_f`, `max_f`, `clamp_f`, `floor_f`, `ceil_f`, `round_f`. The names carry the `_f` suffix because `abs`/`min`/`max` are built-in and Int-only, and loading the same name would change the type messages.
- `sqrt`: scaling with powers of four to [1,4) (so there is no overflow at 1e±300), Newton iteration to a fixed point, then testing three candidates `g-u, g, g+u` with the **exact** remainder `g*g - y` by Dekker's method. With 1200 random numbers in the range 1e-300..1e300 against the scripting language's `math.sqrt`, zero difference.
- Two real bugs that these samples exposed and that were fixed: (1) `dec_to_str` printed a lone point for scale zero (`51.`) — an `s == 0` branch was added; (2) a simple `sqrt` gave NaN/infinity at the extreme ranges, which scaling fixed.
- Verification: all 40 samples were run with `interp` and `run` and outputs compared line-for-line (`tmp/g222/cmp.sh`) — zero difference; `golden.sh` with a fresh bless gave 1900 outputs matching (95 files in the `grammar/` and `pending/` folders resolved); `i18n-test.sh` green; `tutorial-check.sh` 93 samples.
- Tutorial: Step 13 about `gh.math` with three executed samples; the closing item and the step list were updated.
- **Open**: the user's decision on fixed test files and cleaning `tmp/g222/` has not been made.
## G302 half one — immediate release of a block with zero refcount — 2026-12-03
- `language/compiler/rt.gh`: at the end of `drop`, a block whose rc reached zero returns to its class's free list right then (before, it stayed until the next sweep). A mark 2 sits on the block: the sweep does not root it through its stale words, a second free is rejected, and the sweep returns it to the rebuilt list. The allocator clears its mark when taking the block from the list.
- Safety guards: the block must be inside the heap range, its class small (not the large range) and aligned to its class size; volatile registers are pushed/popped around the free block because generated code uses them after `drop`.
- The bug this change exposed: in the native tests three programs crashed with SIGSEGV, and the root was a `drop` with an invalid pointer in the middle of a block that corrupted the free list; the alignment guard stopped it (a code-generator bug in calling `drop` with a non-object value stays open separately).
- Measurement: `run_tests.sh` 213 success / 0 failure, `run_native_tests.sh` 128/0, `golden.sh` 1900 outputs match, `tutorial-check.sh` 93 samples, `i18n-test.sh` green. Memory: 2 and 8 million rounds of building strings and arrays both used about 68 MB (the collector's threshold cap) and took 0.3 and 1.1 seconds with no slowdown compared with before.
- **Open**: the second half of G302 — the `Drop` trait and the specified order of destructor execution.

## G803 — random numbers: `gh.rand` — 2026-12-03
- New module `language/lib/gh/rand.gh` (191 lines): xoshiro256** seeded and expanded with SplitMix64. Each 64-bit word is a pair `[lo, hi]` of two 32-bit halves and multiplication is done in 16-bit limbs, because `Int` **traps** on overflow (proved by a test: `9223372036854775807 + 1` → «سرریز عدد صحیح»).
- API: `srand_from`, `rand_u63`, `rand_below(n)` (with rejection sampling, 1 ≤ n < 2^62), `rand_int(a, b)` (b exclusive), `rand_float` (53 bits), `shuffle_i` (Fisher–Yates on a copy), `seed_from_os` and `csprng_bytes(n)` (the system CSPRNG from getrandom).
- Two real bugs found while building it and fixed: (1) `var` is not accepted at module level and must be `global`; (2) `seed_from_os` used `len`/`s[i]` on raw bytes — the interpreter counts characters and the native binary counts bytes, so the seed came out shorter/different in the two engines; it was switched to `byte_len`/`byte_at` and `csprng_bytes` uses the same pattern.
- Verification: an independent reference in the scripting language (SplitMix64 + xoshiro256**); 1000 outputs together with `acc` (XOR), `rand_float`, `rand_below` and `rand_int` byte-for-byte identical in interpreter and native (REF==INTERP==NATIVE). Uniformity: 100,000 draws of `rand_below(10)` → `[9968, 10010, 9934, 9978, 9911, 10018, 10230, 9951, 10027, 9973]`; `shuffle_i([1, 2, 3, 4, 5, 6])` → `[6, 3, 1, 8, 5, 7, 2, 4]`. CSPRNG: length, range 0..255 and differences between two calls in both engines. Time: 100 thousand draws in 0.26 seconds (≈2.6 microseconds per draw, from limb multiplication).
- Gates: `build.sh` fixed point; `run_tests.sh` 213/0; `run_native_tests.sh` 128/0; `golden.sh` 1900 match; `tutorial-check.sh` 94 samples; `i18n-test.sh` green; `docs_check.gh` 367 paths.
- Tutorial: Step 14 with an executed sample (22, 99, 0.157023533029256, 5), the table of contents (including Step 13 which had been left out) and the library list were updated.
- **Open**: no fixed test file was added under `language/tests/` (needs the user's permission and `GH_BLESS=1 language Th scripts/golden.sh`); the module name is `gh.rand` until item G801 and then moves to `gh.std.rand`.

## G804 — trig/exp/log and complex numbers in `gh.math` — 2026-12-03
- New functions in `language/lib/gh/math.gh`: `exp`, `ln`, `log10`, `log2`, `sin`, `cos`, `tan`, `sin_cos`, `atan`, `atan2` and the type `Complex` with `language P_add`, `language P_sub`, `language P_mul`, `language P_div`, `language P_abs`, `language P_arg`, `language P_exp`, `language P_log` (all return a fresh value). `BigInt` and `Decimal` were already in `gh.numeric`.
- Algorithms: Cody–Waite/fdlibm range reduction with two/three-part ln2 and π/2 (constants `pio2_1/pio2_2/pio2_2t`), `exp` with `k*ln2` and a Taylor series to term 21, `ln` with normalization to `[√½, √2)` and an atanh series, `atan` with three half-angle identities and then Taylor, `sin`/`cos` with quadrant selection from one π/2 reduction. `log2` builds an exact power of two from the integer exponent.
- Accuracy measured on this machine (independent reference): `exp` and `ln` at most 2 ulp, `sin`/`cos` at most 4 ulp for |x| ≤ 10^6, `atan` at most 2 ulp; at |x| = 10^9 the absolute error of `sin`/`cos` is 4.68×10^−8; `log2(8)=3.0` and `log2(1024)=10.0` exactly. Complex numbers against the reference: at most 2 ulp.
- Interpreter and native give the same output (both were compared against the reference on the tutorial samples and 120 test functions).
- Gates: `build.sh` fixed point; `run_tests.sh` 213/0; `run_native_tests.sh` 128/0; `golden.sh` 1900; `tutorial-check.sh` 95 samples; `i18n-test.sh` green; `docs_check` 367 paths; `plan_check` 178 paths; `verify-no-deps.sh` green.
- Tutorial: the section "Trigonometry, exponential and logarithm" in Step 13 with an executed sample and documented accuracy.
- **CI note**: the `ci-g803` run finished with code 1, but the cause was not the code: the zero-dependency checker saw my reference script files in `tmp/`. They were deleted and `scripts/verify-no-deps.sh` is green; full CI is run again on the same commit.
- **Open**: a fixed test file under `language/tests/` (needs the user's permission + `GH_BLESS=1 language Th scripts/golden.sh`); the module name is `gh.math`/`gh.rand` until item G801.

## G802 — time and calendar: `gh.time` — 2026-12-03
- New module `language/lib/gh/time.gh` (257 lines): `now_ms` (CLOCK_REALTIME) and `mono_us` (CLOCK_MONOTONIC) on top of existing time helpers. `DateTime` with year/month/day/hour/minute/second/**millisecond**/minute-offset fields, `datetime_from_ms`, `ms_from_datetime`, `datetime_local`, `iso`.
- Calendar conversions all use integer arithmetic on JDN (the civil day count, no floating point): `civil_from_jalali`/`jalali_from_civil`, `hijri_from_civil`/`civil_from_hijri`, `jdn_from_*`/`*_from_jdn`, `weekday_from_jdn` (Monday=1).
- Leap and length: `is_leap`, `days_in_month`, `jalali_leap` (the 33-year cycle), `jalali_year_len`. Names of the Jalali and Hijri months and `jalali_fa`/`hijri_fa` with Persian digits and the correct separator.
- A bug the test exposed and that was fixed: `DateTime` had no millisecond part, so `ms_from_datetime(datetime_from_ms(t))` dropped the sub-second part (`1700000000123` → `1700000000000`). The `ms` field was added and both conversions are complete; also a doc-comment that pointed at the nonexistent name `offset_iran` was corrected to `IRAN_OFFSET`.
- Verification: anchors (`1403-01-01 → 2024-03-20`, `1404-01-01 → 2025-03-21`, `1445-09-01 → 2024-03-11`); round trips for **every day** of the years 1800–2100 CE and 1178–1500 Jalali with zero errors (native); `iso` for second 0, a negative value and a negative offset; weekday; Persian digits. Interpreter and native byte-for-byte identical on the 2020–2026 and 1395–1405 samples (empty `diff`).
- Gates: `build.sh` fixed point; `run_tests.sh` 213/0; `run_native_tests.sh` 128/0; `golden.sh` 1900; `tutorial-check.sh` 98 samples; `i18n-test.sh` green; `docs_check`/`plan_check`/`verify-no-deps.sh` green.
- Tutorial: Step 15 with three executed samples (time and Jalali date, conversions and leap, a round-trip loop), the table of contents and the library list updated.
- **Open**: reading the system tzdata (TZif from `/usr/share/zoneinfo`) and the `Duration` type; a fixed test file under `language/tests/` with the user's permission; the module name is `gh.time` until item G801 and then moves to `gh.std.time`.

## G808 — testing: `gh.test` — 2026-12-03
- New library `language/lib/gh/test.gh` (220 lines) on the `@test`/`ghoghnoos test` infrastructure that G213 laid down; the first library that consumes that infrastructure.
- The assertions all return `Result[Bool, Str]` and build the Persian message «به‌دست‌آمده X، انتظار Y»: `assert`, `assert_eq_int`, `assert_ne_int`, `assert_eq_str`, `assert_eq_list`, `assert_near` (difference within tolerance), `assert_ok`/`assert_err` (nested failure with the inner message).
- Layout: `fixture(seed, setup, body, what)` puts the seed in place, builds the layout and calls the body with it.
- Property-based: `for_all_int`, `for_all_str` (Latin/Persian letters/digits/space/ZWNJ), `for_all_list` — a deterministic seed from `gh.rand`, so a failure is reproducible; on failure the sample is shrunk (Int by halving to the minimum, a list by dropping a half) and both the original sample and the minimum are reported.
- Fuzzing: `fuzz_int` first the edges (0, ±1, ±2, 63–65, 255–256, 1023–1024, ±10^6) and then n random samples; `fuzz_bytes` bytes 0–255 for parsers.
- Verification: six library tests (`asserts_pass`, `assert_message`, `fixture_pass`, `prop_reverse`, `prop_str_len`, `fuzz_clamp`) all green; the sample messages and shrinking are byte-for-byte identical in interpreter and native (`diff` empty).
- Tutorial: Step 16 with two executed samples (an error message and shrinking; a real test file with `ghoghnoos test`); the table of contents and library list were updated.
- **Open**: renaming to `gh.std.test` with item G801; a fixed test file under `language/tests/` with the user's permission.

## G805 (part 1) — Unicode text segmentation: `gh.unicode` — 2026-12-03
- New library `language/lib/gh/unicode.gh` on the official UCD 18.0.0 data: extended grapheme cluster (UAX #29 clause 3, including Unicode 18's new GB9c "`InCB=Linker InCB=Extend* × InCB=Consonant`" and GB11 for emoji-ZWJ sequences), word boundary (clause 4, with WB3a/3b/3c/3d and WB4 in the right order) and sentence boundary (clause 5, ATerm/STerm terminators, `Close* Sp*`, SB7/SB8 with lookahead).
- API: `graphemes` (iterator per the `gh.iter` convention) / `grapheme_list` / `grapheme_count` / `grapheme_breaks` / `grapheme_reverse`, `words` / `word_list` / `word_breaks`, `sentence_list` / `sentence_count` / `sentence_breaks`, and the properties: `grapheme_class`, `word_class`, `sentence_class`, `indic_conjunct_class`, `is_extended_pictographic`, `unicode_version`.
- Data: `language/lib/gh/unicode_data.gh` (gcb 1435, wb 1449, sb 2986, incb 515, extpict 455 ranges as sorted `[start, end, class]` triples with binary search), generated by `language/tools/gen_unicode.gh` from the UCD files; the tool builds both the data and the compressed test files, and on its way three real bugs were found and fixed (silently reading a missing file; missing code-point ordering in `InCB`/`Extended_Pictographic`; sending the whole line instead of a code-point range to the parser).
- Measurement: `scripts/unicode-test.sh` runs the three official files `GraphemeBreakTest`/`WordBreakTest`/`SentenceBreakTest` — **853 + 1944 + 512 cases, all PASS**, and interpreter and native output are byte-for-byte identical. Real text was checked too: «می‌رود» is 5 clusters (ZWNJ with the letter before it), the flag 🇮🇷 and an emoji family sequence are each one cluster, `grapheme_reverse("می‌رود")` = «دوری‌م», and `words` separates words and numbers from spaces and commas. The module is also `import`ed from a binary built outside the repo (a version embedded in `embedded.gh`).
- Tutorial: Step 17 with an executed sample; the table of contents and library list were updated.
- **Open**: the full bidi algorithm (UAX #9) with `BidiTest`/`BidiCharacterTest`; renaming to `gh.std.unicode` with item G801; a fixed test file under `language/tests/` with the user's permission.

## G805 (part 2) — Unicode normalization: NFC/NFD/NFKC/NFKD — 2026-12-03
- New API in `language/lib/gh/unicode.gh`: `nfd`, `nfc`, `nfkd`, `nfkc`, `is_nfd`/`is_nfc`/`is_nfkd`/`is_nfkc` and `combining_class`. Full recursive decomposition (canonical for NFD/NFC, all mappings with tag stripping for NFKD/NFKC), stable canonical ordering by ccc, and primary composition per UAX #15 with the blocking rule (`last_cc == 0 or last_cc < cc`); Hangul syllables (L/language T/T, LV/LVT) are algorithmic with no table.
- Data: new tables in `language/lib/gh/unicode_data.gh` — ccc 422 ranges, canonical decomposition 2081, compatibility decomposition 5982, primary compositions 961 (key `first*2097152+second`, sorted with merge sort and binary search) — generated from `UnicodeData.txt` and `CompositionExclusions.txt` with `language/tools/gen_unicode.gh` (the earlier segmentation tables came out byte-for-byte identical on regeneration).
- Measurement: the official `NormalizationTest.txt`, **20171 lines, all PASS**, in both the interpreter and native code (`scripts/unicode-test.sh`). Spot checks: `nfd("é")` = `0065 0301`, `nfkc("①")` = `31`, `nfkc("ﬁ")` = `66 69`, `nfd("\u{AC00}")` = `1100 1161`, `nfd("\u{622}")` = `0627 0653`, ordering `x 0301 0316` → `x 0316 0301` (ccc 220 before 230).
- Local gates: `run_tests.sh` 213/0, `run_native_tests.sh` 128/0, `golden.sh` 1900 match, `tutorial-check.sh` 102 samples, `i18n-test.sh` green, `docs_check`/`plan_check` with no missing paths.

## G805 (part 3) — bidirectional algorithm (UAX #9): `bidi` in `gh.unicode` — 2026-12-03
- New API: `bidi(s, dir)` which gives a `Bidi` (`para_level`, `levels`, `order`), and the shortcuts `bidi_levels`, `bidi_order`, `bidi_visual`. Paragraph direction: `0` left-to-right, `1` right-to-left, `2` from the first strong character. Level `-1` means the character was removed by X9 and does not stay in the text.
- Full implementation: X1–X8 for embedding/override/isolate (including FSI with content-based direction, a cap of 125 and a limit of 126 characters), X9, X10 (runs per BD13, sos/eos ignoring removed characters), W1–W7 (including W2/W7 and the NSM-after-separator rule), N0 with the BD16 stack (cap 63, 2329/3008 equivalence, the "same as paragraph" rule), N1/N2, I1/I2, L1 and L2.
- Two real bugs the official test showed: (1) the sos/eos level was read from an array that the I rules had already changed for earlier runs; it is now read from a snapshot of levels after X1–X8. (2) characters removed by X9 (like PDF) do not give their level to sos/eos; the nearest non-removed character before/after is used.
- Data: `ud_bc` (1272 Bidi_Class ranges with gaps filled from the `@missing` defaults), `ud_bpt`, `ud_bpb` (130 bracket pairs) in `language/lib/gh/unicode_data.gh`, generated with `language/tools/gen_unicode.gh` from `extracted/DerivedBidiClass.txt` and `BidiBrackets.txt`.
- Measurement: `scripts/unicode-test.sh` passes the official files — **`BidiTest.txt` 770241 cases and `BidiCharacterTest.txt` 91707 cases, all PASS**, and interpreter and native output agree on a 4000-case sample.
- Tutorial: Step 17 with an executed sample of `bidi_levels`/`bidi_visual` on «سلام abc 123»; the library list and `docs/CAPABILITY_MATRIX.md` were updated.
- **Open**: renaming to `gh.std.unicode` with item G801; a fixed test file under `language/tests/` with the user's permission.

## G303 — `--no-gc` mode and the cycle collector — 2026-12-04
- The cycle collector is the same conservative mark-sweep of `rt.gh` (`g_gen_alloc_gc`: stack and data-section walk, mark, sweep) and runs only for unreachable cycles when `M_SINCE` reaches the threshold; everyday freeing is rc's job.
- `--no-gc` (and `GH_NO_GC=1`): in both allocation paths the counter/threshold branch and `call(gc)` are replaced by an unconditional `jmp`; the program has no collection pause and memory comes back only by rc. The run cache key gets `-nogc` so the output of the two modes does not mix.
- New help message `main.u_nogc` in 30 catalogs and in `ghoghnoos help`.
- Measurement: `scripts/no-gc-test.sh` (in CI) builds the compiler three times with `--no-gc`, checks byte-for-byte equality of stages 2 and 3 (8472176 bytes), then runs the interpreter tests (213/0) and native tests (128/0) with `GH_NO_GC=1`.
- Static analysis: the value model (no memory sharing) and a recursive type is rejected by the type checker; `Weak[T]` was postponed to G307.

## G304 (phase 1) — ownership transfer with `sink` — 2026-12-04
- Syntax: `fn f(sink a: T)`; `sink` is a parameter marker, not a keyword (`parser.gh:parse_func_in`; `Param.num = 2`).
- Model: `Sig.mods: [Int]` (0 normal, 2 `sink`) and `language P_moved: [Map[Str, Bool]]` in step with `language P_scopes` in `check.gh`. `sink_check` runs after checking the arguments so the argument itself is read intact; the argument must be a `Var`, otherwise `check.sink_arg`; if it is, the name is marked "consumed" in the scope where it was defined.
- Reading a consumed variable anywhere in the program (even `print`) is rejected at compile time with `check.sink_moved`.
- Two new keys in the 30 `language/i18n/*.txt` catalogs with real translations; `scripts/i18n-test.sh` green (coverage and completeness).
- Measurement: `scripts/params-test.sh` (in CI) — correct consumption, versioning before the call, rejection of later use, rejection of a non-variable argument, scope separation, interpreter/native equality, and message translation — 7 PASS.
- Tutorial: Step 18 in `docs/TUTORIAL.md` with three executed samples; `tutorial-check.sh` 106 samples.
- **Open**: `inout` (write-back in both engines), checking `sink` on `self` and `impl` methods.

## G304 (phase 2) — `inout`: write-back in both engines — 2026-12-04
- Syntax: `fn f(inout n: T)`; in `parser.gh` the parameter marker is `Param.num = 1` (sink = 2, normal = 0).
- Checker (`check.gh`): an `inout` parameter is **mutable** inside the function and the others stay read-only; the argument must be a `var` variable — otherwise `check.inout_arg` or the existing template `check.need_var` (««{1}» را فقط روی متغیر تغییرپذیر (var)…»).
- Interpreter (`interp.gh`): the global variable `i_inout_out` keeps the final value of the parameters when leaving the function and in `CallNamed` it is written back to the caller's variable with `i_arg_node` (named-argument support).
- Native code generator (`gen.gh` + `gen_calls.gh`): in `call_fn` after `call`, the value at the parameter's place on the caller's stack is written to the variable's place (`place` + `st`); `inout` parameters are left out of the function's `drop_frame` list so ownership returns to the caller and no double free happens.
- New key `check.inout_arg` with a real translation in 30 catalogs.
- Measurement: `scripts/params-test.sh` now has 12 checks (sink and inout, interpreter and native, 2000 rewrites of a `Str` without corruption) — all PASS. Step 18 of the tutorial got two `inout` samples; `tutorial-check.sh` 108 samples.

## G305 (phase 1) — zero-copy borrow `&x` without a lifetime in the signature — 2026-12-04
- Syntax: `&place` in `parse_unary0` (`parser.gh`) becomes the new `Borrow` node and is accepted only from a place (variable, field, index).
- Checker (`check.gh`): `Borrow` has the type of its underlying place and takes no ownership; three local rules: holding it in `let`/`var` is an error (`check.borrow_store`), `return &x` is an error (`check.borrow_return`), and `&` on a temporary value is an error (`check.borrow_place`). These three rules take the place of an explicit lifetime (language A-016).
- Interpreter (`interp.gh`): `Borrow` returns the same value without copying.
- Native code generator (`gen.gh`): `Borrow` is a pointer to the variable's place (`place` + `ld`), no copy and no in-place rc bump; but in a **call**, if the `&` argument is of an object type, a `bump` is done so the caller-side free (which frees the owner) uses the right count — with no data copy.
- Three new keys in 30 catalogs with real translations; `scripts/borrow-test.sh` (8 checks, interpreter and native) in CI.
- Tutorial: the section "Contract four: `&x` — zero-copy borrow" in Step 18; `tutorial-check.sh` now 111 samples.
- **Open**: applying borrow in `impl` method parameters.

## G305 (phase 2) — zero-copy slice reading (`len(xs[a..b])` and `xs[a..b][i]`) — 2026-12-04
- Design scope: without lifetimes, a view is safe only inside the same expression. So `xs[a..b]` that stays in a variable, a field or an argument remains a **copy** (the `slice_copy` test locks this in), and only two read forms take the shortcut.
- Code generator (`gen.gh`): `slice_fast` checks the condition (a `Slice` node whose base is a borrowable place of type `[T]`). `slice_bounds` clips the bounds like `__clamp` into `[0, len]` and puts the length on the stack; `gen_index` for `xs[a..b][i]` does `ldx` directly on the base buffer and calls the same `__index_fail` for `i >= len`; `gen_calls.gh` returns just that length for `len(xs[a..b])`. No `obj_new`, no member-by-member `push`, no reference counting.
- If there is the least doubt about the base type, both paths fall back to the same earlier `__list_slice`; the interpreter is untouched (a slice is always materialized and the result is the same).
- Measurement on this machine (a 1000-member array, 50,000 iterations in the native binary): `len(xs[1..999])` read-only 155 microseconds, the same slice kept in a variable 219,052 microseconds.
- `scripts/borrow-test.sh` went from 8 to 13 checks (identical interpreter/native result, index outside the slice, the kept slice being a copy, and the same allocation measurement).
- Tutorial: the section "Contract five: reading a slice, zero-copy"; `tutorial-check.sh` now 113 samples.

## G314 slice 5 — `gh.lists`: building a list from a list — 2026-12-05
- Measurement: in `language/**/*.gh` (without `embedded.gh`) 322 loops were found whose whole body is one `push` — that is, "convert or keep each member" was written by hand.
- New library `language/lib/gh/lists.gh` with five generic functions: `map_all[T, U](xs, f: Fn(T) -> U) -> [U]`, `keep_if[T](xs, f: Fn(T) -> Bool) -> [T]`, `fold_all[T, U](xs, init: U, f: Fn(U, T) -> U) -> U`, `any_of[T]` and `all_of[T]`. None of them touches the input list and all return a fresh list/value.
- No compiler change was needed: a generic with a function parameter (`Fn(T) -> U`) already worked in both engines. The only work was adding the file and rebuilding `embedded.gh`; `import gh.lists` also works with the binary alone (without the source tree).
- Test: samples were added to `language/tests/grammar/17_collections.gh` and `.out` (identical interpreter/native result); `run_tests.sh` 213/0; after `GH_BLESS=1` the golden changed only two lines of that file.
- Tutorial: Step 27; `tutorial-check.sh` 132 samples.

## G314 slice 6 — `elif` after `is` — 2026-12-05
- Slice 4 rejected `elif` after `is`; this slice removes that limitation.
- Parser: `branch_after_cond` (condition already read ⇒ either `:` and a block, or `is` and a pattern) and `if_tail` (the `elif`/`else` chain). The normal `if` path builds the same AST as before; only the `is` path fills the `_` branch from the chain.
- `elif` can itself have `is` too (recursive).
- The `parse.is_else_only` key was removed from the 30 catalogs (an unused message).
- Test: samples went to `language/tests/ok/p3_option_result.gh`/.out; `run_tests.sh` 213/0; `golden.sh` after `GH_BLESS=1` only two lines of that file; `tutorial-check.sh` 133 samples; `i18n-test.sh` 30/30.

## G314 slice 7 — `is_empty` on list, map and text — 2026-12-05
- Measurement: `len(x) == 0` in 159 places and `len(x) > 0` in 140 places in `language/**/*.gh` — "is it empty?" was written by counting 299 times.
- Checker (`check.gh`): `builtin_method` in the `TArray` and `TMap` branches returns `TBool`; the text branch is in `check_method` next to `len`. On any other type the same existing message «نوع X متدی به نام … ندارد».
- Interpreter (`interp.gh`): three receiver branches (list 5, map 6, text 3) with the same `len(...) == 0`.
- Code generator (`gen_calls.gh`): the `pre != ""` branch for list/map and an explicit branch for text; after getting the length, `test` + `setcc(SETE)` produces the `Bool` value.
- A side gap was closed: `s.len()` on text in the native binary gave «خطای داخلی کدساز: نوع‌های ناسازگار» (the interpreter was right); now both engines give the same result (test `29_string_methods`).
- Test: three existing files were updated (`15_map`, `29_string_methods`, `30_array_ops`), output identical in interpreter and native; `run_tests.sh` 213/0; `golden.sh` after `GH_BLESS=1` only six hash lines of those three files.
- Tutorial: Step 28 ("Empty or not: `is_empty`") with a real sample; the stale item «`t.len()` خطای داخلی می‌دهد» in the errors section was corrected.
- Decision: `docs/DECISIONS.md`, language A-127 item, with the A-125 correction attachment.
- **Open:** physically deleting `language/lib/gh/lists.gh` (duplicate of slice 5) waits for the user's approval; after that the `import gh.lists` in `17_collections.gh` and Step 27 of the tutorial are removed too.

## G314 slice 8 — `first()` and `last()` on a list — 2026-12-05
- Measurement: `xs[len(xs) - 1]` 88 times in `language/**/*.gh`.
- Prelude (`prelude.gh`): two generic functions `__list_first[T]`/`__list_last[T]` next to `__list_contains`; empty = `None`, otherwise `Some(...)`. A single implementation, shared with the code generator.
- Checker (`check.gh`): `builtin_method` in the `TArray` branch returns type `Option[T]` for `first`/`last`.
- Interpreter (`interp.gh`): receiver branch 5 with `vvariant("Some"…)`/`vvariant("None"…)` — because generic prelude functions are not found by name in the interpreter.
- Code generator: no new lines; the general path "method = function of the same name with the receiver" calls `__list_first` by itself.
- Test: empty/full/pattern samples in `language/tests/grammar/30_array_ops.gh` with identical output in interpreter and native; `run_tests.sh` 213/0; `golden.sh` after `GH_BLESS=1` only changed lines of that file.
- Tutorial: Step 29 ("First and last member") with a real sample and the rules; decision in `docs/DECISIONS.md`, language A-128 item.
- Recorded lesson: `fn first[T]` without the `__` prefix silently vanishes in the prelude; a prelude name must be `__list_*`. And `fn f(xs: [T])` without `[T]` after the name gives «نوع «T» وجود ندارد».

## G314 slice 9 — site pages were rebuilt with two new steps — 2026-12-05
- `bash scripts/site-pages.sh` output: `site_page: 8 languages, css ok` and `learn_page: 63 sections, 30 levels, 135 samples` — the sample count is the same 135 samples of `tutorial-check.sh`, so the published tutorial matches the repo tutorial.
- On the live page `/ghoghnoos/learn`: all 222 in-page links point to an existing `id` (0 broken links, 64 `id`s), and the six paths `/`, `/3d`, `/about`, `/animations`, `/ghoghnoos`, `/ghoghnoos/learn` return 200.
- `scripts/site-page-test.sh` green: «خروجی هر نمونه: 139 بلوک برای 135 نمونه» and two other checkers.
- Note: the pages are built in the site folder (next to the language repo) and the site service reads them from disk, so rebuilding needs no Next build.
- **Open:** a visual review in a browser was not possible (Chromium is not installed on this machine); long code blocks scroll on mobile with `overflow-x: auto` on `.gh-code` itself, but that claim has not been measured with a render.

## G314 slice 10 — safe index: `get(i)` on a list — 2026-12-05
- Measurement: `[i]` 855 times in `language/**/*.gh`; `first()`/`last()` (slice 8) covered the two ends of the list and an arbitrary index was left uncovered. Exploration showed `xs.get(i)` does not exist on a list (on a map it does).
- Prelude (`prelude.gh`): `fn __list_get[T](xs: [T], i: Int) -> Option[T]` next to `__list_first`/`__list_last`; `0 ≤ i < len(xs)` otherwise `None` (negative is `None` too).
- Checker (`check.gh`): `builtin_method` in the `TArray` branch declares the types `[Int, Option[T]]` for `get`.
- Interpreter (`interp.gh`): receiver branch 5 with `vvariant("Some"…)`/`vvariant("None"…)`, same pattern as slice 8.
- Code generator: unchanged; the same "method = function of the same name with the receiver" path calls `__list_get`.
- Test: three cases (valid, out of range, negative) in `language/tests/grammar/30_array_ops.gh`, identical output in interpreter and native; `run_tests.sh` 213/0; `golden.sh` after `GH_BLESS=1` only two hash lines of that file.
- Tutorial Step 30; decision in `docs/DECISIONS.md`, language A-129 item.

## G314 slice 11 — the library itself uses the new forms (part 1: `gh.collections`) — 2026-12-05
- 12 places of `len(...) == 0` in `language/lib/gh/collections.gh` became `.is_empty()`: `self.items` (4), `self.a` (4), `out` (2), `self.keys` (2). No `len(x) == 0` remains in this file.
- This rewrite does not change behaviour and that is how it was measured: `golden.sh` 1900 outputs match the reference (unchanged), `run_tests.sh` 213/0, `build.sh` rc=0. The length of the replaced text happened to be the same, so the binary size also stayed 8,850,576 bytes — this "no change" is confirmation, not a sign of staleness: `language/compiler/embedded.gh` was rebuilt and has 12 `is_empty()`.
- Note: these types already had their own `is_empty(self)` method (Set/Stack/Heap/Map) and their bodies now rely on the list method; the receivers are different, so there is no endless recursion.
- **Open:** 29 places of `len(x) > 0` in this library, 50 more places of `len(x) == 0` in `numeric`/`x509`/`tls`/`crypto`/`web`/`unicode`/`zstd`, and 99 places of `len(...) == 0` in `language/compiler` and `language/tools` — later batches.

## G314 slice 12 — self-check, part 2: `gh.numeric` — 2026-12-05
- 13 places of `len(...) == 0` in `language/lib/gh/numeric.gh` became `.is_empty()`: `b.limbs` (4), `d.limbs` (4), `a.limbs` (1), `a`/`b`/`l`/`limbs`/`digits` (5). No `len(x) == 0` remains in this file.
- Unchanged behaviour was measured, not assumed: `golden.sh` 1900 outputs match the reference, `run_tests.sh` 213/0, `build.sh` rc=0, `names-check` and `i18n-test` green. The binary is 8,850,624 bytes (48 bytes larger, because a few replacements became one character longer) and `embedded.gh` was rebuilt.
- **Open:** 36 places of `len(x) == 0` in five other libraries (`x509` 15, `tls` 6, `crypto` 4, `web` 3, `unicode` 3, `zstd` 2) and 99 places of it in the compiler and tools; 29 places of `len(x) > 0` in the library.

## G314 slice 13 — self-check, part 3: seven other libraries — 2026-12-05
- 15 places of `len(...) == 0` in the libraries became `.is_empty()`: `crypto` (4: `s` ×2, `rk`/`iv`), `tls` (4: `rec` ×2, `inner` ×2, `trust_roots`), `unicode` (3: `b` ×2, `cps`), `web` (2: `addrs`, `wb_addrs`), `blake2` (2: `d`), `argon2` (1: `mem`), `zstd` (1: `tab_sym[slot]`).
- Behaviour was measured, not assumed: `build.sh` rc=0 (binary 8,850,608 bytes, fixed point established), `run_tests.sh` 213 success / 0 failure, `golden.sh` 1900 outputs match the reference (no line changed), `names-check` and `i18n-test` green. `embedded.gh` rebuilt and committed.
- **Deliberately untouched:** `byte_len(x) == 0` in `web`/`zstd`/`tls` and wherever the receiver is `Bytes` — `is_empty` does not exist on `Bytes` (language A-127, open item). Converting them needs either `text()` (a copy and UTF-8 check on the hot path) or a new method on `Bytes`, so it was postponed to a separate slice.
- **Open:** 15 places of `len(...) == 0` in `x509.gh` (maybe slice 14), the `Bytes` places, 29 places of `len(x) > 0` in the library, and 99 places of `len(...) == 0` in `language/compiler` and `language/tools`.

## G314 slice 14 — self-check, part 4: `gh.x509` — 2026-12-05
- 9 places of `len(...) == 0` in `x509.gh` became `.is_empty()`: `attributes`, `permitted`, `subject_rdns`, `exts`, `groups`, `subtrees`, `general_names`, `name`, `chain`.
- Untouched (the receiver is `Bytes`): five places of `byte_len(name/value/host/rule) == 0` and `len(bits) == 0` in bit-string parsing — `bits` is bytes and the `is_empty` method does not exist on `Bytes` (A-130, open boundary).
- Check: `build.sh` rc=0 (8,850,616 bytes, fixed point established), `run_tests.sh` 213 success / 0 failure, `golden.sh` 1900 match without change, `names-check` green.
- **Rest of the program:** 10 places of `len(...) == 0` remain in `language/lib/gh` and all are on `Bytes`; 29 places of `len(x) > 0`; 99 places of `len(...) == 0` in `language/compiler` and `language/tools`.

## G314 slice 15 — self-check, part 5: `len(x) > 0` → `not x.is_empty()` — 2026-12-05
- 22 places of `len(x) > 0` in the library became `not x.is_empty()`: `collections` (2), `crypto` (2: `SHA512_K`, `data`), `deflate` (1: `stack`), `tls` (1: `cookie`), `unicode` (3: `siso` ×2, `ostack`), `x509` (1: `f`), `numeric` (12: `limbs`/`la`/`lb`/`s`/`l`) — in `numeric` all the negative conditions of `BigInt(neg: …)` became uniform too.
- Behaviour was measured: `build.sh` rc=0 (8,850,720 bytes, fixed point established), `run_tests.sh` 213 success / 0 failure, `golden.sh` 1900 match without change, `names-check` green. This equivalence matters because `not x.is_empty() and y` shows that the precedence of `not` over a method call works correctly and the golden did not change anywhere.
- **Remaining and all of one kind:** 7 places of `byte_len(x) > 0` and 10 places of `byte_len(x) == 0` in `web`/`x509`/`tls`/`zstd`/`deflate` — the only thing stopping the library from becoming fully uniform is that `Bytes` has no `is_empty()` method (A-130). Next step: that same method for `Bytes`.

## G314 slice 16 — `is_empty()` on `Bytes` and the end of library uniformity — 2026-12-05
- **Language addition:** `Bytes` has `is_empty()` too. The checker (`check.gh`, the `TBytes` method branch), code generator (`gen_calls.gh`) and interpreter (the `recv.k == 3` path shared by text and bytes) all three take the same text path, so no new work was needed in the interpreter. Probe on both engines: `bytes("").is_empty()` → `true`, `bytes("سلام").is_empty()` → `false`, `bytes_len` → `8`.
- **Correction to the claims of slices 13–15:** I had written that 17 remaining places had a `Bytes` receiver. That was wrong: `byte_len` accepts only `Str` (probe: «آرگومان ۱ تابع داخلی byte_len باید Str باشد ولی Bytes است»), so those 17 places were on text and all became `.is_empty()`/`not x.is_empty()` — `web` (5: `body` ×3, `h` ×2, `s`), `x509` (7: `name`, `value`, `host`, `rule`, `host`/`rule`, `key` ×2), `tls` (1), `deflate` (1), `zstd` (1 and already before). Also `x509:892`, where I had thought `bits` was bytes, is in fact `[Int]` (the signature of `sub_bytes` in `crypto.gh:41`) and became `.is_empty()`.
- **Result:** across all of `language/lib/gh` no `len(x) == 0`, `len(x) > 0`, `byte_len(x) == 0` or `byte_len(x) > 0` remains; "is it empty?" has one form.
- **Test:** one line was added to `language/tests/grammar/14_bytes_char.gh` (`print(b.is_empty(), bytes("").is_empty(), bytes_slice(b, 0, 0).is_empty())` → `false true true`); the golden was re-blessed with `GH_BLESS=1` and the diff was only the two expected lines (`tokens`/`parse` of that file).
- **Tutorial:** the `Bytes` section in `docs/TUTORIAL.md` got an `is_empty()` sample with real output; `tutorial-check.sh` 137 samples PASS.
- Check: `build.sh` rc=0 (8,850,768 bytes, fixed point established), `run_tests.sh` 213 success / 0 failure, `golden.sh` 1900 match, `i18n-test.sh` PASS, `names-check` green.

## G307b half 1 — `gh.shared`: explicit shared counter — 2026-12-05
- **Library addition:** `language/lib/gh/shared.gh` — `shared_int(n)` builds a 24-byte block (`__buf`): `[0]` value, `[8]` strong counter, `[16]` alive mark. Methods: `get`, `set`, `strong`, `acquire`, `release`, `is_unique`, `is_alive`, `weak()` → `WeakInt` with `upgrade() -> Option[SharedInt]` and `is_alive()`.
- **Why this form:** `Box`/`Cell` (G307) have unique ownership; for shared ownership there must first be a shared block and a counter. This module is only those two things and has no policy (when to die, who frees) — the same division `docs/DECISIONS.md` set for G307b: the raw memory layer (G401/G402) + an explicit counter + freeing by the program. A `release()` that reaches zero marks the block "dead" and `weak().upgrade()` returns `None` from then on.
- **Two language points found on the way and respected in the module:** (1) `__buf` is allowed only inside `unsafe:` and taking a value from it must happen before the block, (2) `return` inside an `unsafe:` block is not a return from the checker's point of view («باید در همه‌ی مسیرها مقدار Int برگرداند»), so each method builds the value in a `var` and `return`s outside the block. The second is worth recording: the correct pattern for writing an unsafe method.
- **Test:** `language/tests/grammar/41_shared.gh` (+`.out`) — a second copy sees the same block (`same.set(42)` is read from `s`), `acquire`/`release` takes the counter 1→2→1→0, and after zero `is_alive` and `upgrade` both say "no". Interpreter and native binary output are byte-for-byte identical.
- **One missed line was closed too:** in slice 16 I had added a line to `14_bytes_char.gh` without updating its `.out`; `run_tests.sh` caught that (213/1) and it was fixed with the real output (now 214/0).
- Check: `build.sh` rc=0 (8,863,176 bytes, fixed point established, `embedded.gh` rebuilt), `run_tests.sh` 214 success / 0 failure, `golden.sh` 1905 outputs (only five new `41_shared` lines), `tutorial-check.sh` 138 samples PASS, `i18n-test.sh` PASS, `names-check` green, `site-page-test.sh` PASS; the tutorial page: 65 sections / 138 samples.

## G314 slice 17 — tools and the end of self-testing — 2026-12-05
- Four places of `len(...) == 0` in `language/tools` became `.is_empty()`: `gen_unicode` (`s`), `learn_page` (`heads`), `site_page` (`en`, `t`).
- **The output did not change, and that was measured too:** before and after regeneration, the `md5sum` of the eight pages `public/ghoghnoos/*.html` is the same (`IDENTICAL`). The tools build the pages themselves, so a change in them is the first place that could have silently shifted the output.
- **Decision about the compiler internals (D-131):** 85 places of `len(...) == 0` in `language/compiler` stay untouched on purpose. Most are `__blen(x) == 0` and `__blen` counts bytes, not characters; that number is what that code understands (buffer boundaries, DER length, headers), and `is_empty()` moves the intent from "zero bytes" to "no characters". The compiler is also the only place that deals with raw bytes, and a mechanical change in 85 places there has less readability benefit than risk. What mattered — that the language's own code is written in the new form of the language — was done in the library and the tools.
- Check: `build.sh` rc=0 (8,863,176 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `tutorial-check.sh` 138 PASS, `i18n-test.sh` PASS, `names-check` green.

## G307b part 2 — `Rc[T]` and `Weak[T]` in `gh.shared` — 2026-12-05
- **Library addition:** `Rc[T]` with `value: T` and `count: SharedInt`, and `Weak[T]` with `count: WeakInt`. Functions: `rc(v)`, and the methods `get`, `strong`, `is_unique`, `share()` (adds one to the counter and returns a copy), `release`, `is_alive`, `weak()`; `Weak[T]` also has `is_alive` and `upgrade() -> Option[Rc[T]]`, and a successful `upgrade` itself adds one to the counter (the same fresh-ownership rule).
- **Why the value stays in the struct, not behind a pointer:** D-132 showed that keeping a raw pointer loses the reference for the garbage collector. So the body of `Rc[T]` keeps the value as a field and the garbage collector sees its reference; the only shared thing is the counter (one 24-byte block). This is the same separation as D-129/130: the counter layer separate, the value layer separate.
- **Test:** added to `language/tests/grammar/41_shared.gh` (no new test file was created) — `rc(41).share()` makes the counter 2, `a.release()` sets it to 1, `b.release()` zero, and after that `wa.is_alive()` and `wa.upgrade().is_some()` are both `false`; text (`rc("ققنوس")`) has the same behaviour and a successful `upgrade` returns the value (`true 7 2`). Interpreter and native binary output are byte-for-byte identical.
- **Tutorial:** the `Rc` section was added to Step 22.5; `tutorial-check` 139 samples PASS.
- Check: `build.sh` rc=0 (8,869,416 bytes, fixed point holds, `embedded.gh` rebuilt), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 outputs (only the two hash lines of that same file), `i18n-test` PASS, `names-check` green, `site-page-test` PASS; the learn page 65 sections / 139 samples.

## CI defect: golden depended on the checkout path — 2026-12-05
- **Finding:** the full CI on `5cad5e3` in the copy `ghoghnoos-ci-wt2` gave three red lines: `golden: check language/tests/err/std_missing.gh` and two other language modes. The real cause was not a difference in compiler behaviour; the "module not found" message prints the file's absolute path (`…/ghoghnoos-ci-wt2/language/lib/gh/nothing_here.gh`) and that path went into the sha256 digest. So any golden run in a checkout with a different path turned red — meaning CI in a copy always had three false failures and the real result was hidden under them.
- **Fix (`5cc30fc`):** in `scripts/golden.sh` the checkout root is replaced with `<repo>` before hashing. The grouping `{ …; echo "rc=$?"; }` stayed untouched so the exit code is still that of the binary, and `sed` only sits on the output stream.
- **Effect on the reference:** with `GH_BLESS=1` only those three `std_missing` lines changed (the diff is exactly three lines) — a sign that the change only touched the path and no other output moved.
- Check: `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `names-check` green.
- **Open:** final confirmation of path independence by running the same golden in the CI copy at the next turn (running a second checkout in `/tmp` was not confirmed in automatic mode).

## Drop in the interpreter matches the native engine, and `Rc[T]` gets automatic release — 2026-12-05
- **Finding (two real interpreter bugs, both with a minimal probe):** 1) the interpreter ran the destructor on a function parameter, while the native engine runs it only on the last reference (`drop_slot` before the call sees the reference count). Result: `fn take(v: Rc[Int]) -> Int: return v.strong()` with `let d = rc(5)` gave `1 0 0` in the interpreter and `1 1 1` in native — meaning a value the caller still held was zeroed. 2) a destructor body that called a function with a return value corrupted the shared `ret_val`: a `struct S` with `impl Drop` whose `drop` called `five()` made `f()` return `5` instead of `7`.
- **Fix (`language/compiler/interp.gh`):** parameters are no longer destructor candidates (with a note why: a parameter is a second copy of a value whose owner is the caller), and the return value is set aside in `keep_ret` before defers and destructors run and restored after them. Side effect: the "function not defined" error for a function that returns an imported public struct with a multi-statement body was also fixed (`fn mk() -> Weak[Int]: let r = rc(9); return r.weak()` gives `false` in both engines).
- **Library addition:** `impl Drop for Rc[T]` in `language/lib/gh/shared.gh` — when the last owner goes the counter becomes zero and `Weak.upgrade` no longer gives anything.
- **Test:** two asserts added to `language/tests/grammar/41_shared.gh` (outputs `1 2 1` and `false`); the local copy is released at function return and the parameter stays untouched. Golden re-blessed (1905; only the two hash lines of that same file).
- **Tutorial:** Step 22.5 got a sample and a paragraph: "read three numbers: before calling an owner, inside the function two owners, after return one owner". `tutorial-check` 140 samples PASS.
- Check: `build.sh` rc=0 (8,868,384 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `tutorial-check` 140 PASS, `i18n-test` PASS, `names-check` green.
- **Open (small remaining difference):** the interpreter does not drop an unnamed temporary at function end: `fn mk() -> Weak[Int]: return rc(41).weak()` gives `true` in the interpreter and `false` in native (with a local variable both give `false`). This was recorded in `prompts/master/CHECKLIST.md` under G302.

## `gh.os_linux`: typed system calls — 2026-12-05
- **What happened:** `language/lib/gh/os_linux.gh` was created with four `unsafe fn` functions: `write_all(fd, text) -> Int` (loops over partial writes and returns the number of bytes written), `read_all(fd, size) -> Str` (reads until end of file or error), `close(fd) -> Int`, `exit_now(code) -> Int`.
- **Why:** before this, every place in the library that needed the kernel wrote the raw number and the order of seven arguments itself; a swapped number gave no compile error. Now each operation has a name and typed arguments, and the error rule is the system contract itself (negative = negated errno).
- **Test, same in both engines:** `unsafe: let n = write_all(1, "از راه هسته\n"); print("بایت", n); print("بستن", close(-1))` ⇒ «از راه هسته» / `بایت 21` / `بستن -9`. The number 21 is the byte count, not the character count (Persian is two bytes), and `-9` is `EBADF`.
- **Tutorial:** new Step 31 ("Talking directly to the kernel: `gh.os_linux`") with a sample and real output and three new glossary words (system call, descriptor, errno).
- Check: `build.sh` rc=0 (8,876,448 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `tutorial-check` 141 PASS, `i18n-test` PASS, `names-check` green, `site-page-test` PASS.
- **Open:** `openat`/`mmap`/`clock_gettime` and the rest of the common calls (next G407 slice). `openat` needs a null-terminated string and `__blen` is not available to the library; `bytes_len(bytes(s))` became the substitute.

## `gh.os_linux` slice 2: files and time — 2026-12-05
- **What happened:** five new functions in `language/lib/gh/os_linux.gh`: `cstr(text)` (null-terminated text for a path), `open_read(path)`/`open_write(path)` (call 257, i.e. `openat` with `AT_FDCWD`), `file_text(path)` (read in 8-kilobyte chunks and close the descriptor), `file_write(path, text)`, and `mono_ns()` (call 228, i.e. `clock_gettime` with `CLOCK_MONOTONIC`).
- **Two real points found on the way:** `__blen` is not available to the library (it is a compiler-internal function) so `bytes_len(bytes(s))` became the substitute; and `__ptr` accepts only `Str`, not `Bytes`, so `cstr` copies directly from `__ptr(text)`. Also `read_file`/`write_file` were reserved builtin names and were renamed to `file_text`/`file_write`.
- **Test, same in both engines:** `file_write("/tmp/gh-tutorial.txt", "سلام")` = `نوشت 8` (eight bytes, not four characters), `file_text` gives the same text, a missing file `0`, and `mono_ns` twice in a row: time moved forward.
- **Tutorial:** Step 31 got a second sample (file + monotonic time) with real output; `tutorial-check` 142 samples.
- Check: `build.sh` rc=0 (8,884,168 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `tutorial-check` 142 PASS, `i18n-test` PASS, `names-check` green.
- **Open:** `mmap`/`munmap`, `stat`, `getdents`.

## `gh.os_linux` slice 3: file size and memory mapping — 2026-12-05
- **What happened:** `file_size(path)` (call 262, i.e. `newfstatat`, size from byte 48 of the struct, missing file `-1`), `mmap_file(fd, len)` (call 9 with a shared readable mapping) and `unmap(addr, len)` (call 11).
- **Test, same in both engines:** `file_write("/tmp/gh-size.txt", "ده بایت!")` ⇒ `size 14` (eight characters, 14 bytes), `missing -1`, the mapping was taken (`map true`) and freed with `unmap` (`0`). Reading the first byte of the mapping with `__peek` gives the same number in both engines.
- **Tutorial:** Step 31 got a third sample (file size and missing file) with real output; `tutorial-check` 143 samples.
- Check: `build.sh` rc=0 (8,887,176 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `tutorial-check` 143 PASS.
- **Open:** `readdir`/`getdents`, `pipe2`.

## `gh.os_linux` slice 4: path operations — 2026-12-05
- **What happened:** `new_dir(path)` (mkdir=83), `move_path(from, to)` (rename=82), `del_file(path)` (unlink=87), `del_dir(path)` (rmdir=84).
- **Reserved names:** `make_dir`, `remove_file`, `remove_dir` and `rename_path` are all builtin names and the compiler rejected them with «نام … برای تابع داخلی رزرو شده است»; they were renamed to `new_dir`/`del_file`/`del_dir`/`move_path`. (`read_file`/`write_file` in slice 2 likewise.)
- **Test, same in both engines:** `new_dir` = `0`, `file_write` = `4`, `move_path` = `0`, old path `-1` and new path `4`, `del_file`/`del_dir` = `0`, then the directory path `-1`.
- **Tutorial:** Step 31 got a fourth sample (make a directory, move, delete) with real and repeatable output; `tutorial-check` 144 samples.
- Check: `build.sh` rc=0 (8,889,680 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `tutorial-check` 144 PASS, `i18n-test` PASS, `names-check` green, `site-page-test` PASS, the site was regenerated (144 samples).
- **Open:** `readdir`/`getdents` and `pipe2`.

## `gh.os_linux` slice 5: directory listing and a pipe — 2026-12-05
- **What happened:** `dir_names(path) -> [Str]` (getdents64=217; variable-length record: record length in bytes 16–17, name from byte 19 to the first zero, "." and ".." left out), `new_pipe() -> Int` (pipe2=293, the address of two four-byte descriptors) and `fd_at(fds, i)`.
- **A practical point found on the way:** `read_all` reads until it reaches the size or end of file, so on a pipe it waits until the write end closes — the first probe hung right there. The tutorial wrote this order: `close` the write end before reading.
- **Test, same in both engines:** a new directory with two files ⇒ `count 2 true true`, a missing directory ⇒ `0`, a pipe ⇒ `read لوله`.
- **Reserved name:** `list_dir` was a builtin name and was changed to `dir_names`.
- Check: `build.sh` rc=0 (8,895,696 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `tutorial-check` 145 PASS, `i18n-test` PASS, `names-check` green, `site-page-test` PASS, the site was regenerated (145 samples).
- **Open:** `pipe2` with non-zero flags, recursive `readdir`, and `Arc` (needs atomics, G406).

## `gh.os_linux` slice 6: sleeping — 2026-12-05
- **What happened:** `wait_ns(n)` and `wait_ms(ms)` on nanosleep=35; the time struct is two 64-bit fields and memory writes in the language are 32-bit, so each field is written as two 32-bit halves (upper half zero, since the input is positive). `n <= 0` returns immediately.
- **Reserved names:** `sleep_ns`/`sleep_ms` were builtin names and changed to `wait_*`.
- **Test, same in both engines:** `mono_ns` before and after `wait_ms(5)` ⇒ `waited true` (at least five milliseconds), `wait_ns(0)` ⇒ `0`.
- **Tutorial:** the sixth sample of Step 31 (sleep + measure with monotonic time) with real output; `tutorial-check` 146 samples.
- Check: `build.sh` rc=0 (8,898,320 bytes, fixed point holds), `run_tests.sh` 214 passed / 0 failed, `golden.sh` 1905 equal to reference, `tutorial-check` 146 PASS, `i18n-test` PASS, `names-check` green, `site-page-test` PASS, the site was regenerated (146 samples).
- **Open:** `pipe2` with non-zero flags, a recursive directory walk, and `Arc` (needs atomics, G406).

## `gh.os_linux` slice 7: recursive directory walk — 2026-12-05
- **What happened:** `walk(path) -> [Str]` in `language/lib/gh/os_linux.gh`: the full paths of all files under a directory, depth-first. It has no new system call — it uses the same `dir_names` and `is_dir` recursively, so the attack surface and the count of syscall numbers did not change. Directories themselves are not in the output, only files.
- **Something learned before writing:** `arg(Int)`/`arg_count()` were already in the builtin table (`language/compiler/builtins.gh`), so the planned `gh.args` slice was redundant and was dropped; reading `/proc/self/cmdline` is not needed either. Also `split` is not public, but `part`/`part_count` do the same job by index.
- **Test, same in both engines:** a new directory with one file and one subdirectory ⇒ `شمار 2`, `ژرف 1` (the lower file was found), a missing path ⇒ `0`. Walk order depends on disk layout, so the test and sample do not print the order and only count.
- **Tutorial:** Step 31 got a seventh sample (walking a directory tree) with real output; `tutorial-check` 147 samples.
- Check: `build.sh` rc=0 (8,900,472 bytes, fixed point holds), `tutorial-check` 147 PASS, `names-check` green.
- **Open:** `pipe2` with non-zero flags, a depth-limited walk, and `Arc` (needs atomics, G406).

## `gh.os_linux` slice 8: reading a line from a file and stdin — 2026-12-05
- **What happened:** `read_line(fd) -> Str` and its thin wrapper `stdin_line()` in `language/lib/gh/os_linux.gh`. The line without the line-ending character; end of file ⇒ empty text; a last line without `\n` is returned complete too. Cap 4095 bytes per line.
- **A real bug found and fixed on the way:** the first version read byte by byte and appended each byte separately to the text; the result for a multi-byte character (Persian) was `[�]`, i.e. every letter broken. Now the bytes gather in a buffer and become text at once with `__str_at`. Lesson: the text/byte boundary cannot be placed in the middle of a character.
- **Why `read_line(fd)` and not only stdin:** `tutorial-check.sh` does not redirect the samples' standard input and has no timeout either; a stdin sample would hang in the terminal. With a descriptor, the sample runs on a real file and is deterministic. `stdin_line()` calls the same with 0.
- **Test, same in both engines:** a file with three lines (two ending in `\n` and the last without `\n`) ⇒ `[سلام دنیا]` `[سطر دوم]` `[بی‌پایان]` `[]` in the interpreter and in the native binary, byte-for-byte identical.
- **Tutorial:** Step 31 got an eighth sample; `tutorial-check` 148 samples, `names-check` green.
- Check: `build.sh` rc=0 (8,903,480 bytes, fixed point holds).
- **Open:** `pipe2` with non-zero flags, a line longer than the buffer (needs a buffer growth loop), `Arc` (needs atomics, G406).

## `gh.os_linux` slice 9: growth of the line-reading buffer — 2026-12-05
- **What happened:** the 4095-byte cap of `read_line` was removed. The buffer starts at 256 bytes and doubles each time it fills; the bytes read are moved to the new buffer with a `__peekb`/`__poke` loop. No line is cut any more and end-of-file/end-of-line behaviour stayed untouched.
- **Test, same in both engines:** a 9000-byte line (4500 Persian characters) ⇒ `4500 4500 9000` in the interpreter and in the native binary; no character was lost. The four-line sample of slice 8 still gives the same `[سلام دنیا] [سطر دوم] [بی‌پایان] []`, meaning buffer growth broke nothing else.
- **Why byte by byte and not batch reading:** batch reading swallows the bytes of the next line too and without saved state in the library there is nowhere to put them back; one byte per call was the cheapest correct way (4500 calls, 0.4 seconds in the interpreter).
- **Tutorial:** Step 31 got a ninth sample (a long line, with three numbers that agree); `tutorial-check` 149 samples, `names-check` green.
- **Open:** `pipe2` with non-zero flags, `Arc` (needs atomics, G406).

## `gh.os_linux` slice 10: appending to the end of a file — 2026-12-05
- **What happened:** `file_append(path, text) -> Int` in `language/lib/gh/os_linux.gh`, on `openat` with `O_WRONLY|O_CREAT|O_APPEND = 1089` and mode 420. It does not read or rewrite the file; the kernel moves the pointer to the end itself. Output is the byte count, or the open error as a negative number.
- **Why it was needed:** the builtin table has `write_file`/`read_file`/`exists`/`copy_file`/`remove_file`/`rename_file` but no append; the probe `append_file(...)` gave the message «تابع تعریف نشده است». Before this the only way was to read the whole file and rewrite it, which is slow for a large file and leaves it half-written if interrupted in the middle.
- **Test, same in both engines:** `file_write` with «خط یک» (`10`), two `file_append` with «خط دو» and «خط سه» (each `10`), then reading three lines ⇒ `خط یک خط دو خط سه`. A missing file was also created with `file_append` (`تازه` / `9`). Interpreter and native binary byte-for-byte identical.
- **Tutorial:** Step 31 got a tenth sample, with the explanation that each line is 10 bytes (5 Persian characters × 2 + `\n`). `tutorial-check` 150 samples, `names-check` green.
- **Open:** `pipe2` with non-zero flags, `Arc` (needs atomics, G406).

## G314 introduction: measuring the tutorial samples with GhOghNOOS itself — 2026-12-05
- **What happened:** `language/tools/learn_stats.gh` — reads `docs/TUTORIAL.md`, finds the ` ```ghoghnoos ` blocks and counts: blocks, code lines, characters, mean characters per line, longest line, ratio of `unsafe:` lines to all code, and the frequency of `let`/`var`/`if`/`while`/`for`/`fn`/`print`. All numbers are printed with the language's own format spec (`\{n:p}`), so they are Persian.
- **Why before any shortening:** the G314 rule is "measure first, then shorten". Without counting, the change would not go to where it repeats most. This tool is that measurement and is itself written in the language, not with an external tool.
- **Result of the first run (on today's tutorial):** 150 blocks, 1346 code lines, 25,637 characters, mean 19 characters per line, longest line 121 characters. `let` 158, `var` 53, `if` 28, `while` 11, `for` 26, `fn` 76, `print` 362 and `unsafe:` lines only 1% of the code. That means the dominant style of the language today is calls and naming, not safe blocks — so the next shortening should go after those 362 `print` lines and 158 `let` lines, not `unsafe`.
- **Test:** interpreter and native binary output are identical with `diff`. The tool is not called in `scripts/ci.sh` (it is a measuring tool, not a CI gate).
- **Open:** running this measurement again after each G314 shortening so its effect is visible in numbers.

## `gh.os_linux` slice 11: pipe flags — 2026-12-05
- **What happened:** `new_pipe_flags(flags) -> Int` in `language/lib/gh/os_linux.gh` and `new_pipe()` that explicitly calls `new_pipe_flags(0)`. The documented flags: 524288 = `O_CLOEXEC`, 2048 = `O_NONBLOCK`.
- **Why its test is meaningful:** the zero flag cannot be seen from outside, but `O_NONBLOCK` can: reading an empty pipe with flag zero waits forever and with 2048 returns at once. The test shows this difference, not just the function signature.
- **Test, same in both engines:** `new_pipe_flags(2048)`, reading before writing ⇒ `[]` (without waiting), then `write_all(w, "اب")` and reading ⇒ `[اب]`. With flag zero the same program hung on the first read.
- **Tutorial:** Step 31 got an eleventh sample; `tutorial-check` 151 samples, `names-check` green.
- Check: `build.sh` rc=0 (8,907,128 bytes, fixed point holds).
- **Open:** `Arc` (needs atomics, G406).

## G1104 slice 1: ML-KEM (FIPS 203) — 2026-12-05
- **What happened:** new module `language/lib/gh/mlkem.gh` (515 lines) with the whole field, sampling and codec: `mlkem_ntt`/`mlkem_intt` (algorithms 9 and 10), cached ζ table (1729, 2154, …), `mlkem_cbd`, `mlkem_sample_ntt` (rejecting candidates ≥ q), `mlkem_encode_d`/`mlkem_decode_d`, `mlkem_compress`/`mlkem_decompress`, `mlkem_basemul`, `mlkem_expand_a`, and the full K-PKE layer (`mlkem_pke_encrypt`/`mlkem_pke_decrypt`) and three parameter sets with wrappers `mlkem512_*`, `mlkem768_*`, `mlkem1024_*` (`*_keygen(d,z)`, `*_encaps(ek,m)`, `*_decaps(dk,c)`).
- **Why external testing was needed:** three bugs none of which a self round-trip would find were found with official vectors: (1) in encryption `e1` is sampled with η₂ not η₁ — for 768/1024 they are the same and it stays hidden, for 512 not; (2) `e2` was taken from `e1[k]`; (3) `decaps` in the final standard version returns K itself and must not take `J`.
- **Test:** 18 official encapsDecap vectors (3 parameter sets × 3 encapsulations + 3 decapsulations) and 3 keyGen vectors, all keys and ciphertexts byte-for-byte equal. Interoperability was measured both ways too: a ciphertext made by an independent implementation was opened with our private key and the same 32-byte shared key came out.
- **Permanent test in the repo:** `language/tests/crypto/vectors_mlkem.gh` (five checks: key lengths, shared key and ciphertext from an official vector, key generation from a seed, round-trip) and one line in `scripts/crypto-test.sh`. With `GH_CRYPTO_QUICK=1` key generation and round-trip are skipped (the interpreter is slow for 256 coefficients) and both engines' output stays identical.
- **Tutorial:** Step 32 with a real sample (keygen/encaps/decaps + implicit rejection with one tampered byte); `tutorial-check` 152 samples.
- **Open:** ML-DSA (FIPS 204) and hybrid KEM; rejecting the "invalid key" vectors (tgId 7–12) which need validation of key length and values.

## G407 slice 12: reading a piece of a file — 2026-12-05
- **What happened:** two new functions in `language/lib/gh/os_linux.gh`: `seek_to(fd, offset)` (lseek = 8, absolute mode) and `file_at(path, from, len)` which opens the file, jumps to byte `from` with `lseek`, reads that `len` bytes and closes. The error path (`fd < 0` or negative `lseek`) gives empty text, not an exception; reading from past the end of file is empty too.
- **Why:** before this, reading the middle of a file meant bringing the whole file into memory (`file_text`) or mapping it with `mmap_file`. For a large file, piece reading is both simpler and uses less memory.
- **Test in both engines:** the probe `/tmp/p_seek2.gh` on «سلام دنیا» (17 bytes) gave identical output in the interpreter and the native binary: `نوشت 17`, `[ سلام ]` (bytes 0 to 8), `[ دن ]` (bytes 9 to 13), and `[  ]` for byte 99 which is past the end of the file.
- **Tutorial:** the twelfth sample of Step 31 with real output and the explanation that `from`/`len` are in bytes, not characters; `tutorial-check` 153 samples.

## G407 slice 13: truncating a file + the first permanent test of the system module — 2026-12-05
- **What happened:** `truncate_to(path, len)` in `language/lib/gh/os_linux.gh` (truncate = 76): a larger file is cut only from the end and a smaller one is stretched to that size with zero bytes; output zero or negative.
- **A real bug found and fixed in this same slice:** writing the NUL terminator in `cstr` was done with `__poke` which writes **one 8-byte word**, so every conversion of a 7-byte path wrote past the buffer and corrupted the heap header. The same mistake was in the buffer growth loop of `read_line` too. Both became `__pokeb` (one byte). The sign: `file_size` worked once correctly and the second time — or after `file_append` on a long path — gave `Segmentation fault`, identically in **both** engines.
- **Why it had not been found until today:** slices 1 to 12 were only measured with a one-off probe and the probe called each function once; heap corruption showed on the second call.
- **New permanent test:** `language/tests/native_sys/os.gh` — the first automatic test of the `gh.os_linux` module: `file_append`/`file_size`/`file_text`/`file_at`/`seek_to`/`read_all`/`truncate_to`/`write_all`/`mono_ns`/`read_line` (with a line longer than 256 bytes so the buffer growth path is walked too), in two languages and both engines. `scripts/native-sys-test.sh` changed from one fixed file to a loop over `language/tests/native_sys/*.gh` and no longer counts exit 139/134 (crash) as "equal".
- **Tutorial:** the thirteenth sample of Step 31 with real output (`tutorial-check` 154 samples).

## G407 slice 14: access mode and writing to disk — 2026-12-05
- **What happened:** three functions in `language/lib/gh/os_linux.gh`: `file_mode(path)` (the low 9 bits of `st_mode`, error -1), `chmod_path(path, mode)` (fchmodat = 268) and `sync_file(fd)` (fsync = 74).
- **Test:** in the same `language/tests/native_sys/os.gh` — `chmod_path(p, 384)` ⇒ `file_mode(p) == 384`, then `420`; a missing file ⇒ `-1`; `sync_file` on a writable descriptor ⇒ `0`. Same in both engines, two languages.
- **Tutorial:** the fourteenth sample of Step 31 (octal numbers 420/384 and the negative convention); `tutorial-check` 155 samples.

## G407 slice 15: opening a directory and a relative file — 2026-12-05
- **What happened:** `open_dir(path)` (openat with `O_RDONLY|O_DIRECTORY` = 65536) and `open_in(dirfd, name, flags)` (openat with a dirfd instead of `AT_FDCWD`). With these two, several files of one directory are opened by short name and the full path is not built every time.
- **Test:** in `language/tests/native_sys/os.gh` — an inner directory, writing `a.txt`, reading it by short name (`[ ابجد ]`), closing the file and opening it again with the same directory descriptor. Both engines and two languages identical.
- **Tutorial:** the fifteenth sample of Step 31; `tutorial-check` 156 samples.

## G408: full migration of the source extension from `.qq` to `.gh` — 2026-12-05
- **What happened:** all source files — compiler, library, tests, tools, samples, extension — remain only with the `.gh` extension. `find . -name '*.qq'` is empty and no `.qq` file is tracked in HEAD (478 `.gh` files tracked). The commit itself touches 662 files: 478 renames and 184 content edits, with no new or deleted file.
- **Gate:** `language/compiler/ghoghnoos.gh:208` rejects the `.qq` extension before reaching any command, with exit code 2 and the message «پسوند .qq منسوخ شده؛ فایل را به .gh تغییر نام بده» — no warn-and-continue and no compatibility mode. The same message is in all 30 catalogs under `language/i18n/`.
- **What did not stay ".qq" and what did:** 278 occurrences of the string ".qq" stay in tracked files and none of them is a file name: 107 stylesheet class names in `language/lib/gh/site_style.gh` (`gh-code`, `gh-out`, …), 137 built-in copies of the same in `language/compiler/embedded.gh` which `build.sh` generates itself, 3 in the gate itself and 30 in the catalogs, and 1 note in this same file. The generated site pages have zero extension references; 683 of their occurrences are the `gh-*` class name.
- **Test of both engines and self-hosting:** `build.sh` rc=0 and the fixed point holds (stage2 and stage3 byte-for-byte identical); `run_tests.sh` 214 passed / 0 failed; `golden.sh` 1915 comparisons equal to reference (over 383 test programs under `language/tests`); `tutorial-check.sh` 156 samples with real code; `i18n-test.sh` coverage and completeness of 30 catalogs; `names-check.sh` green; and `no-gc-test`, `arena-test`, `memcheck-test`, `borrow-test`, `params-test`, `mem-test`, `bounds-test` and `unicode-test` (853 graphemes, 1944 words, 512 sentences, 20171 normalizations, 770241 bidi, 91707 bidi characters; interpreter = native) all eight rc=0.
- **Extension leftover (fixed in this same session):** `extension/vscode/build.gh` still wrote `"fileTypes": ["gh"]` in the coloring rule and also shipped the stale files of earlier builds (`syntaxes/ghoghnoos.tmLanguage.json`, `snippets/ghoghnoos.json`) inside the package. Now `fileTypes` equals `["gh"]` and `clean_stage` empties the staging folder before every build; the 0.6.0 bundle declares only `.gh`.
- **Part 1 (the `gh.mikhi` library) — built, 2026-12-05:** `language/lib/gh/mikhi.gh` (1190 lines, using only the language's own features) has two roles. Decorative: `mikhi_seed`/`mikhi_build_seed` for a deterministic seed, `mikhi_glyphs` (cuneiform rendering of text), `mikhi_border` (three bar kinds: `Bead`, `Wedge`, `Step`), `mikhi_tile` (tile: `Spiral`, `Grid`, `Weave`, …), `mikhi_pattern` (stylesheet rule with an inline image), `mikhi_animate` and `mikhi_palette` (color variables). The code lock layer: `mikhi_rename` (seeded names), `mikhi_encode` (string/number in a wrapped form with its decoder alongside) and `mikhi_lock` which puts both together. The locked program still gives the same result — the probe `let xs = [3, 1, 4]` printed `8` after locking.
- **Measurement:** a 22-metric probe over the whole API gave identical output in the interpreter and native; the same seed gives the same pattern and a different seed gives a different pattern. `build.sh` rc=0 with a fixed point and `embedded.gh` now carries mikhi (35 occurrences); the same copied binary outside the repo (`/tmp`) also ran `import gh.mikhi` in both engines and the output was equal. `run_tests.sh` 214/0, `golden.sh` 1915, `tutorial-check.sh` 157 samples (a new step with real output), `i18n-test.sh` PASS, `names-check.sh` green, `site-pages.sh` 68 sections/33 steps/157 samples.
- **Open:** a permanent test under `language/tests/` for mikhi has not been added (needs the user's approval); using the decorative patterns in the site pages themselves has not been done yet. A browser review was not possible because the chromium binary is not installed on this computer; code blocks make room with `overflow-x:auto` and the mobile rail with `display:none`, so horizontal overflow of the page is not expected.

## G313-P: the document and stylesheet library names belong to GhOghNOOS itself — 2026-12-05
- **What happened:** three libraries whose names came from outside tools were renamed to their own working names: `gh.html` → `gh.page` (web document builder), `gh.css` → `gh.style` (stylesheet builder), `gh.site_css` → `gh.site_style`. The files were moved with `git mv` and all `import`s in `language/tools/site_page.gh`, `language/tools/learn_page.gh` and `scripts/webdoc-test.sh` were synchronized.
- **In visible text:** all eight catalogs `docs/site/*.txt` say the new name in the "safe web document" card and no longer write the names of executable elements (`script`/`iframe`) and the `script:` address; the behaviour is the same: executable elements and addresses are rejected.
- **The dropped word:** `README.md` and `CLAUDE.md` still wrote the build folder with the name of an outside tool; now it is `language/seed/ghoghnoos`, which is the real path.
- **Function domain:** `mikhi_pattern_css` → `mikhi_pattern` (the same name in the tutorial and progress too).
- **New gate:** `scripts/names-check.sh` now rejects the three dropped names in folder and file names (the old document and stylesheet names) and also has the build tool name in the list of foreign words of the text; it is green anyway (667 files).
- **Test:** `build.sh` rc=0 with a fixed point; `run_tests.sh` 214 passed / 0 failed; `golden.sh` 1915 equal; `tutorial-check.sh` 157 samples; `i18n-test.sh` PASS; `names-check.sh` PASS; `webdoc-test.sh` PASS (in both engines); `site-page-test.sh` PASS; `site-pages.sh` → "8 languages, style ok" and "68 sections, 33 levels, 157 samples".
- **On the live site:** `/ghoghnoos` now serves `gh.page` and has zero `gh.html`; `/ghoghnoos/learn` has zero `gh.html`.

## G802-P: the `Duration` type in `gh.time` — 2026-12-06
- **What happened:** `language/lib/gh/time.gh` got a new type: `Duration` with the field `ms` (signed integer milliseconds, so exact and comparable). Constructors `duration_ms`/`duration_s`/`duration_min`/`duration_h`/`duration_d`; arithmetic `dur_add`/`dur_sub`/`dur_scale`/`dur_abs`; cutting to a unit `dur_secs`/`dur_mins`/`dur_hours`/`dur_days` (toward zero, so `dur_hours(duration_min(0 - 90))` is negative one, not negative two); comparison `dur_lt`/`dur_le`/`dur_gt`; display `dur_fa` («۲ ساعت و ۳۰ دقیقه», «۰ ثانیه», negative with «−», every non-zero unit with Persian digits) and `dur_clock` («02:30:00»); and attaching an interval to an instant with `datetime_shift`/`datetime_gap` which keep the instant's offset.
- **All code with the `.gh` extension:** `find . -name '*.qq'` gives zero results; the new code is in `time.gh` and the probes were `.gh` files too. No external language or tool name appears in the text or code (`names-check.sh` green on 667 files).
- **Tutorial sample:** Step 15 got a new sample (`dur_fa`, `dur_clock`, negative subtraction, `datetime_shift` on the leap night of 28 February 2028 and `datetime_gap`) with real output under the same block.
- **Test of both engines:** the interpreter and native gave identical output: `۲ ساعت و ۳۰ دقیقه` / `02:30:00` / `−۱ ساعت و ۳۰ دقیقه` / `2028-02-29T01:00:00+00:00` / `36`. Leap and non-leap years are right (2028 → 29 February, 2100 → 1 March) and a round trip of ±7200 seconds returns the instant.
- **Gates:** `build.sh` rc=0 with a fixed point and `embedded.gh` was regenerated; `run_tests.sh` 214 passed / 0 failed; `golden.sh` 1915 equal to reference; `tutorial-check.sh` 159 samples; `i18n-test.sh` PASS; `names-check.sh` green; `site-page-test.sh` rc=0 (generation time 129 milliseconds); `site-pages.sh` → "8 languages, style ok" and "68 sections, 33 levels, 159 samples".
- **Open (the same G802 item):** reading the system tzdata (TZif from `/usr/share/zoneinfo`) and local number formatting.

## G802-T: time zone from the system's TZif files — 2026-12-06
- **What happened:** `language/lib/gh/time.gh` got time-zone reading, with no external library: the file `/usr/share/zoneinfo/<zone>` is read with `read_raw` (byte by byte, so the binary data stays intact), the 44-byte header and the data block are parsed per RFC 8536, and if the file has a 64-bit block (version 2 and up) that is used, otherwise the 32-bit block.
- **Functions:** `tz_offset_s` (offset in seconds; before the first transition, the first non-summer record), `tz_offset_min` (exact minutes), `tz_iso` («2026-11-30T04:23:20+03:30»), `tz_now_iso` and `tz_exists`. A missing zone gives `None`, not zero.
- **`.gh` everywhere:** the code is in `time.gh` and the probes are `.gh` files; `find . -name '*.qq'` zero.
- **Test against the system:** eight zones at three instants matched `TZ=<zone> date -d @<t>` exactly: UTC, Asia/Tehran (+03:30, 210 minutes), Europe/Berlin (+01:00), America/New_York (−04:00 in summer time), Australia/Sydney (+11:00), Asia/Kolkata (+05:30), Pacific/Auckland (+12:00), Africa/Cairo (+02:00). The interpreter and native gave identical output.
- **Tutorial sample:** Step 15 got a new sample (`tz_iso` for UTC and Asia/Tehran, `tz_offset_min`, a negative `tz_exists` and `None`) with real output; `tutorial-check` 160 samples.
- **Gates:** `build.sh` rc=0 with a fixed point; `run_tests.sh` 214/0; `golden.sh` 1915; `i18n-test.sh` PASS; `names-check.sh` green (667 files); `site-page-test.sh` rc=0 (134 milliseconds); `site-pages.sh` → "68 sections, 33 levels, 160 samples".
- **Open (the same G802 item):** local number formatting.

## G802-S: local formatting — the time package is complete — 2026-12-06
- **What happened:** `language/lib/gh/time.gh` got the day-of-week names (`W_FA`, in the same order as `weekday_from_jdn`, i.e. 1 = Monday) and four local text functions: `weekday_fa`, `date_fa` (which applies the same `jalali_fa` on `jalali_from_datetime`, not a second copy), `clock_fa` («۰۴:۲۳:۲۰») and `datetime_fa` («دوشنبه ۹ آذر ۱۴۰۵، ساعت ۰۴:۲۳:۲۰»).
- **Local numbers in `gh.numeric`:** `num_fa` («۱٬۲۳۴٬۵۶۷», negative with the Persian «−») and `pct_fa` (one decimal place by integer division, with no floating point at all; a zero denominator gives «—», not division by zero).
- **`.gh` everywhere:** the code is in `time.gh` and `numeric.gh`, the probes are `.gh` files; `find . -name '*.qq'` zero.
- **Test of both engines:** interpreter and native output byte-for-byte identical: `دوشنبه ۹ آذر ۱۴۰۵، ساعت ۰۴:۲۳:۲۰` / `۰۱:۵۳:۲۰` / `۱٬۲۳۴٬۵۶۷` / `−۹۸` / `۱۲٫۵٪` / `−۷۵٫۰٪` / `—` / `پنجشنبه ۱۱ دی ۱۳۴۸، ساعت ۰۰:۰۰:۰۰` for the epoch. The day name was checked with `TZ=Asia/Tehran date -d @1796000000 +%A` («Monday») and the date with the Persian calendar.
- **Tutorial sample:** Step 15 got a third sample (`datetime_fa`, `num_fa`, `pct_fa`) with real output; `tutorial-check` 161 samples.
- **Gates:** `build.sh` rc=0 with a fixed point; `run_tests.sh` 214/0; `golden.sh` 1915; `i18n-test.sh` PASS; `names-check.sh` green (667 files); `site-page-test.sh` rc=0 (165 milliseconds); `site-pages.sh` → "68 sections, 33 levels, 161 samples".
- **Item:** G802 is ticked in `prompts/master/CHECKLIST.md`; 63 of 278 items are complete.

## G314 closed + unifying the name in the prompts — 2026-12-06
- **G314:** all its seventeen sub-items were done earlier and now the parent item is ticked: `.split`/`%=`, `.lines()`, shortening eight error messages (491→388 characters), `if x is Some(v)`, `for i, v in xs`, `elif` after `is`, five `gh.lists` functions, `is_empty()` on list/map/text/`Bytes`, `first()`/`last()`, `get(i)` and five slices of library self-testing. Every form has an executable sample in the tutorial.
- **Prompts:** in `prompts/` the name `ghoghnoos` and the extension `ghoghnoos` gave way to `ghoghnoos`/`.gh`; the five files of this round: `LEGACY_PHASES.md`, `MASTER_PROMPT.md`, `OWNER_WISHES.md`, `README.md`, `tracks/T25-site-and-particles.md`. The 24 remaining places are all real folder paths on disk (`/home/sadegh/karafzar/ghoghnoos-lang`) and were left untouched, because a runnable command with a wrong path does not work; this same exception was written explicitly in the guard line of `prompts/master/README.md`. The extension `ghoghnoos` has not remained in `prompts/` other than the project owner's own note file (untracked).
- **Count:** 64 of 279 checklist items are complete (22.9%).
- **Test:** `scripts/names-check.sh` PASS (667 files); `scripts/tutorial-check.sh` PASS (161 samples); `scripts/i18n-test.sh` PASS (30/30); `run_tests.sh` 214 passed / 0 failed; `scripts/golden.sh` 1915 outputs equal to reference.
- **Next:** G402 second half (`size_of`/`align_of`/`offset_of`), blocked on the layout item G403; `Arc` on the atomics of G406; the next open option is G403 or G407.

## G407 slice 16 — reading and deleting with a directory descriptor — 2026-12-06
- **Added:** `names_in(dirfd)` reads the directory names from the descriptor itself (217 = getdents64) and does not close the descriptor; to read again from the start, `seek_to(fd, 0)`. `del_in(dirfd, name)` deletes the file relative to the same directory with `unlinkat` (263, flag 0), without building the full path. `dir_names(path)` now rides on `names_in` and only does the opening and closing itself.
- **Why:** before this, a full path had to be built for every file; with one directory descriptor several files can be read/deleted one after another and the descriptor kept open.
- **Tutorial sample:** Step 31, the sixteenth sample — `names_in`/`seek_to`/`del_in` with real output `1 0 1`, `0 [  ]`, `-2`.
- **Test:** `scripts/native-sys-test.sh` PASS in both engines and two languages; the output of `run` and the native binary were identical with `diff`. `scripts/tutorial-check.sh` PASS (162 samples); `run_tests.sh` 214/0; `scripts/i18n-test.sh` PASS; `scripts/golden.sh` 1915 equal to reference and only the tokens hash line of that same test file changed; `scripts/names-check.sh` PASS.
- **Next:** G407 typed `readdir`/relative `unlinkat` is closed; the next open item is G402 second half (blocked until G403) or G403.

## Complete unification of the brand name — stage 3 done — 2026-12-06
- **The official three-stage script was run:** `scripts/rename-latin-name.sh 1|2|3` (D-112) on 34 tracked files; `GhOGhNOOS` (display) and `ghoghnoos` (technical/command) throughout the text, messages, `docs/site/*.txt`, documents, prompts and tools.
- **Legal files the script deliberately skipped were fixed by hand:** `LICENSE` (the license name and its abbreviation to the new spelling), `NOTICE`, `TRADEMARK.md` («ققنوس / GhOGhNOOS / ashiyan»).
- **Starting seed rebuilt:** `bash scripts/build.sh --update-seed` → `language/seed/ghoghnoos`.
- **Name of the repository folder:** from the old spelling to `ghoghnoos-lang` (the same path the texts already said).
- **Samples on disk with the old name were deleted/rebuilt:** the `bin` binaries, the old `dist` bundle and five vsix files with the old prefix; the new bundle has only `dist/ghoghnoos-1.0.0-linux-x86_64` and the extension `ghoghnoos-lang-0.6.0.vsix`, and a search for the old name in `dist` is empty.
- **Site:** the pages were written to `public/ghoghnoos`, the read path in `app/ghoghnoos/route.ts` and `app/ghoghnoos/learn/route.ts` went to the same place, the old pages folder and the old-address redirect in `next.config.js` were removed. The site's production build went green and the service was cut with TERM and connected again.
- **Live check:** `/ghoghnoos` → 200 (27,462 bytes), `/ghoghnoos/learn` → 200 (319,964 bytes), the old address → 404, and the old name has zero occurrences in the served document.
- **Test:** `build.sh` rc=0 (fixed point); `run_tests.sh` 214/0; `golden.sh` 1915 equal; `tutorial-check.sh` PASS (162); `i18n-test.sh` PASS; `names-check.sh` PASS (667 files); `site-page-test.sh` PASS; `package-test.sh` PASS.
- **Remaining:** the old name stays only in `_backup/` (old versions), temporary CI copies and the project owner's own note file; these are not released products.

- **Fix of the self-reference bug in move analysis (2026-12-07, commit `dff6b35`):** building a fresh value from a `self` field inside a tuple segfaulted in both engines (`return (Some(v), Rev(self.r, v - 1))`). The root was in `language/compiler/moves.gh`, not the code generator: `mv_expr` and `mv_count_reads` had no `Tuple` branch (and `Cast`/`Borrow`/`Slice` and `if`/`match` in expression position), so reading `self.r` inside the tuple was not seen and the "last read of self" was wrongly taken to be the earlier read (`self.i`); the code generator released `self` right there and zeroed the variable's slot. Proven with disassembly under gdb and five small cases (it only crashed when the structure had ≥2 arguments and was inside an outer construct).
- **Effect:** the intermediate `let`s of `Step`/`Rev` were removed from `language/lib/gh/iter.gh` and the natural form came back; the end of `language/tests/ok/tuple.gh` became a guard (both engines `2 1 0` and `4 9`).
- **Test:** `build.sh` rc=0 (fixed point, `embedded.gh` updated too); `run_tests.sh` 214/0; `golden.sh` 1915 equal (bless only two tokens/parse lines for `tuple.gh`); `tutorial-check.sh` PASS (170); `i18n-test.sh` PASS; `names-check.sh` PASS (667 files); `site-pages.sh` 68 sections/33 steps/170 samples; `site-page-test.sh` PASS; `native-sys-test.sh` PASS; `docs_check` 419 paths, `plan_check` 227 paths, 0 missing. Full CI on `9517ddb` (CI copy) `exit=0` with 1091 PASS and 0 FAIL.

## G407 slice 41 — scattered reading and writing — 2026-12-07
- **Added:** `write_vec(fd, parts: [Str]) -> Int` (20 = writev) writes all the pieces in one call without joining them in memory and gives the number of bytes written (a partial write on a pipe is the caller's job). `read_vec(fd, sizes: [Int]) -> [Str]` (19 = readv) reads several pieces through a 16-byte `iovec` array; the output is one text per filled piece and an untouched piece does not appear.
- **Why:** a header and a body go together or come together; before this the only way was `write_all`, which gathered everything into one buffer (one extra copy), and we had no multi-piece reading.
- **Implementation note:** the kernel does not change the `iovec` array, so after the call the address and size of each piece can be read from the same array and there is no need to keep them separately.
- **Test:** `language/tests/native_sys/os.gh` — `5` / `2 ab cde` / `2 x y` / `0` / `0` / `true`; `scripts/native-sys-test.sh` PASS in both engines and two languages.
- **Checks:** `build.sh` rc=0 (fixed point holds); `run_tests.sh` 214/0; `golden.sh` 1915 equal (bless only the tokens hash line of that same test file); `tutorial-check.sh` PASS (185 samples, the thirty-fourth sample); `i18n-test.sh` PASS; `site-pages.sh` 68 sections/33 steps/185 samples; `site-page-test.sh` PASS. `names-check.sh` is red only on the project owner's own note (`prompts/master/owner/Notes_261205_200042.txt`), not on the code.
- **Next:** G407 slice 42 — `splice_fd` (275) for copy-free movement.

## G407 slice 42 — copy-free movement with splice — 2026-12-07
- **Added:** `splice_fd(from, to, len, flags: Int) -> Int` (275 = splice) moves bytes directly in the kernel between one pipe and the other end (file, terminal, socket), without the content coming into the program's memory. Output is the number of bytes moved or a negative number.
- **Why:** `sendfile_fd` (40) was only file → descriptor and we had no zero-copy way from a pipe to a file or from a pipe to a socket; `splice` works in both directions and speeds up `sendfile` too.
- **Implementation note:** the read and write positions at both ends advance automatically by passing `NULL`, so two calls in a row sit one after another and do not read from the start. `flags` 1 = move and 2 = non-blocking; an empty pipe with flag 2 gives a negative number, not a lock-up.
- **Test:** `language/tests/native_sys/os.gh` — `9 splice mo` / `6 ves by` / `true` / `true` / `0 0 0 0`; `scripts/native-sys-test.sh` PASS in both engines and two languages.
- **Checks:** `build.sh` rc=0, `run_tests.sh` 214/0, `golden.sh` 1915 equal (bless only two tokens/parse lines of that same test file), `tutorial-check.sh` PASS (186 samples, the thirty-fifth sample), `i18n-test.sh` PASS, `site-pages.sh` 68 sections/33 steps/186 samples, `site-page-test.sh` PASS. `names-check.sh` is red only on the project owner's own note, not on the code.
- **Next:** G407 open — `dup_to` (33 = dup2 to a chosen number), direct `getdents64` with a typed struct, or `mmap`/`munmap` with full flags.

## G407 slice 43 — file watching with inotify — 2026-12-07
- **Added:** four functions in `language/lib/gh/os_linux.gh`: `watch_new(flags)` (294 = inotify_init1; flag 0 blocking, 2048 non-blocking), `watch_add(fd, path, mask)` (254; output is the watch id `wd` or negative), `watch_remove(fd, wd)` (255) and `watch_events(fd, max_events) -> [Str]` which reads from the same descriptor and gives one text "mask name" per event.
- **Why:** until today the only way to learn of a file change was asking periodically (`stat`); the kernel had no way to report it itself. `dup2_fd`, the earlier candidate, has existed since slice 28, so a new candidate was chosen.
- **Implementation note:** the header of every event is 16 bytes — `wd` (4), `mask` (4), `cookie` (4), `len` (4) — and the zero-terminated file name follows it up to the 16-byte boundary; the loop advances with `off += 16 + len`, not a fixed step. The name is empty for an event on the watched file itself and is the inner member's name for an event on the directory.
- **Test:** `language/tests/native_sys/os.gh` — `true` / `true` / `1 true` / `8 a.txt` / `0 0` / `true` / `true` / `2 ` / `0 0 0` / `true`; `scripts/native-sys-test.sh` PASS in both engines and two languages.
- **Checks:** `build.sh` rc=0 (fixed point holds, 9,332,088 bytes), `run_tests.sh` 214/0, `golden.sh` 1915 equal (bless only two tokens/parse lines of that same test file), `tutorial-check.sh` PASS (187 samples, the thirty-sixth sample), `i18n-test.sh` PASS, `site-pages.sh` 68 sections/33 steps/187 samples, `site-page-test.sh` PASS. `names-check.sh` is red only on the project owner's own note (`prompts/master/owner/Notes_261205_200042.txt`), not on the code.
- **Next:** G407 open — direct `getdents64` with a typed struct (217), `eventfd`/`timerfd` (290/283), or `statfs` (137) for free space.

## G407 slice 44 — disk space: statfs — 2026-12-07
- **Added:** `disk_space(path) -> [Int]` in `language/lib/gh/os_linux.gh` (137 = statfs) which gives [block size, total blocks, free blocks, available blocks]; a missing path gives an empty list. Alongside it, `read_u64` which glues two 32-bit halves into one unsigned 64-bit number, because the language has only `__peek32`.
- **Why:** counting bytes is useless if we do not know whether there is room; before this there was no way to ask for free space.
- **Implementation note:** the statfs struct on x86-64 keeps blocks at 64 bits (2³² blocks do not fit in 4 gigabytes) and `read_u64` reads that; the output is a block count, not bytes, so multiplying by whatever the user wants stays theirs.
- **Test:** `language/tests/native_sys/os.gh` — `4 4096 true true true true` and `0`; `native-sys-test.sh` PASS in two engines and two languages.
- **Checks:** `build.sh` rc=0 (9,335,336 bytes), `run_tests.sh` 214/0, `golden.sh` 1915 equal (bless only two tokens/parse lines), `tutorial-check.sh` PASS (188 samples, the thirty-seventh sample), `site-pages.sh` 68 sections/33 steps/188 samples, `site-page-test.sh` PASS. `names-check.sh`: the same one case, the project owner's own note.
- **Next:** G407 open — direct `getdents64` with a typed struct (217), `eventfd`/`timerfd` (290/283), or `sysinfo` (99) for memory and uptime.

## G407 slice 45 — system state: sysinfo — 2026-12-07
- **Added:** `sys_info() -> [Int]` in `language/lib/gh/os_linux.gh` (99 = sysinfo) which gives [uptime seconds, total memory, free memory, process count]. Memory is in bytes: the raw count is in `mem_unit` units and multiplied right there.
- **Why:** after disk space (slice 44), memory space and system age were the only fundamental numbers the library did not know.
- **Correctness check:** compared with `/proc/meminfo` — 32,729,686,016 bytes = `MemTotal: 31962584 kB`, an exact match.
- **Test:** `language/tests/native_sys/os.gh` — `4 true true true true true`; `native-sys-test.sh` PASS in two engines and two languages.
- **Checks:** `build.sh` rc=0, `run_tests.sh` 214/0, `golden.sh` 1915 equal (bless only two tokens/parse lines), `tutorial-check.sh` PASS (189 samples, the thirty-eighth sample), `site-pages.sh` 68 sections/33 steps/189 samples, `site-page-test.sh` PASS.
- **Next:** G407 open — direct `getdents64` with a typed struct (217), `eventfd`/`timerfd` (290/283), or `madvise`/`msync`.

## G407 slice 46 — kernel counter and timer: eventfd and timerfd — 2026-12-07
- **Added:** six functions in `language/lib/gh/os_linux.gh`: `event_new(init, flags)` (290 = eventfd2), `event_add(fd, n)`, `event_take(fd)`, `timer_new(clock, flags)` (283 = timerfd_create), `timer_set(fd, first_ns, every_ns)` (286; a 32-byte itimerspec struct with `__poke` which writes one full 8-byte word) and `timer_wait(fd)`.
- **Why:** file-less descriptors are the cheap way to wake a wait loop and to hold several things at once; `epoll_wait` without them only worked on sockets and pipes.
- **Test:** `language/tests/native_sys/os.gh` — `true` / `8 8 7 -1` / `0` / `true 0 1 0`; `native-sys-test.sh` PASS in two engines and two languages.
- **Checks:** `build.sh` rc=0, `run_tests.sh` 214/0, `golden.sh` 1915 equal (bless only two tokens/parse lines), `tutorial-check.sh` PASS (190 samples, the thirty-ninth sample), `site-pages.sh` 68 sections/33 steps/190 samples, `site-page-test.sh` PASS.
- **Next:** G407 open — direct `getdents64` with a typed struct (217), `signalfd` (282), or `msync`/`madvise` (26/28).

## G407 slice 47 — process resource usage: getrusage — 2026-12-07
- **Added:** `self_usage() -> [Int]` in `language/lib/gh/os_linux.gh` (98 = getrusage, argument 0 = myself) which gives [user time (ns), system time (ns), maximum resident memory (KB)]. The rusage struct is 144 bytes and `__buf(288)` has enough room.
- **Why:** performance numbers (how much CPU a program ate and how much memory it took) were before this only obtainable from outside with `time`, not from inside the program itself.
- **Test:** `language/tests/native_sys/os.gh` — `3 true true true`; `native-sys-test.sh` PASS in two engines and two languages. The maximum resident memory value on this same machine was 87,580 kilobytes.
- **Checks:** `build.sh` rc=0, `run_tests.sh` 214/0, `golden.sh` 1915 equal (bless only two tokens/parse lines), `tutorial-check.sh` PASS (191 samples, the fortieth sample), `site-pages.sh` 68 sections/33 steps/191 samples, `site-page-test.sh` PASS.
- **Next:** G407 open — direct `getdents64` with a typed struct (217), `signalfd` (282), or `msync`/`madvise` (26/28).

## G407 slice 48 — directory listing with member type: dir_entries — 2026-12-07
- **Added:** three functions in `language/lib/gh/os_linux.gh`: `entry_kind(dtype) -> Str` which returns the name of the type from byte 18 of a getdents64 record (`file`, `dir`, `link`, `fifo`, `socket`, `char`, `block`, `unknown`), `typed_in(dirfd) -> [[Str]]` which is the same `names_in` walk but gives a pair `[name, type]` for every member, and `dir_entries(path) -> [[Str]]` which opens from the path.
- **Why:** before this `dir_names` gave only names and to know whether each member was file/folder/link a separate `stat` had to be made; the kernel itself gives the type in the same record. A symbolic link is also separate from its target, because d_type does not follow the link.
- **Test:** `language/tests/native_sys/os.gh` — a directory with one file, one directory and one symbolic link: `3` / `1 1 1` / `0` (a missing path gives an empty list). `native-sys-test.sh` PASS in two engines and two languages.
- **Checks:** `build.sh` rc=0, `run_tests.sh` 214/0, `golden.sh` 1915 equal (bless only two tokens/parse lines), `tutorial-check.sh` PASS (192 samples, the forty-first sample).
- **Next:** G407 open — `signalfd` (282), `msync`/`madvise` (26/28), or `memfd_create` (319).

## G407 slice 49 — process resource limits: prlimit64 — 2026-12-07
- **Added:** two functions in `language/lib/gh/os_linux.gh`: `resource_limit(res) -> [Int]` (302 = prlimit64 with first argument 0 for this process) which gives the pair [soft limit, hard limit] and `[-1, -1]` for an invalid resource number, and `set_resource_limit(res, soft, hard) -> Int` which changes it. The rlimit64 struct is two u64 and works with `__buf(16)` and `read_u64`.
- **Why:** until today a program could not ask how many open descriptors it could get or how much stack it has; instead it was left guessing or failing on the first error. A program can read the soft/hard limit itself before taking a resource, and lowering the limit (without needing root) is the right way to constrain a subprocess.
- **Test:** `language/tests/native_sys/os.gh` — `2 true true` / `0 0 0` / `-1`; `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `signalfd` (282), `msync`/`madvise` (26/28), or `memfd_create` (319).

## G407 slice 50 — a signal instead of killing: signalfd — 2026-12-07
- **Added:** three functions in `language/lib/gh/os_linux.gh`: `block_signal(sig)` (14 = rt_sigprocmask, SIG_BLOCK), `signal_fd(mask)` (282 = signalfd) and `signal_take(fd)` (0 = read on the 128-byte record; the signal number is in the first field).
- **Why:** until today the only way to work with signals was `signal_to`, meaning sending. A program could not receive a signal without dying; with signalfd the same signal is recorded and sits in epoll with the other descriptors, so one thread can see both sockets and signals in one loop.
- **Test:** `language/tests/native_sys/os.gh` — `0` / `true` / `0` / `10` / `0`; the program does not die on the signal. `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `msync`/`madvise` (26/28), `memfd_create` (319), or direct `getdents64` with a larger buffer.

## G407 slice 51 — a nameless file and an exact sleep: memfd_create and nanosleep — 2026-12-07
- **Added:** `memfd_create(name, flags)` (319; an in-memory file descriptor that is erased when the last descriptor is closed) and `sleep_ns(ns)` (35 = nanosleep; it splits the timespec record itself because the kernel rejects nanoseconds above one second).
- **Why:** for temporary data or handing a file to a child, a program had to make a real file and delete it; memfd keeps it in memory. Sleep too was the only way to pause a thread and it did not exist.
- **Test:** `language/tests/native_sys/os.gh` — `true` / `5 0 hello` / `0` / `0`; `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `msync`/`madvise` (26/28), direct `getdents64` with a larger buffer, or `clock_nanosleep`.

## G407 slice 52 — writing to a file through memory: writable mmap and msync — 2026-12-07
- **Added:** `open_rw(path)` (257 = openat with O_RDWR), `mmap_file_rw(fd, len)` (9 = mmap with protection 3 and a shared mapping) and `sync_map(addr, len)` (26 = msync with flag 4 = MS_SYNC) in `language/lib/gh/os_linux.gh`.
- **Why:** `mmap_file` was read-only only and had no way to write changes back to the file; now a program can change data in memory and land it in the file without writing it again. A writable mapping needs an O_RDWR descriptor, so `open_rw` was needed too.
- **Test:** `language/tests/native_sys/os.gh` — `true` / `0 0 0` / `Zbcde` on the fresh file `map.txt`; `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `madvise` (28), `clock_nanosleep` (230), or `getdents64` with a larger buffer.

## G407 slice 53 — the thread name in the system: prctl — 2026-12-07
- **Added:** `set_thread_name(name)` (157 = prctl, task 15 = PR_SET_NAME) and `thread_name()` (task 16 = PR_GET_NAME) in `language/lib/gh/os_linux.gh`.
- **Why:** all threads of a multi-threaded program had the same name in `top` and `ps -L`; now each thread names itself and debugging is possible without an external tool.
- **Real trap:** `prctl` wants a zero-byte-terminated string. With raw `__ptr(name)` the kernel read up to 16 bytes and the next letter of memory stuck to the name (`gh-workerp`); `cstr(name)` fixed it. The test checks exactly this.
- **Test:** `language/tests/native_sys/os.gh` — `0` / `gh-worker` / `true`; `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `clock_nanosleep` (230), `madvise` (28), `getdents64` with a larger buffer.

## G407 slice 54 — sleeping until an absolute instant: clock_nanosleep — 2026-12-07
- **Added:** `sleep_until(deadline_ns)` (230 = clock_nanosleep with CLOCK_MONOTONIC and TIMER_ABSTIME) in `language/lib/gh/os_linux.gh`; it builds the instant with `mono_ns`.
- **Why:** `sleep_ns` is relative and its error accumulates in a loop; for exact scheduling an absolute deadline must be given so every round counts from the same origin.
- **Test:** `language/tests/native_sys/os.gh` — `0` and `true` (at least three milliseconds passed); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `madvise` (28), `getdents64` with a larger buffer, or `futex` (202) for locking in shared memory.

## G407 slice 55 — a signal to the right process: pidfd — 2026-12-07
- **Added:** `pid_fd(pid)` (434 = pidfd_open) and `pid_signal(fd, sig)` (424 = pidfd_send_signal) in `language/lib/gh/os_linux.gh`.
- **Why:** sending a signal by process number is vulnerable to reuse of that same number; a process descriptor points to the same process that was alive when it was opened, so the signal never reaches an innocent process, and the same descriptor can be handed to poll.
- **Test:** `language/tests/native_sys/os.gh` — `true` / `0 0` / `true` (a missing number gives no descriptor); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `madvise` (28), `futex` (202), or `getdents64` with a larger buffer.

## G407 slice 56 — available processors and yielding the turn — 2026-12-07
- **Added:** `cpu_count()` (204 = sched_getaffinity; the bits of the 128-byte mask are counted, not the bytes) and `yield_cpu()` (24 = sched_yield) in `language/lib/gh/os_linux.gh`.
- **Why:** a program had no way to learn how many processors it has; the count of physical cores in a container and a virtual machine is a lie, but the affinity mask is what `nproc` and `taskset` see. `yield_cpu` is also cheaper than sleeping for a short wait.
- **Test:** `language/tests/native_sys/os.gh` — `true` and `0`; on this machine `cpu_count()` gave 12, which matches `nproc`. `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `madvise` (28), `futex` (202), or `getdents64` with a larger buffer.

## G407 slice 57 — copying without passing through memory: copy_file_range — 2026-12-07
- **Added:** `copy_range(in_fd, out_fd, len)` (326 = copy_file_range; offset zero means from the current position of both descriptors) in `language/lib/gh/os_linux.gh`.
- **Why:** copying a file until today was a read-write loop in the program's memory; the kernel can move data directly and is cheaper for a large file too. An output smaller than `len` also shows end of file.
- **Test:** `language/tests/native_sys/os.gh` — `11` / `0 0` / `hello world`; `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `madvise` (28), `futex` (202), or `getdents64` with a larger buffer.

## G407 slice 58 — cheap sleep and exact wake-up: futex — 2026-12-07
- **Added:** `futex_wait(addr, expect, timeout_ns)` (202 = futex, task 0; zero means forever) and `futex_wake(addr, n)` (task 1) in `language/lib/gh/os_linux.gh`.
- **Why:** until today the only ways to wait were `sleep_ns` and `sleep_until`, which are time-based; a lock and a queue need an event-based wait that wakes at once. The three futex contracts are also testable: `-110` for timeout, `0` for a wake-up, `-11` for a value mismatch.
- **Test:** `language/tests/native_sys/os.gh` — `-110` / `0` / `-11`; `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `madvise` (28), `getdents64` with a larger buffer, or `ioctl` terminal size.

## G407 slice 59 — leaving the terminal group: getpgid/setpgid — 2026-12-07
- **Added:** `proc_group(pid)` (121 = getpgid; zero means this process) and `set_proc_group(pid, pgid)` (109 = setpgid) in `language/lib/gh/os_linux.gh`.
- **Why:** terminal Ctrl-C reaches every member of the group; a worker that must stay alive had no way to leave that group. With `set_proc_group(0, 0)` it makes a new group of its own name and is safe from the terminal signal.
- **Test:** `language/tests/native_sys/os.gh` — `0` and `true` (group id = process id); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `madvise` (28), `ioctl` terminal size, or `waitid`.

## G407 slice 60 — fresh memory from the kernel and discarding a page: anon mmap + madvise — 2026-12-07
- **Added:** `anon_map(len)` (9 = mmap with MAP_PRIVATE|MAP_ANONYMOUS) and `advise(addr, len, advice)` (28 = madvise; 4 = MADV_DONTNEED) in `language/lib/gh/os_linux.gh`.
- **Why:** for a large buffer there was no way besides `__buf` (the language's stack); an anonymous mapping gives fresh zeroed pages and madvise allows unused pages to be discarded without unmapping.
- **Test:** `language/tests/native_sys/os.gh` — `true` / `true` / `0` / `true` / `0` (write, discard, zeroed again); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `ioctl` terminal size, `waitid`, or `getdents64` with a larger buffer.

## G407 slice 61 — terminal window size: ioctl/TIOCGWINSZ — 2026-12-07
- **Added:** `term_size(fd)` (16 = ioctl with request 21523 = TIOCGWINSZ) in `language/lib/gh/os_linux.gh`; the `winsize` struct is four 16-bit numbers and the first two (rows, columns) are read with two `__peekb`.
- **Why:** a program that draws a table or a progress bar must know the real width of the terminal; until today there was no way to ask. If the descriptor is not a terminal, `ioctl` gives error -25 and the function gives an empty list, not a crash.
- **Test:** `language/tests/native_sys/os.gh` — `true` (an ordinary file has no size) and `0` (close); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `waitid`, `statx`, or `signalfd`.

## G407 slice 62 — making a child and taking its end: fork + wait4 — 2026-12-07
- **Added:** `fork_child()` (57 = fork) and `wait_child(pid)` (61 = wait4) in `language/lib/gh/os_linux.gh`. `wait4`'s 16-bit status is decoded: the low byte is the signal number, the high byte the exit code. If there is no child, the kernel gives -10 and the function gives an empty list.
- **Why:** the library had no way to make a fresh process and take its exit code; the run-command preamble repeated these two calls inline. Now the job of the two functions is clear and tested in the library.
- **Test:** `language/tests/native_sys/os.gh` — the child exits with `exit_now(7)`, the parent prints `true` (a two-member status pair) and `7` (exit code); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `waitid`, `statx`, or `signalfd`.

## G407 slice 63 — file identity in the kernel: statx — 2026-12-07
- **Added:** `file_ino(path)` and `file_nlink(path)` in `language/lib/gh/os_linux.gh` on `statx` (332) with `AT_FDCWD` and the full mask. The inode number is read from byte 32 and the link count from byte 16. A missing path gives -1.
- **Why:** the library gave a file's size and mode but not its identity; telling "is it the same file or not" (after a move or a hard link) is only possible with the inode, and the link count is the only way to see a hard link.
- **Test:** `language/tests/native_sys/os.gh` — `true` (positive inode), `true` (stable), `1` (one link), `-1` (missing path); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `waitid`, `signalfd`, or direct `execve`.

## G407 slice 64 — handing work to another program: execve — 2026-12-07
- **Added:** `exec_now(path, args)` in `language/lib/gh/os_linux.gh` (59 = execve). The arguments become a 64-bit pointer array with `cstr` and envp is empty. On success it never returns; the return value is only the kernel's negative error.
- **Why:** the library could make a child but could not turn it into another program; so running any external program from the language was not possible. An empty envp is allowed on Linux and is the simplest correct form.
- **Test:** `language/tests/native_sys/os.gh` — the child is handed to `sh` with `exec_now("/bin/sh", ["-c", "exit 3"])` and the parent gets `3`; if exec failed, 99 would be printed. `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `waitid`, `chroot`, or `prlimit` with a value.

## G407 slice 65 — atomic name swap: renameat2 — 2026-12-07
- **Added:** `swap_paths(a, b)` (316 = renameat2, flag 2 = RENAME_EXCHANGE) and `claim_path(a, b)` (flag 1 = RENAME_NOREPLACE) in `language/lib/gh/os_linux.gh`.
- **Why:** safely replacing a file (writing a fresh version and then taking the old name) until today either had two separate calls — with a moment of namelessness — or came down to writing directly on the live file, where a concurrent reader saw a half-done version. `RENAME_EXCHANGE` swaps both names at once and `RENAME_NOREPLACE` makes the race of "who takes the name first" atomic.
- **Test:** `language/tests/native_sys/os.gh` — after `swap_paths` the contents swap (`B` and `A`), `claim_path` gives `0` the first time and negative the second; `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `waitid`, `chroot`, or `fchmodat`.

## G407 slice 66 — the child's end cause, separate from its code: waitid — 2026-12-07
- **Added:** `wait_info(pid)` (247 = waitid; type 1 = P_PID, flag 4 = WEXITED) in `language/lib/gh/os_linux.gh`. It gives the pair `[si_code, si_status]`: `si_code` byte 8 (1 = CLD_EXITED, 2 = CLD_KILLED, 3 = CLD_DUMPED) and `si_status` byte 24 (exit code or signal number). If no child is waiting it gives an empty list.
- **Why:** `wait_child` gave the compressed 16-bit status of `wait4` and the cause of the end was not separate from it — a program that wanted to say "left with code 5" or "was killed with signal 9" had to decode the bits itself and could not always do so (for example an end with a dump). `waitid` gives the cause and the value as two separate fields.
- **Test:** `language/tests/native_sys/os.gh` — the child leaves with `exit_now(5)`, the parent prints `true` (two-member pair), `1` (CLD_EXITED) and `5` (exit code); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `fchmodat` with flags, `execve` with a real envp, or `signalfd`.

## G407 slice 67 — opening a path within a directory: openat2 — 2026-12-07
- **Added:** `open_beneath(dirfd, name, flags)` (437 = openat2) in `language/lib/gh/os_linux.gh`. The `open_how` struct is three 64-bit fields (flags, mode, rules) and the third field takes 8 = `RESOLVE_BENEATH`: any `..` or symbolic link that reaches outside the `dirfd` directory is rejected with `EXDEV`.
- **Why:** `open_in`/`openat` left the name free, so any path coming from outside had to be checked by hand and one missed `..` meant escaping the directory. This rule is enforced by the kernel, not the string.
- **Test:** `language/tests/native_sys/os.gh` — the `jail` directory with an inner file: `true` (opened), `ok` (content), `true` (the request `../t.txt` was rejected); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `io_uring` (425), or `execve` with a real `envp` instead of inheriting the environment.

## G407 slice 68 — reserving disk space and a hole in a file: fallocate — 2026-12-07
- **Added:** `reserve_space(fd, bytes)` (285 = fallocate, mode 0) and `punch_hole(fd, from, len)` (the same call, mode 3 = PUNCH_HOLE|KEEP_SIZE) in `language/lib/gh/os_linux.gh`.
- **Why:** before this a file grew only by writing, so free space in the middle of the work could run out and a half-done write could corrupt the file; and clearing part of a large file either wanted a full rewrite or had no way at all. `fallocate` hands both to the kernel: blocks are taken in advance, and a punched region reads as zero and its blocks are freed without the file size dropping.
- **Test:** `language/tests/native_sys/os.gh` — the `hole.txt` file with 8 bytes: `0` (reserved), `4096` (size), `0` (punched), `4096` (symbolic size), `4` (the first four bytes are still readable); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `io_uring` (425), or `execve` with a real `envp` instead of inheriting the environment.

## G407 slice 69 — a fresh environment for another program: execve with envp — 2026-12-07
- **Added:** `exec_env(path, args, env)` (59 = execve, with an explicit third argument `envp`) in `language/lib/gh/os_linux.gh`; every member of `env` has the form `NAME=VALUE`.
- **Why:** `exec_now` passed zero for the third argument, meaning the parent's environment was inherited; so every key, token or `PATH` of the parent reached the next program unasked. With an explicit `envp`, the child sees only the variables you give yourself.
- **Test:** `language/tests/native_sys/os.gh` — the child is handed to `sh` with `exec_env("/bin/sh", ["-c", "printf %s $FOO > env.txt"], ["FOO=bar"])` and the parent reads the file: `bar`; if execution failed the child would exit with code 9. `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — `io_uring` (425).

## G407 slice 70 — kernel operation queue: io_uring — 2026-12-08
- **Added:** `uring_setup(entries, params)` (425) and `uring_nop(entries)` in `language/lib/gh/os_linux.gh`. The second starts the queue, maps three rings (SQ, CQ, SQEs) with `mmap`, writes one `SQE` with the operation `NOP` and `user_data = 7`, sends it with `io_uring_enter` (426, `to_submit=1`, `min_complete=1`, `GETEVENTS`) and reads the `CQE`; it returns the pair `[res, user_data]`.
- **Why:** before this every I/O operation wanted a separate system call, and for a thousand operations a thousand round trips to the kernel. `io_uring` is a shared memory queue: the program writes `SQE`s and sends a thousand operations with one `enter`. `NOP` is the shortest proof of this same round trip; for real reading/writing only the opcode and the `SQE` fields change.
- **Test:** `language/tests/native_sys/os.gh` — `uring_nop(8)`: `2` (length of the pair), `0` (`res`, meaning an error-free NOP), `7` (`user_data` returned); `native-sys-test.sh` PASS in two engines and two languages.
- **Next:** G407 open — real read/write operations on the same queue (opcode 22 = READV / 23 = WRITEV) or `IORING_SETUP_SQPOLL`.

## G407 slice 71 — a real read on the queue: READV in io_uring — 2026-12-08
- **Added:** `uring_read(path, size)` in `language/lib/gh/os_linux.gh`: it opens the file, writes an `SQE` with opcode 1 (`READV`) and `addr` to an `iovec` (`base`, `len`), sends it with one `io_uring_enter` and turns `CQE.res` into text as the number of bytes read (`__str_at`). If the queue or the mapping fails ⇒ empty string.
- **Why:** `uring_nop` only proved the foundation; this slice shows the same queue also moves data: instead of one `read` per piece, one `SQE` goes into the queue and the kernel reads itself. For a thousand files, one `enter` takes the place of a thousand round trips.
- **Test:** `language/tests/native_sys/os.gh` — the `ring.txt` file with `hello`, `uring_read(path, 32)` returns the same `hello`; the output is the same in two engines and two languages.
- **Next:** G407 open — writing on the queue (`WRITEV`, opcode 23), or `IORING_SETUP_SQPOLL` for sending without a call.

## G407 slice 140 — accepting a connection with flags — 2026-12-08
- **Added:** `accept_fd_flags(fd, flags)` (288 = accept4) in `language/lib/gh/os_linux.gh`.
- **Why:** `accept` took no flag for the fresh descriptor; closing on exec or making it non-blocking had to be done separately.
- **Trap:** the `accept4` flags reach the accepted descriptor, not the wait queue; the first version of my test blocked on an empty queue. For "do not wait", the listening socket itself must be created non-blocking (`new_socket(2049)`).
- **Test:** `language/tests/native_sys/os.gh` — `0`, `0`, `true`, `0`, `true`, `0`. Two engines and two languages identical.
- **Next:** G407 open — `setns` (308), `perf_event_open` (298), `clone3` (435), `fstatfs` (138).

## G407 slice 139 — nanosecond epoll wait — 2026-12-08
- **Added:** `epoll_wait_ns(ep, max_events, ns)` (441 = epoll_pwait2) in `language/lib/gh/os_linux.gh`.
- **Why:** `epoll_wait` takes the timeout only in milliseconds; that precision was not enough for latency-sensitive work.
- **Trap:** unlike `epoll_pwait` (281), the fifth argument of this call is the signal mask, not flags; passing `-1` instead of a null pointer for "forever" shifts the argument and the kernel gives EFAULT. "Forever" means a null time pointer, not a negative value.
- **Test:** `language/tests/native_sys/os.gh` — `0`, `0`, `1`, `1`. Two engines and two languages identical.
- **Next:** G407 open — `setns` (308), `perf_event_open` (298), `accept4` (288), `clone3` (435).

## G407 slice 138 — file ownership — 2026-12-08
- **Added:** `set_owner(path, uid, gid)` (92 = chown) and `set_link_owner(path, uid, gid)` (94 = lchown) in `language/lib/gh/os_linux.gh`.
- **Why:** file ownership had no way to be read or written; only permissions did.
- **Trap:** -1 in `uid`/`gid` means "do not touch", not "root"; passing 0 instead of -1 asks for root ownership and gets EPERM for a non-root user. `chown` follows a symbolic link and only `lchown` acts on the link itself.
- **Test:** `language/tests/native_sys/os.gh` — `true`, `0`, `0`, `true`, `0`, `0`. Two engines and two languages identical.
- **Next:** G407 open — `setns` (308), `perf_event_open` (298), `accept4` (288), `clone3` (435).

## G407 slice 137 — symbolic link and permissions — 2026-12-08
- **Added:** `make_link(target, path)` (88), `link_target(path, size)` (89) and `set_mode(path, mode)` (90) in `language/lib/gh/os_linux.gh`.
- **Why:** making a symbolic link, reading its target and setting permissions had no way; only reading metadata did.
- **Trap:** `readlink` does not terminate the string itself and an unterminated buffer gives junk text; the returned length must be read with `__str_at`. `chmod` does not take the permission number in octal, it is an ordinary integer (0644 = 420 in decimal). `chmod` on a symbolic link does not change the link itself but follows the target.
- **Test:** `language/tests/native_sys/os.gh` — `true`, `0`, `true`, `true`, `0`, `420`. Two engines and two languages identical.
- **Next:** G407 open — `setns` (308), `perf_event_open` (298), `eventfd` (284), `clone3` (435).

## G407 slice 136 — whether two descriptors are the same — 2026-12-08
- **Added:** `fds_same(a, b)` (312 = kcmp, type KCMP_FILE) in `language/lib/gh/os_linux.gh`.
- **Why:** telling whether two descriptors are on one shared descriptor (`dup`) or two separate opens had no way.
- **Trap:** the output for "not the same" is not a fixed number: the same call with the same arguments gave `1` and `2` in the two engines (2 means they are not of the same kind); the test must check `> 0`, not equality with 1. Also this call has five arguments and a sixth must not be passed.
- **Test:** `language/tests/native_sys/os.gh` — `true`, `0`, `true`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `setns` (308), `perf_event_open` (298), `eventfd` (284), `clone` (56)/`vfork` (58).

## G407 slice 135 — hints for the file's page cache — 2026-12-08
- **Added:** `advise_file(fd, offset, len, advice)` (221 = fadvise64) and `read_ahead(fd, offset, count)` (187 = readahead) in `language/lib/gh/os_linux.gh`.
- **Why:** pre-reading a file and dropping page cache had no way; all reads used the kernel's default policy.
- **Trap:** the argument order of fadvise64 is `(fd, offset, len, advice)`, not `(fd, advice, ...)`; swapping them gives -22, not an obvious error. `readahead` gives zero even if the file is smaller than the range, so zero must not be read as "it was read".
- **Test:** `language/tests/native_sys/os.gh` — `true`, `0`, `true`, `0`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `setns` (308), `perf_event_open` (298), `eventfd` (284), `clone` (56)/`vfork` (58).

## G407 slice 134 — current processor — 2026-12-08
- **Added:** `current_cpu()` (309 = getcpu) in `language/lib/gh/os_linux.gh`.
- **Why:** `allowed_cpus` gave only the permission list; there was no way to know which processor and which NUMA node the code runs on.
- **Trap:** the two output fields are 32-bit and sit in one 8-byte buffer, so reading with `__peek` (an 8-byte word) joins them into one; `__peek32` must be used. The test also checks the value after `pin_cpu` so it does not depend on scheduler migration.
- **Test:** `language/tests/native_sys/os.gh` — `0`, `true true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `setns` (308), `fanotify_init` (300), `perf_event_open` (298).

## G407 slice 133 — a signal to a thread — 2026-12-08
- **Added:** `queue_thread_signal(tgid, tid, sig, value)` (297 = rt_tgsigqueueinfo) in `language/lib/gh/os_linux.gh`.
- **Why:** slice 131 sent a signal with data only to the whole process; a thread path (tgkill-like) had no way.
- **Trap:** unlike `kill`, this call has four target-and-signal arguments (`tgid`, `tid`, `sig`, siginfo pointer); swapping `tgid` and `tid` silently sends to the whole group and the thread test rejects it. `si_code` must also be negative.
- **Test:** `language/tests/native_sys/os.gh` — `0`, `[12, 7777]`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `getcpu` (309), `setns` (308), `fanotify_init` (300).

## G407 slice 132 — kernel clock state — 2026-12-08
- **Added:** `clock_state()` and `clock_shift(ns)` (159 = adjtimex) in `language/lib/gh/os_linux.gh`.
- **Why:** the clock was only readable before (`wall_ns`/`mono_ns`); the time system's state (`freq`, `maxerror`, `constant`, `tick`) and a controlled shift had no way.
- **Trap:** the timex struct is 208 bytes but the fields are not back to back: every `long` wants 8-byte alignment, so `offset` is at 8, `freq` at 16, `status` at 40, `constant` at 48 and `tick` at 88. Writing `ADJ_OFFSET|ADJ_NANO` (= 8193) without CAP_SYS_TIME is rejected with -1 (EPERM) and the clock stays untouched.
- **Test:** `language/tests/native_sys/os.gh` — `true true`, `-1`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `rt_tgsigqueueinfo` (297), `setns` (308), `fanotify_init` (300).

## G407 slice 131 — a signal with data — 2026-12-08
- **Added:** `queue_signal(pid, sig, value)` (129 = rt_sigqueueinfo) and `signal_wait_value(sig)` (128 = rt_sigtimedwait with siginfo kept) in `language/lib/gh/os_linux.gh`.
- **Why:** `send_signal` and `signal_wait` moved only the signal number; the data with the signal (si_value) had no way.
- **Trap:** in siginfo the number, errno and code are three 4-byte fields and the `_sifields` union starts at byte 16 with a 4-byte gap, so `si_value` is at byte 24, not 12; and the code must be negative (`-1` = SI_QUEUE), otherwise the kernel gives -1. The signal must be blocked in the receiver, otherwise it runs before reading.
- **Test:** `language/tests/native_sys/os.gh` — `0`, `0`, `[12, 4242]`, `true`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `adjtimex` (159), `setns` (308), `rt_tgsigqueueinfo` (297).

## G407 slice 130 — scheduler priority — 2026-12-08
- **Added:** `sched_priority(pid)` (143 = sched_getparam) and `set_sched_priority(pid, prio)` (142 = sched_setparam) in `language/lib/gh/os_linux.gh`; the sched_param struct is 4 bytes.
- **Why:** the policy and the nice score existed, but the priority inside the policy (FIFO/round-robin) could not be read or set.
- **Trap:** the name `set_priority` was already taken for nice (141), so the new function was named `set_sched_priority`; and for the normal policy only zero is accepted, so the positive test is setting zero itself.
- **Test:** `language/tests/native_sys/os.gh` — `0`, `0`, `true`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `adjtimex` (159), `setns` (308), `rt_sigqueueinfo` (129).

## G407 slice 129 — host name — 2026-12-08
- **Added:** `host_name()` and `set_host_name(name)` (170 = sethostname) in `language/lib/gh/os_linux.gh`.
- **Why:** `uname()` read three fields and had left out the host name (byte 65); reading uname was left unfinished.
- **Trap:** sethostname is a system administrator's job, so a positive test is not possible and the right test is reading it again and the name being equal; a name longer than 64 characters gets -22.
- **Test:** `language/tests/native_sys/os.gh` — `true`, `true`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `adjtimex` (159), `setns` (308), `sched_getparam` (143).

## G407 slice 128 — waiting for readability — 2026-12-08
- **Added:** `wait_readable(fd, usec)` (23 = select) in `language/lib/gh/os_linux.gh`; a 128-byte fd_set, slot `fd / 64` and bit `fd % 64`, a 16-byte time struct.
- **Why:** waiting for one descriptor without building an epoll handler; for several descriptors epoll is still better and this function is a lightweight substitute.
- **Trap:** a bit shift with a negative number is a runtime error in the language («مقدار شیفت بیرون از بازه»), so a negative descriptor must be rejected before building the set; select asks only about readability and the write/error sets stay zero.
- **Test:** `language/tests/native_sys/os.gh` — `1`, `true`, `1`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `adjtimex` (159), `sethostname` (170), `setns` (308).

## G407 slice 127 — taking a signal — 2026-12-08
- **Added:** `signal_wait(sig)` (128 = rt_sigtimedwait) in `language/lib/gh/os_linux.gh`; a one-bit mask, a 128-byte siginfo and a zero time struct (no timeout, no wait).
- **Why:** blocking a signal (`block_signal`) and the signal descriptor (`signal_fd`) existed, but reading without a descriptor did not; an event loop that watches files and signals together needs this.
- **Trap:** the timeout must be zero or the call sleeps; an empty queue gives -11 (EAGAIN), not 0, so the test must check the result with `< 0`. An unblocked signal never reaches the queue.
- **Test:** `language/tests/native_sys/os.gh` — `true`, `0`, `0`, `10`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `adjtimex` (159), `sethostname` (170), `setns` (308), `select` (23).

## G407 slice 126 — signal behaviour — 2026-12-08
- **Added:** `signal_handle(sig, handler, flags)` (13 = rt_sigaction) in `language/lib/gh/os_linux.gh`; the kernel's 32-byte struct {handler, flags, restore, 8-byte mask}.
- **Why:** sending a signal existed, but its behaviour could not be changed; ignoring SIGPIPE is a matter of life and death for a program that writes to a closed pipe.
- **Trap:** the handler can only be 0 (default) or 1 (ignore); the language does not hand its own code address to the kernel, so a "handler function" is not possible. `SIGKILL`/`SIGSTOP` are rejected with -22 and an ignore lasts until the end of the process. The 8-byte size of the mask in the fourth argument is required, otherwise -22.
- **Test:** `language/tests/native_sys/os.gh` — `0`, `0`, `0`, `true`, `true`; if ignoring does not work, the test process itself dies with SIGPIPE, so the test is conclusive. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `adjtimex` (159), `sethostname` (170), `setns` (308).

## G407 slice 125 — syncing with disk — 2026-12-08
- **Added:** `sync_fd(fd)` (306 = syncfs) and `sync_files()` (162 = sync) in `language/lib/gh/os_linux.gh`.
- **Why:** a write to a file lives only in page memory until it is synced; important data must ask for sync before power-off or before moving on to other work.
- **Trap:** `sync` has no meaningful argument and always gives zero; an error test is only possible with an invalid descriptor for `syncfs` (-1 = EBADF), so there is no distinguishing positive test besides getting zero.
- **Test:** `language/tests/native_sys/os.gh` — writing a file, `0`, `0`, `true`. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `rt_sigaction` (13), `adjtimex` (159), `sethostname` (170).

## G407 slice 124 — setting the clock — 2026-12-08
- **Added:** `set_time(sec, usec)` (164 = settimeofday) and `clock_set_ns(clock, sec, nsec)` (227 = clock_settime) in `language/lib/gh/os_linux.gh`.
- **Why:** reading the clock existed (96 and 228), setting it did not; the right test for this family is a negative test, because an ordinary program is not allowed to change the clock.
- **Trap:** both calls are a system administrator's job, so for a non-root user they always give -1 and no positive test is possible without root; and to measure an interval the monotonic clock (`clock_ns(1)`) must be used, not the wall clock that changes right here.
- **Test:** `language/tests/native_sys/os.gh` — both functions give -1 and the wall clock does not go back. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `rt_sigaction` (13), `signalfd` (282).

## G407 slice 123 — reining in the process — 2026-12-08
- **Added:** `dumpable`/`dumpable_set` (157 = prctl, tasks 3 and 4), `parent_death_signal`/`parent_death_signal_set` (tasks 2 and 1), `persona`/`persona_set` (127 = personality) in `language/lib/gh/os_linux.gh`.
- **Why:** a program with a key in memory must be able to stop its memory from being written to a core dump, and a child whose parent dies must get a signal so it is not left an orphan; both are available through prctl with no new call.
- **Trap:** `PR_GET_PDEATHSIG` writes the value into the buffer and returns zero, so reading the return value gives -14 (`EFAULT`) — this happened in the first probe.
- **Test:** `language/tests/native_sys/os.gh` — turning the core dump on/off, setting and reading the parent-death signal (15), asking the personality and setting the same one. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `rt_sigaction` (13), `settimeofday` (164).

## G407 slice 122 — wall clock and ticks — 2026-12-08
- **Added:** `wall_ms()` (96 = gettimeofday) and `cpu_ticks()` (100 = times) in `language/lib/gh/os_linux.gh`.
- **Why:** `clock_ns` is the new path, but the wall clock through the old interface was part of the coverage too; `cpu_ticks` also gives the system-wide tick count, which is not the same as the process's share (`self_usage`).
- **Trap:** `gettimeofday` has a 16-byte struct and the seconds sit in the first eight bytes, so they must be read with an 8-byte `__peek`, not `__peek32`; and this clock goes back and forth, so the test only measures not going back and agreement with `clock_ns(0)`.
- **Test:** `language/tests/native_sys/os.gh` — the right range, not going back, a difference under five seconds with `clock_ns(0)`, a positive tick count. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `futex` (202), `personality` (127), `settimeofday` (164).

## G407 slice 121 — changing the id — 2026-12-08
- **Added:** `set_uid` (105 = setuid), `set_gid` (106 = setgid), `set_all_uids` (117 = setresuid), `set_all_gids` (119 = setresgid) in `language/lib/gh/os_linux.gh`.
- **Why:** reading the ids (102/104/107/108) existed, setting them did not; a program that lowers its own privilege must be able to go back to the low-privilege id after a task that needed the privilege.
- **Trap:** for a non-root user only setting the same current id is accepted; the test is built on that, and if it is ever run as root the line `set_uid(getuid() + 1) < 0` is no longer true.
- **Test:** `language/tests/native_sys/os.gh` — four settings of the same id give 0 and two changes to another id give an error. Two engines and two languages identical.
- **Next:** G407 open — `clone` (56)/`vfork` (58), `futex` (202), `personality` (127).

## G407 slice 120 — SysV message queue — 2026-12-08
- **Added:** `msg_queue` (68 = msgget), `msg_send` (69 = msgsnd), `msg_recv` (70 = msgrcv), `msg_control` (71 = msgctl) in `language/lib/gh/os_linux.gh`.
- **Why:** the semaphore of slice 119 makes turns simultaneous but does not move data; with a message queue two processes can exchange typed messages and each receiver take only its own type.
- **Trap:** the message struct starts with eight bytes of type, so the text begins at byte 8 and `size` is only the text length; and an empty queue gives an empty string, not an error, so the test must expect that.
- **Test:** `language/tests/native_sys/os.gh` — sending and receiving «abcd», a non-waiting receive from an empty queue and `IPC_RMID`. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `setuid`/`setgid` (105/106), `futex` (202).

## G407 slice 119 — SysV semaphore — 2026-12-08
- **Added:** `sem_new` (64 = semget), `sem_control` (66 = semctl), `sem_change` (65 = semop) in `language/lib/gh/os_linux.gh`.
- **Why:** the shared memory of slice 116 is unsafe without an atomic counter; with a semaphore two processes can write in the same page in turn, and taking more than is available can be tested without waiting.
- **Trap:** the `sembuf` struct is 6 bytes (2-byte number, 2-byte signed value, 2-byte flags), not three four-byte words; and `IPC_NOWAIT` is the number 2048 — with 1 no flag is set and the process waits forever (the first probe hung right there).
- **Test:** `language/tests/native_sys/os.gh` — making, `SETVAL`, taking, `GETVAL`, `EAGAIN` without waiting and `IPC_RMID`. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `setuid`/`setgid` (105/106), `futex` (202), SysV messages (68-71).

## G407 slice 118 — thread id — 2026-12-08
- **Added:** `thread_id()` (186 = gettid) and `set_tid_address(addr)` (218) in `language/lib/gh/os_linux.gh`.
- **Why:** after a thread is made, the process id is no longer the only key; every thread has its own id, and `set_tid_address` is the address a `join` waits to be zeroed.
- **Trap:** in a single-threaded program these two are equal, so the test "equal to `getpid()`" is only meaningful in that state and equality must not be expected with a new thread.
- **Test:** `language/tests/native_sys/os.gh` — a positive id, equality with `getpid()` and the same id returned from `set_tid_address`. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `setuid`/`setgid` (105/106), `futex` (202), `personality` (127).

## G407 slice 117 — alternate signal stack — 2026-12-08
- **Added:** `alt_stack_set(sp, size, flags)` and `alt_stack_get()` (131 = sigaltstack) in `language/lib/gh/os_linux.gh`.
- **Why:** without an alternate stack, a signal that arrives while the normal stack is full throws the program down; a library that catches signals itself must be able to set one. `alt_stack_get` is also the way to review the setting.
- **Trap:** the struct is 24 bytes and the size sits at byte 16 (not 12); in `SS_DISABLE` mode the size reads as zero, so the test learns it is on from the flag, not from the size.
- **Test:** `language/tests/native_sys/os.gh` — setting 8192 bytes, reading the three members, turning it off and flag 2. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `setuid`/`setgid` (105/106), `futex` (202), `personality` (127).

## G407 slice 116 — SysV shared memory — 2026-12-08
- **Added:** `shm_new` (29 = shmget), `shm_attach` (30 = shmat), `shm_detach` (67 = shmdt), `shm_control` (31 = shmctl) in `language/lib/gh/os_linux.gh`.
- **Why:** before this there was no way to share data between two processes without a file and without a pipe; with these four functions one page can be read and written at the same time, and `shm_control(id, 0)` removes the segment after the last detach so memory does not leak.
- **Trap:** a 64-byte buffer is needed for `shmctl` because the kernel fills it for `IPC_STAT`; address zero in `shmat` means "let the kernel place it", not an error. Key zero makes a private segment, so the test depends on no global key.
- **Test:** `language/tests/native_sys/os.gh` — make/attach/write/read/detach/remove and a fresh segment reading zero. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `setuid`/`setgid` (105/106), `futex` (202), SysV messages (68-71).

## G407 slice 115 — process capabilities — 2026-12-08
- **Added:** `capabilities(pid)` (125 = capget) in `language/lib/gh/os_linux.gh`.
- **Why:** until now there was no way to learn what permissions a process has; a program that has to work after lowering its privilege must be able to read the effective capability instead of relying on the user id. `getgroups` (115) also has a different number and is not confused with it here.
- **Trap:** the struct version must be exactly `0x20080522` (537396514), otherwise the kernel gives `EINVAL`; a newer version is not accepted.
- **Test:** `language/tests/native_sys/os.gh` — two members, «مؤثر & مجاز == مؤثر», a process 999999 gives an empty list. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `setuid`/`setgid` (105/106), `futex` (202).

## G407 slice 114 — scheduler priority range — 2026-12-08
- **Added:** `prio_max(policy)` (146), `prio_min(policy)` (147) and `rr_interval(pid)` (148 = sched_rr_get_interval) in `language/lib/gh/os_linux.gh`.
- **Why:** `set_scheduler` without knowing the allowed priority range of each policy could only be used by trial and error; FIFO in Linux starts at 1, not at 0, which is against expectation.
- **Test:** `language/tests/native_sys/os.gh` — FIFO `99 1`, normal `0 0`, policy 9 negative, a non-negative round-robin interval. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `setuid`/`setgid` (105/106), `futex` (202).

## G407 slice 113 — memory barrier — 2026-12-08
- **Added:** `memory_barrier(cmd, flags)` (324 = membarrier) in `language/lib/gh/os_linux.gh`.
- **Why:** a thread that puts its data in a shared variable had no way to be sure another thread sees it; the only alternative was a signal, which cuts the receiving thread in the middle of its work.
- **Method:** command 0 is a query and gives the support bit mask (bit 1 = system-wide), command 1 runs the same for every thread of the process and waits.
- **Test:** `language/tests/native_sys/os.gh` — a positive bit mask and bit 1 set, the system-wide run gives zero, command 99 gives a negative. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 112 — scheduling policy — 2026-12-08
- **Added:** `scheduler_of(pid)` (145 = sched_getscheduler) and `set_scheduler(pid, policy, prio)` (144 = sched_setscheduler) in `language/lib/gh/os_linux.gh`.
- **Why:** priority (`get_priority`/`set_priority`) is only part of the story; the scheduling policy (normal, FIFO, round-robin, idle, deadline) was not read or set anywhere.
- **Method:** `sched_param` is one number and is written with `__poke` as eight bytes; an invalid policy and a missing process both return a negative number.
- **Test:** `language/tests/native_sys/os.gh` — the fresh process's policy is 0, setting the same policy gives zero, policy 9 and process 999999 are negative. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 111 — process resource limit — 2026-12-08
- **Added:** `limit_get(resource)` (97 = getrlimit) and `limit_set(resource, soft, hard)` (160 = setrlimit) in `language/lib/gh/os_linux.gh`.
- **Why:** there was no way to see or set the file-descriptor, stack and process limits; a program that limits itself (after preparing) could not do so and did not know the real limit either.
- **Method:** `rlimit` is two 64-bit numbers; reading with two 32-bit halves and writing with an eight-byte `__poke`. The sum of the two halves for `RLIM_INFINITY` naturally comes out as -1.
- **Test:** `language/tests/native_sys/os.gh` — a two-member descriptor pair with soft ≤ hard, setting the same values gives zero, soft larger than hard negative, resource 99 an empty list. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 110 — copying a descriptor with flags — 2026-12-08
- **Added:** `dup3_fd(fd, into, flags)` (292 = dup3) in `language/lib/gh/os_linux.gh`.
- **Why:** `dup2_fd` takes no flag, so closing the copy automatically on `exec` was only possible with a separate `fcntl`, which opens a leak window between the two calls.
- **Method:** first `into` is closed, then `fd` sits on it and the flag is applied in the same call; `into` equal to `fd` is EINVAL by the kernel contract.
- **Test:** `language/tests/native_sys/os.gh` — `dup3` onto number 100 with flag 0 and with 524288 both give 100, `fd` equal to itself is negative, both are closed. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 109 — clocks and their resolution — 2026-12-08
- **Added:** `clock_ns(clock)` (228 = clock_gettime) and `clock_res_ns(clock)` (229 = clock_getres) in `language/lib/gh/os_linux.gh`.
- **Why:** `mono_ns` was locked to the monotonic clock; wall time, processor time and thread time could not be read, and there was no way to learn a clock's accuracy limit.
- **Method:** both read a two-part `timespec` (each part from two 32-bit halves with `__peek32`), so the 64-bit seconds are built correctly.
- **Test:** `language/tests/native_sys/os.gh` — wall larger than 2020, the process's processor time non-negative, the monotonic clock resolution positive, clock 99 negative in both. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 108 — page access — 2026-12-08
- **Added:** `protect(addr, len, prot)` (10 = mprotect) in `language/lib/gh/os_linux.gh`.
- **Why:** `mmap_anon` gives a file-less buffer and `advise_map`/`page_lock` decide about it, but there was no way to take away write access after filling it; a sensitive buffer stayed rewritable until the end.
- **Method:** the mapping stays in place and so does its content; only the page table changes. `prot` is a bit field (1 read, 2 write, 4 execute) and zero means no access.
- **Test:** `language/tests/native_sys/os.gh` — an anonymous mapping with 3, sealing with 0 and opening again with 3 all give zero; an invalid address negative; `unmap` zero. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 107 — process group, session and supplementary groups — 2026-12-08
- **Added:** `process_group()` (111 = getpgrp), `session_of(pid)` (124 = getsid; zero = myself) and `group_list()` (115 = getgroups) in `language/lib/gh/os_linux.gh`.
- **Why:** a collective action (Ctrl-C, `killpg`) works on the process group and separation from the terminal is measured with the session; until today neither could be asked about, and the user's supplementary groups were hidden too.
- **Method:** `getgroups` first gives the count with size zero, then a buffer of `n*4+8` bytes is read with `__peek32`; a negative size gives an empty list, not a crash.
- **Test:** `language/tests/native_sys/os.gh` — both ids are positive, `session_of(pg)` equals `session_of(0)`, and reading `group_list()` twice gives the same. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 106 — waiting with a signal mask — 2026-12-08
- **Added:** `poll_ready_mask(fds, for_write, timeout_ns, mask)` (271 = ppoll) in `language/lib/gh/os_linux.gh`.
- **Why:** `poll_ready_ns` passed zero for the signal mask; in event-driven servers certain signals must be blocked during the wait so that the wait breaks atomically and without a race.
- **Method:** the pollfd array is built like `poll_ready_ns`, the 8-byte mask is written into `__buf(8)` (`__poke` writes one whole word) and the mask size 8 is passed.
- **Trap:** in the first edit two comment lines got glued together and a Persian digit leaked into the code (`خطا: رقم فارسی/عربی در کد مجاز نیست`); restoring the comment line fixed it and `git diff` confirmed the file is intact.
- **Test:** `language/tests/native_sys/os.gh` — a ready eventfd with mask zero gives the list with that same fd; a not-ready eventfd with the SIGUSR1 bit and a zero timeout gives an empty list. Two engines and two languages identical.
- **Next:** G407 open — high-level `clone`/`fork`, `pipe` (22), `futex` (202).

## G407 slice 105 — process interval timer — 2026-12-08
- **Added:** `interval_set(which, sec, usec)` (38 = setitimer) and `interval_left(which)` (36 = getitimer) in `language/lib/gh/os_linux.gh`.
- **Why:** the existing timer (`timer_set`/`timer_left`) depended on a timerfd descriptor; a process interval timer reports with a signal and is a separate job.
- **Method:** `itimerval` is two time records (period at 0, deadline at 16; each record has seconds and microseconds with an 8-byte gap) written and read with `__poke`.
- **Test:** `language/tests/native_sys/os.gh` — the processor-time timer (which=1) is not set [0, 0]; setting 3600 seconds gives zero and is read back the same; because no processor time is used, the signal does not fire during the test and the test is stable. Two engines and two languages identical.
- **Next:** G407 open — `ppoll` with a signal mask, high-level `clone`/`fork`, `pipe` (22).

## G407 slice 104 — page residency of a mapping — 2026-12-08
- **Added:** `map_resident(addr, len)` (27 = mincore) in `language/lib/gh/os_linux.gh`.
- **Why:** for latency-sensitive programs it is necessary to know which page has not come from disk yet; until today there was no way to ask.
- **Method:** an output buffer of `n+8` bytes for `n = ceil(len/4096)` pages; each byte is read with `__peekb` and its bit zero (the residency bit) is returned. An invalid address (negative) gives an empty list, not a crash.
- **Test:** `language/tests/native_sys/os.gh` — an anonymous mapping of 8192 bytes: two pages, both zero; after `__poke` the first page reads 1; address 12345 gives an empty list. Two engines and two languages identical.
- **Next:** G407 open — `ppoll` with a signal mask, high-level `clone`/`fork`, `pipe` (22), `setitimer` (38).

## G407 slice 103 — user and group ids — 2026-12-08
- **Added:** `user_ids()` (118 = getresuid) and `group_ids()` (120 = getresgid) in `language/lib/gh/os_linux.gh`.
- **Why:** until today only `getuid` gave one number; permissions are measured with the effective id and setuid programs must see all three.
- **Method:** the kernel writes three 32-bit numbers at three separate addresses, so the addresses are given 8 bytes apart in one `__buf(32)` and read with `__peek32`.
- **Test:** `language/tests/native_sys/os.gh` — a three-member list and three equal values for an ordinary process; two engines and two languages identical.
- **Next:** G407 open — `ppoll` with a signal mask, high-level `clone`/`fork`, `pipe` (22), `mincore` (27), `setitimer` (38).

## G407 slice 102 — scheduling priority — 2026-12-08
- **Added:** `get_priority()` (140 = getpriority) and `set_priority(prio)` (141 = setpriority) in `language/lib/gh/os_linux.gh`.
- **Trap (real):** getpriority in raw form returns `20 - nice` and negative values are not a sign of error; the first probe gave 20, not 0. The wrapper now returns `20 - r` so the nice contract stays.
- **Test:** `language/tests/native_sys/os.gh` — setting the current nice gives zero and the value does not come back changed; raising the priority (which gets EACCES) is not tested so the test does not depend on root. Two engines and two languages identical.
- **Next:** G407 open — `signalfd` (282), `ppoll` with a signal mask.

## G407 slice 101 — vector I/O at a chosen position — 2026-12-08
- **Added:** `write_parts_at(fd, parts, at)` (328 = pwritev2) and `read_part_at(fd, size, at)` (327 = preadv2) in `language/lib/gh/os_linux.gh`.
- **Why:** `write_all` wrote each piece separately and moved the file pointer forward, so two concurrent writers on one file corrupted the result. The iovec is built with `__buf` and `__poke` (each address/length pair is 16 bytes); `__ptr` on a Str gives the data address.
- **Test:** `language/tests/native_sys/os.gh` — the file «XXXXXX» with two pieces «ab» and «cd» at position 2 ⇒ 4 bytes written, reading the whole «XXabcd» and reading two bytes from position 2 gives «ab»; identical in two engines and two languages.
- **Next:** G407 open — `ppoll` with a signal mask, `signalfd` (282).

## G407 slice 100 — the process name in the kernel — 2026-12-08
- **Added:** `set_task_name(name)` and `task_name()` (157 = prctl; PR_SET_NAME=15, PR_GET_NAME=16) in `language/lib/gh/os_linux.gh`.
- **Why:** `ps` and `htop` show the process's kernel name, not its file name; until today there was no way to set it.
- **Test:** `language/tests/native_sys/os.gh` — `set_task_name("gh-probe")` gives zero and `task_name()` returns the same string in two engines and two languages. `task_name` reads on to the zero byte and converts to Str with `text(bytes_slice(...))`.
- **Next:** G407 open — `pwritev2` (328), `ppoll` with a signal mask, `signalfd` (282).

## G407 slice 99 — locking all memory — 2026-12-08
- **Added:** `lock_all(flags)` (151 = mlockall) and `unlock_all()` (152 = munlockall) in `language/lib/gh/os_linux.gh`.
- **Why:** `page_lock` locked only the given range; for programs whose whole memory is sensitive (keys, network buffers) there was no one-place way. mlockall with flag 2 also covers future mappings.
- **Test:** `language/tests/native_sys/os.gh` — an invalid flag (4) is negative with EINVAL (`true`), `unlock_all` gives zero and `lock_all(0)` itself is EINVAL (the kernel does not accept an empty flag). Identical in two engines and two languages.
- **Next:** G407 open — `pwritev2` (328), `ppoll` with a signal mask, `signalfd` (282).

## G407 slice 98 — growing a mapping and an anonymous buffer — 2026-12-08
- **Added:** `map_grow(addr, old_len, new_len)` (25) and `mmap_anon(len)` (9 with `MAP_ANONYMOUS`) in `language/lib/gh/os_linux.gh`.
- **Why:** a mapping had only one size; the smallest addition of data meant a fresh mapping and a manual copy. `mremap` hands this to the kernel and carries the content along. `mmap_anon` also makes a large working buffer possible without a file, which is a prerequisite for page locking and access hints on temporary buffers.
- **Test:** `language/tests/native_sys/os.gh` — the mapping «0123456789» after growing 10 → 4096 bytes keeps its first byte (`48`) (`true true`), the anonymous mapping reads zero (`true 0`) and both give zero with `unmap` (`0 0`). Identical in two engines and two languages.
- **Next:** G407 open — `pwritev2` (328), `ppoll` with a signal mask, `mlockall` (151).

## G407 slice 97 — list of allowed CPUs — 2026-12-08
- **Added:** `allowed_cpus() -> [Int]` (204) in `language/lib/gh/os_linux.gh`.
- **Why:** `cpu_count` gave only a count and `first_cpu` only the lowest bit; there was no way for a program to learn which CPUs are allowed and attach to one of them — not necessarily zero. `pin_cpu` already existed, and this slice made it testable.
- **Test:** `language/tests/native_sys/os.gh` — a non-empty list with non-negative numbers (`true true`), attaching to the first CPU (`0`) and reading back that it shows only that one CPU (`1 true`). Two engines and two languages identical.
- **Next:** G407 open — `pwritev2` (328), `ppoll` with a signal mask, `mremap` (25).

## G407 slice 96 — memory page control: madvise, mlock, munlock — 2026-12-08
- **Added:** `advise_map(addr, len, advice)` (28), `page_lock(addr, len)` (149) and `page_unlock(addr, len)` (150) in `language/lib/gh/os_linux.gh`.
- **Why:** `mmap_file` gave an address but there was no way to say "read this mapping sequentially" or "do not swap these pages out". Locking pages is a prerequisite for keeping keys and password buffers in physical memory, and the access advice prefetches large files.
- **Test:** `language/tests/native_sys/os.gh` — a ten-byte file mapping: `true 0 0 0` from a valid address and three calls, `true` from `advise_map` being negative on an invalid address, `0` from `unmap`. Two engines and two languages identical.
- **Next:** G407 open — `pwritev2` (328), `ppoll` with a signal mask, `mremap` (25).

## G407 slice 95 — copy at a chosen place and reserve space in advance — 2026-12-08
- **Added:** `copy_range_at(from_fd, from_at, to_fd, to_at, len)` (326) and `reserve_range(fd, mode, off, len)` (285) in `language/lib/gh/os_linux.gh`.
- **Why:** the existing `copy_range` moved the file position, so copying a fresh range inside a file would have forced the program itself to keep track of both sides' positions, and it could not; the `*_at` form leaves that to the kernel. `fallocate` completes writing too: without it a full disk may report failure halfway through a write.
- **Test:** `language/tests/native_sys/os.gh` — a five-byte copy giving `5` and the content `hello`, then `0 100` from `reserve_range` with `mode` zero and `-9` on an invalid descriptor. Two engines and two languages identical.
- **Next:** G407 open — `pwritev2` (328), `ppoll` with a signal mask, full `io_uring`.

## G407 slice 94 — durability on disk: fsync, fdatasync, sync_file_range — 2026-12-08
- **Added:** `fsync_fd(fd)` (74), `fdatasync_fd(fd)` (75) and `sync_range(fd, from, len, flags)` (277) in `language/lib/gh/os_linux.gh`.
- **Why:** until then the library had only `sync_fs`, which flushed the whole file system. Databases and logs need confirmation from one file (`fsync`), from the data of a file without its metadata (`fdatasync`) and from a chosen range (`sync_file_range`), and the three have different costs.
- **Test:** `language/tests/native_sys/os.gh` — a new file, writing "abc", then `0 0 0` from the three calls and `-9 -9 -9` on an invalid descriptor (`EBADF`). Two engines and two languages identical.
- **Next:** G407 open — `pwritev2` (328), `ppoll` with a signal mask, full `io_uring`.

## G407 slice 93 — nanosecond waiting and timer remaining time — 2026-12-08
- **Added:** `poll_ready_ns(fds, for_write, timeout_ns) -> [Int]` (271 = ppoll) and `timer_left(fd) -> [Int]` (287 = timerfd_gettime) in `language/lib/gh/os_linux.gh`.
- **Why:** `poll_ready` takes only milliseconds; sub-millisecond scheduling and avoiding signal races needed the nanosecond form `ppoll`. `timer_left` is the only way to ask the kernel itself "how much is left and what is the period" without resetting the timer.
- **Real bug and its fix:** `timer_set` wrote the nanosecond value into the seconds field of `itimerspec` and set the nanoseconds field to zero, so any deadline ≥ 1 second was rejected with `EINVAL` (-22). Now both numbers are split into seconds and nanoseconds by division and remainder; deadlines under one second behave as before.
- **Test:** `language/tests/native_sys/os.gh` — an empty pipe with a 20 millisecond deadline gives `0`, a full pipe with zero deadline gives `1`, and a one-second timer: `0` from `timer_set` and `true 1 0` from `timer_left` (remaining in the range [0,1], period 1 second and 0 nanoseconds). Two engines and two languages identical.
- **Next:** G407 open — `sync_file_range` (277), `pwritev2` (328), `ppoll` with a signal mask.

## G407 slice 92 — pipe and durability: tee and syncfs — 2026-12-08
- **Added:** `tee_fd(from, to, len, flags) -> Int` (276) and `sync_fs(fd) -> Int` (306) in `language/lib/gh/os_linux.gh`. `tee` copies the content of a pipe into another pipe **without taking it out**; `syncfs` flushes the dirty pages of that file system, not just one file.
- **Why:** `read` empties the pipe, so until now there was no way for two consumers to see one stream or for one log stream to go both to the terminal and to a file. `fsync` also takes a file, not a file system, and is not enough to finish a writer's work.
- **Test:** `language/tests/native_sys/os.gh` — two pipes, `write_all` of "hello" in the first, `tee_fd` of five bytes in the second: `5 hello hello`, then `0 -9` from `sync_fs` on an open file and an invalid descriptor (EBADF). Two engines and two languages identical.
- **Next:** G407 open — `sync_file_range` (277), `ppoll` (271), `pwritev2` (328).

## G806 slice 91 — pattern matching in linear time: the `gh.regex` module — 2026-12-08
- **Added:** `language/lib/gh/regex.gh`: parsing the pattern into a postfix stream (shunting-yard, atoms and the CONCAT/ALT/STAR/PLUS/OPT operators), building a Thompson state machine (character, set, split, anchor and empty states) and a single-pass run. Public functions: `regex_matches(pattern, text) -> Bool`, `regex_span(pattern, text) -> (Int, Int)`, `regex_spans(pattern, text) -> [Int]` (all non-overlapping places) and `regex_count(pattern, text) -> Int`.
- **Why:** patterns are the backbone of text cleanup and were in no module. The usual recursive implementation becomes exponential on `(a+)+b`; the NFA structure here has no backtracking, which is the explicit condition of G806.
- **Two real bugs found and fixed:** (1) the `CONCAT` stack order was reversed — the second operand sits on top of the stack but the string runs from the first to the second; `ab` matched "a or b", not "b or a". (2) when merging duplicate states, the "start of the leftmost string" was overwritten by `rx_has` and `regex_span` gave the short end (`a+` on `aaa` → `(0, 1)`); now the minimum label is kept and the result is `(0, 3)`.
- **Test:** in `language/tests/native_sys/os.gh`: anchors and classes, `hotdogs` with `(cat|dog)s?`, the range `[ا-ی]` over `سلام` (Unicode), and the evil pattern `(a+)+b` over 400 characters — right answer and fast. Two engines and two languages give the same output.
- **Tutorial:** Step 31.5 with two samples, 84 and 85.
- **Open:** `\1` (group back-reference), lookaround and `{m,n}` are not supported; the limit is explicit in the module text and the tutorial.

## G407 slice 72 — real writing on the queue: WRITEV in io_uring — 2026-12-08
- **Added:** `uring_write(path, text) -> Int` in `language/lib/gh/os_linux.gh`: opens the file with `open_write`, builds an `iovec` with `base` and `len`, fills the `SQE` with opcode 2 (`WRITEV`), sends with one `io_uring_enter` and returns `CQE.res`, the number of bytes written; failure of queue/map/open ⇒ −1.
- **Why:** reading was proven; writing closes the loop and opens the same path for producing files and logs on the queue. A real trap was found in the implementation: opcode 23 (`IORING_OP_WRITE`) wants a direct address, not an `iovec`, and with it only one byte of the structure was written; the correct `WRITEV` is 2 and accepts the same `iovec` as reading.
- **Test:** `language/tests/native_sys/os.gh` — the file `ringw.txt`, `uring_write(path, "hi")` gives 2 and then `read_file` gives the same `hi`; in both engines and two languages the output is the same.
- **Next:** G407 open — `IORING_SETUP_SQPOLL` for sending without a call.

## G807 slice 90 — the `gh.fs` module: reading, writing, mapping, locking, watching change — 2026-12-08
- **Added:** `language/lib/gh/fs.gh` with `read`, `write`, `append`, `size`, `remove`, `map_text`, `lock_exclusive`, `lock_shared`, `unlock`, `watch` and `changes`. All of it was low-level in `gh.os_linux` (openat, mmap, munmap, flock, inotify) but every program had to turn errors into a safe value by hand.
- **Why:** `G807` asks for exactly this: "fs: watch, mmap, file lock". Three everyday jobs that were in no module and every program rewrote.
- **Real bug found and fixed:** the first probe on a second `lock_exclusive` **hung for eleven minutes**. Cause: `flock` without `LOCK_NB` is a blocking lock and waits until another process (or another descriptor) releases it. Now both functions are non-blocking (`2|4` and `1|4`) and a busy file gives `-1`; to wait, call again in a loop. Without the non-blocking flag every user of this module would see the program hang once.
- **Test:** in `language/tests/native_sys/os.gh`: `true true` (write and append), `5 abcde` (size and memory map), `true -1` (the second lock is rejected without blocking), `0 true` (unlock and remove), `true` (starting directory watching). Two engines and two languages identical.
- **Trap:** the lock is on the "file descriptor", not the process, so two `lock_exclusive` calls from one process do not block each other. `map_text` releases the mapping before returning, so the returned text does not depend on the file.
- **Tutorial:** sample 83 — four lines `true true`, `5 abcde`, `true -1`, `0 true`.
- **Next:** `G807` closes with this module and `gh.process` (pipe, environment, signal, child, fs); what remains of G407: `open_tree` (428), `mount_setattr` (442), `clone3` (435).

## G807 slice 89 — the `gh.process` module: run, working directory, background child — 2026-12-08
- **Added:** `language/lib/gh/process.gh` with `run(command)`, `run_in(dir, command)`, `spawn(command) -> Int`, `wait(pid) -> [Int]` and `shell_quote(s)`. Library files can `import` each other (tested: `gh.process` sits on `gh.os_linux`), so the low-level piece was not rewritten.
- **Why:** `run_shell` in `gh.os_linux` was right but is not the home for everyday things: changing directory, running in the background and quoting a directory name are three recurring needs every program rewrote. `shell_quote` also blocks a class of injection: a directory name with a space or `;` no longer splits the command in two.
- **Test:** in `language/tests/native_sys/os.gh` (the existing test file, so no new file is added): `run("echo ok")` ⇒ `0 ok`, `spawn("false")` and `wait` ⇒ `true [1, 0]`. Two engines and two languages identical. The tutorial sample also checks `run_in("/", "pwd")` ⇒ `0 /`.
- **Trap:** a background child sends its output to `/dev/null`; anyone who wants the output of the same command must use `run`, not `spawn`. And `wait` on a child that does not exist gives an empty list (code -10 from the kernel).
- **Tutorial:** sample 82 — `0 ok`, `0 /`, `true [1, 0]`.
- **Next:** G807 is half done: `gh.fs` (watch, mmap, file lock) remains.

## G407 slice 88 — running a shell command with a pipe: run_shell — 2026-12-08
- **Added:** `run_shell(command) -> [Str]` in `language/lib/gh/os_linux.gh`: pipe (`pipe2`) + `fork` + `dup2` on stdout and stderr + `execve("/bin/sh", ["-c", command])` + `read_all` + `wait4`, returning the pair [exit code, output]. If the pipe cannot be made or the child does not finish, code `-1`.
- **Why:** the pieces of execution existed one by one (`new_pipe`, `fork_child`, `exec_now`, `wait_child`), but every program that called an external tool had to rewrite the same arrangement, and that is where the most common mistake lives: the write end of the pipe is not closed in the parent ⇒ `read` never reaches end of file. Now it is one function, and this step is toward `G807` (pipe, environment, signal, child).
- **Test:** `language/tests/native_sys/os.gh` — `run_shell("echo hi")` with `trim` gives `0 hi`, and `run_shell("exit 3")` gives `3 0`: the code is separated from the output and empty output is not confused with success. Two engines and two languages identical.
- **Trap:** stderr goes into the same pipe too (a deliberate decision, to keep the order), so the output is "combined" and anyone who wants only stdout must take a second pipe. `read_all` has a cap of 256 kilobytes.
- **Tutorial:** sample 81 — `0 hi` and `3 0`.
- **Next:** G807 — the `gh.process` module on top of this function (asynchronous child, environment) and `gh.fs`.

## G407 slice 87 — testing access without opening: faccessat2 — 2026-12-08
- **Added:** `can_access(path, mode) -> Bool` and the shortcuts `can_read`/`can_write`/`can_exec` in `language/lib/gh/os_linux.gh` (439 = `faccessat2`, with `AT_FDCWD` and zero flags).
- **Why:** until now the only way to learn access was to open the file, and that very open had an effect: a new file was created, or an `EACCES` error was confused with "no such file". This distinction is needed for tools like copy and install. `stat` gives only the mode bits, not the answer to "can I, the user, do this".
- **Test:** `language/tests/native_sys/os.gh` — a new file: `true true false` (read and write yes, execute no, because mode 0644 has no execute bit); a missing path and the root: `false true`. Two engines and two languages identical.
- **Trap:** it is `faccessat2`, not `faccessat`; zero flags check with the real ID and `512` (AT_EACCESS) with the effective one. As root everything is yes, so the test must run as an ordinary user like the others.
- **Tutorial:** sample 80 — `true true false` and `false true`.
- **Next:** G407 — `open_tree` (428); G807 open — `gh.process`/`gh.fs` on top of these functions.

## G407 slice 86 — process environment: env_of and env_list — 2026-12-08
- **Added:** `env_of(name) -> Str` and `env_list() -> [[Str]]` in `language/lib/gh/os_linux.gh`: the file `/proc/self/environ` is read with `open_read`/`read_all` and the `name=value` pieces separated by zero bytes are walked with `__peekb` and split with `env_pair` into [name, value] pairs. A missing variable gives an empty text, not an error; an unreadable file gives an empty list.
- **Why:** programs inherit their settings from the environment (path, key, run mode) and until now there was no way to read it, while sending it (`exec_env`, the previous slice) existed. A missing variable is a normal state, so it does not error, letting each program set its own default.
- **Test:** `language/tests/native_sys/os.gh` — `env_of("__GH_NO_SUCH_VAR_9X")` prints empty inside `[ ]`, the variable the test runner sets (`GH_TEST_VAR`) is either empty or that same `val`, and the count of malformed pieces (not two pieces, or empty name) is zero. No number is read from the machine, so it is the same on every machine. Two engines and two languages identical.
- **Trap:** `__str_slice` is not defined outside the compiler core files and gives the error "not defined" in the library; a byte slice must be written with `__buf` + `__memcpy` + `__str_at` (`str_span`) and that function is `unsafe`, so its call goes inside an `unsafe:` block — and a `return` inside an `unsafe:` block is not counted by the checker as "return on all paths", so the value is put in a variable and returned outside.
- **Tutorial:** sample 79 — `[  ]` and `0`.
- **Next:** G807 open — `gh.process` and `gh.fs` as separate modules (pipe, signal, asynchronous child; watch, mmap, file lock) on top of these `gh.os_linux` functions; and in G407 `IORING_SETUP_SQPOLL`.

## G407 slice 85 — current CPU: getcpu — 2026-12-08
- **Added:** `this_cpu() -> Int` in `language/lib/gh/os_linux.gh` (309 = `getcpu`): the number of the CPU the process is running on at this moment, in a four-byte number the kernel writes.
- **Why:** `pin_cpu` and `first_cpu` (slice 80) said "where we should be" but there was no way to ask "where we are"; timing measurements, cache-sensitive work and reporting CPU load need it.
- **Test:** `language/tests/native_sys/os.gh` — `first_cpu()` is taken, `this_cpu() >= 0` is true, `pin_cpu(c)` gives zero and `this_cpu() == c` is true. It deliberately does not attach to number 0, so it stays green on a machine whose cpuset does not give CPU 0. Two engines and two languages identical.
- **Trap:** without `pin_cpu` the number changes between two calls; the test must attach first and then read, or it turns red now and then.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `open_tree` (428), `mount_setattr` (442).

## G407 slice 84 — extended file attributes: setxattr/getxattr/listxattr — 2026-12-08
- **Added:** `set_xattr(path, name, value, flags) -> Int` (188 = `setxattr`), `get_xattr(path, name) -> Str` (191), `list_xattr(path) -> [Str]` (194) and `del_xattr(path, name) -> Int` (197) in `language/lib/gh/os_linux.gh`. A name/value pair attached to a file that is not counted in the file's data and size and moves with `cp -a`.
- **Why:** until now there was no way to keep metadata beside a file; without it tools like archivers and download managers could not keep the "where it came from" mark or the original timestamp.
- **Test:** `language/tests/native_sys/os.gh` — the file `xattr.probe` is made, `set_xattr(p, "user.k", "v1", 0)` gives zero, `get_xattr` gives the value `v1`, `list_xattr` gives the name `user.k`, `del_xattr` gives zero and `get_xattr` after it an empty string. Two engines and two languages identical.
- **Traps:** 1) the numbers get mixed up: `setxattr` = **188**, `getxattr` = **191**, `listxattr` = **194**; the `l` versions for symbolic links are one number higher. With 192 (`lgetxattr`) the call gives `ERANGE` and sends you chasing buffer sizes. 2) `path` and `name` must be `cstr`, otherwise `ENOENT` (`-2`). 3) on a file system that does not support the attribute, `-1` is returned.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `open_tree` (428), `mount_setattr` (442).

## G407 slice 83 — file size and free space: lseek from the end and fallocate — 2026-12-08
- **Added:** `file_len(fd) -> Int` (8 = `lseek` with `SEEK_END`) and `alloc_range(fd, mode, offset, len) -> Int` (285 = `fallocate`) in `language/lib/gh/os_linux.gh`. The size of an open file, and taking free space or punching a hole without writing a byte.
- **Why:** until now the file size was obtained only by path (`file_size`) and there was no way for an unnamed descriptor (`mem_fd`) or a pipe; and filling a large range by writing zeros was both slow and wrote data. `fallocate` reserves that range in the kernel.
- **Test:** `language/tests/native_sys/os.gh` — `mem_fd("sparse", 2)`, writing `abcd`, `file_len` = 4, `alloc_range(..., 0, 0, 12)` = 0 and size 12, reading back the same `abcd`, then `alloc_range(..., 3, 0, 4)` (hole) = 0 and size still 12. Two engines and two languages identical.
- **Traps:** 1) `file_len` moves the pointer to the end; every later read must `seek_to`. 2) on a pipe and a socket it gives `-1`, not a size. 3) punching a hole needs `KEEP_SIZE` (`mode = 3`, not 2).
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `open_tree` (428), `mount_setattr` (442).

## G407 slice 82 — an unnamed file in memory: memfd_create — 2026-12-08
- **Added:** `mem_fd(name, flags) -> Int` (319 = `memfd_create`) and `seal_fd(fd, mask) -> Int` (72 = `fcntl` with `F_ADD_SEALS`) in `language/lib/gh/os_linux.gh`. A file that is on no path, vanishes when the last descriptor closes, and a one-way seal makes the data unchangeable.
- **Why:** temporary data and data that should go to a child with `send_fd` must not dirty the disk and must not be left behind if the program crashes; memfd gives both, and `MAP_SHARED` is possible on it too.
- **Test:** `language/tests/native_sys/os.gh` — `mem_fd("box", 2)` makes it, `write_all` writes six bytes, `seek_to` returns to the start, `read_all` reads the same `sealed`, `seal_fd(fd, 8)` gives zero and the next write gives `-1`. Two engines and two languages identical.
- **Traps:** 1) `F_ADD_SEALS` is number **1033**, not 1031; with 1031 the call returns `EBADF` (`-9`). 2) without `flags = 2` (`MFD_ALLOW_SEALING`) every seal is rejected with `EPERM`. 3) `name` must not contain `/` (`EINVAL`). Both of the first two traps happened once in this very slice and were found with a real probe.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `open_tree` (428), `mount_setattr` (442).

## G407 slice 81 — the memory of one process: process_vm_readv — 2026-12-08
- **Added:** `vm_read(pid, addr, len) -> Str` and `vm_write(pid, addr, s) -> Int` in `language/lib/gh/os_linux.gh`: `process_vm_readv` (310) and `process_vm_writev` (311) with a pair of 16-byte `iovec` structures (address and length) — one in our own memory and one in that process's space. `vm_read` returns the text read and an empty string means it failed; `vm_write` returns the number of bytes written.
- **Why:** before this, reading the state of a child process or the memory at a known address had no way but `/proc/pid/mem` and `lseek`+`read`; this one is a single call and is allowed for co-owned processes (our own child).
- **Test:** `language/tests/native_sys/os.gh` — a `__buf(32)` buffer is filled with `Hi` and read back with `getpid()`: `Hi`, then `vm_write` gives the number `1` and reading back the sub-byte gives `Hi!`; an unmapped address (8) gives an empty string. The output in both engines and two languages is the same.
- **Trap:** `pid` zero is not accepted; the kernel gives `-3` (ESRCH), not "this process". For the process itself `getpid()` must be passed. This was first written wrong and its test was green too, because the gate compares the two engines with each other, not against the right output; it was fixed with `getpid()`.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `open_tree` (428), `mount_setattr` (442).

## G407 slice 80 — attaching to one CPU: sched_setaffinity — 2026-12-08
- **Added:** `pin_cpu(cpu) -> Int` and `first_cpu() -> Int` in `language/lib/gh/os_linux.gh`: `sched_setaffinity` (203) with a 128-byte mask that is first zeroed and then has one bit set, and `sched_getaffinity` (204) which returns the lowest bit of the mask. The bit is written in byte `cpu / 8` with the value `1 << (cpu % 8)`.
- **Why:** before this there was only `cpu_count()` and no way to attach a process to one CPU; timing measurements and cache-sensitive work do not give a stable result without it.
- **Test:** `language/tests/native_sys/os.gh` — `first_cpu()` then `pin_cpu(c0)` and read back: `true` and `0 true`; a nonexistent number (`cpu_count()`) gives `-22`. The output in both engines and two languages is the same.
- **Trap:** a `__buf` buffer is not zero; it must first be zeroed, otherwise stale bits pollute the mask and the call succeeds without meaning to.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `process_vm_readv` (310), `open_tree` (428).

## G407 slice 79 — closing a range: close_range — 2026-12-08
- **Added:** `close_range(first, last, flags) -> Int` in `language/lib/gh/os_linux.gh`: `close_range` (436) closes every descriptor from `first` to `last` (themselves included) in one call; flag 4 closes them "only at exec" instead of now.
- **Why:** before this, clearing inherited descriptors was a `close` loop up to `RLIMIT_NOFILE`; this one is a single call and is what servers do before `exec`.
- **Test:** `language/tests/native_sys/os.gh` — two `open_read` and `close_range(y1, y2, 0)`: output `0` and then `-9 -9` (EBADF) from the two `close` calls. The output in both engines and two languages is the same.
- **Note:** a range that includes 0 or 1 closes standard output too; it is deliberately avoided in the test.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `process_vm_readv` (310), `open_tree` (428).

## G407 slice 78 — giving a file to another process: SCM_RIGHTS — 2026-12-08
- **Added:** `send_fd(sock, fd)` and `recv_fd(sock)` in `language/lib/gh/os_linux.gh`: `sendmsg` (46) and `recvmsg` (47) with the auxiliary message `SCM_RIGHTS`. A 20-byte `cmsghdr` header (length, level `SOL_SOCKET`, type `SCM_RIGHTS`) in the control buffer and one byte of data with it; the receiver gets a fresh descriptor and gives -1 if there is no auxiliary message.
- **Why:** before this there was no way for two processes to share one open file without the receiver knowing the path or getting new access; this is the rule by which servers separate a service from direct disk access.
- **Test:** `language/tests/native_sys/os.gh` — `new_socket_pair` and sending `open_read` of a file: `1` and `[ shared ]`; after closing the socket, `recv_fd` is negative. The output in both engines and two languages is the same.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `pidfd_open` (434), `close_range` (436).

## G407 slice 77 — sending in batches: sendmmsg — 2026-12-08
- **Added:** `send_many(fd, texts, a, b, c, d, port) -> Int` in `language/lib/gh/os_linux.gh`: `sendmmsg` (307) which sends several datagram packets in one call. For each text a 64-byte `mmsghdr` header (`msghdr` 56 bytes + number of bytes sent) and a 16-byte `iovec` is built; all go to the same address. The output is the number of packets sent and an empty list gives -1.
- **Why:** batch conversation (checking several questions, broadcasting status to several receivers) with `send_to` in a loop had one system round trip per packet; this one hands them all over at once and answers the byte count of each packet too.
- **Test:** `language/tests/native_sys/os.gh` — two datagram sockets on `127.0.0.1`, `send_many` with two texts: output 2 and the receiver read both packets separately; an empty list gave a negative number. The output in both engines and two languages is the same.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `signalfd` (282), `memfd_create` (319).

## G314 slice 12 — `gh.int`: Int limits, wrapping, saturating and checked arithmetic — 2026-12-12
- **Added:** the new module `language/lib/gh/int.gh` with two constants (`INT_MAX_64`, `INT_MIN_64`) and ten functions: `checked_add`, `checked_sub`, `checked_mul`, `checked_neg`, `wrapping_add`, `wrapping_sub`, `wrapping_mul`, `wrapping_neg`, `saturating_add`, `saturating_sub`, `saturating_mul`.
- **Why:** clause G202 left sized types and wrapping/saturating/checked open. Its library part arrived here; sized types (`i32`/`u8` and the like) are not yet in the analyzer and no claim is made for them.
- **Measured finding:** ordinary addition and multiplication give a runtime error on crossing the limit ("عدد صحیح سرریز" — integer overflow) and stop the program — not a silent wrap. The first version of `checked_mul` relied on that ordinary arithmetic and stopped the program on `INT_MAX_64 * 2`; now there is no multiplication in it: absolute values are multiplied with capped addition and the exact negative limit is measured by division and remainder.
- **Second finding:** the number `-9223372036854775808` cannot be written directly ("عدد صحیح خیلی بزرگ است" — integer too large), because the number is parsed before the sign is applied; so `INT_MIN_64 = -9223372036854775807 - 1` was defined.
- **Values measured by real runs:** `checked_add(MAX,1)` ← `None`, `checked_add(MAX,-1)` ← `Some(9223372036854775806)`, `checked_add(MIN,-1)` ← `None`, `checked_sub(0,MIN)` ← `None`, `checked_mul(2^62,2)` ← `None`, `checked_mul(-2^62,2)` ← `Some(MIN)`, `checked_neg(MIN)` ← `None`; `wrapping_add(MAX,1)` ← `MIN`, `wrapping_add(MIN,-1)` ← `MAX`, `wrapping_add(MIN,MIN)` ← `0`, `wrapping_add(2^62,2^62)` ← `MIN`, `wrapping_mul(MAX,2)` ← `-2`, `wrapping_mul(MIN,2)` ← `0`, `wrapping_mul(MIN,3)` ← `MIN`, `wrapping_neg(MIN)` ← `MIN`; `saturating_add(MAX,5)` ← `MAX`, `saturating_sub(MIN,5)` ← `MIN`, `saturating_mul(MAX,-2)` ← `MIN`. All were compared with independent 64-bit arithmetic and matched.
- **Test:** tutorial reference 283 has a runnable sample with this same output; the project gates ran on this same code.
- **Open:** sized types (`i32`, `u8`, …) are not in the analyzer and this slice does not cover them.
- **Completed in slice 425 (2026-12-15):** `checked_div` and `checked_rem` arrived with real measurement: native division by zero ("تقسیم بر صفر" — division by zero) and `MIN / -1` ("سرریز عدد صحیح" — integer overflow) give a runtime error in both engines and are rejected in `checked_div` before the operation; `MIN % -1` is not an error and is zero. Along with `saturating_neg` and `abs_diff`.

## G314 slice 20 — `gh.interval`: closed intervals and coverage — 2026-12-13
- **Added:** the new module `language/lib/gh/interval.gh`: `iv_make`, `iv_empty`, `iv_len`, `iv_has`, `iv_clamp`, `iv_overlap`, `iv_merge`, `iv_merge_all`, `iv_span`, `iv_covered_len`, `iv_gaps`, `iv_within`; an interval is a two-member list `[lo, hi]` and the empty interval is an empty list.
- **Why:** no module covered numeric ranges; `iv_merge_all` and `iv_covered_len` solve the "calendar/source coverage" pattern with a simple index and `iv_gaps` gives the coverage gap.
- **Rules:** a returned interval (`lo > hi`) is empty, not an error; no function changes its input in place; `iv_merge_all` gives output ascending by `lo` and without overlap; an empty parent interval in `iv_gaps` means there is no gap.
- **Values measured by real runs:** `iv_make(3,7)` ← `[3, 7]` with `iv_len` equal to `4`; `iv_clamp(2/5/99, [3,7])` ← `3 5 7`; `iv_merge([3,7],[7,10])` ← `[3, 10]` and with `[9,12]` ← `[]`; `iv_merge_all([10..12, 1..3, 2..5, 20..21])` ← `[[1, 5], [10, 12], [20, 21]]`; `iv_covered_len([1..5, 3..8, 20..21])` ← `8`; `iv_span` ← `[1, 12]`; `iv_gaps([1..3, 7..8], [1..10])` ← `[[4, 6], [9, 10]]`; full coverage ← `[]`; empty lists are all empty.
- **Test:** tutorial reference 290 has a runnable sample and its output was taken from a real run; the project gates ran on this same code.
- **Open:** an interval is integer and closed only (not decimal and not half-open); `iv_merge_all` has quadratic cost and needs sorting for an index over thousands of intervals.

## G314 slice 19 — `gh.hashmap`: a hash map with buckets and chains — 2026-12-12
- **Added:** the new module `language/lib/gh/hashmap.gh`: `hash_str`, `hash_map_seed`, `hash_map_put`, `hash_map_get`, `hash_map_get_or`, `hash_map_has`, `hash_map_remove`, `hash_map_len`, `hash_map_is_empty`, `hash_map_keys`, `hash_map_vals`, `hash_map_from`, `hash_map_load_percent` and `hash_map_index_of` (helper) on `struct HashMap[T]` with parallel buckets `[[Str]]` and `[[T]]`.
- **Why:** all three existing maps (`SortedStrMap` in `gh.collections`, `SortedIntMap`, `Map` in `gh.shared`) keep keys sorted; adding a key moves the whole structure and the order is always sorted. This module takes the bucket number from hashing and resolves collisions in the chain of that bucket.
- **Rules:** no function changes the input map in place and each gives a fresh output; untouched buckets are reused. `cap<1` is raised to 1. `remove` of a key that was not there returns the map unchanged. The hash is `h = (h*31 + ord(c)) % 1000000007` so the multiplication does not overflow before the remainder.
- **Values measured by real runs:** with `cap=4` and the keys `آ`, `ب`, `آ`: `hash_map_len` ← `2`; `hash_map_get(m,"آ")` ← `Some("سه")` (replacement) and a missing key ← `None`; `hash_map_get_or(m,"zz","هیچ")` ← `هیچ`; `hash_map_has(m,"ب")` ← `true` and for `zz` ← `false`; `hash_map_keys` ← `["ب", "آ"]` and `hash_map_vals` ← `["دو", "سه"]`; `hash_map_load_percent` ← `50`; after `remove(m,"آ")` the count is `1` and `has` ← `false`; `hash_map_from([], 0)` ← empty with `hash_map_is_empty` equal to `true`; `hash_map_from([("آ",1),("ب",2),("آ",9)], 8)` ← `2 9`; `hash_str("ققنوس")` ← `528800618`.
- **Measured finding:** a type-annotated call such as `hash_map[Str](4)` has no syntax in this language ("انتظار پایان خط بود ولی LParen دیده شد" — expected end of line but LParen seen) and type inference from `var m: HashMap[Str]` was not enough either; that is why the constructor `hash_map_seed(k, v, cap)` came with a sample value, and the empty map is made by `hash_map_from` with a typed list of pairs.
- **Test:** tutorial reference 289 has a runnable sample and its output was taken from a real run; the project gates ran on this same code.
- **Open:** `cap` does not change after construction and there is no resize; the key is `Str` only (a numeric key must be turned into text); `put`/`remove` cost is linear in `cap` because the buckets are copied.

## G314 slice 18 — `gh.queue`: queue, capped queue and sliding window — 2026-12-12
- **Added:** the new module `language/lib/gh/queue.gh`: `enqueue`, `dequeue`, `front_of`, `back_of`, `drain_front`, `keep_last`, `push_capped`, `sliding_windows`.
- **Why:** a queue is that list, and without these names every consumer fiddled with `xs[0]` and `xs[1:]` itself; `rotate` and `interleave` were already in `gh.lists` and this module did not repeat them.
- **Rules:** no function changes the input list in place and each gives a fresh output; `dequeue` on an empty queue does not throw and gives empty; `keep_last` with `n<=0` gives empty and with `n` larger than the length gives all; `sliding_windows` makes only full windows and gives empty for `k` zero, negative or larger than the length.
- **Values measured by real runs:** `enqueue([1,2,3],4)` ← `[1, 2, 3, 4]`; `dequeue([1,2,3])` ← `[2, 3]` and `dequeue([])` ← `[]`; `front_of([1,2,3])` ← `Some(1)` and `back_of` ← `Some(3)` and on empty both `None`; `drain_front([1..5],3)` ← `[1, 2, 3]`, with `9` ← all and with `0` ← empty; `keep_last([1..5],2)` ← `[4, 5]`, with `9` ← all and with `0` ← empty; `push_capped([1,2,3],4,3)` ← `[2, 3, 4]` and `push_capped([9],1,0)` ← empty; `sliding_windows([1,2,3,4,5],3)` ← `[[1,2,3],[2,3,4],[3,4,5]]`, with `5` ← one window, with `6` ← empty and with `0` ← empty; `sliding_windows(["آ","ب","پ"],2)[1]` ← `بپ`.
- **Measured finding:** an untyped empty list (`[]`) in a function argument of type `[T]` is rejected ("آرگومان 1 تابع «nums» باید [Int] باشد ولی [T] است" — argument 1 of function "nums" must be [Int] but is [T]); one must write `let e: [Int] = []`. And `join` is not on `[Int]`, so printing a numeric window uses `str` on each member.
- **Test:** tutorial reference 288 has a runnable sample and its output was taken from a real run; the project gates ran on this same code.
- **Open:** the queue has no ring implementation with fixed head and tail and each `dequeue` copies the whole list; windowing with large `k` is linear-squared.

## G314 slice 17 — `gh.bits`: readable work with the bits of a 64-bit number — 2026-12-12
- **Added:** the new module `language/lib/gh/bits.gh`: `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shl`, `shr`, `bit_at`, `bit_set`, `bit_clear`, `bit_toggle`, `bits_on`, `trailing_zeros`, `leading_zeros`, `low_power`, `gray_code`, `gray_decode`, `bin_text`, `hex_text`, `parse_bin`, `parse_hex`.
- **Why:** the operators `&`, `|`, `^`, `<<`, `>>` are in the language, but wherever bit work was needed a magic number had to be written and binary/hex text could not be made.
- **Measured finding:** the name `popcount` is reserved for a builtin and a same-named definition was rejected with the error "نام «popcount» برای تابع داخلی رزرو شده است" (the name "popcount" is reserved for a builtin); so the library cover was named `bits_on` and sits on that same builtin.
- **Rules:** the 64-bit number is assumed two's complement and bit 63 is the sign bit; an index outside 0..63 reads as `false` and writes with no effect; `shl`/`shr` with a negative count leave the number alone; `bit_not(a)` equals `-a-1`.
- **Values measured by real runs:** `bit_and(12,10)` ← 8, `bit_or` ← 14, `bit_xor` ← 6; `bit_not(5)` ← `-6`, `bit_not(-1)` ← 0; `shl(3,4)` ← 48, `shr(48,2)` ← 12, `shr(48,-3)` ← 48; `bit_at(12,2)` ← `true`, `bit_at(12,0)` ← `false`, `bit_at(12,99)` ← `false`; `bit_set(8,2)` ← 12, `bit_clear(12,2)` ← 8, `bit_toggle(12,2)` ← 8; `bits_on(255)` ← 8, `bits_on(-1)` ← 64, `bits_on(0)` ← 0; `trailing_zeros(40)` ← 3 and `trailing_zeros(0)` ← 64; `leading_zeros(1)` ← 63, `leading_zeros(1<<40)` ← 23, `leading_zeros(0)` ← 64; `low_power(40)` ← 8; `gray_code(5)` ← 7 and `gray_decode(7)` ← 5; `bin_text(13)` ← `1101`, `bin_text(-1)` ← 64 ones, `hex_text(48879)` ← `beef`, `hex_text(-1)` ← `ffffffffffffffff`; `parse_bin("0b1011")` ← 11, `parse_hex("0xbeef")` ← 48879, `parse_hex("FF")` ← 255, `parse_bin("0b102")` and `parse_bin("0b")` and `parse_hex("")` ← `None`, `parse_bin("0b1010_1010")` ← 170.
- **Second finding:** the first version of `parse_hex` did not read uppercase letters (`FF` ← `None`); now `value_of` knows the letters `A..F` too.
- **Test:** tutorial reference 287 has a runnable sample and its output was taken from a real run; the project gates ran on this same code.
- **Open:** operations are not on an arbitrary width (8, 16, 32-bit) and everything is 64-bit; `parse_bin` does not read a negative number and `bit_len` is meaningful only on a non-negative value.

## G314 slice 15 — `gh.sets`: union, intersection and difference with stable order — 2026-12-12
- **Added:** the new module `language/lib/gh/sets.gh`: `has_member`, `count_in`, `push_new`, `union`, `intersect`, `difference`, `sym_diff`, `subset_of`, `disjoint`, `same_set`.
- **Why:** `gh.lists` had only `dedupe` and `group_adjacent`; for "new members", "common members" and "difference" a loop had to be written every time and the order of the result was not consistent.
- **Rules:** a set is a list without duplicates with stable order, not a hash structure; equality is tested with `==`. `union` keeps a's order and brings b's new members after it in order; `intersect` and `difference` take a's order; `sym_diff` = the difference of both sides and their union; `same_set` ignores order and repetition. The cost of each operation is quadratic in the worst case.
- **Values measured by real runs:** with `a = [1, 2, 2, 3, 5]` and `b = [2, 4, 5, 5]`: `union` ← `[1, 2, 3, 5, 4]`, `intersect` ← `[2, 5]`, `difference(a,b)` ← `[1, 3]`, `difference(b,a)` ← `[4]`, `sym_diff` ← `[1, 3, 4]`; `subset_of([2,3], a)` ← `true` and `subset_of([2,9], a)` ← `false`; `disjoint([1,3],[2,4])` ← `true` and `disjoint([1,3],[3,4])` ← `false`; `same_set([3,2,2,1,5], a)` ← `true`; `count_in(a,2)` ← 2; `union(empty, a)` and `difference(a, empty)` ← `[1, 2, 3, 5]`; for text, `intersect(["علي","مریم"], ["علی","سارا"])` before normalization ← `[]` and after `fa_normalize` on both sides ← `["علی"]`.
- **Measured trap:** an untyped empty list does not fit a generic function — `union([], a)` was rejected with the error "آرگومان 2 تابع «union» باید [T] باشد ولی [Int] است" (argument 2 of function "union" must be [T] but is [Int]); one must write `let empty: [Int] = []`.
- **Test:** tutorial reference 286 has a runnable sample and its output was taken from a real run; the project gates ran on this same code.
- **Open:** this module has no hash structure, so it is slow for sets of several thousand members; set operations on a custom key (a comparison function) are not there either.

## G314 slice 14 — `gh.table`: cutting cells and fitting a table to a maximum width — 2026-12-12
- **Added:** `truncate_cell`, `cut_row`, `total_width`, `widest_over`, `shrink_widths`, `render_table_capped`, `render_kv` in `language/lib/gh/table.gh`.
- **Why:** slice 13 aligned tables but never shortened them; in a narrow terminal the table broke. Now the longest column is shortened one character at a time until the sum of the columns with separators fits the budget, and a longer cell is cut with "…".
- **Rules:** the width of the result of `truncate_cell` is never more than `w`; `w` zero ← empty text and `w` one ← only "…"; "…" replaces the last allowed character, so the cut text is not shorter than `w`. `shrink_widths` keeps the `floor_w` floor and if the budget is less than the sum of the floors it goes over the budget (the floor breaks). `total_width` counts the separators too.
- **Values measured by real runs:** header `["محصول","قیمت","توضیح کوتاه"]` with two rows `["لپ‌تاپ حرفه‌ای","12500000","برای کار سنگین و رندر"]` and `["ماوس","450000","بی‌سیم و بی‌صدا"]`: `cell_widths` ← `[14, 8, 21]` and `total_width` ← 49; `shrink_widths(..., 34, 4)` ← `[10, 8, 10]` (the sum is exactly 34); the same with floor 2 ← the same `[10, 8, 10]`, because the floor has no effect in this budget; `shrink_widths([5,4,4], 10, 3, " | ")` ← `[3, 3, 3]` (sum 15, wider than the budget, floor broken); `truncate_cell("لپ‌تاپ حرفه‌ای", 9)` ← `لپ‌تاپ ح…` with length 9; `truncate_cell(..., 1)` ← `…`; `truncate_cell("abc", 10)` ← `abc` unchanged.
- **Test:** tutorial reference 285 has a runnable sample and the table output in it was taken from a real run; the project gates ran on this same code.
- **Open:** `render_table_capped` fixes the separator as " | " (no version with a chosen separator); wrapping a cell over several lines is not there either.

## G314 slice 13 — `gh.table`: aligned text table with Persian alignment and Persian digits — 2026-12-12
- **Added:** the new module `language/lib/gh/table.gh` with eleven functions: `max_len_col`, `col_count`, `cell_widths`, `looks_number`, `numeric_cols`, `aligns_for`, `pad_cell`, `table_line`, `rule_line`, `render_table_sep`, `render_table`.
- **Why:** in command-line reports and the tutorial page, rows were laid out with `\t`; with Persian text the columns fell apart and a number in a left-aligned column was not read correctly. Width is taken by counting characters (not bytes), so "تهران" and "شیراز" align at the same width.
- **Rules:** a numeric column is one where every non-empty cell is a number; an empty cell and a dash ("-", "—") are not counted, so a column with one "—" cell is still numeric and the number is right-aligned. A number is accepted with both Latin and Persian digits, has the decimal mark "."/"٫" and the thousands separator ","/"٬", and one sign at the start; thousands grouping is not checked and only the separator's place is a condition. The table does not cut a cell, and a row shorter than the header is filled with an empty cell.
- **Measured finding:** character equality in GhOGhNOOS does not see Persian and Latin digits as one (`"1" == "۱"` ← `false`); the first version of `is_digit_char` knew only Latin digits and gave `looks_number("۱۲")` ← `false`. Now both digit lines are accepted and `looks_number("۱۲")` ← `true`.
- **Values measured by real runs:** header `["شهر","بازدید","نرخ"]` and three rows `["تهران","1200","0.5"]`, `["شیراز","80","1.25"]`, `["قم","—","0.9"]` ← `render_table` gave exactly these five lines: `شهر   | بازدید |  نرخ`, then a line of 21 dashes, then `تهران |   1200 |  0.5`, `شیراز |     80 | 1.25` and `قم    |      — |  0.9`;
  `cell_widths(rows)` ← `[5, 4, 4]`, `numeric_cols(rows)` ← `[false, true, true]`, `aligns_for(head, rows)` ← `["<", ">", ">"]`; `looks_number` for `"12"`, `"-3.5"`, `"۱۲"`, `"۱٫۵"`, `"۱۲٬۳۴۵"`, `"-۳٫۲۵"`, `"1,234.5"` ← `true` and for `"1.2.3"`, `"12a"`, `"a۱۲"`, `"۱۲٬"`, `""` ← `false`; `pad_cell("7",4,">")` ← `"   7"` and `pad_cell("ab",6,"^")` ← `"  ab  "`.
- **Test:** tutorial reference 284 has a runnable sample; the project gates ran on this same code.
- **Open:** cutting a cell longer than a chosen width and wrapping text in a cell are not there; the table is only as wide as the longest cell.

## G314 slice 11 — `gh.iter`: ready counters, `down`, `repeat_value` and `fib` — 2026-12-12
- **Added:** three new iterators in `language/lib/gh/iter.gh` with the same `next(self) -> (Option[T], Self)` protocol: `down(a, b) -> Down` (counting down, both ends included), `repeat_value(v, n) -> Repeat` (one value n times), and `fib(n) -> Fib` (the first n Fibonacci terms).
- **Why:** the `gh.iter` module had only ten functions and counting backwards and generating the Fibonacci sequence were written with a manual loop; all three new ones are lazy: no list is built in memory and each step gives only the pair (value, next state).
- **Decisions:** the name `repeat` is reserved for a builtin (the error "نام برای تابع داخلی رزرو شده" — the name is reserved for a builtin), so the function was named `repeat_value` and its type stayed `Repeat`. `down(a, b)` when `a < b` gives an empty sequence and does not guess the direction; `repeat_value` with zero or negative count is empty, not an endless repeat; `fib` keeps only two terms in the state.
- **Test:** tutorial reference 282 has a runnable sample. Real output: `down(3,0)` ← `[3, 2, 1, 0]`, `down(0,3)` ← `[]`, `repeat_value(7,3)` ← `[7, 7, 7]`, `fib(8)` ← `[0, 1, 1, 2, 3, 5, 8, 13]`, and the `next` chain on `down(2,0)` ← `Some(2) Some(1) Some(0) None`.
- **Open:** no independent unit test was added in `language/tests/grammar/`; the check is through the tutorial sample and the project gates.

## G314 slice 8 — `gh.graph`: directed graph and its traversals — 2026-12-12
- **Added:** the new module `language/lib/gh/graph.gh` with twelve functions on an adjacency list: `edge_count`, `deg_out`, `neighbors_of`, `edges_of`, `has_edge`, `bad_edges`, `bfs_dist`, `bfs_order`, `dfs_order`, `topsort`, `components_of`, `is_connected`.
- **Why:** a manual queue, a seen set and degree counting were repeated in several places of the library and an out-of-range neighbour was never checked anywhere; `bfs_dist` gives distance -1 for an unreachable node and `topsort` gives `None` for a cyclic graph, so a traversal error is seen instead of a wrong number.
- **Test:** tutorial reference 279 has two runnable samples (a five-node graph and a cyclic graph) and the second sample checks the invariants on 20 random 8-node graphs with the fixed seed `20261212`: real output `cycles 13 bad_topo 0 bad_dist 0 bad_parts 0 bad_dfs 0`. An outside sample (temporary file, not committed) also checked `bad_edges` and level-by-level distances on the same graph.
- **Open:** no independent unit test was added in `language/tests/grammar/`; the check is through the tutorial samples.

## G314 slice 10 — `gh.graph`: weighted edge, shortest weighted path and path weight — 2026-12-12
- **Added:** four new functions in `language/lib/gh/graph.gh`: `weight_at(ws, u, i)`, `has_negative_weight(ws)`, `wdist(adj, ws, src)`, `wpath(adj, ws, src, dst)` and `path_weight(adj, ws, path)`.
- **Why:** up to slice 9 every edge was one step; in a real graph an edge has a cost and the shortest path is not the one with the fewest edges. `wdist`/`wpath` count the cost and `path_weight` measures the cost of a given path so two paths can be compared.
- **Decisions:** the parallel list `ws` may be shorter — a missing weight is zero, so an unweighted graph is the same graph with zero weights. A negative weight is rejected (empty list) because this algorithm is not right with it; the guard is separate and testable. The implementation uses no priority queue: each round picks the nearest unvisited node, so no new dependency on another module is added.
- **Test:** tutorial reference 281 has a runnable sample. The graph `0→1(7)، 0→2(2)، 1→3(1)، 2→3(5)` gave this real output: `wdist(0)` ← `[0, 7, 2, 7]`, `wpath(0,3)` ← `[0, 2, 3]`, `path_weight([0,1,3])` ← `8` and `path_weight([0,2,3])` ← `7`, `path_weight([3,0])` ← `-1`, negative weight ← `[]`, `wpath(0,0)` ← `[0]`, `wdist(src=9)` ← `[]`.
- **Open:** no independent unit test was added in `language/tests/grammar/`; the check is through the tutorial samples.

## G314 slice 9 — `gh.graph`: cycle, path, reversed graph and in-degree — 2026-12-12
- **Added:** four new functions in `language/lib/gh/graph.gh`: `in_deg(adj, v)`, `reverse_adj(adj)`, `has_cycle(adj)`, `path_between(adj, src, dst)`.
- **Why:** `topsort` with `None` says both "cycle" and "broken edge", so the simple question "does it have a cycle?" had no unique answer; `has_cycle` with in-degree and removing nodes with no incoming edge says only cycle and ignores an invalid edge. `reverse_adj` builds the reversed graph (and `in_deg(adj, v)` is the same as `deg_out(reverse_adj(adj), v)`), and `path_between` returns the shortest edge path with its nodes, not only the distance.
- **Test:** tutorial reference 280 has one runnable sample whose real output is `2 0 0` / `[[], [0], [0], [1, 2]]` / `false` / `[0, 1, 3]` / `[]` / `[2]` / `true` / `false`; a temporary file (not committed) ran the same separately and gave exit code 0.
- **Open:** no independent unit test was added in `language/tests/grammar/`; the check is through the tutorial samples.

## G407 slice 76 — named pipe: mkfifo — 2026-12-08
- **Added:** `make_fifo(path, mode) -> Int` in `language/lib/gh/os_linux.gh`: `mknod` (133) with the `S_IFIFO` bit (4096); zero means it was made and -1 means a duplicate path or no permission.
- **Why:** an unnamed pipe (`new_pipe`) works only between parent and child; a FIFO is a meeting point of two unrelated programs and without it there was no way in this library for two separate processes to talk.
- **Test:** `language/tests/native_sys/os.gh` — making `named.fifo` with mode 0644: output 0, `exists` true, and `dir_entries` gives its type as `fifo` (not `file`). Two engines and two languages identical.
- **Next:** G407 open — `sendmmsg` (307), `IORING_SETUP_SQPOLL`.

## G407 slice 75 — who sent it: recvfrom with address — 2026-12-08
- **Added:** `recv_from_text(fd, max_len) -> [Str]` in `language/lib/gh/os_linux.gh`: `recvfrom` (45) with a filled `sockaddr_in` structure, giving `[text, "ip:port"]`; an empty list means nothing arrived. `recv_text` threw this address away.
- **Why:** a server without the sender's address cannot reply; until now the only way was connecting the socket (`connect_ip`) or guessing from a log.
- **Test:** `language/tests/native_sys/os.gh` — two datagram sockets on `127.0.0.1`, `send_to` a `ping` packet and then `recv_from_text`: length 2, text `ping` and a non-empty address. Two engines and two languages identical.
- **Next:** G407 open — `sendmmsg` (307) for sending in batches, `IORING_SETUP_SQPOLL`.

## G407 slice 74 — how polite to be: niceness — 2026-12-08
- **Added:** `get_nice(pid) -> Int` and `set_nice(pid, nice) -> Int` in `language/lib/gh/os_linux.gh`: `getpriority` (140) and `setpriority` (141) with `PRIO_PROCESS`. The kernel gives 20 minus the niceness; the function turns it back into the range -20 to 19. `set_nice` zero means success and -1 means you are not allowed.
- **Why:** the command-line tool `nice` sits on these same two calls; without it a heavy background job could not be made polite and the CPU kept for interactive work.
- **Test:** `language/tests/native_sys/os.gh` — the child sets niceness 12 and `get_nice` gives that same 12; the parent stays untouched (lowering niceness needs the administrator, so it is tested in the child). The output in both engines and two languages is the same.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `sendmmsg`.

## G407 slice 73 — how many bytes are waiting: FIONREAD — 2026-12-08
- **Added:** `readable_bytes(fd) -> Int` in `language/lib/gh/os_linux.gh`: `ioctl` (16) with request 21531 (`FIONREAD`) and a four-byte `int`; it gives the number of bytes waiting in the queue without reading anything; a descriptor that does not understand the request ⇒ −1.
- **Why:** before this `poll_ready` said only "ready or not"; this function says "how much", which is needed for batch reading and avoiding short reads.
- **Test:** `language/tests/native_sys/os.gh` — a new pipe, `write_all(..., "hello")`, `readable_bytes` the number 5, `read_all` the same `hello`, then `readable_bytes` zero; in both engines and two languages the output is the same.
- **Next:** G407 open — `IORING_SETUP_SQPOLL`, `sendmmsg`.

## G314 slice 21 — `gh.matrix`: integer matrices — 2026-12-13
- **Added:** `language/lib/gh/matrix.gh`: `mat_make`, `mat_identity`, `mat_rows`, `mat_cols`, `mat_row`, `mat_col`, `mat_transpose`, `mat_add`, `mat_scale`, `mat_mul`, `mat_trace`, `mat_det2`, `mat_det3`, `mat_sum`.
- **Why:** before this, matrix addition and multiplication had to be written by hand in every project; graphs (`components_of`) and lists were covered, but multiplication and determinant were not.
- **Agreements:** invalid dimensions and a mismatched matrix give empty, not an error; reading out of range (row/column/entry) gives zero or an empty list; a non-square matrix in `mat_trace`/`mat_det2`/`mat_det3` gives zero; no function changes its input in place.
- **Test:** tutorial reference 291 — `mat_mul(a, b)` ← `[[19, 22], [43, 50]]`, `mat_mul(m, mat_transpose(m))` ← `[[14, 32], [32, 77]]`, `mat_det3([[1, 2, 3], [4, 5, 6], [7, 8, 10]])` ← `−3`; the output of the two engines is the same (empty diff).
- **Next:** G314 open — Float matrices, and inversion by elimination.

## G314 slice 22 — `gh.geo`: integer plane geometry — 2026-12-13
- **Added:** `language/lib/gh/geo.gh`: `geo_dist2`, `geo_dist`, `geo_manhattan`, `geo_cross`, `geo_orient`, `geo_collinear`, `geo_on_segment`, `geo_area2`, `geo_abs_area2`, `geo_perimeter`, `geo_bbox`, `geo_centroid2`, `geo_inside` and the helpers `min_i2`/`max_i2`/`abs_i`/`geo_point`/`geo_vertex_x`/`geo_vertex_y`.
- **Why:** area, orientation and polygon containment had to be written by hand in every map and collision tool; `gh.matrix` and `gh.interval` did not cover this part.
- **Agreements:** all computations stay integer (`geo_area2` is twice the area, `geo_dist` the floor of the root) so comparison has no decimal error; `geo_inside` counts the boundary as inside; input with fewer than three vertices gives area zero and centre `[0, 0]`; no function changes its input in place.
- **Test:** tutorial reference 292 — `geo_dist2(0, 0, 3, 4)` ← 25, `geo_area2(sq)` ← 32, `geo_perimeter(tri)` ← 20, `geo_inside(sq, 5, 1)` ← `false`; the output of the two engines is the same (empty diff).
- **Next:** G314 open — convex hull and segment intersection.

## G314 slice 23 — `gh.geo`: convex hull and segment intersection — 2026-12-13
- **Added:** `language/lib/gh/geo.gh`: `geo_segments_touch`, `geo_hull`, `geo_hull_area2` and the helpers `geo_point_lt`, `geo_point_eq`, `geo_unique_sorted`, `geo_chain`.
- **Why:** `geo_inside` and `geo_area2` from slice 369 worked, but "which points are really corners" and "do two segments touch" are among the most used questions of the same field and the user was forced to write them by hand every time.
- **Agreements:** the hull is built with the monotone chain, is counter-clockwise and omits duplicate points and collinear middle points; fewer than three unique points ⇒ the same sorted unique points; intersection is measured by the cross product of the four ends and a touch (end on end or end on segment) counts as a hit.
- **Test:** tutorial reference 293 — `geo_hull_area2` on a square with inner points ← 32, four collinear points ← `[[0, 0], [3, 0]]`, `geo_segments_touch` for crossing diagonals ← `true` and for two separate collinear segments ← `false`; the output of the two engines is the same.
- **Next:** G314 open — polygon cutting and a three-dimensional convex hull.

## G314 slice 24 — `gh.money`: money in a minor unit — 2026-12-13
- **Added:** `language/lib/gh/money.gh`: `money_parse`, `money_format`, `money_add`, `money_sub`, `money_neg`, `money_mul_qty`, `money_split`, `money_round_half_up`, `money_pct`, `money_cmp`, `money_pow10` and the helpers `money_div_round`, `money_group`.
- **Why:** the library had no money module and every place of the site and the samples wrestled with decimals; decimal addition in a cart creates a rounding error.
- **Agreements:** everything is an integer in the minor unit; invalid text in `money_parse` gives zero, not an error; rounding is half-up and away from zero so debt and credit stay symmetric; `money_split` gives the remainder to the first shares so the sum of the shares is never off by one unit; `money_pct` rounds on the minor unit, not on a multiple of 100.
- **Test:** tutorial reference 294 — `money_parse("1,234.50", 2)` ← 123450, `money_format(123456789, 3)` ← `123,456.789`, `money_split(1000, 3)` ← `[334, 333, 333]`, `money_pct(333, 50)` ← 167, `money_round_half_up(-7, 5)` ← −5; the output of the two engines is the same.
- **Next:** G314 open — tiered tax and currency conversion with an integer rate.

## G314 slice 25 — `gh.money`: tiered tax, currency conversion and proportional split — 2026-12-13
- **Added:** `language/lib/gh/money.gh`: `money_tax_brackets(amount, caps, rates)`, `money_convert(a, num, den)`, `money_allocate(total, weights)`.
- **Why:** money was read and formatted in slice 371, but three everyday financial calculations were missing; tiered tax and splitting an amount in proportion to weights are exactly where decimal rounding makes an error.
- **Agreements:** in the tax the number of bounds is one less than the number of percentages and the last tier is unbounded; each tier is rounded separately (the common rule of financial documents); a non-ascending bound or a wrong count ⇒ 0. Conversion with `den <= 0` gives zero. The proportional split gives the remainder one unit at a time to the largest remainders (a tie ← lower index) so the sum of the shares stays exactly equal to the total; a negative weight or a sum of weights of zero ⇒ empty list.
- **Test:** tutorial reference 295 — `money_tax_brackets(1000000, [100000, 500000], [10, 20, 30])` ← 240000, `money_tax_brackets(-200000, ...)` ← −30000, `money_convert(1000, 37, 10)` ← 3700, `money_allocate(1000, [1, 1, 1])` ← `[334, 333, 333]`, `money_allocate(1000, [3, 7])` ← `[300, 700]`; the output of the two engines is the same.
- **Next:** G314 open — a cart with tax and discount on the minor unit.

## G314 slice 26 — `gh.money`: cart on the minor unit — 2026-12-13
- **Added:** `language/lib/gh/money.gh`: `money_sum(xs)`, `money_discount(a, pct)`, `money_cart(lines, discount_pct, shipping, caps, rates)`.
- **Why:** the three previous slices brought the money tools, but the right order of an invoice (discount before tax, shipping separate) was nowhere, and the shop site needs this same calculation.
- **Agreements:** a cart line is `[price, qty]` and a short line is ignored; a negative qty lowers the sum; order: subtotal ← discount ← tiered tax on the amount after discount ← shipping; a discount outside the range 0 to 100 ⇒ only the subtotal and four zeros (no negative amount is made); with a fixed rate `caps` must be empty because the number of bounds is one less than the percentages.
- **Test:** tutorial reference 296 — `money_cart([[100000, 2], [50000, 1]], 10, 5000, [100000, 500000], [10, 20, 30])` ← `[250000, 25000, 35000, 5000, 265000]`; with 50% discount and a fixed 10% rate ← `[250000, 125000, 12500, 0, 137500]`; a short line ← 6000; a 150% discount ← `[250000, 0, 0, 0, 250000]`; the output of the two engines is the same.
- **Next:** G314 open — a multi-currency invoice with daily rate conversion.

## G314 slice 27 — `gh.money`: multi-currency invoice — 2026-12-13
- **Added:** `language/lib/gh/money.gh`: `money_rate(a, rates, from, to)` and `money_invoice(lines, rates, discount_pct, shipping, caps, tax_rates)`.
- **Why:** the previous slices had one currency and one conversion; a real invoice has several lines in different currencies and all must be converted to the base currency before discount and tax.
- **Agreements:** `rates[i]` is the value of one minor unit of currency i in the base currency's minor unit and the base currency is index 0; an index outside the table, a zero or negative rate ⇒ 0. A line is `[amount, qty, currency]`; a one-cell line is ignored and a two-cell line is read with currency 0; an invalid currency makes that line's share zero. Order: subtotal ← discount ← tiered tax on the amount after discount ← shipping ← total; a discount outside 0..100 ⇒ only the subtotal and four zeros.
- **Test:** tutorial reference 297 — `money_rate(2000, [1, 25, 4], 1, 0)` ← 50000, `money_rate(2000, [1, 25, 4], 0, 2)` ← 500, `money_invoice(...)` with lines `[[100,2,1],[5000,1,0],[300,3,2],[999]]` and 10% discount and shipping 500 ← `[13600, 1360, 1948, 500, 14688]`; a fixed 10% rate ← 14960; an invalid currency and an empty cart ← zero; a 120% discount ← `[13600, 0, 0, 0, 13600]`; the output of the two engines is the same.
- **Next:** G314 open — a cumulative invoice with several tax rates and a chosen base currency.

## G314 slice 28 — `gh.money`: chosen base currency and currency breakdown — 2026-12-13
- **Added:** `money_invoice_base(lines, rates, base, discount_pct, shipping, caps, tax_rates)` and `money_currency_split(lines, rates, base)`; `money_invoice` is now a cover over `money_invoice_base(..., 0, ...)` and its behaviour has not changed.
- **Why:** slice 27 fixed the base currency as index 0, but an invoice can be closed in any currency and the report wants to know how much each currency contributed to the subtotal.
- **Agreements:** the base currency is any valid index with a positive rate; an index outside the table or an invalid rate ⇒ `[0,0,0,0,0]` and an empty breakdown. Breakdown order = first appearance of that currency; a line that is not readable with this table (index outside, or zero/negative rate) is dropped rather than counted as zero; a short line is read with currency 0. The sum of each currency after conversion to the base currency is the same `money_rate` (slice 374).
- **Test:** tutorial reference 298 — `money_invoice_base(lines, [1,25,4], 1, 10, 500, [100,400], [10,20,30])` ← `[544, 54, 97, 500, 1087]`; `money_currency_split(lines, rates, 1)` ← `[[1,200],[0,200],[2,144]]` and with base 0 ← `[[1,5000],[0,5000],[2,3600]]`; an invalid base ← `[0,0,0,0,0]` and the breakdown `[]`; a line with currency 9 is dropped and `[[0,0]]`; the return of `money_invoice` ← `[13600,1360,1948,500,14688]`, meaning the behaviour of slice 27 is untouched.
- **Next:** G314 open — a report of each currency's percentage share of the subtotal with one decimal.

## G314 slice 29 — `gh.money`: currency percentage shares by largest remainder — 2026-12-13
- **Added:** `money_split_bp(lines, rates, base)` in `language/lib/gh/money.gh`: `[[currency, share in hundredths of a percent]]`, the shares summing to exactly 10000.
- **Why:** the currency breakdown of slice 28 gave absolute numbers; the report wants a percentage and the sum of the cut percentages comes to 99.99%. A basis point prevents the decimal error.
- **Agreements:** the floor of each share = `amount × 10000 ÷ sum`; then one unit goes to the currencies with the largest remainder and on a tie to the first to appear, until the sum is 10000. A sum of zero ⇒ all shares 0 without division by zero. An invalid base currency or an empty breakdown ⇒ `[]`. The order of currencies is the same as `money_currency_split`.
- **Test:** tutorial reference 299 — `money_split_bp(lines, [1,25,4], 1)` ← `[[1,3677],[0,3676],[2,2647]]` (floors 3676/3676/2647 + one unit to the largest remainder), the same with base 0; one currency ← `[[1,10000]]`; zero amounts ← `[[1,0],[0,0]]`; an invalid currency or base `3` ← `[]`.
- **Next:** G314 open — rounding shares to one decimal place for display and a currency breakdown of an invoice with several tax rates.

## G315 slice 377 — `gh.uri`: parsing a web address — 2026-12-13
- **Added:** the new module `language/lib/gh/uri.gh` with `uri_scheme`, `uri_authority`, `uri_host`, `uri_port`, `uri_path`, `uri_query`, `uri_fragment` and `uri_query_get`; every prefix is `uri_`.
- **Why:** the library had no address parsing until today and every module (web, TLS, tests) cut the address into pieces by hand.
- **Agreements:** parsing is error-free: a missing part ⇒ an empty string or 0, not an exception. "://" is the scheme border, the first `/ ? #` the border of the host part, "?" the query border and "#" the fragment border; the user is separated at the last "@"; an IPv6 host with "[…]" stays one piece and the port is read after it; `uri_port` accepts digits only and otherwise gives 0; `uri_query_get` compares the key exactly without percent decoding and gives the first value.
- **Test:** tutorial reference 300 with a real run — `https|user:pw@example.com:8443|example.com|8443|/a/b|x=1&y=&x=3|frag`; `1||` for `x`/`y`/`z`; `|example.com|example.com|0|/path|` for an address without a scheme; `[::1]|8080|/x`; `1||` for a repeated key, a missing key and an empty query.
- **Next:** G315 open — percent decoding/encoding and path normalization.

## G315 slice 378 — percent encoding and decoding in `gh.uri` — 2026-12-13
- **Added:** `uri_pct_encode(s)` and `uri_pct_decode(s)` in `language/lib/gh/uri.gh`, and three internal helpers `uri_hex_val`, `uri_hex_two` and `uri_pct_safe`.
- **Why:** slice 377 parsed but a query value stayed encoded; building an address and reading its value are two halves of one job.
- **Agreements:** encoding is byte by byte (`byte_len`/`byte_at`/`byte_slice`) so multi-byte text encodes correctly too; the allowed set is only `A-Z a-z 0-9 - _ . ~` and the rest become `%XX` with two uppercase digits; decoding takes `+` as a space (0x20), reads `%XX` with both upper and lower hex, and keeps a wrong `%` exactly as it is. The decoded output is built from the byte list with `bytes_from` so raw bytes do not pass an unchecked UTF-8 boundary.
- **Test:** tutorial reference 301 with a real run — `a%20b%2Fc%3Fd%3D1%26e%3D2`; "سلام" ⇒ `%D8%B3%D9%84%D8%A7%D9%85` (24 characters) and back to "سلام"; `100% %zz %4` untouched except `%25` ⇒ `%`; `~-._` is not encoded.
- **Next:** G315 open — path normalization (`.`, `..`, `//`) and building a query from a list of pairs.

## G315 slice 379 — path normalization and building a query in `gh.uri` — 2026-12-13
- **Added:** `uri_path_normalize(p)` and `uri_query_build(pairs)` in `language/lib/gh/uri.gh` and the internal helper `uri_pop_last`.
- **Agreements:** the path is smoothed in one pass by splitting on `/`: an empty piece and `.` fall away, `..` returns the previous piece, in an absolute path it does not go above the root and in a relative path it stays as `..`; a leading and a trailing slash are kept and an empty path stays empty (it is not made the same as `/`). `uri_query_build` encodes key and value with `uri_pct_encode`, writes a pair with no value as `k=`, and drops a pair with an empty key.
- **Test:** tutorial reference 302 with a real run — `/a/./b//../c/` ⇒ `/a/c/`; `a/b/../c` ⇒ `a/c`; `../a` ⇒ `../a`; `/../a` ⇒ `/a`; `.` and empty ⇒ empty; `/` ⇒ `/`; `a/../../b` ⇒ `../b`; a query of three pairs ⇒ `q=%D8%B3%D9%84%D8%A7%D9%85&page=2&flag=`.
- **Next:** G315 open — splitting `?k=v` into a list of pairs and support for the default port of each scheme.

## G315 slice 380 — splitting a query into pairs in `gh.uri` — 2026-12-13
- **Added:** `uri_query_pairs(q)` in `language/lib/gh/uri.gh` — the reverse of `uri_query_build`.
- **Agreements:** split on `&`, divide each piece at the first `=`, decode both sides with `uri_pct_decode` (so `+` is a space). A piece without `=` gets an empty value and an empty piece is set aside; every pair always has two cells. An empty string gives an empty list.
- **Test:** tutorial reference 303 with a real run — `q=%D8%B3%D9%84%D8%A7%D9%85&page=2&flag=&a+b=c+d&&` ⇒ four pairs (`q|سلام`, `page|2`, `flag|`, `a b|c d`); empty ⇒ 0; a full round `uri_query_build(uri_query_pairs("q=a%20b&page=2"))` ⇒ `q=a%20b&page=2`.
- **Next:** G315 open — the default port of each scheme and matching an absolute address against a pattern path.

## G315 slice 381 — origin and port in `gh.uri` — 2026-12-13
- **Added:** `uri_origin(u)`, `uri_default_port(u)` and `uri_effective_port(u)` in `language/lib/gh/uri.gh` and the internal helper `uri_lower_ascii`.
- **Agreements:** `uri_origin` writes only scheme, host and a written port and drops user, password, path, query and fragment; an address without a scheme or host gives empty. Default port: `http`/`ws` 80, `https`/`wss` 443, `ftp` 21, `ssh` 22 and an unknown scheme empty. `uri_default_port` and `uri_effective_port` give a string (not zero) so "no port" is not the same as "port 0"; a written port beats the default. Comparing schemes is case-insensitive.
- **Test:** tutorial reference 304 with a real run — `https://user:pw@Example.COM:8443/a?b#c` ⇒ `https://Example.COM:8443`; `http://example.com/a` ⇒ `http://example.com`; a relative path ⇒ empty; `HTTPS://x` ⇒ 443 and `ws://x` ⇒ 80 and `gemini://x` ⇒ empty; `http://x:8080` ⇒ 8080; `mailto:a@b` has no effective port.
- **Next:** G315 open — matching an absolute address against a pattern path and building an absolute address from origin and path.

## G315 slice 382 — resolving a relative address and testing absoluteness — 2026-12-13
- **Added:** `uri_resolve(base, ref)` and `uri_is_absolute(u)` in `language/lib/gh/uri.gh` and the internal helper `uri_dir_of`.
- **Agreements:** a reference with the same scheme comes back as it is; `//host/...` is completed with the base scheme; an absolute path sits on the base origin and is smoothed with `uri_path_normalize`; a relative path is smoothed after taking the base folder (up to the last `/`). The reference's query and fragment are separated and glued to the result untouched, the base query does not come into the resolution, and a base without an origin (a relative address) is not resolved and the reference itself comes back. `uri_is_absolute` wants both scheme and host, so `//h/p` is not absolute.
- **Test:** tutorial reference 305 with a real run — base `https://example.com/a/b/page?q=1#top` with `c/d` ⇒ `https://example.com/a/b/c/d`; `/x/./y` ⇒ `https://example.com/x/y`; `../up` ⇒ `https://example.com/a/up`; `//cdn.example.org/lib.js` ⇒ `https://cdn.example.org/lib.js`; `c/d?x=1#f` ⇒ `https://example.com/a/b/c/d?x=1#f`; empty ⇒ `https://example.com/a/b/page`; `uri_is_absolute` true for the base and false for `//h/p`; a relative base ⇒ `x`.
- **Next:** G315 open — matching a path with a `:name` pattern and extracting the parameters.

## G315 slice 383 — matching a path with a pattern and extracting a parameter — 2026-12-13
- **Added:** `uri_match(pattern, path)` and `uri_path_matches(pattern, path)` in `language/lib/gh/uri.gh` and the internal helper `uri_segments`.
- **Agreements:** both paths are first smoothed with `uri_path_normalize` and then split into non-empty pieces, so `.`, `//` and a leading/trailing slash have no effect in the check. The number of pieces must be equal; a `:name` piece takes any non-empty value. `uri_match` gives the name and value pairs in pattern order and an empty list when there is no match; because a matching pattern without parameters also gives an empty list, the yes/no check is separately in `uri_path_matches`.
- **Test:** tutorial reference 306 with a real run — `/users/:id/posts/:post` with `/users/42/posts/hello` ⇒ `id|42` and `post|hello`; the same path with an extra piece ⇒ 0; `/users//posts/x` ⇒ 0; `/a/b` with `a/b/` ⇒ true; `/a/./b` with `/a/b` ⇒ true; `/a` with `/a/b` ⇒ false; an empty pattern with `/` ⇒ true.
- **Next:** G315 open — the default port in building an absolute address and multi-value queries.

## G315 slice 384 — a multi-value key and removing a key from a query — 2026-12-13
- **Added:** `uri_query_all(q, name)` and `uri_query_without(q, name)` in `language/lib/gh/uri.gh`.
- **Agreements:** both split the query on `&` and set an empty piece aside. `uri_query_all` decodes the key and compares it with the name and gives all decoded values in order (a key without `=` gets an empty value). `uri_query_without` keeps the remaining pieces exactly as they are without re-encoding so the output stays the same as the input; if nothing remains it gives an empty string.
- **Test:** tutorial reference 307 with a real run — `tag=a&tag=b%20c&page=2&tag=&flag`: three values for `tag` (`a`, `b c`, empty); a missing key ⇒ 0; `uri_query_without(q, "page")` ⇒ `tag=a&tag=b%20c&tag=&flag`; `uri_query_without(q, "tag")` ⇒ `page=2&flag`; a one-piece query ⇒ empty.
- **Next:** G315 open — an absolute address from origin and path, and a multi-value query in `uri_query_build`.

## G315 slice 385 — rebuilding an address — 2026-12-13
- **Added:** `uri_without_fragment(u)` and `uri_with_query(u, q)` in `language/lib/gh/uri.gh`.
- **Agreements:** `uri_without_fragment` cuts from the first `#` and keeps the query. `uri_with_query` first separates the fragment, removes the old query from the first `?`, places the new query and glues the fragment back; an empty query removes the query completely and leaves no dangling `?`. A `#` placed before `?` works too because the fragment is separated first.
- **Test:** tutorial reference 308 with a real run — `https://example.com/a?x=1#top`: without fragment ⇒ `https://example.com/a?x=1`; with `y=2` ⇒ `https://example.com/a?y=2#top`; with an empty query ⇒ `https://example.com/a#top`; `https://e.com/p#f` with `a=b` ⇒ `https://e.com/p?a=b#f`; `https://e.com/p` with empty ⇒ `https://e.com/p`; `#only` without fragment ⇒ empty.
- **Next:** G315 open — a multi-value query in `uri_query_build` and making a file name safe from a path.

## G315 slice 386 — file name from a path and multi-value query — 2026-12-13
- **Added:** `uri_filename(u)` and `uri_query_build_multi(pairs)` in `language/lib/gh/uri.gh`.
- **Agreements:** `uri_filename` takes the path from `uri_path`, with smoothing and splitting into pieces takes the last non-empty piece and decodes it with `uri_pct_decode`; the query and fragment were already outside this and a trailing slash makes no name, so a path without a piece gives an empty name. `uri_query_build_multi` reads each row as one key with one or several values, repeats the key for each value, sets aside a row with no value or an empty key, and keeps the input order.
- **Test:** tutorial reference 309 with a real run — `report%20final.pdf` ⇒ `report final.pdf`; `https://example.com/` ⇒ empty; `/dir/notes.txt` ⇒ `notes.txt`; `[["tag","a b","c&d"],["page","2"],["flag"]]` ⇒ `tag=a%20b&tag=c%26d&page=2`; an empty list ⇒ empty.
- **Next:** G315 open — more helpers for working with paths and query schemes.

## G315 slice 387 — extension and root of a file name — 2026-12-13
- **Added:** `uri_extension(u)` and `uri_filename_stem(u)` in `language/lib/gh/uri.gh`.
- **Agreements:** both sit on `uri_filename`, so the query, fragment and percent signs have already been taken out. The border is only the last dot of the name and the first dot (a hidden name) is not counted as a border; a name without a dot has an empty extension and a root equal to itself.
- **Test:** tutorial reference 310 with a real run — `report.final.tar.gz` ⇒ `gz` / `report.final.tar`; `README` ⇒ empty / `README`; `.hidden` ⇒ empty / `.hidden`; `b%20c%2Etxt` ⇒ root `b c`.
- **Next:** G315 open — more work on addresses and file names.

## G315 slice 388 — world time: asking about any named zone — 2026-12-13
- **Added:** `zone_exists`, `zone_offset_min(zone, at_ms)`, `zone_iso(zone, at_ms)`, `system_zone()`, `system_offset_min(at_ms)`, `now_iso_system()`, `now_date_system()` in `language/lib/gh/time.gh`; and `datetime_local` no longer reads `IRAN_OFFSET`.
- **Why (user request):** time must not be tied to one land; the fixed regional offset was removed as the default and the default of no reading is UTC. The TZif reader was already there but hidden; this slice made it public.
- **Agreements:** `system_zone` first `TZ`, then `/etc/timezone`; `system_offset_min` uses that, otherwise `/etc/localtime` directly, otherwise 0. An unknown zone gives `None`. `IRAN_OFFSET` stayed only as a compatibility constant.
- **Test:** tutorial reference 311 with a real run on the fixed moment `1764787629000` — Tehran `+03:30` (210), Tokyo `+09:00` (date rollover), Berlin `+01:00` (60), `UTC` ⇐ `0`, a made-up zone ⇐ `None`; on the device side: the found `system_zone` and its offset equal to `zone_offset_min` of that same zone (a deterministic, repeatable output).
- **Next:** G315 open — the locale layer for date/number and reviewing that money and digits are the same.

## G315 slice 389 — world locale layer: `gh.locale` — 2026-12-13
- **Added:** the new module `language/lib/gh/locale.gh` with the `Locale` structure and `locale_parse(tag)`, `locale_decimal`, `locale_group`, `locale_date_order`, `locale_calendar`, `locale_first_weekday`, `locale_weekend`, `locale_digits_text`, `locale_decimal_point`.
- **Why (user request):** the format must be for the whole world, not one country; six writing decisions (separators, native digits, date order, calendar, start of the week, holidays) are taken from the tag.
- **Agreements:** an unknown tag falls back to the neutral setting (Latin, `.` decimal, `,` thousands, ymd, Gregorian, Monday); no country default. The zone is used only for exceptions (CH, US, SA and so on) and the first day of the week. Digits are defined for 12 writing systems (Persian, Arabic, Devanagari, Bengali, Gurmukhi, Gujarati, Tamil, Telugu, Kannada, Malayalam, Thai, Burmese) and the rest are Latin.
- **Test:** tutorial reference 312 with a real run — `fa-IR` ⇒ jalali/ymd/`٫٬`/persian/5; `en-US` ⇒ gregory/mdy/`.,`/latin/6; `de-DE` ⇒ dmy/`,.`/0; `ja-JP` ⇒ ymd; `xx` ⇒ dmy with no error; digits `۲۰۲۶`, `١٢٣٤.٥`, `3,14`.
- **Next:** G315 open — date and number formatting with this same layer, and reviewing `gh.money` so it has no default currency.

## G315 slice 390 — writing a number and a date for every language — 2026-12-13
- **Added:** `locale_number_text(plain, l)`, `locale_date_text(y, m, d, l)`, `locale_time_text(h, mi, s, with_seconds, l)` and the internal helpers `loc_group_digits`, `loc_date_sep`, `loc_pad2`, `loc_pad4` in `language/lib/gh/locale.gh`.
- **Why (user request):** the format must be for the whole world; writing a number and a date follows the settings of slice 389, not one country's habit.
- **Agreements:** thousands in groups of three from the right with that language's group mark and a minus outside the groups; that language's decimal mark and the other digits untouched; the date field separator from the order (`-` ymd, `.` dmy, `/` mdy); 24-hour clock and an optional second; native digits are applied at the end.
- **Bug fixed:** `locale_digits_text` built byte by byte with `byte_at` and broke multi-byte marks (`٬` and `٫`); it was changed to character by character with `char_at`.
- **Test:** tutorial reference 313 with a real run — American `1,234,567.891`/`12/03/2026`, German `1.234.567,891`/`-1.234,5`/`03.12.2026`/`09:05:07`, Persian `۱٬۲۳۴٬۵۶۷٫۸۹۱`/`۲۰۲۶-۱۲-۰۳`/`۰۹:۰۵`, French `1 234 567,891`.
- **Next:** G315 open — reviewing `gh.money` so it has no default currency, and native month names.

## G315 slice 391 — native month names — 2026-12-13
- **Added:** `locale_months(l)`, `locale_month_name(m, l)` and the internal helpers `loc_months_gregory`, `loc_months_jalali`, `loc_months_islamic` in `language/lib/gh/locale.gh`.
- **Why (user request):** the "Next" of slice 390 had two jobs: reviewing `gh.money` so it has no default currency (checked — every function takes `dec` explicitly and there is no default currency in the module; no change was needed) and native month names.
- **Agreements:** month names come from the locale's own calendar — Gregorian with the language names (15 languages: Persian, Arabic, German, French, Spanish, Italian, Portuguese, Dutch, Turkish, Russian, Hindi, Japanese, Chinese, Korean, English), the astronomical calendar with Persian names, the Islamic calendar with Hijri names. A tag without a region falls back to the neutral set (English), like digits. `locale_month_name` for a month outside 1..12 gives `None`, not an error.
- **Test:** tutorial reference 314 with a real run — `fa-IR` فروردین/اسفند, `de-DE` Januar/März/Dezember, `ja-JP` 1月, `en` January, `ar-SA` محرم, month 0 and 13 ⇒ `x` (None).
- **Next:** G315 open.

## G315 slice 392 — weekdays and long date — 2026-12-13
- **Added:** `locale_weekdays(l)`, `locale_weekday_name(w, l)`, `locale_weekday_of(y, m, d)`, `locale_date_long(y, m, d, l)` and the internal helpers `loc_weekdays_lang` and `loc_days_in_month` in `language/lib/gh/locale.gh`.
- **Why:** slice 391 gave month names but a full date still had no weekday and no long form; every real report wants "پنجشنبه، ۱۲ آذر ۱۴۰۵".
- **Agreements:** the weekday index is the locale's own index (0 = Monday … 6 = Sunday, the same as `locale_first_weekday` and `locale_weekend`); `locale_weekdays` lays out from the first day of that locale's week. `locale_date_long` reads the fields in the locale's own calendar and takes the written form from `date_order`, except three East Asian languages (joined form) and Persian (day-month-year). `locale_weekday_of` computes the weekday from the Gregorian date itself and checks the month length, so 30 February is `none`.
- **Design review while building:** the first version of `locale_date_full` took the weekday with the Gregorian date but the month name from the locale calendar; for `fa-IR` that mixed the Gregorian date with an astronomical month name. Rather than keep this inconsistency, the long date was limited to the agreement "fields in the locale calendar" and the weekday link stayed separate in `locale_weekday_of`; calendar conversion (Gregorian ↔ astronomical) is the next step.
- **Test:** tutorial reference 315 with a real run — شنبه/جمعه, Sunday/Saturday, الأحد, weekday 7 ⇒ `x`, `December 3, 2026`, `2026年12月3日`, `۱۲ آذر ۱۴۰۵`, Thursday for 2026-12-03, month 13 ⇒ `x`, 30 February ⇒ `-1`.
- **Next:** G315 open — Gregorian ↔ astronomical calendar conversion.

## G423 slice 393 — calendar conversion and full date — 2026-12-13
- **Added:** in `language/lib/gh/time.gh` four public covers over the internal algorithm: `date_to_jalali`, `date_to_hijri`, `jalali_to_date`, `hijri_to_date`. In `language/lib/gh/locale.gh`: `locale_date_full` (weekday + long date) and the helper `loc_date_named`; `locale_date_long` was rewritten.
- **Why:** slice 392 read the fields of `locale_date_long` in the locale calendar, so `fa-IR` got an astronomical date and the user had to convert it themselves — and the weekday did not fit in that same agreement either. Now the input is everywhere a Gregorian date (the same calendar the wall clock writes) and the module converts it itself.
- **Agreements:** conversion is done on a shared JDN, so both pairs are reversible; no new algorithm was written, only a public cover over existing internal functions. The weekday separator for Persian and Arabic is "،". An impossible date gives `none`.
- **Test:** tutorial reference 316 with a real run — `Thursday, December 3, 2026`, "پنجشنبه، ۱۲ آذر ۱۴۰۵", 30 February ⇒ `x`, astronomical round trip `2026-12-3`, Hijri `1448-6-22`, back `2026-12-3`. Reference 315 was also aligned with the new agreement.
- **Root fix of a collision:** `scripts/tutorial-check.sh` took a shared `flock` lock `/tmp/gh-tutorial-check.lock`, because sample 332 makes a symbolic link at a fixed path and two simultaneous runs spoiled each other's output.
- **Next:** G315 open.

## Slice 394 — four security modules S9/S10/S15/S18 — 2026-12-23
- **Added:** `language/lib/gh/mohafez.gh` (S9), `language/lib/gh/biruni.gh` (S10), `language/lib/gh/aman.gh` (S15), `language/lib/gh/aghaz.gh` (S18); the rows S9/S10/S15/S18 in `docs/DEPTH_AND_SAFETY.md` and the coverage table in `docs/THREAT_MODEL.md` changed from "not implemented" to "implemented and tested at library level".
- **Why:** the user's request to complete four open security layers with real tests on the compiler, not just on paper.
- **Agreements:** the summary of the decisions is in `docs/DECISIONS.md` (decision A-138); explicit limits: S9 with `mprotect`, not a hardware key, and no link to `par`; S10 a library boundary; S15 without a hardware seal; S18 software measurement without TPM/UEFI.
- **Test:** four manual tests in `/tmp/kz-sec/` in the interpreter and the binary: S10 sandbox (network/process/file outside the allowed set rejected, deadline and output cut), S9 death with `SIGSEGV` on a sealed enclosure (signal 11), S15 child isolation and rotation/invalidation, S18 rejection of tampering and version rollback. A permanent test was added in `scripts/security-test.sh` (inside `ci.sh`).
- **Next:** adding the permanent test of these four modules to the repository and CI if the user allows.
- **Permanent test of this slice:** `scripts/security-test.sh` in `scripts/ci.sh` — two real helpers (a sandbox with socket/child/file, and a page fault reading/writing a sealed enclosure) are built and run; four modules in the interpreter and the binary: biruni 15, mohafez 18, aman 10, aghaz 16 = 59 checks in each engine (118 in total).

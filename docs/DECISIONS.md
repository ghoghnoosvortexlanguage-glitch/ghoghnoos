# Design Decisions

Each decision: the choice, the reason, the rejected options. The project owner can veto any of them.
**Decisions with the greatest downstream impact that ask for your review: D-003, D-005, D-006, D-007, D-011.**

- **D-001 Indentation-based syntax.** Reason: readability and low noise (R-012), compatible with the current lexer. Rejected: braces (noisier).
- ~~**D-002 Bilingual keywords.**~~ **[Replaced by D-037: GhOGhNOOS code has only English keywords; the Persian form is rejected with a hint message]** Both forms are always valid. Reason: R-012 and the Persian community. Rejected: Persian only (blocks the global community).
- **D-003 Generics with brackets `Vec[Int]`.** Reason: no ambiguity around `<` and `>`, consistent with indexing, suitable for `Tensor[f32, 3, 4]`. Rejected: `<>` (grammar ambiguity).
- ~~**D-004 Format string with the `f"..."` prefix.**~~ **[Replaced by D-052: interpolation `\{expr}` inside a normal string]** Reason: normal strings (as in language B) do not have problems with braces. Rejected: interpolation by default.
- **D-005 Pattern matching with `match` and `case`.** **[The `case` part was replaced by D-078: patterns are written without a keyword]** Reason: readable and familiar to language A. Rejected: `=>` (kept for lambda).
- **D-006 Integer overflow panics by default.** Reason: security (R-052) and compatible with the current implementation. The speed cost is compensated by range analysis in the optimizer and
  `@unchecked`. Rejected: wrapping by default (hidden bugs).
- **D-007 Ownership with move and borrow `&`/`&mut`, without GC and without explicit lifetimes in version 1.** Reason: language B's model with simpler rules (R-015). Rejected: GC (R-013),
  reference counting by default (overhead).
- **D-008 No garbage collector.** **[Open contradiction: today's implementation has GC + exact rc (D-058, D-062) — question Q1 in prompts/master/MASTER_PROMPT.md]** Deterministic destruction with drop.
- **D-009 `len(Str)` is the number of Unicode scalars.** Reason: compatible with the current implementation and tests, and more intuitive than bytes for Persian. `byte_len()` is for bytes.
- **D-010 `Str` is always UTF-8.**
- **D-011 Lambda with `(a, b) => expr`.** Reason: short and familiar. Rejected: `lambda` (longer).
- **D-012 Option written as `T?` and Result with `?` propagation.** `?` in type position means Option and in expression position means propagation.
- **D-013 Package manifest file `par.toml`.** Reason: TOML is readable and simple; we write its parser ourselves (phase 15).
- **D-014 `Float` in the native backend was postponed until the runtime is ready in GhOGhNOOS.** Reason: exact decimal formatting (Ryu) without libc in hand-written machine code
  is dangerous; after struct and arrays we will write it in GhOGhNOOS itself. The interpreter fully supports `Float`.
- **D-015 Script mode:** top-level statements only in the entry file. Reason: compatible with the current implementation and suitable for a playground.
- **D-016 No explicit reference lifetime (`'a`) in version 1.0.** The "output from one reference parameter" rule takes its place; ambiguity is an error.
- **D-017 Integer division rounds toward zero; the sign of the remainder = the sign of the dividend; `MIN % -1 = 0`; `MIN / -1` overflows.** Reason: the current implementation and differential tests.
- **D-018 `print` separates arguments with a space.**
- **D-019 Attributes with `@`.**
- **D-020 Module = file.** Cyclic dependencies are forbidden.
- **D-021 Chained comparison is forbidden.** Reason: to prevent ambiguity.
- **D-022 No implicit conversion between any two numeric types.** Reason: safety and simplicity; `as` is explicit.

## Decisions after the rename and setting priorities
- **D-023 The name Qoqnoos / GhOGhNOOS.** Reason: to avoid clashing with the "Simorgh" projects. The Latin name was originally "Qoq‑noos" (written with a non-breaking hyphen so automatic replacement does not break it) and was changed to **GhOGhNOOS / ghoghnoos** by **D-112** (the old spelling is wrong); not "Phoenix" (clashes with the Phoenix framework from language P).
- **D-024 Part names:** the command `ghoghnoos`, the extension `.gh`, `ashiyan`, `par`, the libraries `gh.std` and `gh.*`. The `qaf` repository is temporary and can change
  (because Mount Qaf belongs to the Simorgh legend).
- **D-025 (proposal, awaiting the project owner's approval): Hylo-style parameter conventions for easier learning.** Default: a parameter is read-only and there is no need to write `&`;
  `inout` for a mutable parameter; `sink` for transferring ownership; no lifetimes. Reason: R-080; most of the difficult ownership concepts of language B are hidden from the user. Limitation:
  returning a reference from a function must be limited (per D-016). Until approved, SPEC stays untouched.
- **D-026 Compile speed is a first-class design constraint.** Every new feature in an RFC declares its compile cost (complexity class); a feature that makes type checking
  superlinear is rejected.
- **D-027 Type inference is local only:** function parameter and return types are explicit; no global inference. Reason: compile speed, simpler error messages, and easier learning.
- **D-028 Language B's ownership model is temporarily borrowed** and after self-hosting with GhOGhNOOS it will reach its final form (R-085).
- **D-029 Learning steps and the `--level=N` option** (planned) which disables features above step N in the classroom.

## Decisions on license, capability merging, depth and safety
- **D-030 License: free use for everyone, no right to modify (GFUL, draft).** Replaced Apache-2.0. Reason: the project owner's wish (R-090). Cost: slower community growth and less trust;
  compensation: public documentation and specification, free executables, reproducible build. **Needs lawyer review.**
- **D-031 (open) Source access:** private by default; the read-only release option awaits the project owner's decision.
- **D-032 Community model:** feedback, RFCs and user packages (`par`) are free; code contribution to the main tool only under a separate agreement.
- **D-033 Capability-driven design:** every new feature is first looked up in `docs/CAPABILITY_MATRIX.md`; if it exists, it is not built again. Conflicts are resolved according to the table in that document.
- **D-034 Multi-layer safety S1 to S8 and the capability and effect system (S3)** are part of the language design; SPEC must be updated with it in phases 03 and 04.
- **D-035 The compile speed target was revised:** incremental rebuild ≤ 50 milliseconds (stretch 10). The first cold build is measured separately.

## Decisions on the IDE and the English language (2026-11-01)
- **D-036 Architecture of the GhOGhNOOS IDE:** the IDE logic (`ide/main.gh`) is entirely in GhOGhNOOS. Pixel, font, PNG and X11 window primitives are currently in the language B seed
  (`src/plat/`), because the tree interpreter is slow for pixel-by-pixel drawing. After self-hosting (phase 07) and a complete native backend, these primitives
  move to `gh.ui` written in GhOGhNOOS. Without any crate (rule 1): X11 directly over the socket, system font at runtime (not in the repository).
  Compile cost (D-026): builtins are checked with a fixed table lookup, O(1) per call.
- **D-037 The programming language is English only (project owner's wish):** keywords, builtins and code digits are English and Latin only. The tools' interface,
  error messages, documentation and string contents remain Persian. Old Persian keywords and Persian digits in code are rejected with a hint message.
  This decision changed R-012 (it used to be bilingual).
- **D-038 Global variables with `global`:** for interactive programs (like the IDE) that have shared state. Until struct arrives (phase 03) it is a simple placeholder.

## Decisions on the VS Code-like IDE and 30 languages (2026-11-01)
- **D-039 Layout and sizes of VS Code** (title bar 35, activity 48, status 22, tab 35, font 13/14, new window two-thirds of the screen with a minimum of 1024×768)
  by the project owner's wish. The colors are the GhOGhNOOS dark theme (orange and purple). Shortcuts like VS Code (Ctrl+B sidebar, Ctrl+Shift+B build).
- **D-040 Interface in 30 languages:** text catalog `key=value` in `ide/i18n`; English is reference and fallback; placeholders `{f}` etc.; automatic check with
  `tools/i18n_check.gh` (the order of placeholders may differ). The list of languages is in `ide/i18n/languages.txt` and can change.
- **D-041 Temporary native dictionary** (`dict_*`) until the Map type arrives in phase 03; line boundary cache for `line_at`.
- **D-042 The VS Code extension is built with a GhOGhNOOS program** (`tools/vscode/build.gh`): the declarative part without another language. The LSP client is later built from GhOGhNOOS code
  after a language B / web-assembly backend (roadmap).
- **D-043 System fonts for other scripts:** CFF/TTC (Noto CJK) and basic Indic shaping were read and implemented; the font is not in the repository.

## Translating compiler messages (2026-11-01)
- **D-044 Compiler messages in 30 languages with template matching:** the message text in the source code stays Persian and `i18n/compiler/fa.txt` has exactly the same templates
  (150 keys). When printing, the message is matched against the Persian templates and built with the template of the same key in the target language; arguments are also translated
  recursively and their order is free in each language (`{1}`, `{2}`). Reason: the compiler's internal logic (like detecting "unsupported") is not touched and every new message
  needs only one line in the catalog. Catalogs are embedded in the executable with `include_str!`.
- Language: `--lang CODE` (before the file name), or `GH_LANG`; default English (all 30 catalogs stay available, e.g. `--lang fa` for Persian). `--diag=lines` prints the error as `error:LINE: message`;
  the GhOGhNOOS IDE uses this so it does not depend on the word "خطا". Runtime error messages of the native executable are embedded in the language of the time of the build.
- Coverage is checked with `tools/i18n_compiler_check.gh` (a GhOGhNOOS program) and catalog completeness with the unit test `every_catalog_complete` in CI.

## Phase 03: Composite types (2026-11-01)
- **D-045 Value semantics for collections and struct:** assignment is a logical copy (like a number), with `Rc` and copy-on-write so that a real copy happens only on change.
  Reason: no hidden change occurs through another name (aliasing); simple to learn and safe for later concurrency; compatible with the future ownership model (D-007).
- **D-046 Methods without classes and inheritance:** `x.f(a)` is turned into a built-in method of the type or `f(x, a)`. The "method" and "chaining" capability without class-based object orientation (D-033, composition instead of inheritance).
- **D-047 Enum with data and exhaustive match:** variants are constructed with the type name (`Shape.Circle(...)`) so names do not clash; in `match` the short name is enough.
  An incomplete match is a compile error (not a warning). Map only has Int/Str/Bool keys and its traversal is ordered and deterministic.
- **D-048 Compile cost (D-026):** type checking remains linear; each expression is checked once and the expected type is only pushed down (no global inference).
- **D-049 Option/Result instead of null and exceptions, and `?`:** an error is a value and its type is visible in the function signature; `?` is allowed only when the error type of
  the function is the same (no implicit error conversion, D-022). `Some/None/Ok/Err` are reserved names.
- **D-050 Anonymous functions with `(params) => expr` and environment copying:** the environment is copied when constructed (compatible with D-045, no hidden sharing
  ). The parameter type is taken from context (function parameter, list method, declared type); inference remains local (D-027).
  Since 2026-12-02 the body can be indented and have multiple statements (value = last expression).
  **Explicit reference capture (2026-12-02):** tied to the borrow model and not implemented until G305 (`&x`/`&mut x` and NLL); a closure that
  keeps a pointer to the slot of a variable of the outer frame can outlive that frame and dangle. The safe path is either boxing
  the captured variable (overhead on reads) or escape analysis, and neither is provable without borrow rules. Until then
  the only meaning of capture is value copy.
- **D-051 Pipe `|>` as syntactic rewriting:** the parser turns it into a call; zero compile cost (D-026).
- **D-052 Interpolation with `\{expr}`:** this sequence was previously an invalid escape; so no existing program breaks and a plain brace stays text.
  In the parser it becomes `+` and `str()`, so it also works in the native backend.
- **D-053 Module = file with direct name imports:** simple to learn; name clashes are a compile error. Line numbers of each module are encoded with base 1,000,000
  and are turned back into "file:line" when printed. Explicit namespaces (`geometry.area`) and `pub` in the next phase.
- **D-054 Generics with local type guessing at the call site and erasure at runtime:** inference only from the arguments of that call (D-027); the native backend
  monomorphizes later.
- **D-055 Traits without inheritance and impl on any type:** contract of behavior separate from data; impl methods are registered with the name "Type.method"; dispatch by the actual type
  of the value. impl on generic structs and generic traits in the next phase.
- **D-056 Self-contained bundle as a bridge until the full native backend:** `build` first generates machine code; if the program has features not yet native,
  the executable = a copy of the GhOGhNOOS runtime + payload (main path + source files recorded at load time) + u64 length + "QQBUNDLE". At startup, the runtime reads the end
  of its own file and runs the program with the interpreter and a VFS. Reason: "every program builds" right now, without dependencies, without copying any
  other tool; behavior exactly equal to `run`. Cost: about 2.4 megabytes of size and interpreter speed. `--native-only` for native tests.
- **D-057 Full native backend with the runtime in GhOGhNOOS itself:** instead of writing the whole runtime in machine code, only the small core (allocation, copy,
  list/Map, string builder) is machine code and the rest (value display, Float printing, sorting, string and higher-order functions) is written in `prelude.gh` in
  GhOGhNOOS itself and compiled with monomorphization. Reason: less and more readable code, easy to test with the interpreter, and a step toward self-hosting.
  Values are 8 bytes; composite types with rc and copy-on-write; Map is two-level (sorted + √n buffer). Compile cost: prelude is parsed in every build
  (about 600 lines; less than 10 milliseconds).
- **D-058 Memory reclamation with conservative garbage collection (not exact rc):** exact rc means ownership accounting in almost all code generator paths
  (decrease on overwrite, leaving scope with break/return/`?`, dropping temporaries) whose bug is "use after free".
  Conservative mark-and-sweep needs no change in the code generator and its worst bug is keeping a little garbage, not corrupting a live value.
  Cost: collection pause proportional to live volume; peak memory about 2 times live volume. rc still remains for copy-on-write.
- **D-059 The recursion depth limit is part of the language:** the native code, like the interpreter, counts user function and closure calls (max 20,000) so that
  a program behaves the same in both modes; the real stack limit (getrlimit) is also checked.
- **D-060 The system library in GhOGhNOOS itself over raw syscalls:** instead of writing every system function in machine code, only a few small
  intrinsics (syscall, address of string bytes, reading/writing memory) are in the code generator and the rest in GhOGhNOOS. This same layer is later the base of the graphics port
  (X11 over a Unix socket) and self-hosting. Bit operations are currently intrinsics; the operators `&`, `|`, `^`, `<<`, `>>` must be added to the language.
- **D-061 Adjustable depth limit and a 1-gigabyte stack:** `set_recursion_limit(n)` (default 20,000 like D-059) so that a program like the self-hosted interpreter
  can ask for a greater depth for itself and apply the same 20,000 to the interpreted program. The native code at startup moves to a 1-gigabyte stack (MAP_NORESERVE)
  like the seed interpreter's 1-gigabyte thread; so the system's 8-megabyte limit no longer makes a difference between the two modes.
- **D-062 Exact reference counting on the same garbage collector (replacing the rc part of D-058):** with increment-only rc, a value shared once
  was copied on every subsequent change; the self-hosted interpreter (which pops values from the frame, changes them and puts them back) on native_gc took more than 300 seconds
  and 5 gigabytes. Now rc is exact (the ownership rule in NATIVE.md) and the last read of a variable transfers ownership (`moves.rs`, three conservative
  rules). Freeing is still the garbage collector's job, so a counting bug is at worst an extra copy or an in-place change in the wrong place, not
  "use after free"; the native_rc test guards this. The self-hosted interpreter also pops the receiver of a mutating method and the path root from the
  frame before the change. Result: native_gc under the self-hosted interpreter 18 seconds; 32,000 pushes from 6.2 to 0.11 seconds. Compile cost: one linear scan per body.
- **D-063 Raw bytes as [Int]:** the self-hosted compiler must write executable files; `write_file` only takes UTF-8 text (the seed interpreter keeps Str as a
  language B string). A separate byte type is not needed yet: `[Int]` with the low 8 bits is simple and behaves the same in all three implementations (interpreter, native code,
  self-hosted interpreter). The seed builtins signature table is now `LazyLock<Vec<Sig>>` so it also accepts the list type.
- **D-064 Self-hosted code generator byte-for-byte equal to the seed:** the correctness criterion of stage 5 is that the executable of every program is exactly the same bytes
  as the seed's (not just the same output). This test is stronger and simpler and makes language P possible right away (ghoghnoos built by the seed = ghoghnoos built by itself).
  Consequences: (1) the "move" mark in the seed was tied to the node address; in GhOGhNOOS every Var gets a number before the body is compiled and copies keep the number
  (the same copy-marking behavior as the seed). (2) The machine code routines rt.rs/gc.rs were converted to GhOGhNOOS with a mechanical converter and have
  the same label order. (3) Unicode tables are built from GhOGhNOOS's own functions (is_letter, trim, upper, string display) which behave like the seed;
  the system error texts (134 messages) are in `selfhost/os_errors.txt` and the seed language B test guards it.
  (4) The f64 bits of literals are computed with exact multiply and divide by 2 (infinity and subnormal too).
- **D-065 Complete removal of the language B seed; GhOGhNOOS is built only by GhOGhNOOS (by the project owner's wish, 2026-11-02):** after language P (D-064)
  the compiler `selfhost/ghoghnoos.gh` has all the seed commands (run, build, check, tokens, parse, ast, version, builtins, builtins-sig).
  A prebuilt GhOGhNOOS compiler is kept in `language P/ghoghnoos` (like any other self-hosted language); `scripts/build.sh` starts
  from it and checks the fixed point (stage 2 = stage 3). The comparison references that came from the seed were recorded before the removal:
  `tests/selfhost/golden.txt` (1,250 token, syntax tree and message outputs in three languages) and `tests/selfhost/asm_expected.txt`; differential tests
  "interpreter versus native code" continue with the GhOGhNOOS interpreter itself. Set aside: the self-contained bundle (D-056, was only in the seed), language B unit tests
  (replaced by: `tools/i18n_check.gh compiler`, `scripts/golden.sh`), and `scripts/bench-compile.py` (replaced by: `tools/bench_compile.gh`).
  Limitation: the compiler and IDE record the path of their own source tree (`selfhost/`, `ide/`) into the executable at build time and read the prelude, catalogs and
  images from there; so the executable works next to the repository (symlink in `~/.local/bin`), not apart from it. Seed backup:
  `_backup/2026-11-02-language-B-removal/language-B-seed.tar.gz` and git history.
- **D-066 Three separate parts in one repository (by the project owner's wish):** `language/` (compiler and runtime in `compiler/`, messages in `i18n/`,
  `tests/`, `tools/`, `language P/`), `ide/` (the IDE and its translation tools) and `extension/vscode/`. Each part is read and tested separately
  but all stay in the GhOGhNOOS folder. The move did not change behavior: the compiler reached the fixed point in its new place and of the 1,250 reference outputs only 7
  (the ones whose file path or text changed) were refreshed. Old paths in the historical parts of PROGRESS/DECISIONS are left as they were.
- **D-067 "Run" in the GhOGhNOOS IDE with native code:** the run button/key builds the program to machine code (in `~/.cache/ghoghnoos/run`, not in the project) and
  runs it. Output and error messages equal the interpreter (differential tests) but heavy programs are tens of times faster; before, a program like
  native_gc (13 seconds in the interpreter) hit the 10-second run limit. `ghoghnoos run` on the command line remains the same interpreter (continuous input/output).
- **D-068 Build speed:** precomputed Unicode tables in `language/compiler/unicode_tables.txt` (command `ghoghnoos unicode-tables`
  and an equality test); fixed tables (keywords, operators) global instead of built on every call; numeric key for error labels and numeric digest
  for data strings. The output of all programs stayed byte-for-byte the same. Measurement tools: `GH_TIME=1` (time of each stage) and `GH_MAP=file`
  (function map for sampling with gdb).
- **D-069 Machine code optimization, first step:** short encoding (disp8/imm8/imm32), simple operands without the stack, conditions as cmp+jcc,
  up to four most-used local variables in registers rbx/r12/r13/r14 (each function keeps them in its own frame; garbage collection sees all
  registers), zeroing the frame only when it has an object slot, borrowed read of xs[i]/p.x/len on a local variable, and division by a constant with
  multiplication by a magic number. The correctness criterion is no longer "byte-for-byte equal to before" (it deliberately changes): differential tests of interpreter and native code, 1,260
  reference outputs, the language P fixed point, and for the encoder, instruction-by-instruction comparison with objdump. Benchmark: `language/bench/run.sh`.
- **D-070 `ghoghnoos run` with machine code:** the interpreter is 10 to 12 times slower than native code for heavy programs (native_gc: 14.7 versus 1.2 seconds).
  `run` now type checks, generates machine code and runs it in place of itself with the new `exec` function (continuous input/output, program exit code).
  The built code is kept with a fingerprint (program and module source, compiler source, message language): re-running 14ms. The executable is
  replaced atomically with `rename_file`. The interpreter remains with `ghoghnoos interp` and the interpreter tests (`run_tests.sh`) and the run=interp equality test
  (`scripts/selfhost-test.sh`) both guard both paths. New builtins: exec, remove_file, rename_file.
- **D-071 Networking only with system calls:** TCP over IPv4 (socket, non-blocking connect, poll with timeout, accept4) and an HTTP/1.1 client in
  the prelude in GhOGhNOOS itself, without any library. The response is read as bytes (image bodies stay intact). First only `http://`
  (the GhOGhNOOS IDE talks to the site's local edge on 127.0.0.1:3000); TLS (with official test vectors, rule 4) and DNS are the next steps.
  Test: `language/tests/ok/net_tcp.gh` (one process, interpreter and native) and `scripts/net-test.sh` (a GhOGhNOOS HTTP server in the background,
  client with interp and run). `byte_len` was also added because Content-Length is in bytes.

- **D-072 Simorgh chat in the GhOGhNOOS IDE:** the side view "Simorgh" (activity bar, Ctrl+Alt+I, View menu) with five modes: chat, code (the open file
  up to 12,000 characters as a system message), image, video, 3D animation; all from the site's Simorgh API (`/api/simorgh/v1/...`) with the account owner's own key.
  Requests use `http_begin`/`http_done` without blocking the window (the event loop checks every 100ms); long tasks are followed with
  `poll` and the result file is saved in `<project>/simorgh/` (an image is shown in the same chat; video and GLB with "Open").
  The key is only in `~/.config/ghoghnoos/settings.txt` (or `GH_SIMORGH_KEY`), shown dotted on screen, and never in reports. The default local edge address
  is `http://127.0.0.1:3000` (since there is no TLS yet; D-071). Code: `ide/chat.gh` and `ide/language-B.gh`; test: `scripts/ide-chat-test.sh` with
  a GhOGhNOOS stub server `language/tests/net/simorgh_mock.gh`. `read_raw` was added to serve binary files.
- **D-073 Download bundle and compiler embedded data:** the installed compiler must not need the source tree. Compiler data (prelude,
  Unicode tables, system error text, 30 message catalogs) is embedded into the compiler by `language/tools/gen_embedded.gh` in `language/compiler/embedded.gh` (generated, one
  short string per line); `data_text` reads the file in the source tree and elsewhere uses the embedded version (without writing
  to disk). So the compiler and runtime source code is not distributed as files (D-031). The GhOGhNOOS IDE reads the catalogs and icon from the package's `lib/`
  (`pkg_path`). `zip_dir` now keeps the Unix file permissions (755 for programs). The package is built with `language/tools/package.gh`
  and the same tool writes the files and the site page `site.language-B`; the page text is in `docs/site/<language>.txt`. Test: `scripts/package-test.sh`
  (the source folder in a separate namespace is covered with an empty folder).
- **D-074 Bytes with SIMD:** for now we did not create a new Bytes type: Str already holds raw bytes (read_raw, tcp_recv); the functions
  `byte_at/byte_count/byte_find/byte_slice/bytes_from` work on bytes. Machine code: the `__bcount`, `__bscan`, `__bcountm` intrinsics with
  SSE2 (movdqu, pcmpeqb, pand, pmovmskb) and popcnt/bsf, 16 bytes per step plus a byte-by-byte tail. `__bfind` (the built-in search used everywhere) went to
  `__bscan`. `__read` gets the size with fstat and reads directly into the final string; the character count uses `__bcountm`. Correctness test:
  `language/tests/ok/bytes_simd.gh` (all lengths 0 to 69 and all positions against a simple loop, interpreter and native). Benchmark:
  `language/bench/bytes_gbps.gh` on a 1.06GB file: counting 10.3GB/s, searching 10.7GB/s, file read 3.5s → 0.9s. A separate Bytes type and AVX2 later.
  **Update G215 (2026-12-03):** the `Bytes` type was built and is separate from `Str`; the rule is one-way — `Str` stands in for `Bytes`
  (every valid text is valid bytes) and the way back is only through `text()`, which checks UTF-8 and rejects with `rt.bad_conv` ("invalid conversion").
  Four functions: `bytes`, `text`, `bytes_len`, `bytes_slice`. Both types are the same in memory, so `bytes()` does not copy and in
  the native backend `TBytes` falls onto `TStr`. A zero-copy slice (a borrowed view) is still missing: `bytes_slice` copies like `slice` and, as in
  G204, needs a change to the string layout. AVX2 is still open.
- **D-075 Cryptography for TLS, from the standards:** SHA-256 (FIPS 180-4), HMAC (RFC 2104), HKDF (RFC 5869), ChaCha20 and Poly1305 and
  their AEAD (RFC 8439), X25519 (RFC 7748) with GhOGhNOOS itself in `language/tests/crypto/qcrypto.gh` (a module for now; after TLS is complete it moves to
  the runtime). Integer overflow is checked, so no value grows too large: 32-bit words with masks, Poly1305 with five 26-bit limbs,
  X25519 with sixteen 16-bit limbs. No branch or index depends on secret data (selection by mask, MAC comparison by accumulated XOR).
  TLS cipher suite: TLS_CHACHA20_POLY1305_SHA256 with x25519 (no AES needed). The rest of TLS: key schedule (RFC 8446 §7), handshake,
  record layer, and certificate checking (X.509, ECDSA P-256/P-384, SHA-384, RSA) — https is not enabled until certificate checking is complete.
- **D-076 TLS 1.3 client (still without certificate checking):** `language/tests/crypto/tls13.gh` from RFC 8446: HKDF-Expand-Label and the key
  schedule (§7), record protection with TLS_CHACHA20_POLY1305_SHA256 and nonce = IV xor record number (§5.2–5.3), ClientHello with x25519 and SNI,
  decrypting EncryptedExtensions/Certificate/CertificateVerify, checking the server Finished with a constant-time comparison, the client Finished, application
  keys. `random_bytes(n)` (getrandom) was added to the language. Test: RFC 8448 section 3 (14 values, interpreter = native), a live handshake with
  `openssl s_server` (test tool only) and the error case. **The CertificateVerify signature and the certificate chain are still not checked** (it needs
  ECDSA P-256/P-384, RSA-PSS, X.509 and the roots in /etc/ssl/certs); until then this client is only in tests and
  `http_request` does not connect to https, because without it a man-in-the-middle attack is possible.
- **D-077 Certificate and server signature checking in TLS:** SHA-384/512 (FIPS 180-4; 64-bit words as two 32-bit halves because overflow
  is checked), big numbers with Montgomery multiplication (16-bit limbs), the P-256 and P-384 curves in Jacobian coordinates, ECDSA checking with
  Shamir's trick (FIPS 186-4); `x509.gh`: DER and X.509 (RFC 5280), the system root store, chain building, validity dates, the CA flag and path length,
  the server name in subjectAltName (a wildcard covers only one label). In the handshake: the chain must reach a trusted root and CertificateVerify must be signed
  with the server certificate's key over the handshake transcript; **there is no way to turn it off** (tests give the test server certificate as a root:
  `GH_TLS_ROOTS`). RSA signatures are still missing: a chain that needs one is rejected, never accepted unchecked. Remaining: RSA,
  OCSP/revocation lists, DNS, and moving it into the runtime for https in http_request.
- **D-078 Syntax of the grammar samples with today's decisions (Q4, T00):** `f"..."` ← `\{}` (D-052); `&self` and `&T` ← a normal parameter (read-only
  by default, D-025); `&mut T` ← `inout`; explicit transfer ← `sink`; `ok/err` ← `Ok/Err`; `match` without `case` (the one already implemented; D-005 in this
  part was replaced by the implementation); `sg.*` ← `gh.*`; `Vec[T]` ← `[T]`; `.collect()` is not needed because `map`/`filter` return lists. Rejected:
  keeping the old syntax (it contradicted the code and SPEC). Five samples run right now and went to `tests/ok`; the rest wait with a CHECKLIST ID.
- **D-079 Contradictions of the 2026-11-03 additions with the code and docs (list and resolution):**
  1. MASTER_PROMPT (line 3, §5 table cryptography row, M1 row) and STATE_AUDIT (cryptography row, clause 3) say X.509/ECDSA is "half-done and
     uncommitted"; the reality: complete with tests in `0ff72f1` (RFC 6979, a real chain, CertificateVerify). ← The MASTER rows were updated;
     STATE_AUDIT is a snapshot and was left alone.
  2. T24 "neither of the two library repositories is git" and G2604 "renaming folders is the project owner's job"; the reality: `azar` and `azar-bina` exist with content and
     `.git`; `hamegan` and `UniversalVision` remain two **empty** folders (not deleted; a question for the project owner).
  3. T24 "the existing crypto and TLS code moves to Azar" against G110/G112 and the M1 gate ("`http_request("https://...")` in the GhOGhNOOS language and environment").
     ← Resolved in D-080.
  4. MASTER rule 14 "release signed binaries only"; the reality: the site download package (`/downloads/ghoghnoos/*.zip`) is not signed. ← It stays
     that way until G1712 (S13); the site page does not claim it is signed.
  5. G2508 "CONTRIBUTING and the RFC process" against rule 14 "accepting code contributions is forbidden". ← Interpretation: only problem reports and suggestions (a text RFC), never outside code.
  6. CLAUDE.md's dogfooding section points to `/home/sadegh/karafzar/ghoghnoos-site` and the `COMPILER_VERSION` file; this folder does not exist (the site today
     the current site (built with another tool) is in `/home/sadegh/karafzar`). ← It will not be built until G2506; the CLAUDE.md text was left alone (the project owner's rule).
  7. CHECKLIST numbering: sections 23 to 26 have IDs G25xx to G28xx (section number ≠ ID number) and section 22 has IDs G22xx, G17xx, G41x, G24xx.
     It is not a content contradiction; an automatic check: all IDs named in OWNER_WISHES, libraries, tracks, MASTER and ROADMAP are defined in CHECKLIST
     and there is no duplicate ID.
  8. W-10 (startup ≤ 100µs): the baseline size with the test tool (measurement only): native hello 8344 bytes, median spawn to exit 396µs against
     775µs for `/bin/true` in the same measurement; most of this number is the measurement tool's overhead, so the P1 number is not measured yet (G2201/G2202).
- **D-080 Where TLS and cryptography live between the language and Azar (resolving contradiction 3 in D-079):** the TLS 1.3 client and the crypto it needs stay in the **language** (`gh.std`, currently the runtime),
  because the language and its tools need it themselves: `http_request("https://...")`, the GhOGhNOOS environment with the site, and later Ashiyan (package download). Azar for full TLS
  (server, QUIC, PKI, keys) **starts from this same code** (G2403, with an equality test) and does not rewrite it; T24's "build once" rule holds:
  one implementation, in the language, and Azar builds on it. Rejected: moving the TLS client to Azar (the language would depend on an external library for https and the M1 gate would be impossible).
- **D-081 UDP and DNS (G108):** `udp_open/udp_send/udp_recv/udp_peer` and `dns_lookup` in the runtime with system calls only. Lookup order: a numeric
  address, `/etc/hosts`, then DNS (RFC 1035, an A query with the RD bit) to the servers in `/etc/resolv.conf` (2 seconds per server, two rounds).
  `GH_DNS_SERVER="ip:port"` replaces them only for tests. Security: a reply is accepted only when the ID and the sender (address and port of the
  queried server) match; compressed names with a step cap (to prevent loops). `tcp_connect` (and after it `http_request`) now accepts a name;
  a string of only digits and dots that is not a valid address does not go to DNS. Each query's ID comes from `random_bytes` and the system picks the source port randomly. Remaining: AAAA and IPv6 (G109), DNSSEC.
- **D-082 Project owner's answers (2026-11-03):** Q1 approved T02's suggestion (the label "D-077" in T02 clashed with D-077 certificate checking; the number of
  this decision is D-082); Q2: D-025 confirmed; Q3: private source; Q5: unanswered, default MASTER §8. Text: REQUIREMENTS section 15.
  Consequence: T02 no longer waits for Q1 (gate M3); G301 can be done with this decision.
- **D-083 The language library with `import gh.*` and https in `gh.web` (G112, G110):** every `import` starting with `gh.` is read from the language's own
  library: in the source tree `language/lib/gh/<name>.gh`, in the installed compiler a version embedded in itself (D-073; `gen_embedded` also includes the
  `lib/ghoghnoos` folder). The crypto modules moved from `language/tests/crypto/` with `git mv` to `gh.crypto`, `gh.x509`, `gh.tls` (one implementation;
  the tests import the same). `gh.web`: `web_request` for http and https with `web_status/web_headers/web_error`; https with full certificate
  checking and no way to turn it off. The `ghoghnoos run` cache sees a library module change (the absolute path is in the fingerprint).
  **Deviation from the M1 gate text** ("`http_request("https://...")`"): `http_request` is in the prelude and the prelude does not import modules; https
  is currently through `import gh.web` and `web_request`. Making them one (calling gh.web automatically from http_request) was deferred to T08 (modular library).
  The GhOGhNOOS environment still connects to the local edge with non-blocking `http_begin`: TLS is blocking today; a non-blocking version (or threads, T05) is needed.
- **D-084 All operating systems and the test method for each (answer to Q5):** the goal is all operating systems (T09, T14). Tool check on this machine (2026-11-03):
  available: `qemu-system-x86_64` with UEFI firmware (OVMF) ← UEFI and OS-free tests (G410, G411); "web-assembly runner" ← web-assembly test (G908).
  missing: `wine` (Windows), user-mode `qemu-aarch64` (Linux ARM64), Android emulator. Installing them needs sudo, which is the project owner's job:
  `sudo apt install wine64 qemu-user-static qemu-system-arm` (and for Android, the official emulator). Until installed: PE and ARM64 output is built and
  checked with a structural test but running it is "not verified"; macOS and iOS without Apple hardware are always "not verified".
  The work order does not change (ROADMAP): M1 (T10) ← M2 ← … ← M9 goals.
- **D-085 Non-blocking TLS and https in the GhOGhNOOS environment (G110):** the `gh.tls` handshake became a state machine: `tls_begin` (sending ClientHello),
  `tls_step(wait_ms)` (advancing with what has arrived; 0 = no wait); blocking `tls_connect` loops those two (one implementation).
  `gh.web`: `web_begin/web_done/web_finish` for http and https. A cache of verified chains (key: name + SHA-256 of the whole chain, until
  the chain's earliest expiry) so P-384 checking happens only once; the CertificateVerify signature is checked every time. Live measurement (the site):
  the longest step is 256ms the first time, 31ms the second. The environment's Simorgh chat now works with `web_begin` and accepts `https://` addresses.
  Still blocking: DNS lookup inside `web_begin` (up to 2 seconds per server) and `tcp_connect`.
- **D-086 Redirects and body cap in gh.web (G110):** `web_request` follows up to 5 redirects (301, 302, 303, 307, 308); 303, and 301/302 after
  POST, continue as a bodyless GET; a relative Location (`/...`) on the same origin; **a redirect from https to http is rejected** (a security downgrade).
  `web_set_max_body(n)` (default 64 megabytes): a larger response ends with an error. `web_header(name)` for response headers.
  Live: the previous domain's `/api/health` → 308 Cloudflare → `https://www...` → 200. Redirect in `web_begin` (non-blocking) is still missing.
- **D-087 RSA and gh.language B (G103):** RSA signature verification from RFC 8017 in `gh.crypto`: modular exponentiation with the same Montgomery multiplication (16-bit limbs),
  PKCS#1 v1.5 by building the whole expected block and comparing it fully (without parsing the signature block, so BER and tampered signatures are rejected),
  PSS with MGF1. A key under 2048 bits is not accepted in a certificate. `gh.x509`: the RSA key and the `rsa-sha256/384/512` algorithms; `gh.tls`:
  CertificateVerify with `rsa_pss_rsae_sha256/384/512`. Test vectors: Wycheproof (public data, `language/tests/crypto/data/wycheproof/`)
  — PKCS#1 v1.5 258/258 and PSS 108/108 correct ("acceptable" cases are not counted). Live: Microsoft and Apple with RSA-PSS and an RSA chain,
  Google and GitHub with ECDSA — all HTTP 200. The language B parser moved from `ide/` to `gh.language B` (one implementation; the environment and tests import it).
- **D-088 Display speed and GhOGhNOOS environment icon:** (1) `present()` sends only the strip of changed lines (a new intrinsic `__bdiff` with SSE2, 16 bytes per
  instruction, compared with the previous frame) and copies lines in one go (the pixel-by-pixel loop is gone; the X server ignores the fourth byte of a 24-bit pixel).
  After a new window, a resize and an Expose the whole frame is sent. Measurement on a real 1600×900 window: a small change 0.95ms,
  a whole-screen change 6.3ms, unchanged 0.8ms. (2) WM_CLASS of each program = its own name (previously all "ghoghnoos"); the GhOGhNOOS environment creates the file
  `~/.local/share/applications/<name>.desktop` with the GhOGhNOOS icon and StartupWMClass (only if changed) so GNOME/Wayland shows the icon in
  the dock and bar. Not verified: seeing the icon in the dock (the project owner's visual check).
- **D-089 Simorgh right panel in the GhOGhNOOS environment (W-27 to W-29):** the chat moved from the left sidebar to a right panel with a draggable width (the activity bar icon
  and Ctrl+Alt+I open and close it; it stays in settings). **Online only:** every 30 seconds (offline: 10 seconds) a non-blocking `GET /api/health`;
  offline ← a clear message and no request is sent. **Character:** the same speaking character as the site (`/api/simorgh/avatar`, the image in `~/.cache/ghoghnoos`).
  **Code commands:** "read" (the open file with the question), "fix" (the `ghoghnoos check` output attached), "debug" (the run output and exit code attached); the button
  "replace file" for the answer code (one undo step). Default address: `https://www.ghoghnoosvortex.com` (the previous domain does not respond;
  `curl` after 12 seconds gives `000`). Test: `GH_CHAT_ASSUME_ONLINE`
  only for tests that count requests; a separate test for the online and offline check. Remaining: lip movement and voice (G2908), camera (G2907).
- **D-090 Incomplete response and multiple addresses (G110):** two real bugs were found and fixed: (1) the end of a chunked response was detected only by
  "end of buffer = 0\r\n\r\n" and if a chunk's data itself ended with `0\r\n`, it stopped early — now chunks are walked from the start (both prelude and
  gh.web; regression test `/tricky` in the test server); (2) a truncated response was returned with status 200 and no error — now it is an error. Network finding: from this
  computer, the site's Cloudflare address `104.21.13.137` stops sending after about 57KB (curl does the same; `172.67.200.84` is healthy). So
  `dns_lookup_all` was added and gh.web (blocking and non-blocking), if an address does not connect or sends nothing for 8 seconds, sends the same request to the next address and
  moves the bad address to the end of the queue for 10 minutes. Test: a name with two addresses where the first is a server that is down (`scripts/tls-test.sh`).
- **D-091 Simorgh panel according to the project owner's view (W-27, W-29, W-31):** the online status beside "new chat"; a large character with a draggable divider under it
  (size in settings); the read/fix/debug buttons and the mode chips (chat, code, image, film, 3D) were **removed**: the request type is detected from the text itself
  (and later speech) ("…make" with image/film/animation; an open file = a code request; "fix": the `check` output, "debug/run": the run output
  is attached). **The answer code is written directly into the project files** (the first line of the block = the file path, otherwise the open file), with a backup in
  `.ghoghnoos/history`; a path outside the project folder is rejected; the panel shows only chat, image and film. The editor's small map (minimap)
  was removed. Dragging edges: queued mouse moves are merged (only the last move, drawn once).
- **D-092 Simorgh voice in the GhOGhNOOS environment (G2908, G2904):** a new library `gh.audio` written in GhOGhNOOS itself: the native protocol of the system sound server on the Unix
  socket `/run/user/<uid>/pulse/native` (5×u32 frame, tagstruct, AUTH with a cookie, creating a playback/record s16le stream, stream control with REQUEST), from the public
  protocol documentation. Playback and recording are both **non-blocking** (`audio_play_begin/step`, `audio_rec_begin/step/end`) so the window does not freeze; reading WAV
  (`pcm_from_wav`, 16-bit PCM only) and building WAV. In the panel: a microphone button beside the writing box (and Ctrl+Alt+M): the first press listens (red button,
  up to 30 seconds), the second press sends the sound to the site's `/api/simorgh/asr`; the heard text is sent like a typed question. **Only the answer to a voice question
  is read aloud** (`/api/simorgh/tts`, without code blocks); pressing the microphone while it is speaking silences Simorgh. The microphone is open only between two presses
  (explicit permission = the press itself; nothing is stored). **Lip movement:** from the 468 face points of `/api/simorgh/avatar`, a window from the upper lip (13) to below
  the chin (152) as wide as the jaw, and the same image slightly higher is drawn there: the lower lip and chin move up; the mouth opening follows the voice loudness (smoothed).
  Test: `GH_MIC_FILE` (a WAV instead of the microphone) and `GH_AUDIO_OFF` (no playback). **Three library bugs this work found were fixed at the root:**
  (1) gh.web counted a slow server that thinks before the first response byte (the site's ASR ~15 seconds) as "stalled" — now a stall only after the response starts;
  (2) after a stall, the same POST was sent **again** to the next address (a double order or double answer) — now only GET/HEAD are retried;
  (3) writing on a connection the other side had closed killed the whole program with SIGPIPE — `tcp_send` now uses `sendto` with `MSG_NOSIGNAL` (regression 0003).
  **System proxy:** from this computer, the direct path to Cloudflare drops sends above ~40KB (curl too; healthy with the system proxy). gh.web now
  respects `https_proxy`/`no_proxy` like other system programs (http proxy with CONNECT only; socks ← direct; local addresses always
  direct; username/password in the proxy address is never sent). TLS and all certificate checking remain end-to-end with the site. Compile cost: only
  when `import gh.audio` is present (D-026); compiler build 9.6 seconds (no noticeable change).
- **D-093 Continuous voice chat (G2909):** end of sentence from silence: after hearing speech, 1.2 seconds of silence = sending automatically (pressing the microphone again
  still sends immediately). "Speech" = louder than 2500 and 2.5 times the room noise; while listening the noise is tracked from clearly non-speech sound (starting from
  a quiet value, because the first sound may be speech itself) and the first 400ms (the microphone-open click) is skipped. A voice question
  starts the chat: the end of Simorgh's speech (or no sound/sound error) ← the microphone opens by itself. End of chat: 8 seconds of silence, pressing the microphone
  while Simorgh speaks, typing on the keyboard or "new chat". A listening started by the user that had sound above the noise is not
  discarded because of silence (quiet voice). Test microphone: `GH_MIC_FILE` of several files separated by ":", "spoken" at real speed. Device finding: on the project owner's
  laptop the internal microphone input was saturated at Capture 63 (+30dB) and Internal Mic Boost 3 (+30dB) (in any program; `pw-record` too) —
  it was returned to Boost 1 (+10dB) and Capture 35 (+9dB) (the previous value in `_backup/2026-11-04-mic-gain/`); the room noise is 900..1750.
- **D-094 New file with user confirmation (G2906):** answer code for a file that exists is written directly as before (with a backup in `.ghoghnoos/history`,
  the project owner's request in D-091); but **a file that does not exist yet** is not created until the user says so: under Simorgh's message "Should a new file X be created?" with the buttons
  "create" and "no", and the same by writing or saying ("yes, sure, make it, ok…" / "no, nope, not needed…"; without a request to the site). If it asks another question, files
  waiting are not created. When creating, the path is checked again (inside the project, still absent). Test: a `wait` event in the test image mode (Simorgh's
  answer arrives before the next events).
- **D-095 Constant-time software AES and AES-GCM; TLS_AES_128_GCM_SHA256 (part of G107/G1101):** AES-128/192/256 from FIPS 197 and GCM from
  SP 800-38D in `gh.crypto`, **without tables**: the S-box is built each time from inversion in GF(2^8) (x^254 with fixed square-and-multiply) and an affine map; multiplication in
  GF(2^8) and GF(2^128) (GHASH, algorithm 1 of the standard, 128 fixed steps over four 32-bit limbs) with the mask `0 - bit` instead of if. Reason: an S-box table or
  T tables indexed by a key byte leak through the cache. Cost: slow — 144KB/s for AES-128-GCM (ChaCha20-Poly1305 on the same
  machine is 6.2MB/s); so in ClientHello the preference order is ChaCha20 (0x1303) and then AES-128-GCM (0x1301), and AES is used only with servers that lack ChaCha20.
  Fast path: AES-NI and PCLMULQDQ intrinsics in the compiler (next step). The round key for each direction is built once and kept (`tls_round_keys`).
  An empty nonce and a key of another length are rejected. Test: FIPS 197 appendix language T (three keys), Wycheproof `aes_gcm_test.language B` (316 cases, 229 valid and 87
  invalid, nonces from 0 to 2056 bits), the encrypted records of RFC 8448 itself byte-for-byte (which use this same cipher), and a live handshake with an AES-only server.
- **D-096 Writing in another language (Persian) in GhOGhNOOS windows; compile time in the output:** (1) the project owner: "in the environment only English is typed".
  Cause: the X keyboard map has both layouts (us and ir in columns 1-2 and 3-4), but a program that does not declare XKB understands the active group only
  through the Mode_switch key, and GNOME/XWayland has no such key ← always group 1. Now the prelude on connect calls `XkbUseExtension` (XKEYBOARD,
  version 1.0) and the server puts the group in bits 13-14 of each key event that `__x_keysym` already reads; on MappingNotify the map
  is re-read. All GhOGhNOOS windowed programs (not just the environment) benefit from it. (2) A new compiler option `--time-file <file>`:
  `run` before running the program writes "compiled <ms>" or "cached <ms>" (unchanged, built earlier); the environment under the run result shows "compile: X ·
  run: Y milliseconds" or "unchanged…", and for "compile" (check) and "build" it measures the time itself. The messages are in 30 languages in both catalogs.
- **D-097 AES with the processor's own instructions (AES-NI):** new compiler tools: `aesenc`, `aesenclast`, `pxor`, `movdqu` store, `cpuid`, `bswap`
  and 32-bit load/store in `asm.gh`; two prelude intrinsics: `__cpu_aes` (cpuid leaf 1, bit 25 of ecx) and `__aes_ctr` (counter mode over whole blocks in
  machine code; round keys from memory, big-endian 32-bit counter with rotation). Two public built-ins `aes_hw()` and `aes_ctr_hw(rk, cb, data)` so
  the library (`gh.crypto`) uses it in both the interpreter and native code (the interpreter is itself a native GhOGhNOOS program). `gctr` gives whole blocks to the hardware
  and the remainder and machines without AES-NI take the table-free path of D-095; `GH_NO_AESNI` tests the software path. Three-step bootstrap
  (instructions and intrinsics ← prelude and signatures ← builtin_calls). Result: AES-128-GCM from 144KB/s to 5978KB/s (41 times; ChaCha20 on the same machine
  7301KB/s); now GHASH (2ms for 16KB) is the bottleneck ← PCLMULQDQ is the next step. The TLS preference order did not change (ChaCha20 is still a bit faster).
- **D-098 Compile time in seconds with a decimal point (project owner's request: "0.001 or 0.0001"):** a new built-in function `time_us()` (microseconds,
  the monotonic clock CLOCK_MONOTONIC that does not jump when the date is set; `time_ms` stays the wall clock). `--time-file` now writes microseconds;
  the environment shows the time in seconds: from one millisecond up 4 decimal places, below that 6 places (microseconds), trailing zeros removed ("0.1311 seconds",
  "0.000021 seconds"). The unit in 30 languages changed to "ثانیه/s/秒/с…".
- **D-099 TLS_AES_256_GCM_SHA384:** `hmac_sha384` (128-byte block) and HMAC/HKDF with a hash name (`hmac_h`, `hkdf_extract_h`, `hkdf_expand_h`,
  `hash_len`) in `gh.crypto`; in `tls.gh` all transcript and key-schedule hashes (early/handshake/master, Finished, CertificateVerify) use the hash
  of that same cipher (`tls_hash`, `tls_hash_name`). Preference order: ChaCha20 ← AES-128-GCM ← AES-256-GCM. A real bug was also found and fixed: the client Finished message
  header had a fixed length of 32 (with SHA-384 it must be 48; openssl: "not on record boundary"). Test: RFC 4231 HMAC-SHA-384 (1, 2, 6),
  a live handshake with an AES-256-only server; "no shared cipher" now with AES-CCM.
- **D-100 New contradictions of the master plan with the code and docs (2026-11-05; continuation of D-079):** message "1b" (harmony with the 2026-11-03 additions) had already been
  carried out in D-079 to D-084; this time only the new differences are recorded. This check was done by reading files through MCP: `git status`, `scripts/ci.sh` and
  `language/tools/docs_check.gh` were not run for it and no file changed except this record and NEXT.
  1. `docs/DEPTH_AND_SAFETY.md` has only D0 to D6 and S1 to S8; T17 (S9 to S16), T03 (G410 to G417) and MASTER section 1 say "D0 to D9" and "S1 to S16".
     D7 to D9 are not defined anywhere in the files I read. ← Suggestion: add S9 to S16 from T17 to table B; map G410 to G417 to D4 to D6;
     either define D7 to D9 or correct the phrase to "D0 to D6".
  2. The title of `prompts/master/tracks/T17-security-layers.md` ("S1 to S8"), MASTER section 1 clause 1 and row M14 ("S2 to S8") ← S1 to S16.
  3. MASTER section 5: `ide/language B.gh` no longer exists (D-087: gh.language B); the cryptography row still says "test module" but since D-083 it is gh.crypto, gh.x509, gh.tls;
     "G001 to G2008" ← up to G2910.
  4. `prompts/master/libraries/README.md` and `prompts/master/SESSION_START.md` section 7: the folder rename command (mv) is no longer needed (azar and azar-bina exist,
     hamegan and UniversalVision do not) and G2604 is still open in CHECKLIST; the same README has "previous name: Azar / Azar" and "previous name Azar-Bina" which are the effect of the automatic
     name replacement and should be "hamegan" and "UniversalVision".
  5. `prompts/master/README.md` still says "W-01 to W-19" and "T00 to T21" (now W-31, T22 and T24); T23 is not in the tracks folder (a gap T22 ← T24):
     is that intentional? (a question for the project owner; it stays empty until the answer.)
  6. `language/tools/docs_check.gh` scans only docs and CLAUDE.md and not prompts/master; that is why clauses 2 to 5 were not seen. G008 also says "scripts/docs-check.sh"
     but the real tool is this docs_check.gh (ci.sh runs it). ← Suggestion: extend the scope to prompts/master (recursively).
  7. `prompts/master/LEGACY_PHASES.md`: only phase 00 has the "historical" label; phase 01 (language B, its build tool, report.sh), phase 07 (the seed folder for language B code) and `src/` with D-063 to D-065
     (the language B seed was removed) contradict it and should not be run; the same label is needed for the rest of the phases in that file.
  Resolution: all clauses are "suggestions" and will be applied in the next Claude Code session (which runs `scripts/ci.sh`); since the text of `docs/DEPTH_AND_SAFETY.md` is under
  docs_check, it was not changed without running CI.
- **D-101 Applying the D-100 corrections (2026-11-05, after a green CI and commit 2c7662a):** (1) `docs/DEPTH_AND_SAFETY.md`: rows S9 to S16 from T17 were added;
  the mapping G410 to G417 to D4 to D6 was written. **D7 to D9 are not defined:** instead of inventing a content-free layer, "D0 to D9" in MASTER section 1
  and W-09 was corrected to "D0 to D6" (if the project owner wants higher layers, they must define them). (2) Title of T17, MASTER section 1 and M14 ← S16.
  (3) MASTER section 5: the environment row without language B, the cryptography row with `language/lib/gh/`, "G001 to G2910". (4) Libraries README,
  SESSION_START section 7 and G2604 (ticked) — the previous names hamegan and UniversalVision were fixed. (5) Main README: W-31 and T22/T24; T23 is still an open question.
  (7) LEGACY_PHASES: a "historical" warning at the top of the file and on phases 01 and 07. **Not done:** clause 6 (extending docs_check to prompts/master),
  because the tool is written in GhOGhNOOS and must be written with tests and an exception list (future paths in azar and azar-bina). Instead an information tool `language/tools/plan_check.gh` (outside CI) was written; adding it to ci.sh comes after running it and filling the exception list.
- **D-102 All layers (2026-11-05, project owner's request: "all security layers and everything"):** depth layers D7 (circuits and HDL), D8 (firmware and buses),
  D9 (proof down to machine code) and security layers S17 (runtime integrity monitoring), S18 (secure boot), S19 (cryptographic agility and
  post-quantum) were defined; their IDs are G418 to G420 (T03) and G1716 to G1718 (T17); all are shown in `docs/DEPTH_AND_SAFETY.md`, CHECKLIST,
  MASTER and W-07 and W-09 (this reverts the "D0 to D6" of D-101). Every security layer must have a threat model and a test;
  "100% secure" is not claimed. D7 to D9 are research: a claim of "done" only with the test listed in table T03. `language/tools/plan_check.gh`
  now runs in `scripts/ci.sh` (30 future paths went onto the "planned" list; the absence of T23 is still recorded and unanswered).
- **D-103 Technical plan for PCLMULQDQ (2026-11-05):** the exact next step of T10 (GHASH) was not written without running code; there was no execution tool in this session,
  so instead of changing the compiler without a test, instruction encoding, multiplication and reduction steps, the hook point and the test were written in
  `prompts/master/tracks/T10-net-tls-https.md`. The correctness criterion is only the official vectors; the encodings are from the Intel manual and must be checked with objdump.
- **D-104 Hardware GHASH with PCLMULQDQ (2026-11-08):** the intrinsics `__cpu_clmul` and `__ghash` in `language/compiler/gen_calls.gh`, the encoders `pclmulqdq`,
  `pshufb`, `movdqa`, `por`, `psrld/pslld/psrldq/pslldq` in `language/compiler/asm.gh`, the function `ghash_hw` in the language defaults, and `ghash_add` in
  `language/lib/gh/crypto.gh` calls it with `aes_hw()` (the table-free software fallback stays; `GH_NO_AESNI` turns off both the AES and
  GHASH paths). **bootstrap lesson:** the builtin table is written into the compiler binary itself, so three separate
  builds are needed: (1) intrinsic and default ← `--update-seed`, (2) the `builtins.gh` table entry ← `--update-seed`, (3) the call
  in `builtin_calls.gh` and `crypto.gh`. If all three go in at once, the build breaks with "function not defined" (the very error that happened).
  **Test:** `scripts/crypto-test.sh` and `scripts/tls-test.sh` all PASS ("software path = AES-NI path" with all vectors, TLS 18/18),
  a build with a fixed point. **Not done:** speed measurement, a test of 1000 random inputs, checking the encoding with objdump, running the full `scripts/ci.sh`.
- **D-105 ECDH on P-256 and HelloRetryRequest (2026-11-11):** a new library `language/lib/gh/p256.gh` (public key, shared secret, point validation); in `tls.gh`
  `supported_groups` = [x25519, secp256r1], the first key_share only x25519, and a reply to HelloRetryRequest only for group 23 and only once, with the transcript of RFC 8446 clause 4.4.1
  (`message_hash(ClientHello1) ‖ HRR ‖ ClientHello2`), repeating the cookie, and keeping the cipher suite the same. **Reason for a separate library:** the big-number arithmetic of `gh.crypto` is for public data only
  (branches on the value), but the ECDH scalar is secret; so a constant-time field (`ct_*`) and a 256-step Montgomery ladder with arithmetic selection were written.
  **We derived the group formulas ourselves from the chord and tangent law** (Jacobian coordinates, a = -3; the full derivation is in the comments of `p256.gh`), not from a paper or another library; special cases
  (infinity, two equal points, a point and its negative) are solved by arithmetic selection. The constant b is computed from the generator. The first version was written with RCB formulas from memory;
  at the project owner's request (no dependency on a paper) it was replaced. **Test:** `scripts/p256-check.sh` fully green, including RFC 6979 A.2.5 (public key), comparing the ladder with
  double-and-add of `gh.crypto` for 25 scalars, rejecting invalid input, HRR with all three cipher suites in `openssl s_server -groups P-256`, the X25519 path without HRR, and a clean failure with
  `-groups P-384`; then the official vectors of RFC 5903 clause 8.1 (an exact copy of the RFC text) were added to `vectors_p256.gh` and **turned green** (`scripts/p256-check.sh`: 4 RFC 5903 vectors and 16 checks in `crypto-test.sh`; `scripts/ci.sh` green). **Not done:** CAVP and Wycheproof vectors (invalid points),
  a constant-time measurement (only at the algorithm level), a speed measurement, checking `legacy_session_id_echo` in ServerHello.
- **D-106 Camera, part one of G2907 (2026-11-11):** a human-level API in `language/compiler/prelude.gh` and the `builtins.gh` table: `camera_open(path)`, `camera_frame(handle, timeout)`, `camera_width`, `camera_height`, `camera_name`, `camera_close`, `yuyv_to_rgb(image, width, height)`.
  Underneath only `__syscall` (ioctl = 16, mmap = 9, open = 2, close = 3, munmap = 11) on V4L2 with 4 mmap buffers and the YUYV 640×480 format; no new intrinsic or new error message was needed (so no i18n catalog). **Privacy:** the camera turns on only when the program explicitly
  calls `camera_open` and the image goes nowhere; the default test does not open the camera. Build in two steps per the D-104 lesson (`scripts/camera-build.sh`: step 1 prelude and table, step 2 interpreter calls in `builtin_calls.gh`, each with `--update-seed`).
  YUYV to RGB conversion: BT.601 with integer coefficients 298, 409, 100, 208, 516 (derived from the definition). **Test:** `scripts/camera-test.sh` 16 green checks without a camera (error states and color conversion: black, white, gray, red); `scripts/ci.sh` green.
  **Not done:** a test with a real camera (`GH_CAMERA_LIVE=1 language Th scripts/camera-test.sh`; the sizes of the V4L2 structures were written from knowledge only up to there), a camera panel in the GhOGhNOOS environment with an on/off key (off by default), requesting `MJPG` in `camera_open`.
- **D-107 Basic JPEG decoder (2026-11-11):** `language/lib/gh/jpeg.gh`, `jpeg_decode(data) -> Jpeg(width, height, rgb)`; baseline sequential, 8-bit, Huffman, one scan, 1 or 3 components, restart markers. The zigzag order is produced by walking diagonals and the IDCT cosines by a Taylor expansion in integers (not typed in);
  the standard default Huffman tables (appendix K.3) were copied exactly from RFC 2435 appendix B and the sum of counters is checked against the number of symbols. **Test:** `scripts/jpeg-test.sh` 17 green checks: zigzag, cos²(π/4) = ½, table consistency, two 8×8 images with manually computed data (gray 128 and 138), rejecting garbage, an empty file, progressive and truncated.
  **Not done:** the AC coefficient path and three-component color and 4:2:2 sampling are tested only with a real camera frame or a real JPEG file; progressive and arithmetic are not supported.
- **D-108 Key derivation from a password, part one of G1103 (2026-11-11):** `language/lib/gh/kdf.gh`: `pbkdf2_sha256`, `salsa20_8`, `scrypt_block_mix`, `scrypt_romix`, `scrypt` from the text of RFC 7914 (HMAC from `gh.crypto`). **Test:** `scripts/kdf-test.sh` (native) 11 green checks with the RFC 7914 vectors copied exactly from the RFC text:
  the Salsa20/8 core, BlockMix, ROMix, PBKDF2 with language T = 1 and language T = 80000, and scrypt with (N=16, r=1, p=1) and (N=1024, r=8, p=16), plus rejecting an invalid parameter. **Not done:** the N = 16384 vector (with `GH_KDF_FULL=1`) and N = 1048576 (1 gigabyte, deliberately left out), Argon2id (RFC 9106, needs BLAKE2b from RFC 7693), a speed measurement. (Argon2id and BLAKE2b came in D-110 and D-111.)
- **D-112 Latin name: GhOGhNOOS / ghoghnoos (2026-11-16, project owner's decision; replaces the Latin name of D-023):** the correct and only permitted spelling: **`GhOGhNOOS`** for the display name (docs, file headers, messages, logo) and **`ghoghnoos`** in lowercase for the technical name
  (command, file and folder, package, extension ID). The old spelling "Qoq‑noos" and "qoq‑noos" (written with a non-breaking hyphen so automatic replacement did not break them) are wrong. The Persian name «ققنوس» is unchanged; the library prefix `gh.*` and the extension `.gh` are also unchanged. **Reason for recording:** I (Claude) and other tools took the old name from the project's own documents;
  from now on `docs/IDENTITY.md` and rule 6 in `CLAUDE.md` state the correct spelling explicitly. **Execution:** `scripts/rename-latin-name.sh` in three stages (stage 1: the old spelling with a capital letter ← "GhOGhNOOS" in texts and file headers, which was done manually before the script; stage 2: the old spelling in lowercase ← "ghoghnoos" in commands, paths, files and bootstrap; stage 3: project folder references),
  with backups and golden rebuild; the legal files `LICENSE`, `NOTICE` and `TRADEMARK.md` are not touched by the script and the decision on their text belongs to the project owner. **Status (2026-11-30):** the identity document and rule 6 were written; stage 1 (the old spelling with a capital letter) is complete and stage 2 was run: 110 files, two file renames, a bootstrap rebuild with a fixed point and golden re-recording (`docs/PROGRESS.md`). Stage 3 (the `ghoghnoos-lang`/`ghoghnoos-site` folder names) was done (2026-12-06) and the old name remains in no tracked path or text.
- **D-109 MJPEG in `camera_open` and `camera_picture` (2026-11-13):** `camera_open` first asks for YUYV and if the driver returns another format and it is `MJPG` it accepts it (only the prelude body changed, no new name came in, so one build was enough);
  the helper `__cam_set_format`. `camera_picture(frame, w, h)` in `language/lib/gh/jpeg.gh`: a frame that starts with the bytes 255 216 is JPEG and is decoded with `jpeg_decode`, otherwise YUYV with `yuyv_to_rgb`; `width = 0` means the image was not made.
  **Test:** `camera-test.sh` 16 checks and `jpeg-test.sh` 21 green checks (including 4 `camera_picture` checks); `ci.sh` green. **Not done:** a test with a real camera (`GH_CAMERA_LIVE=1`) and with an MJPEG-only camera; the AC path and three-component JPEG color only with a real frame or file; the camera panel in the GhOGhNOOS environment.
- **D-110 BLAKE2b and BLAKE2s (2026-11-13, part of G1102):** `language/lib/gh/blake2.gh` from the algorithm description RFC 7693 (parameters, IV, SIGMA, functions G and F, keyed mode); the 64-bit words of BLAKE2b as two 32-bit halves because the language's numbers check overflow.
  **Test:** `scripts/blake2-test.sh` 9 green checks with the RFC vectors ("abc" sample appendix A and B and the big self-test hash of appendix E for both, covering keyed and unkeyed, multi-block and sizes 16 to 64). **Lesson:** the first time two self-tests FAILED because I had written the coefficient `0xDEAD4BAD` in the test
  as a decimal number from memory and it was wrong; the library was right. Constants in a test must be written the way the RFC writes them (hexadecimal). **Not done:** BLAKE3, streaming mode (update/final), salt and personalization, a speed measurement.
- **D-111 Argon2d, Argon2i and Argon2id (2026-11-13, part of G1103):** `language/lib/gh/argon2.gh` from the RFC 9106 description (version 0x13) on `gh.blake2`: H0, variable-length hash H', the memory matrix with lanes and slices, data-independent addressing, reference block selection, the G function with permutation P and GB with the BlaMka multiplication.
  32×32-bit multiplication with 16-bit limbs (because it overflowed); the order of the reference set W we built ourselves from the RFC description (the last three completed slices and the current slice without the previous block), not from another library. **Test:** `scripts/argon2-test.sh` 20 green checks with the RFC 9106 section 5 vectors (an exact copy of the text):
  three pre-hashes, three tags, 8 words of Argon2id memory after the last pass, and rejecting an invalid parameter; `ci.sh` green. **Not done:** speed (each block is a list of numbers, large memory such as 64 megabytes will be slow and was not measured), a test with real parameters, the text format `$argon2id$…`, multi-threading.

- **D-113 BLAKE3 (2026-11-30, part of G1102):** `language/lib/gh/blake3.gh` from the BLAKE3 algorithm description (compression function with the same IV as SHA-256, G function with rotations 16/12/8/7, message permutation, a tree of 1024-byte chunks cut at "the largest power of two smaller than the number of chunks", flags CHUNK_START/CHUNK_END/PARENT/ROOT/KEYED_HASH/DERIVE_KEY_*); a 32-byte hash, extended output with an output-block counter (64-bit, two halves), keyed hash and `derive_key`.
  **Test:** all 35 cases of the official BLAKE3-team/BLAKE3 file (a byte-for-byte copy in `language/tests/crypto/blake3_test_vectors.language B` with sha256 `dcb91ea8accc77e6d6e632af7cdc1a99a9f3ae78cf648da595c7d064db32f624`) for all three modes hash/keyed_hash/derive_key (105 checks + 3 structural checks of the extended output) green with the native compiler and with the interpreter; inputs up to 102400 bytes, so single chunk, two chunks, multi-level parent and a multi-block root are covered. **Lesson:** the first time all inputs over 1024 bytes were wrong because in `b3_chunk_cv` the value of the last block was not returned in the CV (the loop only updated up to the block before last); a single chunk went through the root path and was right, so it was green up to 1024 bytes and turned red from 1025 on. **Permanent test:** `language/tests/crypto/vectors_blake3.gh` reads the same 35 cases × three modes + three structural checks of the extended output (109 checks, green), is run by `scripts/blake3-test.sh` and registered in the cryptography line of `scripts/ci.sh` and in `crypto-test.sh` (native/interpreter comparison). **Streaming:** `blake3_hasher`, `blake3_hasher_keyed`, `blake3_hasher_derive`, `blake3_hasher_update` and `blake3_hasher_final`; the state is an `[Int]` array (flag, chunk counter, tree stack and a 1024-byte buffer) and builds the same reference tree. **Not done:** a speed measurement.

- **D-114 Persian X.509/TLS rejection messages and a live expired-certificate test (2026-11-30, part of G111):** all `cert_error` texts in `language/lib/gh/x509.gh` (missing certificate, unreadable, key usage/EKU, host name, leaf and root validity range, root and intermediate pathLen, nameConstraints, "trusted issuer not found", not a CA, chain length) and all `tls_error`/`step_fail`/`tls_alert_error` texts in `language/lib/gh/tls.gh` were made Persian. The chain error prefix is «گواهی: » and the peer warning «هشدار TLS n»; control values (`close_notify`, `retry`, `done`) and algorithm names (`ecdsa-sha256` and the like) were left untouched because they are internal contract, not user messages. **Test:** the expectations of `scripts/tls-test.sh` were updated to the same Persian text and a new live test "expired certificate" was added (a certificate built and served with `openssl req -not_before/-not_after` in the past; SKIP when those options are absent); 46 green checks. `language/tests/crypto/vectors_tls13.gh`, `x509_reject_root_pathlen.gh` and `tls_live_invalid_keyupdate.gh` were aligned too. **Lesson:** every asserted string in a test (grep or exact comparison) is part of the contract; if it is not updated together with the translation, checks fail silently (the first time `vectors_tls13` went 26/30). Take messages from one source (the same library) and fix all comparisons in the same commit.

- **D-115 Ed25519 (2026-11-30, part of G105):** `language/lib/gh/ed25519.gh` was written from the text of RFC 8032 clause 5.1: `ed_public_key(seed)`, `ed_sign(seed, msg)` and `ed_verify(pub, msg, sig)`.
  **Field:** the same `fe_*` of the `gh.crypto` library (sixteen 16-bit limbs, modulus 2^255−19) that the X25519 ladder also runs on, with a fixed exponent and a left-to-right square-and-multiply power function over 256 bits, so no step or index depends on a value.
  **Points:** the complete unified addition of clause 5.1.4 in extended coordinates (X : Y : Z : T) with a = −1; because it is complete, P+P and P+(−P) have no special case and doubling is the same addition.
  **Scalar:** group modulus L; reduction, addition and multiplication have their own constant-time paths (`sc_*`) because the big-number helpers of `gh.crypto` branch on the value and the scalar is secret during signing.
  **Constants are computed, not typed:** language A = −121665/121666, sqrt(−1) = 2^((p−1)/4) and the base point from y = 4/5 (sign bit 0), so a wrong digit cannot hide.
  **Test:** `language/tests/crypto/vectors_ed25519.gh` reads the five official vectors of clause 7.1 of the RFC (including TEST 1024 with a 1023-byte message and TEST SHA(abc)) byte-for-byte from the RFC text (sha256 of that text: `ed63657ff389301282b169b0abde9b5dd2c7e4d524fdfa5da6ff3094fc93c4c3`) and checks the public key, signature and verification of all five;
  in addition four fixed geometric checks (the base point and [2]B on the curve, sqrt(−1)² = p−1, 8 times the root exponent + 5 = p) and eight mandatory rejections (a flipped bit of R, S = L, another public key, another message, a 63-byte signature, a 31-byte key, y = 2^255−1, the point (2, 0)) — 27 checks,
  `./bin/ghoghnoos run …` → "PASS ed25519: 5 RFC 8032 vectors and the rejections above", exit 0, about 0.5 seconds. **Registered:** a native block in `scripts/crypto-test.sh` (which itself is in the cryptography line of `scripts/ci.sh`).
  **Native only:** the interpreter even with `GH_CRYPTO_QUICK=1` takes more than 60 seconds (256-step ladders and field powers), so like p256 it is not in the native/interpreter loop.
  **Not done:** user signatures in TLS (such as Ed25519 in a TLS 1.3 certificate/signature), a speed measurement, an `objdump` check for the absence of branches, a fuzz test on random signatures.
- **D-116 Final memory model: value ownership with deterministic release (G301, Q1 confirmed in D-082):** question Q1 was finally recorded in the document; the proposed text of
  `tracks/T02-memory-model.md` (where it had been called "D-077" and clashed with D-077 certificate checking) is recorded under the new number D-116.
  **Decision:** value semantics (D-045) stay; exact reference counting (D-062) **owns** release — rc zero ⇒ immediate release and running `Drop`
  in reverse order (G302); the conservative collector becomes only a **cycle collector** and the `--no-gc` mode makes a strong cycle a runtime error in debug
  (G303); the parameter contract of D-025 (read-only and copy-free by default, `inout`, `sink`) is checked by the verifier (G304); borrowing and views without
  lifetime in signatures and confined to the base's scope (D-016, G305); `Box`/`Rc`/`Arc`/`Weak`/`Cell` in step 4 (G307) and `Allocator` for containers (G308);
  removing rc for provably unique values with escape analysis in T04.
  **Rejected options:** (1) a global GC — pauses and double peak memory and incompatible with R-011; (2) full borrowing with explicit lifetimes in signatures — the hardest
  learning obstacle for R-080; (3) rc without moves and without deletion — a runtime cost on every copy, with no way to compensate.
  **Implementation status:** exact rc and moves work today; immediate release/`Drop`, `--no-gc`, checking parameters and views are open clauses G302–G305.
  SPEC §6 and the note in section 14 of `docs/REQUIREMENTS.md` were made to match this same text.
- **D-117 Immediate-release protocol at runtime: mark 2 on the block and an alignment guard (2026-12-03, part of G302, first half):** in `language/compiler/rt.gh`
  when the reference count of a small block reaches zero, it returns to its class's free list at once.
  **Mark protocol:** the mark byte of that block in the `M_MARKS` array takes the value **2**. It has three effects: (1) the collector's scan sees any non-zero mark as "live", so stale words of a freed block do not become roots; (2) freeing the same block again (if generated code releases a stale pointer again) is rejected on seeing 2; (3) because the sweep rebuilds the free lists from zero, it clears the mark of a marked block and **again** returns it to the list, so the block is not lost.
  **Allocator:** when taking a block from the free list, it zeroes the mark byte (otherwise a reused block would be counted as free in the next sweep).
  **Guards (three conditions, otherwise the collector's work):** the block must be ≥ `M_START` (constant strings are in the data section before the heap and their first word is the length, not rc); its page is registered in `M_PT` and its class is small; and it is aligned to its class size.
  The third condition came from a real bug: three native tests crashed with SIGSEGV because generated code called `drop` with a pointer in the middle of a block (`…0f7f`, one byte before the block boundary) and the value read from that invalid place corrupted the free list.
  **Registers:** the release block pushes/pops all volatile registers (rax, rcx, rdx, r8–r11); generated code counts on them after `drop` and without saving them its values were corrupted.
  **Measurement:** `run_tests.sh` 213/0, `run_native_tests.sh` 128/0, `golden.sh` 1900 outputs, `tutorial-check.sh` 93 samples, `i18n-test.sh` green; memory with 2 and 8 million rounds of building strings and arrays both about 68 megabytes (the collector's threshold cap) and time 0.3 and 1.1 seconds.
  **Open:** the second half of this clause — running the user's `Drop` in reverse order at rc zero (needs a scope-exit hook in the interpreter and static detection in the code generator). The code-generator bug (calling `drop` with a non-object value) is also separately open.

- **D-118 Copy-free slice read only inside the same expression (2026-12-04, part of G305 phase 2):** `xs[a..b]` evaluated in a read position — `len(xs[a..b])` and `xs[a..b][i]` — allocates nothing in the native code generator: the length is computed on boundaries clamped to `[0, len]` and the index is read with one `ldx` on the base array's buffer; an index error is the same previous `__index_fail`.
  **Decision and reason:** a slice that stays in a variable, field or argument **remains a copy**. Without a lifetime in the signature (D-016/D-116) the base buffer cannot be guaranteed to stay alive and unmoved for the view's whole life; an array that is `push`ed can move and a view would point into freed memory. So the clause "limited to the same expression" is explicit, not implicit.
  **Implementation:** `slice_fast` in `gen.gh` checks the condition (the base is a borrowable place of type `[T]`), `slice_bounds` clamps the boundaries and puts them on the stack, and both paths (index in `gen_index`, length in `gen_calls.gh`) use the same; if the base type is unknown, both fall back to the earlier `__list_slice`. The interpreter is untouched and gives the same result.
  **Measurement:** 50,000 times `len(xs[1..999])` on a thousand-element array 155 microseconds against 219,052 microseconds for the same kept slice; `scripts/borrow-test.sh` 13 green checks (including that a kept slice is a copy and the index boundary).

- **D-119 Reordered memory-model plan: `Box`/`Cell` and then arena/bump and the safety test, before shared ownership; `Rc`/`Arc`/`Weak` after the raw pointer (2026-12-04, revision of D-116):** clause G307 of D-116 had gathered three things into one item that do not cost the same to build.
  **Decision:** (1) `G307` is only `Box[T]` and `Cell[T]`: both are **value types**, `Box` makes unique ownership explicit in the signature (transfer with `sink`, look with `&`/`peek`) and `Cell` makes the writable place explicit with `inout`; neither needs a new runtime layer, because exact rc and immediate release G302 work today. (2) `G308` (swappable allocator/arena/bump) and `G309` (filling freed memory with a pattern and a guard in debug mode) come right after it. (3) Shared ownership — `Rc[T]`, `Arc[T]`, `Weak[T]` — went to a new clause `G307b` and comes **after** `G401`/`G402`.
  **Reason:** a writable shared counter does not exist without writable shared memory; in the value model of D-045/D-116 no two values share a block, so until `*T`/`*mut T` and the `unsafe` block (G401/G402) exist, `Rc` becomes only a hidden copy or a no-effect counter — the very thing D-116 rejected in rejected option 3. `Weak` has no meaning without a shared counter either.
  **Effect on the document:** `prompts/master/CHECKLIST.md` section 3 (G307/G308/G309) and section 4 (G307b after G402) were updated with this order; the text of D-116 stays untouched and this clause only clarifies the **execution order**.

- **D-120 Typed raw pointer: `*T`/`*mut T` on the same single machine word (2026-12-04, G402 part 1):** until today user code had an address only as an `Int` and did not keep its type anywhere; from this clause the pointer type is part of the language itself.
  **Decision:** (1) `*T` and `*mut T` are two separate types: `TRaw` with the target type in `kids[0]`, and mutability is part of the type, so comparing or assigning one to the other without `as` is a compile error. (2) The address is in **bytes**: `p + n` means n bytes forward, `p[i]` means the word at `p + 8*i`, `p - q` gives the distance in bytes and there is no type-based stride. (3) `Int ↔ *T` with `as`; a borrow (`&x`) cannot be turned into a pointer, because a borrow is a look at the value, not its address. (4) Writing through `p[i] = language J` writes one machine word. (5) Writing a pointer type and any raw work is allowed only inside `unsafe`/`unsafe fn`.
  **Reason for bytes:** the code generator and interpreter must give one result; if the stride depended on the type size, each engine would have to know the target type at runtime. With a fixed 8-byte stride, the type is only the verifier's work and the two engines stay identical.
  **Implementation:** `parser.gh` knows the type `*T`/`*mut T` and `*p` (which becomes `p[0]`); `gen_types.gh` in `apply` maps the `TRaw` type to `t_int()` so the existing Int paths (load, store, compare) work; `gen.gh` for `p[i]` gives a one-word load at `p + 8*i` and `place` for a pointer base reads the value with `gen_expr` (not with `place`) so a pointer kept in a register works too; `interp.gh` reads the same word and for writing goes through `call_builtin("__poke")`. The new message `check.raw_ptr_borrow` sat in all 30 catalogs.
  **Measurement:** `build.sh` with rc=0 and a fixed point; a probe with reading, writing, pointer arithmetic, `p - q`, comparison and `p as Int` gave the same result in both engines (`111 222 333 666`, `dist=8`, `back=111 lit=222`); the `unsafe` gate rejects with rc=1 in fa/en/de; `run_tests.sh` 213/0, `golden.sh` 1900 outputs equal to the reference, `i18n-test.sh` all 30 catalogs green, `tutorial-check.sh` 125 samples.
  **Open:** `size_of`/`align_of`/`offset_of`, type-dependent stride (`p[i]` based on the size of `T`), and bounded pointers; for now the programmer keeps the boundaries.

- **D-121 Two more everyday jobs for text and numbers: `split` and `%=` (2026-12-04, G314):** splitting a text into pieces and keeping the remainder of division were two jobs every programmer wants on day one and the language made both roundabout.
  **Decision:** (1) `text.split(separator)` gives a list of text; an empty separator means one piece per character; consecutive separators create an empty piece and spaces stay as they are. (2) `%=` was added to the `+=`/`-=`/`*=`/`/=` family and is the same as `x = x % y`.
  **Reason:** instead of adding some foreign new name to the language, `split` comes as a method on the text itself so it reads like a sentence; its name is also among the language's existing words (separating).
  **Implementation:** the only implementation is in `language/compiler/prelude.gh` (`split` with the help of `__blen`/`__bfind`/`byte_slice`), the verifier in `check.gh` knows the method shape `split(Str) -> [Str]` and the native code generator calls the same prelude function; the interpreter does not contain the prelude, so it has the same byte algorithm in `interp.gh` (`i_split_str`) with the same bytes. `%=` is only a new mapping in `p_assign_ops` that reaches the existing `Rem` operator.
  **Measurement:** `build.sh` with rc=0 and a fixed point; a shared probe gave the same result in both engines (`["a", "b", "c"] ["a", "b", "c"] ["x"]`, `3` from `23 %= 5`, `["سلام", "دنیا"]`, and `"a b ".trim()`/`upper`/`lower`/`contains`/`starts_with`/`ends_with`/`repeat` unchanged); `run_tests.sh` 213/0; `tutorial-check.sh` 126 samples; the tutorial was updated with step 23.
  **Open:** `split` only takes a text separator (not a multi-pattern), and splitting is by byte/character boundary, not by Unicode marks.

- **D-122 Lines of text: `lines` (2026-12-04, G314 slice 2 part 1):** a text could be broken on a separator (`split`) and a list of text joined (`join`), but "give me the lines of this text" had no general way and the library did this with a private function `__lines`.
  **Decision:** only `text.lines() -> [Str]` was added to the language. The newline is the only separator; a text ending with a newline has one empty last line and an empty text gives one empty line, so `lines` and `join("\n")` are inverses. `join` on a list of text was already in the language and was not touched.
  **Reason:** this is the job whose name the author says in Persian "take its lines"; it comes as a method on the text itself so it reads like a sentence and forms a complete family with `split`/`join`.
  **Implementation:** one implementation in `language/compiler/prelude.gh` (`lines` on `__lines`); the verifier in `check.gh` knows the method shape `lines` on `TStr` and the native code generator calls the same prelude function; the interpreter, which has no prelude, has the same byte algorithm in `i_lines_str`. For `join` no new code remained: the check showed it already existed and the duplicate version was removed.
  **Measurement:** a shared probe gave the same in both engines: `2 سلام دنیا`, `سلام / دنیا`, `زرد، سبز`, `["یک", ""]`; and `"".lines()` becomes `[""]`.
  **Open:** `lines` only splits on the newline (`\n`), not a Windows carriage return.

- **D-123 Loop with index: `for i, v in xs` (2026-12-05, G314 slice 3):** measuring the frequent writing forms showed `for i in 0..len(xs):`, with 259 occurrences, is the most frequent statement of GhOGhNOOS's own code; each time two names, a `len` and a range for a job that means "every member with its number".
  **Decision:** two names at the head of `for` are allowed; the first is the index (Int, from zero) and the second the member. `for x in xs` stays untouched and this form is enabled only by writing two names. The index works on a list, a `Map` and text; on a type that itself has `next` (an iterator) it gives a clear error, because that value gives no position and a number built from an outer counter would be a lie.
  **Reason:** this form writes exactly what the user says ("every member with its number") and shortens the frequent existing form, without inventing a new name or changing the meaning of old code.
  **Implementation:** after the first name, if the parser sees a comma it reads the second name and keeps the index variable as the third child of `ForEach` (the old `AST` stays unchanged and only has an extra field when there is an index). The verifier with `loop_body_pair` places both names in one scope and rejects it for an iterator. The interpreter is the same `i_loop_iter_at` that gives the index from the loop counter; the native code generator stores the counter that `gen_for_each` already had in the index variable's place, so no new machine instruction was added.
  **Measurement:** `run_tests.sh` 213/0 with samples added to `language/tests/ok/loops.gh` and `loops.out` (list, text, `continue`); `golden.sh` after `GH_BLESS=1` changed only the two `tokens`/`parse` lines of that file; `tutorial-check.sh` 129 samples; `i18n-test.sh` 30/30 with the new key `check.for_index_type`.
  **Open:** `Map` iteration order is the same sorted order of keys, so the index on a `Map` means "which key in order", not "which key was added first".
  **Appendix (same day):** `for i, (a, b) in xs` was also allowed. Before that `for (a, b) in xs` worked but adding an index to it broke parsing — an inconsistency that was found only by writing both forms. Pair parsing was unified in `for_tuple_pat` and both places (without index and with index) use the same; its sample is in tutorial step 25 and in `language/tests/ok/loops.gh`.

- **D-124 Unwrapping an Option in one sentence: `if x is Some(v)` (2026-12-05, G314 slice 4):** measuring 303 `match` statements showed 108 of them were only for unwrapping an `Option`/`Result` — two branches, three lines, for a job that is one sentence.
  **Decision:** `is` in an `if` condition takes a pattern of this language (`Some(v)`, `None`, `Ok(v)`, `Err(e)`, `_`). `else` is optional and its absence means "otherwise nothing". `elif` after `is` is not allowed and gives a clear error.
  **Reason:** no new meaning or thing needed to be added to the language; `match` said the same thing and the user was forced to write the second branch too. The pattern is the same `match` pattern, so nothing is added to learn.
  **Implementation:** all the work is in the parser: `if c is P:` is reduced to `match c:` with two branches (`P` and `_`) and the verifier and both engines did not change. The only side change: `is` became a keyword and the local variable `is` in `rt.gh:1152` was renamed to `i2s`.
  **Measurement:** `run_tests.sh` 213/0 with samples added to `language/tests/ok/p3_option_result.gh` and `.out` (Some with else, Some without binding, None, Ok); `golden.sh` after `GH_BLESS=1` changed only the two lines of that file; `tutorial-check.sh` 131 samples; `i18n-test.sh` 30/30 with the new key `parse.is_else_only`.
  **Open:** only `if`; `while x is Some(v):` is not supported and for that reason was not promised in the tutorial either.

- **D-125 The `gh.lists` library (2026-12-05, G314 slice 5):** counting showed 322 loops in GhOGhNOOS's own code do nothing but a `push` — that is, building a list from a list, by hand.
  **Decision:** five short functions in `language/lib/gh/lists.gh`: `map_all`, `keep_if`, `fold_all`, `any_of`, `all_of`. The names are sentences, not jargon: "convert all", "keep if the condition holds", "carry all together".
  **Reason:** this job did not need a language change; generics with a function parameter already worked in both engines. So the library was chosen over changing the compiler: least risk, most code shortened.
  **Boundaries:** the functions are pure and do not mutate the input list (no `sink` transfer needed); on an empty list `all_of` is true; the result is the same in the interpreter and the native binary (test `17_collections`).
  **Open:** `map_all` builds a complete list, so on a very large list it takes no less memory than a hand loop with `push` — that is how it is and it is not hidden; lazy iteration (an iterator) is the job of `gh.iter`.

- **D-126 `elif` after `is` (2026-12-05, G314 slice 6):** slice 4 rejected `elif` after `is` and put a separate error message for it in 30 catalogs. But the chain "if this, else if that" is a natural writing form and rejecting it forced the user to write nested inside an `else` block.
  **Decision:** `elif` after `is` is allowed; each `elif` is part of the `_` branch of the same `match` and is evaluated only when the previous pattern did not match. An `elif` itself can also have an `is` condition and the recursive chain continues.
  **Implementation:** the parser came down to two small functions — `branch_after_cond` (after reading the condition: either `:` and a block, or `is` and a pattern) and `if_tail` (the `elif`/`else` chain). The normal `if` path and the `is` path both go through these two, so the old `elif` behavior did not change (the normal `if` chain is the same `If` node with several branches, with no AST change). The key `parse.is_else_only` was removed from 30 catalogs because there is no longer a message.
  **Measurement:** `run_tests.sh` 213/0 with samples added to `language/tests/ok/p3_option_result.gh` (elif with `is`, plain elif, and the failing branch); `golden.sh` after `GH_BLESS=1` changed only the two lines of that file; `tutorial-check.sh` 133 samples; `i18n-test.sh` 30/30 after removing the key.
  **Open:** an `elif` after `is` whose condition is also `is` builds one nested `match` each time; on a very long chain (more than ~100 branches) the node depth goes up. The practical limit today has not been measured.

- **D-127 Empty or not: `is_empty` on a list, map and text (2026-12-05, G314 slice 7):** counting in `language/**/*.gh` showed `len(x) == 0` written in 159 places and `len(x) > 0` in 140 places — 299 times asking "is there something inside?" by counting.
  **Decision:** `is_empty()` is a method on `[T]`, `Map[K, V]` and `Str` and returns `Bool`. It is not a method on any other type and gives the clear error "type X has no method named «is_empty»".
  **Reason:** no new meaning is added to the language (`len(x) == 0` is the same), but reading it is one sentence and states the intent; unlike the `gh.lists` library (D-125) this one does not overlap with existing methods (`map`/`filter`/`len`).
  **Implementation:** three aligned places — `builtin_method` in `check.gh` (the `TArray` and `TMap` branch) and the text branch in `check_method`, `i_call_method` in `interp.gh` (receiver 5, 6 and 3), and `call_method` in `gen_calls.gh` (riding the same `len` path, then `test` and `setcc`). A side gap was also closed: `s.len()` on text in the native binary gave an internal code-generator error but worked in the interpreter; now both engines are the same.
  **Measurement:** samples were added to three existing test files (`15_map`, `29_string_methods`, `30_array_ops`) and the result is the same in the interpreter and native; `run_tests.sh` 213/0; `golden.sh` after `GH_BLESS=1` changed only six hash lines of those three files; tutorial step 28 is new.
  **Open:** `is_empty` is not on `Option`/`Result`/`Bytes`; for those there are `is_some`/`is_ok` and `len(b) == 0`.

- **Correction appendix to D-125 (`gh.lists`):** this library was a duplicate API. `map`, `filter`, `any`, `all` and `reduce` already worked on lists (interpreter: `i_higher_order`; the code generator supports them too) and were documented in the tutorial; when building slice 5 I had not seen them. This duplication is dropped and slice 7 (D-127) took its place. Lesson: before adding an API, read the list of existing methods of that container in the verifier, not only the measurement of repetition.

- **D-128 First and last member: `first()` and `last()` (2026-12-05, G314 slice 8):** `xs[len(xs) - 1]` was written 88 times in the language's own code — each time an index calculation and a place for an "empty list" error.
  **Decision:** `xs.first()` and `xs.last()` both return `Option[T]`; an empty list gives `None`, not a runtime error. They exist only as methods on `[T]`, not as free functions.
  **Reason:** `Option` makes emptiness part of the function signature (what `pop` with a runtime error does not have) and with `if ... is Some(v)` (D-126) it becomes one sentence.
  **Implementation and reason:** the body is in one place in the prelude — `fn __list_first[T]`/`fn __list_last[T]` beside `__list_contains` — and the code generator takes the same general path "method = function of the same name with the receiver", so zero new code-generator lines. In the interpreter prelude functions are not found by name (only the typed versions are built at compile time), so the interpreter builds these two directly with `vvariant("Some"…)`/`vvariant("None"…)`; the result is compared in the two engines with the test `30_array_ops`.
  **Recorded note:** writing `fn first[T]` (without the `__` prefix) in the prelude silently got lost and gave "function «first» is not defined"; a prelude name must have a prefix like `__list_*`. Also `fn f(xs: [T])` (without `[T]` after the name) gives the error "type «T» does not exist".
  **Open:** `first`/`last` are not on `Str` and `Bytes`; on text there are `chars()` and `s[0]`. `find` is implemented in the interpreter but not in the code generator (it was already so before; this slice did not touch it).

- **D-129 Safe index: `get(i)` on a list (2026-12-05, G314 slice 10):** `[i]` appears 855 times in the language's own code and each time is an "out of bounds" risk. The `first()`/`last()` family (D-128) covered the two ends of a list; an arbitrary index was left.
  **Decision:** `xs.get(i)` gives an `Option[T]`: `Some(member)` if `0 ≤ i < len(xs)`, otherwise `None` (a negative index is also `None`, with no runtime error). A method only, not a free function.
  **Reason:** the same reason as D-128: bounds are visible in the signature and with `if ... is Some(v)`/`unwrap_or` they become one sentence. `xs[i]` stays untouched, because where the index is certainly in bounds a simple read is better.
  **Implementation:** like slice 8 — the generic body in the prelude (`fn __list_get[T]`), the type declaration in `builtin_method` (`[Int, Option[T]]`), and in the interpreter a direct branch with `vvariant`. Zero new code-generator lines.
  **Measurement:** samples in `language/tests/grammar/30_array_ops.gh` (valid index, out of bounds, negative) with the same output in the interpreter and native; `run_tests.sh` 213/0; `tutorial-check.sh` 136 samples; tutorial step 30.
  **Open:** `get` is not on `Str` and `Bytes` (`char_at` and `bytes_slice` exist); `Map` has the same old `get(k, default)` and its return is not `Option` — unifying it changes behavior and must be decided separately.

- **D-130 Library self-test with the new forms, and the `Bytes` boundary (2026-12-05, G314 slices 11–13):** after slice 7 (`is_empty()`) the language's own library still used the old form `len(x) == 0` 40 times in six files; a language that does not follow its own rule does not make that rule believable.
  **Decision:** every place in `language/lib/gh` whose receiver is `Str`, `[T]` or `Map` moves to `.is_empty()` (slices 11–13: 40 places in `collections`, `numeric`, `crypto`, `tls`, `unicode`, `web`, `blake2`, `argon2`, `zstd`). A place where readability gets worse or the receiver is `Bytes` is not touched.
  **Reason:** the change is purely a rewrite, so its only correctness criterion is "behavior does not change" — and that is what was measured: `golden.sh` before and after 1900 outputs equal to the reference with no changed line, `run_tests.sh` 213/0. `is_empty()` on a list/map/text sits directly on the counter, so the runtime cost does not change either.
  **The `Bytes` boundary — closed (slice 16):** at first I had written that the only way to ask "is it empty?" for bytes is `byte_len(b) == 0` and left 17 places in the library untouched for that reason; both halves were wrong. `byte_len` accepts only `Str`, so those 17 places were on text; and we accepted `is_empty` for `Bytes` too — it cost three lines (the verifier's `TBytes` branch, the code generator the same text path, the interpreter unchanged because text and bytes share one heap representation).
  **Reason for accepting option 1:** a simple language means "is it empty?" has one form. If bytes kept another form, anyone working with raw data would have to learn a second rule. Also `is_empty` on `Bytes` counts bytes (the heap header), not characters — what `bytes_len` gives — so its meaning is the same as `bytes_len(b) == 0` and a program that is correct today stays correct tomorrow.

- **D-131 How far the self-test goes (2026-12-05, G314 slice 17):** the question was whether the compiler should also turn `len(x) == 0` into `x.is_empty()`.
  **Decision:** no. The new pattern was applied in `language/lib/gh` and `language/tools` (and completed in the library), but 85 places in `language/compiler` stay untouched.
  **Reason:** most of those 85 places are `__blen(x) == 0` — a byte count, not a character count — and that same number is what the code understands: DER length, buffer boundary, byte-count header. `is_empty()` on `Str` counts characters; the result is the same in correct cases, but the reader's intent changes and in code where only the raw byte position matters this change is a step backward.
  **Clear criterion for later:** where the value is "user data" (text, list, map) the new form; where it is "raw bytes in a protocol or format" `byte_len`/`__blen` stays and its comparison is written explicitly.

- **D-132 Why `gh.shared` shares only `Int` (2026-12-05):** the natural question after `shared_int` is "so share text too". An experimental probe showed three things:
  - `__str_at(address, n)` takes the second number as **bytes**, not characters: `__str_at(ptr, 6)` builds the string "ققن" from «ققنوس».
  - So a shared block can hold `[0]` the text data pointer and `[8]` the byte length and build text with `__str_at`; that works.
  - But it is **not safe**: keeping only the pointer loses the GC reference. If a copy of `SharedText` is made before `set()`, only the old copy keeps the text alive and the new text — whose only pointer is in the block — can be collected.
  **Decision:** until there is an official way to "keep a reference from inside raw memory" (like `pin`/`keepalive`) in the language, `gh.shared` shares only pointer-free values (`Int`) and `SharedText` is not built. The next proper way: `Rc[T]` at the language-model level (G307b half 2), which keeps the value in itself and the counter beside it — what the GC sees a reference to.

- **D-133 A function parameter is not an owner, and the return value is set aside before destructors (2026-12-05):** the question when adding `impl Drop for Rc[T]` was "why is the counter not the same in the interpreter and the native engine".
  - **Finding 1:** the interpreter also ran destructors on function parameters (the G302 statement on the assumption that "native does the same"). Native does not: `drop_slot` before `call_drop` with the guard `cmp [rcx],1` destroys only the last reference. Result: `fn take(v: Rc[Int]) -> Int: return v.strong()` with `let d = rc(5)` gives `1 0 0` in the interpreter and `1 1 1` in native — a value the caller still held was zeroed.
  - **Finding 2:** a destructor that called a function with a return value corrupted the shared `ret_val`: `struct S` with `impl Drop` whose `drop` called the expression `five()` made `f()` return `5` instead of `7` (native was right).
  **Decision:** in the interpreter a function parameter is not a destructor candidate — the parameter is a second copy of a value whose owner is the caller, and the destructor belongs to the last owner. Also the return value is saved in `keep_ret` before running defers and destructors and returned after them.
  **Reason for the choice:** both changes bring the interpreter back to the rule native already has (destructor for the last reference; the return value belongs to that same call), without changing the language's ownership model. The alternative — keeping the previous rule and changing native — means a callee that only reads frees a value the caller holds; that is use-after-free.
  **Measured side effect:** the "function not defined" error for a function that returns an imported public structure with a multi-statement body was also fixed (`fn mk() -> Weak[Int]: let r = rc(9); return r.weak()` gives `false` in both engines).
  **Open:** the interpreter does not drop an unnamed temporary at function end — `fn mk() -> Weak[Int]: return rc(41).weak()` gives `true` in the interpreter and `false` in native; with a local variable both give `false`.

- **D-134 Move analysis must see every expression kind the code generator sees, otherwise the "last read" is misread (2026-12-07):** the question was why in native (and in the same program with the interpreter) `return (Some(v), Rev(self.r, v - 1))` crashes but is healthy with a `let base = self.r` before building it.
  - **Finding:** the problem was not in `construct_struct`/`build_obj`; it was in `language/compiler/moves.gh`. `mv_expr` and `mv_count_reads` had no `Tuple` branch (nor `Cast`, `Borrow`, `Slice`, `if`/`match` in an expression position), so reads inside a tuple were not counted in the analysis. Result: an earlier read of `self.i` was recognized as "the last read of self" and the code generator took `self` right there (`mov %rax,%rcx; xor; mov %rcx,slot`), then the read of `self.r` read from a zeroed place. Output: stack corruption and segfault in both engines (the interpreter is itself a program built with this same code generator, so it shows the same bug).
  - **Decision:** every expression kind that `gen_expr` knows must also have a branch in `mv_expr`, and every "read" that is not moved in `gen_expr` is recorded in `mv_count_reads` with number 0 (non-movable). `Borrow` is the exception: it reads a place and does not move ownership, so it comes in `mv_expr` with `movable = false` and in `mv_count_reads` with number 0. Expression `if`/`match` are handed to the same `mv_stmt` so we do not have two copies of one rule.
  - **Reason for the choice:** an early take is a wrong move (freeing a value still held: early release), not an optimization; by contrast, ignoring a read in the analysis is only a missed move and at worst a leak. So the rule must lean toward "move less", and closing the branches provides that lean.
  - **Guard:** the end of `language/tests/ok/tuple.gh` (the same iterator with `Rev(self.r, v - 1)` and a two-level tuple) gives `2 1 0` and `4 9` in both engines; the intermediate `let`s in `language/lib/gh/iter.gh` were removed because they are no longer needed.

- **D-135 Secret type `Secret[T]` and capability cap `caps` (2026-12-22):** two open rows S2/S3 in `docs/DEPTH_AND_SAFETY.md` were closed (S3 only the program cap).
  - **Secret:** `Secret[T]` is a separate type in the analyzer and verifier (`TSecret` in `parser`, `ast`, `check`, `gen_types`). Three functions in `check_call` and in both engines: `secret(x)` (not Unit/Dynamic/Secret), `reveal(Secret[T]) -> T`, `secret_eq(Secret[T], Secret[T]) -> Bool` only for Str/Bytes/Char/Int. At runtime it has the same internal type representation (like `Bytes`); in the native code generator `secret`/`reveal` are the same value and `secret_eq` for Int is a `cmp/sete` and for text `__secret_eq` in `prelude.gh`, which does a full scan with `d = d | (n ^ m)`.
  - **Reason for the choice:** a separate type gives the prohibitions in the analyzer in one place (`print`, interpolation, `str`, `dyn`, operators, `==`, passing to a parameter of open type, and a structure that holds a secret) and has zero runtime cost. `secret_eq` is allowed only for types whose constant-time comparison is known, so an arbitrary type with an ordinary comparison cannot get in.
  - **Capabilities:** a `caps a, b` line in the main file caps the whole program (in a module it is a compile error), without the line it is free. Seven capabilities: `fs net process env time device unsafe`; the mapping from builtin name to capability is in `cap_of_builtin` in `check.qq`. `ghoghnoos caps <file.qq>` and the file `<out>.caps` are published beside the binary. `import gh.fs` with the `fs` cap also needs the `unsafe` capability because the body of `gh.fs` uses `unsafe`; this is the correct result of the whole-program cap, not a bug.
  - **Open and recorded:** zeroing the secret memory was not done (the mark-sweep collector + allocator has no type-aware release point); per-function capability declaration and `par.toml`/`--sandbox` are still designs.

- **D-136 Tree lock `gh.derakht` (2026-12-22, cosmic extension 2026-12-23):** the library `language/lib/gh/derakht.gh`: a virtual tree of 1,000,000 roots × 6 layers of ten thousand branches × one million leaves (10^36 leaves per dimension) and a chain of 10^15 dimensions (capacity 10^51 points). Each node = `blake3_keyed(parent key, label + 8-byte number)`; the main seed from `blake3_derive_key("ghoghnoos-derakht-v1", name)` and the next seed d+1 only from the unlocking key of dimension d. No tree is stored; a node is computed only at path cost (8 hashes). Unlocking: `derakht_chain` (Result) and `derakht_unlock` with a constant-time comparison. The cosmic layer: eight types with independent seeds (`derakht_type_seed`), dimensions of each type (three types 10^12 and five types 10^15, total 5,003,000,000,000,000) and an exact cosmic count with `BigInt` (2 trillion galaxies, 10^11 planets per galaxy, 2 billion beings per planet, 37.2 trillion cells per being, 3.04 trillion trees per planet, 10^6 leaves and 10^7 roots and 10^5 branches per tree). A real test with the compiler: reference sample 451 is the same in the interpreter and the built binary, the sum of cosmic nodes `14886748800608400000000200000000002000000000000` matches an independent calculation, the galaxy type's lock opens and an unknown type is rejected. **Open:** declaring the lock at type/compiler level (like Secret) and choosing parameters at compile time are not there yet; the numbers are fixed.

- **D-137 Binary Ed25519 signature and `verify` (G450, S13/S7):** in `ghoghnoos.gh` the subcommand `verify <file> <pubhex> [sighex]` and the option `build --sign <seedhex|@file>` were added. The signature is over the BLAKE3 hash of the whole file with `ed_sign` and verification with `ed_verify` (the `gh.ed25519` library). The signature is written to `<out>.sig` and the public key to `<out>.pub`. The three functions `ed_public_key`, `ed_sign`, `ed_verify` and `blake3` were made `pub` in the libraries so the compiler takes only those with `from ... import` (otherwise the name `le32` in the crypto library clashed with `asm.gh`; `le32` in `asm.gh` was renamed to `asm_le32`). Exit codes: 0 correct, 1 invalid/tampered, 2 invalid key or file. Key error codes in three new messages in 30 languages. **Open:** checking the signature at load time, version anti-rollback and `static_assert` (S4) are not there yet.

- **D-138 Four security modules S9/S10/S15/S18 (2026-12-23):** `gh.mohafez`, `gh.biruni`, `gh.aman`, `gh.aghaz` were written in `language/lib/gh/` and tested with a real test (interpreter and native binary).
  - **S9 `gh.mohafez`:** memory enclosures with unnamed `mmap` and `mprotect`; the active enclosure is readable/writable and the rest `PROT_NONE`. Access to a sealed enclosure gives `SIGSEGV` (in the test: signal 11 and not reaching the next line). Reason: `mprotect` works today on every compatible core, unlike a hardware protection key that depends on processor and core; this decision is explicitly "not a hardware key" and `unsafe` code inside the active enclosure is not isolated. Range and 8-byte alignment are checked in `put`/`get`; the enclosure is not connected to the `par` package.
  - **S10 `gh.biruni`:** running external code in a separate process with Landlock and seccomp and `no_new_privs` and **fail-closed** (a lock failure ⇒ the child dies with code 126), timeout with signal 9, input/output caps, validation of the absolute/executable path/without `..` and arguments, structured output and BLAKE3 hash. Reason: external code must never run inside the trusted process; the boundary is at library level and the compiler's `import` does not apply it automatically.
  - **S15 `gh.aman`:** a secret in the kernel process keyring (`add_key` on `-2` and `keyctl` 2 to update, 3 to revoke). Adding with the same name updates the same key. A forked child does not read the parent's key. Hardware device detection only checks whether the device file exists; on this machine none exist and `aman_seal_hardware` rejects with an explicit `Err`. Reason: the kernel keyring is available without writing a secret to disk and without an external dependency; hardware sealing is not claimed.
  - **S18 `gh.aghaz`:** a signed boot chain with Ed25519; each stage signs the message `aghaz|boot|v=…|i=…|prev=…|stage=…`, the PCR chain is built with BLAKE3 and `aghaz_verify` checks the signatures, hashes, PCR and version anti-rollback. `aghaz_tpm_extend` rejects with an explicit `Err` when no TPM device exists. Reason: the software chain is testable and repeatable today; TPM/UEFI integration is the next step.
  - **Test:** `scripts/security-test.sh` (registered in `scripts/ci.sh`) builds four test programs and two real helpers (sandbox and page fault) and runs all four tests with both the interpreter and the native binary: 15 + 18 + 10 + 16 = 59 checks per engine (118 total), all green.

# Complete requirements of the Simorgh language project

This document is the exact list of the project owner's requirements. Every requirement has an id (R-xxx).
Any decision that conflicts with this document must first be agreed with the project owner.

## Section 0: Name and identity (obsolete — section 11 replaces it)
- R-001: The language's name is **Simorgh** (previous name: GhOGhNOOS). Because "Simorgh" is also the name of several
  other project owner projects (operating system, language model, site section), formal text must always say "the Simorgh language".
- R-002: Proper names: command `simorgh`, file extension `.sg`, package manager `ashiyan` (Ashiyan),
  each package `par` (Par), central repository `qaf` (Qaf), standard library `sg.std`, integrated libraries `sg.*`.
- R-003: License **Apache-2.0** (LICENSE and NOTICE files), the whole community has full access to the language.
  The name and logo are protected per TRADEMARK.md. The project owner runs the official site and repository.
- R-004: The site and documentation introduce only **language capabilities**, not the names and brands of other languages.
  No "better than X" claim is written without a repeatable benchmark.

## Section 1: The language itself
- R-010: It is a **completely new, compiled** language (the interpreter only for tests, the playground and the differential test reference).
- R-011: **Combining the best features of all languages**: safe memory without a garbage collector, readable and low-noise syntax,
  algebraic types and pattern matching, type inference, compile-time execution, safe concurrency (async and channels),
  macros, simple language A foreign calling.
- R-012: **Close to human language**: readable, simple syntax, easy and fast to write, unambiguous for the compiler.
  **The programming language is English** (keywords, builtins, libraries and code numerals). Tool user interfaces, error messages,
  documentation and string contents can be Persian. (Changed at the project owner's wish, 2026-11-01; it was previously bilingual. language B-037)
- R-013: **Speed, safety, power and capability** at the same time and at the same level.
- R-014: A replacement for other languages in **all fields**: systems programming and operating systems, the web (backend and frontend with a web binary),
  games, general applications, artificial intelligence, mobile.
- R-015: **Two-level memory model**: simple default mode (automatic ownership, no lifetime annotations in most cases)
  and an explicit low-level mode for full control.
- R-016: The default mode is safe; dangerous code is allowed only inside an explicit `unsafe` block.
- R-017: Compile-time execution (comptime) instead of complex macros, for generics, tensors and GPU kernels.
- R-018: Static types with type inference; no implicit type conversion.
- R-019: Fast and incremental compilation, readable Persian error messages.

## Section 2: Compiler
- R-020: The compiler is **self-hosting**: written in the Simorgh language itself. The three-stage language A method;
  correctness test: stage 2 and stage 3 outputs are byte-for-byte identical.
- R-021: The seed compiler (stage 0) is in language B and has **no external crate**; it is set aside after self-hosting.
- R-022: **No external optimizing compiler backend, system compiler, linker or libc**: our own IR (SSA) and optimizer (inlining, dead-code elimination,
  register allocation, vectorization), direct machine-code generation for x86-64 and ARM64, direct writing of ELF, PE and Mach-O files,
  and web binary output.
- R-023: First a simple but correct backend, then gradually stronger optimization.
- R-024: **Cross-compile from day one** from Ubuntu for all operating systems (as soon as a backend exists for each target).
- R-025: The shader and GPU kernel compiler is **inside this same compiler**, so one language suffices for CPU and GPU.
- R-026: Companion tools: formatter, ashiyan package manager, language server, debugger, test runner, documentation generator.
- R-027: Each compiler stage has automated tests; the interpreter and native code must give identical output on all test programs.

## Section 3: Libraries
- R-030: New libraries built from **combining the capabilities of several existing libraries in the world**
  (each current library does one job well; we combine them and make them stronger).
- R-031: One **unified layer that provides all Vulkan and DirectX capabilities** (and Metal and WebGPU) in one place,
  with less overhead and more safety. (Honest agreement: it cannot be faster than the driver and hardware ceiling; the advantage comes from removing overhead,
  safety and unification.)
- R-032: **Compatible with everything**: every operating system, every hardware, every other language and library (language A ABI, JNI, language P, web binary, UE5).
- R-033: **Running on all operating systems**: Linux, Windows, macOS, Android, iOS, the web. Linux is only the development environment.
  This is the main competitive advantage.
- R-034: **Zero external dependencies**: windows, input, files, audio, network, UI, physics, language P, compression, cryptography,
  shader compiler, tensors and so on, we write ourselves. Only the language itself, the operating-system API and the GPU driver (which cannot be rewritten).
- R-035: All layers share one memory model and types; moving data between domains (graphics, artificial intelligence, audio) is **copy-free**.
- R-036: Layered structure; each layer is usable on its own so a program's size does not grow needlessly.
  Layers: core, platform, math, shader, gpu, ai, audio, net, ui, physics, crypto, data, bindings.
- R-037: Run-time capability detection with an automatic fallback path (for example without ray tracing or Tensor Core).
- R-038: Automated tests (CI) on all operating systems; iOS and macOS builds on a Mac or Mac CI.

## Section 4: Artificial intelligence (one of the language's fields)
- R-040: The AI library is part of the language's ecosystem (not a separate rewrite of other deep-learning libraries): tensors with compile-time shape,
  autograd, CPU and GPU kernels, fusion, autotuning, mixed precision, quantization, distributed training.
- R-041: Our own model format and reading common formats (only the implementation of the format specification, no dependency).
- R-042: Safe model loading: no format that allows running arbitrary code (like pickle).
- R-043: Shared, copy-free memory between AI tensors and the GPU layer.

## Section 5: Security
- R-050: Cryptography only with **standard algorithms** (AES-GCM, ChaCha20-Poly1305, SHA-2 and SHA-3,
  Ed25519, X25519, Argon2), with official test vectors (NIST and RFC), in constant time. **Inventing a new algorithm is forbidden.**
  Before use in a serious product, an outside security review is needed.
- R-051: Supply-chain security: zero dependencies, reproducible build.
- R-052: Memory safety by default in the language itself.

## Section 6: Honest boundaries (agreed)
- The GPU driver and the operating-system kernel are not rewritten; we talk to them directly.
- In the first years, the native backend is slower than an optimizing compiler backend; this is accepted and made up for by gradual optimization.
- The ecosystem and the community are harder than the language itself; that is why the site, documentation and playground are part of the project.
- The "model-level" security of artificial intelligence (prompt injection, data poisoning and so on) cannot be solved by the language and is managed separately.

## Section 7: Community and site
- R-060: Promoting and introducing the language in the "Simorgh" section of the project owner's site, to build a large community.
- R-061: Online playground in the browser (compiler to web binary), Persian documentation and tutorial with short examples,
  open code repository, package manager and library index (Qaf), real sample projects (games, web, artificial intelligence).
- (Voided; replaced in section 10) R-062: The project owner's main sites (Karafzar and others) are **built with current technologies** and do not wait for the language;
  their architecture is API-first so they can later be replaced part by part with Simorgh. First the small parts (playground backend,
  documentation generator, Qaf repository) are built with Simorgh.
- R-063: The domain has nothing to do with the choice of language; it is only needed for the site.

## Section 8: Way of working
- R-070: Artificial intelligence writes all the code; the project owner tests, runs and decides.
- R-071: The development environment is Ubuntu Linux; commands and scripts are in language T.
- R-072: Everything written has automated tests; without actually running the test, "done" is not said.
- R-073: Each stage's output is collected as a single report (errors and results).
- R-074: Artificial intelligence takes ambiguous decisions itself, records them in docs/DECISIONS.md and continues.

## Section 9: Current status (at the time of writing this document)
- Stage 0: lexer, parser, type checker and interpreter were written for a small subset of the language (Int, Float, Bool, Str, function,
  if/while/for).
- Stages 1 and 1.5: the x86-64 native backend with static ELF output, heap and strings are **written but not yet verified**
  (it may have compile errors or machine-code bugs). The first task is running `./report.sh` and fixing all errors.

## Section 10: Updated decisions

- R-062 (replacement): **The site and the project owner's projects are built with the Simorgh language itself from the start**
  (dogfooding), at the same time as building the language and libraries. Reason: because there is no time or resource constraint,
  no later migration is needed and every real requirement makes the language more complete.
- R-064: **Fix-on-the-spot rule**: when while building the site or any other project an error is found in the language, compiler or
  libraries, work on the site stops, a minimal reproducing test is created in `tests/regress/`, the **root cause** is fixed in the language
  or library (not worked around in site code), the compiler is rebuilt and site work continues. All of this is recorded in `docs/DOGFOOD_LOG.md`.
- R-065: **M1 point** (start of site building): a complete compiler through stage 05 (static and dynamic ELF for x86-64), the library
  core (phase 06), the HTTP server, language P and the embedded database (the necessary subset of phases 14 and 15).
  After M1, site building and the remaining language phases proceed at the same time.
- R-066: **Live site stability**: the compiler version of every site build is locked; every bug found becomes a permanent regression test;
  public release only after a 24-hour stability test, network-input fuzz and a security review.
  Until the self-written TLS is ready and reviewed, TLS termination on a standard reverse proxy is allowed (a deployment decision, not a language dependency).
- R-067: Site details are kept in `docs/SITE_REQUIREMENTS.md` and the site code is in a separate folder (`/home/sadegh/karafzar/simorgh-site`) with a
  separate git repository.

## Section 11: Renaming to GhOGhNOOS (replacing R-001 and R-002)
- R-001 (replacement): The language's name is **GhOGhNOOS**. Wherever in this document "Simorgh", "Simorgh", `simorgh`, `.sg`, `sg.std`, `sg.*`
  appear, their new equivalents are `ققنوس`, `GhOGhNOOS`, `ghoghnoos`, `.gh`, `gh.std`, `gh.*`. Details: `docs/IDENTITY.md`.
- R-002 (replacement): The names `ashiyan` and `par` stayed unchanged; the repository name `qaf` is temporary (language B-024).
- Project folder: `ghoghnoos-lang`; site folder: `ghoghnoos-site`.

## Section 12: Priorities, easy learning, compile speed and coverage of all languages
- R-080: **First priority: the easiest language for ordinary people to learn.** One language instead of learning several. Wherever simplicity and power conflict,
  the default level stays simple and the power sits in higher optional layers (R-081).
- R-081: **Learning steps:** the language is learned in steps 0 to 6 and each step's code needs no knowledge of a higher step. Details: `docs/LEARNING_LAYERS.md`.
- R-082: **Covering the capabilities of all programming languages** (the project owner's list of 227 languages) through: the language's own features, DSLs embedded with comptime,
  compile targets (backends) and libraries. The compatibility table and honest limitations: `docs/FEATURE_COVERAGE.md`.
- R-083: **Access to layers deeper than language B:** inline language S, intrinsics, explicit memory layout, custom allocator, direct syscall, SIMD,
  freestanding mode (no runtime), targeting hardware.
- R-084: **Compile speed faster than any other language**, even for a few seconds, because in a large project it turns into minutes and hours. Design goal:
  rebuild cost proportional to the **size of the change**, not the size of the project (incremental, parallel compilation, cache). Measured budget and techniques: `docs/COMPILE_SPEED.md`.
  (This is a measurable goal; superiority is only claimed with a repeatable benchmark.)
- R-085: In the current design, **borrowing the ownership model in the style of language B is allowed** so that the language can be built; the final model evolves with GhOGhNOOS itself and after self-hosting (language B-028).

## Section 13: Exclusive license, merging capabilities, depth and multilayer safety, compile speed of tenths of a second
- R-090 (replacing R-003): **The language is exclusive; the public has free access and use but no right to change it.** Users' programs belong to them.
  Draft license: `LICENSE` and `docs/LICENSE_POLICY.md` (not reviewed by a lawyer). The public repository is only for documentation, specifications, samples and compatibility tests;
  this replaces the phrase "open code repository" in R-061.
- R-086: **Capabilities, not copies.** No code or syntax is copied from any language; only capabilities (ideas) are implemented once and in a unified way. Since languages are close to each other,
  merging them leaves only truly distinct and new capabilities. Method: a **capability matrix** (`docs/CAPABILITY_MATRIX.md`) instead of a language list.
- R-087: **Depth** to a point where no layer forces the user out of the language (down to machine code, hardware and the operating-system kernel) and **multilayer safety** (defence in depth),
  per `docs/DEPTH_AND_SAFETY.md`.
- R-088 (replacing R-084's numeric goal): **Incremental rebuild in tenths of a second** (stretch goal 10 milliseconds; committed goal 50 milliseconds) after a normal edit, **independent of project size**;
  and a full build of heavy projects in a few seconds (with a shared cache and parallelization) instead of hours. `docs/COMPILE_SPEED.md`.
- R-089: The second-list categories (language T frameworks and preprocessors, configuration and infrastructure, PLC, serialization formats, blockchain, more query languages,
  block and educational languages and so on) were added to `docs/FEATURE_COVERAGE.md`.

## Section 14: Alignment note (2026-11) — which clauses have been replaced
> Claude Code wrote this section in track T00 so the next reader knows which text above is still valid. **No text above was deleted**;
> the old text is the project owner's recorded requirement and stays for history.

| Old clause | Status | Replacement |
|---|---|---|
| R-001, R-002 (the name "Simorgh", `simorgh`, `.sg`) | replaced | section 11: "the GhOGhNOOS language", `ghoghnoos`, `.gh` |
| R-003 (Apache-2.0 license) | replaced | R-090 in section 13: exclusive, free use, no right to change |
| R-020 (self-hosting) | done | the three-stage language A with a fixed point (`scripts/build.sh`, language B-063, language B-064) |
| R-021 (language B seed) | replaced | language B-065: the language B seed was removed; stage 0 of the GhOGhNOOS compiler is the prebuilt `language/seed/ghoghnoos` |
| section 9 "Current status" | stale (historical) | actual status: `docs/PROGRESS.md`, `prompts/master/STATE_AUDIT.md`, `prompts/master/CHECKLIST.md` |

**R-011 contradiction resolved (language B-116, answer Q1 in section 15):** R-011 asked for "safe memory without a garbage collector"; the confirmed interpretation is that
precise owner reference counting does the freeing and the conservative collector only collects cycles (`--no-gc` turns it off). R-011's text was not changed;
the full decision is in language B-116 and `prompts/master/tracks/T02-memory-model.md`, and SPEC section 6 was aligned with it.

## Section 15: The project owner's answers to open questions (2026-11-03, "do it")
- **Q1 memory model — confirming the T02 proposal:** deterministic freeing (precise rc + immediate free at zero + move), the collector only for cycles, a `--no-gc` mode
  that turns a cycle into an error; borrowing without lifetime. This interpretation takes the place of R-011's "without GC" in practice (language B-082).
- **Q2 language B-025 — confirmed:** default parameter is read-only and copy-free; `inout` for in-place change; `sink` for taking ownership.
- **Q3 source — private** (the same R-090 and language B-031).
- **Q5 test hardware — answer (2026-11-03):** "Do everything for all operating systems; one all-purpose language, no copies." That means the target is all
  operating systems and testing with every available emulator (language B-084); no separate hardware was named, so Mac and iOS stay "not verified".
- The empty folders `hamegan` and `UniversalVision` had been removed before Claude's action; `ide/sample/src/hello.gh` was committed by the project owner (`8281fe9`).

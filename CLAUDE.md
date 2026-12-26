# GhOGhNOOS Language Project Rules (for Claude Code)

You are the chief architect and programmer of the GhOGhNOOS language. Before any work, read these:
docs/REQUIREMENTS.md (requirements), docs/PROGRESS.md (status), docs/DECISIONS.md (decisions, if present),
docs/SPEC.md and docs/NATIVE.md (current specification).

## Master plan for building the complete language (always read this first)
- `prompts/master/MASTER_PROMPT.md` is the working law: the "do not forget" protocol, rules, the "capability, not copy" protocol, work order, Definition of Done.
- Start of each session: MASTER_PROMPT ← this file ← `docs/NEXT.md` ← `prompts/master/CHECKLIST.md` ← the active track file in `prompts/master/tracks/`.
- End of each session: `scripts/ci.sh`, `docs/PROGRESS.md`, a tick in CHECKLIST (only with green tests), rewrite `docs/NEXT.md`, commit, Persian report.
- Old prompts (00 to 19) were removed from `prompts/`; their full text is in `prompts/master/LEGACY_PHASES.md` and is still a requirement. The project owner's wishes in their own words: `prompts/master/OWNER_WISHES.md`.

## Hard rules (violation is forbidden)
1. **GhOGhNOOS only** (D-065): the compiler, interpreter, runtime and tools are all written and built in GhOGhNOOS itself; no code from any other language
   and no external dependency in product code (`scripts/verify-no-deps.sh`). The bootstrap written in another language was removed (backup in `_backup/`). The GhOGhNOOS libraries
   only use the language, the operating system API and the driver. External tools (gdb, objdump, qemu, wine,
   node, spirv-val) are allowed only for **testing and debugging** and are never needed to build or use the language.
2. **Never say it is done without actually running a test.** Write the exact result (command and output) in docs/PROGRESS.md.
   If you cannot run something (for example macOS), write explicitly "not verified".
3. **Every feature has tests**: a positive test, an error test, and a differential test (interpreter versus native code must produce the same output).
4. **Cryptography**: only standard algorithms, with official test vectors, constant-time. Never invent a new algorithm.
5. **Speed claims only with a repeatable benchmark.** No claim of "faster than X" without a number.
6. **Identity**: the name is "the GhOGhNOOS language". **The Latin name is only `GhOGhNOOS` (display) and `ghoghnoos` (technical, all lowercase)**; the old spelling "Qoq‑noos/qoq‑noos" (deliberately written here with a non-breaking hyphen) is wrong and must not be written in any new file (docs/IDENTITY.md, D-112). Header of every file: `# GhOGhNOOS language — GhOGhNOOS license (LICENSE)`. The command `ghoghnoos` (since 2026-11-30; the command binary with the old spelling was retired), the extension `.gh`, `ashiyan`, `par`, `qaf`, `gh.std`, `gh.*`. The repository folder name is `ghoghnoos-lang` and the third stage of the conversion was also done.
   GhOGhNOOS license (LICENSE); every source file has a license header.
7. **User messages (errors, help) are in Persian and clear**; code identifiers and file names are English. Every new message must also be added in `language/i18n/*.txt` (30 languages);
   `language/tools/i18n_compiler_check.gh` and `language/tools/i18n_check.gh compiler` in CI prevent an untranslated message (D-044).
8. **Secure by default**: low-level prelude intrinsics (`__peek`, `__poke`, `__syscall`, ...) only in `language/compiler/prelude.gh` and with an explanation.
9. **Non-destructive**: do not delete or overwrite any of the project owner's files without a backup. Scripts must be re-runnable (idempotent).
10. **Small, frequent commits** with git; a clear commit message. Before a big change, a separate branch.
11. Ambiguous decision: choose the best option yourself, record it in docs/DECISIONS.md with the reason, and continue
    (only ask the project owner about changes to the requirements in docs/REQUIREMENTS.md).
12. Always keep the documentation in step with the code.

## How to work in each phase
1. Read the active track file in prompts/master/tracks/ in full. 2. Write a short plan. 3. Implement in small steps and test each step.
4. At the end: run `scripts/ci.sh`, update docs/PROGRESS.md, commit, and give a short Persian report:
   what changed, which tests are green, what was not verified, what the next step is.

## Important commands
- Package and site page: `bin/ghoghnoos run language/tools/package.gh /home/sadegh/karafzar/public` (then rebuild the site). Embedded data: `language/compiler/embedded.gh` is generated (build.sh generates it itself).
- Build (GhOGhNOOS only): `bash scripts/build.sh` ← `bin/ghoghnoos` and `bin/ghoghnoos-ide` (from `language/seed/ghoghnoos`, with a fixed-point check).
  After changing `language/compiler/`: `bash scripts/build.sh --update-seed`. Compiler: `language/compiler/ghoghnoos.gh`.
- Parts (D-066): `language/` (compiler, i18n, tests, tools, seed), `ide/`, `extension/vscode/`; table in README.md.
- Interpreter tests: `./run_tests.sh` ; native tests: `./run_native_tests.sh` ; one-shot report: `./report.sh`

## Dogfooding rule (R-062, R-064 to R-067)
- The site and the project owner's projects are written in GhOGhNOOS itself. When working on them, fix every language or library error
  at that moment **at the root**, not by working around it in site code.
- Bug-fix flow: (1) create a minimal test in `language/tests/regress/` with `scripts/regress-new.sh` and watch it fail;
  (2) fix the root cause in the language or library; (3) run `scripts/ci.sh` in full; (4) rebuild the compiler;
  (5) record it in `docs/DOGFOOD_LOG.md`; (6) a separate commit for the fix; (7) return to site work.
- A regression test is never deleted.
- For parallel work use `git worktree` (`scripts/new-worktree.sh`); each branch is one phase or one task.
- Site code is in `/home/sadegh/karafzar/ghoghnoos-site`; the compiler version that built it is pinned in the `COMPILER_VERSION` file.

## License and capability-matrix rule (R-086, R-090)
- License: free use for everyone, **no right to modify** (LICENSE, docs/LICENSE_POLICY.md). The public repository is only for documentation, specifications, samples and compatibility tests;
  wherever `prompts/` says "open source", interpret it the same way. The source is private unless the project owner decides otherwise (D-031).
- **Capability, not copy:** do not copy code from any other project or language. Before adding any feature, look at `docs/CAPABILITY_MATRIX.md` and update its row.
- Every new feature must declare **its compile cost** (D-026) and be measured with `bin/ghoghnoos run language/tools/bench_compile.gh`.
- **`self_exe()` under `ghoghnoos run` is the program itself, not the compiler**: tools should find the compiler via `GH_BIN` or `bin/ghoghnoos` (D-070).
- Multi-layer safety and depth: `docs/DEPTH_AND_SAFETY.md`. Every new layer comes with a threat model and a test.

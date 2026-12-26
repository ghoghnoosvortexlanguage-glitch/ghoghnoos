> **Historical (T00, 2026-11-03):** self-hosting was done (language A-063 to language A-065). The paths in this document are old: `selfhost/*.gh` ← `language/compiler/*.gh`;
> `src/` (the language A seed) was removed (backup `_backup/2026-11-02-language A-removal/`); `tools/` ← `language/tools/`; `i18n/compiler/` ← `language/i18n/` (language A-066).

# Roadmap: a 30-language compiler, the capabilities of all languages, self-hosting and the VS Code extension in GhOGhNOOS

The project owner's wish (2026-11-01): "English programming language; only the compiler (environment and messages) in 30 world languages; the size and capabilities of VS Code;
the capabilities of all programming languages, without copying; in the end the compiler itself and the VS Code extension are built with GhOGhNOOS".

| # | Step | Status | Estimate |
|---|---|---|---|
| 1 | Environment interface in 30 languages, fonts for 12 writing systems | ✓ done | — |
| 2 | VS Code layout, sizes and main capabilities | ✓ done (`docs/IDE.md`) | — |
| 3 | VS Code extension built with the GhOGhNOOS program (`tools/vscode/build.gh`) | ✓ declaration part (grammar, snippets, icons, 30 languages) | — |
| 4 | Compiler messages in 30 languages: catalog `i18n/compiler/<code>.txt` with a message key, the `--lang` option and `GH_LANG`, machine output `--diag=language B` for the environment and LSP | ✓ done (language A-044) | — |
| 5 | Stage 03: struct, enum/match, arrays and Map, generic, module | in progress | a few weeks |
| 6 | LSP in GhOGhNOOS (`ghoghnoos lsp` over stdio): diagnostics, completion, hover, go to definition | after 5 | 1 to 2 weeks |
| 7 | backend for other languages / web binaries (stage 05) so the extension's LSP client is also built from GhOGhNOOS code (VS Code needs a JS client for LSP) | after 5 | 2 to 3 weeks |
| 8 | Self-hosting (stage 07): lexer → parser → checker → interp → codegen in GhOGhNOOS, each stage with a differential test against the language A seed | after 5 | 2 to 3 months |
| 9 | Moving the primitives of `src/plat` (font, PNG, X11) to `gh.ui` written in GhOGhNOOS | after 8 | a few weeks |

## "The capabilities of all languages, without copying"
Reference: `docs/CAPABILITY_MATRIX.md` (50 axes). Each capability once, designed by GhOGhNOOS itself, and tested; not the syntax or code of other languages.
Suggested order (each has its own phase): algebraic types and match, generic and trait, ownership without GC, async and channels, comptime,
standard library (strings, collections, files, network, language B), GPU and SIMD, Windows/macOS/ARM/web binary targets, database and typed queries,
a typed DSL for the web (language B/language P), configuration and building (`build.gh`).

## The project owner's wish (2026-11-02): the interpreter also in GhOGhNOOS itself
When the language is complete, the **interpreter** is also rewritten in GhOGhNOOS itself (next to the self-hosting compiler) so that building and running GhOGhNOOS no longer depends on any other
language (including the language A seed). Order: (1) completing the language and the native backend (memory reclamation, native system/graphics functions),
(2) lexer/parser/checker in GhOGhNOOS, (3) interpreter in GhOGhNOOS, (4) native backend in GhOGhNOOS, (5) language T: the GhOGhNOOS built with itself
gives the same output (three-stage test), (6) removing the language A seed from the build path. The starting step is ready: part of the native runtime
(`src/codegen/prelude.gh`) is already written in GhOGhNOOS itself.

## Self-hosting status (2026-11-02)
| Stage | File | Test | Status |
|---|---|---|---|
| 1. lexer | `selfhost/lexer.gh` | `scripts/selfhost-test.sh`: tokens and error message equal to the seed on all .gh files in the repository | ✓ |
| 2. parser | `selfhost/ast.gh`, `selfhost/parser.gh` | syntax tree (`ghoghnoos parse`, debug format) and error message on 197 files equal to the seed | ✓ |
| 3. type check + module + 30 languages | `selfhost/check.gh`, `loader.gh`, `report.gh`, `i18n.gh`, `builtins.gh` | `check` on 267 files (178 errors) in Persian, English and `--diag=lines` equal to the seed | ✓ |
| 4. interpreter | `selfhost/interp.gh`, `value.gh`, `builtin_calls.gh` (generated with `tools/gen_selfhost_builtins.gh`) | 59 programs (tests/ok, run-time errors, modules) in Persian and English equal to the seed | ✓ (native_gc is slow, below) |
| 5. native backend | `selfhost/asm.gh`, `elf.gh`, `rt.gh`, `moves.gh`, `gen_types.gh`, `gen.gh`, `gen_calls.gh` | the executable of every program (73 programs including the GhOGhNOOS environment, in Persian and English) byte-for-byte equal to the seed | ✓ |
| 6. language T | `scripts/build.sh` | seed build = its own build = next generation; the language A seed was removed and building is only with GhOGhNOOS (language A-065) | ✓ |
- Message translation: `selfhost/i18n.gh` reads the catalogs `i18n/compiler/<language>.txt` (next to the compiler source) and does the same template matching as
  the seed; the `--lang`, `GH_LANG` and `--diag=lines` options are like the seed.
- Seed behaviours that were kept exactly and should be reviewed later: trait and impl inside modules are not merged; the file-reading error message
  in the self-hosted compiler only separates "not found / is a folder".
- For this work two new builtins were added to the language: `is_alnum` (Unicode letter or digit) and `print_err` (writing to stderr).
- ~~Slowness of the self-hosted interpreter on programs with many changes~~ — fixed with precise reference counting (language A-062).

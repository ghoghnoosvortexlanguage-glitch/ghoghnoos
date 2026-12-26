# GhOGhNOOS

The GhOGhNOOS programming language is written and built **entirely in GhOGhNOOS itself**: lexer, parser, type checker, interpreter, x86-64 machine code generator, runtime, garbage collector, graphics and windowing, programming environment and tools. No other language or tool is needed to build it (D-065).

## Creator

<img src="assets/creator.png" alt="Sadegh Kamaei" width="128" height="128" />

**Sadegh Kamaiy** — Creator of the GhOGhNOOS language

## Website

Note: this site runs on a home server, so it may occasionally be unavailable.

- Step-by-step GhOGhNOOS tutorial: https://www.ghoghnoosvortex.com/ghoghnoos/learn
- Download the tools: https://www.ghoghnoosvortex.com/ghoghnoos#download

## Build and run (Linux x86-64)

```bash
bash scripts/build.sh            # bin/ghoghnoos and bin/ghoghnoos-ide, from language/seed/ghoghnoos
bin/ghoghnoos run program.gh     # type check and run
bin/ghoghnoos build program.gh   # native executable
bin/ghoghnoos-ide [project-dir]  # the GhOGhNOOS IDE
bash scripts/ci.sh               # all tests
```

- `language/seed/ghoghnoos` is the prebuilt GhOGhNOOS compiler; every build checks that the compiler it produces matches itself.
  After changing the compiler: `bash scripts/build.sh --update-seed`.

## Getting the compiler seed

The prebuilt compiler is attached to the repository Releases (tag `seed-v1`). Download the asset `ghoghnoos` and place it at `language/seed/ghoghnoos`:

```bash
mkdir -p language/seed
chmod +x language/seed/ghoghnoos
sha256sum language/seed/ghoghnoos
```

The output must be exactly:

```text
f4253237c64202a77d16901b502dfdd0a415a43df6f2a2350a9fd970ebc356a3  language/seed/ghoghnoos
```

## Sections

| Folder | What it is |
|---|---|
| `language/compiler/` | The language: compiler (`ghoghnoos.gh` command-line entry point), lexer, parser, type checker, interpreter, x86-64 code generator, runtime (`prelude.gh`) |
| `language/lib/` | Standard libraries `gh.*` |
| `language/i18n/` | Compiler messages in 30 languages |
| `language/tests/` | Language tests (output, errors, native code, graphics, system, references) |
| `language/tools/` | Language tools: translation checker, benchmark runner, builtin function table generator |
| `language/seed/` | Prebuilt compiler for the first build |
| `ide/` | The GhOGhNOOS IDE (`main.gh`), interface translations, sample project, its tools |
| `extension/vscode/` | VS Code extension that builds GhOGhNOOS programs (`build.gh`) |
| `assets/` | The GhOGhNOOS emblem |
| `scripts/` | Build and test scripts |
| `docs/` | Language documentation: `SPEC.md`, `GRAMMAR.ebnf`, `TUTORIAL.md`, `NATIVE.md`, `IDE.md`, `IDENTITY.md` and more |
| `examples/` | Examples |

New here? Start with `docs/TUTORIAL.md`, the step-by-step English tutorial, whose every sample is checked against the real compiler by `scripts/tutorial-check.sh` (run in CI).

## License

`LICENSE` — GhOGhNOOS Free Use License (GFUL) v1.0: free for personal and commercial use; modifying the Software and registering or claiming it under another person's name is not permitted.

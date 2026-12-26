# GhOGhNOOS learning steps (R-080 and R-081)

Goal: someone who does not know programming writes their first program in one evening, and the same person later
needs no other language for systems programming.

| Step | What they learn | Features |
|---|---|---|
| 0 | The first program (a script) | `print`, `let` and `var` variables, numbers, strings, conditions, `for` and `while` loops, simple functions |
| 1 | Structured data | `struct`, `enum`, `match`, `Option`, `Result`, arrays and `Vec` |
| 2 | A real program | modules and `import`, simple file and network access, errors with `?`, testing with `@test` (planned; currently the `fn check(...) -> Int` function that prints `PASS`/`FAIL`), `Map` and `Set` |
| 3 | Abstraction | generics, interfaces (`trait`), closures, iterators, `async` |
| 4 | Memory control and concurrency | ownership and explicit borrowing, `Box`, `Rc`/`Arc`, `spawn`, channels, `comptime` |
| 5 | Systems programming | `unsafe`, raw pointers, `@repr` layout, inline language A, SIMD, syscall, `freestanding` |
| 6 | Specialised | `@gpu`, tensors and AI, embedded DSLs, FFI, hardware targeting |

## Rules
1. **The code of each step does not need the knowledge of higher steps.** For example, step 1 works without any notion of ownership (the D-025 parameter contracts were proposed for this very reason).
2. **One obvious way for each task** (instead of several competing styles).
3. **Error messages teach:** every error has a Persian explanation, the exact location, and a suggested fix; `ghoghnoos explain <error-code>` gives the full explanation (planned).
4. **`--level=N`** (planned): disables features above step N so a learner in training is not dragged into early complexity.
5. ~~**Persian and English words are both valid**~~ **[replaced by D-037]:** code has only English keywords; learning in the mother tongue comes through messages and guides in 30 languages, and a Persian keyword is rejected with a guide message.
6. **Step-by-step documentation**, each step with short exercises, and a browser **playground** (phase 17). The complete Persian zero-to-hundred tutorial for these steps is in `docs/TUTORIAL.md`, and every example in it is checked with the real compiler (`scripts/tutorial-check.sh` in CI); any language change must be updated there too.

## Honest tension
Easy learning, execution speed and memory safety sometimes fight each other (ownership, the hardest concept of language A for beginners). Our solution: simple, safe defaults,
and power in the higher steps, explicit and optional. Risk: over-simplifying can reduce speed; that has to be measured with benchmarks.

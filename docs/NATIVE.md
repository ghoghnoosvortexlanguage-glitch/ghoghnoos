# Native backend

## Today's status (T00, 2026-11-03 — the sections below are history)
- `ghoghnoos build file.gh -o out` and `ghoghnoos run` produce a **static ELF64** executable for Linux x86-64; no linker, no libc, syscalls only.
- **The whole current language** in machine code: Int, Float (SSE2), Bool, Str, struct, enum, match, list, Map, Option/Result, lambda, generic, trait
  (66 native tests, identical to the interpreter). The code generator is written in GhOGhNOOS itself (`language/compiler/gen*.gh`, `asm.gh`, `elf.gh`, `rt.gh`), straight from the tree, with no IR.
- **Memory:** heap with a conservative mark-and-sweep collector + precise reference counting + move at last use (language A-058, language A-062); the heap is freed.
- **Registers:** up to 4 local variables in rbx/r12/r13/r14 (language A-069); division by a constant with magic multiplication; byte SIMD with SSE2 (language A-074).
- **Stack overflow** is detected with an error message (no longer a segfault).
- **ELF security (checked with `readelf -lW`):** one LOAD segment with **RWE** permission (read+write+execute) and no GNU_STACK header — both in the generated program
  and in `bin/ghoghnoos` itself. This is a security weakness; fixing it (W^X, PIE, canary, CET) is work G509 in T04.
- **Not yet there:** dynamic ELF, PE, Mach-O, ARM64, web binaries (T09); IR and optimizer (T04); DWARF debug info.

---
## History

### Stage 1 (original text)

`ghoghnoos build file.gh -o out` produces an ELF64 executable for Linux x86-64.
No optimizing backend, no linker, no libc: the compiler itself writes the machine code and uses only
operating-system syscalls (write and exit).

## Design
- Direct code generation from the type-checked tree (no optimization): each expression leaves its result in `rax`.
- Local variables on the stack (`[rbp-8*k]`); parameters on the stack (`[rbp+16+...]`).
- Calls: arguments are pushed in order, the result is in `rax`.
- Strings in the data section: `[byte length][char length][bytes]` (UTF-8).
- Int overflow and division by zero are detected at run time (message on stderr, exit code 1).

## Supported
Int, Bool, Str (literal, variable, parameter, `len`, printing), function and return, `if/elif/else`,
`while`, `for`, `break/continue`, `and/or/not`, Int comparison, `print`.

## Not yet there (exit code 3 from build)
Float, Str concatenation and comparison, `str()`, `int()` and `float()`.

## Known limitations
- Infinite recursion causes a segfault (the operating system's 8 MB stack).
- The load segment is RWX (for simplicity); it is split later.

## Next steps
Intermediate representation (SSA) and register allocation, optimizers, ARM64 and web binary backends.

## Stage 1.5: heap and strings
- heap: a 64 MB region mapped with `mmap` at program start. The allocator is "bump"
  (pointer in `r15`, end in `r14`) and **memory is not freed** until the ownership model (stage 3) arrives.
  When the heap is exhausted, an error message and exit code 1.
- strings: `+` (concatenation), `==` and `!=`, `len`, `str(Int)`, `str(Bool)`, `str(Str)`.
- `int(Int)` and `int(Bool)` are supported.

### Not yet there
Float, ordering comparison of strings (`<` and `>`), `int(Str)`, `int(Float)`, `float()`.

## Self-contained bundle (language A-056)
If machine code for the program is not yet possible, `build` produces a standalone executable (GhOGhNOOS runtime + sources) instead of failing.
- `ghoghnoos build --native-only f.gh` : machine code only; if not possible, exit code 3 (previous behaviour; native tests).
- `ghoghnoos build --bundle f.gh` : always a bundle.
- The bundle runs from any folder, accepts arguments, honours `GH_LANG`, and its errors/exit code match `run`.

## Stage 2: the whole language in machine code (language A-057, 2026-11-02)
`src/codegen/` compiles the whole stage 03 language to x86-64 machine code; all 46 programs in tests/ok are built natively and their output is
byte-for-byte identical to the interpreter (no program is "rejected"). The run-time error messages are identical too (with line number and in 30 languages).

### Value model
- Each value is 8 bytes: raw Int and Bool, Float as f64 bits (SSE2), Str a pointer to `[byte length][char length][bytes]` (immutable).
- Object (struct, enum, Option, Result, closure): `[rc][mask][n][w0..]`; mask says which word is itself an object.
- List: `[rc][flags][len][cap][buf]`; Map: the same with sorted (key, value) pairs + a small sorted B buffer at `+40`
  (amortized insertion O(√n), in-place merge from the end; key order like the interpreter).
- Value semantics with copy-on-write and **precise reference counting (language A-062)**: rc = number of real owners. Every compound expression creates an "owner" reference
  (reading a variable/member/index rc++); storing (variable, argument, member, return, closure capture) transfers it, and read-only use
  (len, has, temporaries, statement-expression result) releases it. Overwriting a cell/member releases the previous value; the end of a function releases the owner cells
  and parameters (the frame is zeroed at entry); a closure releases its env and captures. `drop` in rt.rs: rc–1 and at zero, the children (object mask, list/Map values
  and the B buffer). Bit 63 of the list's flags word separates it from an object. Before a change, if rc > 1 it is copied and the old version loses one owner.
- **Move at last use (`moves.rs`):** reading a local variable without rc++ and emptying its cell, when (1) in `x = E` it is the only read of x in E,
  (2) it is the last textual read of the name and in the same loop as its definition, or (3) it is the only read of the name in a `return`. So `xs = add(xs, زبان ب)` and
  `var language P = param` and `return language P` make no copy. Temporary copies of an expression in the code generator take the move flag and are cleaned up when they are released.

### Compilation
- generics by monomorphization; trait/impl by static dispatch ("Type.method"); closure = object with a function pointer and a copy of the captured variables.
- the runtime has two parts: machine-code routines (`rt.rs`: allocation, copy, list/Map, string builder, string comparison) and a library
  **written in GhOGhNOOS itself** (`prelude.gh`: value display, Float printing with the shortest round-tripping digits, stable sort, map/filter/...,
  string functions) that is compiled with this same backend; only the functions the program uses end up in the executable.
- Unicode tables (letters, whitespace, upper/lower casing maps, characters needing `\u{..}`) are generated at build time from the seed compiler's own std,
  so upper/lower/trim/is_letter and string display are exactly like the interpreter.
- heap: an 8 GB region with MAP_NORESERVE (pages are taken only when used).
- **Memory (language A-058):** an allocator with size classes (16 bytes to 32 KB on 64 KB pages, larger = several pages) and
  a conservative mark-and-sweep garbage collector (`gc.rs`): it runs when max(64 MB, live size) has been allocated since the last collection;
  roots are the stack, registers and globals; a pointer into the middle of a block keeps the block alive too. Conservative means
  a number that looks like an address may only keep garbage alive, a live value is never freed. The generated code needs no change.
- The call depth of user functions and closures is at most 20,000, like the interpreter (same message and line); the system stack limit is also checked with getrlimit.

### Not yet there
- rc is for copy-on-write; a block whose rc reaches zero is still reclaimed by the garbage collector (not immediately). String keys of Map and
  some prelude intrinsics do not release their reference (rc only stays higher than real: one extra copy, never an error).
- The move analysis is conservative and name-based: a same-named `let` in another loop or a read inside an unnamed function turns the move off.
- Large free ranges are not coalesced (fragmentation is possible).
- Printing Float with very large/small exponents (subnormal, around 1e±300) is slow (about 80 microseconds per number; exact big-number arithmetic in prelude).
- There is no language feature or builtin that exists only in the interpreter (graphics, windows, float(Str), Float %, printing and comparing functions are all
  native). The self-contained bundle (language A-056) is used only with `--bundle` or for future features that are not yet native.
- arg(0) in native code is the full path of the program source; the interpreter gives the path as written.

## System functions in GhOGhNOOS itself (language A-060)
File, folder, path, env, time, run_cmd (fork/execve, two pipes with poll, timeout), named dictionaries and zip_dir are written in `prelude.gh` in
GhOGhNOOS itself and use only Linux system calls (the intrinsics `__syscall`, `__ptr`, `__peek`/`__poke`,
`__buf`, `__str_at`, `__argv` and the bit operations `__and`/`__or`/`__xor`/`__shl`/`__shr`). `scripts/native-sys-test.sh` compares the output, exit code
and zip bytes in Persian and English with the interpreter. arg(0) is the program itself, like in the interpreter.
- `lower` implements the Σ "Final_Sigma" rule approximately (without Case_Ignorable characters).

## Code generator in GhOGhNOOS itself (self-hosting stage 5, language A-064)
**Automatic check (G408):** `scripts/elf-test.sh` in CI checks three things with the language's own tool (`language/tools/elf_deps.gh`, which reads the ELF header): the compiler, the development environment and a freshly built program have no dynamic section and no PT_INTERP, and the tool rejects a dynamic file as dynamic and a non-ELF file with code 2. The same tool reads raw bytes with `read_raw_at`, because `read_part_at` calls `text()` on binary data and stops.

This same backend is also written in GhOGhNOOS itself in `selfhost/`: `asm.gh` (instruction encoder), `elf.gh`, `rt.gh` (machine-code routines and
garbage collection), `moves.gh` (move at last use), `gen_types.gh`, `gen.gh` and `gen_calls.gh`. The command `ghoghnoos build <file.gh> [-o out]`
produces an executable that is **byte-for-byte** identical to the seed's `ghoghnoos build` (73 test programs, the GhOGhNOOS environment and the compiler itself, in Persian
and English). The self-hosting compiler builds itself too: ghoghnoos built by the seed = qq2 built by ghoghnoos = qq3 (`scripts/selfhost-test.sh`).
- Difference: the output file of `ghoghnoos build` gets the execute permission like `chmod +x` (depends on umask); the seed sets exactly 755.

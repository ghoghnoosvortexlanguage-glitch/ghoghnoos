# Official specification of the GhOGhNOOS language, version 1.0 (draft)

Status: **draft for review by the project owner.** Every decision is recorded with a D-xxx id in `docs/DECISIONS.md`.
The official grammar is in `docs/GRAMMAR.ebnf` and the target examples in `tests/grammar/`.
Section 14 shows which parts are **already implemented** and which are design only.

> **Tags (T00, 2026-11-03):** `[پیاده‌شده]` with tests in the interpreter and native code; `[جزئی]` partly works (details in §14); `[طراحی]` is still
> design only and the compiler rejects it today; `[اصل]` design rule. The status of each tag was checked by actually running `bin/ghoghnoos check`.

## 1. Principles [principle]
1. **Safe by default:** memory, numbers and concurrency have no undefined behaviour in the normal case. Dangerous code only inside `unsafe` (R-016).
2. **Simple to write:** indentation-based syntax, low noise, with English keywords (R-012, D-037).
3. **Fast:** no garbage collector, no hidden overhead, full control of memory layout when needed (R-013).
4. **One language for everything:** systems, web, games, AI, mobile and GPU with this same language and this same memory model (R-014).
5. **Explicit instead of magic:** no implicit type conversion, no hidden exception, no implicit construction.

## 2. Lexical structure [partial]
### 2.1 File [implemented]
- Extension `.gh`, UTF-8 encoding, line ending `\n` (`\r\n` is also accepted).
- Blocks are marked by **indentation** (spaces); tab is forbidden. The recommended indentation is 4 spaces.
- Each file is one **module** (section 9). In the entry file of a program (script mode) top-level statements are allowed; in a library file only declarations.

### 2.2 Comment [implemented]
- `# متن` single-line comment. `## متن` documentation comment (for `ghoghnoos doc`) that attaches to the next declaration.

### 2.3 Identifiers [implemented]
- Starts with a Unicode letter or `_` and continues with a letter, Unicode digit, `_` or a zero-width non-joiner (U+200C).
- Convention: names in English; types `PascalCase`, the rest `snake_case`. (The compiler does not reject Unicode identifiers, but standard code is English.)
- Numbers in code are written only with Latin digits; Persian digits only inside a string. Hexadecimal number: `0xFF20_30A0`.

### 2.4 Keywords (English only, D-037) [implemented]
`fn` `let` `var` `const` `global` `return` `if` `elif` `else` `while` `for` `in` `loop` `break` `continue` `true` `false`
`and` `or` `not` `struct` `enum` `impl` `trait` `type` `match` `case` `import` `from` `as` `pub` `unsafe` `async` `await`
`comptime` `self` `spawn`

(Implemented so far: `fn`, `let`, `var`, `global`, `return`, `if`, `elif`, `else`, `while`, `for`, `in`, `true`, `false`, `and`, `or`,
`not`, `break`, `continue`. The Persian keywords of previous versions are rejected with a hint message, for example "use if instead".)

### 2.5 Global variable [implemented]
`global name[: Type] = expr` only at the top level of a file; always mutable and visible in all functions. The initial value is computed in the
order written and sees only the preceding globals and the functions. For now only in the interpreter (native backend: "unsupported").

### 2.6 Literals [partial]
- **Integer:** `42`, `0xFF` [implemented]. `1_000_000`, `0b1010`, `0o17` and type suffix (`42u8`, `7i32`) [design, G202].
- **Floating point:** `3.14`, `1e9`, `2.5e-3` [implemented]; suffix `f32`/`f64` [design, G202]. Without a suffix: `Float`.
- **String:** `"متن"` with escapes `\n \t \r \\ \" \0` [implemented]; `\u{1F600}` [design]. **Interpolation:** `"سلام \{name}، \{a + b}"`
  [implemented, D-052; the old form `f"..."` was replaced in D-004]. **Raw string** and triple **multi-line** [design].
- **Character:** `'a'`, `'س'`, `'\n'`, `'\u{2764}'` (type `Char`, one Unicode scalar; `ord`/`chr`/`chars`, `s[i]`, `for زبان ب in s`) [implemented, G201].
- **Bool:** `true`, `false` [implemented]. (The old Persian words `درست`/`نادرست` are rejected with a hint message, D-037.)

### 2.7 Operators (from top to bottom, high precedence to low) [partial]
1. Call `f(x)`, index `a[i]`, member `a.b`, error propagation `e?`
2. Unary: `-x`, `not x`, `~x`, reference `&x` and `&mut x`, dereference `*p`
3. `*  /  %`
4. `+  -`
5. `<<  >>`
6. `&` (bitwise AND)
7. `^`
8. `|` (bitwise OR)
9. Comparison: `== != < <= > >=`
10. `not`
11. `and`
12. `or`
13. Range: `a..b` (half-open) and `a..=b` (closed)
14. lambda: `(a, b) => expr` or an indented multi-line body (value = the last expression)
- Chained comparison (`a < b < زبان ب`) is **forbidden** and gives an error.
- The operators `and` and `or` are short-circuiting.
- `%` on Float is the remainder with the sign of the dividend (like fmod in systems languages); `x % 0.0` is NaN.
- A Float literal also accepts scientific notation: `1e3`, `2.5e-4`, `6E+23` (always Float).
- Function equality: two named functions with the same name are equal; an anonymous function is equal only to its own copies.
- Bitwise operators (`& | ^ ~ << >>`) are defined only on Int (64-bit, two's complement). `>>` is arithmetic (the sign is kept); `<<`
  discards the bits shifted out (not an overflow). The shift count must be 0 to 63, otherwise a runtime error (the same in the interpreter and native code).

## 3. Types [partial]
### 3.1 Basic types [partial]
| Type | Description |
|---|---|
| `i8 i16 i32 i64 i128`, `u8 u16 u32 u64 u128`, `isize usize` | sized integers |
| `Int` | the same as `i64` (the default short name) |
| `f32 f64`, `Float` | IEEE-754 floating-point numbers; `Float` is the same as `f64` |
| `Bool` | `true` or `false` |
| `Char` | one Unicode scalar (32-bit) |
| `Str` | immutable UTF-8 string (owned or borrowed, section 6) |
| `Unit` | the value-less type; the return type of functions that return nothing |
| `Never` | the type of expressions that never return (`panic`, `return`) |

### 3.2 Compound types [partial]
- **Fixed array:** `[T; N]` (N at compile time). **Slice:** `[T]` (a borrowed view of part of an array).
- **Vec:** `Vec[T]` dynamic array. **Map:** `Map[K, زبان پ]`. **Set:** `Set[T]`.
- **Tuple:** `(A, B, زبان ب)`; `()` is the same as `Unit`.
- **Option:** `Option[T]`, which can be written `T?`. Values: `some(x)` and `none`.
- **Result:** `Result[T, E]`. Values: `ok(x)` and `err(e)`.
- **Function:** `fn(A, B) -> R`.
- **Tensor:** `Tensor[f32, 3, 4]` shape at compile time (or `?` for a dynamic dimension).
- **Raw pointer:** `*T` and `*mut T` (only inside `unsafe`).

### 3.3 Type conversion [design]
- **There is no implicit conversion**, not even `Int` to `Float` or `i32` to `i64`.
- Explicit conversion: `x as f64`. A numeric `as` conversion widens or truncates and for the dangerous cases (overflow, truncation)
  there are the `try_into()` methods (returns Result) and `wrapping`/`saturating`.
- The functions `int(x)`, `float(x)`, `str(x)` for the common conversions.

### 3.4 Type inference [implemented]
- The type of a local variable is inferred from its value; the parameters and return type of public functions **always** have an explicit type.
- Generics are inferred from the arguments.

## 3b. Implemented compound types [implemented: interpreter and native code]
- **struct:** `struct Point:` with fields `x: Float` on indented lines. Construction by name or in order: `Point(x: 1.0, y: 2.0)` or `Point(1.0, 2.0)`.
  Access `p.x`, mutation `p.x = 3.0` (only on `var`), nesting `pl.pos.y = 9.5`.
- **enum with data:** `enum Shape:` and variants `Circle(r: Float)`, `Empty`. Construction with the type name: `Shape.Circle(r: 2.0)`, `Shape.Empty`.
- **match:** `match x:` and branches `Circle(r):`, `200:`, `"fa":`, `true:`, `_:`. On enum, Int, Str, Bool. Exhaustiveness check:
  all variants of the enum or a `_` branch are required (for Bool both values or `_`). `_` in bindings means ignore (`Circle(_, r)`).
- **List `[T]`:** `[1, 2, 3]`, empty with a declared type (`let xs: [Int] = []`), `xs[i]`, `xs[i] = زبان پ`, `xs + ys`.
  Methods: `len push pop insert remove_at clear contains index_of reversed sorted slice join`.
- **`Map[K, زبان پ]`:** key Int, Str or Bool. `{"a": 1}`, `m[k]`, `m[k] = زبان پ` (add or change), methods: `len has get(k, پیش‌فرض) keys values remove clear`.
  Iteration over the keys in sorted (deterministic) order.
- **Iteration:** `for x in xs:` over a list, the keys of a Map and the characters of a Str. Iteration is done over a copy. `for i, v in xs:` is the same iteration with an index (D-123).
- **Value semantics (D-045):** assigning and passing collections and struct is a logical copy; changing one does not change the other (implementation: copy on write).
- **Method without a class (D-046):** `x.f(a)` means a built-in method of the type, otherwise `f(x, a)` (a user function or a built-in function): `p.area()`, `"hi".upper()`.
- **Named argument:** for struct and every function: `greet(greeting: "Hi", name: "Sara")`.
- **Structural equality:** `==` and `!=` on all types (except Unit); ordering (`<`...) only on Int, Float, Str.
- **`Option[T]` and `Result[T, E]`:** GhOGhNOOS has no null and no exception. `Some(x)`, `None`, `Ok(x)`, `Err(e)`; the type of `None` and `Ok/Err` is known from the context
  (the declared type, the return type or the parameter). With `match` (exhaustive) or the methods `is_some is_none is_ok is_err unwrap unwrap_or`.
- **The secret `Secret[T]` [implemented]:** `secret(x)` puts the value in a secret wrapper (`Secret[Int]`, `Secret[Str]`, `Secret[Bytes]`, `Secret[Char]`),
  `reveal(k)` returns it only for the same inner type and `secret_eq(a, b)` is a constant-time comparison (no early exit; Int with a single instruction).
  `print`, interpolation `\{...}`, `str`, `dyn`, binary operators and `==`/`!=` on a secret are compile errors; passing a secret to a parameter
  whose type is not a secret is also an error, and a struct/array/map that holds a secret cannot be printed either. At runtime it has the same representation as the inner type.
- **`?` (error propagation):** `let x = parse(s)?` if it is None/Err returns that immediately from the function; only inside a function that returns Option or Result
  (with the same error type).
- **Function as a value:** the type `Fn(Int, Int) -> Int`; the name of any function is a value (`nums.map(double)`).
- **Anonymous function:** `(x: Int) => x * 2`; if the type is known from the context, writing the type is not needed (`nums.filter((n) => n % 2 == 0)`).
  If you break the line after `=>` and write the body indented, the body takes several statements and `مقدار آخرین دستور` is the output.
  The outer environment is **copied** (value semantics, D-050): a later change of the outer variable has no effect on the function.
- **Higher-order list methods:** `map filter reduce(init, f) any all find` (`find` returns an `Option`).
- **The data pipe `|>`:** `x |> f(a) |> g` is the same as `g(f(x, a))`; lowest precedence.
- **Interpolated string:** `"Hi \{name}, total \{xs.len()}"`; a plain brace is text (`"{x}"` is unchanged). It works in the native backend too (Int/Bool/Str).
- **Module:** `import geometry` is the file `geometry.gh` next to the same file, `import lib.text` is the file `lib/text.gh`. A module has only definitions; each file is loaded
  once; names are directly in scope and a name clash is an error; errors show the line number with the file name (`[خط geometry.gh:12]`).
- **generic:** `fn first[T](xs: [T]) -> Option[T]`, `struct Pair[A, B]:`; the types are guessed from the arguments (`Pair(first: 1, second: "a")`
  -> `Pair[Int, Str]`). Inside a generic function, on `T` only `==`, assignment, and methods of the bounding interfaces are allowed.
- **trait and impl:** `trait Shape:` with method signatures (`fn area(self) -> Float`); `impl Shape for Circle:` and `impl Circle:` (method without an interface);
  impl on basic types is also possible (`impl Show for Int:`). Constraint `fn f[T: Shape + Show]`; impl completeness and meeting the constraint are checked at compile time;
  method call is done by the actual type of the value. There is no inheritance (D-033).
- The native backend still prints the message "for now only in the interpreter" for these.

## 4. Declarations [partial]
### 4.1 Variable [partial]
    let x = 10              # تغییرناپذیر
    var y: Int = 0          # تغییرپذیر
    const MAX = 1024        # ثابت زمان کامپایل (بخش ۷)
- Redefining a name in the same scope is an error; allowed in an inner scope (shadowing).

### 4.2 Function [implemented]
    fn جمع(a: Int, b: Int) -> Int:
        return a + b

    fn بزرگ_تر[T: Ord](a: T, b: T) -> T:
        if a > b:
            return a
        return b
- Generics with brackets. Constraint with `:`; several constraints with `+`.
- Default and named parameter: `fn f(a: Int, b: Int = 2)` and the call `f(1, b: 5)`.
- Without `->` means the return type is `Unit`. A function with a non-Unit return type must return on every path.
- The names `print`, `len`, `str`, `int`, `float` and all built-in functions of `docs/IDE.md` (string, system, graphical interface) are reserved.

### 4.3 Structure (struct) [implemented]
    struct Point:
        x: Float
        y: Float

    let p = Point(x: 1.0, y: 2.0)
    print(p.x)
- Members are private to the module by default; `pub x: Float` makes them public.
- `@repr(زبان ب)` a layout compatible with the platform's native ABI. `@copy` for types that can be copied cheaply and safely (all members must be Copy).

### 4.4 Variant (algebraic enum) [partial]
    enum Shape:
        Circle(radius: Float)
        Rect(w: Float, h: Float)
        Empty

### 4.5 Implementation and interface (trait) [partial]
    impl Point:
        fn new(x: Float, y: Float) -> Point:
            return Point(x: x, y: y)
        fn length(&self) -> Float:
            return sqrt(self.x * self.x + self.y * self.y)

    trait Drawable:
        fn draw(&self)
        fn name(&self) -> Str:
            return "بی‌نام"        # پیاده‌سازی پیش‌فرض

    impl Drawable for Point:
        fn draw(&self):
            print("نقطه", self.x, self.y)
- `self` has three forms: `self` (ownership is moved), `&self` (borrowed), `&mut self` (mutable borrow).
- Dispatch: **static** (monomorphization) by default; **dynamic** with `dyn Drawable` (method table).
- Implementation uniqueness: for each (interface, type) pair at most one `impl` (the orphan rule as in other systems languages).

### 4.6 Type alias [design]
    type Ids = Vec[Int]

## 5. Expressions and statements [partial]
### 5.1 Conditional [partial]
    if x > 5 and y == 1:
        print("بله")
    elif x == 5:
        print("پنج")
    else:
        print("خیر")
- The condition must be `Bool` (no truthy). `if` as an expression: `let m = if a > b: a else: b` (each branch one expression).

### 5.2 Pattern matching [partial]
    match shape:
        Circle(r):
            return 3.14159 * r * r
        Rect(w, h) if w == h:          # guard: [طراحی، G210]
            return w * w
        Rect(w, h):
            return w * h
        Empty:
            return 0.0
- Patterns: literal, name (binding), `_` (anything), struct `Point(x: a, y: _)`, tuple `(a, b)`, variant, range `1..=9`, or `A | B`, and a guard `if`.
- **Exhaustiveness is mandatory:** an uncovered variant is a compile error.
- **One branch, one line:** `if value is Some(v):  ... else:  ...` is the same as a two-branch `match` (second branch `_`); `elif` is also allowed and becomes the `_` branch (clause D-126).

### 5.3 Loops [partial]
    while cond:      ...
    for i in 0..10:  ...            # بازه نیم‌باز
    for x in items:  ...            # هر چیزی که Iterator باشد
    for i, v in items:  ...         # فهرست، Map یا متن: اندیس از صفر، بعد عضو
    loop:            ...            # بی‌نهایت تا break
    loop برچسب outer:  ... break outer
- `break` and `continue` only inside a loop. `break مقدار` returns a value from `loop`.

### 5.4 Error propagation [implemented]
    fn بخوان(path: Str) -> Result[Str, IoError]:
        let f = open(path)?          # در خطا فوراً برمی‌گردد
        return ok(f.read_all()?)
- `?` works on `Result` and `Option`. The error type must be compatible with the function's return type (conversion with the `From` interface).

### 5.5 lambda and iterator [partial]
    let sq = (x) => x * x
    let evens = nums.filter((n) => n % 2 == 0).map((n) => n * 2).collect()
- A lambda takes the environment with the ownership rules (borrowed or moved with `move`). [implemented: value copy; taking a reference open]

## 6. Memory model (two levels, R-015 and R-016) [decision D-116 — Q1 confirmed in D-082; open clauses G302–G305]
### Level 1: safe and automatic (default)
1. **Value semantics (D-045, D-116):** every variable has its own value; there is no hidden aliasing. Every heap value has one owner and is deterministically destroyed
   with the end of the owner's scope: exact reference counting (D-062) owns freeing — rc zero ⇒ immediate free (not waiting for GC) and running `Drop`
   in reverse declaration order (G302).
2. **Move:** the last use transfers ownership (D-062, `moves.gh`); using the old variable is a compile error.
3. **Copy:** numbers, Bool, Char and structs marked `@copy` are copied.
4. **Implicit parameter borrow (D-025):** a default parameter is read-only, without copy and without an rc increment; `inout` for in-place change and `sink` for taking ownership.
   The checker verifies that a read-only parameter is not changed and that a name is not passed twice as `inout` (G304).
5. **No explicit lifetime (D-016):** views and slices (`xs[a..b]`, `&x`) are non-copying views that cannot outlive the base's scope; the rule is local and
   nothing is written in the function signature (G305).
6. **Heap objects at step 4:** `Box[T]` (unique owner), `Rc[T]`, `Arc[T]`, `Weak[T]` (cycle breaking). A strong cycle is possible only through `Rc`/`Weak` or a closure;
   the conservative collector (D-058) remains only a **cycle collector** and the `--no-gc` mode turns a strong cycle into a runtime error in debug
   (G303, G307).
7. **Containers** (`Vec`, `Map`, `Str`) take their memory from the replaceable allocator (`Allocator`, G308); values that are provably unique by escape analysis (T04)
   take no rc.

### Level 2: explicit and unsafe
    unsafe:
        let p: *mut Int = alloc(8) as *mut Int
        *p = 42
        free(p)
- Inside `unsafe` this is allowed: raw pointer, pointer arithmetic, unchecked type conversion, calling `extern`, access to union,
  manual allocation and deallocation, and `@unchecked` to remove the overflow check.
- **Undefined behaviour** can only occur inside `unsafe`. List: dereferencing an invalid or misaligned pointer, access outside the bounds of an
  allocation, data race, constructing an invalid value (for example a `Bool` other than 0 or 1), violating borrow rules through a raw pointer, and double free.
- A function whose safety depends on a contract not being broken is an `unsafe fn`.

### Memory and numbers
- **Integer overflow is checked by default** and causes a `panic` (D-006). The `wrapping_*`, `saturating_*`, `checked_*` methods are explicit.
- Integer division rounds toward zero; the sign of the remainder is the sign of the dividend. Division or remainder by zero is a `panic`;
  `MIN / -1` is an overflow and `MIN % -1` is zero.

## 7. Compile-time execution (comptime, R-017) [design]
    const N = comptime fibonacci(20)

    comptime fn جدول(n: Int) -> [Int; 8]:
        var t = [0; 8]
        for i in 0..8:
            t[i] = i * n
        return t

    fn ماتریس[R: Int, زبان ب: Int](a: Tensor[f32, R, زبان ب]) -> Tensor[f32, زبان ب, R]:
        ...
- Any function that uses only "pure" capabilities can be run `comptime` (without I/O and without raw pointers).
- **Value generic:** a generic parameter can be a value (`N: Int`). **Types are comptime values** (`T: Type`) and types can be built with them.
- Macro: comptime functions can build and return syntax trees (hygienic macro). `@derive(Debug, Eq)` is this same mechanism.

## 8. Concurrency [design]
    let ch = Channel[Int].new(capacity: 8)
    let h = spawn:
        for i in 0..4:
            ch.send(i)
    for زبان پ in ch:
        print(زبان پ)
    h.join()

    async fn دریافت(url: Str) -> Result[Str, NetError]:
        let r = await http.get(url)?
        return ok(r.body)
- `spawn` creates a system thread or a runtime task; sent values must have the `Send` interface and shared values `Sync`.
  These two interfaces are inferred **automatically**; violating it is a compile error (**a data race in safe code is impossible**).
- Tools: `Mutex[T]`, `RwLock[T]`, `Atomic[T]`, `Channel[T]`, `Barrier`, `Once`.
- `async fn` and `await`: lightweight tasks on the standard library executor.

## 9. Module and package [partial]
- **The language library (D-083) [implemented]:** `import gh.<نام>` from the GhOGhNOOS library itself (inside the compiler). Today: `gh.crypto` (SHA-256/384/512,
  HMAC, HKDF, ChaCha20-Poly1305, X25519, ECDSA P-256/P-384), `gh.x509` (certificate, chain, system roots), `gh.tls` (TLS 1.3 client),
  `gh.web` (`web_request(method, url, headers, body, timeout_ms)` for `http://` and `https://`; `web_status()`, `web_headers()`, `web_error()`).
- Each file is one module; a folder that has `mod.gh` is a folder module.
- `import gh.std.io` and `import gh.std.io as io` and `from gh.std.io import read_file, write_file`.
- `pub` names are visible outside the module, the rest are private. A circular dependency between modules is an error.
- **Package (`par`):** a folder with a `par.toml` file (name, three-part semantic version, dependencies, targets). Managed with `ashiyan`. (D-013)
- The standard library under `gh.std`, and the built-in GhOGhNOOS libraries under `gh.*` (like `gh.gpu`, `gh.ai`).

## 10. FFI, attributes and GPU [design]
- `@name(args)` before a declaration. Initial attributes: `@repr(زبان ب)`, `@copy`, `@derive(...)`, `@test`, `@inline`, `@export("زبان ب")`, `@gpu(...)`, `@simd`.
- **Importing from a native foreign library:**

        extern "زبان ب":
            fn strlen(s: *Char) -> usize

- **Exporting:** `@export("زبان ب") fn add(a: i32, b: i32) -> i32:` with layout and name unchanged.
- **GPU:**

        @gpu(stage: "compute", workgroup: (64, 1, 1))
        fn relu(input: &Tensor[f32, N], output: &mut Tensor[f32, N]):
            let i = gpu.global_id.x
            output[i] = max(input[i], 0.0)

  `@gpu` functions use only the heap-free, recursion-free and I/O-free subset; the compiler generates SPIR-V, HLSL, MSL and WGSL for them (phase 10).

## 10b. Capability and effect (S3) and contracts [design — the program ceiling was implemented]
- **Implemented (program ceiling):** the line `caps fs, net` only in the main program file (in an imported module it is a compile error) closes the ceiling.
  Without this line the program is free. Seven capabilities are known: `fs net process env time device unsafe` (the rest of the design list not yet).
  Any call to a built-in function with a known capability, if it is not within the ceiling, is a compile error; `unsafe` (the `unsafe` function and `__syscall` and the like)
  is also a capability. `ghoghnoos caps <file.gh>` prints the ceiling and the capabilities used, and `ghoghnoos build` writes the
  `<out>.caps` file next to the binary (`declared:` and `used:`). Per-function declaration, real enforcement of the restriction and `par.toml` are still design.
- **Goal:** every function says before running what it touches from outside, and the compiler propagates this along the whole call chain. Then "does this function write a file?" is a question the compiler answers, not a reviewer.
- **Closed set of capabilities:** `fs`, `net`, `process`, `env`, `time`, `rand`, `unsafe`, `ffi`, `asm`, `syscall`, `gpu`, `io` (standard input/output). No other name is accepted, so the ceiling always stays closed and reviewable.
- **Declaration:** before the function with an attribute: `@cap(fs, net)`; an undeclared function is pure and can only call a pure function. The built-in functions of `gh.std` are declared in advance (`write_file` → `fs`, `tcp_connect` → `net`, `__syscall` → `syscall`).
- **Propagation:** the effective capability of a function is the union of the capabilities of everything it calls. If a function calls a capability that it has not declared itself, it is a compile error: "function «load» uses «fs» but has not declared it" with the call path to the place of use.
- **Ceiling:** in `par.toml` the `[cap]` section closes the allowed list (for example `allow = ["fs", "time"]`); any function that exceeds the ceiling breaks the build, even if it has declared it itself. `ghoghnoos run --sandbox` writes the same ceiling into seccomp/Landlock (G1703), so the policy is written in one place and does not diverge in two.
- **Contracts (G1702, next step):** `requires` precondition and `ensures` postcondition, both expressions of the language itself; in debug mode they are checked at runtime and in release they are removed. typestate is expressed with a type state parameter, not with a separate state machine. SMT checking only if one day it is needed.
- **Reason for this order:** capabilities come before sandbox because without a closed list of effects the sandbox policy has nothing to enforce; and contracts after it, because runtime checking without a capability ceiling also gives way to unsafe programs.

## 11. Errors [partial]
- **Predictable errors:** `Result`/`Option`, without exception.
- **panic:** for a programmer error (index out of range, overflow, division by zero, `unwrap` on `none`). A Persian message and stack trace on stderr,
  exit code 1, and stack unwinding with running the `drop`s (or `abort` with a compiler flag).
- **Compiler messages** are Persian and structured: "error [file:line:column]: explanation" + a display of the source line with `^^^` + a fix suggestion. Examples:
    1. Variable «x» is not defined. Did you mean «y»?
    2. Cannot put a Str value in an Int variable.
    3. Variable «a» is immutable; define it with var.
    4. The value «v» has already been moved and can no longer be used (moved on line N).
    5. Cannot borrow «x» both as shared and as mutable at the same time.
    6. The reference outlives the local variable «t».
    7. Match cases are not exhaustive; the case «Empty» is not covered.
    8. Function «f» must return an Int value on every path.
    9. The number of arguments of «f» is 2 but 3 were given.
    10. There is no implicit conversion from Int to Float; use `x as Float`.
    11. `break` is only allowed inside a loop.
    12. Type «T» does not have the «Ord» interface.
    13. Indentation is not consistent with the previous levels.
    14. String is not closed.
    15. Circular dependency between the modules «a» and «b».
    16. A non-Send value was used in `spawn`.
    17. This operation is only allowed inside `unsafe`.
    18. Tensor shapes do not match: [3, 4] and [5, 6].
    19. A comptime value is needed, but «n» is only known at runtime.
    20. Returning a reference to several parameters is ambiguous; which parameter is the source?

## 12. Standard library (interface only) [partial]
`gh.std.core` (basic types, Option, Result, panic), `mem` (allocator, Box, Rc, Arc), `collections` (Vec, Map, Set, Deque, Heap),
`string` (Str, Char, Unicode), `fmt` (formatting), `io`, `fs`, `path`, `time` (including the solar calendar), `thread`, `sync`, `async`,
`net`, `math`, `rand`, `env`, `process`, `os`, `ffi`, `unicode`, `زبان ت`, `test`.
- **Strings:** `len(s)` the number of Unicode scalars (D-009), `s.byte_len()` the number of bytes. Iteration `for زبان ب in s` as scalars.
  Grapheme clusters in `gh.std.unicode`.
- `print(a, b, ...)` separates the values with one space and ends with a new line.
- **Process and file (D-070):** `exec(program, args) -> Bool` replaces this process with another program (the arguments each on one line;
  input, output and exit code become that program's; false only if it did not execute); `remove_file(path) -> Bool`; `rename_file(from, to) -> Bool`
  (atomic; a program that is running from `to` keeps its previous file).
- **Command line:** `ghoghnoos run` builds the program to machine code (kept in `~/.cache/ghoghnoos/run` as long as the program, the modules, the compiler and the message language
  have not changed) and runs it in place; `ghoghnoos interp` runs it with the interpreter. The output and the errors are the same in both.
- **Raw bytes (D-063):** `read_bytes(path) -> [Int]` (an empty list if it was not read), `write_bytes(path, data: [Int]) -> Bool`
  (each member one byte, the low 8 bits), `set_exec(path) -> Bool` (execute permission like chmod +x). The basis for writing an executable file with GhOGhNOOS itself.
  `read_raw(path) -> Str` the bytes of the file as they are (image, archive, network data); `read_file` is the checked version and for anything other than
  UTF-8 text returns "". `write_file` writes the bytes as they are.
- **Network (D-071):** `tcp_connect(host, port, timeout_ms) -> Int` (a socket or -1; host an IPv4 address or "localhost"),
  `tcp_listen(host, port) -> Int`, `tcp_accept(fd, timeout_ms) -> Int`, `tcp_send(fd, data) -> Bool` (sends all of it),
  `tcp_recv(fd, timeout_ms) -> Str` (up to 64KB; "" means nothing arrived or it was closed: `tcp_closed()`), `tcp_close(fd)`.
  `http_request(method, url, headers, body, timeout_ms) -> Str` gives the response body (only `http://`; headers line by line
  "Name: value"; Content-Length and chunked); `http_status()` the response code (-1 means no response arrived), `http_headers()` the header lines.
  Without waiting (for windowed programs): `http_begin(...)` the same inputs -> an id or -1, `http_done(h) -> Bool` (reads without
  pausing; true when the response is complete/closed/timed out), `http_finish(h) -> Str` (the body; the status is like http_request).
  `byte_len(s) -> Int` the length of the text in bytes (UTF-8).
  **Bytes (D-074):** `byte_at(s, i)` (0 to 255 or -1), `byte_count(s, b)`, `byte_find(s, pat, from)`, `byte_slice(s, start, count)`,
  `bytes_from([Int])`; counting and searching 16 bytes per instruction (SSE2).
  `random_bytes(n) -> Str`: n bytes from the operating system random generator (getrandom) for a key and nonce.
- **UDP and DNS (D-081):** `udp_open(host, port) -> Int`, `udp_send(fd, host, port, data) -> Bool`, `udp_recv(fd, timeout_ms) -> Str`,
  `udp_peer() -> Str` ("ip:port" of the sender of the last packet); `dns_lookup(name) -> Str` (an IPv4 address or ""); `tcp_connect` also accepts a name. All waits are with poll and a timeout; no function waits forever.

## 13. Stability and versions [design]
- The language version is semantic (`major.minor.patch`). An **edition** (for example `2027`) keeps incompatible changes in separate packages;
  the compiler understands all editions.
- Changing the syntax or the meaning of the language only with the RFC process (in the repository) and a new edition.
- `0.x` versions are without a compatibility guarantee.

## 14. Implementation status (actual, by running `bin/ghoghnoos check`, 2026-11-03)
| Section | Status |
|---|---|
| indentation-based lexer, English-only keyword (Persian rejected with a hint), decimal and hex number, float with exponent | implemented; interpreter and native code |
| `Int` (64-bit, checked overflow), `Float`, `Bool`, `Str` (UTF-8), `Unit` | implemented; interpreter and native code |
| `let`/`var`/`global`, `fn`, `if/elif/else`, `while`, `for a..b`, `for x in xs`, `break/continue`, `+=` | implemented; interpreter and native code |
| struct, enum with data, exhaustive match, `[T]`, `Map[K,زبان پ]`, `Option`/`Result`/`?` | implemented; interpreter and native code |
| generic function and struct, trait/impl, constraint `T: A + B`, named argument | implemented; interpreter and native code |
| single-expression anonymous function `(x) => e` and indented multi-line, `Fn(...) -> T`, `|>`, interpolation `\{expr}`, `import a.b` | implemented; interpreter and native code |
| built-in functions (string, file, process, window, graphics, network, byte with SIMD) | implemented; `ghoghnoos builtins` |
| global `const`, `if`/`match` as an expression, `loop` with a label, alias `type`, `Char` with `ord`/`chr`/`chars` and string iteration, tuple with `p.0` and unpacking in `let`/`for`/`match`, slice `a[1..3]`/`s[1..3]` and `..=` (with copy) | implemented; interpreter and native code |
| `as` between `Int` and `Float` (round toward zero, chained) ✓; sized numbers (`i32`...), `wrapping_*`/`saturating_*`/`checked_*`, `@unchecked` | partly: `as` implemented; the rest **design** (CHECKLIST G202) |
| trait default method (with override), `Self` in the trait/impl signature, impl on a generic enum | implemented; interpreter and native code |
| generic trait (`trait Store[T]:`), associated type, `\u{..}` in a string, raw string, `0b`/`0o`/`1_000` | **design** |
| memory model | run: exact reference counting + move, GC only a cycle collector (D-116); immediate deallocation and `Drop` open clauses G302–G303 |
| comptime, `@` attribute, async/spawn, unsafe/extern/asm, `@gpu` | **design** |

# Every language's capabilities in GhOGhNOOS — without copying (R-086, D-033)

Owner request (2026-11-01): «GhOGhNOOS is a **new** language that has the **capabilities** of every programming language in the world, not copies of them».

**Rule:** only «what it makes possible» is taken from each language. Its syntax, keywords, libraries and code are not taken. Each capability is
implemented **once**, in one integrated design (GhOGhNOOS's indentation-based, English syntax, D-037). If several languages provide the same capability, one row is enough.
The «axis» number points to `docs/CAPABILITY_MATRIX.md`. Status: ✓ implemented, ◐ partial, ○ planned.

## 1. General-purpose languages (language A, language B, language P, language T, language B, language The, language P, language T, language J, language Ch, language Ha, language Khe, language D, language The, language J, language Ch, language Zal, language R, R, language Ha, MATLAB, Visual Basic, language Khe, language D, language Zal, language R, language Ze, language Zhe, language S, language Ze)
| Capability | Where it comes from (idea only) | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Readability and quick start, ceremony-free scripts | language A, language D, language R | top-level statements in a file, indentation, `ghoghnoos run` | 46 | ✓ |
| Static types with local inference | language Ha, language Ch, language T, language T | `let x = 5`; explicit function types | 1 | ✓ |
| Null safety | language Ha, language Ch, language J | null does not exist; `Option[T]` | 2 | ○ |
| Named data structures | language B, language T, language Ch | `struct` with typed fields, named constructor `Point(x: 1, y: 2)` | 8 | ◐ phase 03 |
| Algebraic types and pattern matching | language Ze, language S, language Zhe, language J, language Ch, language Zal | `enum` with data + `match` with exhaustiveness checking | 2 | ◐ phase 03 |
| Collections (list, map) | language A, language B, language T | `[T]` and `Map[K, language S]` with methods (`push`, `has`, `keys`) | 19 | ◐ phase 03 |
| Generics and interfaces | language B, language P, language J, language Ch, language Ze | type parameter `[T]` and `trait` without implementation inheritance | 3, 8 | ○ |
| Ownership and safe memory without GC | language J, language Ch (ARC) | ownership by default, arena, optional `Gc[T]` | 6 | ○ |
| Lightweight concurrency | language T (goroutine), language R (actor), language Ha (coroutine) | `spawn`, `Channel`, `gh.actor` with a supervisor | 14, 15, 16 | ○ |
| Matrix and scientific operations | language Ha, MATLAB, R | `Tensor[T, ...]`, element-wise operators, broadcasting | 19, 11 | ○ |
| Fault tolerance and restart | language R, language Zal | supervisor tree in `gh.actor`, hot reload in development | 16, 55 | ○ |
| Metaprogramming | language Sad, language Ze, language Ha, language Ch, language J | `comptime` and hygienic syntactic macros | 10 | ○ |
| Multiple dispatch | language Ha | dispatch on `trait` (no ambiguous overloading) | 3 | ○ |
| Fast graphical interface | language Khe, Visual Basic | `gh.ui` (window, drawing, events) | 60 | ◐ (primitives ✓) |

## 2. Web (language Zhe, language S, language P, language T, language Khe, WASM, language Zad, another language, language Ta, language Ain, language Ghain, another language, another language)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Running in the browser | language P, WASM | WASM backend + DOM binding | 35 | ○ |
| Page structure and look | language Zhe, language S, language F, language Ghaf, Tailwind, language Sh | a typed DSL for language Zhe/language S inside GhOGhNOOS itself, design tokens (not another framework's ready-made classes) | 49 | ○ |
| Runtime-error-free architecture | language Zad | state + message + view in `gh.ui`; no null and no exception | 60 | ○ |
| Web server | language Khe, another language, language Ghain | `gh.http` (phase 14) | 14 | ○ |
| Declarative interface | another language, language Zad | declarative interface tree in `gh.ui` | 60 | ○ |

## 3. Artificial intelligence and machine learning (language A, R, language Ha, language Sad, language K, Mojo, MATLAB, Wolfram, Chapel, language Ze, Futhark, Halide, Triton, CUDA, OpenCL, SYCL, Taichi, JAX, XLA)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Tensors with shape in the type | Mojo, language Ha, JAX | `Tensor[f32, B, N]`, shape errors at compile time | 11, 19 | ○ |
| Automatic differentiation | JAX | `grad(f)` with comptime on the AST | 64 | ○ |
| GPU kernels from the same language | CUDA, Triton, OpenCL, SYCL, Taichi | `@gpu fn` and SPIR-language Sh/PTX generation (phases 10 and 11) | 17, 39 | ○ |
| Separating the algorithm from the schedule | Halide | `@schedule` for kernels | 17 | ○ |
| Logic and inference | language K, language Sad | `gh.logic` (unification, backtracking) | 25 | ○ |
| Symbolic mathematics | Wolfram, Mathematica, Maple | `gh.symbolic` (expression, simplification, derivative) | 64 | ○ |

## 4. Systems and hardware (language G, language B, language The, language J, language Sad, language A, language L, language M, language Sh, language N, language V, Carbon, Verilog, VHDL, SystemVerilog, Chisel, Bluespec, SystemC, OpenCL language B, CUDA language The)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Native code without a runtime | language B, language Sad, language V | our own x86-64 backend; ARM64 later | 34, 28 | ◐ (x86-64 ✓) |
| Layout and memory control | language B, language Sad | `@repr`, `unsafe`, `Allocator` | 26, 29 | ○ |
| Running code at compile time | language Sad, language A, language N | `comptime` | 10 | ○ |
| Provable correctness | language L/SPARK | `requires`/`ensures` and SMT checking | 12 | ○ |
| Fast numerical computing | language M | contiguous arrays, SIMD | 19, 17 | ○ |
| Hardware description | Verilog, VHDL, Chisel, Bluespec | an `@hardware` subset that generates Verilog | 41 | ○ research |

## 5. Mobile (language Ha, language B, language Ch, language J, language The, another language, XAML, Xamarin)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| One codebase for several platforms | language The (Flutter), Xamarin | `gh.ui` with Android/iOS backends (phase 16) | 37, 60 | ○ |
| Working with platform APIs | language Ha, language Ch | FFI with JNI and language J | 30 | ○ |

## 6. Databases and queries (language Heh, PL/language Heh, T-language Heh, PL/pgSQL, language Y, SPARQL, Cypher, Gremlin, XQuery, Datalog, LINQ, HiveQL, KQL, Flux, PartiQL, PromQL, InfluxQL, CQL, N1QL, DMX, DAX, MDX, Pig Latin)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Typed queries over data | LINQ, language Heh | `from x in xs where ... select ...` checked at compile time, translated to the target language Heh | 24 | ○ |
| Graph queries | Cypher, Gremlin, SPARQL | graph patterns in the same DSL | 24 | ○ |
| Rules and recursion | Datalog | `gh.logic` | 25 | ○ |
| Time series | Flux, PromQL, KQL | windows and aggregation in `gh.data` | 20 | ○ |

## 7. Scripting and automation (language A, PowerShell, Zsh, Fish, Batch, language Zal, language B, language P, Sed, AutoHotkey, AutoIt, AppleScript, VBScript)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Running programs and pipes | language A, PowerShell | `run_cmd` (✓), later `gh.process` with typed pipes | 46 | ◐ |
| Line-by-line text processing | language P, Sed, language Zal | string functions (✓), regex later | 21 | ◐ |
| Objects in the pipeline | PowerShell | a structured pipeline in `gh.process` | 46 | ○ |
| User interface automation | AutoHotkey, AutoIt, AppleScript | `gh.automation` (keys, mouse, windows) | 46 | ○ |

## 8. Scientific and engineering (language M, MATLAB, language Ha, R, Wolfram, Maple, Mathematica, SAS, Stata, Octave, LabVIEW, Modelica, Simulink, SPICE)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Matrices and linear algebra | MATLAB, Octave | `Tensor` and `gh.linalg` | 19 | ○ |
| Statistics and dataframes | R, SAS, Stata | `gh.data` | 20 | ○ |
| Equation-based (non-causal) modelling | Modelica, Simulink, SPICE | `gh.sim` with declarative equations and a solver | 61 | ○ |
| Visual dataflow programming | LabVIEW | a block editor that generates `.gh` | 48, 18 | ○ |
| Physical units in the type | language Zhe, Modelica | `Float[m/s]` and dimension checking | 22 | ○ |

## 9. Functional (language Ze, language Sad, language T, Common language Sad, language Ze, language Zhe, language S, language Zal, language R, language Zad, language Ain, Idris, Agda, Coq, Lean, Gleam, language The, Standard language J)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| First-class functions and closures | all | `fn (x: Int) -> Int: ...` as a value | 4 | ○ |
| Immutability by default | language Ze, language Ze, language Zad | `let` immutable, explicit `var` | 5 | ✓ |
| Data pipeline | language Zhe, language Zal | `x |> f |> g` | 4 | ○ |
| Optional laziness | language Ze | `Lazy[T]` and iterators | 9 | ○ |
| Dependent types and proof | Idris, Agda, Coq, Lean | lightweight contracts (12); a full proof assistant is out of scope | 12, 13 | ○ / ✕ |

## 10. Historical (language Ch, language M, ALGOL, BASIC, language Ha, language L, PL/I, language Khe, Simula, APL, Logo, SNOBOL, BCPL, B, Modula-2, Oberon, language D)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Exact financial decimal | language Ch, PL/I | `Decimal` | 22 | ○ |
| Modules with an explicit interface | Modula-2, Oberon, language L | module = file, explicit `pub` | 10 | ○ |
| Everything is a message, live environment | language Khe | REPL and hot loading in development | 43, 55 | ○ |
| Compact arrays and vector operators | APL | element-wise operators on `Tensor` | 19 | ○ |
| Teaching children with drawing | Logo | `gh.ui` (✓) + a teaching mode | 48 | ◐ |
| Stack-based and very small | language D | a `freestanding` target for bare hardware | 28 | ○ |
| Text pattern matching | SNOBOL | composed patterns in `gh.text` | 21 | ○ |

## 11. Games and graphics (language P, language The, GDScript, language R, GML, AngelScript, HLSL, GLSL, Metal, ShaderLab, WGSL, OpenCL, CUDA)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Shaders from the same language | HLSL, GLSL, Metal, WGSL | `@gpu` and SPIR-language Sh/WGSL/MSL generation | 39 | ○ |
| Game scripting and hot loading | GDScript, language R, AngelScript | `gh.game` with ECS and hot reload | 38, 55 | ○ |
| 2D drawing | GML | `gh.ui` (✓) | 60 | ◐ |

## 12. Security and networking (language A, language B, language The, language J, language T, language G, language A, PowerShell, eBPF language B)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Memory safety | language J | ownership + array bounds checking (✓ in the interpreter) | 6 | ◐ |
| In-kernel program | eBPF language B | a verifier-compatible subset | 33 | ○ |
| Standard cryptography | — | `gh.crypto`, standard algorithms only (rule 4) | 50 | ○ |
| Capability permissions (sandbox) | — | capability and effect system (S3) | 50 | ○ |

## 13. Blockchain (language Zal, Vyper, Move, Cairo, Clarity, Michelson, Pact, Scilla, Yul)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Assets as a non-copyable resource | Move | linear types (ownership without copying) | 6, 40 | ○ |
| Decidable contract without endless loops | Clarity | an `@contract` subset without unbounded recursion | 40 | ○ |
| Provability | Cairo, Michelson | lightweight contracts (12) | 12, 40 | ○ |

## 14. Specialised (ReScript, ReasonML, Pony, Red, Rebol, Factor, Mercury, ATS, Chapel, Janet, Raku, Unison, Ballerina, Roc, Vale, Hare)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Reference capabilities for race-free concurrency | Pony | «read-only/unique» references in the ownership model | 6, 14 | ○ |
| Code with a content-based identity | Unison | incremental cache based on the AST hash (compile speed, D-026) | 44 | ○ |
| Network integration in the language | Ballerina | typed `gh.http` and sequence diagrams from code | 14 | ○ |
| Managing side effects | Roc, Koka | capability and effect system (S3) | 50 | ○ |
| Global parallelism | Chapel | `parallel for` on cores and GPU | 17 | ○ |
| Grammar and parser inside the language | Raku | `gh.grammar` for building parsers | 21 | ○ |

## 15. Markup, data and configuration (data and markup formats: TOML, INI, Protobuf, Avro, MessagePack, CBOR, Markdown, AsciiDoc, reST, SVG, MathML; and configuration, infrastructure and build)
| Capability | Idea source | Design in GhOGhNOOS | Axis | Status |
|---|---|---|---|---|
| Reading/writing data formats | language Ze, language Zhe, TOML, language R, Protobuf... | `@derive(Serialize)` with comptime for all formats | 23 | ○ |
| Typed configuration with validation | CUE, Dhall, Jsonnet, Nix | a `config.gh` file with types and constraints | 45 | ○ |
| Reproducible build | Make, Bazel, Nix | `build.gh` + `ashiyan` | 44, 45 | ○ |
| Document and notebook | Markdown, Mathematica | doc comments and executable `.gh.md` | 47, 43 | ○ |

## New axes added to the matrix
51 interpolated strings (`"x = {x}"`), 52 iterators and generators (`yield`), 53 optional structural typing (shape instead of name), 54 automatic comparison and ordering
(`@derive(Eq, Ord)`), 55 hot code loading in development, 56 structured errors with `?` on `Result`, 57 ranges and slicing (`a[1..3]`), 58 tuples and destructuring
(`let (a, b) = pair`), 59 default values and named arguments, 60 declarative user interface (`gh.ui`), 61 equation-based modelling (`gh.sim`), 62 safe text
templates (language Zhe without injection), 63 time and calendar (Solar Hijri and Gregorian), 64 automatic differentiation and symbolic mathematics.

## Implementation order
Phase 03 (right now): `struct`, `enum` + `match`, `[T]` arrays, `Map[K, language S]`, loops over collections, methods on values (`xs.push(1)`).
Next: `Option`/`Result` and `?`, closures and `|>`, generics and `trait`, interpolated strings, modules. Then the native backend for these, LSP, and self-hosting.

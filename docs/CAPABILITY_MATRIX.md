# Capability matrix (R-086)

**Method:** instead of imitating languages, we turn the list of hundreds of languages into **capability axes**. Each capability is implemented only **once**, coherently, in GhOGhNOOS.
The languages in the table are only **sources of ideas**, not something to copy.

Status: **✓** implemented, **◐** partially implemented or designed in SPEC, **○** planned, **✕** out of scope.
**Status (T00, 2026-11-03):** the last column of every row is the real status; the task list with IDs is in `prompts/master/CHECKLIST.md`. Language-to-language mapping: `docs/CAPABILITIES_BY_LANGUAGE.md`.

## A) Language core
| # | Capability | Idea source | Design in GhOGhNOOS | Status |
|---|---|---|---|---|
| 1 | Static types and local inference | language A, language A, language B, language B, language P | D-027 | ◐ (basic types ✓) |
| 2 | Algebraic types and pattern matching | language T, language T, language A, language The, language J | `enum` and `match` | ✓ (interpreter and native) |
| 3 | Generics and interfaces (typeclass) | language T, language A, language P | `fn f[T: A]`, `struct S[T]`, `trait`/`impl` | ✓ (interpreter and native) |
| 4 | First-class functions, closures, pipeline | language Ch, JS, language The, language Ha | `(a) => expr`, `|>`, map/filter/reduce ✓ (interpreter and native); iterator ○ | ◐ |
| 5 | Immutability by default | language Khe, language T, language D | `let` and `var` | ✓ |
| 6 | Ownership without GC | language A, Hylo, Mojo | D-007 and the D-025 proposal | ◐ |
| 7 | Dynamic type (optional, scripting step) | language The, language J, JS, language Ch | `Dynamic` | ○ |
| 8 | Object-orientation by composition (no implementation inheritance) | language Ha, language Zal, language R | `struct` + methods without classes ✓; `trait`/`impl` ✓ (default trait methods ○) | ◐ |
| 9 | Lazy evaluation (optional) | language T | `Lazy[T]`, iterator | ○ |
| 10 | Metaprogramming at compile time | language Ch, language Khe, language A, language Ze, language Zhe | `comptime`, hygienic AST | ◐ |
| 11 | Value in the type (tensor shape) | Idris, language Zhe, Mojo | `Tensor[f32, 3, 4]` | ◐ |
| 12 | Contracts and lightweight proof (SMT) | language S/SPARK, Dafny, Eiffel | `requires`/`ensures` | ○ |
| 13 | Full proof assistant | Coq, Lean, Agda | — | ✕ (maybe export later) |

## B) Concurrency and parallelism
| # | Capability | Idea source | Design | Status |
|---|---|---|---|---|
| 14 | Threads, atomics, channels | language B, language A | `spawn`, `Channel` | ◐ |
| 15 | async/await | JS, language Zal, language A | `async` | ◐ |
| 16 | Actor and supervisor | language Sh, language J, Pony | the `gh.actor` library | ○ |
| 17 | Data parallelism, SIMD, GPU | CUDA, Futhark, Halide, Triton, Mojo | `@gpu`, `@simd` | ◐ (byte SIMD with SSE2 ✓, D-074: 10GB/s; general @simd and GPU ○) |
| 18 | Reactive and dataflow | Rx, LabVIEW | library | ○ |

## C) Data and text
| # | Capability | Idea source | Design | Status |
|---|---|---|---|---|
| 19 | Arrays and tensors (array programming) | APL, J, BQN, MATLAB, language Zhe | the `[T]` list and `Map` ✓; tensors and element-wise operations ○ | ◐ |
| 20 | Dataframes and statistics | R, Pandas, SAS, Stata | `gh.data` | ○ |
| 21 | Unicode strings, regex, bidi, Persian | language D, Raku, language The | `Str` UTF-8, `gh.unicode` | ◐ (string ✓, string functions ✓, grapheme cluster/word and sentence boundaries with UAX #29 ✓, NFC/NFD/NFKC/NFKD normalisation ✓, full bidi ✓ (UAX #9, BidiTest/BidiCharacterTest), regex ✗) |
| 22 | Exact decimal and units | language Sad, language S, language Ha | `Decimal`, unit types | ○ |
| 23 | Serialisation (language Zad, language Ta, TOML, language Ain, Protobuf, Avro, MessagePack, CBOR) | — | `@derive` with comptime | ○ |
| 24 | Embedded queries (language Ghain, LINQ, language F, Cypher, SPARQL, PromQL, KQL, DAX) | — | a typed DSL with comptime | ○ |
| 25 | Logic and rules | language Ghaf, miniKanren, CLIPS, MiniZinc | `gh.logic` | ○ |

## D) Systems and hardware (depth: `docs/DEPTH_AND_SAFETY.md`)
| # | Capability | Idea source | Design | Status |
|---|---|---|---|---|
| 26 | Raw pointers, layout, union, bitfield | language K, language A, language Khe, language S | `unsafe`, `@repr` | ◐ |
| 27 | inline language G and intrinsics | language K, language A, language Khe | `asm` | ○ |
| 28 | No runtime, bare hardware, MMIO, interrupts | language K, language A embedded, language S, language L | `freestanding`, `@interrupt` | ○ |
| 29 | Custom allocator and arena | language Khe, language M, language K | `Allocator` | ◐ |
| 30 | FFI with language K and language Zal and ObjC, bytecode virtual machines and WASM | all | `extern`, `@export` | ○ |
| 31 | Real-time and deterministic | language S, language A RTIC | no allocation on the critical path | ○ |
| 32 | Writing an operating system kernel and drivers | language K, language A | depth level D5 | ○ |
| 33 | eBPF target | eBPF language K | a verifier-compatible subset | ○ |

## E) Targets and platforms
| # | Capability | Design | Status |
|---|---|---|---|
| 34 | Native x86-64 and ARM64 code | our own backend (phases 04 and 05) | ◐ (x86-64 ✓) |
| 35 | WASM and DOM | WASM backend | ○ |
| 36 | Interop with bytecode virtual machines and .NET | FFI only | ○ |
| 37 | Mobile | phase 16 | ○ |
| 38 | Games: ECS and hot reload | `gh.game` | ○ |
| 39 | Shader languages (HLSL, GLSL, MSL, WGSL, SPIR-language N) | `@gpu` (phase 10) | ○ |
| 40 | Smart contract | WASM target, later EVM | ○ |
| 41 | Hardware (Verilog, VHDL) and PLC (ST, LD, FBD, IL) | generating Verilog and ST from a subset | ○ research |
| 42 | Quantum circuit | library and OpenQASM output | ○ |

## F) Tools and operations
| # | Capability | Design | Status |
|---|---|---|---|
| 43 | REPL and notebook | `ghoghnoos repl`, playground | ○ |
| 44 | Package manager and reproducible build | `ashiyan` | ○ |
| 45 | Build and configuration languages (container, infrastructure and build tools) | **one typed `build.gh` file and a typed configuration DSL instead of dozens of languages** | ○ |
| 46 | Scripting and shell (language V, PowerShell, language Heh) | script mode, process API | ◐ (`ghoghnoos run` with a 14ms cache, `run_cmd`, `exec`, files and folders ✓; shebang and interactive mode ○) |
| 47 | Documentation (Markdown, AsciiDoc, reST) | doc comments and literary `.gh.md` | ○ |
| 48 | Educational block language (Scratch, Blockly) | a block editor in the playground that generates `.gh` | ○ |
| 49 | Markup and styles (language R, language Ze, language Y, language A, Tailwind, language Zhe) | a typed DSL for language R and language Ze, design tokens, a UI library (language Ze frameworks are «libraries», not languages) | ○ |
| 50 | Safety: sandbox and capability permissions | `docs/DEPTH_AND_SAFETY.md` | capability ceiling `caps`; external process sandbox with `gh.biruni` (Landlock + seccomp, fail-closed); memory enclosure with `gh.mohafez` (`mprotect`); secrets in the kernel keyring with `gh.aman`; signed boot chain with `gh.aghaz` | ◐ (real permanent test ✓ in `scripts/security-test.sh`; wiring to `par`/`import` and hardware ○) |
| 51 | Interpolated strings | language The, language B, language P | `"x = \{x}"` | ✓ (interpreter and native) |
| 52 | Iterators and generators | language The, language Ch, language Zal | `yield` | ○ |
| 53 | Optional structural typing | language S, language B | shape matching for `trait` | ○ |
| 54 | Automatic comparison/ordering/printing | language T, language A | `@derive(Eq, Ord, Show)` | ○ |
| 55 | Hot code loading in development | language Sh, language R, GDScript | IDE and REPL | ○ |
| 56 | Structured errors and `?` | language A, language P | `Option`, `Result[T, E]`, `?` | ✓ (interpreter and native) |
| 57 | Ranges and slicing | language The, language B | `a[1..3]` | ○ |
| 58 | Tuples and destructuring | language The, language A | `let (a, b) = pair` | ○ |
| 59 | Named and default arguments | language The, language B, language P | `f(x: 1)` | ◐ (struct constructor) |
| 60 | Declarative user interface | language D, another language, Flutter | `gh.ui` | ◐ (primitives and IDE ✓) |
| 61 | Equation-based modelling | Modelica, Simulink, SPICE | `gh.sim` | ○ |
| 62 | Safe text template | — | language R without injection | ○ |
| 63 | Time and calendar (Solar Hijri/Gregorian) | — | `gh.time` | ○ |
| 64 | Automatic differentiation and symbolic mathematics | JAX, Wolfram, Maple | `grad`, `gh.symbolic` | ○ |
| 65 | Bitwise operators | language K, language A, language B, language Ha | `& | ^ ~ << >>` on Int, shift count checked | ✓ (interpreter and native) |
| 66 | Networking: TCP and HTTP client/server | language B, language Sh, Node | `tcp_connect/listen/accept/send/recv/close`, `http_request` (D-071); only through system calls | ◐ (TCP/UDP IPv4 and IPv6, DNS A/AAAA, HTTP/1.1, https with `gh.web` ✓; X.509 including SAN/KU/EKU, enforcement of EKU/pathLen and DNS nameConstraints; non-DNS GeneralNames and unsupported constraints are rejected fail-closed; non-blocked https in the IDE and the system proxy `https_proxy` with CONNECT (D-092) ✓; other capabilities remain) |
| 67a | Password key derivation and extra hashes: PBKDF2, scrypt, Argon2d/i/id, BLAKE2b/s, BLAKE3, SHA-3/SHAKE | RFC 7914, 9106, 7693, FIPS 202 and the BLAKE3 algorithm description | `gh.kdf`, `gh.argon2`, `gh.blake2`, `gh.blake3`, `gh.sha3` (D-108, D-110, D-111, D-113) | ◐ (official vectors ✓ and in `ci.sh` for KDF/BLAKE2/Argon2/SHA-3/BLAKE3; BLAKE3 with all 35 official vectors and the permanent test `vectors_blake3.gh`/`blake3-test.sh` in `ci.sh` ✓; Argon2 speed with large memory not measured) |
| 67b | Camera and image: V4L2 with YUYV and MJPEG, baseline JPEG decoder | Linux V4L2 and T.81 (specification only) | `camera_*` and `yuyv_to_rgb` in the prelude, `gh.jpeg` (D-106, D-107, D-109) | ◐ (test without a camera ✓; a real camera, the AC path and three-component colour are not tested; the panel is not in the IDE) |
| 67c | ECDH on P-256 with constant-time arithmetic and HelloRetryRequest | RFC 8446, 5903, SP 800-56A | `gh.p256`, `tls.gh` (D-105) | ◐ (RFC 5903, CAVS and Wycheproof vectors ✓; constant-time only at the algorithm level, not timed) |
| 67 | Standard cryptography (hash, MAC, AEAD, key exchange) | language B crypto, libsodium (idea only) | SHA-256, HMAC, HKDF, ChaCha20-Poly1305, X25519 (D-075) | ◐ (official vectors ✓; TLS 1.3 with ECDSA and RSA ✓ (D-076, D-077, D-087); hardware/software AES-GCM (D-095/D-097), TLS_AES_128_GCM_SHA256 and AES_256_GCM_SHA384 (D-099), PCLMULQDQ (D-104), P-256/HRR, KeyUpdate and close_notify/fatal alert, NIST CAVS and Wycheproof vectors (G107) ✓; Ed25519 (D-115, RFC 8032) ✓ and user signing in TLS ○; nameConstraints is implemented only for DNS and other forms are rejected fail-closed) |
| 68 | Audio: recording and playback, WAV | Web Audio, PortAudio (idea only) | `gh.audio`: the system sound server's native protocol over a Unix socket, asynchronous playback and recording, `pcm_from_wav`/`wav_from_pcm` (D-092) | ◐ (Linux with PulseAudio/PipeWire ✓ live; direct ALSA, Windows WASAPI, macOS CoreAudio ○; compressed codecs ○) |

| 69 | Compression (DEFLATE, gzip, zlib, zstd, brotli) | zlib, zstd, brotli | `gh.deflate` with independent encoder and decoder, `gh.zstd` decoder | ◐ (DEFLATE/gzip/zlib ✓ with all 10 levels and 190 checks; zstd ✓ decoder with 252 samples from the system tool and 11 permanent checks, encoder ○; brotli ○) |

## Conflicts: the union of all features is not consistent
Some features contradict each other. So we choose **one coherent core** and hand the rest to a layer, a library or a DSL:
| Conflict | Solution |
|---|---|
| GC or ownership | ownership by default, arena, and optional explicit `Gc[T]`; no global GC |
| Static or dynamic typing | static by default; optional `Dynamic` at the scripting step |
| Exceptions or Result | `Result`, `Option` and `panic`; no exceptions |
| Inheritance or composition | composition and interfaces with default methods; no implementation inheritance |
| Lazy or eager | eager by default; lazy with `Lazy[T]` and iterators |
| Mutable or immutable | immutable by default (`let`), explicit `var` |
| null | none; `Option` |
| Function overloading | none; dispatch through interfaces (clarity and compile speed) |
| Implicit conversion | forbidden (D-022) |
| Textual or syntactic macros | only hygienic syntactic macros (comptime) |
| Runtime reflection | compile-time reflection; runtime type information optional |
| `eval` and monkey patching | only in the interpreter and REPL, inside a sandbox; not in compiled code |
| Global state | discouraged; context and capabilities are passed explicitly |
| Code hardening | optional with `gh.mikhi` (`mikhi_build`, levels 1 to 3); raising the cost of reading, not a claim of being unbreakable |

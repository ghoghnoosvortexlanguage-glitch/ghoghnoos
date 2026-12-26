# Coverage of other languages' capabilities (R-082)

Source: the owner's list of 227 languages. **The goal is not to imitate 227 languages one by one**; the goal is that the user does not go to another language for any legitimate need.
Four coverage tools: (1) the language's own features, (2) embedded DSLs with comptime, (3) compile targets (backends), (4) libraries.

| Category | Examples | Mechanism in GhOGhNOOS | Honest limitation |
|---|---|---|---|
| General | language A, language B, language A, language B, language P, language T, language The, language P, language T | the language core: types, generics, interfaces, closures, modules, async, pattern matching, standard library | a library ecosystem takes years |
| Web | language J, language Ch, language Ha, language The, WASM | an HTTP server in stdlib; a front end with a WASM backend and DOM binding; typed language Khe/language D templates with comptime | frameworks and community |
| Artificial intelligence | language A, language J, R, Mojo, MATLAB, Wolfram | tensors with compile-time shape, autograd, GPU kernels, array operations; symbolic algebra (CAS) later | large specialised libraries |
| Systems and hardware | language Ch, language Zal, language R, language Ze, language Ha, language Khe, language D, language Zal | the `unsafe` layer, inline asm, freestanding, comptime, contracts (`requires`/`ensures`, planned) | — |
| Hardware (HDL) | Verilog, VHDL, Chisel | long-term goal: generating Verilog from a synthesizable subset | **research**; hardware semantics differ from software |
| GPU | CUDA, OpenCL, HLSL, GLSL, ShaderLab | `@gpu` with SPIR-language R, HLSL, MSL, WGSL output (phase 10), and later PTX | every API has its own driver |
| eBPF | eBPF | a compile target for a verifier-compatible subset | the kernel verifier has hard limits |
| Mobile | language P, language T, language P, language Ze, another language | Android and iOS targets and bindings (phase 16), a UI library | native platform interfaces must be bridged |
| Database and queries | language Zhe, language S, Cypher, SPARQL, LINQ, Datalog | an embedded language Zhe engine, typed queries in the language (like LINQ) with compile-time checking, database protocol clients, a Datalog library | PL/language Zhe and T-language Zhe are the databases' own languages and are not replaced |
| Scientific and mathematical | R, MATLAB, language J, SAS, Stata, Octave | numerical library, dataframes, statistics, charts, unit-of-measurement types | very large specialised libraries |
| Games | language Zal, language A, language Zhe, GDScript, GML, Verse | a game library (ECS), script mode with hot reload, same-language shaders | engines (like UE5) through bindings |
| Scripting and automation | language Sh, PowerShell, language S, language Sad, language Zad | script mode (`ghoghnoos run`), process and pipe API, regex, line-by-line processing | not compatible with shell syntax |
| Functional | language Sh, language Ta, language Ain, language Ghain, language F, language Ghaf | algebraic types, pattern matching, closures, immutability by default, interfaces; actors with `spawn`, channels and a supervisor | full dependent types (Idris, Agda) are currently out of scope |
| Logical | language K, Datalog, miniKanren, CLIPS | the `gh.logic` library (unification, backtracking, rules) | it is not language K's native syntax (can be added with macros) |
| Historical | language G, BASIC, language L, language M, APL, language N, language V | readable and Persian words (a BASIC feel), REPL, array operations (APL), AST as data at comptime (language V), a decimal type `Decimal` (language G) | we have no source compatibility |
| Specialised | language Heh, smart contract languages and configuration tools | a WASM target for smart contracts, EVM later, a typed configuration DSL | every blockchain needs its own VM and runtime |
| Markup and data | language Khe, language Y, language D, language A, language B, TOML, Markdown, SVG, LaTeX | parsers and writers for all of them in stdlib, typed language Khe/language D/SVG templates | LaTeX is out of scope (maybe a typesetting library later) |
| Quantum | Q#, Qiskit, OpenQASM, Quil, Silq, Cirq | a circuit library and simulator, OpenQASM and Quil output | real hardware only through cloud APIs |

## Honest conclusion
- **For the majority of general, web, game, AI, systems, mobile and scripting needs**, one language is enough.
- **Completely replacing** languages tied to a platform or hardware (PL/language Zhe, Verilog, language Heh) is not realistic; for those we build targets and libraries, not imitations of the language.
- Each row of the table also carries a **time risk**; the execution order is in the `prompts/` phases.

## Categories of the second list (R-089)
| Category | Examples | Mechanism | Honest limitation |
|---|---|---|---|
| Web design frameworks | language Sad, Tailwind, Bulma, MUI, Ant Design, shadcn | **these are libraries, not languages.** Our own UI library and design tokens; language Khe and language D output | imitating one specific framework is not the goal |
| language D preprocessors | language P, language T, language The, language J, language Ch | a typed language D DSL with variables, modules and inheritance at comptime | — |
| Markup | language Khe, language Y, SVG, MathML, Markdown, AsciiDoc | parsers, writers and typed templates | — |
| Serialisation formats | language A, language B, TOML, INI, Protobuf, Avro, MessagePack, CBOR | `@derive(Serialize)` with comptime for all | some formats need a separate schema |
| Configuration and infrastructure | configuration, infrastructure and build tools | **a typed configuration DSL inside GhOGhNOOS itself** that generates language A/language B | the tools themselves are still needed; only their writing language becomes one |
| Build systems | Make, CMake, Meson, Bazel, Gradle | a typed `build.gh`; building language Ch/language Zal only through FFI and compiler invocation | we do not replace CMake and Gradle, we work around them |
| PLC and industrial | Ladder Logic, Structured Text, IL, FBD, LabVIEW, Simulink, Modelica | generating ST from a provable subset; a simulator | **research**; it needs standards and real hardware |
| More queries | HiveQL, KQL, PromQL, InfluxQL, DAX, MDX, CQL, N1QL, PartiQL, Gremlin | a typed query DSL + a query string generator | each data engine has its own protocol |
| Blockchain | language Heh, Vyper, Move, Cairo, Clarity, Michelson, Yul | a WASM target, EVM later | each chain has its own VM |
| Security and networking | language Zal, eBPF language Ch, language A, language B | the D3 and D4 layers, an eBPF target, a sandbox | — |
| Proof assistants | Coq, Lean, Agda, Idris | value types and SMT contracts | full proof is out of scope |
| Data-parallel languages | Futhark, Halide, Triton, SYCL, Taichi, Chapel | `@gpu`, `@simd`, tensors, a separate schedule at comptime | — |
| Educational and block-based | Scratch, Blockly, Processing, Logo | a block editor that generates `.gh` | — |
| Legacy and niche market | ABAP, Apex, ColdFusion, ActionScript | **they are not replaced** (tied to a vendor platform) | — |
| Code decoration and hardening | external obfuscation tools | `gh.mikhi` with two separate modes: a decorative role (stylesheet-like SVG) and three hardening layers (names, data, integrity checking) with `mikhi_build` | any executable code on an attacker's machine is ultimately readable; the goal is to raise the cost, not to be unbreakable |

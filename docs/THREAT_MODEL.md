# GhOGhNOOS Language Threat Model (G1706)

This document sits next to `docs/DEPTH_AND_SAFETY.md`: that document says what mechanism each layer has and how well it has been tested; this document says against whom, in what way and with what assumptions. Wherever a layer is incomplete, it is in the "Known risks" section and is written as "open".

## 1. Assets

| Asset | Why it matters |
|---|---|
| Source code and the built binary | Tampering with it means running arbitrary code as the user |
| Secrets (key, password, token) | Leaking them is worse than any of the multi-layer defenses |
| User data on disk and in memory | Confidentiality and integrity |
| Supply chain (`gh.*` libraries, modules, build tools) | Most real attacks come from poisoned dependency code |
| Correctness of program output | A silently wrong result is more dangerous than a crash |

## 2. Trust boundaries

| Boundary | What crosses it | Assumption |
|---|---|---|
| External input ← program | Command-line arguments, environment variables, files, network data | All untrusted; must be validated (S1, S6, S17) |
| Module/library ← program | Code and declared effects | Untrusted; the capability ceiling and a module without `caps` stop hidden effects (S3) |
| Program ← operating system | syscall, file, network, process | Only through the official interface; closed in sandbox mode (S6) |
| Compiler ← binary | Generated code | The build chain decides; reproducible builds, signatures and transparency log (S7, S13, S14) |
| Binary ← memory and stack | Return address, stack frame, heap blocks | Local attacker tampering with memory (S5, S11) |
| Secret ← output and run time | Printing, formatting, comparison, branching | Must not leak out or change timing (S2, S12, S16) |

## 3. Adversaries

| ID | Adversary | Capability |
|---|---|---|
| A1 | Poisoned code in a module or library | Runs in the same process, but the capability ceiling stops it from going beyond it |
| A2 | Malicious input | A tampered file or package to the parser, checker, data libraries or the program's server |
| A3 | Local attacker who manipulates process memory | Writing to the stack and heap through a bug or a debugging tool |
| A4 | Supply-chain attacker | Replacing the binary, replacing the release log, rolling back to an old version |
| A5 | Side-channel attacker | Timing measurement, cache response, energy consumption |
| A6 | Network attacker | Tampered packets, source spoofing, message replay |
| A7 | Program without a ceiling | A program or library that touches files, the network or processes without permission |

## 4. Coverage of each layer

The layers are separated by scope: **S1–S8, S11–S14, S16 and S17 belong to the language itself** (compiler, type system, runtime) and are active in every program; **S9, S10, S15, S18, S19 and S20 belong to the libraries** (`gh.*` packages) and protect a program only when it imports that package.

| Layer | Against whom and what it stops | Open point |
|---|---|---|
| S1 Language | Undefined behavior, out-of-bounds access, overflow, a forgotten `match` case | Closed: full review of all intrinsics done — every built-in implemented in both engines, raw intrinsics behind the `unsafe` gate, boundary inputs match (`scripts/intrinsics-test.sh`, G1707) |
| S2 Types and secrets | A5, A1: secret leakage through printing, interpolation, `dyn`, operators and conversions; comparison only constant-time | Zeroing on free, typestate, `requires`/`ensures` |
| S3 Capability and effect | A1, A7: every library and module only has effects up to the main file's `caps` ceiling | Per-function ceiling, fine-grained effects (`fs.read` versus `fs.write`), `par` package ceiling |
| S4 Verification | Logical error at comptime; a project with a false condition does not compile | Contracts with SMT |
| S5 Code hardening | A3: W^X, zeroing memory on allocation, stack guard (canary), shadow stack | CFI, hardware CET, PIE and ASLR, RELRO, page guard |
| S6 Runtime isolation | A7, A2: the jailed process sees only the binary's folder; network, fork, mount and ptrace are closed | sandbox in Windows and macOS, and isolated execution of extensions |
| S7 Supply chain | A4: SBOM, package signature, reproducible build, transparency log | Dependency hash lock (there are zero dependencies) |
| S8 Process | A2: disagreement between interpreter and native binary, crash or hang on manipulated input | Closed: continuous deterministic fuzzer in CI (G1705) — 50 generated programs compared between the two engines and 200 mutated inputs, no crash or hang (`scripts/fuzz-test.sh`, run by `scripts/ci.sh`) |
| S9 In-process isolation | A1: separate memory compartment (`gh.mohafez`, `mmap` + `mprotect`); accessing a sealed compartment dies with `SIGSEGV`; bounds and alignment are checked; permanent test `scripts/security-test.sh` | Connecting to `par` packages, hardware protection key (pku), isolating `unsafe` code inside a compartment |
| S10 Safe FFI | A1: running external code in a separate process with Landlock and seccomp (fail-closed, code 126), `no_new_privs`, timeout and kill, input/output ceiling, path and argument validation, structured output and BLAKE3 hash (`gh.biruni`); permanent test `scripts/security-test.sh` | Library-level boundary (not connected automatically to `import`), in-process call |
| S11 Memory tagging | A3: invalid free and double free in `--memcheck` mode | Hardware tagging, enabled automatically in debug |
| S12 Side channel | A5: secret-dependent branch and index is a compile error; branchless `secret_select` | Speculative-execution barrier, statistical timing test |
| S13 Binary integrity | A4: Ed25519 signature of the binary and a chained transparency log with rollback protection | Signature check on module and extension load |
| S14 Compiler verification | A4: reproducible build and equality of interpreter and native output | Translation validation for optimizers |
| S15 Trusted execution environment | A3, A5: keeping secrets in the kernel process keyring (`gh.aman`: `add_key`/`keyctl`), rotation/revocation, child isolation after fork, hardware device detection; permanent test `scripts/security-test.sh` | Hardware sealing (this machine has no TPM/SGX/TDX/SEV/TEE device and it is rejected with an explicit `Err`) |
| S16 Data privacy | A5: wiping `Secret[Bytes]` and `Secret[Str]` | Default encryption of data on disk |
| S17 Integrity monitoring | A3: chained audit log for every error, panic, canary violation and shadow stack violation; fail-closed | Page guard, capability-violation reporting |
| S18 Secure boot | A4: Ed25519-signed boot chain + chained BLAKE3 measurement (PCR) + version rollback protection (`gh.aghaz`); rejects tampering, reordering, removing/adding a stage, version rollback and a wrong key; permanent test `scripts/security-test.sh` | TPM measurement (this machine has no TPM device and `aghaz_tpm_extend` rejects with an explicit `Err`), connection to freestanding/UEFI boot |
| S19 Post-quantum cryptography | A6: classical and post-quantum combination (X25519 + ML-KEM) with an algorithm-agile interface | Extension to the TLS layer and signatures |
| S20 Tree lock | A4, A1: virtual tree of 10^51 points in 10^15 dimensions (`gh.derakht`); dimension chain where each dimension is built only from the previous dimension's unlock key; eight types with independent seeds and dimensions of 10^12 to 10^15; unlocking with constant-time comparison | Permanent test in CI (currently a manual test), resistance to side-channel attacks on hash timing |

## 5. Known risks (open)

The risks below are separated by scope: language risks apply to every program (compiler, type system, runtime); library risks apply only to programs that import the named `gh.*` package.

### Language (compiler, type system, runtime)


- **Capabilities are at the program level, not the function level.** A library that has `caps` in its file cannot yet declare a finer ceiling for each function or `par` package.
- **There is no page guard, PIE, ASLR or CFI.** W^X, canary and shadow stack stop simple memory tampering, not a professional exploit.
- **Compile speed has not reached the T13 targets.** Details and real numbers are in `docs/COMPILE_SPEED.md` and `bench/compile-results.txt`.
- **File and network access control is not at the language level.** Apart from the S6 isolation, transient policy is left to the operating system.
- **A library layer is opt-in.** A program that does not import a `gh.*` package does not get that layer; the language itself provides S1–S8, S11–S14, S16 and S17 only.

### Libraries (`gh.*`)

- **S9, S10, S15, S18 are implemented and tested at the library level, not at the hardware or compiler level.** `gh.mohafez` uses `mprotect`, not a hardware protection key, and is not connected to `par`; `gh.biruni` is an external-process sandbox but the compiler's `import` does not use it automatically; `gh.aman` relies on the kernel process keyring and has no hardware sealing; `gh.aghaz` is software measurement and has no TPM/UEFI. The permanent test of these four libraries is connected to `ci.sh` via `scripts/security-test.sh` (59 checks per engine); the real sandbox and page-fault tests use real helper binaries.

## 6. Testing and review

After every change to the compiler or the libraries, these gates are run and their result is read from the script's own output:

- `bash scripts/build.sh` — build the compiler and the native binary.
- `bash scripts/run_tests.sh` — the language test suite.
- `bash scripts/memcheck-test.sh` — memory tagging, stack guard, shadow stack and audit log.
- `bash scripts/crypto-test.sh` — official cryptography test vectors and equality of interpreter and native code.
- `bash scripts/difftest.sh` — interpreter/native differential test and manipulated inputs.
- `bash scripts/intrinsics-test.sh` — review of all built-ins and raw intrinsics (G1707): every built-in implemented in both engines, raw intrinsics behind the `unsafe` gate, boundary inputs match in both engines.
- `bash scripts/fuzz-test.sh` — continuous deterministic fuzzer (G1705): 50 generated programs compared between interpreter and native binary and 200 mutated inputs, no crash or hang.
- `bash scripts/names-check.sh` and `bash scripts/i18n-test.sh` — consistency of messages.
- `bash scripts/ci.sh` — all repository gates in order.

## 7. Out of scope

- Hardware and the operating system kernel are assumed to be sound; if they are not, layers S6, S17 and S18 (the software boot chain `gh.aghaz`) are the line of defense.
- Physical attacks, social engineering and denial of service (DoS) are out of scope.
- "100% secure" is not claimed; every layer has known failure modes and this document exists to make them visible.

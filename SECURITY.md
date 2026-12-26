# GhOGhNOOS Language Security

The security layers, trust boundaries, adversaries and remaining risks are listed in `docs/THREAT_MODEL.md`; each layer's implementation and tests are in `docs/DEPTH_AND_SAFETY.md`. The layers are separated by scope: S1–S8, S11–S14, S16 and S17 belong to the language itself, and S9, S10, S15, S18, S19 and S20 belong to the `gh.*` libraries.

## What is checked on every change

- `scripts/intrinsics-test.sh` — review of all built-ins and raw intrinsics: every built-in is implemented in both engines, every raw `__*` intrinsic is behind the compile-time `unsafe` gate, and boundary inputs on string and code-point built-ins fail cleanly with the same bytes in interpreter and native binary (G1707).
- `scripts/fuzz-test.sh` — continuous deterministic fuzzer: 50 generated programs must print the same in interpreter and native binary, and 200 mutated source inputs must get code 0 or 1 from the compiler with no crash or hang (G1705); run by `scripts/ci.sh`.
- `scripts/security-test.sh` — the four library security layers (S9, S10, S15, S18) in both engines.
- `scripts/memcheck-test.sh` — memory tagging, stack guard, shadow stack and audit log.
- `scripts/crypto-test.sh` — official cryptography test vectors and equality of interpreter and native code.
- `scripts/ci.sh` — all repository gates in order.

## Hardening available to programs

- `caps` line in the main file: sets the ceiling for filesystem, network, process, environment, time, device and `unsafe` effects; any builtin outside the ceiling is a compile error, in the file and in imported modules.
- `Secret[T]`: printing, interpolation, `dyn`, operators and conversion to a plain type are compile errors; comparison is constant-time with `secret_eq`; wipe with `secret_wipe`.
- `ghoghnoos run --sandbox` (Landlock and seccomp before exec, fail-closed), plus `--allow-ro <dir>`, `--allow-rw <dir>` and `GH_SANDBOX=1`.
- `build --sign <key>` / `verify` for Ed25519-signed binaries, `build --sbom`, `selfcheck` for reproducible builds, and `GH_AUDIT_LOG=<file>` for the chained audit log.
- Library packages: `gh.mohafez` (in-process compartments), `gh.biruni` (safe external process), `gh.aman` (kernel keyring secrets), `gh.aghaz` (signed boot chain), `gh.derakht` (tree lock).
- `--memcheck` for software memory tagging and stack/shadow-stack checks.

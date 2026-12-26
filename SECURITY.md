# GhOGhNOOS Language Security Policy

This document explains how to report a vulnerability and the disclosure policy. The map of security layers and open risks is in `docs/THREAT_MODEL.md` and `docs/DEPTH_AND_SAFETY.md`; before reporting, looking at the "Known risks" section helps avoid re-reporting something that is already open.

## What is in scope

- Incorrect or unsafe code produced by the compiler (overflow, out-of-bounds access, undefined behavior, bypassing type checks).
- Bypassing the `caps` capability ceiling, the `--sandbox` isolation, `Secret[T]` protection, the stack guard or the shadow stack.
- Flaws in the integrity tools: `build --sign`, `verify`, `tlog-verify`, `audit-verify`, `--sbom`, `selfcheck`.
- Flaws in the cryptography implementation or the `gh.*` libraries (test vectors, non-constant-time comparison, weak random number generation).
- Secret leakage through error messages, the audit log, help text or standard output.
- Compiler hang or crash on manipulated input (or, where reachable, writing a file in an unwanted place).

## How to report

- Send the report **privately** to the maintainer by email at **ghoghnoosvortex@gmail.com**. The project website is https://www.ghoghnoosvortex.com/ghoghnoos. Do not put it in a public report or public issue before it is fixed.
- Include with the report: the version or full change identifier (commit), architecture and operating system, a minimal input file, the commands, the actual output and the estimated impact.
- If possible, test with your own account and data and do not target other people's data.

## Timeline

| Stage | Time |
|---|---|
| Acknowledgement of receipt | 72 hours |
| Initial assessment and severity | 7 days |
| Fix or fix plan | 90 days (shorter for critical issues) |
| Coordinated disclosure | After the fix is released, crediting the reporter if they wish |

## Out of scope

- Physical attacks and social engineering.
- Denial of service without a real flaw.
- Old versions before the latest secure release.
- Damage caused by hardware or the operating system kernel on which GhOGhNOOS itself runs.
- Risks listed as open in `docs/THREAT_MODEL.md` (reports that improve them are welcome, but they are not counted as new vulnerabilities).

## What users can do today to harden

- Write a `caps` line in the program's main file so that the program and its libraries only touch the declared capabilities.
- Run untrusted programs with `ghoghnoos run --sandbox` and the fewest `--allow-ro` permissions.
- Sign binaries with `build --sign` and check them with `verify`, and keep the output of `--sbom`.
- Use `Secret[T]` for secrets and compare/select with `secret_select`.
- Turn on `GH_AUDIT_LOG` and verify the chain with `audit-verify`.

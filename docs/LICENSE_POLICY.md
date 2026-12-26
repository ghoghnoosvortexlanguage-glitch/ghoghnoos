# License and Community Policy (R-090)

**Status: draft, not reviewed by a lawyer.** Before public release it must be reviewed by a qualified lawyer.

## Project owner's decision
The language is **proprietary**: everyone has **free access and use**, but **no right to modify**. This replaces the previous decision (Apache-2.0).

## What is free
- Using the compiler, libraries and tools for any purpose, even commercial.
- Programs you write with GhOGhNOOS are **yours**: put any license on them, sell them or publish them.
- A built executable may contain pieces of the Runtime (parts of the standard library) **unmodified** and be distributed with your program
  (this exception is needed so that program output is not tied to our license).

## What is prohibited
Modifying the software, making a fork, distributing a modified version or the tool itself (outside the official channel), reverse engineering (except what the law expressly allows),
providing the compiler as a service to others without a separate agreement, and using the name and logo (`TRADEMARK.md`).

## A community without the right to modify
- **Feedback, bug reports, proposals (RFC) and questions and answers** are open.
- **User packages** (`par` in the official repository) are the user's own code and carry their own license; so the community can build libraries and programs without changing the main tool.
- Code contributions to the compiler itself only under a separate written agreement (rights assignment or CLA).
- Wherever `prompts/` says "open source", "open-source repository" or "code contribution", interpret it according to this document: **the public repository is only for documentation, specifications,
  samples and compatibility tests**, not the compiler source.

## Access to the source (open decision: D-031)
Default: the **source is private** and only executables and documentation are published. Next option: publishing the source **read-only only** (source-available)
without the right to modify, which raises trust but the license above still prohibits modification.

## Honest warnings
1. **Trust and growth:** closed languages without the right to modify grow more slowly and some developers avoid them. Compensation: public documentation and specifications,
   free executables, public tests, community packages, and read-only source if desired.
2. **Trust in the binary:** when the source is closed, users have to trust the executable. Compensation: reproducible builds, signed releases and public hashes (R-051).
3. **Independent reimplementation:** the license only restricts your code. Legal prevention of writing an independent compiler for the same syntax and semantics is not always possible
   (the law on languages and APIs varies between countries and is ambiguous). Trademark protects the name and logo. Be sure to check this with a lawyer.
4. **Capabilities are not copyrightable, but they can be patented:** the idea of a capability is free and we do not copy anyone's code (R-034), but some algorithms and codecs
   are patented (for example H.264, H.265, AAC). For media, start with royalty-free formats (AV1, VP9, Opus, FLAC, Vorbis) and handle the rest after legal review.
5. **Source files:** as long as the source is not public, a license header in files is not needed; a single copyright line is enough.

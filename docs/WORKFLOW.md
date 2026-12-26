# Fast way of working (path M1 and after it)

## Order up to M1 (language only)
01 verification, 02 design, 03 front end, 04 IR and x86-64, 05 (static and dynamic ELF for Linux x86-64 only),
06 library core, the network and HTTP subset of 14, the language A subset, simple compression and database from 15.

## After M1 (at the same time)
- Path A (language): 07 self-hosting, the rest of 05 (PE, Mach-O, ARM64, web binary), 08 tools, 09, 10, 11, 12, 13, 14, 15, 16, 17, 18.
- Path B (site): prompts/master/LEGACY_PHASES.md (phase 19) and CHECKLIST G2506 with fix-on-the-spot.
- Both paths in separate branches and worktrees; merge when ci.sh is green.

## Parallel work
`scripts/new-worktree.sh <branch-name>` creates a separate working folder next to the project. In each folder take a separate Claude Code session.
Run phases that do not conflict in files (for example 09 platform and 13 cryptography) at the same time.

## Public release gate of the site (R-066)
24-hour stability test, network-input fuzz, security review, backup and rollback plan,
a separate staging environment, and a locked compiler version.

# Identity of the GhOGhNOOS language

«The GhOGhNOOS language» (GhOGhNOOS Language) is the official name of this language. The name «Simurgh» was set aside for the owner's other
projects (operating system, language model, site section) so that nothing collides.

## Latin name (owner decision, D-112; replaced the previous Latin name in D-023)
> **The correct spelling, and the only allowed spelling:**
> - **`GhOGhNOOS`** for the display name: documentation text, file headers, messages, titles, logo and official texts.
> - **`ghoghnoos`** (all lowercase) for the technical name: command, files and folders, packages, extension identifier, variables and paths.
>
> This spelling is exactly this. The old spellings «Qoq‑noos» and «qoq‑noos» (in this document deliberately written with a non-breaking hyphen so automatic replacement does not break them; in the old files themselves they had no hyphen) are **wrong** and must not be written in any new file, document, test,
> message or report. Any AI or tool working on this project should read this paragraph before writing any Latin name.
> The Persian name is always `ققنوس`.

Status: the switch is complete (2026-12-06). No file, folder, message, catalog, document, prompt or site page carries the old spelling;
`bash scripts/names-check.sh` is green across the whole repository, and any return to the old spelling is rejected in review.

«Phoenix» is deliberately not used as the Latin name, because a well-known web framework with
the same name exists in the language B community and it would muddle search results and trademarks.

## Dedicated names of the parts
| Part | Name | Description |
|---|---|---|
| Language and compiler | `ghoghnoos` | the main command |
| Program file extension | `.gh` | the only allowed extension; `.qq` is rejected with a migration message |
| Package manager | `ashiyan` (nest) | the GhOGhNOOS nest; in the legend the firebird burns in its nest and is reborn |
| Each package | `par` (feather) | the unit of code distribution |
| Central package repository | `qaf` (temporary) | the final name is decided later (D-024) |
| Standard library | `gh.std` | ships with the language itself |
| Integrated libraries | `gh.*` | for example `gh.gpu`, `gh.ai`, `gh.audio` (the `ghoghnoos` prefix stays unchanged) |

## Principles
- The language, the compiler, the standard library and the tools **are free for everyone to use but may not be modified** (LICENSE and docs/LICENSE_POLICY.md).
- The name «GhOGhNOOS» and the official logo are governed by `TRADEMARK.md`.
- The format of the package manifest file is decided in stage 3.

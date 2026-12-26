# Phase 0 — gaps and site rebuild roadmap (G3020)

Date: 2026-12-15. Status source: `ghoghnoos-lang/prompts/master/CHECKLIST.md`.
This document summarises `ROUTES.md`, `DATA.md` and `GH_STATE.md`.

## Mapping table: requirement ← GhOGhNOOS id

| Phase 1 and 1-b requirement | Id | Status in CHECKLIST today |
|---|---|---|
| Concurrent HTTP server, router, cookies | G607, G602 | **open** — G602 (spawn/join/channel/select) and G607 (concurrent server + benchmark) are both `[ ]` |
| Form, multipart body and compression | G1202, G1201 | **open** — G1202 `[ ]`; G1201 not found in the checklist |
| Embedded database with recovery after power loss | G1208 | **open** |
| Password hash, HMAC, token | G1103, G1101, G803 | G1103 and G803 **done**; G1101 (AES/GCM) **open** |
| HTTPS client (payment gateway, Google sign-in) | G101–G112 | partly done (`gh.web`/`gh.tls` work); several items open |
| Unicode, Persian and the Solar Hijri calendar | G805, G802 | **done** (normalization, grapheme clusters, bidi, Solar Hijri, time zone) |
| Declarative user interface and typed SVG | G1802, G1407 | **open** — today we only have a static document builder (`gh.page`) |
| Browser target: web binary and generated loader | G908, G1406, G2807 | **open** |
| Image processing (complete decoder/encoder) | G1206 | **open** |
| Graphics and GhOGhNOOS 3D | G1501–G1507 | **open** |
| Audio and audio mixing | G1408 | **open** |
| Performance (SIMD and data parallelism) | G1601, G2203, G609 | **open** |

## Phase 0 conclusion

- **Today, with no new gap:** the pages `/ghoghnoos` (8 languages), `/ghoghnoos/learn` and
  the style guide are **generated** with GhOGhNOOS itself; the GhOGhNOOS HTTP server was built and tested too.
- **A live replacement of the site is not possible because:** concurrent serving (G607/G602), the browser target
  (G908/G1406/G2807) and the database (G1208) are open. Serving the site with the current single-connection server
  can make requests wait behind each other.
- **The site's files were not touched in this round.** Removing the current stack before the replacement is ready
  takes the live site down.

## Order of next work (per T25 path B)

1. G3021 phase 1: closing the gaps above; first G602/G607 (concurrency and server), then
   G1208 (database) and G1202 (form/multipart).
2. G3022 phase 1-b: web target (`build --target web`).
3. G3023 phase 2: design and identity; G3024 legend; G3025 thirty languages.
4. G3026 phase 3: moving route by route with a one-line rollback path.
5. G3027 phase 4: replacing the placeholders with Azar and Azar-Bina.
6. G3028 security review of every route before the switch.

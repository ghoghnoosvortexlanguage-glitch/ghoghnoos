# Phase 0 — status of the GhOGhNOOS language for the site (G3020)

Date: 2026-12-15. Read only; source: `ghoghnoos-lang/`.

## What the language has today

- `language/lib/gh/` — 54 modules, including:
  - `json`, `csv`, `regex`, `strings`, `locale`, `table`, the iteration ones (`iter`, `lists`, `collections`, `hashmap`, `sets`, `queue`)
  - `unicode` + `unicode_data` (grapheme clusters, word breaking, normalization, bidi), `time` (Solar Hijri/lunar, time zone)
  - `crypto`, `argon2`, `kdf`, `ed25519`, `p256`, `mlkem`, `sha3`, `blake2`, `blake3`, `rand`
  - `tls`, `x509`, `web` (HTTP/HTTPS client), `http_server` (basic HTTP/1.1 server, 159 lines)
  - `fs`, `process`, `os_linux`, `mem`, `deflate`, `zstd`, `jpeg`, `audio`
  - `page`, `site_style`, `style` (page document builder and site style guide)
  - `money`, `units`, `geo`, `matrix`, `graph`, `interval`, `mikhi`, `shared`, `test`
- `language/tools/` — site tools:
  - `site_page.gh` → eight `/ghoghnoos` pages (each 25–29 kilobytes) and the style guide (6.3 kilobytes)
  - `learn_page.gh` → `learn.fa.html` (1.6 megabytes, 459 tutorial samples)
  - `package.gh` → the download package
- 30 message catalogs in `language/i18n/`.

## Measured in this round

- `examples/http_server.gh` was built with `bin/ghoghnoos build` (120,440 bytes) and answered on
  `127.0.0.1:3999`: `/health` → `{"ok":true}` and `/hello?name=ghoghnoos` →
  «سلام ghoghnoos».
- `scripts/names-check.sh`: green (737 files, no other language's names).

## Shortcomings for a live site

- The current server answers one connection at a time (no concurrency, no router and cookies).
- There is no browser target (web binary, access to the DOM and canvas); so the interactive pages
  of the current stack cannot be replaced yet.
- There is no embedded database or transaction; data is in JSON files.
- Symmetric encryption (AES/GCM) and complete image/graphics/audio processing are open.

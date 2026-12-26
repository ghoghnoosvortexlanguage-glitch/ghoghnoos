# Phase 0 — site data map (G3020)

Date: 2026-12-15. Read only.
Source: `data/`, `lib/db.ts` and a search for file names in `lib/`.

## Today's storage shape

- Data path: `DATA_DIR` or `data/` at the run root (`lib/db.ts:32`).
- Each "table" is a JSON file in `data/`; reading has a 500-millisecond short cache
  (`CACHE_TTL = 500`, `lib/db.ts:44`).
- Writing is atomic: write to a temporary file and then rename over the main file
  (`lib/db.ts:76-82`); there is no inter-process lock.
- Secrets and sensitive files are written with permission 0600 (`lib/db.ts:277,706`).

## JSON tables — 29 files in the root of `data/`

`admins`, `aiLogs`, `aiModels`, `banners`, `categories`, `character-catalog`,
`chatThreads`, `coupons`, `lists`, `media`, `messages`, `model3d-notify`, `orders`,
`pages`, `presence`, `products`, `reviews`, `settings`, `shipping-postex-cache`,
`shipping`, `simorgh-api-keys`, `simorgh-api`, `simorgh-safety`, `simorgh`, `stats`,
`usdtRate`, `users`, `webhooks-state`, `webhooks` (each `.json`).

The largest: `stats.json` 160K, `aiLogs.json` 100K, `shipping-postex-cache.json` 96K,
`webhooks-state.json` 72K, `character-catalog.json` 72K, `products.json` and `pages.json`
16K each.

## Media and large folders (total `data/` ≈ 15 gigabytes)

| Folder | Size |
|---|---|
| `data/model3d` | 9.3G |
| `data/simorgh-media` | 3.1G |
| `data/rig-studio` | 1.9G |
| `data/model3d-orphans` | 635M |
| `data/simorgh-tts` | 63M |
| `data/uploads` | 62M |
| `data/apps-runtime` | 11M |
| `data/model3d-requests` | 3.2M |
| `data/model3d-deleted` | 2.2M |
| `data/ai-gen`, `simorgh-avatar`, `simorgh-memory`, `simorgh-collect*`, `logs`, `sources-signing` and the rest | less than 1M each |

## What the GhOGhNOOS implementation must cover

1. Reading and writing JSON (existing: `gh.json`).
2. Atomic rename on the same filesystem (existing: `gh.fs` and system calls).
3. Locking for concurrent writes (open: G1208 database, G602 concurrency).
4. Passwords and sessions (Argon2id exists; token/HMAC and symmetric encryption open: G1101).
5. File upload and size limit (open: form and multipart body).
6. Storing multi-gigabyte media on disk, not in memory.

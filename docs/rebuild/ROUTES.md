# Phase 0 — site route map (G3020)

Date: 2026-12-15. Read only; no file of the site code was changed.
Source: direct count of the project tree in `/home/sadegh/karafzar` (`app/` and `lib/` folders).

## Pages — 54 routes (`page` file)

Marketing and store family (9):
`/`, `/about`, `/contact`, `/developers`, `/products`, `/products/[slug]`,
`/compare`, `/wishlist`, `/p/[slug]`.

Authentication (2):
`/auth`, `/auth/reset`.

3D, animation and photos (6):
`/3d`, `/3d/character`, `/animations`, `/model3d/[id]`, `/model3d/[id]/studio`, `/photomix`.

Artificial intelligence (4):
`/ai`, `/ai/api`, `/ai/os`, `/ai/sources`.

Account and payment (3):
`/dashboard`, `/profile`, `/payment/result`.

Panel (30):
`/[panel]` and twenty-nine subroutes:
`ai`, `animations`, `audit`, `banners`, `categories`, `chat`, `coupons`, `edge`,
`inventory`, `lists`, `media`, `messages`, `model3d`, `orders`, `pages`, `pages/[id]`,
`pages/new`, `photomix`, `products`, `products/[id]`, `products/new`, `reviews`, `rig`,
`settings`, `shipping`, `simorgh`, `simorgh-train`, `users`, `webhooks`.

Total: 9 + 2 + 6 + 4 + 3 + 30 = 54.

## Response handlers — 159 files (229 handler functions)

Of these 159, 154 are under `app/api/` and 5 elsewhere:
`app/ghoghnoos`, `app/ghoghnoos/learn`, `app/uploads/[...path]`,
`app/downloads/ghoghnoos`, `app/auth/logout`.

Number of functions by request method:
GET 89, POST 93 (90 asynchronous + 3 synchronous), PUT 25, DELETE 22.

| Group under `app/api/` | Route count |
|---|---|
| `admin` | 72 |
| `simorgh` | 21 |
| `model3d` | 15 |
| `auth` | 14 |
| `internal` | 3 |
| `chat` | 3 |
| `banners` | 3 |
| `ai-gen` | 3 |
| `shipping` | 2 |
| `reviews` | 2 |
| `profile` | 2 |
| `payment` | 2 |
| `studio-render`, `stats`, `site-skin`, `products`, `orders`, `health`, `download`, `coupons`, `contact`, `checkout`, `ai`, `3d` | 1 each (12) |
| Total | 154 |

## Routes whose document GhOGhNOOS itself builds today

- `/ghoghnoos` — the language introduction page in 8 languages (from `language/tools/site_page.gh`)
- `/ghoghnoos/learn` — the tutorial page (from `language/tools/learn_page.gh`)
- the shared style guide of the pages (from `language/lib/gh/site_style.gh`)

These two routes are still served by the current stack's handlers; serving them directly with the GhOGhNOOS server
depends on closing G602/G607 (see `GAPS.md`).

## Risks

- 30 admin panel routes with 72 `admin` handlers: the largest volume; needs session, role, and
  locking on data.
- 93 POST functions: writing; wherever a file is uploaded it needs a multipart body and a size
  limit.
- The 3D and audio routes depend on the browser target and graphics.

# BrainQuest

Nine daily brain-training puzzles with accounts, streaks, XP, levels, achievements and
leaderboards. Server-rendered Rust (Axum, Askama, SQLx, SQLite) with plain CSS and JavaScript.

## Games

| Name | Route | PRD working title |
|---|---|---|
| Crown Grid | `/games/crown-grid` | Game 1 |
| Sol & Luna | `/games/sol-luna` | Game 2 |
| Common Thread | `/games/common-thread` | Game 3 |
| Word Rungs | `/games/word-rungs` | Game 4 |
| Trailline | `/games/trailline` | Game 5 |
| Mini Sudoku | `/games/sixfold` | Game 6 |
| Quiltwork | `/games/quiltwork` | Game 7 |
| Letter Trail | `/games/letter-trail` | Game 8 |
| Sumbreak | `/games/sumbreak` | Game 9 |

Several PRD titles match another company's products, so the app uses its own names, as the
PRD's branding requirement asks.

## Multiplayer

`/play` offers Chess, Ludo (2 to 6), Checkers, Reversi, Dots and Boxes (2 to 4), Gomoku,
Four in a Row and Tic-Tac-Toe over a WebSocket (`/ws`), with
a lobby, table codes, chat, presence ("appear offline" included) and voice or video calls (WebRTC).
The server validates every move. `/offline` plays against the computer or on one device and works
without a connection after the first visit; its rules are in `static/js/mp/rules.js`
(check with `node tests/js/rules.test.js`).

- Other people can only join once the app is deployed where they can reach it, over HTTPS
  (required for microphone and camera).
- Calls across different networks also need `ICE_SERVERS` (STUN, and often TURN).
- Chat has no moderation, blocking or reporting yet.

## Run with Docker

```sh
docker compose up --build        # http://localhost:3000
```

Data is kept in the `brainquest-data` volume.

## Publish to Docker Hub

Sign in once (`docker login`, or sign in to Docker Desktop), then from the project folder:

```sh
docker build --platform linux/amd64 -t kigra58/brainquest:latest .
docker push kigra58/brainquest:latest

 Local Build:  docker compose up -d --build
```

Then redeploy the app on the server (in Coolify, click **Redeploy**) so it pulls the new image.

## Run with Cargo

Needs a Rust toolchain and a C compiler (SQLite is compiled from source).

```sh
cp .env.example .env
cargo run
cargo test
```

On Windows, Smart App Control can block compiler tools; use Docker in that case.

## Environment variables

See `.env.example`: `BIND_ADDR`, `DATABASE_URL`, `APP_ENV`, `APP_TIMEZONE`, `BASE_URL`,
`HINT_PENALTY_XP`, `LEVEL_STEP_GROWTH`,
`ICE_SERVERS`, `TURN_USERNAME`, `TURN_CREDENTIAL`, `TRUST_PROXY`, `RUST_LOG`.

## Database migrations

SQL files in `migrations/` are embedded in the binary and applied at startup. Add a new numbered
file for changes; never edit one that has already been applied.

## Deployment

1. Set `APP_ENV=production` (Secure cookies and HSTS) and `BASE_URL` to the public HTTPS URL.
2. Put the app behind a TLS reverse proxy. Set `TRUST_PROXY=true` only if that proxy sets
   `X-Forwarded-For` and the app is not reachable directly.
3. Persist `/app/data` and back it up (`sqlite3 brainquest.db ".backup copy.db"`).
4. Run a single instance: SQLite and the in-memory rate limiter are per process.

### Password reset mail

No mail service is bundled. In development the reset link is printed to the server log. In
production nothing is sent, so connect a mailer in `src/services/auth.rs` (`request_reset`)
before relying on password reset.

## Layout

```
src/games/         puzzle engines (no HTTP or database code)
src/multiplayer/   turn-based rules, presence, matches, WebSocket protocol
src/services/      business rules and transactions
src/repositories/  shared queries
src/routes/        HTTP handlers
src/middleware/    sessions, CSRF, rate limit, security headers
templates/         Askama pages and components
static/            CSS design system, game scripts, icons
```

## Navigation without reloads

[Datastar](https://data-star.dev/) (v1.0.5, in `static/js/vendor/`) fetches the next page and swaps
only `<main>`; `static/js/nav.js` updates the address bar and runs that page's scripts. When adding
a page or a script:

- List scripts in the template's `scripts` block: `<template data-lib="...">` for code that defines
  something (loaded once), `<template data-run="...">` for code that sets up the page (every visit).
- Stop timers, sockets and `document`/`window` listeners with `BQ.onLeave` or `BQ.signal`.
- Add a new top-level path to `PAGES` in `nav.js`, or its links load the page normally.

## Game rules worth knowing

- XP is paid once per puzzle; replays earn nothing.
- Streaks use your timezone, changeable once every 7 days.
- Leaderboard periods use UTC.
- The daily challenge uses your highest unlocked tier of the featured game.

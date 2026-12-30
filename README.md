<p align="center">
  <img src="docs/screenshots/banner.jpg" alt="Rustagram — Social video, rebuilt in Rust." width="100%">
</p>

<h1 align="center">Rustagram</h1>

<p align="center">
  An Instagram-style social video app built end to end in <strong>Rust</strong> —<br>
  real HTTP byte-range video streaming, session auth, and a fast dark UI with zero frontend build step.
</p>

<p align="center">
  <a href="https://github.com/saxenatejasv90-creator/rustagram/actions/workflows/ci.yml"><img src="https://github.com/saxenatejasv90-creator/rustagram/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License: MIT OR Apache-2.0"></a>
  <img src="https://img.shields.io/badge/Rust-2021%20edition-orange.svg" alt="Rust 2021 edition">
  <img src="https://img.shields.io/badge/Axum-0.7-38bdf8.svg" alt="Axum 0.7">
  <img src="https://img.shields.io/badge/SQLx-0.8%20%C2%B7%20SQLite-22c55e.svg" alt="SQLx 0.8 · SQLite">
</p>

<p align="center">
  <a href="docs/media/rustagram-showcase.mp4">
    <img src="docs/media/showcase-poster.jpg" alt="Watch the Rustagram showcase (32 s)" width="82%">
  </a><br>
  <sub><a href="docs/media/rustagram-showcase.mp4">▶ Watch the 32-second showcase video</a></sub>
</p>

---

## What is Rustagram?

Rustagram is a self-contained, full-stack social video demo written in pure Rust. It pairs an
**Axum 0.7** server and **SQLite** database with a lightweight, server-rendered UI (vanilla CSS +
JavaScript, no bundler) to deliver the familiar Instagram experience locally:

- Stories, a personalised home feed, full-screen Reels, Explore, profiles, uploads, and notifications
- Real **HTTP 206 Partial Content** byte-range streaming for every video
- **Argon2id** password hashing and hashed session tokens via `HttpOnly` cookie or Bearer token
- 12 bundled royalty-free vertical clips with instant JPEG posters — no external APIs or CDNs

It is a **local-first portfolio/demo project**, not a production social network. See
[Scope & limitations](#scope--limitations) for the honest boundaries.

> **Measured locally on an Android ARM64 device (debug build):** 20.1 KiB gzipped CSS + JS,
> ~12.3 MB server RSS, 112 KB SQLite database, and 2.5–14.9 ms API latency on loopback.
> Details and caveats in [docs/BENCHMARKS.md](docs/BENCHMARKS.md).

## Screenshots

| Home feed | Reels |
|:---:|:---:|
| ![Home feed](docs/screenshots/home.jpg) | ![Reels](docs/screenshots/reels.jpg) |
| **Explore** | **Profile** |
| ![Explore](docs/screenshots/explore.jpg) | ![Profile](docs/screenshots/profile.jpg) |
| **Login** | **Mobile** |
| ![Login](docs/screenshots/login.jpg) | <img src="docs/screenshots/mobile-home.jpg" alt="Mobile home feed" width="200"> |

## Features

| Area | What is implemented |
|---|---|
| **Auth & sessions** | Signup, login, logout, protected routes. Argon2id password hashes, 256-bit session tokens stored as SHA-256 hashes in SQLite, `HttpOnly; SameSite=Lax` cookie or `Authorization: Bearer` header, configurable TTL. |
| **Home feed** | Followed-first ordering with suggested posts, Stories tray, muted looping playback, tap to play/pause, mute toggle, optimistic likes, inline and modal comments, bookmarking. |
| **Reels** | Full-screen vertical scroll-snap player, `IntersectionObserver` autoplay/pause, tap to pause, mute toggle, and like/comment/follow overlays. |
| **Stories** | Gradient rings for unseen stories, viewer modal with timed progress bar, prev/next controls, and `POST /api/stories/:id/view` tracking. |
| **Profiles** | Avatar, bio, follower/following/post counts, Posts/Reels/Saved tabs, follow/unfollow, and an in-app bio + avatar editor. |
| **Explore & search** | Debounced user search, suggested creators, and a 3-column poster-backed grid with hover previews. |
| **Video uploads** | Multipart upload (25 MB default, configurable), MP4/WebM/MOV validation, MIME and extension checks, UUID filenames under `static/videos/uploads/`. |
| **Notifications** | Automatic in-app notifications for likes, comments, and follows (self-actions skipped), unread badges, and mark-all-read. |
| **Streaming** | Every video is served with `Accept-Ranges: bytes` and `206 Partial Content` support, so seeking and looping work without downloading the full file. |
| **UI/UX** | Dark `#000` canvas, 24 px SVG icon set, double-tap heart burst animation, instant JPEG posters, verified badges, responsive desktop sidebar + mobile bottom nav, dark/light theme toggle. |
| **Quality** | 4 automated tests (1 unit + 3 integration), rustfmt-clean, clippy-clean, GitHub Actions CI. |

## Tech stack

| Layer | Choice |
|---|---|
| Language | Rust (2021 edition) |
| Web framework | [Axum](https://github.com/tokio-rs/axum) 0.7 + Tokio |
| Database | SQLite via [SQLx](https://github.com/launchbadge/sqlx) 0.8 (compile-time-checked migrations, WAL mode) |
| Auth | `argon2` 0.5 (Argon2id), `sha2`, `rand`, opaque session tokens |
| Frontend | Server-rendered HTML in Rust + vanilla CSS/JS (no Node, no bundler, no WASM toolchain) |
| Media | 12 H.264 720×1280 clips (Mixkit Free Video License) + JPEG posters, served with custom byte-range handler |
| Observability | `tracing` + `tracing-subscriber` + `tower-http` request tracing |

## Architecture

```text
                        ┌──────────────────────────────────────────────┐
  Browser ── HTTP ──▶   │  Axum 0.7 router          (src/lib.rs)       │
                        │   ├─ HTML pages            (src/views.rs)    │
                        │   ├─ REST API  (23 routes) (auth, posts,     │
                        │   │                         users, social)    │
                        │   └─ /static/videos/*      (src/video.rs)    │
                        │        └─ Range → 206 Partial Content        │
                        ├──────────────────────────────────────────────┤
                        │  Auth extractors: AuthUser / MaybeUser       │
                        │  Argon2id · SHA-256 session tokens · cookies │
                        ├──────────────────────────────────────────────┤
                        │  SQLx pool ──▶ SQLite (WAL, foreign keys)    │
                        │  9 tables · 7 indexes · 1 SQL migration      │
                        └──────────────────────────────────────────────┘
```

- **Server-rendered pages with progressive enhancement.** Routing, validation, and HTML escaping
  live in Rust; small vanilla-JS modules add video playback, modals, likes, and comment sheets.
- **Security-minded defaults.** Every user-controlled string is HTML-escaped; upload paths are
  sanitized and regenerated as UUIDs; video routes reject `..` traversal; cookies are `HttpOnly`
  and `SameSite=Lax`; session tokens are never stored in plaintext.
- **Streaming without a CDN.** `src/video.rs` implements single-range RFC 9110 requests
  (`bytes=start-end`, `bytes=start-`, `bytes=-suffix`) and returns `416` for unsatisfiable ranges.
- **Idempotent demo seed.** On first boot the server creates 5 demo users, 9 posts/reels, 3 stories,
  follows, likes, comments, and notifications; restarts leave existing data untouched.

### Project layout

```text
rustagram/
├── src/
│   ├── main.rs          # Binary entrypoint: config, migrations, seed, HTTP listener
│   ├── lib.rs           # Router, route table, middleware layers, build_app()
│   ├── auth.rs          # Argon2id, sessions, cookies, AuthUser / MaybeUser extractors
│   ├── posts.rs         # Feed, uploads, likes, comments
│   ├── users.rs         # Profiles, follow graph, search, explore
│   ├── social.rs        # Reels, stories, story views, notifications
│   ├── video.rs         # Range-aware video streaming + unit tests
│   ├── views.rs         # Server-rendered HTML pages and SVG icon set
│   ├── seed.rs          # Idempotent demo dataset
│   ├── models.rs        # API response models
│   ├── db.rs            # Pool setup + embedded migrations
│   ├── state.rs         # Shared AppState
│   ├── error.rs         # Typed AppError → JSON error responses
│   └── bin/seed.rs      # Standalone seeding CLI
├── migrations/0001_init.sql
├── static/              # CSS, vanilla JS, SVG avatars, MP4 clips, JPEG posters
├── tests/api_tests.rs   # End-to-end integration tests
├── scripts/             # Stock-video fetch/normalize + procedural fallback generator
├── docs/                # Architecture notes, benchmarks, demo script, media, screenshots
└── .github/             # CI workflow, issue/PR templates, Dependabot
```

## Quick start

**Prerequisites:** a Rust toolchain (`rustup` recommended) and a C compiler for the bundled SQLite
build. `ffmpeg` is only needed if you want to regenerate media. No Node.js or database server is required.

```bash
git clone https://github.com/saxenatejasv90-creator/rustagram.git
cd rustagram

cp .env.example .env     # optional — sensible defaults work out of the box
cargo run                # migrates SQLite, seeds demo data, starts http://127.0.0.1:3000
```

Open **<http://127.0.0.1:3000>** and sign in with any demo account:

| Username | Password | Notes |
|---|---|---|
| `alice` | `password123` | Follows bob & carol, unread notifications |
| `bob`, `carol`, `dave`, `maya` | `password123` | Additional seeded creators |

The login page also has one-click demo account chips.

### Run with Docker (optional)

```bash
docker compose up --build
# → http://127.0.0.1:3000
```

The image compiles the release binary in a multi-stage build, runs as a non-root user, and keeps
the SQLite database in a named volume (`/data`).

## Configuration

All settings are environment variables (see [`.env.example`](.env.example)):

| Variable | Default | Description |
|---|---|---|
| `BIND_ADDR` | `127.0.0.1:3000` | Socket address to listen on |
| `DATABASE_URL` | `sqlite://rustagram.db?mode=rwc` | SQLite URL; file is created and migrated automatically |
| `COOKIE_SECURE` | `false` | Add `Secure` to the session cookie (set `true` behind HTTPS) |
| `SESSION_TTL_HOURS` | `168` | Session lifetime in hours (7 days) |
| `MAX_UPLOAD_BYTES` | `26214400` | Maximum upload size (25 MB) |
| `AUTO_SEED` | `true` | Seed demo users/content when the database is empty |
| `RUST_LOG` | `rustagram=info,tower_http=info` | `tracing` filter |

## API reference

All API responses are JSON. Authenticated endpoints accept either the session cookie or
`Authorization: Bearer <token>` (the token is returned by signup/login).

| Method | Endpoint | Auth | Description |
|---|---|---|---|
| `GET` | `/api/health` | — | Health check |
| `POST` | `/api/auth/signup` | — | Create account and session |
| `POST` | `/api/auth/login` | — | Login (username or email) and set cookie |
| `POST` | `/api/auth/logout` | optional | Revoke current session and clear cookie |
| `GET` | `/api/me` | ✔ | Current profile, counts, unread notifications |
| `PATCH` | `/api/me` | ✔ | Update bio and built-in avatar |
| `GET` | `/api/feed?limit=&offset=` | optional | Followed-first feed (limit 1–50) |
| `POST` | `/api/posts` | ✔ | Create post (multipart video upload or local path JSON) |
| `GET` | `/api/posts/:id` | optional | Post with comments |
| `POST` | `/api/posts/:id/like` | ✔ | Like a post |
| `DELETE` | `/api/posts/:id/like` | ✔ | Unlike a post |
| `GET` | `/api/posts/:id/comments` | — | List comments |
| `POST` | `/api/posts/:id/comments` | ✔ | Add a comment (max 400 chars) |
| `GET` | `/api/users/:username` | optional | Public profile and posts |
| `POST` | `/api/users/:username/follow` | ✔ | Follow a user |
| `DELETE` | `/api/users/:username/follow` | ✔ | Unfollow a user |
| `GET` | `/api/search?q=` | optional | Search users by username or bio |
| `GET` | `/api/explore` | optional | Trending posts + suggested users |
| `GET` | `/api/reels` | optional | Reels list |
| `GET` | `/api/stories` | optional | Active stories grouped by user + viewed state |
| `POST` | `/api/stories/:id/view` | ✔ | Mark a story as viewed |
| `GET` | `/api/notifications` | ✔ | Notifications + unread count |
| `POST` | `/api/notifications/read` | ✔ | Mark all (or specific IDs) as read |

**HTML routes:** `/`, `/reels`, `/explore`, `/upload`, `/notifications`, `/login`, `/signup`,
`/u/:username`, `/posts/:id` · **Media routes:** `/static/videos/*` (with `Range` support).

<details>
<summary><strong>Example: login and fetch the feed with curl</strong></summary>

```bash
TOKEN=$(curl -s -X POST http://127.0.0.1:3000/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"alice","password":"password123"}' | jq -r .token)

curl -s http://127.0.0.1:3000/api/feed -H "Authorization: Bearer $TOKEN" | jq '.posts[0]'

curl -s -D - -o /dev/null -H 'Range: bytes=0-1023' \
  http://127.0.0.1:3000/static/videos/reel_01.mp4
# HTTP/1.1 206 Partial Content
# accept-ranges: bytes
# content-range: bytes 0-1023/1555340
```

</details>

## Database schema

One migration (`migrations/0001_init.sql`) defines nine tables with foreign keys, cascading
deletes, and indexes on feed/comment/notification access paths:

`users` · `sessions` · `posts` · `stories` · `likes` · `comments` · `follows` · `notifications` · `story_views`

## Development

```bash
cargo fmt --check                 # formatting
cargo clippy --all-targets -- -D warnings
cargo test                        # 1 unit test + 3 integration tests
cargo run --bin seed              # seed the DB without starting the server
```

**Media scripts** (clips and posters are already committed; run only to regenerate):

```bash
./scripts/fetch_stock_videos.sh   # re-download + normalize the 12 Mixkit clips (needs curl + ffmpeg)
./scripts/generate_fake_videos.sh # offline fallback: procedurally render animated 720×1280 clips
```

More docs: [Benchmarks](docs/BENCHMARKS.md) · [Architecture notes](docs/ARCHITECTURE.md) ·
[Demo script](docs/DEMO_SCRIPT.md) · [Changelog](CHANGELOG.md).

## Scope & limitations

Rustagram is intentionally a **single-node, local-first demo**. Before using it for anything real,
you would need:

- **Production auth hardening:** rate limiting, email verification, password reset, CSRF tokens for
  cookie flows, and stricter CORS (the demo currently allows permissive CORS for API exploration).
- **Media pipeline:** server-side transcoding and thumbnail extraction, cloud object storage/CDN,
  and virus/content scanning for uploads.
- **Scalability:** SQLite and local-disk uploads work for a single process; a public deployment would
  need Postgres, shared session storage, and background workers.
- **Social features:** direct messages, richer discovery/ranking, content moderation, and real
  multi-user notifications delivery.
- **Legal:** Rustagram is an independent educational project and is not affiliated with Instagram or Meta.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT)
at your option. Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in this project shall be dual-licensed as above, without any additional terms or conditions.

Bundled demo videos are from [Mixkit](https://mixkit.co/) under the Mixkit Free Video License; see
[Media credits](docs/ARCHITECTURE.md#media-credits) for clip IDs and provenance.

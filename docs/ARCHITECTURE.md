# Architecture

Rustagram is a single Rust binary that serves server-rendered pages, a JSON API, and byte-range
video streams from one Axum router. There is no frontend build step, no separate database server,
and no external runtime dependency beyond the files in `static/`.

## Request lifecycle

```text
HTTP request
   │
   ├─ TraceLayer (tower-http)              request logging
   ├─ CorsLayer (permissive)               convenient for local API exploration
   ├─ DefaultBodyLimit                     MAX_UPLOAD_BYTES + 1 MiB headroom
   │
   ├─ /                     → views::home_page              server-rendered HTML
   ├─ /reels, /explore ...  → views::*                      server-rendered HTML
   ├─ /api/*                → JSON handlers                 AuthUser / MaybeUser extractors
   └─ /static/videos/*      → video::serve_video             Range-aware streaming
      /static/*             → ServeDir                       CSS, JS, posters, avatars
```

- **`build_app(state)`** in `src/lib.rs` is the single place where all routes and layers are wired.
  Integration tests call it directly with a temporary SQLite database, so the tested router is
  identical to the production one.
- **Auth extractors** (`src/auth.rs`) implement `FromRequestParts`: `MaybeUser` resolves an optional
  session for public pages/APIs, while `AuthUser` rejects anonymous callers with `401`.
- **Errors** (`src/error.rs`) are a typed `AppError` enum that converts cleanly into `{ "error": ... }`
  JSON with appropriate status codes. Internal errors are logged server-side, never leaked.
- **Views** (`src/views.rs`) render complete HTML pages with a shared shell, 24 px SVG icon set, and
  a strict `esc()` function applied to every user-controlled value. Client-side JavaScript in
  `static/js/app.js` progressively enhances the pages (playback, modals, optimistic likes).

## Data model

`migrations/0001_init.sql` is embedded into the binary with `sqlx::migrate!` and applied on startup.

| Table | Purpose | Notable constraints |
|---|---|---|
| `users` | Accounts, Argon2id hash, bio, avatar | `username` / `email` unique, case-insensitive |
| `sessions` | Opaque session tokens | Stores SHA-256 hash only, `expires_at` checked on lookup |
| `posts` | Video posts and reels | `video_url` points under `/static/videos/` |
| `stories` | 24-hour story media | `expires_at` filtered on read |
| `likes` | Post likes | `UNIQUE(user_id, post_id)` |
| `comments` | Post comments | Ordered chronologically per post |
| `follows` | Directed follow graph | `UNIQUE(follower_id, following_id)` |
| `notifications` | Like / comment / follow activity | `CHECK(type IN (...))`, nullable `read_at` |
| `story_views` | Per-user story seen state | `UNIQUE(story_id, user_id)` |

SQLite runs in WAL mode so reads do not block the single writer. The pool is created in `src/db.rs`.

## Authentication & sessions

1. **Signup** validates the username (3–24 chars, lowercase ASCII letters/digits/`_`/`.`), email shape,
   and a minimum password length of 6 characters.
2. Passwords are hashed with **Argon2id** (`argon2` crate defaults) and a per-password random salt.
3. Login creates a 256-bit random token (`rand`), returns it once to the client, and stores only its
   **SHA-256 hash** in `sessions` with an expiry timestamp.
4. The token is delivered as `rustagram_session=...; Path=/; HttpOnly; SameSite=Lax; Max-Age=...`
   (`Secure` when `COOKIE_SECURE=true`) and also in the JSON response for Bearer-token clients.
5. Logout deletes the session row (immediate server-side revocation) and clears the cookie.

> **Demo note:** every seeded account uses the password `password123`. Never expose a seeded instance
> to the public internet. For real deployments, add rate limiting, CSRF protection, and email flows.

## Video streaming

`src/video.rs` handles `/static/videos/*path` itself instead of delegating to `ServeDir`, because
Mobile browsers require correct `Range` semantics to seek and loop vertical video.

- Supported forms: `bytes=start-end`, `bytes=start-`, `bytes=-suffix`.
- Valid ranges return `206 Partial Content` with `Content-Range`, `Content-Length`, and
  `Accept-Ranges: bytes`; the requested slice is read from disk with `seek` + `take`.
- Unsatisfiable or malformed ranges return `416 Range Not Satisfiable` with `Content-Range: bytes */size`.
- Requests without a `Range` header receive the full file with `200 OK`.
- Paths are rebuilt from `Component::Normal` segments only, so traversal attempts are rejected with `400`.

All bundled clips are H.264 MP4 with `+faststart` (moov atom at the front), 720×1280, no audio.

## Uploads

`POST /api/posts` accepts either `multipart/form-data` or a small JSON body referencing a bundled
clip. Uploads are:

- extension/MIME checked against MP4, WebM, and MOV;
- capped at `MAX_UPLOAD_BYTES` while streaming chunks (the body limit adds 1 MiB of form overhead);
- written under `static/videos/uploads/` with a random UUID filename, never the client's filename;
- stored on local disk only — there is no transcoding or poster extraction for new uploads.

## Frontend

- **No bundler:** `static/css/app.css` (~40 KB raw, ~7.8 KiB gzipped) and `static/js/app.js`
  (~60 KB raw, ~12.3 KiB gzipped) are served directly.
- **Pages** share `page_shell()`: desktop sidebar + right rail, mobile top bar and bottom nav,
  dark theme by default (`#000` canvas), optional light theme stored in `localStorage`.
- **Playback:** `IntersectionObserver` drives autoplay/pause in Reels and pauses off-screen feed videos.
  Poster JPEGs (`static/posters/*.jpg`) render immediately, then the video streams in.
- **Interaction:** double-tap/click heart burst on videos, optimistic like toggles, inline comment
  lists, story progress timer, toast notifications, and saved-post bookmarks stored in `localStorage`.

## Testing strategy

- `src/video.rs` unit tests cover range parsing edge cases.
- `tests/api_tests.rs` boots the real router against a temporary SQLite database and checks:
  1. health endpoint + `206` range response;
  2. end-to-end social flow (login, feed, likes, comments, search, follow, stories, notifications,
     signup, logout revocation);
  3. multipart video upload, persisted file, feed insertion, and rejection of invalid file types.
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` run in CI.

## Media credits

The 12 bundled vertical clips in `static/videos/` were downloaded from [Mixkit](https://mixkit.co/)
under the **Mixkit Free Video License** by `scripts/fetch_stock_videos.sh`, then trimmed, cropped to
720×1280, stripped of audio, and re-encoded to H.264 with `+faststart`:

| Files | Mixkit video IDs |
|---|---|
| `reel_01`–`reel_06` | 1170, 51500, 1188, 51501, 1214, 1181 |
| `post_01`–`post_03` | 1197, 1168, 1164 |
| `story_01`–`story_03` | 1191, 1186, 1183 |

`static/posters/*.jpg` are first-frame posters extracted from those clips. Avatars are original
inline SVG illustrations in `static/avatars/`. `docs/media/rustagram-showcase.mp4` is the project's
own 32-second showcase render (HyperFrames). Mixkit's license permits free use in projects but
restricts redistributing the clips as a standalone stock library; if you fork this repo as a
template, review the license or replace the clips with your own using the bundled scripts.

# Benchmarks

These figures were measured locally on **30 December 2026** on an Android ARM64 device
(unrooted, Termux/proot Linux environment) running a **debug build** of Rustagram bound to
`127.0.0.1:3000`. They describe single-user loopback behaviour and are **not** a production load
test, nor a comparison with Instagram's global infrastructure.

## Footprint

| Metric | Value | How it was measured |
|---|---|---|
| Frontend CSS + JS, gzipped | **20.1 KiB** (7.8 KiB CSS + 12.3 KiB JS) | `gzip -c` on `static/css/app.css` and `static/js/app.js`; zero bundler |
| Server memory (VmRSS) | **12.3 MB** | Resident set of the running `rustagram` process after seeding/use |
| SQLite database | **112 KB** | Seed dataset: 5 users, 9 posts/reels, 3 stories |

## API latency

Median of 5 runs per endpoint on loopback (debug build):

| Endpoint | Latency |
|---|---:|
| `GET /api/health` | 2.54 ms |
| `GET /api/stories` | 5.06 ms |
| `GET /static/videos/reel_01.mp4` (`Range: bytes=0-65535`, `206`) | 6.54 ms |
| `GET /api/reels` | 9.24 ms |
| `GET /api/feed` | 9.90 ms |
| `GET /api/explore` | 14.94 ms |

## Caveats

- The server was running a **debug** build; a `--release` build should be faster for CPU-bound work
  such as Argon2 hashing and HTML rendering.
- Numbers vary with device load and filesystem cache state.
- The database is tiny and entirely in page cache; real-world data sizes and network latency dominate.
- Scoped to a single local process with a handful of requests — no concurrency or soak testing was done.

To reproduce on your own machine:

```bash
cargo build
AUTO_SEED=true ./target/debug/rustagram &
TOKEN=$(curl -s -X POST http://127.0.0.1:3000/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"username":"alice","password":"password123"}' | jq -r .token)

for i in 1 2 3 4 5; do
  curl -s -o /dev/null -w '%{time_total}\n' \
    -H "Authorization: Bearer $TOKEN" http://127.0.0.1:3000/api/feed
done
```

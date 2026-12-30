# Contributing to Rustagram

Thanks for your interest! Rustagram is a small, focused Rust web app, so contributions should stay
lean, well-tested, and dependency-light.

## Development setup

1. Install a recent stable Rust toolchain (`rustup` recommended) and a C compiler (`cc`/`gcc`) for
   the bundled SQLite build.
2. Optionally copy `.env.example` to `.env`.
3. Run the app with `cargo run` and open <http://127.0.0.1:3000> (demo login: `alice` / `password123`).
4. Media clips and posters are committed; `ffmpeg` is only required if you change them.

## Before opening a pull request

```bash
cargo fmt --all                       # or: cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked --all-targets
```

All three checks must pass. Please add or update integration tests in `tests/api_tests.rs` when you
change API behaviour, and keep the README/API table in sync if you add routes.

## Guidelines

- **Keep the stack small.** The frontend is intentionally server-rendered HTML + vanilla CSS/JS with
  no build step. Discuss before adding a bundler, JS framework, or heavy crate.
- **Respect the UI conventions.** Dark `#000` canvas, 24 px SVG icons, instant poster images, and
  mobile-first navigation.
- **Security matters.** Escape all user-controlled output (`views.rs::esc` / `app.js::esc`), validate
  uploads, never store raw session tokens, and avoid exposing local filesystem paths.
- **Commit messages.** Use short, imperative, conventional-style subjects, e.g.
  `feat(reels): add keyboard navigation` or `fix(auth): expire stale sessions`.
- **Media licensing.** Only add assets you have the right to redistribute. If you replace the
  bundled Mixkit clips, update `docs/ARCHITECTURE.md#media-credits` and
  `scripts/fetch_stock_videos.sh`.

## Reporting bugs & proposing features

Use the GitHub issue templates. For security vulnerabilities, **do not open a public issue** —
follow [SECURITY.md](SECURITY.md).

By contributing, you agree that your contributions will be dual-licensed under MIT OR Apache-2.0.

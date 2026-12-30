# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-30

### Added

- Axum 0.7 server with SQLite (SQLx 0.8) migrations, WAL mode, and idempotent demo seeding.
- Argon2id authentication with SHA-256-hashed session tokens, `HttpOnly` cookies, and Bearer support.
- HTTP byte-range video streaming (`206 Partial Content` / `416`) with path-traversal protection.
- Home feed, Stories, full-screen Reels, Explore/search, profiles with follow graph, uploads,
  likes, comments, bookmarks, and in-app notifications (23 REST endpoints).
- Server-rendered responsive UI: dark `#000` canvas, 24 px SVG icon set, double-tap heart burst,
  instant JPEG posters, verified badges, mobile bottom navigation, and dark/light themes.
- 12 royalty-free 720×1280 clips with posters, plus scripts to fetch/normalize or procedurally
  generate replacement media.
- Integration tests covering health/range, the end-to-end social flow, and multipart uploads.
- Project documentation, CI workflow, Docker setup, and community health files.

[0.1.0]: https://github.com/saxenatejasv90-creator/rustagram/releases/tag/v0.1.0

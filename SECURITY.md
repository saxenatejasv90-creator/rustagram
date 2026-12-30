# Security Policy

## Supported versions

Rustagram is a pre-1.0 demo project. Security fixes are applied to the latest `main` branch only.

| Version | Supported |
|---|---|
| `0.1.x` (`main`) | ✅ |

## Reporting a vulnerability

Please **do not** report security vulnerabilities through public GitHub issues.

Instead, use GitHub's private vulnerability reporting:
go to the repository's **Security** tab → **Report a vulnerability**. Include:

- a description of the issue and its impact,
- steps or a proof-of-concept to reproduce it,
- affected commit/version and any suggested fix.

You can expect an initial acknowledgement within a few days. Please allow time for a fix before
public disclosure.

## Deployment notes

Rustagram ships with demo data and intentional demo-only trade-offs. If you run it anywhere other
than `localhost`:

- **Change/disable the seeded demo accounts.** With `AUTO_SEED=true`, five accounts are created with
  the publicly documented password `password123`. Set `AUTO_SEED=false` for anything non-local.
- **Serve over HTTPS** and set `COOKIE_SECURE=true`.
- **Tighten CORS.** `build_app()` currently uses `CorsLayer::permissive()` for convenient local API
  testing; restrict it to trusted origins for any shared deployment.
- **Add edge protections.** There is no built-in rate limiting, CSRF token layer, email verification,
  password reset, or upload content scanning.
- **Review uploads.** Uploaded files are stored under `static/videos/uploads/` and served back with
  a video content type after extension/MIME checks. For multi-user deployments, add transcoding and
  malware scanning and serve uploads from a separate origin or object store.
- Keep dependencies patched (Dependabot is configured) and run `cargo audit` periodically.

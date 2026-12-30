## Summary

<!-- What does this PR change and why? Link related issues: Fixes #123 -->

## Type of change

- [ ] Bug fix
- [ ] New feature
- [ ] Refactor / cleanup
- [ ] Documentation / tooling

## How was it tested?

<!-- Commands run, endpoints exercised, browsers/devices checked. -->

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --locked -- -D warnings`
- [ ] `cargo test --locked --all-targets`
- [ ] Manually exercised the affected UI/API flow

## Screenshots / recordings

<!-- For UI changes, include before/after screenshots at desktop and mobile widths. -->

## Checklist

- [ ] User-controlled output is escaped; uploads and paths are validated
- [ ] Tests added or updated where behaviour changed
- [ ] README / API table / docs updated if routes, config, or features changed
- [ ] No secrets, local databases (`*.db*`), or user uploads committed
- [ ] Any new media asset is licensed for redistribution and credited in `docs/ARCHITECTURE.md`

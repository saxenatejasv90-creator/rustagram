# syntax=docker/dockerfile:1

# ---------- Build stage ----------
FROM rust:1-slim-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends gcc libc6-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY . .

RUN cargo build --release --locked --bin rustagram

# ---------- Runtime stage ----------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libgcc-s1 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home --home-dir /app rustagram \
    && mkdir -p /data \
    && chown rustagram:rustagram /data

WORKDIR /app

COPY --from=builder /app/target/release/rustagram /usr/local/bin/rustagram
COPY --from=builder --chown=rustagram:rustagram /app/static ./static

ENV BIND_ADDR=0.0.0.0:3000 \
    DATABASE_URL=sqlite:///data/rustagram.db?mode=rwc \
    AUTO_SEED=true \
    RUST_LOG=rustagram=info,tower_http=info

USER rustagram

VOLUME ["/data"]
EXPOSE 3000

CMD ["rustagram"]

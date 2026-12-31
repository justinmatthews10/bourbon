# syntax=docker/dockerfile:1.7
# Multi-stage build: frontend assets, then the Rust binary, then a slim runtime.
# Cloud Run sets PORT; the entrypoint maps it to SERVER_PORT.

FROM node:22-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json .npmrc ./
RUN npm ci --ignore-scripts
COPY vite.config.ts tsconfig.json components.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

FROM rust:1.100-bookworm AS server
WORKDIR /app
ENV CARGO_BUILD_BUILD_DIR=/app/target CARGO_INCREMENTAL=0
# Libraries first, against an empty app: this slow layer is reused until Cargo.lock changes.
COPY Cargo.toml Cargo.lock build.rs ./
RUN mkdir -p src database/migrations database/schema && touch src/lib.rs && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked && rm -r src database
COPY src ./src
COPY database ./database
COPY data/seed/flavor-tags.csv ./data/seed/
COPY tests/fixtures/analytics_shelf ./tests/fixtures/analytics_shelf
COPY resources ./resources
# touch: Cargo compares file times, and these files can be older than the empty app above.
RUN touch src/lib.rs src/main.rs && cargo build --release --locked && cp target/release/bourbon /usr/local/bin/bourbon

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home /app app
WORKDIR /app
COPY --from=server /usr/local/bin/bourbon /app/bourbon
COPY --from=assets /app/public ./public
COPY resources ./resources
# For catalog:import, catalog:approve and catalog:prices.
COPY data/seed ./data/seed
RUN mkdir -p storage/framework storage/logs && chown -R app:app storage
USER app
ENV APP_ENV=production APP_DEBUG=false LOG_CHANNEL=stderr SERVER_HOST=0.0.0.0 SERVER_PORT=8080 \
    SESSION_DRIVER=database SESSION_ENCRYPT=true SESSION_SECURE_COOKIE=true SESSION_COOKIE=bourbon_session INERTIA_SSR=false
EXPOSE 8080
# Cloud Run puts the secrets of the account it runs as in /secrets/env (bin/setup-secrets).
ENTRYPOINT ["/usr/bin/tini", "--", "/bin/sh", "-c", "if [ -f /secrets/env ]; then set -a; . /secrets/env; set +a; fi; SERVER_PORT=${PORT:-$SERVER_PORT} exec /app/bourbon \"$@\"", "--"]

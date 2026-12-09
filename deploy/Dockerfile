# Build FinTrack: aset Vite, binary Rust release, lalu runtime minimal.
FROM node:24-bookworm AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN rm -f public/hot && npm run build

FROM rust:1.100-bookworm AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
RUN cargo build --release

FROM debian:bookworm-slim AS runtime
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 fintrack
COPY --from=builder /app/target/release/fintrack ./fintrack
COPY --from=builder /app/database ./database
COPY --from=builder /app/resources/views ./resources/views
COPY --from=assets /app/public ./public
RUN mkdir -p storage && chown -R fintrack:fintrack storage
# Container harus menerima koneksi dari luar, bukan hanya loopback.
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
USER fintrack
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s CMD sh -c 'curl -fsS "http://127.0.0.1:${PORT:-8000}/up" || exit 1'
CMD ["./fintrack"]

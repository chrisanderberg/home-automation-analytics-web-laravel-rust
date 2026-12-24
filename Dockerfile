FROM node:24-bookworm-slim AS assets
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci
COPY tsconfig.json vite.config.ts ./
COPY resources resources
COPY public public
RUN npm run build

FROM rust:1.99-bookworm AS server
WORKDIR /build
COPY Cargo.toml Cargo.lock build.rs ./
COPY src src
COPY database database
RUN cargo build --locked --release --jobs 6

FROM debian:bookworm-slim
WORKDIR /app
RUN mkdir -p storage/app && chown 10001:10001 storage/app
COPY --from=server /build/target/release/laravel-rust-skeleton app
COPY --from=assets /build/public public
COPY resources/views/app.html resources/views/app.html
COPY docker-entrypoint ./
USER 10001:10001
EXPOSE 8000
ENV APP_ENV=production APP_DEBUG=false RUST_LOG=off OTEL_SDK_DISABLED=true \
    APP_URL=http://127.0.0.1:8000 SERVER_HOST=0.0.0.0 SERVER_PORT=8000 \
    DB_CONNECTION=sqlite DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc \
    SESSION_DRIVER=database CACHE_STORE=database QUEUE_CONNECTION=database
# Compose owns the HTTP health check and startup timing so the
# supported deployment defines its readiness policy in one place.
# Direct docker run has no built-in health status.
CMD ["./docker-entrypoint"]

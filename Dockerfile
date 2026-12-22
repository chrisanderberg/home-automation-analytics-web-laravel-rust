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
COPY resources/views resources/views
COPY docker-entrypoint ./
USER 10001:10001
EXPOSE 8000

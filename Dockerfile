# Stage 1: Build
FROM rust:1.100 AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations

RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/api_rust /app/api_rust
COPY migrations ./migrations

EXPOSE 3000

ENV DATABASE_URL=postgres://postgres:password@postgres:5432/rust_api
ENV SERVER_PORT=3000
ENV RUST_LOG=info

CMD ["./api_rust"]
# Build stage
FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml ./
COPY src ./src

RUN cargo build --release

# Runtime — Web Application (HTTP)
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/exam1-app .

EXPOSE 3000

ENV PORT=3000
ENV RUST_LOG=info,tower_http=info

CMD ["./exam1-app"]

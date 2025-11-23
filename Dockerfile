# 1) Stage de build
FROM rust:1.91 as builder

WORKDIR /app

# cache de dependências
COPY migrations ./migrations
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

# 2) Stage de runtime
FROM debian:bookworm-slim

# dependências do sqlx / openssl etc.
RUN apt-get update && \
    apt-get install -y libssl3 ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/meu-backend-rust /app/meu-backend-rust

ENV RUST_LOG=info

EXPOSE 3000

CMD ["/app/meu-backend-rust"]

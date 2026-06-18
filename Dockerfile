# ==========================
# Builder
# ==========================
FROM rust:1.88 AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release

RUN rm -rf src

COPY . .

RUN cargo build --release

# ==========================
# Runtime
# ==========================
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/authserviceb .

ENV RUST_LOG=info
ENV PORT=8080

EXPOSE 8080

CMD ["./authserviceb"]
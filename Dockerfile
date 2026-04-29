# ---------- build ----------
FROM rust:1.88 as builder

WORKDIR /app

# Mejor cacheo de dependencias
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# Ahora sí copiamos el código real
COPY . .
RUN cargo build --release

# ---------- runtime ----------
FROM debian:bookworm-slim

WORKDIR /app

# dependencias necesarias (SSL para postgres)
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/authserviceb .

EXPOSE 8080

CMD ["./authservice"]
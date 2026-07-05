# ==========================
# Builder
# ==========================
FROM rust:1.86.0-slim AS builder

WORKDIR /app

# Instalar dependencias del sistema para compilar
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

# Copiar solo los archivos de manifest para cachear dependencias
COPY Cargo.toml Cargo.lock ./

# Crear un main.rs dummy y compilar en debug (NO release)
RUN mkdir src \
    && echo "fn main() {}" > src/main.rs \
    && cargo build   # ⬅️ Compila en debug para cachear dependencias

# Eliminar el src dummy y copiar el código real
RUN rm -rf src
COPY . .

# Compilar en release con el código real
RUN cargo build --release  # ⬅️ Ahora usa el caché de dependencias

# ==========================
# Runtime
# ==========================
FROM debian:bookworm-slim

# Instalar dependencias de runtime (ya tienes libssl3)
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copiar el binario compilado
COPY --from=builder /app/target/release/authserviceb .

# Variables de entorno
ENV RUST_LOG=info
ENV PORT=8080

EXPOSE 8080

# Ejecutar el binario
CMD ["./authserviceb"]
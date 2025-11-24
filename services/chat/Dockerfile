# === Build stage ===
FROM rustlang/rust:nightly AS builder
RUN apt-get update && apt-get install -y protobuf-compiler && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY . .
RUN cargo build -p chat --release

# === Runtime stage ===
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/chat /usr/local/bin/chat
EXPOSE 8080
CMD ["chat"]

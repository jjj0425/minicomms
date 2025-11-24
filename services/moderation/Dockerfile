FROM rustlang/rust:nightly AS builder
RUN apt-get update && apt-get install -y protobuf-compiler && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY . .
RUN cargo build -p moderation --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/moderation /usr/local/bin/moderation
EXPOSE 50051
CMD ["moderation"]

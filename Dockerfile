FROM rust:1.91 AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo fetch

COPY src ./src
RUN cargo build --release


FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends curl \
 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/ws-gateway /usr/local/bin/ws-gateway

EXPOSE 9030
CMD ["ws-gateway"]

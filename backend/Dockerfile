FROM rust:1-bookworm AS builder

WORKDIR /app
COPY Cargo.toml ./
COPY migrations ./migrations
COPY src ./src

RUN cargo build --release --bins

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app

COPY --from=builder /app/target/release/si-municipalities-backend /usr/local/bin/si-municipalities-backend
COPY --from=builder /app/target/release/seed /usr/local/bin/seed
COPY --from=builder /app/target/release/etl /usr/local/bin/etl

ENV BACKEND_HOST=0.0.0.0
ENV BACKEND_PORT=8080
EXPOSE 8080

CMD ["si-municipalities-backend"]

# File: kaicatalog/Dockerfile
# Purpose: Multi-stage Dockerfile for the KaiCatalog Rust microservice.
# Product/business importance: Ensures consistent and secure deployments of the tool registry.
#
# Copyright (c) 2026 John K Johansen
# License: MIT (see LICENSE)

FROM rust:1.80-slim AS builder

WORKDIR /app
COPY . .

# Build for release
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app

# Install runtime dependencies (if any)
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/kaicatalog .
COPY catalog ./catalog
COPY schemas ./schemas

EXPOSE 8080
ENV RUST_LOG=info
CMD ["./kaicatalog"]

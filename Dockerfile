FROM rust:1.89-slim-bookworm AS builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libpq-dev \
    protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy manifest files for dependency caching
COPY Cargo.toml Cargo.lock ./
COPY proto/ ./proto/
COPY build.rs ./

# Create dummy src to cache dependencies
RUN mkdir -p src/bin && \
    echo "fn main() {}" > src/main.rs && \
    echo "fn main() {}" > src/bin/rest_server.rs && \
    echo "fn main() {}" > src/bin/grpc_server.rs && \
    echo "fn main() {}" > src/bin/osm_importer.rs && \
    cargo build --release || true && \
    rm -rf src

# Now copy actual source and build
COPY src/ ./src/

RUN cargo build --release --bin turbo-rest --bin turbo-grpc

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    curl \
    lsof \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 1000 turbo

WORKDIR /app

COPY --from=builder /app/target/release/turbo-rest /app/turbo-rest
COPY --from=builder /app/target/release/turbo-grpc /app/turbo-grpc

COPY run.sh /app/run.sh
RUN chmod +x /app/run.sh

RUN mkdir -p /app/logs && chown -R turbo:turbo /app

USER turbo

EXPOSE 8090 50051

HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8090/health || exit 1

ENV REST_PORT=8090
ENV PORT=8090
ENV GRPC_PORT=50051
ENV RUST_LOG=info

CMD ["sh", "-c", "./turbo-rest & ./turbo-grpc & wait"]

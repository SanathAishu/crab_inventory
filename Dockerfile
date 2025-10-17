# Runtime stage - Use Debian for glibc compatibility
FROM docker.io/library/debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    postgresql-client \
    libpq5 \
    wget \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from local build (debug binary with glibc)
COPY target/debug/inventory_api /app/inventory_api

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget --no-verbose --tries=1 --spider http://localhost:3000/health || exit 1

EXPOSE 3000

ENV RUST_LOG=info

CMD ["/app/inventory_api"]

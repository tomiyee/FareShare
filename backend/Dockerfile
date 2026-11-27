# --- build ---
FROM rust:1.89-slim-bookworm AS build
# curl + unzip: utoipa-swagger-ui downloads Swagger UI assets at build time.
RUN apt-get update && apt-get install -y --no-install-recommends curl unzip ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release --locked

# --- runtime ---
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 app
COPY --from=build /app/target/release/backend /usr/local/bin/backend
USER app
ENV PORT=3000 RUST_LOG=info,tower_http=info
EXPOSE 3000
CMD ["backend"]

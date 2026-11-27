# Built by GitHub Actions and pushed to ghcr.io/tomiyee/fareshare-api; Render runs the image.

# --- build ---
FROM rust:1.89-slim-bookworm AS build
# curl + unzip: utoipa-swagger-ui downloads Swagger UI assets at build time.
RUN apt-get update && apt-get install -y --no-install-recommends curl unzip ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app

# Compile dependencies in their own layer, so code-only changes reuse it from cache.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY src ./src
COPY migrations ./migrations
# touch: make sure cargo rebuilds our crate rather than reusing the dummy build.
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

# --- runtime ---
FROM debian:bookworm-slim
LABEL org.opencontainers.image.source="https://github.com/tomiyee/FareShare"
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 app
COPY --from=build /app/target/release/backend /usr/local/bin/backend
USER app
ENV PORT=3000 RUST_LOG=info,tower_http=info
EXPOSE 3000
CMD ["backend"]

# =============================================================================
# Central (`server-node`) Multi-Stage Production Dockerfile
# Stage 1: cargo-chef planner -> Stage 2: cargo-chef builder -> Stage 3: distroless
# =============================================================================

FROM lukemathwalker/cargo-chef:latest-rust-1 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --bin server-node

FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
WORKDIR /app
COPY --from=builder /app/target/release/server-node /usr/local/bin/server-node
ENV CENTRAL_CAS_DIR=/data/cas
ENV CENTRAL_BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/server-node"]

# =============================================================================
# Central sync node (`central-node`) Multi-Stage Production Dockerfile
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
RUN cargo build --release --bin central-node

FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
WORKDIR /app
COPY --from=builder /app/target/release/central-node /usr/local/bin/central-node
ENV CENTRAL_NODE_DATA_DIR=/data
ENV CENTRAL_BIND_ADDR=0.0.0.0:8080
ENV CENTRAL_CAS_DIR=/data/cas
EXPOSE 8080
VOLUME ["/data"]
ENTRYPOINT ["/usr/local/bin/central-node", "serve", "--data-dir", "/data"]

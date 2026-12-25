FROM rust:1.100-slim-bookworm AS builder
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends build-essential cmake
COPY Cargo.* ./
COPY src src
COPY templates templates
COPY experiments experiments
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* && mkdir /data && chown 65534:65534 /data
WORKDIR /app
COPY --from=builder /src/target/release/enlightenment /app/
COPY assets assets
COPY experiments experiments
USER 65534:65534
ENV DATABASE=/data/research.sqlite BIND=0.0.0.0:3210
ENTRYPOINT ["/app/enlightenment"]

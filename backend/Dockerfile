# syntax=docker/dockerfile:1
FROM rust:1.90-bookworm AS build
ARG TARGETARCH
WORKDIR /build
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY backend/tools-core ./tools-core
RUN --mount=type=cache,id=qbitcoin-cargo,target=/var/cache/cargo,sharing=locked \
    --mount=type=cache,id=qbitcoin-target-rust-1.90-bookworm-${TARGETARCH},target=/build/target,sharing=locked \
    CARGO_HOME=/var/cache/cargo cargo build --release --locked \
    && cp target/release/qbitcoin-api /build/qbitcoin-api

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /build/qbitcoin-api /app/qbitcoin-api
USER 65532:65532
EXPOSE 3000
CMD ["/app/qbitcoin-api"]

FROM rust:1.90-bookworm AS build
WORKDIR /build
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY backend/tools-core ./tools-core
RUN cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /build/target/release/qbitcoin-api /app/qbitcoin-api
USER 65532:65532
EXPOSE 3000
CMD ["/app/qbitcoin-api"]

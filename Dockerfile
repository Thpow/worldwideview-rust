FROM rust:1-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release -p wwv-server

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 wwv && mkdir -p /app/web && chown -R wwv:wwv /app
WORKDIR /app
COPY --from=builder /app/target/release/wwv-server /usr/local/bin/wwv-server
COPY web ./web
USER wwv
ENV WWV_BIND=0.0.0.0:8080
EXPOSE 8080
CMD ["wwv-server"]

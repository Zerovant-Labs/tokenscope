FROM rust:1.99-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates crates
COPY integration integration

RUN cargo build --release --locked -p tokenscope-cli

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/tokenscope /usr/local/bin/tokenscope
COPY LICENSE /usr/share/licenses/tokenscope/LICENSE

EXPOSE 8080
ENTRYPOINT ["tokenscope"]
CMD ["serve", "--bind", "0.0.0.0:8080"]

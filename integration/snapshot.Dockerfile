# Builds an extracted evaluation-source tree (vendored dependencies, pinned component sources) into
# the same runtime image as the canonical Dockerfile. The compile step has no network.
# Usage, from anywhere: docker build -f integration/snapshot.Dockerfile <extracted tree>
FROM rust:1.99-slim-bookworm AS builder

RUN rustup toolchain install 1.99.0 --profile minimal
WORKDIR /app
COPY . .
ENV RUSTUP_TOOLCHAIN=1.99.0
RUN --network=none cargo build --release --frozen -p tokenscope-cli

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/tokenscope /usr/local/bin/tokenscope
COPY LICENSE /usr/share/licenses/tokenscope/LICENSE

EXPOSE 8080
ENTRYPOINT ["tokenscope"]
CMD ["serve", "--bind", "0.0.0.0:8080"]

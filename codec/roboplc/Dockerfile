# Codec-only check of roboplc/iec60870-5 (docs/CODEC_CHECK.md).
#
# Build from the repository root:
#   docker build -f codec/roboplc/Dockerfile -t iec60870-5-interop-codec-roboplc:dev .
#
# roboplc/iec60870-5 is under the Bohemia Automation License: free for
# testing and education, a purchased licence for modifications, commercial
# or production use. This image is built and used in CI for testing only and
# is never published or released (docs/REFERENCE_STACKS.md). The library is
# not modified. The tool around it is MIT, like this repository. The
# upstream pin is below, in Cargo.toml (Cargo.lock pins every crate) and in
# versions.yaml.

ARG BASE_REGISTRY=docker.io/library
ARG RUST_DIGEST=sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e
ARG DEBIAN_DIGEST=sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979

FROM ${BASE_REGISTRY}/rust:1.100-slim-trixie@${RUST_DIGEST} AS build

# Mirrored for scripts/check-versions.sh; the pin itself is the rev in
# Cargo.toml.
ARG ROBOPLC_VERSION=ba53218
ARG ROBOPLC_SHA=ba53218f21b5bcd52e25c82748878490469698e0

WORKDIR /src
COPY codec/roboplc/Cargo.toml codec/roboplc/Cargo.lock ./
COPY codec/roboplc/src ./src
RUN cargo build --release --locked \
    && test -n "$(find "${CARGO_HOME:-/usr/local/cargo}/git/checkouts" -maxdepth 2 -name "${ROBOPLC_VERSION}*")" \
    && mkdir -p /licenses \
    && cp "$(find "${CARGO_HOME:-/usr/local/cargo}/git/checkouts" -path "*/${ROBOPLC_VERSION}*/LICENSE.md" | head -1)" /licenses/roboplc-iec60870-5.LICENSE.md

FROM ${BASE_REGISTRY}/debian:trixie-slim@${DEBIAN_DIGEST}
COPY --from=build /src/target/release/codec /usr/local/bin/codec
COPY --from=build /licenses /licenses
USER 65534:65534
ENTRYPOINT ["/usr/local/bin/codec"]
